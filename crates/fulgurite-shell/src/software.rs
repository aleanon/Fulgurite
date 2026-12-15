//! **The software renderer: the default backend, and the reference the
//! GPU is held to.**
//!
//! [`Canvas`] is an RGBA8 buffer and the [`Renderer`] that draws a frame
//! into it on the CPU. It is what a window presents unless the `gpu`
//! backend was asked for and found an adapter (`fulgurite-winit`'s
//! `software` feature, on by default), what every headless frame, golden
//! and agent screenshot is drawn with, and the side `just gpu-parity` and
//! `fulgurite-wgpu`'s `tests/parity.rs` compare the GPU's pixels against.
//! Until M92/T92.94 this header called it a stand-in that Lumen's
//! renderer would replace; nothing replaced it, and nothing is planned to.
//!
//! **What it draws** is the whole vocabulary: every `Cmd` a widget can
//! emit has an arm here, glass (`docs/results-glass.md`), vector paths
//! and, behind `shader`, a shader run on the CPU included. Text is real
//! glyphs through whatever painter it is given (the core's `TextPaint`;
//! the shell's fontdue stack is one, behind `fonts`), and otherwise one
//! block per character at the advance `BlockMetrics` assumes, so what is
//! drawn matches what was measured.
//!
//! **Its one limit is an opaque destination.** It blends straight sRGB
//! over pixels whose alpha is always 255 and presents no alpha, so a
//! translucent or layered window is not something it can produce
//! (`docs/seams-decision.md` §6; `Program::page` clears at full
//! strength for the same reason).
//!
//! **Where its costs are recorded:** per stage in
//! `docs/results-frame-cost.md`; the row kernels in `docs/results-simd.md`
//! and `docs/results-wide-stores.md`; banding across threads, behind
//! `threads`, in `docs/results-threading.md`; and what a frame allocates
//! in `docs/results-allocation.md`. The fill kernels it shares with a
//! device's canvas are the core's (`fulgurite::raster`).
//!
//! # Which pixels a command covers
//!
//! **Every command covers `floor(x0)..ceil(x1)` × `floor(y0)..ceil(y1)`
//! of its clipped rect**, and `Canvas::clear_within` rounds outward the
//! same way — a pixel the edge touches at all is the command's. That one
//! convention is what makes a partial redraw equal a full one when a
//! damage region's edge is fractional, which since M40/T40.1 is the
//! ordinary case: damage is physical, and every edge of a layout at 1.25
//! or 1.5 lands between pixels. A command that rounded any other way
//! would leave the row it disagreed about cleared and not redrawn. The
//! glyph blit was that command until M40/T40.2. Damage regions are
//! deliberately *not* snapped as well: one rule in one place is enough.

use fulgurite::desc::Point;
use fulgurite::display::{Cmd, Color, DisplayList, GradAxis, GradKind, Renderer, Scene, Stops};
use fulgurite::retain::Damage;
use fulgurite::raster::{self, clipped, ClipStack};
use fulgurite::text::{pen_of, TextPaint};

/// The standard library's `floor`, `ceil` and `sqrt`, for the kernels this
/// canvas shares with the device canvas (`fulgurite::raster`, M92/T92.41).
/// The device takes the core's own; a square root is the one place the
/// two can round differently, and `fulgurite-device`'s `tests/parity.rs`
/// measures that they do not.
struct Std;

impl raster::Math for Std {
    #[inline]
    fn floor(x: f32) -> f32 {
        x.floor()
    }
    #[inline]
    fn ceil(x: f32) -> f32 {
        x.ceil()
    }
    #[inline]
    fn sqrt(x: f32) -> f32 {
        x.sqrt()
    }
    /// `f32::sqrt` is rounded as IEEE rounds it already.
    #[inline]
    fn sqrt_rounded(x: f32) -> f32 {
        x.sqrt()
    }
}

/// An RGBA8 pixel buffer.
/// **Keeps its name; M27's widget is PaintBox** (T27.2, 2026-09-18).
///
/// Lumen has a `Canvas` widget — a user draw callback — and this is the
/// raster backend's pixel buffer. Renaming *this* to free the widget
/// name would be the tail wagging the dog: it is cited from
/// `fulgurite-shell`'s front page, from `fulgurite-wgpu`'s shader
/// comments, and from AGENT.md itself (`Canvas::bands_for`).
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    // bound: width x height x 4 bytes, resized with the surface
    pub pixels: Vec<u8>,
    /// The blur's working buffers, kept across frames — M26/T26.13.
    /// Private: it is scratch, and a caller that resized it would be
    /// resizing something `glass_within` re-fits on every use anyway.
    glass: GlassScratch,
    /// The path rasteriser's buffers, kept across frames like `glass`'s
    /// (M82/T82.5, [`PathScratch`]).
    paths: PathScratch,
    /// One `(glass, paths)` scratch pair **per band worker**, kept across
    /// frames like the two above (M91/T91.33, R-shell-raster-2). A worker
    /// takes its pair by index for the scope of a banded frame and keeps
    /// it for every strip it draws. Until then each *strip* built its own
    /// pair, so a path in a 32-strip frame allocated 224 times a frame
    /// on the workers (`tests/alloc_gate_threads.rs`). Grows to the
    /// worker count on the first banded frame and never shrinks.
    #[cfg(feature = "threads")]
    // bound: one scratch pair per band worker
    bands: Vec<(GlassScratch, PathScratch)>,
    /// What text is drawn through, when there is a face: a painter over
    /// some font stack, by the core's [`TextPaint`] — M92/T92.16
    /// (`docs/seams-decision.md` §5). Without one, text falls back to one
    /// filled block per glyph: enough to prove the pipeline, which is what
    /// the headless oracle needs, and not enough to read.
    ///
    /// The canvas names no font library. The shell's fontdue stack is one
    /// painter (`fonts::Fonts::painter`); a baked face in flash is
    /// another (`fixtures/text-paint`).
    paint: Option<Box<dyn TextPaint + Send + Sync>>,
    /// The glyph coverage cache and the kept placements — M50/T50.2,
    /// M92/T92.15. Private, like `glass`: the canvas is the one thing in a
    /// frame holding `&mut` (`docs/plan-raster-allocation.md` §2.1), which
    /// keeps a font stack immutable and `Sync`.
    text: TextState,
    /// Where `Cmd::Image` is resolved to pixels (T15.2): **the canvas's
    /// own store**, consulted after the frame's since M84/T84.6
    /// (`Scene::images`, [`Canvas::render_within_from`],
    /// [`crate::image::ImageChain`]). A window's software backend keeps
    /// the window's store itself and lends it in the scene (M92/T92.46),
    /// so in a window this is `None`.
    ///
    /// `None` draws nothing, which is what a host that ships no images
    /// wants and costs it one `Option` check per image command — of
    /// which it has none.
    pub images: Option<Box<dyn fulgurite::ImageSource>>,
    /// **Test-only: draw every row-kernel command one pixel at a time**,
    /// through the bounds-checked [`Surface::blend`] the kernels replaced
    /// (M92/T92.64). The reference `tests/blend_rows.rs` holds the row
    /// kernels byte-identical to, as `tests/simd_shadow.rs` holds the
    /// shadow's vector form to its scalar loop. `raster-counters` only:
    /// a shipped build has neither the field nor the branch.
    #[cfg(feature = "raster-counters")]
    pub per_pixel: bool,
}

/// A horizontal band of a [`Canvas`], and the only thing that draws.
///
/// **Every rasterising method lives here rather than on `Canvas`, and
/// the reason is threads** (M17/T17.4). A band borrows `&mut [u8]` — a
/// slice of whole rows — plus the absolute `y` that slice starts at, so
/// N disjoint bands of one surface can be handed to N threads with no
/// aliasing and no `unsafe`, because a safe split of the pixel buffer
/// into row groups is what produces them and the borrow checker proves
/// they do not overlap. `Canvas::render_banded` is the threaded caller
/// (M17/T17.4), behind `threads`; text reaches a band already shaped, from
/// the frame thread's `TextState::prepare` (M50/T50.3).
///
/// A whole-surface render is the `y0 = 0`, `rows = height` band, so
/// there is **one** implementation of the pixel arithmetic and not two.
/// Forking the rasteriser for a threaded copy was considered and
/// rejected: `damage_oracle.rs`, `clip_test.rs`, `wide_stores.rs` and
/// `simd_shadow.rs` all assert byte-identity against a single
/// implementation, and two copies that must stay pixel-identical
/// forever is the maintenance shape this crate avoids everywhere else.
///
/// Coordinates stay **absolute** throughout — a command's rect means
/// the same thing in every band. Only indexing subtracts `y0`, which is
/// what keeps the arithmetic in the drawing code unchanged from when it
/// addressed a whole surface.
/// The blur's three working buffers, kept across frames.
///
/// **`glass_within` built these per glass command** — a capture, its
/// accumulator, and the ping-pong target — which the allocation gate
/// measured at 3.00 allocations per panel (M26/T26.13). They only ever
/// grow: a window is resized rarely and a panel's source rect is
/// bounded by it, so the steady state after the first frame is zero.
#[derive(Default)]
// bound: cleared at each glass draw, so its capacity is the largest panel's
pub(crate) struct GlassScratch {
    a: Vec<u16>,
    b: Vec<u16>,
    acc: Vec<u32>,
}

impl GlassScratch {
    /// Size the three buffers for a `bw * bh` downsampled capture, and
    /// zero what will be read. `resize` keeps the capacity it has.
    fn fit(&mut self, bw: usize, bh: usize) {
        self.a.clear();
        self.a.resize(bw * bh * 3, 0);
        self.b.clear();
        self.b.resize(bw * bh * 3, 0);
        self.acc.clear();
        self.acc.resize(bw * bh * 4, 0);
    }
}

/// A canvas's text scratch: the coverage cache (M50/T50.2), every run's
/// placements kept across rasters (M92/T92.15), and which of them this
/// raster draws (T50.3). The layout scratch is the painter's own.
#[derive(Default)]
pub(crate) struct TextState {
    cache: crate::glyphs::GlyphCache,
    /// The painter's generation both stores were filled under
    /// (`TextPaint::generation`): when it changes, neither is believed.
    generation: u32,
    /// The raster's visible runs, in command order: (command index, range
    /// into `kept`'s placements).
    // bound: the raster's visible runs, cleared at each raster
    runs: Vec<(u32, u32, u32)>,
    /// Every run's placements, kept across rasters (M92/T92.15).
    kept: crate::glyphs::RunStore,
}

impl TextState {
    /// **Find each visible run's placements once, on the frame thread,
    /// before any band draws** — M50/T50.3, R8-F2.
    ///
    /// **A run is laid out only if it is not among the kept ones** —
    /// M92/T92.15, R-g-raster-5. Until then every run meeting the clip was
    /// laid out again on every call: once per damage region and again on
    /// the next frame, which was 22% of a text frame's raster and 31% of
    /// one region's (`docs/results-text.md`, "how often text is
    /// re-shaped"). A run's placements do not depend on where its rect
    /// is, so they are kept by text, size, weight, pitch and width
    /// (`glyphs::RunStore`) and read here.
    ///
    /// **Through the painter** (M92/T92.16): a run not kept is placed by
    /// `TextPaint::place` and a glyph not cached is asked of
    /// `TextPaint::coverage`, so this is the canvas's whole use of a font.
    /// A painter whose generation changed since the last raster has both
    /// stores emptied first.
    ///
    /// A band culled a run against its own rows padded by one em and then
    /// shaped the whole run, so a run whose padded reach straddled a strip
    /// boundary was shaped once per strip it touched: 2.27 times per
    /// visible run at 1080p and 3.63 at 4K (`tests/banded.rs`). This walks
    /// the list once with the same clip stack and the same cull, against
    /// the frame's outer clip — which contains every band's, so every run
    /// a band will draw is here — and fills the cache for every glyph that
    /// meets the clip. The bands then only read: placements and coverage
    /// through a shared `&`, which is what lets them run on threads without
    /// borrowing the cache mutably (`docs/plan-raster-allocation.md` §2.1).
    ///
    /// Without `threads` the same pass runs and the single band reads it,
    /// so there is one text path and `scripts/check_banded.sh` compares
    /// like with like.
    fn prepare(&mut self, list: &DisplayList, outer: [f32; 4], paint: &mut dyn TextPaint) {
        self.runs.clear();
        let generation = paint.generation();
        if generation != self.generation {
            self.generation = generation;
            self.cache.clear();
            self.kept.clear();
        }
        self.kept.begin();
        let mut clip = ClipStack::new(outer);
        for (i, c) in list.cmds.iter().enumerate() {
            // The raster loop's refusal (M98/T98.33): a run it will not draw
            // is not shaped. Culled first ([`raster::skips`], M101/T101.8).
            if raster::skips(c, clip.as_slice()) {
                continue;
            }
            match c {
                Cmd::PushClip { rect } => clip.push(*rect),
                // Exactly, as the raster loop closes it (M100/T100.10,
                // R-o-critic-1): a fold left stale culled a sibling's run
                // here before the raster loop could draw it.
                Cmd::PopClip => clip.pop_in(&list.cmds, i),
                // The same scope the raster loop gives a bracket (M83/T83.3),
                // so a fallback's runs are culled as they will be drawn.
                #[cfg(fulgurite_shader)]
                Cmd::Shader { rect, .. } => clip.push(*rect),
                #[cfg(fulgurite_shader)]
                Cmd::ShaderEnd => clip.pop_in(&list.cmds, i),
                Cmd::Text { rect, text, size, weight, line_height, look, .. } => {
                    // Culled on the bare rect, as the raster loop culls it:
                    // a run is drawn clipped to its rect (M91, R-close-2).
                    if clipped(*rect, clip.as_slice()).is_none() {
                        continue;
                    }
                    // Found among the kept runs, or laid out and kept
                    // (M92/T92.15): a run that did not change is not laid
                    // out again by a second region or the next frame.
                    let (start, end) = self.kept.run(
                        paint,
                        list.str_of(*text),
                        *size,
                        *weight,
                        *line_height,
                        *look,
                        rect[2] - rect[0],
                    );
                    for p in &self.kept.placed[start as usize..end as usize] {
                        // The column and the phase from one core function
                        // (`text::pen_of`, M81/T81.8), as the bands and the
                        // GPU decide them.
                        let pen = pen_of(rect[0] + p.x, p);
                        let gy = (rect[1] + p.y).round();
                        // Only a glyph that meets the clip, and its run's
                        // own rect (R-close-2), is rasterised (R8-F3's
                        // out-of-clip half, T50.2).
                        // A decoration is filled, not rasterised (M64/T64.12).
                        if p.key.face != fulgurite::text::DECORATION
                            && clipped([pen.x, gy, pen.x + pen.w as f32, gy + p.h as f32], clip.with(*rect).as_slice()).is_some()
                        {
                            self.cache.fill(&*paint, pen.key);
                        }
                    }
                    self.runs.push((i as u32, start, end));
                }
                _ => {}
            }
        }
    }
}

struct Surface<'a> {
    px: &'a mut [u8],
    width: u32,
    /// Absolute y of `px`'s first row.
    y0: i64,
    /// Rows in `px`.
    rows: i64,
    /// The blur's buffers, owned by the `Canvas` (or by a worker's own
    /// band) and lent here for the frame.
    glass: &'a mut GlassScratch,
    /// The path rasteriser's buffers, lent the same way (M82/T82.5).
    paths: &'a mut PathScratch,
    /// The frame's shaped runs and the glyph cache, shared by every band
    /// — read-only, because the frame thread filled both before any band
    /// started (`TextState::prepare`, M50/T50.3).
    text: &'a TextState,
    /// [`Canvas::per_pixel`], lent to the band (test-only).
    #[cfg(feature = "raster-counters")]
    per_pixel: bool,
}

