//! **Gate: a banded frame allocates nothing, on any thread** — M50/T50.0,
//! for R18-F4.
//!
//! `alloc_gate.rs` counts per thread, which is what makes it correct
//! under `cargo test`'s parallel threads — and what makes it blind to the
//! threaded rasteriser: a band worker's allocations land on the worker's
//! counter, which no assertion reads. Its fixtures are 320×200, which
//! never bands anyway. So this is its own binary, with **one** test and a
//! process-wide counter that is armed only around the frames it bounds:
//! nothing else runs in the process while it is armed, so every
//! allocation it sees belongs to the frame, on whichever thread made it.
//!
//! The setup is asserted before the quantity (`docs/plan-raster-
//! allocation.md` §0 rule 3): the canvas must band, or a zero here would
//! be a zero for a single-band frame, which `alloc_gate.rs` already
//! proves.
//!
//! `required-features = ["threads"]`; `just threads` runs it with
//! `fonts` as well, so the bands draw real glyphs, and with
//! `--nocapture`, which it needs: under libtest's output capture each
//! spawned worker inherits the capture and the frame thread reads 41
//! allocations a frame against the budget's 25.
//!
//! **The bound is an exact budget, not zero — a recorded decision**
//! (M50/T50.4; `docs/results-allocation.md`, "The threaded rasteriser's
//! budget"). A worker pool created once cannot borrow a frame's list or
//! pixel rows without `unsafe`, which this crate forbids, so a pool must
//! copy the banded rows out and back every frame: 615 µs at 1080p against
//! a 216 µs banded frame (`benches --bin banded_pool`, §5's kill rule). So
//! the scoped spawn stays and its cost is stated: `std` allocates three
//! times per spawned worker and once for the scope, on the frame thread,
//! and frees as many. That bound is exact. A worker's own code — marked by
//! `software::in_band_worker`, a test-only counter (`raster-counters`) —
//! is bound at zero, so an allocation a worker adds on any thread fails
//! it. That bound held only on an idle machine until R-k-close-19: which
//! strips a worker draws is the scheduler's choice, so under load a worker
//! could meet its heaviest strip late and grow its own scratch then (10
//! runs of 60 failed beside twice the core count of busy loops). Every
//! worker's scratch is now levelled to the pool's largest after a frame.
//!
//! **What is neither**: `std`'s stack-overflow handler keeps a registry of
//! running threads, a `BTreeMap` that each spawned thread enters as it
//! starts, before the worker's code runs; now and then an insert splits a
//! node, allocating on the new thread (a 544 B leaf and a 640 B internal
//! node, found by a backtrace in this allocator). It is `std`'s, it is
//! not every frame, and it is printed as the remainder rather than
//! bounded — a bound of zero on it failed one run in three.
// A test target is its own crate root, so the library's Android allow of
// `missing_const_for_thread_local` does not reach it (R-g-close-62;
// the reason is at the library root's attribute, R-g-close-54).
#![cfg_attr(target_os = "android", allow(clippy::missing_const_for_thread_local))]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

use fulgurite::display::{Color, DisplayList, PathEl, PathPaint, AFFINE_IDENTITY};
use fulgurite::Point;
use fulgurite::Renderer;
use fulgurite_shell::software::Canvas;

/// Counting only while armed, so the harness's own allocations before
/// and after the counted frames are not the frame's.
static ARMED: AtomicBool = AtomicBool::new(false);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static FREES: AtomicUsize = AtomicUsize::new(0);

/// Allocations a band worker's own code made (`in_band_worker`).
static WORKER: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    /// The frame thread's share, printed beside the process-wide count so
    /// the difference — the workers' — is visible.
    static MINE: Cell<usize> = const { Cell::new(0) };
}

struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if ARMED.load(Relaxed) {
            ALLOCS.fetch_add(1, Relaxed);
            let _ = MINE.try_with(|c| c.set(c.get() + 1));
            if fulgurite_shell::software::in_band_worker() {
                WORKER.fetch_add(1, Relaxed);
            }
        }
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if ARMED.load(Relaxed) {
            FREES.fetch_add(1, Relaxed);
        }
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

