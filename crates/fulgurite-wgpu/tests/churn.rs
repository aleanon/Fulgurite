//! **What the GPU renderer retains, counted** — M97/T97.12
//! (`docs/plan-review-fixes-a24949d4.md`, R-k-shell-2).
//!
//! `tools/source-index/tests/cache_bounds.rs` (M98/T98.16) holds every
//! store a renderer keeps to a `bound:` line, by declared type; M97's
//! review planted a `HashSet`, a `Vec<(u64, Vec<u8>)>` and a
//! `Mutex<HashMap<..>>` the spelling-bound script before it could not
//! read, and R7 five more. This is the behaviour: a counting allocator reads the **live heap** after a
//! warm-up and again after [`FRAMES`] frames (each above what was live before
//! the renderer was made, so the face and the images are not in it) of changing text, images and
//! paths, each frame's content new (a counter's digits, an image id and
//! size from a rotating set of 64, a path whose control point moves), and
//! **the growth a frame must stay at or under [`SLOPE`] (16 B)**: the
//! least-squares slope through [`SAMPLES`] troughs of the live heap across
//! a window at least as long as everything before it (M99/T99.21,
//! R-n-gates-1). A store that never evicts raises every trough and fails
//! it; a store bounded by bytes or by a per-frame clear does not. The
//! ratio of the two figures, M97/T97.12's bound against [`FACTOR`], is
//! printed as information: one 64 B allocation kept a frame read 1.3x and
//! passed it, and reads about 78 B a frame here. The atlases and the
//! placed runs, whose sizes are not heap, keep the [`FACTOR`] bound.
//!
//! **Since M98/T98.16 every frame also draws a gradient and, with
//! `shader`, a shader bracket; every [`GLASS_EVERY`]th frame glass,
//! frosted and liquid in turn; and the surface is resized every
//! [`RESIZE_EVERY`] frames between two sizes**, so a store only those feed
//! is exercised (a glass-fed store that keeps 1 KB a glass draw, on the
//! GPU: 0.970x and green before them, red with them).
//!
//! **What it does not hold**: statics that these frames never feed, `Bytes::forever` (one entry per font buffer installed) and
//! `lss.rs`'s `KEPT` and `NAMES` (one per live sheet reload). The churn
//! installs no face and reloads no sheet, so neither moves here, and they
//! are held where they are fed (`tests/font_sharing.rs`, `tests/lss_live.rs`).
//!
//! **The GPU's memory is not the heap.** A counting allocator sees the CPU
//! side alone, and R-k-gpu-1's 1 GiB was texture memory, so the GPU leg
//! also reads `Gpu::atlas_stats`: the glyph and image atlases' edges, the
//! path masks' texels and the placed runs' bytes, each after the warm-up
//! and after the churn, each held to the same factor (an atlas's edge
//! squared, since texels are what it costs). The software leg is
//! `fulgurite-shell/tests/churn.rs`.
//!
//! The counter is process-wide, so this binary has one test (the race M92
//! met when a counter shared a binary with parallel tests).


use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering};

use fulgurite::desc::Point;
use fulgurite::display::{Color, DisplayList, GradShape, ImageId, Material, PathEl, PathPaint, Stops, AFFINE_IDENTITY};
use fulgurite_shell::text::FontStack;
use fulgurite_wgpu::Gpu;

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

/// The bound on the atlases (their edge squared, the placed runs' bytes):
/// after the churn over after the warm-up. The CPU heap's is the slope
/// ([`SLOPE`]) since M99/T99.21, its ratio printed as information.
const FACTOR: f64 = 2.0;
/// **The bound: growth a frame**, the least-squares slope of the live heap
/// over the churn window, in bytes a frame — M99/T99.21
/// (`docs/plan-review-fixes-a78486f0.md`, R-n-gates-1, Q7). Written before
/// the run: a quarter of the 64 B plant, and a store growing 16 B a frame
/// for a day at 60 fps holds 83 MB. The ratio bound before it (twice the
/// warm heap, M97/T97.12) passed a store growing 280 B a frame, because the
/// warm heap is dominated by stores already at their caps.
const SLOPE: f64 = 16.0;
/// Samples across the window (k >= 8), **each the least live heap of its
/// block of frames**: the trough a block's evictions leave. The GPU's heap
/// is a sawtooth (its placed-run store fills about 750 B a frame and
/// empties every ~4,000 frames, 2.6 MB of swing), and a fit through
/// instantaneous samples read 6.9 B a frame or -9.4 depending on where the
/// samples fell in the teeth; a store that never evicts raises every
/// trough by what it keeps, and a bounded one returns to it. A block is
/// longer than a tooth on both renderers (`FRAMES / SAMPLES`).
const SAMPLES: usize = 8;

/// The least-squares slope through `pts`, each a (frame, bytes) pair.
fn slope(pts: &[(f64, f64)]) -> f64 {
    let n = pts.len() as f64;
    let (mx, my) = (pts.iter().map(|p| p.0).sum::<f64>() / n, pts.iter().map(|p| p.1).sum::<f64>() / n);
    let sxy: f64 = pts.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
    let sxx: f64 = pts.iter().map(|p| (p.0 - mx) * (p.0 - mx)).sum();
    sxy / sxx
}