impl Surface<'_> {
    /// One past the last absolute row this band owns. Every y clamp in
    /// the drawing code uses this where it used the surface height.
    #[inline]
    fn y_hi(&self) -> i64 {
        self.y0 + self.rows
    }

    /// Blit one text run with real glyphs.
    ///
    /// The run's box is its *layout* box, so glyphs are placed from its
    /// top-left and clipped to whatever clip scopes are open — the same
    /// treatment a rect gets, which is what keeps text inside a scroller.
    /// Each glyph is clipped once as a rect; the first version clipped
    /// every pixel and that was most of the text cost.
    ///
    /// **Blitted from placements and coverage the frame thread prepared**
    /// — M50/T50.2 and T50.3. This called `FontStack::glyphs`, which built
    /// two fontdue layouts, a placement `Vec`, a glyph `Vec` and a coverage
    /// `Vec` per glyph on every frame (R8-F1: 25.80 allocations a frame on
    /// the allocation gate's own fixture, `docs/results-allocation.md`),
    /// and in every band the run reached (R8-F2). Now `TextState::prepare`
    /// finds or lays out each visible run once and fills the cache, and this only
    /// finds the run by its command index — `cursor` walks forward, since
    /// both are in list order — and blends. A glyph is clipped before its
    /// coverage is looked up, so a glyph outside the clip is never
    /// rasterised (R8-F3's second half).
    ///
    /// A glyph the cache does not hold — too large to keep, or lost to a
    /// reset during a frame that needed more than the cache holds — is
    /// asked of the painter here and drawn (the fontdue stack's allocates
    /// for it): never dropped (plan §2.1).
    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn draw_run(
        &mut self,
        paint: &(dyn TextPaint + Send + Sync),
        index: u32,
        cursor: &mut usize,
        rect: &[f32; 4],
        color: Color,
        clip: &[[f32; 4]],
    ) {
        let text = self.text;
        while *cursor < text.runs.len() && text.runs[*cursor].0 < index {
            *cursor += 1;
        }
        let Some(&(at, a, b)) = text.runs.get(*cursor) else { return };
        if at != index {
            return;
        }
        for p in &text.kept.placed[a as usize..b as usize] {
            let pen = pen_of(rect[0] + p.x, p);
            let (gx, gy) = (pen.x, (rect[1] + p.y).round());
            let Some(r) = clipped([gx, gy, gx + pen.w as f32, gy + p.h as f32], clip) else {
                continue;
            };
            // **A decoration is a solid rect** (M64/T64.12,
            // `text::DECORATION`): filled in the run's colour, never looked
            // up as a glyph.
            if p.key.face == fulgurite::text::DECORATION {
                self.fill(r, color);
                continue;
            }
            match text.cache.get(pen.key) {
                Some((cov, w, h)) => self.blit_glyph(cov, w, h, gx, gy, r, color),
                None => self.draw_uncached(paint, pen.key, gx, gy, r, color),
            }
        }
    }

    /// A glyph the cache does not hold, asked of the painter and drawn.
    /// Out of line and cold: it is the rare path, and its closure over
    /// `self` kept in `draw_run`'s loop cost the kept-glyph path a few
    /// percent (`docs/results-text.md`, M92/T92.16).
    #[cold]
    #[inline(never)]
    fn draw_uncached(&mut self, paint: &(dyn TextPaint + Send + Sync), key: fulgurite::text::GlyphKey, gx: f32, gy: f32, r: [f32; 4], color: Color) {
        self.text.cache.count_fallback();
        paint.coverage(key, &mut |w, h, cov| {
            self.blit_glyph(cov, w as usize, h as usize, gx, gy, r, color);
        });
    }

    /// Blend one glyph's coverage at `(gx, gy)`, limited to `r`, its rect
    /// already clipped.
    ///
    /// `floor..ceil`, the convention every command here follows (module
    /// docs). The glyph's own rect is whole-pixel, so only a clip edge can
    /// be fractional — and a damage region's far edge is one whenever the
    /// scale is not whole. This took the far edge with a bare `as i64`,
    /// which truncates: a region ending at 173.2 was cleared through row
    /// 173 and the glyphs were redrawn through row 172, leaving row 173
    /// blank until something damaged it again (R1-F8, M40/T40.2). Since
    /// M57/D6 a damage region is snapped before it gets here, so the
    /// edge this decides is a `PushClip`'s, which is not snapped
    /// (`tests/partial_text_edge.rs`,
    /// `a_glyph_clipped_at_a_fractional_edge_inks_through_its_last_pixel`,
    /// R-h-close-55). Neither end can leave the glyph: its
    /// rect is integer, so `ceil` of a clip inside it stays inside it —
    /// and the loop is bounded by the coverage's own size as well, so a
    /// placement whose box disagrees with its bitmap cannot index past it.
    ///
    /// **And by the slice** (M100/T100.24, R-o-gpu-3): a coverage shorter
    /// than `gw` x `gh` draws the rows and columns it holds and nothing
    /// past them, `TextPaint::coverage`'s contract and what the device's
    /// `Band` draws ([`Surface::blit_short`]). It indexed
    /// `cov[row * gw + col]` alone until T100.24, and a slice one byte
    /// short panicked here. **One length check a glyph**, not a bound a
    /// row: bounding each row's columns by the slice cost +6.6% and +8.0%
    /// on `raster_rows glyphs` (K100.24, `docs/results-costs-m100.md`),
    /// and the kill rule's written response is this.
    #[allow(clippy::too_many_arguments)]
    fn blit_glyph(&mut self, cov: &[u8], gw: usize, gh: usize, gx: f32, gy: f32, r: [f32; 4], color: Color) {
        if cov.len() < gw * gh {
            return self.blit_short(cov, gw, gh, gx, gy, r, color);
        }
        let (w, h) = (self.width as i64, self.y_hi());
        let (x0, y0) = ((r[0].floor() as i64).max(0), (r[1].floor() as i64).max(self.y0));
        let x1 = (r[2].ceil() as i64).min(w).min(gx as i64 + gw as i64);
        let y1 = (r[3].ceil() as i64).min(h).min(gy as i64 + gh as i64);
        for y in y0..y1 {
            let row = (y - gy as i64) as usize;
            for x in x0..x1 {
                let col = (x - gx as i64) as usize;
                let c = cov[row * gw + col];
                if c != 0 {
                    self.blend_cov(x, y, color, c);
                }
            }
        }
        crate::glyphs::count_drawn(1);
    }

    /// [`Surface::blit_glyph`] of a coverage shorter than `gw` x `gh`
    /// (M100/T100.24): each row's columns stop where the slice does.
    /// Out of line and cold: only a third party's painter reaches it.
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn blit_short(&mut self, cov: &[u8], gw: usize, gh: usize, gx: f32, gy: f32, r: [f32; 4], color: Color) {
        let (w, h) = (self.width as i64, self.y_hi());
        let (x0, y0) = ((r[0].floor() as i64).max(0), (r[1].floor() as i64).max(self.y0));
        let x1 = (r[2].ceil() as i64).min(w).min(gx as i64 + gw as i64);
        let y1 = (r[3].ceil() as i64).min(h).min(gy as i64 + gh as i64);
        for y in y0..y1 {
            let row = (y - gy as i64) as usize;
            let line = cov.get(row * gw..).unwrap_or(&[]);
            let x1 = x1.min(gx as i64 + line.len().min(gw) as i64);
            for x in x0..x1 {
                let c = line[(x - gx as i64) as usize];
                if c != 0 {
                    self.blend_cov(x, y, color, c);
                }
            }
        }
        crate::glyphs::count_drawn(1);
    }

    /// Absolute row `y` of this band, whole. The caller has clamped `y`
    /// to the band.
    #[inline]
    fn row(&mut self, y: i64) -> &mut [u8] {
        let stride = self.width as usize * 4;
        let at = (y - self.y0) as usize * stride;
        &mut self.px[at..at + stride]
    }

    /// Fill `bounds`, rounding against `shape`'s corners with
    /// anti-aliased edges.
    ///
    /// Only the four corner squares are sampled per pixel: coverage is
    /// the pixel centre's distance past the corner circle, clamped to
    /// one pixel of ramp. Every other row is a straight span. The first
    /// version tested every pixel of the box and drew hard-edged corners;
    /// this is both the faster and the smoother one
    /// (`docs/results-frame-cost.md`).
    fn fill_rounded_within(&mut self, shape: [f32; 4], bounds: [f32; 4], c: Color, radius: f32) {
        if radius <= 0.5 {
            self.fill(bounds, c);
            return;
        }
        let r = shape;
        if !r.iter().all(|v| v.is_finite()) || !bounds.iter().all(|v| v.is_finite()) {
            return;
        }
        let rad = radius.min((r[2] - r[0]) / 2.0).min((r[3] - r[1]) / 2.0);
        // Edges near the pixels tested (R-m-close-7): `f32` far out.
        let r = fulgurite::raster::near(r, bounds, rad);
        let (w, h) = (self.width as i64, self.y_hi());
        let (x0, y0) = ((bounds[0].floor() as i64).max(0), (bounds[1].floor() as i64).max(self.y0));
        let (x1, y1) = ((bounds[2].ceil() as i64).min(w), (bounds[3].ceil() as i64).min(h));
        // Corner bands, in pixel rows/columns.
        let (top, bottom) = ((r[1] + rad).ceil() as i64, (r[3] - rad).floor() as i64);
        let (left, right) = ((r[0] + rad).ceil() as i64, (r[2] - rad).floor() as i64);
        for y in y0..y1 {
            if y >= top && y < bottom {
                self.span(y, x0, x1, c);
                continue;
            }
            let py = y as f32 + 0.5;
            let dy = (r[1] + rad - py).max(py - (r[3] - rad)).max(0.0);
            // Straight middle of a corner row, then the two corners.
            // The right corner starts no earlier than the left one ends:
            // an odd width (a 21 px circle, `left` 11 and `right` 10) puts
            // a column in both, and a translucent shape blended it twice
            // (M91/T91.31, R-shell-raster-1; `border_pixels.rs`).
            self.span(y, x0.max(left), x1.min(right), c);
            for x in (x0..x1.min(left)).chain(x0.max(right).max(x1.min(left))..x1) {
                let px = x as f32 + 0.5;
                let dx = (r[0] + rad - px).max(px - (r[2] - rad)).max(0.0);
                let cov = raster::corner_cov::<Std>(dx, dy, rad);
                if cov > 0.0 {
                    self.blend_cov(x, y, c, (cov * 255.0) as u8);
                }
            }
        }
    }

    /// An **inset** stroked rounded rect — a border (M27/T27.1).
    ///
    /// The ring between two rounded rects: the node's own box, and the
    /// same box inset by `width` with its radius reduced to match, so the
    /// inner and outer curves stay concentric. Coverage is the difference
    /// of the two, which antialiases both edges with one subtraction and
    /// needs no second pass.
    ///
    /// **Not four `Line`s.** `fulgurite::ops::focus_ring` tried that
    /// and the live gate caught it inside a frame: a square outline over a
    /// rounded box covers the antialiased corner. Four lines also cost
    /// four ink rects against `MAX_REGIONS`'s four, so one bordered
    /// control changing would fill the region set on its own.
    ///
    /// Rows are split the way `fill_rounded_within` splits them: a row
    /// between the inner rect's corner bands can only have coverage at
    /// the two vertical edges, so the long middle is skipped rather than
    /// tested per pixel.
    fn stroke_rounded_within(
        &mut self,
        shape: [f32; 4],
        bounds: [f32; 4],
        c: Color,
        radius: f32,
        width: f32,
    ) {
        let r = shape;
        if !r.iter().all(|v| v.is_finite())
            || !bounds.iter().all(|v| v.is_finite())
            || !radius.is_finite()
            || !width.is_finite()
            || width <= 0.0
        {
            return;
        }
        let half_w = (r[2] - r[0]) / 2.0;
        let half_h = (r[3] - r[1]) / 2.0;
        // A border thicker than half the box is a filled box. Clamping
        // rather than refusing keeps `border_width: 255` from drawing
        // nothing at all, which reads as "the border is broken".
        let bw = width.min(half_w).min(half_h);
        let rad_o = radius.min(half_w).min(half_h).max(0.0);
        let rad_i = (rad_o - bw).max(0.0);
        // Edges near the pixels tested (R-m-close-7): an edge at 1e9 is a
        // step of 64 px in `f32`, and the border inked the wrong rows.
        let r = fulgurite::raster::near(r, bounds, rad_o + bw);
        let inner = [r[0] + bw, r[1] + bw, r[2] - bw, r[3] - bw];
        // **A zero-area inner rect covers nothing** (M91/T91.84,
        // R-close-6). Clamped to fill an odd-width box, the inner rect has
        // zero width and its centre line runs through the middle column's
        // pixel centres, where `rr_cov` reads 0.5: that column drew at half
        // the border's coverage. `shader.wgsl`'s `KIND_STROKE` has the
        // same rule.
        let hollow = inner[2] > inner[0] && inner[3] > inner[1];

        let (w, h) = (self.width as i64, self.y_hi());
        let (x0, y0) = ((bounds[0].floor() as i64).max(0), (bounds[1].floor() as i64).max(self.y0));
        let (x1, y1) = ((bounds[2].ceil() as i64).min(w), (bounds[3].ceil() as i64).min(h));
        // Rows strictly between the inner rect's corner bands: only the
        // two vertical edges can be covered.
        let (mid_top, mid_bot) = ((inner[1] + rad_i).ceil() as i64, (inner[3] - rad_i).floor() as i64);
        let left_end = (inner[0].ceil() as i64) + 1;
        let right_start = (inner[2].floor() as i64) - 1;

        #[cfg(feature = "raster-counters")]
        let per_pixel = self.per_pixel;
        #[cfg(not(feature = "raster-counters"))]
        let per_pixel = false;
        let ring = |px: f32, py: f32| rr_cov(px, py, r, rad_o) - if hollow { rr_cov(px, py, inner, rad_i) } else { 0.0 };
        for y in y0..y1 {
            let py = y as f32 + 0.5;
            // The right edge's range starts no earlier than the left's
            // ends: a box narrower than its border's two widths puts a
            // column in both, and a translucent border blended it twice
            // (M91/T91.31, R-shell-raster-5; `border_pixels.rs`).
            //
            // Two plain ranges, not a `&mut dyn Iterator` over a `Chain`
            // (M92/T92.65, R-g-raster-7): a corner row is the two corner
            // column ranges, run through the distance field, and the flat
            // run between them, whose coverage is one value.
            let (a, b) = if y >= mid_top && y < mid_bot {
                (x1.min(left_end), x0.max(right_start).max(x1.min(left_end)))
            } else if per_pixel {
                (x1, x1)
            } else {
                let (fa, fb) = flat_run(py, r, rad_o, x0, x1);
                let (fa, fb) = if hollow {
                    let (ia, ib) = flat_run(py, inner, rad_i, x0, x1);
                    (fa.max(ia), fb.min(ib))
                } else {
                    (fa, fb)
                };
                if fa < fb {
                    let cov = ring(fa as f32 + 0.5, py);
                    if cov > 0.0 {
                        self.span(y, fa, fb, raster::under(c, (cov.min(1.0) * 255.0) as u8));
                    }
                    (fa, fb)
                } else {
                    (x1, x1)
                }
            };
            for x in (x0..a).chain(b..x1) {
                let px = x as f32 + 0.5;
                let cov = ring(px, py);
                if cov > 0.0 {
                    self.blend_cov(x, y, c, (cov.min(1.0) * 255.0) as u8);
                }
            }
        }
    }

    /// A backdrop filter — M19/T19.2.
    ///
    /// **The only method here that reads the destination before writing
    /// it.** Everything else composes forward; this captures what is
    /// already in the buffer under `shape`, blurs it, and composites the
    /// result back at the panel's own coverage.
    ///
    /// Three passes of a box blur approximate a Gaussian to within a few
    /// percent, and a box blur with a running sum is O(1) per pixel in
    /// the radius — which is what makes a 12 px blur cost the same as a
    /// 2 px one. The box width is the one SVG's `feGaussianBlur`
    /// specifies. **T19.3 owns the rest of the quality story**: the
    /// odd/even split, the downsample, `u16` intermediates. This is the
    /// correct-and-simple version those are measured against.
    ///
    /// Straight, non-premultiplied sRGB, and that is correct *here and
    /// only here*: `blend` and `blend_px` write `α = 255`
    /// unconditionally and `CLEAR` is opaque, so the destination alpha
    /// is constant and straight equals premultiplied. **A
    /// transparent-window path would invalidate this** and must
    /// premultiply before the box passes.
    fn glass_within(
        &mut self,
        shape: [f32; 4],
        bounds: [f32; 4],
        radius: f32,
        m: fulgurite::display::Material,
    ) {
        let blur = m.blur;
        // **Float, not `Color` — M22/T22.3.** The adaptive tint is a
        // continuous function of the backdrop, and rounding the blend
        // back to `u8` puts a staircase on it: one step of the alpha
        // moves the panel's interior by a whole output level, which was
        // measured at exactly the flicker bound. `docs/results-glass.md`
        // §0e.
        let tint = [m.tint.0 as f32, m.tint.1 as f32, m.tint.2 as f32, m.tint.3 as f32];
        if !shape.iter().all(|v| v.is_finite()) || !bounds.iter().all(|v| v.is_finite()) {
            return;
        }
        // The source region, from the *shared* expression the damage
        // recorder uses. If these two disagreed the panel would be stale
        // in its outermost ring and the oracle would not see it.
        let src = fulgurite::display::glass_source(shape, &m);
        let (w, h) = (self.width as i64, self.y_hi());
        let (k, d, _) = if blur > 0.0 { blur_plan(blur) } else { (1usize, 1i64, 0.0) };
        let ki = k as i64;
        // **Snapped to a multiple of `k` in *surface* coordinates**, so
        // the downsample grid is anchored to the surface and not to the
        // panel. Anchored to the capture, a panel at a fractional or
        // scrolled position samples a different phase every frame and
        // the blur shimmers -- and neither "stable frame to frame" nor
        // the incremental-vs-rebuild oracle can see it, because the
        // capture rect is identical in the two renders being compared.
        let snap_lo = |v: i64| v.div_euclid(ki) * ki;
        let snap_hi = |v: i64| v.div_euclid(ki) * ki + if v.rem_euclid(ki) != 0 { ki } else { 0 };
        let (sx0, sy0) = (snap_lo((src[0].floor() as i64).max(0)), snap_lo((src[1].floor() as i64).max(self.y0)));
        let (sx1, sy1) = (snap_hi((src[2].ceil() as i64).min(w)), snap_hi((src[3].ceil() as i64).min(h)));
        let (sx1, sy1) = (sx1.min(w), sy1.min(h));
        if sx1 <= sx0 || sy1 <= sy0 {
            return;
        }
        let (sw, sh) = ((sx1 - sx0) as usize, (sy1 - sy0) as usize);
        let stride = (self.width * 4) as usize;

        // Capture, downsampling by `k` in the same pass. RGB only:
        // alpha is the constant 255 above, so carrying it through three
        // box passes would blur a constant.
        let (bw, bh) = (sw.div_ceil(k), sh.div_ceil(k));
        // Borrowed, not built: see `GlassScratch`.
        // **Taken out and put back**, rather than borrowed in place:
        // the rest of this function calls `self.blend_px`, so a live
        // borrow of `self.glass` across it would not compile. `take`
        // moves the three `Vec`s, which costs three pointer triples and
        // no allocation.
        let mut scratch = core::mem::take(self.glass);
        scratch.fit(bw, bh);
        let GlassScratch { a, b, acc } = &mut scratch;
        if k == 1 {
            // **No accumulator at 1:1** (M26/T26.13, part three). Every
            // bucket holds exactly one pixel, so the loop below would
            // write four `u32`s per pixel and read them back to divide
            // by one — a full write-then-read of `bw * bh * 4` words
            // for a copy. `docs/results-glass.md` §1 prices the σ range
            // where this happens as the expensive one: below about 5
            // the search picks a single pass and all three passes run
            // at full resolution, so 1:1 is exactly where the frame can
            // least afford it.
            for y in sy0..sy1 {
                let row = (y - self.y0) as usize * stride;
                let by = (y - sy0) as usize;
                for x in sx0..sx1 {
                    let p = row + x as usize * 4;
                    let at = (by * bw + (x - sx0) as usize) * 3;
                    a[at] = self.px[p] as u16;
                    a[at + 1] = self.px[p + 1] as u16;
                    a[at + 2] = self.px[p + 2] as u16;
                }
            }
        } else {
            for y in sy0..sy1 {
                let row = (y - self.y0) as usize * stride;
                let by = ((y - sy0) / ki) as usize;
                for x in sx0..sx1 {
                    let p = row + x as usize * 4;
                    let bx = ((x - sx0) / ki) as usize;
                    let at = (by * bw + bx) * 4;
                    acc[at] += self.px[p] as u32;
                    acc[at + 1] += self.px[p + 1] as u32;
                    acc[at + 2] += self.px[p + 2] as u32;
                    acc[at + 3] += 1;
                }
            }
            for i in 0..bw * bh {
                let n = acc[i * 4 + 3].max(1);
                a[i * 3] = (acc[i * 4] / n) as u16;
                a[i * 3 + 1] = (acc[i * 4 + 1] / n) as u16;
                a[i * 3 + 2] = (acc[i * 4 + 2] / n) as u16;
            }
        }
        // Three passes each way, at the widths SVG specifies.
        if blur > 0.0 && d > 1 {
            for (l, r) in box_windows(d) {
                box_rows(a, b, bw, bh, l, r);
                box_cols(b, a, bw, bh, l, r, acc);
            }
        }

        // **M22/T22.3: the tint follows the backdrop.**
        //
        // Reduced over the panel's own `shape`, intersected with the
        // capture — **never over `bounds`**. `bounds` is the clip, and
        // in a partial redraw the clip is the damage region: reduce
        // over it and the full and the partial render compute different
        // means and then differ on *every pixel of the panel*. That is
        // what the invalidation oracle exists to catch, and it is the
        // one hazard here a gate can see.
        //
        // Reducing over the dilated capture instead would be a quieter
        // bug: a mean that includes `3σ + refraction` of surrounding
        // backdrop is simply the wrong colour — equally wrong in both
        // renders, so every gate stays green. The panel's rect is the
        // only region with both properties.
        //
        // Safe today only because two rules elsewhere happen to put the
        // panel inside the clip; this pins it to neither.
        let tint = if m.adapt > 0 {
            let lo = |v: f32, s: i64| ((v.floor() as i64).max(s) - s).max(0) as usize / k;
            let hi = |v: f32, e: i64, s: i64| (((v.ceil() as i64).min(e) - s).max(0) as usize).div_ceil(k);
            let (bx0, by0) = (lo(shape[0], sx0), lo(shape[1], sy0));
            let (bx1, by1) = (hi(shape[2], sx1, sx0).min(bw), hi(shape[3], sy1, sy0).min(bh));
            if bx1 > bx0 && by1 > by0 {
                let mut acc = 0.0f32;
                for by in by0..by1 {
                    for bx in bx0..bx1 {
                        let i = (by * bw + bx) * 3;
                        // Rec. 601 luma, the same weights `Canvas`
                        // uses for the shadow's facing term.
                        acc += 0.299 * a[i] as f32
                            + 0.587 * a[i + 1] as f32
                            + 0.114 * a[i + 2] as f32;
                    }
                }
                let n = ((bx1 - bx0) * (by1 - by0)) as f32;
                let f = fulgurite::display::adapt_mix(acc / n / 255.0, m.adapt);
                let t2 = m.tint_over_light;
                let g = |x: f32, y: u8| x + (y as f32 - x) * f;
                [
                    g(tint[0], t2.0),
                    g(tint[1], t2.1),
                    g(tint[2], t2.2),
                    g(tint[3], t2.3),
                ]
            } else {
                tint
            }
        } else {
            tint
        };

        // Bilinear sample of the downsampled, blurred backdrop, in
        // surface coordinates.
        // **Float coordinates — M22/T22.1.**
        //
        // This took `i64` until then, and the refracted read truncated
        // to a whole surface pixel *before* getting here. Combined with
        // the downsample factor being 1 at the liquid blur — where `fx`
        // below is then already an integer and the four taps collapse
        // to one — the refraction was nearest-neighbour, and its rim
        // carried a staircase.
        //
        // It also made a colour fringe impossible: a sub-pixel
        // difference between three channels cannot survive truncation
        // to the same pixel, which is what T22.2 needs.
        let sample = |x: f32, y: f32| -> [f32; 3] {
            // Clamped to the capture: refraction displaces the read, and
            // a panel at the surface edge can push it past what was
            // captured. Clamp-to-edge is the same rule the box passes
            // use at their own boundary.
            // `x` and `y` are pixel **centres**, not indices — the
            // caller passes `i + 0.5`. The mapping therefore carries no
            // `+ 0.5` of its own; adding one shifted every read half a
            // pixel and slid the blur's centre of mass from 59.5 to
            // 59.0, which `glass_blur.rs` caught immediately.
            let x = x.clamp(sx0 as f32 + 0.5, sx1 as f32 - 0.5);
            let y = y.clamp(sy0 as f32 + 0.5, sy1 as f32 - 0.5);
            let fx = (x - sx0 as f32) / k as f32 - 0.5;
            let fy = (y - sy0 as f32) / k as f32 - 0.5;
            let x0 = fx.floor();
            let y0f = fy.floor();
            let tx = fx - x0;
            let ty = fy - y0f;
            let cx = |v: f32| (v.max(0.0) as usize).min(bw - 1);
            let cy = |v: f32| (v.max(0.0) as usize).min(bh - 1);
            let (ix0, ix1) = (cx(x0), cx(x0 + 1.0));
            let (iy0, iy1) = (cy(y0f), cy(y0f + 1.0));
            let g = |xi: usize, yi: usize, c: usize| a[(yi * bw + xi) * 3 + c] as f32;
            let mut out = [0.0f32; 3];
            for (c, o) in out.iter_mut().enumerate() {
                let top = g(ix0, iy0, c) * (1.0 - tx) + g(ix1, iy0, c) * tx;
                let bot = g(ix0, iy1, c) * (1.0 - tx) + g(ix1, iy1, c) * tx;
                *o = top * (1.0 - ty) + bot * ty;
            }
            out
        };

        // One channel, for the dispersive path — M22/T22.2.
        //
        // Calling the three-channel read three times would triple the
        // coordinate setup *and* do 36 loads where 12 suffice, because
        // it amortises one clamp-and-floor over all three. This is the
        // cost the plan claims: three setups, twelve loads.
        let sample_ch = |x: f32, y: f32, c: usize| -> f32 {
            let x = x.clamp(sx0 as f32 + 0.5, sx1 as f32 - 0.5);
            let y = y.clamp(sy0 as f32 + 0.5, sy1 as f32 - 0.5);
            let fx = (x - sx0 as f32) / k as f32 - 0.5;
            let fy = (y - sy0 as f32) / k as f32 - 0.5;
            let x0 = fx.floor();
            let y0f = fy.floor();
            let tx = fx - x0;
            let ty = fy - y0f;
            let cx = |v: f32| (v.max(0.0) as usize).min(bw - 1);
            let cy = |v: f32| (v.max(0.0) as usize).min(bh - 1);
            let (ix0, ix1) = (cx(x0), cx(x0 + 1.0));
            let (iy0, iy1) = (cy(y0f), cy(y0f + 1.0));
            let g = |xi: usize, yi: usize| a[(yi * bw + xi) * 3 + c] as f32;
            let top = g(ix0, iy0) * (1.0 - tx) + g(ix1, iy0) * tx;
            let bot = g(ix0, iy1) * (1.0 - tx) + g(ix1, iy1) * tx;
            top * (1.0 - ty) + bot * ty
        };

        // Composite. **Coverage keeps `fill_rounded_within`'s structure**
        // -- hard spans in the straight regions, the ramp only in the
        // corner bands -- so a panel and a rounded rect of the same
        // geometry have the same silhouette. What is new is the bevel:
        // within `rim` of the boundary the surface curves, and that band
        // needs a signed distance everywhere, not only in the corners.
        //
        // **M22/T22.5: `shape` is the *union* of both blobs.** The
        // primary is derived back out of it, and is bit-exactly `shape`
        // when there is no second blob — the offsets are zero and
        // nothing is added or subtracted.
        let morphing = fulgurite::display::morphing(&m);
        let prim = fulgurite::display::glass_primary(shape, &m);
        let (odx, ody) = fulgurite::display::morph_offset(&m);
        let rr = radius.min((prim[2] - prim[0]) / 2.0).min((prim[3] - prim[1]) / 2.0);
        let (cx, cy) = ((prim[0] + prim[2]) / 2.0, (prim[1] + prim[3]) / 2.0);
        let (hx, hy) = ((prim[2] - prim[0]) / 2.0 - rr, (prim[3] - prim[1]) / 2.0 - rr);
        let (x0, y0) = ((bounds[0].floor() as i64).max(0), (bounds[1].floor() as i64).max(self.y0));
        let (x1, y1) = ((bounds[2].ceil() as i64).min(w), (bounds[3].ceil() as i64).min(h));
        let (top, bottom) = ((prim[1] + rr).ceil() as i64, (prim[3] - rr).floor() as i64);
        let (left, right) = ((prim[0] + rr).ceil() as i64, (prim[2] - rr).floor() as i64);

        let rim = m.rim.max(0.0);
        let tv = tint[3] / 255.0;
        let sat = m.saturation as f32 / fulgurite::display::Material::NEUTRAL_SATURATION as f32;
        // **`shadow` is in the predicate**, and leaving it out would
        // have been a panel compared with itself: a material with only
        // an inner shadow would get no bevel, no normal and no dot
        // product, and every injection aimed at the shadow would pass
        // (`docs/plan-liquid.md` §2).
        let bevelled = rim > 0.0 && (m.refraction > 0.0 || m.specular > 0.0 || m.shadow > 0);
        // How wide the neck is, in px — M22/T22.5. Tied to `rim` so the
        // blend's scale follows the bevel's, and floored so a rimless
        // morph still merges rather than producing a hard union.
        //
        // **The multiplier is arithmetic, not taste.** The smooth
        // minimum undershoots by κ/4 where the fields meet, so at a
        // separation `s` the midpoint sits at `s/2 − κ/4`: the neck
        // closes below `s = κ/2`. At `κ = rim` that is 6.5 px on
        // `LIQUID` — the blobs would already be apart at *half* a rim
        // width, and a gate written at one rim width would read empty.
        // `κ = 3·rim` puts the closing point at 1.5 rim widths, between
        // the two separations `docs/plan-liquid.md` §9 gates on.
        let kappa = (rim * 3.0).max(4.0);
        // The signed distance to one rounded rect and its outward
        // normal, which for a true distance field is the unit gradient.
        //
        // **Used by both paths**, not duplicated for the morph: two
        // copies of this expression is the shape that let `Shadow` and
        // `Image` hash as the same tag for a year.
        let blob = |px: f32, pyf: f32, bcx: f32, bcy: f32| -> (f32, f32, f32) {
            let (qx, qy) = ((px - bcx).abs() - hx, (pyf - bcy).abs() - hy);
            let (mx, my) = (qx.max(0.0), qy.max(0.0));
            let outside = (mx * mx + my * my).sqrt();
            let d = outside + qx.max(qy).min(0.0) - rr;
            // **`sign(p - c)` is not optional**: `max(q, 0)` is
            // componentwise non-negative, so without it every normal
            // points into the +x/+y quadrant and the left and top rims
            // refract and light backwards.
            let (sx, sy) = (sign_of(px - bcx), sign_of(pyf - bcy));
            let (nx, ny) = if outside > 1.0e-4 {
                (sx * mx / outside, sy * my / outside)
            } else if qx > qy {
                (sx, 0.0)
            } else {
                (0.0, sy)
            };
            (d, nx, ny)
        };
        // The light, in 3D. Its elevation tilts it out of the screen so a flat
        // interior is lit at all; without it only the rim would be, and
        // the panel would read as an outline rather than a surface.
        let light = [m.light.cos() * LIGHT_XY, m.light.sin() * LIGHT_XY, LIGHT_Z];

        for y in y0..y1 {
            let corner_row = !(y >= top && y < bottom) && rr > 0.5;
            let py = y as f32 + 0.5;
            let dy = (shape[1] + rr - py).max(py - (shape[3] - rr)).max(0.0);
            for x in x0..x1 {
                let (px, pyf) = (x as f32 + 0.5, y as f32 + 0.5);
                // **M22/T22.5: the smooth minimum, or nothing.**
                //
                // `morph_d` is `None` for an ordinary panel, and the
                // whole block below it is then the code M19 shipped,
                // reached by the same route. That branch is on the
                // *command*, not the pixel: M19 records that glass keeps
                // `fill_rounded_within`'s hard-span coverage so a panel
                // is pixel-identical to a rounded rect of the same
                // geometry, and that a pure SDF ramp disagrees by up to
                // 254/255 on a fractional edge (`plan-glass.md` §4.1).
                let morph_d = if morphing {
                    let (da, gax, gay) = blob(px, pyf, cx, cy);
                    let (db, gbx, gby) = blob(px, pyf, cx + odx, cy + ody);
                    let hb = (0.5 + 0.5 * (db - da) / kappa).clamp(0.0, 1.0);
                    let d = db + (da - db) * hb - kappa * hb * (1.0 - hb);
                    // **The blended gradient is exact, and it is not
                    // unit.** Weighting the two gradients by the same
                    // `h` the value uses is not an approximation — the
                    // remaining term vanishes identically. But its
                    // length falls below 1 wherever the gradients
                    // disagree and reaches 0 where they oppose, and the
                    // bevel is built on the normal being unit *by
                    // construction*.
                    let (gx, gy) = (gbx + (gax - gbx) * hb, gby + (gay - gby) * hb);
                    let len = (gx * gx + gy * gy).sqrt();
                    if len > 1.0e-4 {
                        // **And a smooth minimum is not a distance
                        // field.** The gradient's length is below 1 in
                        // the neck, so `u` would reach 0 after fewer
                        // than `rim` pixels and the bevel would visibly
                        // pinch there. Dividing by the length restores
                        // it and shares the square root the
                        // normalisation already needed.
                        Some((d / len, gx / len, gy / len))
                    } else {
                        Some((d, 0.0, 0.0))
                    }
                } else {
                    None
                };
                let cov = match morph_d {
                    Some((d, _, _)) => (0.5 - d).clamp(0.0, 1.0),
                    None if !corner_row || (x >= left && x < right) => 1.0,
                    None => {
                        let dx = (prim[0] + rr - px).max(px - (prim[2] - rr)).max(0.0);
                        (rr + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0)
                    }
                };
                if cov <= 0.0 {
                    continue;
                }

                let mut sample_at = (px, pyf);
                // The per-channel displacement, in the same units as
                // `sample_at`'s. Zero everywhere the bevel is not.
                let mut split = (0.0f32, 0.0f32);
                let mut spec = 0.0f32;
                // Extra tint strength from grazing incidence, and the
                // unlit rim's darkening. Both are rim-band only: `u` is
                // 0 in the interior and both fall out with it.
                let mut fres = 0.0f32;
                let mut dark = 0.0f32;
                if bevelled {
                    // Signed distance and the outward 2D normal --
                    // everywhere, not just in corners. The morph path
                    // has already produced both.
                    let (d, nx, ny) = match morph_d {
                        Some(v) => v,
                        None => blob(px, pyf, cx, cy),
                    };
                    // `u` is 1 at the boundary and 0 at `rim` px inside:
                    // the bevel's parameter.
                    let u = (1.0 + d / rim).clamp(0.0, 1.0);
                    if u > 0.0 {
                        // **The bevel is a spherical cap, and this is
                        // the whole of it.** `(u*n, sqrt(1 - u*u))` is
                        // already unit -- no division, no singularity at
                        // the rim -- and it is what gives the normal a
                        // *third* component. A 2D gradient is constant
                        // along a straight edge, so a highlight built on
                        // one is a uniform stripe; this one varies
                        // across the rim as well as around it, which is
                        // what reads as a curved surface.
                        let nz = (1.0 - u * u).max(0.0).sqrt();
                        if m.refraction > 0.0 {
                            let k = m.refraction * u * u;
                            sample_at = (px + nx * k, pyf + ny * k);
                            // **Blue deviates more than red.** Normal
                            // dispersion: the refractive index falls
                            // with wavelength. Getting it backwards
                            // flips which side of the rim the warm
                            // fringe lands on, which is the one thing
                            // an eye recognises as a lens.
                            if m.dispersion > 0 {
                                let e = k
                                    * (m.dispersion as f32 / 255.0)
                                    * fulgurite::display::Material::MAX_DISPERSION;
                                split = (nx * e, ny * e);
                            }
                        }
                        // **Fresnel — M22/T22.0, and the reason a thick
                        // edge reads as a bright band rather than a
                        // tinted one.** Real glass reflects far more at
                        // grazing incidence, and with the viewer on +z
                        // the cosine of the incidence angle *is* `nz`,
                        // already computed. Schlick's fifth power.
                        //
                        // Derived from `specular` rather than given a
                        // field: a bright rim and a highlight are the
                        // same property of the same edge, and a panel
                        // with no specular should have neither.
                        if m.specular > 0.0 {
                            let f = 1.0 - nz;
                            let f2 = f * f;
                            fres = f2 * f2 * f * m.specular;

                            let along = nx * u * light[0] + ny * u * light[1];
                            let dot = along + nz * light[2];
                            if dot > 0.0 {
                                let d2 = dot * dot;
                                let d8 = d2 * d2 * d2 * d2;
                                spec = d8 * d8 * d8 * m.specular;
                            }
                        }
                        // **The inner shadow rides u-squared, not the
                        // specular's negative half.** That half exists
                        // only where `u` exceeds the light's elevation
                        // — the outer 38% of the rim — so darkening it
                        // gives a hairline. A diffuse term on the
                        // horizontal components covers the whole unlit
                        // side and falls to zero in the interior, and it
                        // reuses two of the three products above.
                        if m.shadow > 0 {
                            let facing = -(nx * light[0] + ny * light[1]) / LIGHT_XY;
                            if facing > 0.0 {
                                dark = (m.shadow as f32 / 255.0) * u * u * facing;
                            }
                        }
                    }
                }

                let back = if split.0 != 0.0 || split.1 != 0.0 {
                    // **Fall back to the shared read the moment any of
                    // the three would clamp.** At the capture's edge
                    // three displacements clamp at three different
                    // distances, and an achromatic backdrop grows a
                    // coloured band indistinguishable from the feature.
                    // The fallback makes that case bit-identical to the
                    // pre-T22.2 renderer.
                    //
                    // The test is on the **extremes**, not on the green
                    // coordinate the plan named: green is the midpoint,
                    // so blue can clamp while green is still inside, and
                    // checking green alone would let exactly the band
                    // this guards against through on one side.
                    let cl = |v: f32, e: f32, lo: f32, hi: f32| {
                        let (a, b) = (v - e, v + e);
                        a.min(b) <= lo || a.max(b) >= hi
                    };
                    let edge = cl(sample_at.0, split.0, sx0 as f32 + 0.5, sx1 as f32 - 0.5)
                        || cl(sample_at.1, split.1, sy0 as f32 + 0.5, sy1 as f32 - 0.5);
                    if edge {
                        sample(sample_at.0, sample_at.1)
                    } else {
                        [
                            sample_ch(sample_at.0 - split.0, sample_at.1 - split.1, 0),
                            sample_ch(sample_at.0, sample_at.1, 1),
                            sample_ch(sample_at.0 + split.0, sample_at.1 + split.1, 2),
                        ]
                    }
                } else {
                    sample(sample_at.0, sample_at.1)
                };
                let back = saturate(back, sat);
                // Fresnel raises the tint's strength toward 1 at the
                // rim; `t` is unchanged in the interior where `fres` is
                // 0.
                let t = tv + (1.0 - tv) * fres;
                let mix = |c: f32, ti: f32| c + (ti - c) * t;
                // **Shadow multiplies, specular adds.** Subtracting
                // clips each channel at a different point and rotates
                // hue -- (30, 60, 220) less 200 is (0, 0, 20) and the
                // ratios are gone. A multiply cannot go below zero and
                // preserves them, which also stops the shadow undoing
                // the saturation boost in the same pixel.
                let shade = 1.0 - dark;
                let lit = |c: f32| (c * shade + spec * 255.0).clamp(0.0, 255.0);
                let c = Color(
                    lit(mix(back[0], tint[0])) as u8,
                    lit(mix(back[1], tint[1])) as u8,
                    lit(mix(back[2], tint[2])) as u8,
                    255,
                );
                self.blend_cov(x, y, c, (cov * 255.0) as u8);
            }
        }
        // **Put the buffers back**, or every call allocates three
        // fresh ones and the gate reports the same 3.00 per panel it
        // did before — which is exactly what the first attempt at
        // this did, and what the gate caught.
        *self.glass = scratch;
    }

    /// A soft shadow: `c` at the edge of the rounded rect `shape`,
    /// falling off to nothing `spread` px out, drawn in one pass from
    /// the signed distance to the shape. The falloff is quadratic — the
    /// cheap curve that reads as a blur. Pixels well inside both the
    /// shape and its caster (`shape` moved back by `offset`) are skipped:
    /// the caster is painted over them next. Inside the shape and not the
    /// caster is the shadow at full strength, which is the band under a
    /// card's bottom edge (M102/T102.9, `raster::shadow_alpha`).
    fn shadow_within(
        &mut self,
        shape: [f32; 4],
        bounds: [f32; 4],
        c: Color,
        radius: f32,
        spread: f32,
        offset: fulgurite::Point,
    ) {
        if !shape.iter().all(|v| v.is_finite()) || !bounds.iter().all(|v| v.is_finite()) {
            return;
        }
        // Not `f32::clamp`: an inverted `shape` (x0 > x1, which a raw
        // `cmds` list or `wire::decode` can carry) makes the upper bound
        // negative, and `clamp` panics on `min > max` (M91/T91.6,
        // R-shell-raster-4). The radius is never negative.
        let rad = radius.min((shape[2] - shape[0]).min(shape[3] - shape[1]) / 2.0).max(0.0);
        // Edges near the pixels tested (R-m-close-7): the centre of a shape
        // reaching 1e9 is 5e8, where `f32`'s step is 32 px.
        let shape = fulgurite::raster::near(shape, bounds, rad + spread.max(0.0));
        let (cx, cy) = ((shape[0] + shape[2]) / 2.0, (shape[1] + shape[3]) / 2.0);
        let (hx, hy) = ((shape[2] - shape[0]) / 2.0 - rad, (shape[3] - shape[1]) / 2.0 - rad);
        // The caster: the same box, moved back by the offset, and its
        // axes computed from its own rect exactly as the shadow's are, so
        // a pixel's caster distance is the one `shader.wgsl` and the device
        // canvas compute. A non-finite offset (a raw list) is no offset.
        let (ox, oy) = if offset.x.is_finite() && offset.y.is_finite() { (offset.x, offset.y) } else { (0.0, 0.0) };
        let cast = [shape[0] - ox, shape[1] - oy, shape[2] - ox, shape[3] - oy];
        let (ccx, ccy) = ((cast[0] + cast[2]) / 2.0, (cast[1] + cast[3]) / 2.0);
        let (chx, chy) = ((cast[2] - cast[0]) / 2.0 - rad, (cast[3] - cast[1]) / 2.0 - rad);
        let (w, h) = (self.width as i64, self.y_hi());
        let (x0, y0) = ((bounds[0].floor() as i64).max(0), (bounds[1].floor() as i64).max(self.y0));
        let (x1, y1) = ((bounds[2].ceil() as i64).min(w), (bounds[3].ceil() as i64).min(h));

        // **The columns where a row's alpha does not depend on x.** Inside
        // both boxes' inset-by-`rad` column ranges (a pixel centre there
        // has `qx < 0` and `cqx < 0`), every case is one value a row:
        // above or below both insets, each distance is `qy - rad`
        // whatever the column; inside one inset and not the other, the
        // one is deeper than `rad >= 1` and the other is `qy - rad`; inside
        // both, both are deeper than one unit, so nothing. The value is
        // computed at the run's first pixel by `raster::shadow_alpha`
        // itself, so the run is that pixel's bytes repeated, and blended
        // as one span or skipped.
        //
        // The old form of this was a hole: the shape's inset rect skipped,
        // since the pixels there are at distance <= -rad. Skipping
        // structurally rather than computing a distance and throwing it
        // away is most of this function: for the tally's card that is 131k
        // of 158k pixels, and it took a full render from 811 to 478 us
        // (`docs/results-frame-cost.md`). **This comment used to say the
        // shadow went "to a tenth" of a frame's render. It did not**
        // (corrected 2026-09-09, `docs/results-simd.md`): on a full redraw
        // it is still the largest single command, 180 us of a 270 us
        // render after T17.0 and T17.1.
        //
        // **The hole was the shape's alone until M102/T102.9**, and a
        // dropped shadow's lowest rows are inside the shape and outside its
        // caster: they were skipped, and nothing painted them, a
        // page-coloured seam under every card. They are a flat run now
        // (full strength), as are the rows above and below both insets,
        // which were computed pixel by pixel before.
        let flat = rad >= 1.0;
        let fx0 = ((shape[0].max(cast[0]) + rad).ceil() as i64).max(x0);
        let fx1 = ((shape[2].min(cast[2]) - rad).floor() as i64).min(x1);

        // Row-oriented since T17.1: the inner loop hands a whole run of
        // one row to `shadow_run`, which is where the signed-distance
        // field is evaluated. Two things follow from that shape and both
        // are the point of it — the per-pixel bounds check inside
        // `blend` becomes one slice bound for the run, and the distance
        // field becomes eight lanes wide under `feature = "simd"`.
        //
        // This is 74% of a full redraw of the tally: 255 us of 346, for
        // *one* command (`docs/results-simd.md`).
        let stride = (self.width * 4) as usize;
        let axes = ShadowAxes { cx, hx, ccx, chx, rad, spread };
        for y in y0..y1 {
            let qy = (y as f32 + 0.5 - cy).abs() - hy;
            let cqy = (y as f32 + 0.5 - ccy).abs() - chy;
            let row = &mut self.px[(y - self.y0) as usize * stride..((y - self.y0) as usize + 1) * stride];
            if flat && fx0 < fx1 {
                // Three runs, the middle one flat. A pill whose centre is
                // fractional has its inset's edges crossed (M92/T92.72,
                // R-g-close-42), and then `fx0 < fx1` fails and the row is
                // one run: no column is blended twice.
                shadow_run(row, x0, fx0, (qy, cqy), &axes, c);
                let px = fx0 as f32 + 0.5;
                let a = raster::shadow_alpha::<Std>((px - cx).abs() - hx, qy, (px - ccx).abs() - chx, cqy, rad, spread, c.3);
                if a > 0 {
                    blend_run(&mut row[fx0 as usize * 4..fx1 as usize * 4], Color(c.0, c.1, c.2, a));
                }
                shadow_run(row, fx1, x1, (qy, cqy), &axes, c);
            } else {
                shadow_run(row, x0, x1, (qy, cqy), &axes, c);
            }
        }
    }

    /// Clear only `r`. A partial redraw clears the region it is about
    /// to repaint and leaves the rest of the frame standing — clearing
    /// the whole surface first would make the "partial" half pointless.
    fn clear_within(&mut self, r: [f32; 4], c: Color) {
        let opaque = Color(c.0, c.1, c.2, 255);
        self.fill(r, opaque);
    }

    /// One row, `[x0, x1)`, already clamped to the surface. Opaque
    /// colours are written, not blended: a card's background is most of
    /// the pixels in a frame.
    fn span(&mut self, y: i64, x0: i64, x1: i64, c: Color) {
        if x0 >= x1 || y < self.y0 || y >= self.y_hi() || c.3 == 0 {
            return;
        }
        if c.3 == 255 {
            let r0 = (y - self.y0) as u32;
            let start = ((r0 * self.width + x0 as u32) * 4) as usize;
            let end = ((r0 * self.width + x1 as u32) * 4) as usize;
            fill_px(&mut self.px[start..end], [c.0, c.1, c.2, 255]);
        } else {
            #[cfg(feature = "raster-counters")]
            if self.per_pixel {
                for x in x0..x1 {
                    self.blend(x, y, c);
                }
                return;
            }
            // **The translucent row kernel** (M92/T92.64, R-g-raster-4):
            // one slice for the run, `src * a` once per channel. The
            // arithmetic is `raster::blend8`'s, so the bytes are its.
            let (x0, x1) = (x0.max(0) as usize, (x1 as usize).min(self.width as usize));
            blend_run(&mut self.row(y)[x0 * 4..x1 * 4], c);
            count_row(ROW_RECT);
        }
    }

    /// Stroke a line, one span of the clip at a time.
    ///
    /// A distance test per pixel over the bounding box rather than a
    /// Bresenham walk: it gives a round cap and antialiasing for free,
    /// and a UI's lines are short. A chart with a million segments wants
    /// a different renderer, and `Renderer` is where one plugs in.
    fn stroke_line(&mut self, a: Point, b: Point, width: f32, c: Color, clip: &[[f32; 4]]) {
        let hw = raster::line_half_width(width);
        let Some(r) = clipped(raster::line_box(a, b, width), clip) else { return };
        for y in (r[1].floor() as i64).max(self.y0)..(r[3].ceil() as i64).min(self.y_hi()) {
            for x in r[0].floor().max(0.0) as i64..(r[2].ceil() as i64).min(self.width as i64) {
                // Distance from the segment, not the infinite line (a
                // line must end where it ends), under one pixel of
                // feather, which is what makes a diagonal readable.
                let cov = raster::segment_cov::<Std>(x as f32 + 0.5, y as f32 + 0.5, a, b, hw);
                if cov > 0.0 {
                    self.blend_cov(x, y, c, (cov * 255.0) as u8);
                }
            }
        }
    }

    /// Fill `dst` with a gradient, limited to `area` (M82/T82.2).
    ///
    /// The parameter comes from [`GradAxis`], the formula the GPU backend
    /// uploads too. With `corner > 0` each pixel's colour is multiplied
    /// by the rounded box's coverage from [`raster::sd_round_box`] -- the
    /// expression `shader.wgsl`'s `KIND_GRADIENT` case applies to the same
    /// `params.x` -- so a rounded gradient's corner antialiases as a
    /// `RoundedRect`'s does. At `corner == 0` there is no coverage term at
    /// all: the fill stays hard-edged, byte-identical to the gradient
    /// before M82 (`tests/golden.rs`'s `gradient3`).
    fn fill_gradient(
        &mut self,
        dst: [f32; 4],
        area: [f32; 4],
        stops: Stops,
        kind: GradKind,
        geom: [f32; 3],
        corner: f32,
    ) {
        let axis = GradAxis::new(dst, kind, geom);
        // The corner clamps to half the shorter side, as a rounded rect's
        // does; past that `sd_round_box` would describe no box at all.
        let rad = corner.min((dst[2] - dst[0]) / 2.0).min((dst[3] - dst[1]) / 2.0);
        let rounded = rad > 0.0;
        let (x0, x1) = (area[0].floor().max(0.0) as i64, (area[2].ceil() as i64).min(self.width as i64));
        #[cfg(feature = "raster-counters")]
        if self.per_pixel {
            for y in (area[1].floor() as i64).max(self.y0)..(area[3].ceil() as i64).min(self.y_hi()) {
                for x in x0..x1 {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let c = stops.sample(axis.t(px, py));
                    if rounded {
                        let cov = rr_cov(px, py, dst, rad);
                        if cov > 0.0 {
                            self.blend_cov(x, y, c, (cov * 255.0) as u8);
                        }
                    } else {
                        self.blend(x, y, c);
                    }
                }
            }
            return;
        }
        if x0 >= x1 {
            return;
        }
        // **The sample is memoised on the parameter's bits** (M92/T92.64,
        // R-g-raster-8). `Stops::sample` is a pure function of `t`, so a
        // pixel whose `t` is the previous pixel's to the bit has its colour
        // already; a vertical gradient's row is one `t` (or a handful, since
        // `cos(π/2)` is not 0), and a horizontal one pays one compare.
        // Byte-identical by construction: nothing is approximated.
        let mut memo = (f32::NAN.to_bits(), Color(0, 0, 0, 0));
        for y in (area[1].floor() as i64).max(self.y0)..(area[3].ceil() as i64).min(self.y_hi()) {
            let py = y as f32 + 0.5;
            let row = self.row(y);
            for x in x0..x1 {
                let px = x as f32 + 0.5;
                let t = axis.t(px, py);
                if t.to_bits() != memo.0 {
                    memo = (t.to_bits(), stops.sample(t));
                }
                let c = if rounded {
                    let cov = rr_cov(px, py, dst, rad);
                    if cov <= 0.0 {
                        continue;
                    }
                    raster::under(memo.1, (cov * 255.0) as u8)
                } else {
                    memo.1
                };
                blend_px_skip(row, x as usize, c);
            }
            count_row(ROW_GRADIENT);
        }
    }

    /// Fill and then stroke a path whose ink is `ink`, writing only inside
    /// `area` (its clipped part) — M82/T82.5, through [`rasterize_path`].
    ///
    /// **The mask's x origin is the ink's left edge on the surface, never
    /// the damage's.** Coverage is a running sum along each row, so a
    /// mask that started at a damage edge would add the same areas in a
    /// different order and could round a pixel differently from the full
    /// frame: a partial redraw must be byte-identical to a full one. Rows
    /// are independent (`rasterize_path`'s rustdoc), so the rows are
    /// limited to the area and the band.
    fn path_within(
        &mut self,
        els: &[fulgurite::display::PathEl],
        ink: [f32; 4],
        area: [f32; 4],
        fill: Color,
        stroke: Color,
        width: f32,
    ) {
        let x0 = (ink[0].floor() as i64).max(0);
        let x1 = (ink[2].ceil() as i64).min(self.width as i64);
        let ax0 = (area[0].floor() as i64).max(x0);
        let ax1 = (area[2].ceil() as i64).min(x1);
        let y0 = (area[1].floor() as i64).max(self.y0);
        let y1 = (area[3].ceil() as i64).min(self.y_hi());
        if ax0 >= ax1 || y0 >= y1 {
            return;
        }
        let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
        for (paint, cover) in [(fill, PathCoverage::Fill), (stroke, PathCoverage::Stroke(width))] {
            if paint.3 == 0 || matches!(cover, PathCoverage::Stroke(v) if v.is_nan() || v <= 0.0) {
                continue;
            }
            let mut scratch = core::mem::take(self.paths);
            let mask = rasterize_path(els, cover, [x0 as i32, y0 as i32], w, h, &mut scratch);
            for y in y0..y1 {
                let row = (y - y0) as usize * w;
                for x in ax0..ax1 {
                    let cov = mask[row + (x - x0) as usize];
                    if cov > 0 {
                        self.blend_cov(x, y, paint, cov);
                    }
                }
            }
            *self.paths = scratch;
        }
    }

    /// Blit an image into `dst`, limited to `area`.
    ///
    /// Nearest-neighbour: this is a software canvas whose whole point is
    /// predictable cost, and a bilinear resample is four fetches and
    /// three lerps per pixel for a smoothness nothing here has asked
    /// for. `Fit` already keeps the aspect, so the common case is a
    /// scale close to 1.
    ///
    /// **A pixel draws texel `floor((centre - x0) * k)`, `k = iw / w`
    /// computed once, and nothing when that is outside `0..iw`** (the same
    /// for rows), which is the GPU's image arm in `fulgurite-wgpu`'s
    /// `shader.wgsl` (M95/T95.21, R-i-gpu-1) and the device raster's. Until
    /// T95.21 the index was truncated toward zero, so a pixel whose centre
    /// lay up to a texel left of (or above) the image drew texel 0: ink
    /// outside the image's own rect. Until M100 (R-o-close-12) it divided
    /// per pixel, `(centre - x0) / w * iw`: WGSL's `/` is accurate to 2.5
    /// ulp where Rust's is correctly rounded, so near a texel boundary the
    /// GPU took the neighbouring texel (17 of 465,236 px of
    /// `image_frames.rs`' seam sweep). `*` is correctly rounded on every
    /// raster, and the GPU is handed this same `k` from the CPU.
    fn blit_image(
        &mut self,
        dst: [f32; 4],
        area: [f32; 4],
        iw: u32,
        ih: u32,
        px: &[u8],
        tint: Color,
    ) {
        let (dw, dh) = (dst[2] - dst[0], dst[3] - dst[1]);
        if dw <= 0.0 || dh <= 0.0 {
            return;
        }
        let (kx, ky) = (iw as f32 / dw, ih as f32 / dh);
        let (x0, y0) = (area[0].floor().max(0.0) as i64, (area[1].floor() as i64).max(self.y0));
        let (x1, y1) = (
            (area[2].ceil() as i64).min(self.width as i64),
            (area[3].ceil() as i64).min(self.y_hi()),
        );
        // Tint multiplies, so `Color::WHITE` is untinted and one
        // monochrome asset can serve several colours.
        let m = |a: u8, b: u8| ((a as u32 * b as u32) / 255) as u8;
        #[cfg(feature = "raster-counters")]
        if self.per_pixel {
            for y in y0..y1 {
                let v = ((y as f32 + 0.5 - dst[1]) * ky).floor() as i64;
                if v < 0 || v >= ih as i64 {
                    continue;
                }
                for x in x0..x1 {
                    let u = ((x as f32 + 0.5 - dst[0]) * kx).floor() as i64;
                    if u < 0 || u >= iw as i64 {
                        continue;
                    }
                    let o = (v as usize * iw as usize + u as usize) * 4;
                    let s = &px[o..o + 4];
                    self.blend(x, y, Color(m(s[0], tint.0), m(s[1], tint.1), m(s[2], tint.2), m(s[3], tint.3)));
                }
            }
            return;
        }
        // `m(a, 255)` is `a` exactly, so a white tint is skipped, not
        // multiplied (M92/T92.64, R-g-raster-8).
        let white = tint == Color(255, 255, 255, 255);
        for y in y0..y1 {
            let v = ((y as f32 + 0.5 - dst[1]) * ky).floor() as i64;
            if v < 0 || v >= ih as i64 {
                continue;
            }
            // In `usize`: the guard above holds `iw × ih × 4` to
            // one, and in `u32` an image past 2³⁰ pixels wrapped.
            let texels = &px[v as usize * iw as usize * 4..(v as usize + 1) * iw as usize * 4];
            let row = self.row(y);
            for x in x0..x1 {
                let u = ((x as f32 + 0.5 - dst[0]) * kx).floor() as i64;
                if u < 0 || u >= iw as i64 {
                    continue;
                }
                let s = &texels[u as usize * 4..u as usize * 4 + 4];
                let c = if white {
                    Color(s[0], s[1], s[2], s[3])
                } else {
                    Color(m(s[0], tint.0), m(s[1], tint.1), m(s[2], tint.2), m(s[3], tint.3))
                };
                blend_px_skip(row, x as usize, c);
            }
            count_row(ROW_IMAGE);
        }
    }

    fn blend(&mut self, x: i64, y: i64, c: Color) {
        if x < 0 || y < self.y0 || x >= self.width as i64 || y >= self.y_hi() || c.3 == 0 {
            return;
        }
        count_written(1);
        let i = (((y - self.y0) as u32 * self.width + x as u32) * 4) as usize;
        for (k, src) in [c.0, c.1, c.2].into_iter().enumerate() {
            self.px[i + k] = raster::blend8(src, self.px[i + k], c.3);
        }
        self.px[i + 3] = 255;
    }

    /// Blend with a coverage mask applied to the colour's alpha — a
    /// glyph's or an edge's.
    fn blend_cov(&mut self, x: i64, y: i64, c: Color, cov: u8) {
        self.blend(x, y, raster::under(c, cov));
    }

    fn fill(&mut self, r: [f32; 4], c: Color) {
        // Clamp to the surface *before* iterating. `blend` rejects
        // out-of-range pixels, but a `[-1e8, -1e8, 1e8, 1e8]` rect — a
        // `Fill` node under an unbounded constraint — would still loop
        // ~10^16 times getting there. A non-finite rect draws nothing.
        if !r.iter().all(|v| v.is_finite()) {
            return;
        }
        let (w, h) = (self.width as i64, self.y_hi());
        let (x0, y0) = ((r[0].floor() as i64).max(0), (r[1].floor() as i64).max(self.y0));
        let (x1, y1) = ((r[2].ceil() as i64).min(w), (r[3].ceil() as i64).min(h));
        for y in y0..y1 {
            self.span(y, x0, x1, c);
        }
    }

    /// Walk a display list into this band.
    ///
    /// `font` and `images` arrive as parameters rather than fields
    /// because a band borrows only pixels (T17.4). That also removes the
    /// take-and-put-back dance the old `render_impl` needed to get
    /// around borrowing `self.images` while `&mut self` was live.
    fn render(
        &mut self,
        list: &DisplayList,
        damage: Option<[f32; 4]>,
        font: Option<&(dyn TextPaint + Send + Sync)>,
        images: Option<&dyn fulgurite::ImageSource>,
    ) {
        // **The band's own rows are a clip, and saying so is what makes
        // a strip cheap** (M17/T17.5).
        //
        // Every command is culled against the clip stack before any work
        // is done for it. For text this used to be what stood between the
        // arm and shaping and rasterising a whole run: without the band in
        // the stack a full redraw had an empty one, so every strip
        // re-shaped every run in the frame — at 4K with 8-row strips 270
        // strips x 192 runs, and the "parallel" render came out **11x
        // slower than one thread**. Since M50/T50.3 the frame thread
        // shapes each run once before any band starts (`TextState::
        // prepare`) and a band only blits, so for text this cull now saves
        // a lookup rather than a shaping.
        //
        // Intersecting the damage rect with the band gives one rect, so
        // the stack still starts one deep and `PopClip`'s floor below is
        // unchanged.
        let band = [0.0, self.y0 as f32, self.width as f32, self.y_hi() as f32];
        // **The damage is snapped outward to whole pixels** (M57/D6),
        // as `fulgurite-wgpu`'s `snap_out` does. `fill` rounds a rect
        // outward and the glyph blit truncates one, so a region ending
        // at 608.4 px — a popup's edge at scale 2 — had its row 608
        // cleared by `clear_within` and its glyph ink clipped away: one
        // stale row under the trigger's text on every partial repaint,
        // where a full repaint's integer band drew it.
        let outer = match damage {
            Some(d) => {
                let d = snap_out(d);
                [d[0].max(band[0]), d[1].max(band[1]), d[2].min(band[2]), d[3].min(band[3])]
            }
            None => band,
        };
        // **A fixed stack, not a `Vec`** (M26/T26.13). This allocated
        // once per rasterised frame — one heap call in the path this
        // repository's central invariant says has none, and which no
        // test could see until the allocation gate was extended to
        // cover a raster frame. The shape is `InputQueue`'s and
        // `Overlays`': a fixed depth, and an explicit answer when it is
        // reached.
        let mut clip = ClipStack::new(outer);
        // Where this band is in the frame's shaped runs (M50/T50.3).
        let mut cursor = 0usize;
        for (index, c) in list.cmds.iter().enumerate() {
            // **A non-finite value draws nothing** (M98/T98.33, Q11): a
            // command built directly or decoded from the wire is not
            // trusted to have come through the builders. A clip is never
            // refused; `ClipStack::push` opens it empty. Culled before it is
            // refused ([`raster::skips`], M101/T101.8): a command outside the
            // clip draws nothing either way.
            if raster::skips(c, clip.as_slice()) {
                continue;
            }
            match c {
                Cmd::Rect { rect, color } => {
                    if let Some(r) = clipped(*rect, clip.as_slice()) {
                        self.fill(r, *color);
                    }
                }
                Cmd::RoundedRect { rect, color, radius } => {
                    if let Some(r) = clipped(*rect, clip.as_slice()) {
                        // Corners are rounded against the *original*
                        // rect and the fill is limited to the clipped
                        // one, so a clipped card does not square off.
                        self.fill_rounded_within(*rect, r, *color, *radius);
                    }
                }
                Cmd::StrokedRect { rect, color, radius, width } => {
                    if let Some(r) = clipped(*rect, clip.as_slice()) {
                        // Same split as `RoundedRect`: the ring is
                        // computed against the original box and written
                        // only inside the clipped one, so a clipped
                        // border does not square off at the clip edge.
                        self.stroke_rounded_within(*rect, r, *color, *radius, *width);
                    }
                }
                Cmd::Glass { rect, radius, material } => {
                    if let Some(r) = clipped(*rect, clip.as_slice()) {
                        self.glass_within(*rect, r, *radius, *material);
                    }
                }
                Cmd::Shadow { rect, color, radius, spread, offset } => {
                    let reach =
                        [rect[0] - spread, rect[1] - spread, rect[2] + spread, rect[3] + spread];
                    if let Some(r) = clipped(reach, clip.as_slice()) {
                        self.shadow_within(*rect, r, *color, *radius, *spread, *offset);
                    }
                }
                // `line_height` reaches the glyphs through `prepare`, which
                // shaped this run already; the block-glyph path below draws
                // one line and has no pitch to apply.
                Cmd::Text { rect, text, size, weight, line_height: _, look: _, color } => {
                    // Cull the run before shaping it.
                    //
                    // Every other arm of this match tests `clipped` first
                    // and skips; text did not, so a run outside the damage
                    // rect was still shaped and rasterised and only its
                    // *glyphs* were clipped, one at a time. On a 3000-row
                    // list that is 3000 shaping calls per frame for the ~40
                    // rows a 800 px viewport can show — measured at 7.3 ms a
                    // frame before this check and 0.16 ms after
                    // (`docs/results-competitive.md`).
                    //
                    // On the bare rect: the run is drawn clipped to it
                    // (below, M91/R-close-2), so a run whose rect misses
                    // the clip draws nothing. It was padded by one em while
                    // a glyph's overhang (an italic tail, a wide bearing)
                    // was drawn outside the rect.
                    //
                    // **Per run, so it bounds nothing about a long run**: a
                    // run that meets the damage is shaped and rasterised
                    // whole, and its glyphs are clipped one by one below. A
                    // widget with a lot of text paints it as several runs —
                    // `TextArea` one per visible line since M45/T45.11,
                    // `RichText` one per word — so that this cull has
                    // something to cull.
                    if clipped(*rect, clip.as_slice()).is_none() {
                        continue;
                    }
                    let s = list.str_of(*text);
                    // **A run paints inside its own rect** (M91, R-close-2,
                    // D11): the rect is one more clip, for this run only. A
                    // label given less height than its text drew its later
                    // lines below its box, where `Recording` damages
                    // nothing, so changing the text left them on screen.
                    let run = clip.with(*rect);
                    let clip = run.as_slice();
                    if let Some(font) = font {
                        self.draw_run(font, index as u32, &mut cursor, rect, *color, clip);
                        continue;
                    }
                    let _ = weight;
                    let advance = size * 0.5;
                    for (k, ch) in s.chars().enumerate() {
                        if ch == ' ' {
                            continue;
                        }
                        let x = rect[0] + k as f32 * advance;
                        if x + advance > rect[2] {
                            break; // clipped by the node's own box
                        }
                        // One block per glyph, inset so runs stay legible.
                        let g = [x + 0.5, rect[1] + 2.0, x + advance - 0.5, rect[1] + size - 2.0];
                        if let Some(r) = clipped(g, clip) {
                            self.fill(r, *color);
                        }
                    }
                }
                Cmd::Line { a, b, width, color } => {
                    // **`DisplayList::line`'s rule, for a raw list too**
                    // (M91/T91.68, R-wgpu-14): a width that is not
                    // positive -- NaN, zero, negative -- draws nothing.
                    // Until then a zero-width horizontal line had no box
                    // and drew nothing, and a diagonal one, whose box has
                    // area, drew `stroke_line`'s half-pixel hairline.
                    if width.is_nan() || *width <= 0.0 {
                        continue;
                    }
                    // Culled by the box it inks, not by `width / 2`: under
                    // a pixel wide that dropped its feather from a partial
                    // redraw (M94d, R-h-close-52).
                    if clipped(raster::line_box(*a, *b, *width), clip.as_slice()).is_some() {
                        self.stroke_line(*a, *b, *width, *color, clip.as_slice());
                    }
                }
                Cmd::Gradient { rect, stops, kind, geom, corner } => {
                    if let Some(r) = clipped(*rect, clip.as_slice()) {
                        self.fill_gradient(*rect, r, *stops, *kind, *geom, *corner);
                    }
                }
                Cmd::Image { rect, id, tint, frame } => {
                    // Culled before anything is fetched, like every
                    // other command and like text since the 46x fix
                    // (`docs/results-competitive.md` §6.1).
                    let Some(r) = clipped(*rect, clip.as_slice()) else { continue };
                    let Some(src) = images else { continue };
                    // A missing asset draws nothing rather than taking
                    // the frame down: `ImageSource` returns `Option` for
                    // exactly that. Each command is resolved at its own
                    // frame (M84/T84.2), so one id at two frames in one
                    // list draws both.
                    let Some((iw, ih, px)) = src.image(*id, *frame) else { continue };
                    // `byte_len`, not a bare product: on a 32-bit target
                    // that wraps, and a short slice passes (M92/T92.48).
                    if iw == 0 || ih == 0 || crate::image::byte_len(iw, ih).is_none_or(|n| px.len() < n) {
                        continue;
                    }
                    self.blit_image(*rect, r, iw, ih, px, *tint);
                }
                Cmd::Path { rect, els, fill, stroke, width } => {
                    let Some(r) = clipped(*rect, clip.as_slice()) else { continue };
                    // A range outside the store draws nothing: a list from
                    // `DisplayList::path` cannot hold one, and `wire::decode`
                    // refuses one, but a renderer does not trust either.
                    let (at, n) = (els.0 as usize, els.1 as usize);
                    let Some(els) = list.paths.get(at..at + n) else { continue };
                    self.path_within(els, *rect, r, *fill, *stroke, *width);
                }
                Cmd::PushClip { rect } => clip.push(*rect),
                Cmd::PopClip => {
                    // Never pop the damage scope: it is not part of the
                    // list's own balance, and an unbalanced list (which
                    // `tests/paint_containment.rs` forbids, but a
                    // renderer must not trust) would otherwise let a
                    // later command paint outside the region.
                    // Never pop the band scope: it is not part of the
                    // list's own balance, and an unbalanced list (which
                    // `tests/paint_containment.rs` forbids, but a
                    // renderer must not trust) would otherwise let a
                    // later command paint outside this strip's rows.
                    // `ClipStack::pop` keeps the floor itself — slot 0
                    // is the band, never popped — and closes a scope
                    // folded past the eighth before a slotted one;
                    // `pop_in` re-derives the fold from the scopes still
                    // open, so a sibling of a closed deep scope is not
                    // clipped to it (M100/T100.10, R-o-critic-1).
                    clip.pop_in(&list.cmds, index);
                }
                // **A shader bracket is a clip here** (M83/T83.3,
                // `docs/plan-gpu-extension.md`): the canvas runs no shader,
                // so it draws the fallback recorded inside the bracket,
                // clipped to the shader's rect. The end pops it, with
                // `PopClip`'s floor.
                #[cfg(fulgurite_shader)]
                Cmd::Shader { rect, .. } => clip.push(*rect),
                #[cfg(fulgurite_shader)]
                Cmd::ShaderEnd => clip.pop_in(&list.cmds, index),
            }
        }
    }
}

