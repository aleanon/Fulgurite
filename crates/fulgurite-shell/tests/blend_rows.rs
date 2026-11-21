//! M92/T92.64 (R-g-raster-4, R-g-raster-8): **the row kernels draw the
//! per-pixel blend's bytes.**
//!
//! Translucent spans, images and gradients went one bounds-checked
//! `Surface::blend` at a time; they go a row slice at a time now. Glyph
//! and path masks were built the same way and kept the per-pixel path:
//! their arm did not move past its spread (`docs/results-wide-stores.md`,
//! "Blending by rows"), so they are drawn here as the other kinds'
//! neighbours and are the same code both ways. The per-pixel path is kept as a test-only reference
//! (`Canvas::per_pixel`, under `raster-counters`), as
//! `tests/simd_shadow.rs` keeps the shadow's, and every case here renders
//! twice — once each way — and compares every byte.
//!
//! - The plan's scenes (the bench arm's three, a translucent gradient, a
//!   tinted scaled image and a stroked path), at scales 1 and 1.5, whole
//!   and as three damage strips. Under `threads` the whole render is
//!   banded, and the test asserts it was.
//! - A generated set: each command kind at alpha 0, 1, 128, 254 and 255,
//!   at widths 0, 1, 2, 7, 8 and 9 px, placed inside, across each edge of
//!   the canvas, under a clip that cuts it and under a damage rect that
//!   cuts the span — on a ground whose alpha byte is not 255, so a kernel
//!   that writes the alpha of a pixel it should have skipped shows.
//!
//! It prints `cases N, rows through the row kernels S (bound above 0 per
//! command kind), differing bytes D (bound 0)`, so a run whose cases never
//! reached a kernel reads 0 there instead of passing.
//!
//!   cargo test -p fulgurite-shell --features fonts,raster-counters --test blend_rows

#[path = "fonts/pinned.rs"]
mod pinned;

use fulgurite::desc::Point;
use fulgurite::display::{
    Color, DisplayList, GradShape, ImageId, Painter, PathEl, PathPaint, Scaled, Stops, AFFINE_IDENTITY,
};
use fulgurite::{Damage, Renderer, Scene};
use fulgurite_shell::software::{row_kernel_counts, Canvas};
use fulgurite_shell::text::FontStack;

const W: u32 = 40;
const H: u32 = 24;

/// A 5x3 image whose texels run through alpha 0, 1, 128, 254 and 255.
struct Store;
static TEX: [u8; 60] = {
    let mut px = [0u8; 60];
    let alphas = [0u8, 1, 128, 254, 255];
    let mut i = 0;
    while i < 15 {
        px[i * 4] = (i * 17) as u8;
        px[i * 4 + 1] = (200 - i * 11) as u8;
        px[i * 4 + 2] = (i * 5 + 90) as u8;
        px[i * 4 + 3] = alphas[i % 5];
        i += 1;
    }
    px
};
impl fulgurite::ImageSource for Store {
    fn image(&self, _: ImageId, _: u32) -> Option<(u32, u32, &[u8])> {
        Some((5, 3, &TEX))
    }
}

fn face() -> FontStack {
    static FACE: std::sync::OnceLock<&'static [u8]> = std::sync::OnceLock::new();
    FontStack::from_bytes(FACE.get_or_init(pinned::bytes), None).expect("the pinned face parses")
}

/// A ground of every byte value, alpha included, so neither a channel
/// read from the wrong place nor an alpha written where nothing was drawn
/// can match by luck.
fn ground(c: &mut Canvas) {
    for (i, b) in c.pixels.iter_mut().enumerate() {
        *b = (i * 37 % 251) as u8;
    }
}

/// How a case is drawn: whole, or under `Some` damage.
fn canvas(font: &FontStack, w: u32, h: u32, list: &DisplayList) -> Canvas {
    let mut c = Canvas::with_font(w, h, font);
    // Only where the list draws one: a store on the canvas keeps a frame
    // on one thread (R-g-raster-2), and the banded scene must band.
    if list.cmds.iter().any(|c| matches!(c, fulgurite::display::Cmd::Image { .. })) {
        c.images = Some(Box::new(Store));
    }
    c
}

