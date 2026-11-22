//! **What the `alloc` tier does when the heap runs out** — M92/T92.45
//! (R-g-robust-4), and **how a consumer keeps a frame inside it** —
//! M93/T93.3 (R-g-close-53); `docs/results-embedded.md`, "When the heap
//! runs out".
//!
//! Every growth in the `alloc` tier is an infallible allocation: a
//! `Repeat`'s window of row instances, an arena's states, the text a
//! `String` row holds. Nothing calls try_reserve. So a frame that asks
//! for more than the heap has does not degrade: the allocator answers
//! null, Rust calls the allocation-error handler, and the program ends.
//! Under `std` that handler prints "memory allocation of N bytes failed"
//! and aborts; on a `no_std` firmware with `alloc` it is the firmware's
//! panic handler. **That is the policy** (T93.3 measured fallible growth
//! and decided against it), and this test still records it: the uncapped
//! case aborts.
//!
//! What T93.3 added is the consumer's half of the policy: a repeater's
//! window cap the consumer sets (`Repeat::with_window_cap`) and the
//! stated worst case of its own heap (`Repeat::heap_bound`). The same
//! 4,096-row ask with the cap set from the heap completes under the cap,
//! and a window that grows holds no more than the stated bound.
//!
//! The heap is capped by this test's own global allocator at
//! [`CAP`] bytes live, armed only around the frame. An abort cannot be
//! caught in-process, so each armed case runs in a child: this test
//! binary again, with `FULGURITE_HEAP_CASE` naming the case, and the
//! parent reads the child's signal and its last line.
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

type List = Repeat<Label<String>, ()>;

/// The heap a consumer budgets for a `"row N"` label's text (N below
/// 10^12 fits in 16 B): the row's own allocation, which
/// [`List::heap_bound`] says it does not count. Only the cap is computed
/// from it; every bound below adds the text the rows actually hold
/// ([`text_held`]), so this allowance cannot hide a buffer's overgrowth.
const TEXT_PER_ROW: usize = 16;

/// The heap the window's labels hold for their text, read from each
/// row's `String`.
fn text_held(list: &List) -> usize {
    (0..list.window_len()).map(|k| list.instance(k).text.get().capacity()).sum()
}

/// The window cap a consumer with [`CAP`] bytes of heap sets: half of it
/// for the repeater, the other half left for the growth's copy (the
/// transient `heap_bound` names) and the rest of the program, divided by
/// what one row holds, its text included.
fn cap_for_the_heap() -> usize {
    (CAP / 2) / (List::HEAP_PER_ROW + TEXT_PER_ROW)
}

/// One frame of a repeater of `count` rows `extent` px apart in the
/// device's 240 px panel, its window capped at `cap` rows if given, with
/// the heap cap armed if `armed`: the heap the frame held at its peak,
/// the rows it materialized, and the heap their text holds.
fn frame(count: usize, extent: f32, cap: Option<usize>, armed: bool) -> (usize, usize, usize) {
    let list = Repeat::new(count, extent, bind_row);
    let mut ui = Ui { list: match cap { Some(c) => list.with_window_cap(c), None => list } };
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
    (PEAK.load(Ordering::Relaxed) - base, ui.list.window_len(), text_held(&ui.list))
}

/// A window that grows within its cap, in one process with the heap cap
/// disarmed: the rows before and after, the heap the repeater holds
/// after the second frame, and the part of it that is the rows' text. The
/// growth is from two thirds of the cap to all of it, which is where
/// `Vec`'s doubling would keep four thirds.
fn growth(cap: usize) -> (usize, usize, usize, usize) {
    let mut ui = Ui { list: Repeat::new(100_000, 240.0 / (cap as f32 * 2.0 / 3.0), bind_row).with_window_cap(cap) };
    let mut st = vec![NodeState::default(); Ui::NODE_COUNT];
    let mut sty = vec![Style::default(); Ui::NODE_COUNT];
    pass::default_styles_into(&ui, &mut sty);
    let mut face: BakedFace = FACE;
    let base = LIVE.load(Ordering::Relaxed);
    let before = {
        let mut cx = fulgurite::cx::LayoutCx::new(&mut face);
        pass::layout_with(&mut ui, &mut cx, &sty, &mut st, VIEW);
        let before = ui.list.window_len();
        ui.list.item_extent = 0.05;
        pass::layout_with(&mut ui, &mut cx, &sty, &mut st, VIEW);
        before
    };
    (before, ui.list.window_len(), LIVE.load(Ordering::Relaxed) - base, text_held(&ui.list))
}