impl Canvas {
    /// **The bytes of a `width × height` canvas, or `None` over
    /// `u32::MAX`** -- M92/T92.48 (R-g-robust-7).
    ///
    /// The bound is the canvas's own and not the target's: the raster's
    /// index products (`(row * width + x) * 4`) are `u32`, and they
    /// cannot wrap because no canvas is larger than this. Until then
    /// [`Canvas::new`] multiplied in `u32` and [`Canvas::resize`] in
    /// `usize`, so `new(65536, 16384)` was a canvas of that size holding
    /// no pixels on every target (release; an unnamed overflow in debug),
    /// and `resize(32768, 32768)` the same on a 32-bit one.
    pub fn byte_len(width: u32, height: u32) -> Option<usize> {
        let n = (width as u64).checked_mul(height as u64)?.checked_mul(4)?;
        if n > u32::MAX as u64 {
            return None;
        }
        usize::try_from(n).ok()
    }

    /// [`Canvas::byte_len`], or the panic both constructors refuse with.
    #[track_caller]
    fn byte_len_or_refuse(width: u32, height: u32) -> usize {
        match Self::byte_len(width, height) {
            Some(n) => n,
            None => panic!("a canvas of {width} x {height} is over the 4,294,967,295 bytes a canvas can index"),
        }
    }