fn draw(font: &FontStack, w: u32, h: u32, list: &DisplayList, damage: &[[f32; 4]], per_pixel: bool) -> Vec<u8> {
    let mut c = canvas(font, w, h, list);
    c.per_pixel = per_pixel;
    ground(&mut c);
    if damage.is_empty() {
        c.render_scene(Scene { damage: Damage::All, ..Scene::whole(list, w, h) });
    } else {
        for d in damage {
            c.render_within(list, *d);
        }
    }
    c.pixels
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Rect,
    Text,
    ImageWhite,
    ImageTint,
    Gradient,
    GradientRound,
    Path,
    /// T92.65's border ring: its flat runs are spans since then.
    Stroked,
    StrokedThick,
}

const KINDS: [Kind; 9] = [
    Kind::Rect,
    Kind::Text,
    Kind::ImageWhite,
    Kind::ImageTint,
    Kind::Gradient,
    Kind::GradientRound,
    Kind::Path,
    Kind::Stroked,
    Kind::StrokedThick,
];

fn command(l: &mut DisplayList, kind: Kind, r: [f32; 4], a: u8) {
    let c = Color(30, 140, 220, a);
    match kind {
        Kind::Rect => l.rect(r, c),
        Kind::Text => l.text([r[0], r[1], r[0] + 30.0, r[1] + 18.0], "Hgw", 14.0, c),
        Kind::ImageWhite => l.image(r, ImageId(1), Color(255, 255, 255, a), 0),
        Kind::ImageTint => l.image(r, ImageId(1), Color(255, 200, 160, a), 0),
        Kind::Gradient => l.gradient(
            r,
            Stops::two(Color(20, 60, 160, a), Color(240, 200, 90, a)),
            GradShape::Linear { angle: core::f32::consts::FRAC_PI_2 },
            0.0,
        ),
        Kind::GradientRound => l.gradient(
            r,
            Stops::two(Color(20, 60, 160, a), Color(240, 200, 90, a.saturating_sub(40))),
            GradShape::Radial { center: [0.3, 0.6], radius: 1.0 },
            3.0,
        ),
        Kind::Stroked => l.stroked_rect(r, c, 3.0, 1.0),
        Kind::StrokedThick => l.stroked_rect([r[0], r[1], r[2] + 14.0, r[3] + 6.0], c, 6.5, 2.5),
        Kind::Path => {
            let p = |x: f32, y: f32| Point { x, y };
            let els = [
                PathEl::Move(p(r[0], r[1])),
                PathEl::Line(p(r[2], r[1] + 2.0)),
                PathEl::Quad(p(r[2] + 2.0, r[3]), p(r[0], r[3])),
                PathEl::Close,
            ];
            l.path(&els, AFFINE_IDENTITY, PathPaint { fill: c, stroke: Color(200, 30, 40, a), width: 1.5 });
        }
    }
}

/// Bytes that differ, and the first one's offset.
fn diff(a: &[u8], b: &[u8]) -> (usize, Option<usize>) {
    let n = a.iter().zip(b).filter(|(x, y)| x != y).count();
    (n, a.iter().zip(b).position(|(x, y)| x != y))
}

