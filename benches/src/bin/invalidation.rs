//! What the relayout boundary buys — `docs/plan-invalidation.md`
//! T16.7–T16.10.
//!
//! Three frames of the same tree, differing only in what the frame was
//! told changed:
//!
//! - **`Everything`** — the whole-tree walk, and the oracle. What this
//!   crate did before T16.9.
//! - **`Boundaries`, one subtree marked** — the case an application
//!   hits when one thing changed and it said so.
//! - **`Boundaries`, nothing marked** — a still frame, which is what an
//!   idle window and an animation between ticks produce.
//!
//! Paint is the larger stage of a small-update frame (121 µs against 55
//! at 10 000 rows, `docs/results-competitive.md` §5b) and is not skipped
//! yet — T16.8 — so quoting a whole frame here would credit that
//! milestone with work it has not done.
//!
//! **Two more rows since M26/T26.0**, because M26 changes both and
//! neither had ever been priced: `place`, which takes no relayout
//! boundary at all (it is handed no context, so it cannot see what
//! changed), and `dispatch`, which published hover, press and focus by
//! walking every node in the state array on every pointer event — until
//! M44/T44.6, which writes only the nodes an event changed and added the
//! two-node row beside it.
//!
//! **Three more since M90/T90.0**, for K90b
//! (`docs/plan-desktop-integration.md`): a left and a right press and
//! release through `pass::dispatch`, and one click a `Button` consumes
//! through `Host::pump`. A move cannot see a filter on a press's button,
//! and only a pump asks the consumed nodes anything after an event.
//! `docs/results-desktop-integration.md` owns their baselines.

use std::time::Instant;

use benches::Ten10;
use fulgurite::cx::{BlockMetrics, LayoutCx};
use fulgurite::invalidate::{Boundaries, Changed, Invalidation};
use fulgurite::widget::Node;
use fulgurite::{pass, Constraints, NodeState, Style, Widget};
use fulgurite_shell::Host;

const VIEW: Constraints =
    Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 600.0 };

/// Min of `n`, in microseconds. Min rather than mean: the question is
/// what the pass costs, and every sample above the minimum is something
/// else the machine was doing.
fn best(n: u32, mut f: impl FnMut()) -> f64 {
    let mut lo = f64::INFINITY;
    for _ in 0..n {
        let t = Instant::now();
        f();
        lo = lo.min(t.elapsed().as_secs_f64() * 1e6);
    }
    lo
}