    /// A canvas of `width × height`, every byte 255.
    ///
    /// # Panics
    ///
    /// When the canvas would be over `u32::MAX` bytes
    /// ([`Canvas::byte_len`]), before anything is allocated.
    #[track_caller]
    pub fn new(width: u32, height: u32) -> Self {
        Canvas {
            width,
            height,
            pixels: vec![255; Self::byte_len_or_refuse(width, height)],
            glass: GlassScratch::default(),
            paths: PathScratch::default(),
            #[cfg(feature = "threads")]
            bands: Vec::new(),
            paint: None,
            text: TextState::default(),
            images: None,
            #[cfg(feature = "raster-counters")]
            per_pixel: false,
        }
    }

    /// A canvas that draws real glyphs, through a painter of `fonts`
    /// ([`Fonts::painter`](crate::fonts::Fonts::painter)).
    ///
    /// The fonts object and not a font stack since M92/T92.16: anything
    /// that hands out a `TextPaint` draws here. Whatever measures the
    /// frames this canvas draws must come from the same object
    /// ([`Fonts::measurer`](crate::fonts::Fonts::measurer)), or a run is
    /// drawn into a box measured for another face.
    #[cfg(feature = "session")]
    pub fn with_font(width: u32, height: u32, fonts: &dyn crate::fonts::Fonts) -> Self {
        Self::with_painter(width, height, fonts.painter())
    }