#[test]
fn the_row_kernels_draw_the_per_pixel_blend_s_bytes() {
    let font = face();
    let before = row_kernel_counts();
    let (mut cases, mut differing) = (0usize, 0usize);
    let mut first: Option<String> = None;

    // The generated set.
    let alphas = [0u8, 1, 128, 254, 255];
    let widths = [0.0f32, 1.0, 2.0, 7.0, 8.0, 9.0];
    // Inside (whole and fractional), across the left, right, top and
    // bottom edge.
    let at = [(10.0f32, 6.0f32), (10.3, 6.6), (-3.0, 6.0), (W as f32 - 4.0, 6.0), (10.0, -2.0), (10.0, H as f32 - 3.0)];
    for kind in KINDS {
        for a in alphas {
            for w in widths {
                for (x, y) in at {
                    let r = [x, y, x + w, y + 7.0];
                    for clip in [false, true] {
                        let mut l = DisplayList::new();
                        if clip {
                            // Cuts the span one pixel in from each side.
                            l.push_clip([x + 1.0, y + 1.0, x + w - 1.0, y + 5.0]);
                        }
                        command(&mut l, kind, r, a);
                        if clip {
                            l.pop_clip();
                        }
                        // Whole, and under damage that cuts the span.
                        let cut = [x + w / 2.0 - 0.5, y + 1.5, x + w + 3.0, y + 5.5];
                        for damage in [&[][..], &[cut][..]] {
                            cases += 1;
                            let rows = draw(&font, W, H, &l, damage, false);
                            let reference = draw(&font, W, H, &l, damage, true);
                            let (n, at) = diff(&rows, &reference);
                            differing += n;
                            if n > 0 && first.is_none() {
                                first = Some(format!(
                                    "{kind:?} alpha {a} width {w} at ({x}, {y}) clip {clip} damage {damage:?}: \
                                     {n} bytes, first at byte {}",
                                    at.unwrap()
                                ));
                            }
                        }
                    }
                }
            }
        }
    }

    // The plan's scenes, at scales 1 and 1.5, whole and in three strips,
    // with and without its images. Large enough to band under `threads`
    // (asserted below), which only a list with no image does.
    let (sw, sh) = (1000u32, 560u32);
    let mut banded = 0;
    for (scale, images) in [(1.0f32, true), (1.5, true), (1.0, false), (1.5, false)] {
        let mut l = DisplayList::new();
        {
            let mut p = Scaled::new(&mut l, scale);
            p.rect([0.0, 0.0, 200.0, 130.0], Color(20, 60, 160, 128));
            for k in 0..6 {
                let y = 4.0 + k as f32 * 19.0;
                p.text([6.0, y, 200.0, y + 18.0], "The quick brown fox, judge my vow.", 14.0, Color(30, 34, 44, 255));
            }
            if images {
                p.image([10.0, 60.0, 110.0, 120.0], ImageId(1), Color(255, 255, 255, 255), 0);
                p.image([120.0, 90.0, 190.0, 129.5], ImageId(1), Color(255, 200, 160, 200), 0);
            }
            p.gradient(
                [100.0, 20.0, 200.0, 120.0],
                Stops::two(Color(20, 60, 160, 150), Color(240, 200, 90, 90)),
                GradShape::Linear { angle: 0.7 },
                0.0,
            );
        }
        let pt = |x: f32, y: f32| Point { x: x * scale, y: y * scale };
        let els = [PathEl::Move(pt(20.0, 20.0)), PathEl::Cubic(pt(80.0, 0.0), pt(120.0, 90.0), pt(30.0, 100.0)), PathEl::Close];
        l.path(&els, AFFINE_IDENTITY, PathPaint {
            fill: Color(0, 0, 0, 0),
            stroke: Color(200, 30, 40, 180),
            width: 2.5 * scale,
        });
        let strips = [[0.0, 0.0, sw as f32, 61.3], [0.0, 61.3, sw as f32, 140.0], [0.0, 140.0, sw as f32, sh as f32]];
        // Only the scenes with no image: a frame with one renders on one
        // thread (`Canvas::render_banded`).
        if !images && canvas(&font, sw, sh, &l).bands_for_list(&l, None) > 1 {
            banded += 1;
        }
        for damage in [&[][..], &strips[..]] {
            cases += 1;
            let rows = draw(&font, sw, sh, &l, damage, false);
            let reference = draw(&font, sw, sh, &l, damage, true);
            let (n, at) = diff(&rows, &reference);
            differing += n;
            if n > 0 && first.is_none() {
                first = Some(format!("scene at scale {scale}, {} strips: {n} bytes, first at byte {}", damage.len(), at.unwrap()));
            }
        }
    }

    // Under `threads` the two scenes with no image are banded whole.
    #[cfg(feature = "threads")]
    assert_eq!(banded, 2, "the scenes with no image did not band");
    #[cfg(not(feature = "threads"))]
    assert_eq!(banded, 0);
    let after = row_kernel_counts();
    let rows: Vec<u64> = after.iter().zip(before).map(|(a, b)| a - b).collect();
    println!(
        "cases {cases}, rows through the row kernels {rows:?} [span, image, gradient] \
         (bound above 0 per command kind), banded scenes {banded}, differing bytes {differing} (bound 0)"
    );
    assert!(rows.iter().all(|&n| n > 0), "a row kernel never ran: {rows:?}");
    assert_eq!(differing, 0, "the row kernels drew other bytes than the per-pixel blend: {}", first.unwrap_or_default());
}

