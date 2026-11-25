//! **What one command kind costs the software canvas per pixel** —
//! M92/T92.64 and T92.65's arm, for `docs/results-wide-stores.md`
//! ("Blending by rows").
//!
//! Each row is one scene at 1920x1080, rendered whole onto a cleared
//! canvas, and timed without the clear: the minimum of 50, one line a
//! row. A comparison runs two builds of this binary interleaved, eight
//! times a side under `just bench-lock`, and takes each row's median,
//! minimum and maximum — the plan's rule 1
//! (`docs/plan-goal-fixes-d06e7bec.md` §1). A row's own spread is what a
//! change to it is judged against. One argument runs one row by name.
//!
//! The rows are the plan's arm and one per command kind the row kernels
//! touch:
//!
//! - `rect a255` and `rect a128`: a full-window fill, opaque (the wide
//!   store, the floor) and at half alpha (R-g-raster-4's scrim);
//! - `text`: a paragraph on the pinned real face (DejaVu Sans), 46 lines
//!   of 16 px text across the window, the glyph cache warm;
//! - `image 1:1` and `image tint`: a 1920x1080 opaque image drawn
//!   unscaled with `Color(255, 255, 255, 255)`, and the same scaled 1.5x with a tint
//!   (R-g-raster-8's second half);
//! - `gradient`: a vertical two-stop opaque gradient over the window
//!   (R-g-raster-8's first half), and `gradient a160` the same at a
//!   translucent stop;
//! - `path`: a filled circle of radius 500 at alpha 200;
//! - `stroke` and `rounded`: a 1000x40 border of radius 8 and width 1,
//!   against the same box filled (R-g-raster-7, T92.65), 40 of each;
//! - `cards` and `cards, no store`: 120 cards (a shadow, a rounded fill,
//!   a border, two lines of text) on a canvas with the image store and on
//!   one without (R-g-raster-2, T92.65). The scene draws no image, so the
//!   two differ only where a registered store keeps a frame on one
//!   thread: built `--features threads`.
//!
//! Every buffer is read after the render (`black_box`), the face's glyph
//! cache is filled by a warm-up render, and nothing here allocates per
//! iteration.

use std::hint::black_box;
use std::time::Instant;

use fulgurite::display::{
    Color, DisplayList, GradShape, ImageId, PathEl, PathPaint, Stops, AFFINE_IDENTITY,
};
use fulgurite::desc::Point;
use fulgurite::{Damage, Renderer, Scene};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::FontStack;

const W: u32 = 1920;
const H: u32 = 1080;
const GROUND: Color = Color(250, 250, 250, 255);

static FACE: &[u8] = include_bytes!("../../../crates/fulgurite-shell/tests/fonts/DejaVuSans.ttf");

/// One opaque 1920x1080 image with structure in it, so a blend that
/// misreads a channel shows.
struct Store(Vec<u8>);

impl fulgurite::ImageSource for Store {
    fn image(&self, _: ImageId, _: u32) -> Option<(u32, u32, &[u8])> {
        Some((W, H, &self.0))
    }
}

fn store() -> Store {
    let mut px = vec![0u8; (W * H * 4) as usize];
    for (i, p) in px.chunks_exact_mut(4).enumerate() {
        let (x, y) = (i as u32 % W, i as u32 / W);
        p.copy_from_slice(&[(x % 251) as u8, (y % 241) as u8, ((x + y) % 239) as u8, 255]);
    }
    Store(px)
}

fn paragraph(l: &mut DisplayList) {
    let line = "The quick brown fox jumps over the lazy dog; pack my box with five dozen liquor jugs, \
                sphinx of black quartz judge my vow.";
    for k in 0..46 {
        let y = 8.0 + k as f32 * 23.0;
        l.text([8.0, y, W as f32 - 8.0, y + 22.0], line, 16.0, Color(30, 34, 44, 255));
    }
}

fn circle(l: &mut DisplayList) {
    // Four cubics, the usual circle approximation.
    let (cx, cy, r) = (960.0f32, 540.0f32, 500.0f32);
    let k = 0.552_284_8 * r;
    let p = |x: f32, y: f32| Point { x, y };
    let els = [
        PathEl::Move(p(cx + r, cy)),
        PathEl::Cubic(p(cx + r, cy + k), p(cx + k, cy + r), p(cx, cy + r)),
        PathEl::Cubic(p(cx - k, cy + r), p(cx - r, cy + k), p(cx - r, cy)),
        PathEl::Cubic(p(cx - r, cy - k), p(cx - k, cy - r), p(cx, cy - r)),
        PathEl::Cubic(p(cx + k, cy - r), p(cx + r, cy - k), p(cx + r, cy)),
        PathEl::Close,
    ];
    let paint = PathPaint { fill: Color(40, 90, 200, 200), stroke: Color(0, 0, 0, 0), width: 0.0 };
    l.path(&els, AFFINE_IDENTITY, paint);
}

