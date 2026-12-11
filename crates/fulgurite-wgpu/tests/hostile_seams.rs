//! **A second implementation of each public seam, written to the edges
//! its contract allows** — M97/T97.17 (`docs/plan-review-fixes-a24949d4.md`).
//!
//! The renderers were held to parity through the shell's own `TextPaint`
//! and through image sources that always answered a whole picture. A
//! third party's implementation is the seam's other half (M92/T92.16 made
//! `TextPaint` public), and it may answer what the shell's never does:
//!
//! - **`TextPaint::coverage` with an empty bitmap** — `f(0, 0, &[])`, or
//!   one side zero. The contract (`fulgurite::text::TextPaint::coverage`)
//!   forbids neither; the shell's own placers skip zero-ink glyphs before
//!   asking, so only a hostile painter reaches it. Before T97.17 the GPU
//!   read it as a full atlas (R-k-gpu-1): it grew the glyph atlas to the
//!   device's limit, dropped the whole run and reset the atlas every frame
//!   (0 px of ink against the canvas's 246).
//! - **`TextPaint::coverage` never calling `f`** — a key the painter has
//!   no glyph for, which draws nothing.
//! - **`ImageSource::image` answering a zero size**, either side, or
//!   `None`, beside an ordinary image that must still be drawn.
//!
//! Each case is drawn on the software canvas and on the GPU and held to
//! equal ink, with the GPU's atlas neither reset nor given up over ten
//! frames. The re-inserted image id is T97.19's case, in this file too.
//!
//! Skips without an adapter under a plain `cargo test`; `just gpu` sets
//! FULGURITE_REQUIRE_GPU=1, under which a missing adapter fails.

use fulgurite::display::{Color, DisplayList, ImageId, ImageSource, Renderer, Scene};
use fulgurite::text::{GlyphKey, Placement, TextPaint};
use fulgurite_shell::fonts::Fonts;
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::FontStack;
use fulgurite_wgpu::Gpu;

const W: u32 = 320;
const H: u32 = 80;
const FRAMES: usize = 10;

fn gpu() -> Option<Gpu> {
    let g = Gpu::headless(W, H);
    match &g {
        Some(g) => eprintln!("gpu: {}", g.adapter()),
        None => {
            assert!(
                !std::env::var("FULGURITE_REQUIRE_GPU").is_ok_and(|v| v == "1"),
                "FULGURITE_REQUIRE_GPU=1 but no adapter (FULGURITE_ALLOW_SKIP=1 on the recipe to skip)"
            );
            eprintln!("gpu: no adapter — skipping (this is a supported configuration)");
        }
    }
    g
}

fn dejavu() -> FontStack {
    FontStack::from_static(include_bytes!("../../fulgurite-shell/tests/fonts/DejaVuSans.ttf"), None)
        .expect("the pinned face parses")
}

/// Dark pixels, which on a white page is ink.
fn ink(px: &[u8]) -> usize {
    px.chunks_exact(4).filter(|p| p[0] < 128).count()
}

/// What the hostile painter answers for its one chosen glyph.
#[derive(Clone, Copy, Debug)]
enum Hole {
    /// `f(0, 0, &[])`: a glyph with no ink at this size.
    Empty,
    /// `f(5, 0, &[])`: a width and no rows.
    NoRows,
    /// `f(0, 5, &[])`: rows and no width.
    NoColumns,
    /// `f` never called: a key the painter has no glyph for.
    Missing,
    /// The glyph's real `(w, h)` with its slice one byte short
    /// (M100/T100.24, R-o-gpu-3).
    Short,
    /// The real `(w, h)` with only the first half of its rows, and one
    /// column of the next: what a short slice covers is drawn, so the ink
    /// lands between the whole glyph's and none (M100/T100.24).
    Half,
}

/// The shell's painter, except that the first glyph it ever places
/// answers [`Hole`]'s edge instead of its coverage.
struct Holey {
    inner: Box<dyn TextPaint + Send + Sync>,
    hole: Hole,
    key: Option<GlyphKey>,
}