    /// A canvas that draws text through `paint` — the door for a painter
    /// that comes from no fonts object, and the whole of the canvas's text
    /// seam (M92/T92.16): `fixtures/text-paint` draws a baked face in
    /// flash through it.
    pub fn with_painter(width: u32, height: u32, paint: Box<dyn TextPaint + Send + Sync>) -> Self {
        let mut c = Self::new(width, height);
        c.paint = Some(paint);
        c
    }

    /// **Draw text with `fonts` from the next frame on, or with the block
    /// stand-in when there is none** — M81/T81.4: how a window's software
    /// backend follows a swap that changed the program's fonts or its
    /// `Program::shaping` (`Backend::set_font`). The kept placements and
    /// the glyph cache go with the old painter: a key is only promised its
    /// coverage by the painter that placed it, and a placement is one
    /// painter's layout. What is already on the canvas is not redrawn
    /// here; the caller repaints all.
    ///
    /// **`None` is a value** (M92/T92.16, R-g-close-17): a session whose
    /// source resolves to no face measures with the block stand-in, and a
    /// canvas that could only be handed a stack kept drawing the old
    /// one's glyphs into those boxes.
    #[cfg(feature = "session")]
    pub fn set_font(&mut self, fonts: Option<&dyn crate::fonts::Fonts>) {
        self.set_painter(fonts.map(|f| f.painter()));
    }

    /// `Canvas::set_font` (behind `session`), for a painter that comes
    /// from no fonts object.
    pub fn set_painter(&mut self, paint: Option<Box<dyn TextPaint + Send + Sync>>) {
        self.paint = paint;
        // take: a new painter makes every kept run stale; a configuration call, not a frame
        self.text = TextState::default();
    }

    /// Whether this canvas draws real glyphs: `false` is the block
    /// stand-in.
    pub fn has_font(&self) -> bool {
        self.paint.is_some()
    }

    /// What this canvas's kept placements have done, and the bytes they
    /// take now — M92/T92.15 ([`crate::glyphs::RunStats`]).
    pub fn kept_run_stats(&self) -> crate::glyphs::RunStats {
        self.text.kept.stats()
    }

    /// What this canvas's glyph cache has done — M50/T50.2. `uncached`
    /// is the count to watch: it must read 0 once a screen is warm
    /// ([`crate::glyphs::CacheStats`]).
    pub fn glyph_cache_stats(&self) -> crate::glyphs::CacheStats {
        self.text.cache.stats()
    }

    /// Give this canvas's glyph cache room for `entries` glyphs and
    /// `bytes` of coverage — M92/T92.71 (R-g-text-7). Until called it
    /// holds 4,096 glyphs and 2 MiB, reserved whole on first use; a frame
    /// that needs more empties it in the middle of the frame and every
    /// frame after, which `glyph_cache_stats` reports as `resets` and
    /// `fallbacks`. The cache is emptied and sized again on its next use.
    /// A window's canvas is given one by building it in
    /// `Program::renderer_with`'s factory, which the window then presents.
    pub fn set_glyph_capacity(&mut self, entries: usize, bytes: usize) {
        self.text.cache.set_capacity(entries, bytes);
    }

    /// Resize the pixel buffer **in place**, keeping everything else.
    ///
    /// **A method rather than a fresh `Canvas`, and that is the point.**
    /// `fulgurite-winit`'s `sync_size` used to do `*canvas =
    /// Canvas::new(w, h)`, which silently dropped every other field —
    /// and the moment one of those fields carried something a caller had
    /// installed, that became a bug nobody could see: `Config::images`
    /// reached the canvas at startup, the first frame resized it because
    /// a window manager had clamped the window, and the wallpaper
    /// vanished on both backends. A whole-struct replacement is a field
    /// list that nobody wrote down and the compiler will not check.
    ///
    /// Cheap and idempotent when the size has not changed.
    ///
    /// **Exact growth, and memory given back** — M50/T50.6, R8-F7. This
    /// cleared the `Vec` and `resize`d it, so a grow past capacity took
    /// `Vec`'s amortised doubling — one pixel wider at 4K reserved a second
    /// 4K frame, 66 MB for 33 — and nothing ever shrank it. Now a grow past
    /// capacity reserves exactly the new length, a shrink below half the
    /// capacity gives the rest back, and anything else reuses the buffer in
    /// place, so a drag of a pixel or two allocates only when it passes the
    /// largest size it has held. Both reallocating paths drop the old
    /// buffer before taking the new one: the old pixels are about to be
    /// overwritten, so copying them would be waste and holding both would
    /// double the peak. `tests/alloc_gate.rs`
    /// `resizing_the_canvas_grows_exactly_and_gives_memory_back` holds all
    /// three. A resize is not the steady state (`docs/results-allocation.md`).
    ///
    /// softbuffer keeps its own buffer, whose growth is outside this crate.
    ///
    /// # Panics
    ///
    /// As [`Canvas::new`], with the canvas left as it was.
    #[track_caller]
    pub fn resize(&mut self, width: u32, height: u32) {
        if (self.width, self.height) == (width, height) {
            return;
        }
        let n = Self::byte_len_or_refuse(width, height);
        self.width = width;
        self.height = height;
        self.text.kept.resized();
        let cap = self.pixels.capacity();
        if n > cap || n < cap / 2 {
            // take: past the kept capacity, or under half of it, the buffer is sized again on purpose
            self.pixels = Vec::new();
            self.pixels.reserve_exact(n);
        } else {
            self.pixels.clear();
        }
        self.pixels.resize(n, 255);
    }

    /// Copy the frame into a `0RGB` `u32` buffer — softbuffer's format.
    /// Lives here rather than in the shell binding so it is compiled
    /// with the rasteriser's optimisation level: in the example it was
    /// 2 ms of a 3 ms frame.
    pub fn blit_0rgb(&self, dst: &mut [u32]) {
        // **The swizzle is lane-uniform arithmetic, not a shuffle**
        // (M17/T17.2, `docs/results-simd.md`). RGBA little-endian is
        // `R | G<<8 | B<<16 | A<<24`; `0RGB` is `B | G<<8 | R<<16`. So
        // the conversion is three masks, two shifts and two ors — all
        // `u32` ops that vectorise eight lanes wide with no
        // deinterleaving, which is what made this one tractable when
        // the blend was not.
        //
        // T17.0 tried it four pixels at a time with `from_le_bytes` and
        // moved the needle 1.06x; the *same arithmetic* written scalar
        // is actually 0.94x, i.e. slower. It is the vector width that
        // pays here, not the spelling.
        #[cfg(feature = "simd")]
        {
            #[cfg(feature = "raster-counters")]
            VECTOR[0].fetch_add(1, core::sync::atomic::Ordering::Relaxed);
            use wide::u32x8;
            let (m_r, m_g, m_b) = (
                u32x8::splat(0x0000_00FF),
                u32x8::splat(0x0000_FF00),
                u32x8::splat(0x00FF_0000),
            );
            let mut d8 = dst.chunks_exact_mut(8);
            let mut s32 = self.pixels.chunks_exact(32);
            for (dq, sq) in (&mut d8).zip(&mut s32) {
                let mut arr = [0u32; 8];
                for (k, a) in arr.iter_mut().enumerate() {
                    *a = u32::from_le_bytes([
                        sq[k * 4],
                        sq[k * 4 + 1],
                        sq[k * 4 + 2],
                        sq[k * 4 + 3],
                    ]);
                }
                let v = u32x8::from(arr);
                let r: u32x8 = ((v & m_r) << 16) | (v & m_g) | ((v & m_b) >> 16);
                dq.copy_from_slice(&r.to_array());
            }
            let tail_src = s32.remainder();
            for (d, px) in d8.into_remainder().iter_mut().zip(tail_src.chunks_exact(4)) {
                *d = u32::from_le_bytes([px[2], px[1], px[0], 0]);
            }
        }
        #[cfg(not(feature = "simd"))]
        for (d, px) in dst.iter_mut().zip(self.pixels.chunks_exact(4)) {
            *d = u32::from_le_bytes([px[2], px[1], px[0], 0]);
        }
    }

    /// [`Canvas::blit_0rgb`] for one region — the rows a partial
    /// redraw touched. `dst` is the whole surface, not the region: the
    /// stride is the canvas width either way.
    pub fn blit_0rgb_within(&self, dst: &mut [u32], r: [f32; 4]) {
        blit_0rgb_within(&self.pixels, self.width, self.height, dst, r);
    }

    /// Portable pixmap — no image dependency, and any viewer opens it.
    pub fn to_ppm(&self) -> Vec<u8> {
        let mut out = format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
        for px in self.pixels.chunks_exact(4) {
            out.extend_from_slice(&px[..3]);
        }
        out
    }

    /// Fraction of pixels that are not the clear colour — a cheap
    /// "something was drawn" assertion for headless tests.
    pub fn ink_fraction(&self, clear: Color) -> f32 {
        let mut inked = 0usize;
        for px in self.pixels.chunks_exact(4) {
            if px[0] != clear.0 || px[1] != clear.1 || px[2] != clear.2 {
                inked += 1;
            }
        }
        inked as f32 / (self.width * self.height) as f32
    }
}

impl Canvas {
    /// Render only what falls inside `damage`.
    ///
    /// Every command is still walked, in order, and every command whose
    /// ink reaches the region is drawn — clipped to it. That is what
    /// makes the result identical to a full render of the same list:
    /// overlap is resolved by paint order exactly as before, and a card's
    /// shadow *is* repainted where it lies under a changed label,
    /// because it intersects. Skipping a command that intersects, or
    /// drawing them out of order, is what a per-node retained list would
    /// have to get right; walking the list does not have the problem.
    ///
    /// The clip stack is honoured throughout: `damage` is pushed as the
    /// outermost scope, so a command cannot escape it any more than it
    /// can escape a scroller.
    /// How many band workers a render of `damage` would use — 1 meaning
    /// "this frame will not be split at all".
    ///
    /// **This exists so a threading test can assert its own setup**, and
    /// it was added because one could not. `tests/banded.rs` claimed its
    /// five sizes were "large enough to cross the splitter's threshold
    /// at every one of them" and **six of its ten cases never split** —
    /// they compared a single-band render with itself across two builds,
    /// which is `AGENT.md`'s first vacuous shape and the seventh
    /// instance of it found on this repository. The claim was wrong by a
    /// factor of two: `workers_for` returns `px / 250_000`, so the
    /// threshold to *split* is 500 000 px, not the 250 000 floor.
    ///
    /// Always 1 without `threads`, which is the truth for that build.
    /// [`Canvas::bands_for`], but for a specific list — 1 when the list
    /// contains a backdrop filter, which cannot be banded (M19/T19.5), or
    /// an image, which a band is not handed a store for (M92/T92.65).
    ///
    /// Exists so `tests/banded.rs` can **assert** the decline rather
    /// than infer it from pixels that happen to match. Shares
    /// `unbandable` with the splitter, so the predicate a test pins
    /// cannot drift from the decision the renderer makes.
    pub fn bands_for_list(&self, list: &DisplayList, damage: Option<[f32; 4]>) -> usize {
        if unbandable(list) {
            return 1;
        }
        self.bands_for(damage)
    }

    pub fn bands_for(&self, damage: Option<[f32; 4]>) -> usize {
        #[cfg(feature = "threads")]
        {
            let (_, _, rows) = self.band_rows(damage);
            let w = self.workers_for_damage(damage);
            if w < 2 || rows < 2 || (self.width * 4) == 0 {
                1
            } else {
                w
            }
        }
        #[cfg(not(feature = "threads"))]
        {
            let _ = damage;
            1
        }
    }

    /// How many strips a banded render of `damage` queues for its
    /// [`Canvas::bands_for`] workers (`strip_rows_for`), and 1 when it
    /// does not band. For `tests/alloc_gate_threads.rs`, which prints it
    /// beside the allocation count it bounds (M91/T91.33): a per-strip
    /// allocation scales with this, a per-worker one with `bands_for`.
    pub fn strips_for(&self, damage: Option<[f32; 4]>) -> usize {
        #[cfg(feature = "threads")]
        {
            let workers = self.bands_for(damage);
            if workers < 2 {
                return 1;
            }
            let (_, _, rows) = self.band_rows(damage);
            rows.div_ceil(strip_rows_for(rows, workers))
        }
        #[cfg(not(feature = "threads"))]
        {
            let _ = damage;
            1
        }
    }

    pub fn render_within(&mut self, list: &DisplayList, damage: [f32; 4]) {
        self.render_impl(list, Some(damage), None, None);
    }

    /// [`Canvas::render_within`], resolving each image through `app` —
    /// the frame's store (`FrameSource::images`) — before
    /// [`Canvas::images`], the window's (M84/T84.6,
    /// [`crate::image::ImageChain`]). What every present of a session's
    /// frame calls: `Offscreen` and the window's software surface.
    pub fn render_within_from(
        &mut self,
        list: &DisplayList,
        damage: [f32; 4],
        app: Option<&dyn fulgurite::ImageSource>,
    ) {
        self.render_impl(list, Some(damage), app, None);
    }

    /// Fill the whole surface.
    pub fn clear(&mut self, c: Color) {
        fill_px(&mut self.pixels, [c.0, c.1, c.2, c.3]);
    }

    /// Clear only `r`. A partial redraw clears the region it is about
    /// to repaint and leaves the rest of the frame standing — clearing
    /// the whole surface first would make the "partial" half pointless.
    pub fn clear_within(&mut self, r: [f32; 4], c: Color) {
        self.whole().clear_within(r, c);
    }

