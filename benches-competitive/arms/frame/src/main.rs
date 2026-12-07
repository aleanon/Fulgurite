//! Frame cost: an N-row list where **one row's text changes** each frame.
//!
//! The same workload, iteration count and reporting shape as
//! `benches-competitive/foreign/qt/frame.cpp` and `foreign/gtk/frame.c`
//! (vendored from Lumen's harness, M92/T92.1): N rows in a flat column at 400 px wide, row 0's text
//! replaced each iteration, **min of 200 iterations after 20 warm-ups**, and
//! the stages reported separately rather than as one number.
//!
//! # Why the stages are reported apart
//!
//! Quoting one number would flatter somebody. Qt's harness says this too, and
//! for the same reason: it reports `layout` and `+paint` separately because
//! quoting only the paint number flatters the Rust arms (which stop at a
//! display list) and quoting only layout flatters Qt.
//!
//! This arm reports **eleven** rows (twelve under `observe`), because
//! fulgurite has stages the others do not. Four of them are the
//! one-row-change ladder below; three are an idle floor and the all-rows
//! pair, which is the workload Lumen's criterion benches use against
//! masonry and iced; one is culled paint; and three are the same three
//! workloads through `Host::pump_with`, the loop an application runs
//! (`pump_rows`, M92/T92.1). The doc said "four" until T16.3 counted them.
//!
//! **The pump rows are the ones to quote against another framework.** The
//! ladder is a loop this file assembles; the pump is the shipped one.
//!
//! - `layout`          — the layout pass. Comparable to Qt's `layout` and
//!                       GTK's `measure`.
//! - `+paint`          — plus building the display list. This is where the
//!                       Rust arms in the Lumen comparison stop.
//! - `+render (full)`  — plus rasterising the whole 400x800 viewport. This is
//!                       the apples-to-apples with Qt's `+paint`.
//! - `+render (damage)`— plus rasterising **only what changed**. This is what
//!                       fulgurite actually does per frame (M8b/T13.8), and
//!                       it is reported *beside* the full number rather than
//!                       instead of it, because a comparison that quoted only
//!                       this one would be measuring an optimisation the other
//!                       arms were not allowed to use.
//!
//! No arm here virtualizes. `List` is the non-virtualized container — every
//! element is materialized — which is what `GtkBox`, `QVBoxLayout` and iced's
//! `column` do in the arms this is being compared against. `Repeat` would
//! virtualize and would not be comparable.

use std::time::Instant;

use fulgurite::hatch::List;
use fulgurite_widgets::ops::Label;
use fulgurite::prelude::*;
use fulgurite::{pass, Constraints, DisplayList, Incremental, LayoutCx, Recording, Retention};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    rows: List<Label<String>>,
}

const W: u32 = 400;
const H: u32 = 800;

/// The height the pump rows' `Host` lays the column out against.
///
/// `Host::limits` derives its constraints from the window size and cannot
/// express the infinite height the hand-assembled rows pass, so this is a
/// finite bound that never binds: 10,000 rows of 22 px are 220,000 px.
/// The stages arm's `LAYOUT_H` is the same value for the same reason, and
/// the tree height is asserted against it below.
const LAYOUT_H: u32 = 1 << 22;

/// The application the pump rows run: a model, and the list presenting it.
///
/// `update` is what a generated binding does, per row: compare the
/// formatted output and write only on a difference. So it is O(N) on a
/// frame where one row changed, which is part of what an application
/// with a bound list pays and is why it is inside the timed pump. The
/// stages arm's `Rows` is this type.
#[derive(Default)]
struct Rows {
    ui: Ui,
    model: Vec<String>,
}

