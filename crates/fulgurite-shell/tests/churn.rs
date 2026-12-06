//! **What the software renderer retains, counted** — M97/T97.12
//! (`docs/plan-review-fixes-a24949d4.md`, R-k-shell-2).
//!
//! `tools/source-index/tests/cache_bounds.rs` (M98/T98.16) holds every
//! store a renderer keeps to a `bound:` line, by declared type; M97's
//! review planted a `HashSet`, a `Vec<(u64, Vec<u8>)>` and a
//! `Mutex<HashMap<..>>` the spelling-bound script before it could not
//! read, and R7 five more. This is the behaviour: a counting allocator reads the **live heap** after a
//! warm-up and again after 10,000 frames (each above what was live before
//! the renderer was made, so the face and the images are not in it) of changing text, images and
//! paths, each frame's content new (a counter's digits, an image id and
//! size from a rotating set of 64, a path whose control point moves), and
//! the second figure must stay under the first times [`FACTOR`], which was
//! written before the first run. A store that never evicts grows with the
//! frames and fails it; a store bounded by bytes or by a per-frame clear
//! does not.
//!
//! **Since M98/T98.16 every frame also draws glass (frosted and liquid in
//! turn), a gradient and, with `shader`, a shader bracket, and the surface
//! is resized every [`RESIZE_EVERY`] frames between two sizes**, so a store
//! only those feed is exercised: a glass-fed store that keeps 1 KB a frame
//! read 0.97x before them and 2.71x with them, on the GPU.
//!
//! **What it does not hold**: statics that these frames never feed, `Bytes::forever` (one entry per font buffer installed) and
//! `lss.rs`'s `KEPT` and `NAMES` (one per live sheet reload). The churn
//! installs no face and reloads no sheet, so neither moves here, and they
//! are held where they are fed (`tests/font_sharing.rs`, `tests/lss_live.rs`).
//!
//! The counter is process-wide, so this binary has one test (the race M92
//! met when a counter shared a binary with parallel tests).

#[path = "fonts/pinned.rs"]
mod pinned;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering};

use fulgurite::desc::Point;
use fulgurite::display::{Color, DisplayList, GradShape, ImageId, Material, PathEl, PathPaint, Stops, AFFINE_IDENTITY};
use fulgurite::{Renderer, Scene};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::FontStack;

static LIVE: AtomicIsize = AtomicIsize::new(0);

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        LIVE.fetch_add(l.size() as isize, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size() as isize, Ordering::Relaxed);
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        LIVE.fetch_add(l.size() as isize, Ordering::Relaxed);
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        LIVE.fetch_add(new as isize - l.size() as isize, Ordering::Relaxed);
        unsafe { System.realloc(p, l, new) }
    }
}

#[global_allocator]
static A: Counting = Counting;

fn live() -> isize {
    LIVE.load(Ordering::Relaxed)
}

/// The bound: the live heap after the churn, over the live heap after the
/// warm-up. Written before the first run, not fitted to it.
const FACTOR: f64 = 2.0;
const WARM: usize = 500;
const FRAMES: usize = 10_000;
const W: u32 = 320;
const H: u32 = 200;
/// Image ids the frames rotate through, each its own size.
const IDS: u32 = 64;

/// Every id is a `(4 + id % 8)`-pixel square of one colour per id.
struct Images(Vec<Vec<u8>>);

impl Images {
    fn new() -> Self {
        Images((0..IDS).map(|id| vec![(id * 4) as u8; ((4 + id % 8) * (4 + id % 8) * 4) as usize]).collect())
    }
}

impl fulgurite::ImageSource for Images {
    fn image(&self, id: ImageId, _: u32) -> Option<(u32, u32, &[u8])> {
        let i = id.0 % IDS;
        let e = 4 + i % 8;
        Some((e, e, &self.0[i as usize]))
    }
}

