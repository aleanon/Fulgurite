//! **`frame_done` allocates nothing, and a test says so** — M48/T48.0 and
//! T48.8 (R14-F4, `docs/plan-agent-truth.md` §1.2).
//!
//! `docs/results-agent-cost.md` claimed zero allocations in steady state,
//! and `benches --bin agent` printed 4.00 per call: `live_nodes` built an
//! identity `Vec` on every call, and the journal and the auditor each made
//! a fresh `live` vector. The bench prints; nothing asserted. This binary
//! is its own, because `#[global_allocator]` is per binary.
//!
//! The tree is the shape `benches --bin agent` builds — ~900 ordinary
//! nodes — laid out twice: once in a tall viewport (few findings) and
//! once in a short one, where most of the tree is below the fold and the
//! audit carries hundreds of findings every frame. A third leg changes a
//! label every frame, so the journal has a change to record (M91/T91.54):
//! the first two never did.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use fulgurite::{pass, Constraints, NodeState, StaticTree, Widget};
use fulgurite_agent::{Agent, FrameTiming, TreeMut};
use fulgurite_widgets::{Fixed, Label, Spacer};

static ALLOCS: AtomicUsize = AtomicUsize::new(0);
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(p, l, new) }
    }
}
#[global_allocator]
static A: Counting = Counting;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 2.0)]
struct Ten {
    l1: Label,
    f1: Fixed,
    s1: Spacer,
    l2: Label,
    f2: Fixed,
    l3: Label,
    f3: Fixed,
    s2: Spacer,
    l4: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 1.0)]
struct Block {
    a: Ten,
    b: Ten,
    c: Ten,
    d: Ten,
    e: Ten,
    f: Ten,
    g: Ten,
    h: Ten,
    i: Ten,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Tree {
    a: Block,
    b: Block,
    c: Block,
    d: Block,
    e: Block,
    f: Block,
    g: Block,
    h: Block,
    i: Block,
    j: Block,
}

fn per_frame(max_h: f32) -> (f64, usize) {
    let mut w = Tree::default();
    let sty = pass::default_styles(&w);
    let mut st = vec![NodeState::default(); Tree::NODE_COUNT];
    pass::layout(&mut w, &sty, &mut st, Constraints { min_w: 0.0, max_w: 1920.0, min_h: 0.0, max_h });
    let mut agent = Agent::new();
    // Past the journal's 256-frame ring, so the counted frames are the
    // ring's steady state -- pop one, push one -- and not its filling.
    for _ in 0..300 {
        agent.frame_done(&mut TreeMut::of_root(&mut w, &sty, &st, None), FrameTiming::passes(1, 1));
    }
    let before = ALLOCS.load(Ordering::Relaxed);
    for _ in 0..100 {
        agent.frame_done(&mut TreeMut::of_root(&mut w, &sty, &st, None), FrameTiming::passes(1, 1));
    }
    ((ALLOCS.load(Ordering::Relaxed) - before) as f64 / 100.0, agent.finding_count())
}

/// A frame where something **changed**: one label's text flips every
/// frame, so the journal records a change on each (M91/T91.54,
/// R-agent-8). The idle legs above never built a change list, and the
/// journal allocated one per changed frame. Only the `frame_done` calls
/// are counted; the text and the re-layout between them are not.
fn per_changing_frame() -> (f64, usize) {
    let mut w = Tree::default();
    let sty = pass::default_styles(&w);
    let mut st = vec![NodeState::default(); Tree::NODE_COUNT];
    let view = Constraints { min_w: 0.0, max_w: 1920.0, min_h: 0.0, max_h: 100_000.0 };
    let mut agent = Agent::new();
    let mut counted = 0;
    for f in 0..400 {
        w.a.a.l1.set(if f % 2 == 0 { "x" } else { "y" });
        pass::layout(&mut w, &sty, &mut st, view);
        let before = ALLOCS.load(Ordering::Relaxed);
        agent.frame_done(&mut TreeMut::of_root(&mut w, &sty, &st, None), FrameTiming::passes(1, 1));
        // Past the journal's 256-frame ring, as above.
        if f >= 300 {
            counted += ALLOCS.load(Ordering::Relaxed) - before;
        }
    }
    // The setup: the last frame did change something (`since` defaults
    // to the frame before the newest).
    let tree = TreeMut::of_root(&mut w, &sty, &st, None);
    let r = agent.dispatch(
        &tree.as_ref(),
        &serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "ui.lastChange", "params": {}}),
    );
    let changed = r["result"]["changed"].as_array().map_or(0, Vec::len);
    (counted as f64 / 100.0, changed)
}

#[test]
fn frame_done_allocates_nothing_in_steady_state() {
    let (tall, tall_findings) = per_frame(100_000.0);
    let (short, short_findings) = per_frame(900.0);
    println!("{} nodes", Tree::NODE_COUNT);
    println!("allocs/frame_done {tall:.2} / bound 0 ({tall_findings} findings)");
    println!("allocs/frame_done {short:.2} / bound 0 ({short_findings} findings)");
    assert!(short_findings > 100, "setup: the short viewport carries only {short_findings} findings");
    assert_eq!(tall, 0.0, "frame_done allocated {tall:.2} times a call with few findings");
    assert_eq!(short, 0.0, "frame_done allocated {short:.2} times a call with {short_findings} findings");
    let (changing, changed) = per_changing_frame();
    println!("allocs/frame_done {changing:.2} / bound 0 (a changing frame: {changed} nodes changed in the last)");
    assert!(changed >= 1, "setup: the label's flip changed nothing the journal saw");
    assert_eq!(changing, 0.0, "frame_done allocated {changing:.2} times a call on a frame where {changed} nodes changed");
}