impl App for Rows {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self::State {
        self
    }
    type Msg = fulgurite::event::Never;
    fn apply(_: &mut Self, m: Self::Msg) -> bool {
        match m {}
    }
    type Tree = Ui;
    fn tree(&self) -> &Ui {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut Ui {
        &mut self.ui
    }
    fn update(&mut self) -> bool {
        let mut changed = false;
        for (dst, src) in self.ui.rows.items.iter_mut().zip(self.model.iter()) {
            changed |= fulgurite::bind::set_if_changed(dst, src);
        }
        changed
    }
}

/// **The shipped loop**: `Host::pump_with` under the host's default
/// invalidation strategy, on the same tree and the same workloads as the
/// hand-assembled rows -- M92/T92.1 (R-g-critic-1).
///
/// Every other row in this arm is a loop this file assembles from the
/// passes. No application runs that loop: an application runs
/// `Host::pump_with`, which also drains input, runs the bindings, owes
/// the arena cascade, consults the invalidation strategy and diffs for
/// damage. These rows time that, and stop where `+paint` stops: at the
/// display list, with the damage known and nothing rasterised.
///
/// The damaged area is rasterised between pumps, **untimed**, for the
/// reason the stages arm gives at its loop C: a pump that is never
/// followed by a raster keeps the tree and the state arrays in cache and
/// measures a frame no window has.
///
/// The strategy is not chosen here. `Host<Rows>` takes the type's
/// defaults, and the name is printed so a changed default shows.
fn pump_rows(n: usize, iters: usize, font: &FontStack) {
    use std::fmt::Write as _;

    let mut app = Rows::default();
    app.model = (0..n).map(|i| format!("row {i}")).collect();
    app.ui.rows.items = app.model.iter().map(|s| Label::new(s.clone())).collect();
    let mut host: Host<Rows> = Host::new(app, W, LAYOUT_H);
    // The same two width pins the hand-assembled rows cascade, for the
    // reason given there (T16.2).
    host.set_stylesheet(&[
        Rule::new(Selector::Kind("list"), Patch::new().width(Length::Fixed(W as f32))),
        Rule::new(Selector::Kind("Ui"), Patch::new().width(Length::Fixed(W as f32))),
    ]);
    let mut metrics = FontMetrics::new(font.clone());
    let mut canvas = Canvas::with_font(W, H, font);
    let view = [0.0, 0.0, W as f32, H as f32];

    // One pump, timed, then the untimed raster of what it damaged.
    // Returns the time and whether the frame damaged anything on screen.
    let mut frame = |host: &mut Host<Rows>| -> (f64, bool) {
        let t = Instant::now();
        host.pump_with(&mut metrics);
        let us = t.elapsed().as_secs_f64() * 1e6;
        let area = host.damage().clip_to(view);
        if let Some(a) = area {
            canvas.clear_within(a, fulgurite_shell::CLEAR);
            canvas.render_within(&host.list, a);
        }
        (us, area.is_some())
    };

    for k in 0..20 {
        let s = &mut host.app.model[0];
        s.clear();
        let _ = write!(s, "warm {k}");
        frame(&mut host);
    }

    // Idle: nothing changes, so nothing may be damaged.
    let (mut idle, mut idle_damaged) = (f64::INFINITY, 0usize);
    for _ in 0..iters {
        let (us, damaged) = frame(&mut host);
        idle = idle.min(us);
        idle_damaged += damaged as usize;
    }

    // One row changes: the same strings the ladder's steps use, so the
    // row's width is constant frame to frame.
    let (mut one, mut one_damaged) = (f64::INFINITY, 0usize);
    for k in 0..iters {
        let s = &mut host.app.model[0];
        s.clear();
        let _ = write!(s, "counter: {:05} #p", k % 10000);
        let (us, damaged) = frame(&mut host);
        one = one.min(us);
        one_damaged += damaged as usize;
    }

    // Every row changes.
    let (mut all, mut all_damaged) = (f64::INFINITY, 0usize);
    for k in 0..iters {
        for (i, s) in host.app.model.iter_mut().enumerate() {
            s.clear();
            let _ = write!(s, "row {i} · {k}");
        }
        let (us, damaged) = frame(&mut host);
        all = all.min(us);
        all_damaged += damaged as usize;
    }

    // The setup, asserted: a row that timed a frame in which nothing
    // happened would be the fastest row in the table.
    let tree_h = host.states[0].size.h;
    assert!(!host.list.cmds.is_empty(), "the host drew nothing, so the pump rows measured nothing");
    assert!(
        tree_h < LAYOUT_H as f32 * 0.5 && tree_h > n as f32,
        "the column is {tree_h} px for {n} rows against a {LAYOUT_H} px bound: the height bound binds, or no row has height"
    );
    assert_eq!(idle_damaged, 0, "an idle pump damaged the screen on {idle_damaged} of {iters} frames");
    assert_eq!(one_damaged, iters, "a changed row damaged the screen on {one_damaged} of {iters} frames: the write did not reach the frame");
    assert_eq!(all_damaged, iters, "changing every row damaged the screen on {all_damaged} of {iters} frames: the writes did not reach the frame");

    let strategy = std::any::type_name::<<Host<Rows> as HostStrategy>::I>();
    eprintln!("pump: strategy {strategy}, tree height {tree_h} px, damaged frames idle {idle_damaged} / one {one_damaged} / all {all_damaged} of {iters}");
    println!("fulgurite/{:<22} {idle:9.1} us   ({n} rows)", "pump: idle");
    println!("fulgurite/{:<22} {one:9.1} us   ({n} rows)", "pump (Host)");
    println!("fulgurite/{:<22} {all:9.1} us   ({n} rows)", "ALL rows: pump (Host)");
}

/// Names a `Host`'s invalidation strategy from its type, so the pump
/// rows print the default they ran under instead of asserting one.
trait HostStrategy {
    type I;
}
impl<A: App, R: Retention, I: fulgurite::Invalidation> HostStrategy for Host<A, R, I> {
    type I = I;
}

fn main() {
    let n: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(3000);
    let iters: usize = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(200);

    let font = FontStack::system().expect("a system font: every arm shapes text for real");
    let mut metrics = FontMetrics::new(font.clone());

    let mut ui = Ui::default();
    ui.rows.items = (0..n).map(|i| Label::new(format!("row {i}"))).collect();

    // **The column is pinned to the viewport width, and this is load-bearing
    // for the damage number** (T16.2).
    //
    // `List::paint` clips its items to the list node's rect, and that node's
    // width is the *widest row*. A row whose text got one pixel wider
    // therefore rewrote the clip, and `Diffing::step` unions old ink with
    // new -- so a one-row change damaged the entire column. At 100 rows this
    // arm alternated between 1,562 and 57,600 damaged pixels depending on
    // which digits row 0 happened to contain, and because the arm reports a
    // *minimum*, it preferentially selected the frames where the width did
    // not change. The published `+render (damage)` figure described the
    // lucky frames.
    //
    // A pinned width is also the more representative case: a list in a
    // window is the window's width, not its content's.
    let mut styles = pass::default_styles(&ui);
    fulgurite::style::cascade_deep(
        &mut ui,
        // Two `Kind` rules: equal specificity, so already in the order a
        // `Stylesheet` checks (M62/T62.5).
        fulgurite::style::Stylesheet::new(&[
            // The **list node**, not its parent: `List::paint` clips to
            // `rect_of(&st[i])` on its own state, so pinning the column
            // above it leaves the content-dependent width in place. Pinning
            // `Ui` first was exactly that mistake, and `DIAG=1` -- newly
            // able to tell the truth -- reported a full-height damage strip
            // until this line named the right node.
            Rule::new(Selector::Kind("list"), Patch::new().width(Length::Fixed(W as f32))),
            Rule::new(Selector::Kind("Ui"), Patch::new().width(Length::Fixed(W as f32))),
        ]),
        &mut styles,
    );
    let mut st = vec![fulgurite::NodeState::default(); Ui::NODE_COUNT];
    // Natural height, as Qt's harness is careful to give its rows: squashing
    // 3000 rows into 800 px is a different and much cheaper layout problem.
    let view = Constraints { min_w: 0.0, max_w: W as f32, min_h: 0.0, max_h: f32::INFINITY };

    let mut list = DisplayList::new();
    let canvas_font = font.clone();
    let mut canvas = Canvas::with_font(W, H, &font);
    let mut retain = Incremental::default();

    let layout = |ui: &mut Ui, st: &mut Vec<fulgurite::NodeState>, m: &mut FontMetrics| {
        let mut cx = LayoutCx::new(m);
        pass::layout_with(ui, &mut cx, &styles, st, view);
    };

    // Warm-up: caches, the allocator's high-water mark, and the branch
    // predictor. 20, as the Qt and GTK harnesses use.
    for k in 0..20 {
        ui.rows.items[0].set(format!("warm {k}"));
        layout(&mut ui, &mut st, &mut metrics);
        list.clear();
        {
            let mut rec = Recording::new(&mut list, &mut retain);
            pass::paint(&ui, &st, &mut rec);
        }
        retain.finish();
    }

    // The idle floor: the same loop with **no text change**, so the
    // comparison is symmetric. Qt's harness reports one for exactly this
    // reason — a framework that spends 251 us on a frame where nothing
    // happened is telling you something a "cost of the change" number
    // alone would hide, and so is one that spends nothing.
    let mut floor = f64::INFINITY;
    for _ in 0..iters {
        let t = Instant::now();
        layout(&mut ui, &mut st, &mut metrics);
        list.clear();
        {
            let mut rec = Recording::new(&mut list, &mut retain);
            pass::paint(&ui, &st, &mut rec);
        }
        let d = retain.finish();
        if let Some(area) = d.clip_to([0.0, 0.0, W as f32, H as f32]) {
            canvas.clear_within(area, fulgurite_shell::CLEAR);
            canvas.render_within(&list, area);
        }
        floor = floor.min(t.elapsed().as_secs_f64() * 1e6);
    }
    println!("fulgurite/{:<22} {floor:9.1} us   ({n} rows)", "idle (floor)");

    // The **all-rows-change** workload, which is what Lumen's criterion
    // benches (`vs_toolkits`, `vs_iced`) measure against masonry and iced.
    // Every row's text changes, so no cache can serve any of it and no
    // damage rect can be smaller than the frame — the measurement that
    // stops a shaping cache flattering one side.
    let mut best_all = [f64::INFINITY; 2];
    for k in 0..iters {
        for (i, row) in ui.rows.items.iter_mut().enumerate() {
            row.set(format!("row {i} · {k}"));
        }
        let t = Instant::now();
        layout(&mut ui, &mut st, &mut metrics);
        best_all[0] = best_all[0].min(t.elapsed().as_secs_f64() * 1e6);

        for (i, row) in ui.rows.items.iter_mut().enumerate() {
            row.set(format!("row {i} · {k}."));
        }
        let t = Instant::now();
        layout(&mut ui, &mut st, &mut metrics);
        list.clear();
        pass::paint(&ui, &st, &mut list);
        best_all[1] = best_all[1].min(t.elapsed().as_secs_f64() * 1e6);
    }
    println!("fulgurite/{:<22} {:9.1} us   ({n} rows)", "ALL rows: layout", best_all[0]);
    println!("fulgurite/{:<22} {:9.1} us   ({n} rows)", "ALL rows: +paint", best_all[1]);

    let mut best = [f64::INFINITY; 4];
    for k in 0..iters {
        // Every sub-step's string is the **same length and the same glyph
        // widths** -- five zero-padded digits and a step marker. The four
        // steps used to append `.`, `..` and `...`, so each measured a
        // differently-wide row and moved the column's intrinsic width
        // between sub-steps. Digits are tabular in both candidate faces, so
        // this run's width is constant frame to frame (T16.2).
        let text = |step: u8| format!("counter: {:05} #{step}", k % 10000);

        // 1. layout only
        ui.rows.items[0].set(text(0));
        let t = Instant::now();
        layout(&mut ui, &mut st, &mut metrics);
        best[0] = best[0].min(t.elapsed().as_secs_f64() * 1e6);

        // 2. layout + paint
        ui.rows.items[0].set(text(1));
        let t = Instant::now();
        layout(&mut ui, &mut st, &mut metrics);
        list.clear();
        pass::paint(&ui, &st, &mut list);
        best[1] = best[1].min(t.elapsed().as_secs_f64() * 1e6);

        // 3. + rasterise the whole viewport
        ui.rows.items[0].set(text(2));
        let t = Instant::now();
        layout(&mut ui, &mut st, &mut metrics);
        list.clear();
        pass::paint(&ui, &st, &mut list);
        canvas.clear(fulgurite_shell::CLEAR);
        canvas.render_within(&list, [0.0, 0.0, W as f32, H as f32]);
        best[2] = best[2].min(t.elapsed().as_secs_f64() * 1e6);

        // 4. + rasterise only the damage
        ui.rows.items[0].set(text(3));
        let t = Instant::now();
        layout(&mut ui, &mut st, &mut metrics);
        list.clear();
        {
            // Retention observes the stream as paint goes past (T13.8), so
            // this is the cost a real frame pays, not an extra pass.
            let mut rec = Recording::new(&mut list, &mut retain);
            pass::paint(&ui, &st, &mut rec);
        }
        let d = retain.finish();
        if let Some(area) = d.clip_to([0.0, 0.0, W as f32, H as f32]) {
            canvas.clear_within(area, fulgurite_shell::CLEAR);
            canvas.render_within(&list, area);
        }
        best[3] = best[3].min(t.elapsed().as_secs_f64() * 1e6);
    }

    // The dev surface, when it is compiled in. `observe` runs the agent's
    // journal diff *and* the ambient audit over the whole tree on every
    // painted frame — the right default for `cargo run` and the wrong thing
    // to put in a row next to Qt, which runs no such pass. Measured, not
    // assumed, and reported as its own row (T14/BENCH note).
    #[cfg(feature = "observe")]
    {
        let mut agent = fulgurite_agent::Agent::new();
        let mut best_obs = f64::INFINITY;
        for k in 0..iters {
            ui.rows.items[0].set(format!("obs {k}"));
            let t = Instant::now();
            layout(&mut ui, &mut st, &mut metrics);
            list.clear();
            pass::paint(&ui, &st, &mut list);
            {
                let mut tree = fulgurite_agent::TreeMut::of_root(&mut ui, &styles, &st, None);
                agent.frame_done(&mut tree, fulgurite_agent::FrameTiming::passes(0, 0));
            }
            best_obs = best_obs.min(t.elapsed().as_secs_f64() * 1e6);
        }
        println!("fulgurite/{:<22} {best_obs:9.1} us   ({n} rows)", "+paint +observe");
    }

    assert!(!list.cmds.is_empty(), "the frame drew nothing, so it measured nothing");
    if std::env::var_os("DIAG").is_some() {
        // **Paint a real frame first.** This used to call `retain.finish()`
        // straight after the loops, with no intervening `observe` -- so
        // `Diffing::finish` saw zero observed commands against a non-empty
        // previous frame, took that for a structural change and returned
        // `Damage::All` unconditionally. The diagnostic printed `All`
        // whatever the frame actually damaged, which is to say it had never
        // once been true (T16.2).
        //
        // Two frames, because the first re-establishes the baseline the
        // loops above left and only the second reports a one-row change.
        let mut area = None;
        for step in 0..2u8 {
            ui.rows.items[0].set(format!("diag: {:05} #{step}", 4242));
            layout(&mut ui, &mut st, &mut metrics);
            list.clear();
            let mut rec = Recording::new(&mut list, &mut retain);
            pass::paint(&ui, &st, &mut rec);
            drop(rec);
            area = retain.finish().clip_to([0.0, 0.0, W as f32, H as f32]);
        }
        let px = area.map_or(0, |a| ((a[2] - a[0]) * (a[3] - a[1])).max(0.0) as u64);
        eprintln!("diag: {} cmds, damage {:?}", list.cmds.len(), area);
        eprintln!("diag: damaged {px} px of {}", W as u64 * H as u64);
        eprintln!("diag: tree height {}", st[0].size.h);

        // **Is the damage the same every frame?** The reason this check
        // exists: the arm reports a *minimum* over 200 iterations, so a
        // damage figure that varies frame to frame is reported at its
        // smallest and the published number describes the luckiest frame
        // rather than the typical one. Before T16.2 this swung between
        // 1,562 and 57,600 px at N=100. A spread here is a broken
        // measurement, not a curiosity.
        // A row's height, derived from the column rather than read out of
        // `st`: `List`'s items live in its arena, not in the node table, so
        // `st` holds only `Ui` and the list itself. The first version of
        // this line used `st[1].size.h` -- the list's *total* height, 2200
        // px at N=100 -- which made the bound below 4400 px and the
        // assertion vacuous. It passed, which is how it was noticed.
        let row_h = (st[0].size.h / n as f32).max(1.0);
        let (mut lo, mut hi, mut tallest) = (u64::MAX, 0u64, 0.0f32);
        for k in 0..200u32 {
            ui.rows.items[0].set(format!("counter: {:05} #{}", k % 10000, k % 4));
            layout(&mut ui, &mut st, &mut metrics);
            list.clear();
            let mut rec = Recording::new(&mut list, &mut retain);
            pass::paint(&ui, &st, &mut rec);
            drop(rec);
            let a = retain.finish().clip_to([0.0, 0.0, W as f32, H as f32]);
            let p = a.map_or(0, |a| ((a[2] - a[0]) * (a[3] - a[1])).max(0.0) as u64);
            tallest = tallest.max(a.map_or(0.0, |a| a[3] - a[1]));
            lo = lo.min(p);
            hi = hi.max(p);
        }
        eprintln!(
            "diag: damage over 200 frames: {lo}..{hi} px, tallest {tallest:.0} px              ({:.1} rows of {row_h:.0} px)",
            tallest / row_h
        );

        // **The property is the height, not the area.** The area still moves
        // a little because row 0's own width moves: the face's digits are
        // not perfectly tabular, so `counter: 00042` and `counter: 00199`
        // differ by about a pixel. That is *correct* damage -- the row
        // really did change width -- and asserting it away would be
        // asserting that text has fixed width.
        //
        // What must not happen is the damage escaping the changed row and
        // taking the column with it, which is what a content-dependent
        // container clip did: 1,562 px on a lucky frame and 57,600 on an
        // unlucky one, 36 rows tall. Two rows is the bound; the first
        // version of this check asserted exact equality, failed on the
        // one-pixel wobble, and was testing the wrong thing.
        assert!(
            tallest <= row_h * 2.0,
            "damage is {tallest:.0} px tall, {:.1} rows: it has escaped the row that changed",
            tallest / row_h
        );
    }
    for (what, us) in
        ["layout", "+paint", "+render (full)", "+render (damage)"].iter().zip(best)
    {
        println!("fulgurite/{what:<22} {us:9.1} us   ({n} rows)");
    }

    pump_rows(n, iters, &canvas_font);

    // **Culled paint, reported apart and never mixed in** (T16.12).
    //
    // Every row above materializes and paints all N rows, because that
    // is what `GtkBox`, `QVBoxLayout` and iced's `column` do and it is
    // what makes the comparison in `docs/results-competitive.md` fair.
    // A `DisplayList` told where the frame is going culls the rows that
    // cannot be seen — which is what GTK and Qt do in *their* paint
    // paths, and what this framework did not.
    //
    // It is a separate row and not a replacement, because quoting it
    // against an arm that does not cull would be comparing forty rows
    // of work with ten thousand.
    let mut culled = f64::INFINITY;
    let mut culled_cmds = 0usize;
    for k in 0..iters {
        ui.rows.items[0].set(format!("counter: {:05} #c", k % 10000));
        let t = Instant::now();
        layout(&mut ui, &mut st, &mut metrics);
        list.clear();
        list.set_bounds(Some([0.0, 0.0, W as f32, H as f32]));
        pass::paint(&ui, &st, &mut list);
        culled = culled.min(t.elapsed().as_secs_f64() * 1e6);
        culled_cmds = list.cmds.len();
    }
    list.set_bounds(None);
    println!(
        "fulgurite/{:<22} {culled:9.1} us   ({n} rows, {culled_cmds} of {} cmds)",
        "+paint (culled)",
        n + 2
    );
}