impl TextPaint for Holey {
    fn place(
        &mut self,
        text: &str,
        px: f32,
        weight: f32,
        line_height: u8,
        look: fulgurite::style::TextLook,
        max_w: f32,
    ) -> (&[Placement], fulgurite::Size) {
        let (p, size) = self.inner.place(text, px, weight, line_height, look, max_w);
        if self.key.is_none() {
            self.key = p.first().map(|g| g.key);
        }
        (p, size)
    }
    fn coverage(&self, key: GlyphKey, f: &mut dyn FnMut(u32, u32, &[u8])) {
        // The pen's phase is folded into a key's id, so the hole is the
        // glyph, whichever phase it lands on.
        if self.key.is_some_and(|k| (k.face, k.index) == (key.face, key.index)) {
            match self.hole {
                Hole::Empty => f(0, 0, &[]),
                Hole::NoRows => f(5, 0, &[]),
                Hole::NoColumns => f(0, 5, &[]),
                Hole::Missing => {}
                Hole::Short => self.inner.coverage(key, &mut |w, h, cov| f(w, h, &cov[..cov.len().saturating_sub(1)])),
                Hole::Half => self.inner.coverage(key, &mut |w, h, cov| {
                    let keep = ((h / 2) * w + 1).min(w * h) as usize;
                    f(w, h, &cov[..keep.min(cov.len())])
                }),
            }
            return;
        }
        self.inner.coverage(key, f)
    }
    fn generation(&self) -> u32 {
        self.inner.generation()
    }
}

fn holey(font: &FontStack, hole: Hole) -> Box<dyn TextPaint + Send + Sync> {
    Box::new(Holey { inner: font.painter(), hole, key: None })
}

fn text_page() -> DisplayList {
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, W as f32, H as f32], Color(255, 255, 255, 255));
    l.text([8.0, 8.0, 300.0, 40.0], "Hello world", 16.0, Color(0, 0, 0, 255));
    l
}

/// **R-k-gpu-1**: an empty glyph draws nothing, and the rest of its run
/// is drawn, on both backends, with no atlas reset or give-up.
#[test]
fn a_painter_answering_an_empty_glyph_draws_the_rest_of_its_run_on_both_backends() {
    let font = dejavu();
    let page = text_page();
    let mut whole = Canvas::new(W, H);
    whole.set_painter(Some(font.painter()));
    whole.render_scene(Scene::whole(&page, W, H));
    let whole_ink = ink(&whole.pixels);
    for hole in [Hole::Empty, Hole::NoRows, Hole::NoColumns, Hole::Missing] {
        let mut c = Canvas::new(W, H);
        c.set_painter(Some(holey(&font, hole)));
        c.render_scene(Scene::whole(&page, W, H));
        let sw = ink(&c.pixels);
        // The setup: the hole took a glyph's ink away and left the rest.
        assert!(
            sw > 100 && sw < whole_ink,
            "setup: the canvas inked {sw} px with the {hole:?} hole against {whole_ink} without it"
        );
        let Some(mut g) = gpu() else { return };
        g.set_painter(Some(holey(&font, hole)));
        let before = g.atlas_stats();
        let mut gw = Vec::new();
        for _ in 0..FRAMES {
            g.render_scene(Scene::whole(&page, W, H));
            gw.push(ink(&g.read_rgba()));
        }
        let after = g.atlas_stats();
        let (resets, give_ups) = (after.resets - before.resets, after.give_ups - before.give_ups);
        println!(
            "{hole:?}: ink canvas {sw} px (whole run {whole_ink}), gpu {gw:?} (bound: equal); \
             over {FRAMES} frames resets {resets}, give-ups {give_ups} (bound 0, 0), glyph atlas {}²",
            after.glyph_size
        );
        assert_eq!((resets, give_ups), (0, 0), "{hole:?}: the glyph atlas reset {resets} and gave up {give_ups} times");
        for (f, &n) in gw.iter().enumerate() {
            assert_eq!(n, sw, "{hole:?}: frame {f} inked {n} px on the GPU against the canvas's {sw}");
        }
    }
}