    /// The whole surface as one band.
    fn whole(&mut self) -> Surface<'_> {
        Surface {
            px: &mut self.pixels,
            width: self.width,
            y0: 0,
            rows: self.height as i64,
            glass: &mut self.glass,
            paths: &mut self.paths,
            text: &self.text,
            #[cfg(feature = "raster-counters")]
            per_pixel: self.per_pixel,
        }
    }

    fn render_impl(
        &mut self,
        list: &DisplayList,
        damage: Option<[f32; 4]>,
        app: Option<&dyn fulgurite::ImageSource>,
        lent: Option<&mut (dyn TextPaint + Send + Sync)>,
    ) {
        // The painter leaves `self` for the frame, as the image store does
        // below: placing needs it `&mut` while the canvas is borrowed, and
        // the bands then share it. A painter the frame lends
        // (`Scene::text`, M92/T92.46) is drawn through in place of the
        // canvas's own; `TextState::prepare` drops what was kept under
        // another painter's generation.
        let mut own = self.paint.take();
        let mut paint: Option<&mut (dyn TextPaint + Send + Sync)> = match lent {
            Some(l) => Some(l),
            None => fulgurite::display::lend_text(own.as_deref_mut()),
        };
        // Shape every visible run once, here, before any band draws
        // (M50/T50.3). The outer clip is the one the whole-surface band
        // starts with, which contains every strip's: **the damage snapped
        // outward, as `Surface::render` snaps it** (M94d, R-h-close-50).
        // Taken as given, a run ending at x = 5.3 was not shaped for a
        // region starting at 5.6, while the band cleared column 5 and
        // admitted the run, found no placements and drew nothing there.
        if let Some(f) = paint.as_deref_mut() {
            let (w, h) = (self.width as f32, self.height as f32);
            let outer = match damage {
                Some(d) => {
                    let d = snap_out(d);
                    [d[0].max(0.0), d[1].max(0.0), d[2].min(w), d[3].min(h)]
                }
                None => [0.0, 0.0, w, h],
            };
            self.text.prepare(list, outer, f);
        }
        // The frame's store first, then the window's (M84/T84.6). `None`
        // when neither is there, so a frame without images still threads.
        let window = self.images.take();
        {
            let chain = crate::image::ImageChain { app, window: window.as_deref() };
            let images: Option<&dyn fulgurite::ImageSource> = if chain.is_empty() { None } else { Some(&chain) };
            #[cfg(feature = "threads")]
            let split = self.render_banded(list, damage, paint.as_deref());
            #[cfg(not(feature = "threads"))]
            let split = false;

            if !split {
                let mut band = self.whole();
                band.render(list, damage, paint.as_deref(), images);
            }
        }
        self.images = window;
        self.paint = own;
    }

    /// Rasterise the damaged rows across threads, one band each — T17.4.
    ///
    /// Returns whether it did; `false` means the caller should render
    /// the ordinary way. Refusing is the common case and is not a
    /// failure: below the threshold a thread costs more to wake than the
    /// rows cost to draw.
    ///
    /// **Byte-identical to the single band by construction.** Bands own
    /// The absolute row range a render of `damage` would touch, and its
    /// height. Shared by the splitter and by [`Canvas::bands_for`], so
    /// the predicate a test asserts on cannot drift from the decision
    /// the renderer makes.
    #[cfg(feature = "threads")]
    fn band_rows(&self, damage: Option<[f32; 4]>) -> (usize, usize, usize) {
        let h = self.height as i64;
        let area = damage.unwrap_or([0.0, 0.0, self.width as f32, self.height as f32]);
        let y_lo = (area[1].floor() as i64).clamp(0, h) as usize;
        let y_hi = (area[3].ceil() as i64).clamp(0, h) as usize;
        (y_lo, y_hi, y_hi.saturating_sub(y_lo))
    }

    #[cfg(feature = "threads")]
    fn workers_for_damage(&self, damage: Option<[f32; 4]>) -> usize {
        workers_for(self.band_rows(damage).2 * self.width as usize)
    }

    /// disjoint rows, and each one draws *every* command whose ink
    /// reaches those rows, in list order — the same rule that makes a
    /// partial redraw equal a full one. Nothing is skipped and nothing
    /// is reordered, so there is no interleaving for two threads to get
    /// wrong.
    ///
    /// **It allocates, and exactly this much: `std::thread::scope`'s 3 per
    /// worker plus 1, on the frame thread** — a recorded budget, not a
    /// zero (M50/T50.4, `docs/results-allocation.md`). The workers' own
    /// code allocates nothing: text arrives shaped and cached from the
    /// frame thread (T50.3). A persistent pool would remove the spawns,
    /// but without `unsafe` it cannot borrow this frame's list or rows and
    /// must copy the rows out and back — 615 µs a frame at 1080p against a
    /// 216 µs banded frame (`benches --bin banded_pool`).
    /// `tests/alloc_gate_threads.rs` holds both halves.
    #[cfg(feature = "threads")]
    fn render_banded(
        &mut self,
        list: &DisplayList,
        damage: Option<[f32; 4]>,
        font: Option<&(dyn TextPaint + Send + Sync)>,
    ) -> bool {
        // `&dyn ImageSource` carries no `Sync` bound, so a frame that
        // draws an image renders on one thread. Adding the bound would
        // change a core trait, and images are not what a large repaint is
        // made of. **The frame's list decides, not the store's presence**
        // (M92/T92.65, R-g-raster-2): with a store registered -- the
        // window's, or the frame's since M84/T84.6 (`ImageChain`) -- every
        // frame ran on one thread, whether or not it drew an image; a 1080p
        // frame of 120 cards read 4.47 ms on one thread against 1.08
        // banded (`docs/results-wide-stores.md`, "The smaller costs"). A
        // banded frame draws no image, so its bands are handed no store
        // and the splitter is not handed one either.
        // **A backdrop filter cannot run in a band** — M19/T19.5.
        //
        // A band owns disjoint rows and that is the whole safety
        // argument; `Cmd::Glass` captures a source region reaching
        // `3σ + 4` px past the panel on every side, into rows another
        // worker owns and is concurrently writing.
        //
        // The plan's T19.5 was to segment the command list at glass
        // boundaries and join between segments, reconstructing the clip
        // stack at each. Not built, and `docs/results-glass.md` §7 has
        // the measurement that decided it: a toolbar-sized panel is
        // 0.42 ms in total, so segmentation, a clip prefix per boundary
        // and a per-segment worker count buy nothing at the size a panel
        // actually is. The condition to revisit is a panel of a few
        // hundred thousand pixels, which §2 prices at 5 ms and up.
        //
        // `tests/banded.rs` asserts the decline through
        // [`Canvas::bands_for_list`], so this cannot silently start
        // threading.
        if unbandable(list) {
            return false;
        }
        let stride = (self.width * 4) as usize;
        if stride == 0 {
            return false;
        }
        let (y_lo, y_hi, rows) = self.band_rows(damage);

        let workers = self.workers_for_damage(damage);
        if workers < 2 || rows < 2 {
            return false;
        }
        let strip_rows = strip_rows_for(rows, workers);
        let width = self.width;
        if self.bands.len() < workers {
            self.bands.resize_with(workers, Default::default);
        }
        let text = &self.text;
        #[cfg(feature = "raster-counters")]
        let per_pixel = self.per_pixel;
        let slice = &mut self.pixels[y_lo * stride..y_hi * stride];

        // **A shared queue, not a fixed partition** -- M17/T17.5.
        //
        // T17.4 gave each thread one equal band, and the frame then ran
        // at the speed of the slowest *core*: 8 bands beat 32 on the
        // reference machine because past the performance cores the
        // extras landed somewhere slower and everyone waited at the
        // barrier. A cap of 8 fixed that for one CPU and would be the
        // wrong number on anybody else's.
        //
        // Over-decomposing and letting workers pull the next strip needs
        // to know nothing about the machine, and fixes the other
        // imbalance too: a strip containing a shadow costs far more than
        // an empty one, and a fixed partition cannot know which is which
        // either.
        //
        // Safe, with no `unsafe` and no dependency. `chunks_mut` proves
        // the strips disjoint; taking one out of the iterator *moves*
        // the `&mut`, so ownership transfers to the worker and nothing
        // aliases. A `Mutex` over the iterator is the whole protocol --
        // per-thread deques and a steal handshake are for tasks that
        // spawn subtasks, and these do not.
        let queue = std::sync::Mutex::new(slice.chunks_mut(strip_rows * stride).enumerate());

        std::thread::scope(|sc| {
            for (scratch, paths) in self.bands.iter_mut().take(workers) {
                let queue = &queue;
                sc.spawn(move || {
                    #[cfg(feature = "raster-counters")]
                    IN_WORKER.with(|w| w.set(true));
                    loop {
                        // Held only long enough to take a strip, never while
                        // drawing one.
                        let next = queue.lock().map(|mut q| q.next()).unwrap_or(None);
                        let Some((k, chunk)) = next else { break };
                        #[cfg(feature = "raster-counters")]
                        STRIPS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                        let y0 = (y_lo + k * strip_rows) as i64;
                        let nrows = (chunk.len() / stride) as i64;
                        // **One scratch per worker, kept across frames.**
                        // A `Canvas`'s own buffers cannot be shared across
                        // threads, so each worker borrows its own pair
                        // from `Canvas::bands` for the scope, and reuses it
                        // for every strip it takes (M91/T91.33). It was
                        // built here, per strip, which the comment called
                        // "one per band" -- a path allocated in every strip
                        // it crossed.
                        let mut band = Surface {
                            px: chunk,
                            width,
                            y0,
                            rows: nrows,
                            glass: &mut *scratch,
                            paths: &mut *paths,
                            text,
                            #[cfg(feature = "raster-counters")]
                            per_pixel,
                        };
                        band.render(list, damage, font, None);
                    }
                });
            }
        });
        // **Every worker's scratch as large as the largest** -- R-k-close-19.
        // Which strips a worker draws is the scheduler's choice, so a
        // worker that drew only light strips, or none, could be handed the
        // heaviest one many frames later and grow its own scratch then: a
        // steady screen allocating in a band worker whenever the machine
        // was busy (`tests/alloc_gate_threads.rs` failed 10 runs of 60
        // under twice the core count of busy loops). Raised here, on the
        // frame thread, a buffer grows only when the pool's largest does.
        level_scratch(&mut self.bands[..workers]);
        true
    }

}

/// A damage region grown outward to whole pixels: what a partial redraw
/// clears and draws (M57/D6), and what the frame shapes its runs for
/// before any band draws (M94d, R-h-close-50) -- one function, so the
/// two cannot disagree about which pixels a region holds. The GPU's
/// `snap_out` is the same rule.
#[inline]
fn snap_out(d: [f32; 4]) -> [f32; 4] {
    [d[0].floor(), d[1].floor(), d[2].ceil(), d[3].ceil()]
}

/// **What a window's software backend and `Offscreen` present through**
/// (M92/T92.46): each damage region is cleared to the scene's page and
/// redrawn, clipped to it, with the scene's image store asked before
/// [`Canvas::images`] and the scene's text painter used in place of the
/// canvas's own.
///
/// The canvas keeps its own size: `Scene::width` and `height` are not
/// read, and a caller resizes with [`Canvas::resize`].
impl Renderer for Canvas {
    fn render_scene(&mut self, mut scene: Scene<'_>) {
        // The whole target is one unclipped pass, as `render` always was
        // (and its bands are split as a full frame's are).
        if scene.damage == Damage::All {
            if let Some(page) = scene.page {
                self.clear(page);
            }
            self.render_impl(scene.list, None, scene.images, scene.text);
            return;
        }
        let viewport = [0.0, 0.0, self.width as f32, self.height as f32];
        for area in scene.damage.regions(viewport) {
            if let Some(page) = scene.page {
                self.clear_within(area, page);
            }
            // Re-borrowed per region: a `&mut` cannot be handed out twice.
            let text = fulgurite::display::lend_text(scene.text.as_deref_mut());
            self.render_impl(scene.list, Some(area), scene.images, text);
        }
    }
}

#[cfg(all(feature = "threads", feature = "raster-counters"))]
thread_local! {
    /// Set as a band worker's closure starts — M50/T50.4.
    static IN_WORKER: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Strips band workers have drawn in this process — M92/T92.65
/// (R-g-raster-2). `tests/banded.rs` reads it around one render, so "a
/// band worker ran" is a count and not an inference from pixels, which
/// are the same either way. Test-only (`raster-counters`).
#[cfg(all(feature = "threads", feature = "raster-counters"))]
pub fn band_strips_drawn() -> u64 {
    STRIPS.load(core::sync::atomic::Ordering::Relaxed)
}

#[cfg(all(feature = "threads", feature = "raster-counters"))]
static STRIPS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// Whether the calling thread is running a band worker's own code — for
/// `tests/alloc_gate_threads.rs`'s allocator, which must tell a worker's
/// allocations from the ones `std` makes starting the thread (its
/// stack-overflow handler's thread registry, a `BTreeMap` whose node
/// splits land on a spawned thread now and then). Test-only
/// (`raster-counters`).
#[cfg(all(feature = "threads", feature = "raster-counters"))]
pub fn in_band_worker() -> bool {
    IN_WORKER.try_with(|w| w.get()).unwrap_or(false)
}

/// Times each `simd` vector branch ran: `blit_0rgb`, `blit_run`,
/// `shadow_run` — M50/T50.5, R18-F10.
#[cfg(all(feature = "simd", feature = "raster-counters"))]
static VECTOR: [core::sync::atomic::AtomicU64; 3] = [const { core::sync::atomic::AtomicU64::new(0) }; 3];

/// How many times each `simd` vector branch has run in this process:
/// `[blit_0rgb, blit_run, shadow_run]` — M50/T50.5, R18-F10.
///
/// **A counter, not a constant**, because the vector code is chosen only
/// by `#[cfg]` and the scalar path produces the same pixels: compiling a
/// branch out (the review's I8, gating it on a target feature the default
/// target lacks) left every byte-identity test green. A `const` beside the
/// branch would have its own `cfg` and stay true; this increments inside
/// the branch, so a branch that is not compiled reads 0. Zeros without
/// `simd`. Test-only (`raster-counters`): the shipped `simd` build has no
/// counter in its hot loop.
#[cfg(feature = "raster-counters")]
pub fn vector_path_counts() -> [u64; 3] {
    #[cfg(feature = "simd")]
    {
        let r = core::sync::atomic::Ordering::Relaxed;
        [VECTOR[0].load(r), VECTOR[1].load(r), VECTOR[2].load(r)]
    }
    #[cfg(not(feature = "simd"))]
    {
        [0; 3]
    }
}

/// How many worker threads to run for `px` damaged pixels — T17.4.
///
/// **The threshold is the point, not the arithmetic.** A thread costs
/// 5–10 µs to wake, and a damaged tally frame rasterises in 12 µs, so
/// threading one is a straight loss. Only frames big enough to amortise
/// a wake-up are split; the rest take the single-band path having spent
/// one comparison deciding. 0.25 Mpx is about an eighth of a 1080p
/// surface and eight times the tally's whole damaged region.
///
/// Unlike T17.4's band count this is **not capped at 8**: with a work
/// queue a slow core simply takes fewer strips, so an extra worker
/// costs a spawn rather than stalling the frame at the barrier.
/// `FULGURITE_WORKERS` overrides it.
///
/// **Both halves of this are leaving time on the table** — measured
/// 2026-09-09 against `vello_cpu`, `docs/results-vello.md` §3. Removing
/// the `px / MIN_PX` throttle is worth 2.4x at 720p and 1.8x at 1080p;
/// lowering the floor is worth 1.9x on the tally window. The heuristic
/// counts pixels because pixels are what a band splits, and cannot see
/// that a 720p frame with 400 cards has work for sixteen workers and is
/// being given three. Not changed, because the strip height was tuned
/// against a measured re-walk cost (`docs/results-threading.md`) and the
/// two interact.
#[cfg(feature = "threads")]
fn workers_for(px: usize) -> usize {
    const MIN_PX: usize = 250_000;
    if px < MIN_PX {
        return 1;
    }
    static CAP: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let cap = *CAP.get_or_init(|| {
        std::env::var("FULGURITE_WORKERS")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|n| *n > 0)
            .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()))
    });
    cap.min(px / MIN_PX).max(1)
}

/// How tall each strip in the queue is — T17.5.
///
/// A product of two costs pulling opposite ways. **Finer strips balance
/// better**: the frame's tail is bounded by one strip rather than one
/// whole band. **Coarser strips cost less**: every strip re-walks the
/// command list, measured at 1.06x the single-strip cost at 8, 1.13x at
/// 32, 1.20x at 64 and 1.34x at 128 on a 1 633-command 4K scene
/// (`docs/results-threading.md`).
///
/// Four strips per worker bounds the imbalance to a quarter of one
/// worker's share while staying on the cheap part of that curve, and
/// never finer than 16 rows, below which the walk dominates whatever
/// the balance is worth. `FULGURITE_STRIP_ROWS` overrides it.
#[cfg(feature = "threads")]
fn strip_rows_for(rows: usize, workers: usize) -> usize {
    static OVERRIDE: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    if let Some(n) = *OVERRIDE.get_or_init(|| {
        std::env::var("FULGURITE_STRIP_ROWS")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|n| *n > 0)
    }) {
        return n.clamp(1, rows);
    }
    rows.div_ceil(workers * 4).clamp(16, rows.max(1))
}

/// The light's elevation, as the z component of a unit direction.
///
/// A constant rather than a field: only the azimuth is authorable, which
/// is why animating `Material::light` rotates a highlight around a panel
/// and cannot sweep it across the rim (`docs/plan-liquid.md` §13).
const LIGHT_Z: f32 = 0.62;

/// …and the horizontal magnitude that goes with it.
const LIGHT_XY: f32 = 0.784_599_3;

/// Boost a colour's chroma about its luma — M22/T22.0.
///
/// **Luma, not luminance.** The renderer blurs in straight, gamma-encoded
/// sRGB and never linearises; Rec.709's coefficients are *linear-light*
/// and applied to gamma bytes they over-darken blue and over-brighten
/// green. 0.299/0.587/0.114 is the convention that matches the encoding
/// actually in the buffer.
///
/// **Clamps the scale, not the channels.** `lum + (c − lum)·s` leaves
/// gamut at both ends, and clipping each channel where it happens to
/// land rotates hue: (255, 120, 20) at 1.4 becomes (255, 108, 0) and the
/// red-to-green ratio moves. Reducing `s` until every channel fits
/// desaturates gracefully instead. The search runs only when a channel
/// would actually leave gamut, because unlike everything else in T22.0
/// this applies to the whole panel and not the rim band.
fn saturate(c: [f32; 3], s: f32) -> [f32; 3] {
    if s == 1.0 {
        return c;
    }
    let lum = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
    let mut k = s;
    for v in c {
        let d = v - lum;
        if d > 0.0 {
            if lum + d * k > 255.0 {
                k = k.min((255.0 - lum) / d);
            }
        } else if d < 0.0 && lum + d * k < 0.0 {
            k = k.min(-lum / d);
        }
    }
    [lum + (c[0] - lum) * k, lum + (c[1] - lum) * k, lum + (c[2] - lum) * k]
}

/// `-1` or `+1`, and never `0` — a normal needs a direction even
/// exactly on the centre line.
#[inline]
fn sign_of(v: f32) -> f32 {
    if v < 0.0 {
        -1.0
    } else {
        1.0
    }
}

/// Whether a list cannot be banded: it holds a backdrop filter, or an
/// image (M92/T92.65).
///
/// One place, shared by the splitter and by
/// [`Canvas::bands_for_list`] — a predicate a test asserts on must be
/// the predicate the renderer decides with, or the test pins nothing.
/// The image half asked whether a *store* was registered until
/// M92/T92.65 (R-g-raster-2), which the list predicate did not, so a
/// frame with a store and no image ran on one thread while this said it
/// would band.
fn unbandable(list: &DisplayList) -> bool {
    has_glass(list) || list.cmds.iter().any(|c| matches!(c, fulgurite::Cmd::Image { .. }))
}

/// Whether a list contains a backdrop filter: the half of [`unbandable`]
/// M19/T19.5 added.
fn has_glass(list: &DisplayList) -> bool {
    list.cmds.iter().any(|c| matches!(c, fulgurite::Cmd::Glass { .. }))
}

/// SVG's box width for a Gaussian of this standard deviation.
///
/// <https://www.w3.org/TR/SVG11/filters.html#feGaussianBlurElement>:
/// `d = floor(s * 3 * sqrt(2*pi)/4 + 0.5)`.
fn box_width(sigma: f32) -> i64 {
    (sigma * 3.0 * (2.0 * core::f32::consts::PI).sqrt() / 4.0 + 0.5).floor() as i64
}

/// The standard deviation three box passes of width `d` actually
/// deliver — M19/T19.3.
///
/// A box of width `d` has variance `(d² − 1)/12`. Three of them add, and
/// the even case is the spec's: two boxes of `d` and one of `d + 1`.
fn box_sigma(d: i64) -> f32 {
    if d <= 1 {
        return 0.0;
    }
    let dd = d as f32;
    let var = if d % 2 == 1 {
        3.0 * (dd * dd - 1.0) / 12.0
    } else {
        (2.0 * (dd * dd - 1.0) + ((dd + 1.0) * (dd + 1.0) - 1.0)) / 12.0
    };
    var.sqrt()
}

/// The three `(left, right)` windows for a blur of width `d`.
///
/// **The even case is not three equal boxes**, and getting it wrong is
/// not a subtle quality difference: an even box has no centre pixel, so
/// three of them shift the image half a pixel per pass — 1.5 px in
/// total, a visible slide of the backdrop under the panel. The spec's
/// answer is two boxes of `d` centred on opposite pixel *boundaries*,
/// which is the asymmetric pair below, and one of `d + 1` centred on the
/// pixel. And the even case is the common one here: T19.3's `k` search
/// targets a per-pass sigma around 2, where `d` is 4.
pub fn box_windows(d: i64) -> [(usize, usize); 3] {
    let h = (d / 2) as usize;
    if d % 2 == 1 {
        [(h, h), (h, h), (h, h)]
    } else {
        [(h, h.saturating_sub(1)), (h.saturating_sub(1), h), (h, h)]
    }
}

/// The three `(left, right)` windows that deliver **at full resolution**
/// what this canvas's blur delivers through a downsample by `k` —
/// M91/T91.65 (R-wgpu-6). The GPU backend blurs at full resolution and
/// asks for these.
///
/// At `k == 1` they are [`box_windows`]`(d)`, the same arithmetic. Above
/// it the canvas's pipeline is three boxes of `box_windows(d)` in
/// downsampled pixels (each k² times the variance at full size), plus
/// the `k`-pixel block average of the capture (`(k² − 1)/12`) and the
/// bilinear read back (a tent of half-width `k`, `k²/6`). Scaling each
/// window by `k` instead, as the GPU did until T91.65, gives a box of
/// `2hk + 1` taps, whose variance is below k² times a `2h + 1` box's
/// and leaves out both resampling terms: 0.86 of this canvas's sigma at
/// `Material::FROSTED`. So the windows are searched for that total
/// variance: a pair of one width (symmetric when odd, the asymmetric
/// pair of [`box_windows`] when even, so their half-pixel shifts cancel)
/// and an odd third within two taps of it, the closest such sum.
/// `fulgurite-wgpu`'s `tests/glass_parity.rs` holds the result to this
/// canvas at every sigma from 4.5 to 32 by halves.
///
/// **Linear in the widths, not quadratic** (M98/T98.27, R-m-gpu-3,
/// `docs/results-costs-m98c.md`): for each `p` the third width is tried
/// only within two taps of it, which are the pairs the search visited
/// and did not skip, in the same order, so the same strict-`<` winner.
/// It visited every odd `q` up to the widest and skipped the far ones
/// after visiting them: 50.7 µs a call at σ 40, on every glass panel of
/// every frame. `tests/glass_blur.rs` holds it to that search.
///
/// **Bounded by the surface, not the blur** (M100/T100.22, R-o-gpu-1,
/// `docs/results-costs-m100.md`): `side` is the largest side of the surface
/// the windows are for. A pass whose window reaches `side - 1` taps either
/// way already covers every capture on that surface from any pixel in it,
/// and the GPU clamps each window to its capture, so no width past
/// `2 * side + 5` can change a pixel; the search stops there. Until T100.22
/// it ran to the blur's own widest window: 15 ms at σ 1e6 and 13.8 s at
/// σ 1e9 (R9), for windows every tap of which fell outside the capture.
/// [`full_res_search`] answers the same windows with the iterations the
/// search ran, which `tests/glass_blur.rs` holds to that bound.
pub fn full_res_windows(k: usize, d: i64, side: usize) -> [(usize, usize); 3] {
    full_res_search(k, d, side).0
}

/// [`full_res_windows`], with the number of `(p, q)` pairs its search
/// evaluated — the count `tests/glass_blur.rs` holds to the surface's side
/// (M100/T100.22, R-o-gpu-1).
pub fn full_res_search(k: usize, d: i64, side: usize) -> ([(usize, usize); 3], u64) {
    let win = box_windows(d);
    if k <= 1 {
        return (win, 0);
    }
    let var = |n: usize| ((n * n) as f32 - 1.0) / 12.0;
    let kk = (k * k) as f32;
    let target = kk * win.iter().map(|&(l, r)| var(l + r + 1)).sum::<f32>() + (kk - 1.0) / 12.0 + kk / 6.0;
    // No single pass can exceed the whole variance, and none needs to
    // reach past the surface from either edge of it.
    let cap = 2 * side.max(1) + 5;
    // **A blur wider than the surface covers it**: when three equal
    // passes of the whole variance would each be wider than `cap`, every
    // window the open search could pick reaches past the surface either
    // way, and so does this one. Searching below `cap` instead would ask
    // `f32` to tell `var(cap)` from a target 10^12 times larger, and pick
    // the first width it tried (T100.22's first draft did, at σ 1e9).
    if (4.0 * target + 1.0).sqrt() >= cap as f32 {
        let cover = side.max(1) + 2;
        return ([(cover, cover); 3], 0);
    }
    let max = (((12.0 * target + 1.0).sqrt() as usize) + 2).min(cap);
    let mut best = (f32::INFINITY, win);
    let mut evaluated = 0u64;
    for p in 1..=max {
        // **Near-equal widths, not just the right variance.** One wide
        // box and two narrow ones have the variance and the wrong shape:
        // unconstrained, the search picked `[(2, 2), (2, 2), (12, 12)]` at
        // σ 7, and the GPU's panel disagreed with the canvas on 960 px
        // over 8 levels (29 of `glass_parity.rs`'s 56 sigmas red). So `q`
        // is odd, within two taps of `p`, and in `1..=max`.
        let lo = p.saturating_sub(2).max(1) | 1;
        for q in (lo..=(p + 2).min(max)).step_by(2) {
            evaluated += 1;
            let err = (2.0 * var(p) + var(q) - target).abs();
            if err < best.0 {
                let pair = if p % 2 == 1 {
                    [((p - 1) / 2, (p - 1) / 2); 2]
                } else {
                    [(p / 2, p / 2 - 1), (p / 2 - 1, p / 2)]
                };
                best = (err, [pair[0], pair[1], ((q - 1) / 2, (q - 1) / 2)]);
            }
        }
    }
    (best.1, evaluated)
}

