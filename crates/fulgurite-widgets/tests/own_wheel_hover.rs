//! **A list's lit row follows its own wheel** — M95/T95.10, R-i-close-14
//! (R-i-frame-3's sibling).
//!
//! A row list that scrolls its own rows (`OptionList` since M57/A18,
//! `CommandList` and `Tree` since T95.9) lights the row under the
//! pointer from `Event::Hover`, by index. Its own wheel moved the rows
//! and not the index, so the lit row scrolled away with its data while
//! the pointer stayed over another. The host's re-hover after a wheel
//! (R-i-frame-3) cannot see it: the node under the pointer is the same
//! list, with no row of the host's kind.
//!
//! Each case lights row 1, turns the wheel by two rows, and asks which
//! row is lit; the pointer never moves.

use fulgurite::menu::MenuEntry;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::{Branch, ContextMenu, Label, PickList, Tree};

static MANY: [MenuEntry; 40] = {
    let mut a = [MenuEntry::new("cmd", 0); 40];
    let mut k = 0;
    while k < 40 {
        a[k] = MenuEntry::new("cmd", k as u32);
        k += 1;
    }
    a
};

const NAMES: [&str; 40] = ["o"; 40];

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("tree")]
    tree: Tree<40>,
    #[widget_id("pick")]
    pick: PickList<40>,
    #[widget_id("ctx")]
    ctx: ContextMenu<Label>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

static SHEET: &[Rule] = &[Rule::new(Selector::Id("tree"), Patch::new().height(Length::Fixed(150.0)))];

fn part(owner: &str, wid: &str) -> usize {
    let t = <Ui as Widget>::SUB_TABLE;
    let o = fulgurite::style::index_of_wid(t, owner).unwrap();
    if wid.is_empty() {
        return o;
    }
    fulgurite::style::subtree_range(t, o).find(|&k| t[k].wid == wid).unwrap()
}

fn host() -> Host<App> {
    let mut app = App::default();
    app.ui.tree = Tree::new((0..30).map(|_| Branch::new("row", 0)));
    app.ui.pick = PickList::new(NAMES.iter().copied());
    app.ui.ctx = ContextMenu::new(Label::new("area"), &MANY);
    let mut h: Host<App> = Host::new(app, 400, 600);
    h.set_stylesheet(SHEET);
    h.pump();
    h
}

/// Light row 1 of the list at `node` (rows `row_h` tall), wheel by two
/// rows, and answer the lit row before and after.
fn lit(h: &mut Host<App>, node: usize, row_h: f32, hot: fn(&App) -> Option<usize>) -> (Option<usize>, Option<usize>) {
    let s = h.states[node];
    let (x, y) = (s.pos.x + 30.0, s.pos.y + s.pad.1 + 1.5 * row_h);
    h.post(Event::PointerMove { x, y });
    h.pump();
    let before = hot(&h.app);
    h.post(Event::Scroll { x, y, dx: fulgurite::event::Pan::ZERO, dy: -2.0 * row_h });
    h.pump();
    h.pump();
    (before, hot(&h.app))
}

#[test]
fn a_trees_lit_row_follows_its_wheel() {
    let mut h = host();
    let (before, after) = lit(&mut h, part("tree", ""), 26.0, |a| a.ui.tree.hot());
    println!("Tree: lit {before:?} -> {after:?}, scroll {}", h.app.ui.tree.scroll());
    assert_eq!(before, Some(1), "setup: the pointer does not light row 1");
    assert_eq!(after, Some(3), "a Tree's lit row scrolled away with its data under a still pointer");
}

#[test]
fn an_option_lists_lit_row_follows_its_wheel() {
    let mut h = host();
    h.app.ui.pick.list.open = true;
    h.invalidate_all();
    h.pump();
    let (before, after) = lit(&mut h, part("pick", "chooser-list"), 30.0, |a| a.ui.pick.list.content.hot());
    println!("OptionList: lit {before:?} -> {after:?}");
    assert_eq!(before, Some(1), "setup: the pointer does not light row 1");
    assert_eq!(after, Some(3), "an OptionList's lit row scrolled away with its data under a still pointer");
}

#[test]
fn a_command_lists_lit_row_follows_its_wheel() {
    let mut h = host();
    h.app.ui.ctx.open_at(10.0, 0.0);
    h.invalidate_all();
    h.pump();
    h.pump();
    let (before, after) = lit(&mut h, part("ctx", fulgurite_widgets::menu::PART_LIST), 30.0, |a| a.ui.ctx.menu.content.hot());
    println!("CommandList: lit {before:?} -> {after:?}, scroll {}", h.app.ui.ctx.menu.content.scroll());
    assert_eq!(before, Some(1), "setup: the pointer does not light row 1");
    assert_eq!(after, Some(3), "a CommandList's lit row scrolled away with its data under a still pointer");
}

/// The other direction: a wheel posted with nothing lit (a host's
/// `input.scroll`, no pointer over the rows) lights nothing.
#[test]
fn a_wheel_with_nothing_lit_lights_nothing() {
    let mut h = host();
    let s = h.states[part("tree", "")];
    let (x, y) = (s.pos.x + 30.0, s.pos.y + 40.0);
    h.post(Event::Scroll { x, y, dx: fulgurite::event::Pan::ZERO, dy: -52.0 });
    h.pump();
    println!("Tree, nothing lit: scroll {}, lit {:?}", h.app.ui.tree.scroll(), h.app.ui.tree.hot());
    assert_eq!(h.app.ui.tree.scroll(), 52.0, "setup: the wheel did not scroll the tree");
    assert_eq!(h.app.ui.tree.hot(), None, "a wheel with nothing lit lit a row");
}