/// **R-o-gpu-3 — a short coverage slice draws what it has, on both
/// backends** (M100/T100.24). The hostile painter answers its glyph's real
/// size with the slice cut by one byte ([`Hole::Short`]) or to half its
/// rows and one column ([`Hole::Half`]). At the base the GPU panicked in
/// `write_texture` ("range end index 120 out of range for slice of length
/// 119") and the canvas in `blit_glyph` ("the len is 119 but the index is
/// 119"), through the glyph cache's refusal of a short slice and the
/// uncached draw. Now both ink alike, frame after frame, with no atlas
/// reset or give-up, and the half glyph inks strictly between the whole
/// run's and the run without that glyph (the `Missing` hole's), so the
/// part it covers is drawn. The device's `Band` is held to the canvas in
/// `fulgurite-device`'s `tests/parity.rs`, which needs no adapter.
/// Injection: the canvas's slice bound removed (red: the panic); the
/// GPU's zero-fill of what the slice lacks removed (red: the panic).
#[test]
fn a_short_coverage_slice_draws_what_it_covers_on_both_backends() {
    let font = dejavu();
    let page = text_page();
    let paint = |hole: Option<Hole>| {
        let mut c = Canvas::new(W, H);
        c.set_painter(Some(match hole {
            Some(h) => holey(&font, h),
            None => font.painter(),
        }));
        c.render_scene(Scene::whole(&page, W, H));
        ink(&c.pixels)
    };
    let (whole, none) = (paint(None), paint(Some(Hole::Missing)));
    for hole in [Hole::Short, Hole::Half] {
        let sw = paint(Some(hole));
        match hole {
            Hole::Half => assert!(
                none < sw && sw < whole,
                "the half-covered glyph inked {sw} px on the canvas, not between the run without it ({none}) and the whole run ({whole})"
            ),
            _ => assert!(sw > none, "setup: the one-byte-short glyph inked {sw} px, no more than the run without it ({none})"),
        }
        let Some(mut g) = gpu() else { return };
        g.set_painter(Some(holey(&font, hole)));
        let before = g.atlas_stats();
        let mut gw = Vec::new();
        for _ in 0..FRAMES {
            g.render_scene(Scene::whole(&page, W, H));
            gw.push(ink(&g.read_rgba()));
        }
        let after = g.atlas_stats();
        let (resets, give_ups) = (after.resets - before.resets, after.give_ups - before.give_ups);
        println!(
            "{hole:?}: ink canvas {sw} px (whole run {whole}, without the glyph {none}), gpu {gw:?} (bound: equal); \
             over {FRAMES} frames resets {resets}, give-ups {give_ups} (bound 0, 0)"
        );
        assert_eq!((resets, give_ups), (0, 0), "{hole:?}: the glyph atlas reset {resets} and gave up {give_ups} times");
        for (f, &n) in gw.iter().enumerate() {
            assert_eq!(n, sw, "{hole:?}: frame {f} inked {n} px on the GPU against the canvas's {sw}");
        }
    }
}

/// Four ids: 1 an ordinary 8×8 picture, 2 a zero size, 3 a width and no
/// rows, 4 none at all.
struct HostileImages(Vec<u8>);

impl ImageSource for HostileImages {
    fn image(&self, id: ImageId, _: u32) -> Option<(u32, u32, &[u8])> {
        match id.0 {
            1 => Some((8, 8, &self.0)),
            2 => Some((0, 0, &[])),
            3 => Some((8, 0, &[])),
            _ => None,
        }
    }
}

fn hostile_images() -> Box<HostileImages> {
    Box::new(HostileImages([10u8, 10, 10, 255].repeat(64)))
}