/// Past the placed-run store's count cap (`runs.rs`'s `CAP`, 4,096) twice,
/// so the warm figure is a store that has already evicted: the first
/// reading, after 500, measured the store still filling and read 5.06x.
const WARM: usize = 8_192;
/// Twice the plan's 10,000: a store that never evicts grows linearly, so
/// its ratio over an 8,192-frame warm-up is (8,192 + FRAMES) / 8,192, and
/// at 10,000 that sat at 2.29x, a hair over the bound. **40,000 since
/// M99/T99.21**, so each of [`SAMPLES`] blocks (5,000 frames) holds a whole
/// tooth of the heap's sawtooth.
const FRAMES: usize = 40_000;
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
    if k.is_multiple_of(GLASS_EVERY) {
        let material = if (k / GLASS_EVERY).is_multiple_of(2) { Material::FROSTED } else { Material::LIQUID };
        l.glass([150.0 + g, 100.0, 260.0, 180.0], 8.0 + (k % 3) as f32, material);
    }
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

/// Glass is drawn every this many frames, frosted and liquid in turn: a
/// glass panel costs lavapipe about 9 ms a frame (`just gpu`'s Vulkan-only
/// leg), so on every frame the GPU churn ran past nextest's 240 s. One in
/// 32 still reads a store keeping 1 KB a glass draw at 32 B a frame, twice
/// [`SLOPE`].
const GLASS_EVERY: usize = 32;


fn face() -> FontStack {
    let b: &'static [u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../fulgurite-shell/tests/fonts/DejaVuSans.ttf"));
    FontStack::from_static(b, None).expect("the pinned face parses")
}

#[test]
fn the_gpu_keeps_a_bounded_heap_and_atlas_under_churn() {
    let face = face();
    let images: Box<dyn fulgurite::ImageSource> = Box::new(Images::new());
    let mut l = DisplayList::new();
    let mut text = String::with_capacity(64);
    let Some(mut g) = Gpu::headless(W, H) else {
        assert!(
            std::env::var("FULGURITE_REQUIRE_GPU").as_deref() != Ok("1"),
            "FULGURITE_REQUIRE_GPU=1 but no adapter: the churn gate compared nothing"
        );
        eprintln!("churn: no adapter -- skipping (a supported configuration)");
        return;
    };
    eprintln!("gpu: {}", g.adapter());
    // The device, its queues and the driver's own allocations are made
    // above; what the renderer holds is what its frames add after this.
    g.set_font(Some(&face));
    g.set_images(images);
    let page = Color(255, 255, 255, 255);
    let mut draw = |g: &mut Gpu, l: &mut DisplayList, k: usize| {
        frame(l, &mut text, k);
        let (w, h) = size_at(k);
        if k.is_multiple_of(RESIZE_EVERY) {
            g.resize(w, h);
        }
        let whole = [0.0, 0.0, w as f32, h as f32];
        g.draw(l, None, Some((page, whole)));
        if k.is_multiple_of(64) {
            g.wait();
        }
    };
    draw(&mut g, &mut l, 0);
    g.wait();
    let base = live();
    for k in 1..WARM {
        draw(&mut g, &mut l, k);
    }
    g.wait();
    let warm = live() - base;
    let s0 = g.atlas_stats();
    // The window: at least as long as everything before it, SAMPLES
    // troughs across it.
    const { assert!(FRAMES >= WARM && SAMPLES >= 8, "setup: the window must be at least as long as the warm-up, with 8 samples or more") };
    let mut pts = Vec::new();
    for s in 0..SAMPLES {
        let (a, b) = (WARM + s * FRAMES / SAMPLES, WARM + (s + 1) * FRAMES / SAMPLES);
        let mut least = isize::MAX;
        for k in a..b {
            draw(&mut g, &mut l, k);
            least = least.min(live() - base);
        }
        pts.push((b as f64, least as f64));
    }
    g.wait();
    let after = live() - base;
    let s1 = g.atlas_stats();
    let per_frame = slope(&pts);
    let samples: Vec<i64> = pts.iter().map(|p| p.1 as i64).collect();
    println!("churn, gpu: CPU heap samples {samples:?}; growth {per_frame:.3} B a frame by least squares (bound {SLOPE} B a frame)");
    let texels = |e: u32| e as u64 * e as u64;
    let rows: [(&str, f64, f64); 4] = [
        ("glyph atlas, texels", texels(s0.glyph_size) as f64, texels(s1.glyph_size) as f64),
        ("image atlas, texels", texels(s0.image_size) as f64, texels(s1.image_size) as f64),
        ("path masks, texels", s0.path_texels as f64, s1.path_texels as f64),
        ("placed runs, bytes", s0.run_bytes as f64, s1.run_bytes as f64),
    ];
    let mut bad = Vec::new();
    println!(
        "churn, gpu: CPU heap, bytes above the first frame: {warm} after {WARM} warm frames, {after} after {FRAMES} more ({:.3}x, printed only)",
        after as f64 / warm.max(1) as f64
    );
    if per_frame > SLOPE {
        bad.push(format!("CPU heap grew {per_frame:.3} B a frame (bound {SLOPE}): {samples:?}"));
    }
    for (what, w, a) in rows {
        println!("churn, gpu: {what}: {w} after {WARM} warm frames, {a} after {FRAMES} more ({:.3}x; bound {FACTOR}x)", a / w.max(1.0));
        if a > w.max(1.0) * FACTOR {
            bad.push(format!("{what}: {w} -> {a}"));
        }
    }
    assert!(s1.glyph_size > 0 && s0.run_bytes > 0, "setup: the frames drew no text ({s0:?})");
    assert!(bad.is_empty(), "the GPU renderer grew over {FRAMES} frames past its bounds ({SLOPE} B a frame of heap, {FACTOR}x of each atlas): {bad:?}");
}
