//! What the dev surface costs the frame it observes.
//!
//! `Agent::frame_done` measured 117x the frame at 10k nodes before
//! 2026-09-02: three collections allocated per call, and a per-node
//! `paint` that recursed so a container signed its whole subtree.
//! `docs/plan-review-fixes.md` F2.
//!
//! Run: `cargo run --release -p benches --bin agent`
//!
//! **`agent k99`** runs only M99/T99.1's arm, K99.1
//! (`docs/plan-review-fixes-a78486f0.md`): `frame_done` on the thread's CPU
//! clock over a tree of derived containers that carry a shadow, a border
//! and a fill, each holding a `ScrollView` (a hand-written container that
//! paints its own track and thumb), so every container branch the journal
//! signs is on the path. One invocation is one sample; the kill rule is
//! judged on eight a side, interleaved with a placement control.

use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};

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
}
#[global_allocator]
static A: Counting = Counting;

use benches::{bench, bench_cpu, Ten10};

use fulgurite::{pass, Constraints, NodeState, Widget};
use fulgurite_agent::{Agent, TreeMut, TreeRef};

const ROOT_C: Constraints =
    Constraints { min_w: 0.0, max_w: 1920.0, min_h: 0.0, max_h: 100_000.0 };

/// One K99.1 container: a derived column with a label and a scroller.
#[derive(fulgurite::StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Panel {
    title: fulgurite_widgets::ops::Label,
    body: fulgurite_widgets::ScrollView<fulgurite_widgets::ops::Label>,
}

/// Sixteen panels in a column.
#[derive(fulgurite::StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Panels16 {
    a: Panel, b: Panel, c: Panel, d: Panel, e: Panel, f: Panel, g: Panel, h: Panel,
    i: Panel, j: Panel, k: Panel, l: Panel, m: Panel, n: Panel, o: Panel, p: Panel,
}

/// Sixty-four panels: four columns of sixteen, side by side.
#[derive(fulgurite::StaticTree, Default)]
#[widget(row, spacing = 8.0)]
struct K99 {
    a: Panels16,
    b: Panels16,
    c: Panels16,
    d: Panels16,
}

/// K99.1's arm (M99/T99.1): `frame_done`'s CPU time per frame over
/// [`K99`], every panel shadowed, bordered and filled.
fn k99() {
    use fulgurite::style::{Length, Patch, Rule, Selector, Stylesheet};
    use fulgurite::Color;
    let mut w = K99::default();
    let sheet = [
        Rule::new(
            Selector::Kind("Panel"),
            Patch::new()
                .background(Color(250, 250, 250, 255))
                .shadow(8.0)
                .shadow_color(Color(0, 0, 0, 60))
                .shadow_offset(0.0, 2.0)
                .border_width(2)
                .border_color(Color(30, 30, 30, 255))
                .radius(6.0),
        ),
        Rule::new(Selector::Kind("ScrollView"), Patch::new().height(Length::Fixed(40.0))),
    ];
    let mut sty = pass::default_styles(&w);
    fulgurite::style::cascade_deep(&mut w, Stylesheet::new(&sheet), &mut sty);
    let mut st = vec![NodeState::default(); K99::NODE_COUNT];
    pass::layout(&mut w, &sty, &mut st, ROOT_C);
    let mut agent = Agent::new();
    for _ in 0..3 {
        let mut t = TreeMut::of_root(&mut w, &sty, &st, None);
        agent.frame_done(&mut t, fulgurite_agent::FrameTiming::passes(1, 1));
    }
    println!("K99.1: {} nodes, 64 shadowed, bordered panels each holding a ScrollView; load {}", K99::NODE_COUNT, benches::load1());
    bench_cpu("k99: frame_done per frame", 4_000, || {
        let mut t = TreeMut::of_root(&mut w, &sty, &st, None);
        agent.frame_done(&mut t, fulgurite_agent::FrameTiming::passes(1, 1));
        1
    });
}

