//! **A tree taller than its box scrolls, and the selection is always
//! drawn** — M95/T95.9 (R-i-widgets-2).
//!
//! Since M27/T27.11 a `Tree` clips its rows to its box, but it had no
//! scroll offset, no wheel and no reveal: Down walked the selection onto
//! rows clipped out of the box, the wheel was declined, and the rows past
//! the box could not be pressed. The fix is `OptionList`'s, per widget
//! (T95.8's request was measured and not shipped, `docs/reveal-decision.md`
//! §6). A tree with no height of its own grows to its rows and keeps
//! none of this: that one is a `ScrollView`'s to reveal, which is
//! R-i-frame-2's open item.
//!
//! Driven through a `Host` under both strategies. The other direction: a
//! tree whose rows fit declines the wheel and never scrolls.

use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::retain::Incremental;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, Key, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::{Branch, Tree};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("tree")]
    tree: Tree<40>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

static FIXED: &[Rule] = &[Rule::new(Selector::Id("tree"), Patch::new().height(Length::Fixed(150.0)))];

fn idx() -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "tree").unwrap()
}

fn host<I: Invalidation>(rows: usize) -> Host<App, Incremental, I> {
    let mut app = App::default();
    app.ui.tree = Tree::new((0..rows).map(|_| Branch::new("row", 0)));
    let mut h: Host<App, Incremental, I> = Host::new(app, 400, 400);
    h.set_stylesheet(FIXED);
    h.pump();
    h.post(Event::Key { key: Key::Tab, down: true });
    h.post(Event::Key { key: Key::Tab, down: false });
    h.pump();
    assert_eq!(h.input.focus, Some(idx() as u32), "setup: Tab did not focus the tree");
    h
}

fn key<I: Invalidation>(h: &mut Host<App, Incremental, I>, k: Key) {
    h.post(Event::Key { key: k, down: true });
    h.post(Event::Key { key: k, down: false });
    h.pump();
}

fn downs<I: Invalidation>(name: &str) {
    let mut h = host::<I>(30);
    for _ in 0..20 {
        key(&mut h, Key::Down);
    }
    h.pump();
    let s = h.states[idx()];
    let t = &h.app.ui.tree;
    let sel = t.selected.expect("a selection");
    let top = s.pos.y + s.pad.1 + 26.0 * sel as f32 - t.scroll();
    println!("{name}: after 20 Downs: selected {sel}, its row {top}..{}, box {}..{}, scroll {}", top + 26.0, s.pos.y, s.pos.y + s.size.h, t.scroll());
    assert_eq!(sel, 19, "{name}: setup: 20 Downs did not reach row 19");
    assert!(
        top >= s.pos.y && top + 26.0 <= s.pos.y + s.size.h,
        "{name}: the selected row {top}..{} lies outside the tree's box {}..{}",
        top + 26.0,
        s.pos.y,
        s.pos.y + s.size.h
    );
    key(&mut h, Key::Home);
    let s = h.states[idx()];
    let top = s.pos.y + s.pad.1 - h.app.ui.tree.scroll();
    assert_eq!(h.app.ui.tree.selected, Some(0), "{name}: setup: Home did not select row 0");
    assert!(top >= s.pos.y, "{name}: Home's row at {top} lies above the box at {}", s.pos.y);
}

#[test]
fn down_keeps_the_selection_in_the_box_boundaries() {
    downs::<Boundaries<256>>("boundaries");
}

#[test]
fn down_keeps_the_selection_in_the_box_everything() {
    downs::<Everything>("everything");
}

fn wheel(rows: usize) -> (bool, f32) {
    let mut h = host::<Boundaries<256>>(rows);
    let s = h.states[idx()];
    let (x, y) = (s.pos.x + 30.0, s.pos.y + 30.0);
    h.post(Event::PointerMove { x, y });
    h.pump();
    h.post(Event::Scroll { x, y, dx: fulgurite::event::Pan::ZERO, dy: -100.0 });
    let handled = h.pump();
    h.pump();
    println!("{rows} rows: wheel handled {handled}, scroll {}", h.app.ui.tree.scroll());
    (handled, h.app.ui.tree.scroll())
}

#[test]
fn a_tree_taller_than_its_box_takes_the_wheel() {
    let (handled, s) = wheel(30);
    assert!(handled, "the wheel over a tree taller than its box was declined");
    assert_eq!(s, 100.0, "the wheel did not scroll the tree by its delta");
}

/// The other direction: four rows fit in 150 px.
#[test]
fn a_tree_that_fits_declines_the_wheel() {
    let (handled, s) = wheel(4);
    assert!(!handled, "a tree whose rows fit took the wheel");
    assert_eq!(s, 0.0, "a tree whose rows fit scrolled");
}

/// A press on the top row after the wheel selects the row drawn there.
#[test]
fn a_press_after_the_wheel_selects_the_row_drawn() {
    let mut h = host::<Boundaries<256>>(30);
    let s = h.states[idx()];
    let (x, y) = (s.pos.x + 30.0, s.pos.y + s.pad.1 + 13.0);
    h.post(Event::PointerMove { x, y });
    h.post(Event::Scroll { x, y, dx: fulgurite::event::Pan::ZERO, dy: -104.0 });
    h.pump();
    h.post(Event::down(x, y));
    h.post(Event::up(x, y));
    h.pump();
    println!("after a 104 px wheel, the top row press selected {:?}", h.app.ui.tree.selected);
    assert_eq!(h.app.ui.tree.selected, Some(4), "a press on the top row after the wheel selected the unscrolled row");
}