/// The cases a child runs, by name.
fn case(name: &str) {
    match name {
        // The window MAX_WINDOW allows: 240 px of 0.05 px rows.
        "uncapped" => {
            let (peak, rows, _) = frame(100_000, 0.05, None, true);
            println!("uncapped: {rows} rows, peak {peak} B -- the frame completed");
        }
        // The same ask, with the window capped from the heap.
        "capped" => {
            let (peak, rows, text) = frame(100_000, 0.05, Some(cap_for_the_heap()), true);
            println!("capped: {rows} rows, {text} B text, peak {peak} B of {CAP} -- the frame completed");
        }
        // Sixteen 16 px rows of the device's panel: what fits uncapped.
        "within" => {
            let (peak, rows, _) = frame(1_000, 16.0, None, true);
            println!("within the cap: {rows} rows, peak {peak} B of {CAP}");
        }
        other => panic!("no heap case {other:?}"),
    }
}

/// Run `name` in a child process: its exit status and its output.
fn child(name: &str) -> std::process::Output {
    std::process::Command::new(std::env::current_exe().expect("this test binary"))
        .args(["--exact", "a_frame_past_the_heap_aborts_unless_the_consumer_caps_the_window", "--nocapture", "--test-threads=1"])
        .env("FULGURITE_HEAP_CASE", name)
        .output()
        .expect("run this test binary as a child")
}

/// The text a child printed after `prefix`, to the end of that line.
fn said(out: &std::process::Output, prefix: &str) -> String {
    let out = String::from_utf8_lossy(&out.stdout).into_owned();
    out.split(prefix).nth(1).and_then(|r| r.lines().next()).unwrap_or("").to_string()
}