fn main() {
    let mut app = Ten10::default();
    let styles: Vec<Style> = pass::default_styles(&app);
    let mut st = vec![NodeState::default(); Ten10::NODE_COUNT];
    let table = <Ten10 as Widget>::SUB_TABLE;

    // Warm: the first pass fills every `Measured` cache and every
    // `NodeState`, so the runs below all start from a laid-out tree —
    // which is the state a frame actually begins in.
    for _ in 0..50 {
        let mut m = BlockMetrics;
        let mut cx = LayoutCx::new(&mut m);
        app.layout(&mut cx, VIEW, &styles, &mut st, 0);
    }

    println!("invalidation: layout of {} nodes, min of 2000\n", Ten10::NODE_COUNT);

    // `LayoutCx::new` supplies `Changed::ALL`, which is exactly what
    // `Everything::view()` returns — so this row is the oracle's path,
    // measured through the constructor every existing caller uses.
    let full = best(2000, || {
        let mut m = BlockMetrics;
        let mut cx = LayoutCx::new(&mut m);
        app.layout(&mut cx, VIEW, &styles, &mut st, 0);
    });
    println!("{:<34}{full:9.2} us", "Everything (the oracle)");

    // One subtree marked. The fixture is `Ten10`: ten 90-node `Block`s
    // under a root, 901 nodes. So a marked `Block` is a tenth of the
    // tree — the same subtree `benches --bin cascade` scopes its restyle
    // to.
    let root = table
        .iter()
        .position(|d| d.parent == 0 && d.child_count > 0)
        .expect("a container child of the root");
    let range = fulgurite::style::subtree_range(table, root);
    let marked = best(2000, || {
        let mut b: Boundaries<16> = Boundaries::default();
        b.clear();
        b.mark(range.clone());
        let mut m = BlockMetrics;
        let mut cx = LayoutCx::with_changed(&mut m, b.view());
        app.layout(&mut cx, VIEW, &styles, &mut st, 0);
    });
    println!(
        "{:<34}{marked:9.2} us   {:.1}x   (nodes {}..{})",
        "Boundaries, one subtree marked",
        full / marked,
        range.start,
        range.end
    );

    let still = best(2000, || {
        let mut m = BlockMetrics;
        let mut cx = LayoutCx::with_changed(&mut m, Changed::NONE);
        app.layout(&mut cx, VIEW, &styles, &mut st, 0);
    });
    println!(
        "{:<34}{still:9.2} us   {:.1}x",
        "Boundaries, still frame",
        full / still
    );

    println!(
        "\n   the skip needs BOTH a clean subtree and unchanged constraints;\n   \
         a resize defeats it by design, which is what `Everything` measures."
    );

    // ---- many marks — M92/T92.61 (R-g-frame-2) -------------------------
    //
    // `Changed::is_clean` answers with a linear scan of the marked ranges,
    // and every clean container asks it once a layout. So a frame with k
    // marks costs each clean container k compares, and the review asked
    // whether that crosses the whole walk below the shipped cap of 256.
    // k disjoint leaves, spread over the tree and never adjacent (adjacent
    // ranges merge), under the shipped `Boundaries<256>`; the range count
    // the view holds is printed beside each row, because a row whose marks
    // merged would be pricing fewer than it says.
    let leaves: Vec<usize> = (1..table.len()).filter(|&k| table[k].child_count == 0).collect();
    println!("\n{:<34}{full:9.2} us   (the row each count is read against)", "Everything");
    for k in [1usize, 16, 64, 128, 255] {
        let step = leaves.len() / k;
        let mut picks: Vec<usize> = Vec::with_capacity(k);
        for &l in leaves.iter().step_by(step.max(1)) {
            if picks.len() == k {
                break;
            }
            if picks.last().is_none_or(|&p| l > p + 1) {
                picks.push(l);
            }
        }
        let mut b: Boundaries<256> = Boundaries::default();
        b.clear();
        for &l in &picks {
            b.mark(l..l + 1);
        }
        let ranges = b.view().ranges().map_or(0, |r| r.count());
        assert_eq!(ranges, k, "setup: {k} marks became {ranges} ranges (picked {})", picks.len());
        // Layout only: the marks are made once, outside the timing, as the
        // host makes them before it lays out.
        let t = best(2000, || {
            let mut m = BlockMetrics;
            let mut cx = LayoutCx::with_changed(&mut m, b.view());
            app.layout(&mut cx, VIEW, &styles, &mut st, 0);
        });
        println!(
            "{:<34}{t:9.2} us   {:.2}x Everything   ({ranges} ranges)",
            format!("Boundaries<256>, {k} marks"),
            t / full
        );
    }

    // ---- a `List` is O(N) — M92/T92.63 (R-g-frame-7) --------------------
    //
    // A `List` lays out, hits and culls every row on every pass that
    // reaches it, and a mark on it tells every row that everything
    // changed. Three rows, each at 100 and 10,000 rows of a two-label row,
    // so the scaling is read from the pair rather than inferred: the list
    // marked (one row's text changed, which is how an application must say
    // it, with no per-row mark); a label beside a clean list marked (the
    // list is laid out because its parent is, and asks every row); and a
    // `PointerMove` over the last row through `pass::dispatch` (the hit
    // walks the rows from the first).
    for rows in [100usize, 10_000] {
        let mut lapp = ListApp::default();
        lapp.ui.list = fulgurite::hatch::List::new(
            (0..rows)
                .map(|k| {
                    let mut r = ListRow::default();
                    r.a.set(format!("row {k}"));
                    r.b.set("ok".to_owned());
                    r
                })
                .collect(),
        );
        let lstyles: Vec<Style> = pass::default_styles(&lapp.ui);
        let mut lst = vec![NodeState::default(); ListUi::NODE_COUNT];
        let tall = Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 1.0e7 };
        let lay = |lapp: &mut ListApp, lst: &mut [NodeState], changed: Changed<'_>| {
            let mut m = BlockMetrics;
            let mut cx = LayoutCx::with_changed(&mut m, changed);
            lapp.ui.layout(&mut cx, tall, &lstyles, lst, 0);
        };
        for _ in 0..3 {
            lay(&mut lapp, &mut lst, Changed::ALL);
        }
        lapp.ui.place(fulgurite::Point::default(), &lstyles, &mut lst, 0);
        let ltable = <ListUi as Widget>::SUB_TABLE;
        let list_at = fulgurite::style::index_of_wid(ltable, "list").expect("#list");
        let side_at = fulgurite::style::index_of_wid(ltable, "side").expect("#side");
        let h = lst[list_at].size.h;
        assert!(h > rows as f32 * 10.0, "setup: the list is {h} px tall for {rows} rows; it did not lay its rows out");
        let mut flip = false;
        let marked = best(200, || {
            flip = !flip;
            lapp.ui.list.items[rows / 2].a.set(if flip { "changed".to_owned() } else { format!("row {}", rows / 2) });
            let mut b: Boundaries<16> = Boundaries::default();
            b.clear();
            b.mark(list_at..list_at + 1);
            lay(&mut lapp, &mut lst, b.view());
        });
        // M92/T92.70 (R-g-frame-7's open half): the same change, with the
        // row named (`List::mark_row`), so the other rows are told nothing
        // changed. The row above is the baseline it is read against.
        let named = best(200, || {
            flip = !flip;
            lapp.ui.list.items[rows / 2].a.set(if flip { "changed".to_owned() } else { format!("row {}", rows / 2) });
            lapp.ui.list.mark_row(rows / 2);
            let mut b: Boundaries<16> = Boundaries::default();
            b.clear();
            b.mark(list_at..list_at + 1);
            lay(&mut lapp, &mut lst, b.view());
        });
        let beside = best(200, || {
            let mut b: Boundaries<16> = Boundaries::default();
            b.clear();
            b.mark(side_at..side_at + 1);
            lay(&mut lapp, &mut lst, b.view());
        });
        lapp.ui.place(fulgurite::Point::default(), &lstyles, &mut lst, 0);
        let last = lapp.ui.list.item_state(rows - 1, 0);
        let mv = fulgurite::Event::PointerMove { x: last.pos.x + 4.0, y: last.pos.y + last.size.h / 2.0 };
        let mut linput = fulgurite::event::InputState::default();
        let hit = best(2000, || {
            let _ = pass::dispatch(&mut lapp, &lstyles, &mut lst, &mut linput, &mv);
        });
        assert_eq!(linput.hovered, Some(list_at as u32), "setup: the move over the last row did not land on the list");
        println!(
            "{:<34}{marked:9.2} us   one row changed, the list marked ({rows} rows)",
            format!("List<{rows}>, marked")
        );
        println!(
            "{:<34}{named:9.2} us   the same, the row named (List::mark_row)",
            format!("List<{rows}>, row marked")
        );
        println!("{:<34}{beside:9.2} us   a label beside it marked", format!("List<{rows}>, sibling marked"));
        println!("{:<34}{hit:9.2} us   PointerMove over the last row", format!("List<{rows}>, dispatch"));
    }

    // ---- place and dispatch — M26/T26.0 --------------------------------
    //
    // Measured after the rows above so the tree is laid out, which is the
    // state both passes actually run in.

    // `place` has no boundary to take: `Node::place` receives no
    // `LayoutCx`, so `Changed` is unreachable from it and every node is
    // repositioned whatever changed. That is the whole row — there is no
    // second variant to compare it against until M26/T26.17 #1 adds one.
    let placed = best(2000, || {
        app.place(fulgurite::Point::default(), &styles, &mut st, 0);
    });
    println!("\n{:<34}{placed:9.2} us   (whole tree; place takes no `Changed`)", "place");

    // One `PointerMove`, through the real dispatch path. The entry point
    // is named on purpose: `pass::dispatch` alone is what the per-node
    // publishes cost, while `Host::pump` after an event is what the
    // `Everything`/`Boundaries` split above applies to — measuring the
    // second and calling it the first is how a row prices the wrong
    // quantity (M26 §0 rule 2).
    let mut dapp = benches::Ten10App::default();
    let dstyles: Vec<Style> = pass::default_styles(&dapp.ui);
    let mut dst = vec![NodeState::default(); Ten10::NODE_COUNT];
    {
        let mut m = BlockMetrics;
        let mut cx = LayoutCx::new(&mut m);
        dapp.ui.layout(&mut cx, VIEW, &dstyles, &mut dst, 0);
        dapp.ui.place(fulgurite::Point::default(), &dstyles, &mut dst, 0);
    }
    let mut input = fulgurite::event::InputState::default();
    let ev = fulgurite::Event::PointerMove { x: 12.0, y: 12.0 };
    let dispatched = best(2000, || {
        let _ = pass::dispatch(&mut dapp, &dstyles, &mut dst, &mut input, &ev);
    });
    println!(
        "{:<34}{dispatched:9.2} us   {:.2} ns/node over {} nodes",
        "dispatch, one PointerMove",
        dispatched * 1000.0 / Ten10::NODE_COUNT as f64,
        Ten10::NODE_COUNT
    );

    // The same move over a two-node tree — M44/T44.6. The difference
    // between the two rows is what a per-node sweep costs; with the
    // sweeps gone the two should be close.
    let mut tapp = TinyApp::default();
    tapp.ui.leaf.w = 40.0;
    tapp.ui.leaf.h = 40.0;
    let tstyles: Vec<Style> = pass::default_styles(&tapp.ui);
    let mut tst = vec![NodeState::default(); Tiny::NODE_COUNT];
    {
        let mut m = BlockMetrics;
        let mut cx = LayoutCx::new(&mut m);
        tapp.ui.layout(&mut cx, VIEW, &tstyles, &mut tst, 0);
        tapp.ui.place(fulgurite::Point::default(), &tstyles, &mut tst, 0);
    }
    let mut tinput = fulgurite::event::InputState::default();
    let tiny = best(2000, || {
        let _ = pass::dispatch(&mut tapp, &tstyles, &mut tst, &mut tinput, &ev);
    });
    println!("{:<34}{tiny:9.2} us   over {} nodes", "dispatch, one PointerMove (tiny)", Tiny::NODE_COUNT);

    // ---- press and release — M90/T90.0 ----------------------------------
    //
    // The two `PointerMove` rows cannot see what M90 adds: a filter that
    // branches on `PointerDown`/`PointerUp`'s button (T90.2), and a
    // menu query asked of the consumed nodes after an event (T90.4). So
    // K90b (`docs/plan-desktop-integration.md`) names these three as well,
    // and they land before either task, so every later parent has them.
    // Same tree and entry point as the move row; one press and its release
    // per sample, at the move row's point.
    for (label, button) in [
        ("dispatch, left press+release", fulgurite::PointerButton::Left),
        ("dispatch, right press+release", fulgurite::PointerButton::Right),
    ] {
        let mut input = fulgurite::event::InputState::default();
        let down = fulgurite::Event::PointerDown { x: 12.0, y: 12.0, button, clicks: 1 };
        let up = fulgurite::Event::PointerUp { x: 12.0, y: 12.0, button };
        let t = best(2000, || {
            let _ = pass::dispatch(&mut dapp, &dstyles, &mut dst, &mut input, &down);
            let _ = pass::dispatch(&mut dapp, &dstyles, &mut dst, &mut input, &up);
        });
        println!("{label:<34}{t:9.3} us   over {} nodes", Ten10::NODE_COUNT);
    }

    // One click a `Button` consumes, through `Host::pump` (which is
    // `pump_with` over the block measurer) — the path whose consumed list
    // T90.4's menu query walks. The same tree with one button at its
    // head, since nothing in `Ten10` consumes a click; no menu hook.
    let mut host: Host<ClickTen10App> = Host::new(ClickTen10App::default(), 800, 600);
    host.app.ui.go.on_click = Some(|n: &mut u64, _: &fulgurite::event::EventCtx| *n += 1);
    host.pump();
    let g = &host.states[1];
    let (gx, gy) = (g.pos.x + g.size.w / 2.0, g.pos.y + g.size.h / 2.0);
    let mut samples = 0u64;
    let pumped = best(2000, || {
        host.post(fulgurite::Event::down(gx, gy));
        host.post(fulgurite::Event::up(gx, gy));
        let _ = host.pump();
        samples += 1;
    });
    println!(
        "{:<34}{pumped:9.2} us   over {} nodes; clicks consumed {} of {samples} (setup: equal)",
        "pump_with, one consumed click",
        ClickTen10::NODE_COUNT,
        host.app.clicks
    );
    assert_eq!(host.app.clicks, samples, "setup: the button did not consume every click");
}