fn boxes(l: &mut DisplayList, stroked: bool) {
    for k in 0..40 {
        let (x, y) = (400.0 + (k % 2) as f32 * 0.5, 10.0 + k as f32 * 26.0);
        let r = [x, y, x + 1000.0, y + 40.0];
        if stroked {
            l.stroked_rect(r, Color(30, 34, 44, 255), 8.0, 1.0);
        } else {
            l.rounded_rect(r, Color(30, 34, 44, 255), 8.0);
        }
    }
}

fn cards(l: &mut DisplayList) {
    for k in 0..120 {
        let (x, y) = (12.0 + (k % 12) as f32 * 158.0, 12.0 + (k / 12) as f32 * 106.0);
        let r = [x, y, x + 146.0, y + 94.0];
        l.shadow(r, 8.0, 6.0, None, fulgurite::display::SHADOW_COLOR);
        l.rounded_rect(r, Color(255, 255, 255, 255), 8.0);
        l.stroked_rect(r, Color(200, 205, 215, 255), 8.0, 1.0);
        l.text([x + 10.0, y + 10.0, x + 140.0, y + 30.0], "Card title", 16.0, Color(30, 34, 44, 255));
        l.text([x + 10.0, y + 40.0, x + 140.0, y + 58.0], "a line of body text", 13.0, Color(90, 94, 104, 255));
    }
}

fn scenes() -> Vec<(&'static str, DisplayList)> {
    let whole = [0.0, 0.0, W as f32, H as f32];
    let mut out = Vec::new();
    let mut l = DisplayList::new();
    l.rect(whole, Color(20, 60, 160, 255));
    out.push(("rect a255", l));
    let mut l = DisplayList::new();
    l.rect(whole, Color(20, 60, 160, 128));
    out.push(("rect a128", l));
    let mut l = DisplayList::new();
    paragraph(&mut l);
    out.push(("text", l));
    let mut l = DisplayList::new();
    l.image(whole, ImageId(1), Color(255, 255, 255, 255), 0);
    out.push(("image 1:1", l));
    let mut l = DisplayList::new();
    l.image([0.0, 0.0, W as f32 * 1.5, H as f32 * 1.5], ImageId(1), Color(255, 200, 160, 255), 0);
    out.push(("image tint", l));
    let vertical = GradShape::Linear { angle: core::f32::consts::FRAC_PI_2 };
    let mut l = DisplayList::new();
    l.gradient(whole, Stops::two(Color(20, 60, 160, 255), Color(240, 200, 90, 255)), vertical, 0.0);
    out.push(("gradient", l));
    let mut l = DisplayList::new();
    l.gradient(whole, Stops::two(Color(20, 60, 160, 160), Color(240, 200, 90, 160)), vertical, 0.0);
    out.push(("gradient a160", l));
    let mut l = DisplayList::new();
    circle(&mut l);
    out.push(("path", l));
    let mut l = DisplayList::new();
    boxes(&mut l, true);
    out.push(("stroke", l));
    let mut l = DisplayList::new();
    boxes(&mut l, false);
    out.push(("rounded", l));
    let mut l = DisplayList::new();
    cards(&mut l);
    out.push(("cards", l.clone()));
    out.push(("cards, no store", l));
    out
}

fn main() {
    let only: Option<String> = std::env::args().nth(1);
    let font = FontStack::from_bytes(FACE, None).expect("the pinned face parses");
    let mut stored = Canvas::with_font(W, H, &font);
    stored.images = Some(Box::new(store()));
    let mut bare = Canvas::with_font(W, H, &font);
    println!("raster rows: one scene per row, {W}x{H}, render only, min of 50 (us)");
    for (name, list) in scenes() {
        if only.as_deref().is_some_and(|o| o != name) {
            continue;
        }
        let canvas = if name == "cards, no store" { &mut bare } else { &mut stored };
        let mut lo = f64::INFINITY;
        for i in 0..53 {
            canvas.clear(GROUND);
            let t = Instant::now();
            canvas.render_scene(Scene { damage: Damage::All, ..Scene::whole(black_box(&list), W, H) });
            let us = t.elapsed().as_secs_f64() * 1e6;
            black_box(&canvas.pixels[(W * H * 2) as usize]);
            // Three warm-up renders: the glyph cache, the path scratch.
            if i >= 3 {
                lo = lo.min(us);
            }
        }
        // A checksum, so a row that drew nothing is visible beside its time.
        let sum = canvas.pixels.iter().fold(0u64, |a, &b| a.wrapping_mul(31).wrapping_add(b as u64));
        println!("{name:<16}{lo:>10.1}  {sum:016x}");
    }
}