/// Downsample factor, box width, and the sigma actually **delivered**.
///
/// Public so `benches --bin glass-cost` can print requested against delivered
/// without a second copy of the arithmetic. A results table computed
/// from a duplicate of the code it describes is a table that goes wrong
/// silently, which is what `AGENT.md`'s "numbers are stated once" rule
/// is about.
///
/// **Chosen by search, not by a formula** — M19/T19.3. The obvious rule,
/// `k = ceil(sigma/2)`, drops the per-pass sigma below the 2.0 the SVG
/// approximation is specified for, delivers a blur up to 24% away from
/// what was asked, and does it in plateaus: several requested sigmas
/// render identically and then one jumps 50%. Eight iterations of the
/// real cost function, once per command rather than per pixel, bound the
/// error at about 10% and remove the plateaus.
pub fn blur_plan(sigma: f32) -> (usize, i64, f32) {
    let mut best = (1usize, 1i64, f32::INFINITY);
    for k in 1..=8usize {
        let d = box_width(sigma / k as f32).max(1);
        let delivered = k as f32 * box_sigma(d);
        let cost = (delivered - sigma).abs();
        if cost < best.2 {
            best = (k, d, cost);
        }
    }
    (best.0, best.1, best.0 as f32 * box_sigma(best.1))
}

/// One box pass across rows, with a running sum — M19/T19.2.
///
/// Normalised by the number of *contributing* samples, so a box that
/// hangs off the edge does not darken the rim. Clamp-to-edge is the
/// other honest rule and is what a GPU sampler does; this is the same
/// answer without a branch per tap.
fn box_rows(src: &[u16], dst: &mut [u16], w: usize, h: usize, left: usize, right: usize) {
    // **The three channels in one sweep** (M92/T92.65, R-g-raster-9):
    // a pixel's three samples are adjacent, so a row is read once, front
    // to back, where a sweep per channel read it three times at a
    // stride of three. The sums, the counts and the divides are the same
    // ones in the same order, so the output is.
    for y in 0..h {
        let row = &src[y * w * 3..(y + 1) * w * 3];
        let out = &mut dst[y * w * 3..(y + 1) * w * 3];
        let mut sum = [0u32; 3];
        let mut n: u32 = 0;
        for x in 0..(right + 1).min(w) {
            for ch in 0..3 {
                sum[ch] += row[x * 3 + ch] as u32;
            }
            n += 1;
        }
        for x in 0..w {
            let d = Div::new(n.max(1));
            for ch in 0..3 {
                out[x * 3 + ch] = d.of(sum[ch]);
            }
            if x >= left {
                for ch in 0..3 {
                    sum[ch] -= row[(x - left) * 3 + ch] as u32;
                }
                n -= 1;
            }
            let add = x + right + 1;
            if add < w {
                for ch in 0..3 {
                    sum[ch] += row[add * 3 + ch] as u32;
                }
                n += 1;
            }
        }
    }
}

/// The same, down columns.
///
/// **Row-major, with a running sum per column** (M92/T92.65,
/// R-g-raster-9). Walking each column top to bottom read and wrote one
/// sample `w * 6` bytes from the last, a cache line a sample for any
/// capture wider than about eleven pixels, three times a column. Here a
/// whole row of `sums` moves down together, so every row of `src` and
/// `dst` is touched front to back; `n` is the same for every column of a
/// row. Each column's sums and divides are the ones the column walk made,
/// so the output is the same, which `box_cols_match_the_column_walk`
/// holds. `sums` is the glass scratch's accumulator, free once the
/// capture is reduced (at least `w * 3` long).
fn box_cols(src: &[u16], dst: &mut [u16], w: usize, h: usize, left: usize, right: usize, sums: &mut [u32]) {
    let rw = w * 3;
    let sums = &mut sums[..rw];
    sums.fill(0);
    let mut n: u32 = 0;
    for y in 0..(right + 1).min(h) {
        for (s, &v) in sums.iter_mut().zip(&src[y * rw..(y + 1) * rw]) {
            *s += v as u32;
        }
        n += 1;
    }
    for y in 0..h {
        let d = Div::new(n.max(1));
        for (o, &s) in dst[y * rw..(y + 1) * rw].iter_mut().zip(sums.iter()) {
            *o = d.of(s);
        }
        if y >= left {
            for (s, &v) in sums.iter_mut().zip(&src[(y - left) * rw..(y - left + 1) * rw]) {
                *s -= v as u32;
            }
            n -= 1;
        }
        let add = y + right + 1;
        if add < h {
            for (s, &v) in sums.iter_mut().zip(&src[add * rw..(add + 1) * rw]) {
                *s += v as u32;
            }
            n += 1;
        }
    }
}

/// `s / n` for a box pass's sums, as a multiply and a shift — M92/T92.65.
///
/// `m = ceil(2³² / n)` and `(s · m) >> 32` is `s / n` exactly whenever
/// `s ≤ 255 · n` and `n ≤ 512`, which a pass's sums are: every sample is
/// a byte's average, so the sum of `n` of them is at most `255 · n`, and a
/// window is a few dozen taps. Checked exhaustively over that domain by
/// `the_reciprocal_divides_exactly`. Outside it, it divides.
#[derive(Clone, Copy)]
struct Div {
    n: u32,
    m: u64,
}

impl Div {
    #[inline]
    fn new(n: u32) -> Div {
        Div { n, m: (1u64 << 32).div_ceil(n as u64) }
    }

    #[inline]
    fn of(self, s: u32) -> u16 {
        if self.n <= 512 && s <= 255 * self.n {
            ((s as u64 * self.m) >> 32) as u16
        } else {
            (s / self.n) as u16
        }
    }
}

/// R-k-close-19's mechanism, with the scheduling set by the test: one
/// worker's scratch grown by a heavy strip, the others light or untouched.
#[cfg(all(test, feature = "threads"))]
mod level_tests {
    use super::{level_scratch, GlassScratch, PathScratch};

    fn caps(b: &[(GlassScratch, PathScratch)]) -> Vec<[usize; 2]> {
        b.iter().map(|(g, p)| [g.acc.capacity(), p.mask.capacity()]).collect()
    }

    #[test]
    fn every_worker_scratch_is_levelled_to_the_largest_exactly_and_once() {
        let mut bands: Vec<(GlassScratch, PathScratch)> = (0..3).map(|_| Default::default()).collect();
        // Worker 0 drew the heaviest strip; worker 1 a lighter one and
        // still holds it (len 150 of 200); worker 2 drew nothing.
        bands[0].1.mask.reserve_exact(300);
        bands[0].0.acc.reserve_exact(64);
        bands[1].1.mask.reserve_exact(200);
        bands[1].1.mask.resize(150, 0);
        level_scratch(&mut bands);
        let first = caps(&bands);
        println!("after one level: {first:?} (want every row [64, 300])");
        assert!(first.iter().all(|&c| c == [64, 300]), "a worker's scratch is not the pool's largest, exactly: {first:?}");
        level_scratch(&mut bands);
        assert_eq!(caps(&bands), first, "a second level with nothing grown changed a capacity");
    }
}

#[cfg(test)]
mod box_pass_tests {
    #[test]
    fn the_reciprocal_divides_exactly() {
        let mut checked = 0u64;
        for n in 1..=512u32 {
            let d = super::Div::new(n);
            for s in 0..=255 * n {
                assert_eq!(d.of(s), (s / n) as u16, "{s} / {n}");
                checked += 1;
            }
        }
        println!("reciprocal: {checked} quotients, each equal to the divide");
    }

    /// The passes as they stood before M92/T92.65: one channel at a time,
    /// and one column at a time down the columns.
    fn rows_ref(src: &[u16], dst: &mut [u16], w: usize, h: usize, left: usize, right: usize) {
        for y in 0..h {
            let row = y * w * 3;
            for ch in 0..3 {
                let (mut sum, mut n) = (0u32, 0u32);
                for x in 0..(right + 1).min(w) {
                    sum += src[row + x * 3 + ch] as u32;
                    n += 1;
                }
                for x in 0..w {
                    dst[row + x * 3 + ch] = (sum / n.max(1)) as u16;
                    if x >= left {
                        sum -= src[row + (x - left) * 3 + ch] as u32;
                        n -= 1;
                    }
                    if x + right + 1 < w {
                        sum += src[row + (x + right + 1) * 3 + ch] as u32;
                        n += 1;
                    }
                }
            }
        }
    }

    fn cols_ref(src: &[u16], dst: &mut [u16], w: usize, h: usize, left: usize, right: usize) {
        for x in 0..w {
            for ch in 0..3 {
                let at = |y: usize| y * w * 3 + x * 3 + ch;
                let (mut sum, mut n) = (0u32, 0u32);
                for y in 0..(right + 1).min(h) {
                    sum += src[at(y)] as u32;
                    n += 1;
                }
                for y in 0..h {
                    dst[at(y)] = (sum / n.max(1)) as u16;
                    if y >= left {
                        sum -= src[at(y - left)] as u32;
                        n -= 1;
                    }
                    if y + right + 1 < h {
                        sum += src[at(y + right + 1)] as u32;
                        n += 1;
                    }
                }
            }
        }
    }

    /// Every window `box_windows` gives for d 1 to 12, on captures from
    /// 1x1 to wider and taller than the window, of every byte value.
    #[test]
    fn box_cols_match_the_column_walk() {
        let mut cases = 0;
        for d in 1..=12i64 {
            for (left, right) in super::box_windows(d) {
                for (w, h) in [(1, 1), (1, 9), (9, 1), (3, 5), (17, 13), (40, 7), (7, 40)] {
                    let src: Vec<u16> = (0..w * h * 3).map(|i| ((i * 2654435761usize) >> 7) as u16 % 256).collect();
                    let (mut want, mut got) = (vec![0u16; w * h * 3], vec![0u16; w * h * 3]);
                    let mut sums = vec![7u32; w * h * 4];
                    cols_ref(&src, &mut want, w, h, left, right);
                    super::box_cols(&src, &mut got, w, h, left, right, &mut sums);
                    assert_eq!(got, want, "box_cols differs at {w}x{h}, window ({left}, {right})");
                    rows_ref(&src, &mut want, w, h, left, right);
                    super::box_rows(&src, &mut got, w, h, left, right);
                    assert_eq!(got, want, "box_rows differs at {w}x{h}, window ({left}, {right})");
                    cases += 1;
                }
            }
        }
        println!("box passes: {cases} cases, both passes equal to the per-channel walks");
    }
}

/// [`Canvas::blit_0rgb_within`] over any RGBA8 frame of `width × height`
/// — M92/T92.46: what the window's software surface copies a
/// `backend::Raster`'s damaged rows with, so a program's own renderer is
/// presented by the same vector loop as the canvas. `dst` is the whole
/// surface, `width` pixels a row. A `pixels` or `dst` shorter than the
/// frame copies the rows that fit.
pub fn blit_0rgb_within(pixels: &[u8], width: u32, height: u32, dst: &mut [u32], r: [f32; 4]) {
    let stride = width as usize;
    if stride == 0 {
        return;
    }
    // Rows both buffers hold in full: a renderer's frame is not the
    // canvas's own, so its length is checked and not assumed.
    let rows = (pixels.len() / (stride * 4)).min(dst.len() / stride).min(height as usize);
    let (w, h) = (width as i64, rows as i64);
    let x0 = (r[0].floor() as i64).clamp(0, w) as usize;
    let y0 = (r[1].floor() as i64).clamp(0, h) as usize;
    let x1 = (r[2].ceil() as i64).clamp(0, w) as usize;
    let y1 = (r[3].ceil() as i64).clamp(0, h) as usize;
    for y in y0..y1 {
        let row = y * stride;
        // **The same swizzle as `blit_0rgb`, and the same vector
        // form.** T17.2 vectorised only the whole-surface blit and
        // left this one scalar — which is backwards, because this
        // is the one a frame actually calls: the full blit runs on
        // a resize, this runs every damaged frame. `blit_within`
        // was 7 us of a 19 us damaged tally frame, 37% of it, and
        // measured 0.97 us in the per-stage profiler under both
        // builds, which is what exposed the omission (M17/T17.3).
        blit_run(pixels, &mut dst[row..row + stride], row, x0, x1);
    }
}

/// One row's run of RGBA -> `0RGB`, shared by both blit paths (T17.3).
///
/// `dst` is the destination row; `base` is that row's first pixel index
/// into `pixels`, and `x0..x1` are pixel columns.
#[inline]
fn blit_run(pixels: &[u8], dst: &mut [u32], base: usize, x0: usize, x1: usize) {
    #[cfg(feature = "simd")]
    {
        #[cfg(feature = "raster-counters")]
        VECTOR[1].fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        use wide::u32x8;
        let (m_r, m_g, m_b) = (
            u32x8::splat(0x0000_00FF),
            u32x8::splat(0x0000_FF00),
            u32x8::splat(0x00FF_0000),
        );
        let mut x = x0;
        while x + 8 <= x1 {
            let i = (base + x) * 4;
            let sq = &pixels[i..i + 32];
            let mut arr = [0u32; 8];
            for (k, a) in arr.iter_mut().enumerate() {
                *a = u32::from_le_bytes([
                    sq[k * 4],
                    sq[k * 4 + 1],
                    sq[k * 4 + 2],
                    sq[k * 4 + 3],
                ]);
            }
            let v = u32x8::from(arr);
            let r: u32x8 = ((v & m_r) << 16) | (v & m_g) | ((v & m_b) >> 16);
            dst[x..x + 8].copy_from_slice(&r.to_array());
            x += 8;
        }
        blit_run_scalar(pixels, dst, base, x, x1);
        }
    #[cfg(not(feature = "simd"))]
    blit_run_scalar(pixels, dst, base, x0, x1);
}

/// The scalar form, and the tail of the vector one.
#[inline]
fn blit_run_scalar(pixels: &[u8], dst: &mut [u32], base: usize, x0: usize, x1: usize) {
    if x0 >= x1 {
        return;
    }
    let src = &pixels[(base + x0) * 4..(base + x1) * 4];
    for (d, px) in dst[x0..x1].iter_mut().zip(src.chunks_exact(4)) {
        *d = u32::from_le_bytes([px[2], px[1], px[0], 0]);
    }
}

/// One row's run of a shadow's signed-distance field — T17.1.
///
/// `row` is the whole row; `xa..xb` are pixel indices into it, already
/// clamped to the surface by the caller, which is what lets the blend
/// index without a per-pixel bounds check.
///
/// Byte-identical between the scalar and SIMD forms **by
/// construction**: the vector form computes the same `f32` alpha in
/// eight lanes and hands it back as `f32`, and the `as u8` cast and the
/// blend stay scalar. So the only arithmetic that differs is the order
/// the same operations happen in, and `sqrt`, `max`, `min` and the
/// four arithmetic ops are all exactly specified for `f32`.
/// `tests/simd_shadow.rs` asserts it anyway, because "by construction"
/// is an argument and not a measurement.
fn shadow_run(row: &mut [u8], xa: i64, xb: i64, (qy, cqy): (f32, f32), ax: &ShadowAxes, c: Color) {
    if xa >= xb {
        return;
    }

    #[cfg(feature = "simd")]
    {
        #[cfg(feature = "raster-counters")]
        VECTOR[2].fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        use wide::{f32x8, CmpGe};
        let base = c.3 as f32;
        let (vhx, vrad, vsp) = (f32x8::splat(ax.hx), f32x8::splat(ax.rad), f32x8::splat(ax.spread));
        let (vcx, vqy, vbase) = (f32x8::splat(ax.cx), f32x8::splat(qy), f32x8::splat(base));
        let (vccx, vchx, vcqy) = (f32x8::splat(ax.ccx), f32x8::splat(ax.chx), f32x8::splat(cqy));
        let (zero, one, neg1) = (f32x8::splat(0.0), f32x8::splat(1.0), f32x8::splat(-1.0));
        let ay = vqy.max(zero);
        let cay = vcqy.max(zero);
        let mut x = xa;
        while x + 8 <= xb {
            let mut xs = [0.0f32; 8];
            for (k, v) in xs.iter_mut().enumerate() {
                *v = (x + k as i64) as f32 + 0.5;
            }
            let px = f32x8::from(xs);
            let qx = (px - vcx).abs() - vhx;
            let axx = qx.max(zero);
            let d = (axx * axx + ay * ay).sqrt() + qx.max(vqy).min(zero) - vrad;
            let t = one - (d / vsp).max(zero).min(one);
            // Pixels deeper than one unit inside the shape *and* its
            // caster contribute nothing; masking them to zero alpha is
            // what the scalar form's test does. The caster's distance is
            // asked only when some lane is that deep in the shape.
            let mut keep = d.cmp_ge(neg1);
            if !keep.all() {
                let cqx = (px - vccx).abs() - vchx;
                let cax = cqx.max(zero);
                let cd = (cax * cax + cay * cay).sqrt() + cqx.max(vcqy).min(zero) - vrad;
                keep |= cd.cmp_ge(neg1);
            }
            let a = (vbase * t * t) & keep;
            for (k, av) in a.to_array().iter().enumerate() {
                let a8 = *av as u8;
                if a8 > 0 {
                    blend_px(row, (x + k as i64) as usize, Color(c.0, c.1, c.2, a8));
                }
            }
            x += 8;
        }
        // The tail: fewer than eight pixels left over.
        shadow_run_scalar(row, x, xb, (qy, cqy), ax, c);
    }
    #[cfg(not(feature = "simd"))]
    shadow_run_scalar(row, xa, xb, (qy, cqy), ax, c);
}

/// The scalar form, and the tail of the vector one.
fn shadow_run_scalar(row: &mut [u8], xa: i64, xb: i64, (qy, cqy): (f32, f32), ax: &ShadowAxes, c: Color) {
    for x in xa..xb {
        let px = x as f32 + 0.5;
        let qx = (px - ax.cx).abs() - ax.hx;
        let cqx = (px - ax.ccx).abs() - ax.chx;
        let a = raster::shadow_alpha::<Std>(qx, qy, cqx, cqy, ax.rad, ax.spread, c.3);
        if a > 0 {
            blend_px(row, x as usize, Color(c.0, c.1, c.2, a));
        }
    }
}

/// One shadow's horizontal axes, for [`shadow_run`]: the shape's centre
/// and inset half-width, its caster's (M102/T102.9), the corner radius
/// and the spread.
struct ShadowAxes {
    cx: f32,
    hx: f32,
    ccx: f32,
    chx: f32,
    rad: f32,
    spread: f32,
}

/// The columns of `[x0, x1)` where a rounded box's coverage on the row
/// at `py` does not depend on x — M92/T92.65 (R-g-raster-7).
///
/// In `raster::sd_round_box`, a pixel whose `qx` is at most `min(0, qy)`
/// has `qx.max(0.0)` 0 and `qx.max(qy)` equal to `qy`, so its distance,
/// and its coverage, is the row's and not the column's: the same value to
/// the bit, not an approximation. `qx` is computed here with that
/// function's own expressions, and it is monotone in `|px - cx|`, so the
/// set is one run around the centre, found by bisection on each side.
/// Empty when the row has no such column.
fn flat_run(py: f32, r: [f32; 4], rad: f32, x0: i64, x1: i64) -> (i64, i64) {
    let (cx, cy) = ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
    let (hx, hy) = ((r[2] - r[0]) * 0.5 - rad, (r[3] - r[1]) * 0.5 - rad);
    let qy = (py - cy).abs() - hy;
    let flat = |x: i64| {
        let qx = (x as f32 + 0.5 - cx).abs() - hx;
        qx <= 0.0 && qx <= qy
    };
    if x0 >= x1 || !cx.is_finite() {
        return (x1, x1);
    }
    let mid = (cx.floor() as i64).clamp(x0, x1 - 1);
    if !flat(mid) {
        return (x1, x1);
    }
    // The first flat column at or left of `mid`, and one past the last at
    // or right of it.
    let (mut lo, mut hi) = (x0, mid);
    while lo < hi {
        let m = lo + (hi - lo) / 2;
        if flat(m) {
            hi = m;
        } else {
            lo = m + 1;
        }
    }
    let start = lo;
    let (mut lo, mut hi) = (mid, x1 - 1);
    while lo < hi {
        let m = lo + (hi - lo + 1) / 2;
        if flat(m) {
            lo = m;
        } else {
            hi = m - 1;
        }
    }
    (start, lo + 1)
}

/// Coverage of a rounded rect at a pixel centre, 0..=1: the core's
/// kernel (`fulgurite::raster::rr_cov`, shared with the device canvas
/// since M92/T92.41) on the standard library's square root.
///
/// One function for both the outer and the inner curve of a border, which
/// is what lets the ring be a subtraction rather than a second pass.
#[inline]
fn rr_cov(px: f32, py: f32, r: [f32; 4], rad: f32) -> f32 {
    raster::rr_cov::<Std>(px, py, r, rad)
}

/// Source-over one pixel into a row, with no coordinate check.
///
/// The caller has already clamped the run to the surface, so the only
/// bound left is the slice's own. `Surface::blend` re-checks four
/// comparisons per pixel, which is what a row-oriented loop exists to
/// stop paying: the shadow's runs since T17.1, and the translucent span,
/// the image and the gradient since M92/T92.64.
fn blend_px(row: &mut [u8], x: usize, c: Color) {
    count_written(1);
    let i = x * 4;
    let px = &mut row[i..i + 4];
    px[0] = raster::blend8(c.0, px[0], c.3);
    px[1] = raster::blend8(c.1, px[1], c.3);
    px[2] = raster::blend8(c.2, px[2], c.3);
    px[3] = 255;
}