/// A 1080p list: rows of cards with a label each, so every band draws
/// rects and text, and a path the full height of the frame, so every
/// strip rasterises one (M91/T91.33, R-shell-raster-2: until then the
/// scene had no path, and each strip's fresh `PathScratch` allocating
/// was invisible). No glass panel: a list with one never bands
/// (`Canvas::bands_for_list`), so it could not be measured here.
fn scene(w: u32, h: u32) -> DisplayList {
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, w as f32, h as f32], Color(245, 245, 250, 255));
    let mut y = 4.0;
    let mut k = 0;
    while y + 24.0 < h as f32 {
        l.rounded_rect([8.0, y, w as f32 - 8.0, y + 22.0], Color(220, 225, 240, 255), 4.0);
        l.text([16.0, y + 2.0, w as f32 - 16.0, y + 20.0], &format!("row {k}: the quick brown fox"), 14.0, Color(20, 20, 30, 255));
        y += 26.0;
        k += 1;
    }
    let p = |x: f32, y: f32| Point { x, y };
    let (x0, x1, y0, y1) = (w as f32 - 220.0, w as f32 - 40.0, 10.0, h as f32 - 10.0);
    let els = [
        PathEl::Move(p(x0, y0)),
        PathEl::Line(p(x1, y0 + 40.0)),
        PathEl::Quad(p(x1 + 30.0, h as f32 / 2.0), p(x1, y1 - 40.0)),
        PathEl::Line(p(x0, y1)),
        PathEl::Close,
    ];
    l.path(&els, AFFINE_IDENTITY, PathPaint { fill: Color(120, 40, 160, 160), stroke: Color(20, 20, 20, 255), width: 3.0 });
    l
}

/// The path's column, so the setup can assert it was drawn top to
/// bottom, in every strip.
const PATH_PROBE_X: u32 = 1920 - 130;

fn canvas(w: u32, h: u32) -> Canvas {
    #[cfg(feature = "fonts")]
    {
        #[path = "fonts/pinned.rs"]
        mod pinned;
        let f = fulgurite_shell::text::FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
        Canvas::with_font(w, h, &f)
    }
    #[cfg(not(feature = "fonts"))]
    Canvas::new(w, h)
}

/// Allocations `std::thread::scope` makes per spawned worker (the
/// thread's handle, its result packet and the boxed closure) and per
/// scope — measured, not assumed: T50.0's red run read 25 a frame at 8
/// bands, every one on the frame thread.
const PER_WORKER: usize = 3;
const PER_SCOPE: usize = 1;

#[test]
fn a_banded_frame_allocates_only_its_spawns_on_any_thread() {
    let (w, h) = (1920u32, 1080u32);
    let list = scene(w, h);
    let mut c = canvas(w, h);
    let bands = c.bands_for_list(&list, None);
    let strips = c.strips_for(None);
    assert!(bands >= 2, "setup: a {w}x{h} full redraw bands into {bands}, so this would measure one thread");

    for _ in 0..5 {
        c.render_scene(fulgurite::Scene::whole(&list, w, h));
    }
    // Setup: the path inked rows across the whole frame, so every strip
    // the workers take rasterised part of it. The frame thread draws no
    // strip at all (every strip goes to a spawned worker), so a path
    // allocation can only be counted as a worker's.
    let inked = (0..h).filter(|&y| {
        let i = ((y * w + PATH_PROBE_X) * 4) as usize;
        c.pixels[i..i + 3] != [245, 245, 250]
    });
    let (first, last, n) = inked.fold((u32::MAX, 0, 0), |(f, l, n), y| (f.min(y), l.max(y), n + 1));
    println!("setup: the path inks {n} rows at x {PATH_PROBE_X}, {first}..={last} of {h}; {bands} workers");
    assert!(first < 60 && last > h - 60, "setup: the path does not span the frame ({first}..={last})");
    const N: usize = 20;
    let mine0 = MINE.with(Cell::get);
    ARMED.store(true, Relaxed);
    for _ in 0..N {
        c.render_scene(fulgurite::Scene::whole(&list, w, h));
    }
    ARMED.store(false, Relaxed);
    let (a, f) = (ALLOCS.load(Relaxed), FREES.load(Relaxed));
    let mine = MINE.with(Cell::get) - mine0;
    let worker = WORKER.load(Relaxed);
    let bound = PER_WORKER * bands + PER_SCOPE;
    println!(
        "bands={bands} (workers), strips={strips}, allocs/frame process-wide {:.2}, frees/frame {:.2}; frame-thread {:.2} (bound exactly {bound}), \
         worker code {:.2} (bound 0), std thread start {:.2} (printed); {N} frames of {w}x{h}",
        a as f64 / N as f64,
        f as f64 / N as f64,
        mine as f64 / N as f64,
        worker as f64 / N as f64,
        (a - mine - worker) as f64 / N as f64
    );
    assert_eq!(mine, bound * N, "the frame thread's allocations are off the spawn budget ({bound}/frame at {bands} bands): {mine} over {N} frames");
    assert_eq!(worker, 0, "a band worker's own code allocated {worker} times over {N} frames");
}