/// **The policy and the consumer's half of it.** A repeater whose window
/// outgrows a 64 KB heap ends the program in the frame that asked:
/// SIGABRT, with the standard library's allocation-error line naming the
/// request. The same 4,096-row ask with the window capped from the heap
/// (`with_window_cap`) completes under the cap, materializes the cap's
/// rows, and peaks inside the stated bound (`heap_bound`, plus the rows'
/// own text). A window that grows within its cap holds no more than the
/// bound either. One whose window fits completes uncapped.
///
/// *Injections* (T93.3's commit has the figures), each red by name:
/// `visible_range` ignoring the consumer's cap (`.min(Self::MAX_WINDOW)`,
/// the code before T93.3) makes the capped child abort, "the capped frame
/// did not complete"; any one of the window's, the arena's or the slot
/// table's exact reservations undone makes the growth keep more than the
/// bound, "the grown window holds more than heap_bound"; the style row's
/// undone puts the capped frame's peak past it, "the capped frame peaked
/// at". The bound is met exactly, so each overgrowth shows. The uncapped
/// case with the heap cap disarmed completes, "the uncapped frame
/// aborted: it completed instead". The "within" case is the gate
/// accepting good input.
#[test]
fn a_frame_past_the_heap_aborts_unless_the_consumer_caps_the_window() {
    use std::os::unix::process::ExitStatusExt;
    // In the child: the case, and nothing else.
    if let Ok(c) = std::env::var("FULGURITE_HEAP_CASE") {
        case(&c);
        std::process::exit(0);
    }
    // The setup, uncapped: what each frame asks of the heap.
    let (need, rows, _) = frame(100_000, 0.05, None, false);
    println!("uncapped, disarmed: {rows} rows materialized, {need} B of heap at the frame's peak (cap {CAP})");
    assert_eq!(rows, List::MAX_WINDOW, "setup: the window is not MAX_WINDOW's");
    assert!(need > CAP, "setup: the frame needs {need} B, not more than the {CAP} B cap");
    let (small, few, _) = frame(1_000, 16.0, None, false);
    assert!(small < CAP && few > 0, "setup: the small frame needs {small} B for {few} rows, not under the cap");
    let cap = cap_for_the_heap();
    println!(
        "the consumer's cap: {cap} rows = ({CAP} / 2) / ({} B a row + {TEXT_PER_ROW} B of text)",
        List::HEAP_PER_ROW
    );
    assert!(cap > few && cap < rows, "setup: a cap of {cap} rows lies outside {few}..{rows}, so it caps nothing or everything");

    // The policy: uncapped, the frame ends the program.
    let past = child("uncapped");
    let err = String::from_utf8_lossy(&past.stderr);
    let line = err.lines().find(|l| l.starts_with("memory allocation of")).unwrap_or("");
    let finished = said(&past, "uncapped: ").contains("the frame completed");
    println!("uncapped: status {:?}, signal {:?}, stderr {line:?}, frame completed {finished}", past.status.code(), past.status.signal());
    assert!(!finished, "the uncapped frame aborted: it completed instead");
    assert_eq!(past.status.signal(), Some(6), "the uncapped frame aborted: expected SIGABRT, got {:?}", past.status);
    let asked: usize = line
        .strip_prefix("memory allocation of ")
        .and_then(|r| r.split(' ').next())
        .and_then(|n| n.parse().ok())
        .expect("the standard library's allocation-error line, naming the request");
    println!("the request refused: {asked} B, with the cap at {CAP} B live");
    assert!(asked > 0, "a refused request of 0 B");

    // The consumer's cap: the same ask completes, inside the stated bound.
    let capped = child("capped");
    let line = said(&capped, "capped: ");
    println!("capped: status {:?}, signal {:?}, {line:?}", capped.status.code(), capped.status.signal());
    assert!(
        capped.status.success() && line.contains("the frame completed"),
        "the capped frame did not complete: {:?}, stderr {:?}",
        capped.status,
        String::from_utf8_lossy(&capped.stderr).lines().find(|l| l.starts_with("memory allocation of"))
    );
    let num = |after: &str| -> usize {
        line.split(after).next().and_then(|r| r.rsplit(' ').next()).and_then(|n| n.parse().ok()).expect("the child's figures")
    };
    let (got, text, peak) = (num(" rows"), num(" B text"), num(" B of"));
    let bound = List::new(100_000, 0.05, bind_row).with_window_cap(cap).heap_bound() + text;
    println!("capped: {got} rows of a {cap}-row cap, peak {peak} B against heap_bound + {text} B of text = {bound} B, heap cap {CAP} B");
    assert_eq!(got, cap, "the capped frame materialized {got} rows, not the cap's {cap}");
    assert!(peak <= bound, "the capped frame peaked at {peak} B, past its stated bound {bound} B");
    assert!(peak >= cap * List::HEAP_PER_ROW, "setup: the capped frame peaked at {peak} B, under its rows' own {} B, so the bound was never approached", cap * List::HEAP_PER_ROW);

    // A window that grows within its cap keeps no more than the bound.
    let (before, after, held, text) = growth(cap);
    let bound = List::new(0, 1.0, bind_row).with_window_cap(cap).heap_bound() + text;
    println!("growth: {before} -> {after} rows, {held} B held against heap_bound + {text} B of text = {bound} B");
    assert!(before < after && after == cap && 2 * before > after, "setup: the window grew {before} -> {after}, not from over half the cap {cap} to the cap");
    assert!(held <= bound, "the grown window holds more than heap_bound: {held} B against {bound} B");

    // Good input: a window that fits completes uncapped.
    let within = child("within");
    let said_within = said(&within, "within the cap: ");
    println!("within the cap: status {:?}, {said_within:?}", within.status.code());
    assert!(within.status.success(), "a frame that fits the cap did not complete: {:?}", within.status);
    assert!(said_within.contains(" rows, peak "), "setup: the child did not run the frame that fits");
}