fn main() {
    black_box(());
    if std::env::args().nth(1).as_deref() == Some("k99") {
        return k99();
    }
    println!("agent: the cost of observing a frame\n");

    // A short viewport, so a large share of the tree is legitimately
    // below the fold and the audit carries real findings — the shape
    // that made the old O(n^2) presence diff expensive.
    let mut w = Ten10::default();
    let sty = pass::default_styles(&w);
    let mut st = vec![NodeState::default(); Ten10::NODE_COUNT];
    pass::layout(&mut w, &sty, &mut st, ROOT_C);

    bench("frame: layout + paint", 20_000, || {
        pass::layout(&mut w, &sty, &mut st, ROOT_C);
        let mut out = fulgurite::DisplayList::new();
        pass::paint(&w, &st, &mut out);
        out.len() as u64
    });

    let mut agent = Agent::new();
    {
        let mut t = TreeMut::of_root(&mut w, &sty, &st, None);
        agent.frame_done(&mut t, fulgurite_agent::FrameTiming::passes(1, 1));
    }
    bench("frame_done (steady state)", 20_000, || {
        let mut t = TreeMut::of_root(&mut w, &sty, &st, None);
        agent.frame_done(&mut t, fulgurite_agent::FrameTiming::passes(1, 1));
        1
    });

    // The case the presence diff actually costs in: a short viewport, so
    // a large share of the tree is legitimately below the fold and the
    // audit carries hundreds of findings every frame.
    const SHORT: Constraints =
        Constraints { min_w: 0.0, max_w: 1920.0, min_h: 0.0, max_h: 900.0 };
    let mut sw = Ten10::default();
    let ssty = pass::default_styles(&sw);
    let mut sst = vec![NodeState::default(); Ten10::NODE_COUNT];
    pass::layout(&mut sw, &ssty, &mut sst, SHORT);
    let mut sagent = Agent::new();
    for _ in 0..3 {
        let mut t = TreeMut::of_root(&mut sw, &ssty, &sst, None);
        sagent.frame_done(&mut t, fulgurite_agent::FrameTiming::passes(1, 1));
    }
    println!("  ({} findings in the short viewport)", sagent.finding_count());
    bench("frame_done, short viewport", 5_000, || {
        let mut t = TreeMut::of_root(&mut sw, &ssty, &sst, None);
        sagent.frame_done(&mut t, fulgurite_agent::FrameTiming::passes(1, 1));
        1
    });

    // Allocations per steady-state frame_done. The claim is zero.
    for _ in 0..5 {
        let mut t = TreeMut::of_root(&mut w, &sty, &st, None);
        agent.frame_done(&mut t, fulgurite_agent::FrameTiming::passes(1, 1));
    }
    let before = ALLOCS.load(Ordering::Relaxed);
    for _ in 0..100 {
        let mut t = TreeMut::of_root(&mut w, &sty, &st, None);
        agent.frame_done(&mut t, fulgurite_agent::FrameTiming::passes(1, 1));
    }
    let per_frame = (ALLOCS.load(Ordering::Relaxed) - before) as f64 / 100.0;
    println!("\nallocations per steady-state frame_done: {per_frame:.2}");

    // And the loaded case, where the findings' text used to be built.
    let b2 = ALLOCS.load(Ordering::Relaxed);
    for _ in 0..100 {
        let mut t = TreeMut::of_root(&mut sw, &ssty, &sst, None);
        sagent.frame_done(&mut t, fulgurite_agent::FrameTiming::passes(1, 1));
    }
    println!(
        "allocations per frame_done with {} findings:  {:.2}",
        sagent.finding_count(),
        (ALLOCS.load(Ordering::Relaxed) - b2) as f64 / 100.0,
    );

    // The accessor, which five per-frame or per-startup loops walk.
    {
        let tree = TreeRef::of_root(&w, &sty, &st);
        bench("node(i) full scan over the tree", 2_000, || {
            let mut acc = 0u64;
            for i in 0..Ten10::NODE_COUNT {
                acc += fulgurite::widget::Node::node(tree.root, i).kind_name().len() as u64;
            }
            acc
        });
    }

    // Commands recorded per node — the O(N.depth) symptom.
    let tree = TreeRef::of_root(&w, &sty, &st);
    let mut list = fulgurite::DisplayList::new();
    pass::paint(&w, &st, &mut list);
    println!(
        "\n{} nodes, one root paint records {} commands ({:.2}x N)",
        Ten10::NODE_COUNT,
        list.len(),
        list.len() as f32 / Ten10::NODE_COUNT as f32,
    );
    let _ = tree;
}