/// An image source's zero sizes and missing ids draw nothing, beside an
/// ordinary image that is drawn, on both backends.
#[test]
fn an_image_source_answering_zero_sizes_draws_nothing_for_them_on_both_backends() {
    let mut page = DisplayList::new();
    page.rect([0.0, 0.0, W as f32, H as f32], Color(255, 255, 255, 255));
    for (i, id) in [1u32, 2, 3, 4].into_iter().enumerate() {
        let x = 8.0 + i as f32 * 40.0;
        page.image([x, 8.0, x + 32.0, 40.0], ImageId(id), Color(255, 255, 255, 255), 0);
    }
    let mut c = Canvas::new(W, H);
    c.images = Some(hostile_images());
    c.render_scene(Scene::whole(&page, W, H));
    let sw = ink(&c.pixels);
    assert_eq!(sw, 32 * 32, "setup: the canvas inked {sw} px, not the one ordinary image's 1024");
    let Some(mut g) = gpu() else { return };
    g.set_images(hostile_images());
    let before = g.atlas_stats();
    let mut gw = Vec::new();
    for _ in 0..FRAMES {
        g.render_scene(Scene::whole(&page, W, H));
        gw.push(ink(&g.read_rgba()));
    }
    let after = g.atlas_stats();
    let (resets, give_ups) = (after.resets - before.resets, after.give_ups - before.give_ups);
    println!(
        "images: ink canvas {sw} px, gpu {gw:?} (bound: equal); over {FRAMES} frames resets {resets}, \
         give-ups {give_ups} (bound 0, 0)"
    );
    assert_eq!((resets, give_ups), (0, 0), "the atlases reset {resets} and gave up {give_ups} times");
    for (f, &n) in gw.iter().enumerate() {
        assert_eq!(n, sw, "frame {f} inked {n} px on the GPU against the canvas's {sw}");
    }
}

/// **R-k-critic-1, the GPU's half** (M97/T97.19): an id re-inserted into
/// the shell's own `ImageStore` is drawn with its new pixels on the next
/// frame. The atlas keys an image on `(id, frame)`, so a re-insert must
/// move the frame the command carries: `insert` answers the frame to
/// paint at (decision Q14 (a)). Before T97.19 it answered a `bool`, and
/// the re-inserted id drawn at frame 0 read the old red.
#[test]
fn a_reinserted_image_id_is_drawn_with_its_new_pixels_on_the_gpu() {
    use fulgurite_shell::image::ImageStore;
    let Some(mut g) = gpu() else { return };
    let red = [220u8, 30, 30, 255].repeat(16);
    let blue = [30u8, 60, 220, 255].repeat(16);
    let mut store = ImageStore::new();
    assert_eq!(store.insert(ImageId(1), 4, 4, vec![red]), Some(0), "setup: a first insert answers 0");
    let frame_of = |f: u32| {
        let mut l = DisplayList::new();
        l.rect([0.0, 0.0, W as f32, H as f32], Color(255, 255, 255, 255));
        l.image([8.0, 8.0, 40.0, 40.0], ImageId(1), Color(255, 255, 255, 255), f);
        l
    };
    let draw = |g: &mut Gpu, store: &ImageStore, f: u32| {
        let list = frame_of(f);
        let mut scene = Scene::whole(&list, W, H);
        scene.images = Some(store);
        g.render_scene(scene);
        let px = g.read_rgba();
        let p = ((24 * W + 24) * 4) as usize;
        <[u8; 4]>::try_from(&px[p..p + 4]).unwrap()
    };
    let first = draw(&mut g, &store, 0);
    assert_eq!(first, [220, 30, 30, 255], "setup: the first insert did not draw");
    // The frame `insert` answers is the one to paint (Q14 (a)).
    let at = store.insert(ImageId(1), 4, 4, vec![blue]).expect("a 4x4 image fits");
    let after = draw(&mut g, &store, at);
    println!("GPU: id 1 re-inserted as blue, drawn at the answered frame {at}: centre {after:?} (want [30, 60, 220, 255])");
    assert_eq!(after, [30, 60, 220, 255], "a re-inserted id kept its old pixels on the GPU");
}
