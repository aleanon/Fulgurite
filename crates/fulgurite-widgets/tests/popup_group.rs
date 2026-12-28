//! **One press moves from one menu to the next** — M104/T104.18 (GitHub
//! #22).
//!
//! A press outside an open menu closes it and is consumed (release
//! included), so a press on a *second* menu's opener only closed the
//! first: moving along a row of dropdowns took two presses. A
//! `Popup::group` says which popups are openers of one family; a press on
//! another member's opener closes the open one and is then dispatched as
//! if nothing had been open.
//!
//! Three directions, each driven through `dispatch_overlaid` with a whole
//! press and release, as the window delivers them:
//! - grouped, a press on the other trigger closes the first and opens the
//!   second;
//! - grouped, a press on the open menu's own trigger only closes it;
//! - ungrouped, the first case still only closes (the old behaviour).
//!
//! Plus a press on neither trigger, grouped: still consumed. And two
//! grouped popups sharing **one parent** with their buttons: the tree does
//! not say which button opens which, so a press on either is consumed, as
//! before. That case is the only one where the walk meets the open popup
//! *and* another member, so it alone holds the "not the open one's" half
//! of the rule (the `PickList` fixture left an injection removing it
//! green: each of its popups has a parent of its own).

use fulgurite::event::{Event, InputState};
use fulgurite::overlay::{OverlaySink, Overlays};
use fulgurite::widget::Widget;
use fulgurite::{pass, Constraints, NodeState, PointerButton, StaticTree};

type PickList = fulgurite_widgets::PickList<3>;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 16.0)]
struct Ui {
    #[widget_id("a")]
    a: PickList,
    #[widget_id("b")]
    b: PickList,
    #[widget_id("gap")]
    gap: fulgurite_widgets::Label,
    /// A third member, closed, directly under the root: a walk from A's
    /// own trigger that went past A's parent (the nearest one holding a
    /// member) would find it and let the press through.
    c: fulgurite_widgets::Popup<fulgurite_widgets::Label>,
}

#[derive(Default)]
struct App {
    ui: Ui,
}

impl fulgurite::event::App for App {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self::State {
        self
    }
    // This fixture defers no work.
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

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 400.0 };

struct Run {
    app: App,
    styles: Vec<fulgurite::Style>,
    st: Vec<NodeState>,
    input: InputState,
}

impl Run {
    fn new(group: u8) -> Run {
        let mut app = App::default();
        app.ui.a = PickList::new(["Apple", "Banana", "Cherry"]);
        app.ui.b = PickList::new(["Red", "Green", "Blue"]);
        app.ui.gap = fulgurite_widgets::Label::new("elsewhere");
        app.ui.a.list.group = group;
        app.ui.b.list.group = group;
        app.ui.c.group = group;
        let styles = pass::default_styles(&app.ui);
        let st = vec![NodeState::default(); Ui::NODE_COUNT];
        let mut r = Run { app, styles, st, input: InputState::default() };
        r.layout();
        r
    }

    fn layout(&mut self) {
        pass::layout(&mut self.app.ui, &self.styles, &mut self.st, VIEW);
    }

    /// The centre of `wid`'s first descendant named `part` (or of `wid`).
    fn centre(&self, wid: &str, part: Option<&str>) -> (f32, f32) {
        let t = <Ui as Widget>::SUB_TABLE;
        let mut i = fulgurite::style::index_of_wid(t, wid).unwrap();
        if let Some(p) = part {
            i += t[i..].iter().position(|d| d.wid == p).unwrap();
        }
        let s = self.st[i];
        (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
    }

    /// A whole left press and release at `(x, y)`, each through the
    /// overlays the frame before it painted. Answers the press's
    /// `handled`.
    fn click(&mut self, (x, y): (f32, f32)) -> bool {
        let mut handled = false;
        for ev in [
            Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 },
            Event::PointerUp { x, y, button: PointerButton::Left },
        ] {
            let mut ov: Overlays<8> = Overlays::default();
            let mut list = fulgurite::DisplayList::new();
            pass::paint_overlaid(&self.app.ui, &self.st, &mut list, &mut ov);
            let h = pass::dispatch_overlaid(&mut self.app, &self.styles, &mut self.st, &mut self.input, &ov, &ev);
            handled |= matches!(ev, Event::PointerDown { .. }) && h;
            self.layout();
        }
        handled
    }

    fn open(&self) -> (bool, bool) {
        (self.app.ui.a.is_open(), self.app.ui.b.is_open())
    }
}

fn opened_a(group: u8) -> Run {
    let mut r = Run::new(group);
    let at = r.centre("a", Some("chooser-trigger"));
    r.click(at);
    assert_eq!(r.open(), (true, false), "setup: a press on A's trigger did not open A alone");
    r
}

#[test]
fn grouped_a_press_on_the_other_opener_closes_one_and_opens_the_other() {
    let mut r = opened_a(1);
    let at = r.centre("b", Some("chooser-trigger"));
    let handled = r.click(at);
    println!("grouped, press on B's trigger: (A, B) open = {:?}, handled {handled}", r.open());
    assert!(handled, "the press was not handled");
    assert_eq!(r.open(), (false, true), "one press on B's trigger did not move from A to B");
}

