//! **What the `alloc` tier does when the heap runs out** — M92/T92.45
//! (R-g-robust-4; `docs/results-embedded.md`, "When the heap runs out").
//!
//! Every growth in the `alloc` tier is an infallible allocation: a
//! `Repeat`'s window of row instances, an arena's states, the text a
//! `String` row holds. Nothing calls try_reserve. So a frame that asks
//! for more than the heap has does not degrade: the allocator answers
//! null, Rust calls the allocation-error handler, and the program ends.
//! Under `std` that handler prints "memory allocation of N bytes failed"
//! and aborts; on a `no_std` firmware with `alloc` it is the firmware's
//! panic handler. This test records that, as the behaviour today. Whether
//! frame-path growth should degrade instead is filed, not designed here
//! (`docs/results-review-d06e7bec.md` §7, R-g-close-53).
//!
//! The heap is capped by this test's own global allocator at
//! [`CAP`] bytes live, armed only around the frame. An abort cannot be
//! caught in-process, so each case runs in a child: this test binary
//! again, with `FULGURITE_HEAP_CASE` naming the case, and the parent reads
//! the child's signal and its last line.
//!
//! `just thumb` runs it with the fixture's `alloc` feature, against the
//! `no_std` core, as `tests/row_state.rs` is run.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use embedded::face::FACE;
use embedded::VIEW;
use fulgurite::font::BakedFace;
use fulgurite::prelude::*;
use fulgurite::repeat::Repeat;
use fulgurite::{pass, NodeState, Style};
use fulgurite_widgets::prelude::*;

/// The heap a frame may hold live: 64 KB, a device-sized heap (the M13
/// device has 128 KB of RAM in all, `docs/plan-embedded.md` T13.0).
const CAP: usize = 64 * 1024;

static ARMED: AtomicBool = AtomicBool::new(false);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

/// `System`, counting live bytes, and refusing any request that would
/// take them past [`CAP`] while armed: the answer a fixed device heap
/// gives.
struct Capped;

unsafe impl GlobalAlloc for Capped {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let now = LIVE.load(Ordering::Relaxed);
        if ARMED.load(Ordering::Relaxed) && now + l.size() > CAP {
            return std::ptr::null_mut();
        }
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            let live = LIVE.fetch_add(l.size(), Ordering::Relaxed) + l.size();
            PEAK.fetch_max(live, Ordering::Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Ordering::Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static A: Capped = Capped;

fn bind_row(row: &mut Label<String>, i: usize, _: &()) {
    fulgurite::bind::format_into(row, format_args!("row {i}"));
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("list")]
    list: Repeat<Label<String>, ()>,
}

/// One frame of a repeater of `count` rows `extent` px apart in the
/// device's 240 px panel, with the cap armed if `armed`: the heap the
/// frame held at its peak, and the rows it materialized.
fn frame(count: usize, extent: f32, armed: bool) -> (usize, usize) {
    let mut ui = Ui { list: Repeat::new(count, extent, bind_row) };
    let mut st = vec![NodeState::default(); Ui::NODE_COUNT];
    let mut sty = vec![Style::default(); Ui::NODE_COUNT];
    pass::default_styles_into(&ui, &mut sty);
    let mut face: BakedFace = FACE;
    let base = LIVE.load(Ordering::Relaxed);
    PEAK.store(base, Ordering::Relaxed);
    ARMED.store(armed, Ordering::Relaxed);
    {
        let mut cx = fulgurite::cx::LayoutCx::new(&mut face);
        pass::layout_with(&mut ui, &mut cx, &sty, &mut st, VIEW);
    }
    ARMED.store(false, Ordering::Relaxed);
    (PEAK.load(Ordering::Relaxed) - base, ui.list.window_len())
}

/// The cases a child runs, by name.
fn case(name: &str) {
    match name {
        // The window MAX_WINDOW allows: 240 px of 0.05 px rows.
        "past" => {
            let (peak, rows) = frame(100_000, 0.05, true);
            println!("past the cap: {rows} rows, peak {peak} B -- the frame completed");
        }
        // Nineteen 16 px rows of the device's panel: what fits.
        "within" => {
            let (peak, rows) = frame(1_000, 16.0, true);
            println!("within the cap: {rows} rows, peak {peak} B of {CAP}");
        }
        other => panic!("no heap case {other:?}"),
    }
}

/// Run `name` in a child process: its exit status and its output.
fn child(name: &str) -> std::process::Output {
    std::process::Command::new(std::env::current_exe().expect("this test binary"))
        .args(["--exact", "the_alloc_tier_aborts_when_a_frame_outgrows_the_heap", "--nocapture", "--test-threads=1"])
        .env("FULGURITE_HEAP_CASE", name)
        .output()
        .expect("run this test binary as a child")
}

/// A repeater whose window outgrows a 64 KB heap ends the program in the
/// frame that asked: SIGABRT, with the standard library's
/// allocation-error line naming the request. One whose window fits
/// completes under the same cap.
///
/// *Injection*: the "past" case with the cap disarmed (`frame(.., false)`)
/// completes, and "the frame aborted: it completed instead" fires. The
/// "within" case is the gate accepting good input. The request refused
/// is the arena's states for the window, 4,096 rows of `NodeState`.
#[test]
fn the_alloc_tier_aborts_when_a_frame_outgrows_the_heap() {
    use std::os::unix::process::ExitStatusExt;
    // In the child: the case, and nothing else.
    if let Ok(c) = std::env::var("FULGURITE_HEAP_CASE") {
        case(&c);
        std::process::exit(0);
    }
    // The setup, uncapped: what each frame asks of the heap.
    let (need, rows) = frame(100_000, 0.05, false);
    println!("uncapped: {rows} rows materialized, {need} B of heap at the frame's peak (cap {CAP})");
    assert_eq!(rows, Repeat::<Label<String>, ()>::MAX_WINDOW, "setup: the window is not MAX_WINDOW's");
    assert!(need > CAP, "setup: the frame needs {need} B, not more than the {CAP} B cap");
    let (small, few) = frame(1_000, 16.0, false);
    assert!(small < CAP && few > 0, "setup: the small frame needs {small} B for {few} rows, not under the cap");

    let past = child("past");
    let err = String::from_utf8_lossy(&past.stderr);
    let line = err.lines().find(|l| l.starts_with("memory allocation of")).unwrap_or("");
    let finished = String::from_utf8_lossy(&past.stdout).contains("the frame completed");
    println!("past the cap: status {:?}, signal {:?}, stderr {line:?}, frame completed {finished}", past.status.code(), past.status.signal());
    assert!(!finished, "the frame aborted: it completed instead");
    assert_eq!(past.status.signal(), Some(6), "the frame aborted: expected SIGABRT, got {:?}", past.status);
    let asked: usize = line
        .strip_prefix("memory allocation of ")
        .and_then(|r| r.split(' ').next())
        .and_then(|n| n.parse().ok())
        .expect("the standard library's allocation-error line, naming the request");
    println!("the request refused: {asked} B, with the cap at {CAP} B live");
    assert!(asked > 0, "a refused request of 0 B");

    let within = child("within");
    let out = String::from_utf8_lossy(&within.stdout);
    let said = out.split("within the cap: ").nth(1).and_then(|r| r.lines().next()).unwrap_or("");
    println!("within the cap: status {:?}, {said:?}", within.status.code());
    assert!(within.status.success(), "a frame that fits the cap did not complete: {:?}", within.status);
    assert!(said.contains(" rows, peak "), "setup: the child did not run the frame that fits");
}