/// Frame `k`: text no earlier frame drew, an image from the rotation and a
/// path whose control point moves.
fn frame(l: &mut DisplayList, text: &mut String, k: usize) {
    use std::fmt::Write;
    l.clear();
    text.clear();
    write!(text, "frame {k} of the churn, {}", k * 7919).unwrap();
    l.text([8.0, 8.0, 312.0, 30.0], text, 14.0 + (k % 5) as f32, Color(20, 20, 20, 255));
    let id = ImageId(k as u32 * 13 % IDS);
    l.image([20.0, 40.0, 60.0, 80.0], id, Color(255, 255, 255, 255), 0);
    let p = |x: f32, y: f32| Point { x, y };
    let c = (k % 97) as f32;
    let els = [
        PathEl::Move(p(100.0, 60.0)),
        PathEl::Line(p(200.0 + c, 70.0)),
        PathEl::Quad(p(220.0, 150.0 - c / 2.0), p(110.0, 160.0)),
        PathEl::Close,
    ];
    l.path(&els, AFFINE_IDENTITY, PathPaint { fill: Color(40, 90, 200, 255), stroke: Color(0, 0, 0, 255), width: 1.5 });
    // M98/T98.16 (R-m-gpu-1): glass, a gradient and, with `shader`, a
    // shader bracket, each changing every frame, so a store only they feed
    // is exercised too.
    let g = (k % 23) as f32;
    let stops = Stops::two(Color(200, 40, 40, 255), Color(40, 40, 200, 255));
    l.gradient([230.0, 120.0, 310.0 - g, 190.0], stops, GradShape::Linear { angle: g / 10.0 }, 4.0);
    let material = if k.is_multiple_of(2) { Material::FROSTED } else { Material::LIQUID };
    l.glass([150.0 + g, 100.0, 260.0, 180.0], 8.0 + (k % 3) as f32, material);
    #[cfg(fulgurite_shader)]
    {
        l.shader([10.0, 100.0, 90.0, 180.0], fulgurite::display::ShaderId((k % 4) as u16), &[k as u8; 16]);
        l.rect([10.0, 100.0, 90.0, 180.0], Color(90, 160, 90, 255));
        l.shader_end();
    }
}

/// The surface's size at frame `k`: it alternates every [`RESIZE_EVERY`]
/// frames between two (M98/T98.16), so a store sized by the surface is fed
/// a resize as a window's is.
fn size_at(k: usize) -> (u32, u32) {
    if (k / RESIZE_EVERY).is_multiple_of(2) {
        (W, H)
    } else {
        (W - 40, H + 24)
    }
}

const RESIZE_EVERY: usize = 50;

#[test]
fn the_canvas_keeps_a_bounded_heap_under_churn() {
    let face = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    let images: Box<dyn fulgurite::ImageSource> = Box::new(Images::new());
    let mut l = DisplayList::new();
    let mut text = String::with_capacity(64);
    // What the renderer holds is the heap above this: the face, the
    // images' pixels and the test's own buffers are not the renderer's, and
    // a bound on a total they dominate could not be exceeded by a store
    // that grows a few bytes a frame (the "wrong quantity" shape).
    let base = live();
    let mut c = Canvas::with_font(W, H, &face);
    c.images = Some(images);
    let mut draw = |c: &mut Canvas, l: &mut DisplayList, k: usize| {
        frame(l, &mut text, k);
        let (w, h) = size_at(k);
        if k.is_multiple_of(RESIZE_EVERY) {
            c.resize(w, h);
        }
        c.clear(Color(255, 255, 255, 255));
        c.render_scene(Scene::whole(l, w, h));
    };
    for k in 0..WARM {
        draw(&mut c, &mut l, k);
    }
    let warm = live() - base;
    for k in WARM..WARM + FRAMES {
        draw(&mut c, &mut l, k);
    }
    let after = live() - base;
    let bound = (warm as f64 * FACTOR) as isize;
    println!(
        "churn, canvas: the renderer holds {warm} B of live heap (above {base} B of face, images and buffers) after {WARM} warm frames, {after} B after {FRAMES} more of new text, \
         images and paths ({:+} B, {:.3}x; bound {FACTOR}x, {bound} B)",
        after - warm,
        after as f64 / warm as f64
    );
    assert!(warm > 0, "setup: the counter saw no heap");
    assert!(after <= bound, "the canvas's live heap grew from {warm} B to {after} B over {FRAMES} frames, over {FACTOR}x");
}
