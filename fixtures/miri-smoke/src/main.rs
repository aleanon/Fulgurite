//! Release-shaped harness: exercises the whole core in one `main`.
//!
//! Originally a UB probe for the `base + offset` casts. Those are gone —
//! the release core contains no `unsafe` at all — so this is now a
//! smoke test that every recursive path runs: layout, paint, hit
//! testing, dispatch, a scrolled repeater, runtime assembly, and the
//! inbox. It stays because `cargo miri run -p miri-smoke` remains the
//! cheapest whole-core check if the tooling is ever fixed.
//!
//! **Each of those paths asserts that it ran** (M91, R-l-22). The run used
//! to print `hits`, `clicks` and `rows` and check none of them, so a
//! repeater whose rows had stopped being clickable printed `rows=[]` and
//! exited 0.

use fulgurite::assemble::Assembled;
use fulgurite::inbox::Inbox;
use fulgurite_widgets::ops::{Button, Fixed, Label, Spacer};
use fulgurite::repeat::Repeat;
use fulgurite::{pass, Constraints, Event, EventCtx, NodeState, StaticTree, Widget};

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 300.0, min_h: 0.0, max_h: 300.0 };

#[derive(StaticTree, Default)]
#[widget(row, spacing = 2.0)]
struct Row {
    icon: Fixed,
    name: Label,
    pick: Button<App>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 1.0, fuse)]
struct Cell {
    a: Label,
    b: Fixed,
    c: Spacer,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    head: Label,
    cell: Cell,
    save: Button<App>,
    list: Repeat<Row, ()>,
}

#[derive(Default)]
struct App {
    ui: Ui,
    clicks: u32,
    rows: Vec<u64>,
}

impl fulgurite::event::App for App {
    // M33: this app keeps handlers on the whole of itself.
    type State = Self;
    fn state_mut(&mut self) -> &mut Self::State {
        self
    }
    // M28/T28.2: this fixture defers no work. `Never` is
    // uninhabited, so nothing can be sent and `apply` cannot
    // be called.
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
}

fn on_save(a: &mut App, _: &EventCtx) {
    a.clicks += 1;
}
fn on_pick(a: &mut App, c: &EventCtx) {
    a.rows.push(c.row.unwrap_or(u64::MAX));
}
fn bind(r: &mut Row, _row: usize, _: &()) {
    r.icon.w = 6.0;
    r.icon.h = 6.0;
    r.name.set("row");
    r.pick.label = "p";
    r.pick.on_click = Some(on_pick);
}

fn main() {
    let mut app = App::default();
    app.ui.head.set("head");
    app.ui.cell.a.set("cell");
    app.ui.save.label = "save";
    app.ui.save.on_click = Some(on_save);
    app.ui.list = Repeat::new(500, 12.0, bind);

    let mut st = [NodeState::default(); Ui::NODE_COUNT];
    let sty = pass::default_styles(&app.ui);

    // layout + paint, including the fused subtree and the repeater's
    // nested per-instance layout.
    pass::layout(&mut app.ui, &sty, &mut st, VIEW);
    let mut sum = fulgurite::DisplayList::new();
    pass::paint(&app.ui, &st, &mut sum);

    // hit testing across the whole tree.
    let mut hits = 0;
    for i in 0..Ui::NODE_COUNT {
        let s = &st[i];
        if s.size.w > 0.0 && s.size.h > 0.0 {
            let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
            if pass::hit_test(&app.ui, &st, x, y).is_some() {
                hits += 1;
            }
        }
    }

    assert!(!sum.is_empty(), "paint emitted no commands");
    assert!(hits > 0, "no node's centre hit anything ({hits} of {} nodes)", Ui::NODE_COUNT);

    // dispatch over every node's centre.
    let mut input = fulgurite::event::InputState::default();
    let targets: Vec<(f32, f32)> = (0..Ui::NODE_COUNT)
        .map(|i| (st[i].pos.x + st[i].size.w / 2.0, st[i].pos.y + st[i].size.h / 2.0))
        .collect();
    for (x, y) in targets {
        for ev in [Event::down(x, y), Event::up(x, y)] {
            pass::dispatch(&mut app, &sty, &mut st, &mut input, &ev);
        }
    }

    assert_eq!(app.clicks, 1, "the press on #save's centre ran on_save {} times (want 1)", app.clicks);
    let unscrolled = app.rows.len();

    // scrolled repeater: window re-materializes and a click resolves to
    // a different row -- the first one of the scrolled window, which at
    // 60 px of 12 px rows is row 5 and not row 0.
    app.ui.list.scroll = 60.0;
    pass::layout(&mut app.ui, &sty, &mut st, VIEW);
    let first = app.ui.list.first_row();
    assert_eq!(first, 5, "the scrolled repeater's window starts at row {first} (want 5)");
    let inst = app.ui.list.instance_state(0, 3);
    let (bx, by) = (inst.pos.x + inst.size.w / 2.0, inst.pos.y + inst.size.h / 2.0);
    for ev in [Event::down(bx, by), Event::up(bx, by)] {
        pass::dispatch(&mut app, &sty, &mut st, &mut input, &ev);
    }

    assert_eq!(
        app.rows.len(),
        unscrolled + 1,
        "the press on the scrolled window's first `pick` reached on_pick {} times (want 1); rows {:?}",
        app.rows.len() - unscrolled,
        app.rows
    );
    assert_eq!(
        app.rows.last().copied(),
        Some(first as u64),
        "the scrolled click resolved to row {:?}, not the window's first row {first}",
        app.rows.last()
    );

    // runtime assembly (§8's concat-at-startup path).
    let mut asm = Assembled::<Row>::new(8);
    asm.layout(VIEW);
    let mut asum = fulgurite::DisplayList::new();
    asm.paint(&mut asum);

    // the async seam.
    let inbox: Inbox<u32> = Inbox::new();
    inbox.post(7);
    fn apply(a: &mut App, m: u32) {
        a.clicks += m;
    }
    inbox.drain(&mut app, apply);
    assert_eq!(app.clicks, 1 + 7, "the inbox's 7 did not reach the application: clicks {}", app.clicks);
    assert!(!asum.is_empty(), "the assembled rows painted no commands");

    println!(
        "ok: cmds={} hits={hits} clicks={} rows={:?} asm-cmds={} depth={}",
        sum.len(),
        app.clicks,
        app.rows,
        asum.len(),
        Ui::DEPTH,
    );
}
