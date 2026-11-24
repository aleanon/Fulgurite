//! The §10 crossover benchmark: the framework's recursive traversal
//! against a naive `Box<dyn Widget>` tree at 10 / 1k / 100k nodes. One
//! full layout + paint per iteration.
//!
//! Run: `cargo run --release -p benches --bin crossover`

use std::hint::black_box;

use benches::{bench, d_assembled, d_ten, Card, DynWidget, EitherCard, Ten};
use fulgurite::assemble::Assembled;
use fulgurite::{pass, Constraints, NodeState, Point, Widget};
use fulgurite_widgets::ops::{Fixed, Label};

const ROOT_C: Constraints = Constraints { min_w: 0.0, max_w: 1920.0, min_h: 0.0, max_h: 100_000.0 };

// ---- M63/T63.0: the axes `Ten` and `Card` do not have -------------------
//
// Every other shape here is a derived `row` or `column`, so the `wrap`,
// `grid` and `stack` code M63/T63.2's margin changes was in no row of this
// bench (`docs/plan-style-capabilities.md` §8.2 item 12). K63.2 judges that
// task on `1k/wrap+grid+stack`, a slab of [`Axes`].

/// A wrap of nine leaves, `Ten`'s children.
#[derive(fulgurite::StaticTree, Default)]
#[widget(wrap, spacing = 2.0)]
struct Flow {
    l1: Label,
    f1: Fixed,
    l2: Label,
    f2: Fixed,
    l3: Label,
    f3: Fixed,
    l4: Label,
    f4: Fixed,
    l5: Label,
}

/// A three-column grid of the same nine.
#[derive(fulgurite::StaticTree, Default)]
#[widget(grid, columns = 3, spacing = 2.0)]
struct Cells {
    l1: Label,
    f1: Fixed,
    l2: Label,
    f2: Fixed,
    l3: Label,
    f3: Fixed,
    l4: Label,
    f4: Fixed,
    l5: Label,
}

/// A stack of three.
#[derive(fulgurite::StaticTree, Default)]
#[widget(stack)]
struct Layers {
    back: Fixed,
    mid: Label,
    front: Fixed,
}

/// 36 nodes: a column holding one of each, and a second wrap.
#[derive(fulgurite::StaticTree, Default)]
#[widget(column, spacing = 2.0)]
struct Axes {
    title: Label,
    flow: Flow,
    cells: Cells,
    layers: Layers,
    flow2: Flow,
}

fn static_root<W: Widget + Default>(label: &str, iters: usize) {
    let mut w = W::default();
    let mut st = vec![NodeState::default(); W::NODE_COUNT];
    let sty = pass::default_styles(&w);
    bench(label, iters, || {
        pass::layout(&mut w, &sty, &mut st, ROOT_C);
        let mut out = fulgurite::DisplayList::new();
        pass::paint(&w, &st, &mut out);
        out.len() as u64
    });
}

fn static_slab<C: Widget + Default + 'static>(label: &str, iters: usize, count: usize) {
    let mut a = Assembled::<C>::new(count);
    bench(label, iters, || {
        a.layout(ROOT_C);
        let mut out = fulgurite::DisplayList::new();
        a.paint(&mut out);
        out.len() as u64
    });
}

fn dyn_arm(label: &str, iters: usize, mut tree: Box<dyn DynWidget>) {
    bench(label, iters, || {
        tree.layout(ROOT_C);
        tree.place(Point::default());
        // The oracle keeps its own checksum paint.
        let mut out = 0u64;
        tree.paint(&mut out);
        out
    });
}

fn main() {
    black_box(());
    println!("crossover: full layout+paint per iteration; sizes 10 / 1k / 100k nodes\n");

    static_root::<Ten>("10/static", 200_000);
    dyn_arm("10/dyn", 200_000, d_ten());
    println!();

    // An `Either` over two 22-node branches — M26/T26.0. The hidden
    // branch is zeroed on every layout rather than skipped
    // (`docs/plan-review-fixes.md` F1.6) and no arm has priced it.
    // M26/T26.1 changes what a hider writes, and Phase D asks whether the
    // zeroing can be cached; both are judged against this row.
    static_root::<EitherCard>("either45/static", 100_000);
    println!();

    static_slab::<Card>("1k/static", 20_000, 45);
    dyn_arm("1k/dyn", 20_000, d_assembled(45));
    println!();

    static_slab::<Card>("100k/static", 300, 4545);
    dyn_arm("100k/dyn", 300, d_assembled(4545));
    println!();

    // M63/T63.0: 28 x 36 = 1,008 nodes, so the row is comparable with
    // `1k/static`. The setup is asserted: the slab holds the axes it is for.
    assert_eq!(Axes::NODE_COUNT, 36, "setup: Axes is not the shape the row is named for");
    static_slab::<Axes>("1k/wrap+grid+stack", 20_000, 28);

    drain_rows();
}

/// **What a frame pays to apply deferred results** — M28/T28.0.
///
/// `Inbox::drain` shipped as plan-events E3 and nothing has ever priced
/// it. M28 puts a drain inside `Host::pump`, so every later task in that
/// milestone is judged against these two rows: an empty drain is what an
/// idle frame adds, and the per-result slope is what a busy one costs.
///
/// The messages are `u32` — the cheapest thing a queue can carry — so
/// the rows measure the **queue and the dispatch**, not the payload. A
/// real message is larger and the slope is a floor, which is the honest
/// direction for a baseline to err in.
fn drain_rows() {
    use fulgurite::inbox::Inbox;

    println!();
    fn apply(state: &mut u64, m: u32) {
        *state = state.wrapping_add(m as u64);
    }

    // Empty: the cost an idle frame pays for the drain existing at all.
    let empty: Inbox<u32> = Inbox::new();
    let mut state = 0u64;
    bench("drain, empty queue", 200_000, || {
        black_box(empty.drain(&mut state, apply)) as u64
    });

    // N results, refilled each iteration. The refill is inside the timed
    // closure and cannot be separated from it by this harness, so the
    // row is reported as the PAIR — post-then-drain — and named that
    // way. A row claiming to be the drain alone would be the "bound
    // computed from the wrong quantity" shape: the post is a `send` and
    // the drain is a `try_recv`, and both touch the same queue.
    for n in [1usize, 3, 8, 64] {
        let inbox: Inbox<u32> = Inbox::new();
        let mut state = 0u64;
        bench(&format!("post+drain, {n} results"), 100_000 / n, || {
            for i in 0..n {
                inbox.post(i as u32);
            }
            black_box(inbox.drain(&mut state, apply)) as u64
        });
    }
}