/// [`blend_px`] with [`Surface::blend`]'s two shortcuts, which the row
/// kernels must keep to stay its bytes (M92/T92.64): alpha 0 writes
/// nothing (not even the alpha byte), and alpha 255 is a store, since
/// `blend8` at 255 is `src` exactly.
#[inline]
fn blend_px_skip(row: &mut [u8], x: usize, c: Color) {
    match c.3 {
        0 => {}
        255 => {
            count_written(1);
            row[x * 4..x * 4 + 4].copy_from_slice(&[c.0, c.1, c.2, 255]);
        }
        _ => blend_px(row, x, c),
    }
}

/// `c` at alpha `0 < c.3 < 255` over every pixel of `dst`, a run of
/// whole pixels — the translucent span (M92/T92.64, R-g-raster-4).
///
/// `src * a` is taken once for the run and the rest is `raster::blend8`'s
/// expression, `(src·a + dst·(255 − a)) / 255`, so the bytes are the
/// per-pixel blend's. The loop over `chunks_exact_mut(4)` has no index
/// to check.
#[inline]
fn blend_run(dst: &mut [u8], c: Color) {
    count_written(dst.len() as u64 / 4);
    let a = c.3 as u32;
    let inv = 255 - a;
    let (s0, s1, s2) = (c.0 as u32 * a, c.1 as u32 * a, c.2 as u32 * a);
    for px in dst.chunks_exact_mut(4) {
        px[0] = ((s0 + px[0] as u32 * inv) / 255) as u8;
        px[1] = ((s1 + px[1] as u32 * inv) / 255) as u8;
        px[2] = ((s2 + px[2] as u32 * inv) / 255) as u8;
        px[3] = 255;
    }
}

/// Which row kernel ran, for [`row_kernel_counts`].
const ROW_RECT: usize = 0;
const ROW_IMAGE: usize = 1;
const ROW_GRADIENT: usize = 2;

#[cfg(feature = "raster-counters")]
static ROWS: [core::sync::atomic::AtomicU64; 3] = [const { core::sync::atomic::AtomicU64::new(0) }; 3];

#[inline(always)]
fn count_row(_kind: usize) {
    #[cfg(feature = "raster-counters")]
    ROWS[_kind].fetch_add(1, core::sync::atomic::Ordering::Relaxed);
}

#[cfg(feature = "raster-counters")]
static WRITTEN: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

#[inline(always)]
fn count_written(_n: u64) {
    #[cfg(feature = "raster-counters")]
    WRITTEN.fetch_add(_n, core::sync::atomic::Ordering::Relaxed);
}

/// Pixels the canvas has written in this process, every store and every
/// blend counted once — M92/T92.65 (R-g-raster-6). Beside a frame's
/// damaged pixels it is the frame's overdraw: `examples/showcase
/// --overdraw` prints the two. Test-only (`raster-counters`).
#[cfg(feature = "raster-counters")]
pub fn pixels_written() -> u64 {
    WRITTEN.load(core::sync::atomic::Ordering::Relaxed)
}

/// Rows each row kernel has drawn in this process: `[translucent span,
/// image, gradient]` — M92/T92.64. For
/// `tests/blend_rows.rs`, which prints them beside its byte count, so a
/// differential test whose cases never reached a kernel reads 0 there
/// rather than passing. Test-only (`raster-counters`).
#[cfg(feature = "raster-counters")]
pub fn row_kernel_counts() -> [u64; 3] {
    let r = core::sync::atomic::Ordering::Relaxed;
    [ROWS[0].load(r), ROWS[1].load(r), ROWS[2].load(r)]
}

/// Write one RGBA pixel value across `dst`, wide.
///
/// **The naive spelling is 5.6x slower and this is the whole of
/// M17/T17.0.** `for px in dst.chunks_exact_mut(4) { px.copy_from_slice(&p) }`
/// is what `clear` and `span` used, and compiled into the library it
/// stores four bytes at a time -- 0.896 ms to clear 1080p against
/// 0.159 for the same work done sixteen bytes at a time. The identical
/// loop written *inline in a test crate* vectorises fine, so this is
/// not about the loop's shape; it is about what survives being
/// compiled behind a crate boundary with no LTO.
///
/// Splatting the four bytes into a 16-byte pattern first gives the
/// optimiser something it will widen either way, which is why the fix
/// is a pattern rather than an `#[inline]`. `docs/results-wide-stores.md`.
///
/// Byte-identical to the loop it replaces: the remainder is written
/// four bytes at a time, and a canvas is always a whole number of
/// pixels, so the remainder is at most three pixels.
#[inline]
fn fill_px(dst: &mut [u8], p: [u8; 4]) {
    count_written(dst.len() as u64 / 4);
    let mut pat = [0u8; 16];
    for k in 0..4 {
        pat[k * 4..k * 4 + 4].copy_from_slice(&p);
    }
    let mut it = dst.chunks_exact_mut(16);
    for ch in &mut it {
        ch.copy_from_slice(&pat);
    }
    for px in it.into_remainder().chunks_exact_mut(4) {
        px.copy_from_slice(&p);
    }
}

// The clip stack and `clipped` are the core's (`fulgurite::raster`,
// M92/T92.41), shared with the device canvas. `tests/clip_depth.rs` holds
// the stack's depth rule and `tests/clip_test.rs` the intersection, for
// every drawing command, at the pixel level.

/// What [`rasterize_path`] covers: the path's non-zero fill, or its
/// stroke at a width in device px — M82/T82.5.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathCoverage {
    Fill,
    Stroke(f32),
}

/// The flattening tolerance, in device px: no flattened segment strays
/// further than this from its curve (`docs/plan-paint-vocabulary.md`,
/// Decisions). The elements reach [`rasterize_path`] after
/// `fulgurite::Scaled` and the path's own transform, so this is
/// physical whatever the scale.
pub const FLATTEN_TOLERANCE: f32 = 0.1;

/// The most segments one curve flattens to. Wang's bound asks for about
/// 12 per quarter of a 40 px circle; this is for a curve whose control
/// points are thousands of px apart, which should not cost unbounded
/// work.
const MAX_CURVE_SEGMENTS: usize = 256;

/// A round join or cap is a polygon of this many sides, inscribed in the
/// stroke's half-width.
const JOIN_SIDES: usize = 16;

/// [`rasterize_path`]'s buffers, kept between calls so a steady frame
/// allocates nothing (the `alloc_gate.rs` rule): the accumulation rows,
/// the flattened points, the subpaths, and the coverage it answers.
#[derive(Default)]
// bound: cleared at each path fill, so its capacity is the largest path's
pub struct PathScratch {
    acc: Vec<f32>,
    pts: Vec<Point>,
    /// `(start, end, closed)` ranges into `pts`, one per subpath.
    subs: Vec<(u32, u32, bool)>,
    mask: Vec<u8>,
}

/// Raise every scratch in `bands` to the largest capacity any of them
/// holds, buffer by buffer -- R-k-close-19 (see the call in the banded
/// raster). Allocates only when one is below the pool's largest.
#[cfg(feature = "threads")]
fn level_scratch(bands: &mut [(GlassScratch, PathScratch)]) {
    // `reserve_exact`: `reserve` may round up past the request (to twice
    // the old capacity), which raised the pool's largest every frame and
    // allocated in all of them -- 33 a frame against the budget's 25.
    fn grow<T>(v: &mut Vec<T>, cap: usize) {
        if v.capacity() < cap {
            v.reserve_exact(cap - v.len());
        }
    }
    let mut most = [0usize; 7];
    for (g, p) in bands.iter() {
        let caps = [g.a.capacity(), g.b.capacity(), g.acc.capacity(), p.acc.capacity(), p.pts.capacity(), p.subs.capacity(), p.mask.capacity()];
        for (m, c) in most.iter_mut().zip(caps) {
            *m = (*m).max(c);
        }
    }
    for (g, p) in bands.iter_mut() {
        grow(&mut g.a, most[0]);
        grow(&mut g.b, most[1]);
        grow(&mut g.acc, most[2]);
        grow(&mut p.acc, most[3]);
        grow(&mut p.pts, most[4]);
        grow(&mut p.subs, most[5]);
        grow(&mut p.mask, most[6]);
    }
}

/// Rasterise a path's coverage into a `w × h` mask whose pixel `(i, j)`
/// is the device pixel `(origin[0] + i, origin[1] + j)` — M82/T82.5.
///
/// **Signed-area accumulation**: every edge adds the area it sweeps to
/// the cells it crosses, a running sum along each row turns that into
/// winding, and the coverage is `min(|sum|, 1)` — non-zero winding,
/// analytic rather than sampled, and no `unsafe`. The software canvas
/// draws [`fulgurite::Cmd::Path`] through it, and since M82/T82.6 the
/// GPU backend rasterises its path masks through the same function, at
/// the same origin, into its glyph atlas (`fulgurite_wgpu::MaskKey`),
/// so the two can only differ in how the mask is blended.
///
/// Curves are flattened at [`FLATTEN_TOLERANCE`] by Wang's bound. A
/// stroke is the non-zero union of one quad per flattened segment and a
/// `JOIN_SIDES`-gon (16) of the half-width at every vertex — round joins
/// and caps, drawn by the same accumulation; every polygon is emitted
/// with the same orientation so an overlap clamps instead of cancelling.
/// Miter joins, dashes and even-odd are not built.
///
/// **A row's coverage does not depend on which rows the mask holds**:
/// each row's crossing is computed from its edge's endpoints, never
/// stepped from the previous row, so a band of a frame rasterises
/// exactly the bytes the whole frame would (`tests/banded.rs`). An edge
/// left of the mask counts as a vertical edge at its left column, and
/// one right of it is dropped, so columns are exact too — but the canvas
/// still takes its x origin from the surface, not the damage, so a
/// partial redraw sums in the same order as a full one.
pub fn rasterize_path<'s>(
    els: &[fulgurite::display::PathEl],
    cover: PathCoverage,
    origin: [i32; 2],
    w: usize,
    h: usize,
    scratch: &'s mut PathScratch,
) -> &'s [u8] {
    let PathScratch { acc, pts, subs, mask } = scratch;
    let stride = w + 2;
    acc.clear();
    acc.resize(stride * h, 0.0);
    mask.clear();
    mask.resize(w * h, 0);
    if w == 0 || h == 0 {
        return mask;
    }
    flatten(els, pts, subs);
    let o = Point { x: origin[0] as f32, y: 0.0 };
    let mut acc = Acc { a: acc, stride, w: w as f32, y0: origin[1] as f32, h };
    match cover {
        PathCoverage::Fill => {
            for &(s, e, _) in subs.iter() {
                let p = &pts[s as usize..e as usize];
                for k in 0..p.len() {
                    // Every subpath closes for a fill.
                    let (a, b) = (p[k], p[(k + 1) % p.len()]);
                    acc.line(sub(a, o), sub(b, o));
                }
            }
        }
        PathCoverage::Stroke(width) => {
            let hw = width / 2.0;
            if !hw.is_finite() || hw <= 0.0 {
                return mask;
            }
            for &(s, e, closed) in subs.iter() {
                let p = &pts[s as usize..e as usize];
                let n = p.len();
                let segs = if closed && n > 2 { n } else { n.saturating_sub(1) };
                for k in 0..segs {
                    let (a, b) = (sub(p[k], o), sub(p[(k + 1) % n], o));
                    let (dx, dy) = (b.x - a.x, b.y - a.y);
                    let len = (dx * dx + dy * dy).sqrt();
                    if len > 0.0 {
                        let (nx, ny) = (-dy / len * hw, dx / len * hw);
                        acc.polygon(&[
                            Point { x: a.x + nx, y: a.y + ny },
                            Point { x: b.x + nx, y: b.y + ny },
                            Point { x: b.x - nx, y: b.y - ny },
                            Point { x: a.x - nx, y: a.y - ny },
                        ]);
                    }
                }
                // A join at every vertex and a cap at each open end: the
                // same disc. A closed path's last point is its first again
                // only when it said so with a `Line`, which costs one more
                // disc and changes no pixel.
                for q in p {
                    let c = sub(*q, o);
                    let mut ring = [Point::default(); JOIN_SIDES];
                    for (k, v) in ring.iter_mut().enumerate() {
                        let t = k as f32 * core::f32::consts::TAU / JOIN_SIDES as f32;
                        *v = Point { x: c.x + hw * t.cos(), y: c.y + hw * t.sin() };
                    }
                    acc.polygon(&ring);
                }
            }
        }
    }
    let a = acc.a;
    for row in 0..h {
        let mut s = 0.0f32;
        for x in 0..w {
            s += a[row * stride + x];
            mask[row * w + x] = (s.abs().min(1.0) * 255.0 + 0.5) as u8;
        }
    }
    mask
}

/// `p` in the mask's columns: x moved by the origin, **y kept absolute**.
/// A row's crossing is then computed from the same floats whichever row
/// the mask starts at — `y - y0` would round differently for each band's
/// `y0`, and a banded frame would differ from a whole one in the last bit
/// of an edge pixel (`tests/banded.rs`, M82/T82.5's first run).
#[inline]
fn sub(p: Point, o: Point) -> Point {
    Point { x: p.x - o.x, y: p.y }
}

/// Flatten `els` into polylines: `pts` holds every subpath's points back
/// to back, `subs` each one's range and whether it said `Close`. A
/// drawing element with no current point starts a subpath at its end
/// point, and a non-finite point ends the path there.
fn flatten(els: &[fulgurite::display::PathEl], pts: &mut Vec<Point>, subs: &mut Vec<(u32, u32, bool)>) {
    use fulgurite::display::PathEl;
    pts.clear();
    subs.clear();
    let mut start: Option<usize> = None;
    let finish = |pts: &mut Vec<Point>, subs: &mut Vec<(u32, u32, bool)>, start: &mut Option<usize>, closed: bool| {
        if let Some(s) = start.take() {
            if pts.len() - s >= 2 {
                subs.push((s as u32, pts.len() as u32, closed));
            } else {
                pts.truncate(s);
            }
        }
    };
    for e in els {
        let (n, ps) = e.points();
        if ps[..n].iter().any(|p| !(p.x.is_finite() && p.y.is_finite())) {
            break;
        }
        match *e {
            PathEl::Move(p) => {
                finish(pts, subs, &mut start, false);
                start = Some(pts.len());
                pts.push(p);
            }
            PathEl::Close => {
                // The current point returns to the subpath's start, where
                // a following element without a `Move` continues.
                let back = start.map(|s| pts[s]);
                finish(pts, subs, &mut start, true);
                if let Some(p) = back {
                    start = Some(pts.len());
                    pts.push(p);
                }
            }
            _ => {
                if start.is_none() {
                    start = Some(pts.len());
                    pts.push(ps[n - 1]);
                    continue;
                }
                let p0 = *pts.last().expect("a started subpath has a point");
                match *e {
                    PathEl::Line(p) => pts.push(p),
                    PathEl::Quad(c, p) => {
                        let m = len(p0.x - 2.0 * c.x + p.x, p0.y - 2.0 * c.y + p.y);
                        let k = segments(0.25 * m);
                        for i in 1..=k {
                            let t = i as f32 / k as f32;
                            let u = 1.0 - t;
                            pts.push(Point {
                                x: u * u * p0.x + 2.0 * u * t * c.x + t * t * p.x,
                                y: u * u * p0.y + 2.0 * u * t * c.y + t * t * p.y,
                            });
                        }
                    }
                    PathEl::Cubic(c1, c2, p) => {
                        let m = len(p0.x - 2.0 * c1.x + c2.x, p0.y - 2.0 * c1.y + c2.y)
                            .max(len(c1.x - 2.0 * c2.x + p.x, c1.y - 2.0 * c2.y + p.y));
                        let k = segments(0.75 * m);
                        for i in 1..=k {
                            let t = i as f32 / k as f32;
                            let u = 1.0 - t;
                            let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                            pts.push(Point {
                                x: a * p0.x + b * c1.x + c * c2.x + d * p.x,
                                y: a * p0.y + b * c1.y + c * c2.y + d * p.y,
                            });
                        }
                    }
                    _ => unreachable!("Move and Close are handled above"),
                }
            }
        }
    }
    finish(pts, subs, &mut start, false);
}

#[inline]
fn len(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

/// Wang's bound: a degree-`n` Bézier whose largest second difference is
/// `m` stays within the tolerance of its `k`-segment chord when
/// `k ≥ sqrt(n(n−1)/8 · m / tol)`; the caller passes `n(n−1)/8 · m`.
fn segments(scaled_m: f32) -> usize {
    let k = (scaled_m / FLATTEN_TOLERANCE).sqrt().ceil();
    if k.is_finite() {
        (k as usize).clamp(1, MAX_CURVE_SEGMENTS)
    } else {
        MAX_CURVE_SEGMENTS
    }
}

/// The accumulation rows of one [`rasterize_path`] call: x in mask
/// columns, y absolute, rows `y0..y0 + h`; `stride` is `w + 2` so a
/// crossing at the right edge has two cells to land in.
struct Acc<'a> {
    a: &'a mut [f32],
    stride: usize,
    w: f32,
    /// The first row's absolute y, a whole number.
    y0: f32,
    h: usize,
}

impl Acc<'_> {
    /// A closed polygon, emitted with positive orientation whatever order
    /// its points came in, so the stroke's pieces add instead of cancel.
    fn polygon(&mut self, p: &[Point]) {
        let n = p.len();
        let mut area = 0.0;
        for k in 0..n {
            let (a, b) = (p[k], p[(k + 1) % n]);
            area += a.x * b.y - b.x * a.y;
        }
        for k in 0..n {
            let (a, b) = if area >= 0.0 { (p[k], p[(k + 1) % n]) } else { (p[(k + 1) % n], p[k]) };
            self.line(a, b);
        }
    }

    /// One edge: split where it leaves `0..=w` in x, the part on the left
    /// moved onto column 0 (it still winds every pixel to its right) and
    /// the part on the right dropped (it winds nothing in the mask).
    fn line(&mut self, a: Point, b: Point) {
        if a.y == b.y {
            return;
        }
        let w = self.w;
        let at = |x: f32| {
            let t = (x - a.x) / (b.x - a.x);
            Point { x, y: a.y + (b.y - a.y) * t }
        };
        // Up to three pieces, in order along the edge.
        let mut cuts = [a, a, a, b];
        let mut n = 1;
        let (lo, hi) = if a.x <= b.x { (0.0, w) } else { (w, 0.0) };
        for x in [lo, hi] {
            if (a.x < x) != (b.x < x) && a.x != x && b.x != x {
                cuts[n] = at(x);
                n += 1;
            }
        }
        cuts[n] = b;
        for k in 0..n {
            let (p, q) = (cuts[k], cuts[k + 1]);
            let mid = (p.x + q.x) / 2.0;
            if mid > w {
                continue;
            }
            let cx = |v: Point| Point { x: v.x.clamp(0.0, w), y: v.y };
            self.cells(cx(p), cx(q));
        }
    }

    /// The cells one in-range edge crosses, row by row (font-rs's
    /// accumulation step, with each row's crossing taken from the edge's
    /// endpoints rather than stepped from the row above).
    fn cells(&mut self, p0: Point, p1: Point) {
        if p0.y == p1.y {
            return;
        }
        let (dir, a, b) = if p0.y < p1.y { (1.0, p0, p1) } else { (-1.0, p1, p0) };
        let dxdy = (b.x - a.x) / (b.y - a.y);
        let y_lo = a.y.max(self.y0);
        let y_hi = b.y.min(self.y0 + self.h as f32);
        if y_lo >= y_hi {
            return;
        }
        let first = (y_lo - self.y0).floor() as usize;
        let end = ((y_hi - self.y0).ceil() as usize).min(self.h);
        for row in first..end {
            // The row's edges in absolute y: whole numbers, exact in f32.
            let top = self.y0 + row as f32;
            let ya = top.max(a.y);
            let yb = (top + 1.0).min(b.y);
            let dy = yb - ya;
            if dy <= 0.0 {
                continue;
            }
            let xa = a.x + (ya - a.y) * dxdy;
            let xb = a.x + (yb - a.y) * dxdy;
            let d = dy * dir;
            let line = &mut self.a[row * self.stride..(row + 1) * self.stride];
            let (x0, x1) = if xa < xb { (xa, xb) } else { (xb, xa) };
            let x0f = x0.floor();
            let x0i = x0f as usize;
            let x1c = x1.ceil();
            let x1i = x1c as usize;
            if x1i <= x0i + 1 {
                // Inside one cell: its share left of the crossing's middle.
                let xm = 0.5 * (xa + xb) - x0f;
                line[x0i] += d - d * xm;
                line[x0i + 1] += d * xm;
            } else {
                let s = 1.0 / (x1 - x0);
                let x0r = x0 - x0f;
                let a0 = 0.5 * s * (1.0 - x0r) * (1.0 - x0r);
                let x1r = x1 - x1c + 1.0;
                let am = 0.5 * s * x1r * x1r;
                line[x0i] += d * a0;
                if x1i == x0i + 2 {
                    line[x0i + 1] += d * (1.0 - a0 - am);
                } else {
                    let a1 = s * (1.5 - x0r);
                    line[x0i + 1] += d * (a1 - a0);
                    for c in &mut line[x0i + 2..x1i - 1] {
                        *c += d * s;
                    }
                    let a2 = a1 + (x1i - x0i - 3) as f32 * s;
                    line[x1i - 1] += d * (1.0 - a2 - am);
                }
                line[x1i] += d * am;
            }
        }
    }
}