#[test]
fn grouped_a_press_on_the_open_menus_own_opener_only_closes_it() {
    let mut r = opened_a(1);
    let at = r.centre("a", Some("chooser-trigger"));
    r.click(at);
    println!("grouped, press on A's own trigger: (A, B) open = {:?}", r.open());
    assert_eq!(r.open(), (false, false), "a press on A's own trigger did not only close A");
}

#[test]
fn grouped_a_press_on_neither_opener_is_still_consumed() {
    let mut r = opened_a(1);
    let at = r.centre("gap", None);
    let handled = r.click(at);
    println!("grouped, press elsewhere: (A, B) open = {:?}, handled {handled}, focus {:?}", r.open(), r.input.focus);
    assert!(handled, "the dismissing press was not consumed");
    assert_eq!(r.open(), (false, false));
}

#[test]
fn ungrouped_a_press_on_the_other_opener_only_closes_the_first() {
    let mut r = opened_a(0);
    let at = r.centre("b", Some("chooser-trigger"));
    r.click(at);
    println!("ungrouped, press on B's trigger: (A, B) open = {:?}", r.open());
    assert_eq!(r.open(), (false, false), "an ungrouped popup let the press through");
}

// ---- Two grouped popups under one parent, opened by plain buttons ----

use std::sync::atomic::{AtomicUsize, Ordering};

static CLICKS_A: AtomicUsize = AtomicUsize::new(0);
static CLICKS_B: AtomicUsize = AtomicUsize::new(0);

#[derive(StaticTree, Default)]
#[widget(row, spacing = 16.0)]
struct Bar {
    #[widget_id("btn-a")]
    btn_a: fulgurite_widgets::Button<Shared>,
    pop_a: fulgurite_widgets::Popup<fulgurite_widgets::Label>,
    #[widget_id("btn-b")]
    btn_b: fulgurite_widgets::Button<Shared>,
    pop_b: fulgurite_widgets::Popup<fulgurite_widgets::Label>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct SharedUi {
    bar: Bar,
}

#[derive(Default)]
struct Shared {
    ui: SharedUi,
}

impl fulgurite::event::App for Shared {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self::State {
        self
    }
    // This fixture defers no work.
    type Msg = fulgurite::event::Never;
    fn apply(_: &mut Self, m: Self::Msg) -> bool {
        match m {}
    }
    type Tree = SharedUi;
    fn tree(&self) -> &SharedUi {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut SharedUi {
        &mut self.ui
    }
}

/// Clicks on A and on B from a press and release at `wid`'s centre, with
/// A's popup open and both grouped: each counter is this test's own.
fn shared_click(wid: &str) -> (usize, usize, bool) {
    let mut app = Shared::default();
    app.ui.bar.btn_a.label = "A";
    app.ui.bar.btn_b.label = "B";
    app.ui.bar.btn_a.on_click = Some(|_, _| {
        CLICKS_A.fetch_add(1, Ordering::SeqCst);
    });
    app.ui.bar.btn_b.on_click = Some(|_, _| {
        CLICKS_B.fetch_add(1, Ordering::SeqCst);
    });
    app.ui.bar.pop_a = fulgurite_widgets::Popup::new(fulgurite_widgets::Label::new("menu A"));
    app.ui.bar.pop_b = fulgurite_widgets::Popup::new(fulgurite_widgets::Label::new("menu B"));
    app.ui.bar.pop_a.group = 1;
    app.ui.bar.pop_b.group = 1;
    app.ui.bar.pop_a.open = true;
    let styles = pass::default_styles(&app.ui);
    let mut st = vec![NodeState::default(); SharedUi::NODE_COUNT];
    pass::layout(&mut app.ui, &styles, &mut st, VIEW);
    let i = fulgurite::style::index_of_wid(<SharedUi as Widget>::SUB_TABLE, wid).unwrap();
    let (x, y) = (st[i].pos.x + st[i].size.w / 2.0, st[i].pos.y + st[i].size.h / 2.0);
    let mut input = InputState::default();
    let (a0, b0) = (CLICKS_A.load(Ordering::SeqCst), CLICKS_B.load(Ordering::SeqCst));
    for ev in [
        Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 },
        Event::PointerUp { x, y, button: PointerButton::Left },
    ] {
        let mut ov: Overlays<8> = Overlays::default();
        let mut list = fulgurite::DisplayList::new();
        pass::paint_overlaid(&app.ui, &st, &mut list, &mut ov);
        if matches!(ev, Event::PointerDown { .. }) {
            assert!(!ov.is_empty(), "setup: A's popup did not register as an overlay");
        }
        pass::dispatch_overlaid(&mut app, &styles, &mut st, &mut input, &ov, &ev);
        pass::layout(&mut app.ui, &styles, &mut st, VIEW);
    }
    (CLICKS_A.load(Ordering::SeqCst) - a0, CLICKS_B.load(Ordering::SeqCst) - b0, app.ui.bar.pop_a.open)
}

/// One test, so the two counters are not raced by a sibling test.
#[test]
fn under_one_parent_a_grouped_press_is_ambiguous_and_consumed() {
    for wid in ["btn-b", "btn-a"] {
        let (a, b, open) = shared_click(wid);
        println!("shared parent, press on {wid}: clicks A {a}, B {b}, A's popup open {open}");
        assert!(!open, "the press did not close A's popup");
        assert_eq!((a, b), (0, 0), "a press on {wid} went through a parent holding both members");
    }
}