/// `Ten10` with a button at its head — M90/T90.0's consumed-click row.
#[derive(fulgurite::StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ClickTen10 {
    go: fulgurite_widgets::Button<u64>,
    rest: Ten10,
}

#[derive(fulgurite::App, Default)]
struct ClickTen10App {
    #[tree]
    ui: ClickTen10,
    #[state]
    clicks: u64,
}

/// One row of the `List` arms (M92/T92.63).
#[derive(fulgurite::StaticTree, Default)]
#[widget(row, spacing = 4.0)]
struct ListRow {
    a: fulgurite_widgets::ops::Label<String>,
    b: fulgurite_widgets::ops::Label<String>,
}

#[derive(fulgurite::StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ListUi {
    #[widget_id("side")]
    side: fulgurite_widgets::ops::Label,
    #[widget_id("list")]
    list: fulgurite::hatch::List<ListRow>,
}

#[derive(fulgurite::App, Default)]
struct ListApp {
    #[tree]
    ui: ListUi,
}

/// Two nodes: the smallest tree a pointer can hover — M44/T44.6.
#[derive(fulgurite::StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Tiny {
    leaf: fulgurite_widgets::ops::Fixed,
}

#[derive(fulgurite::App, Default)]
struct TinyApp {
    #[tree]
    ui: Tiny,
}
