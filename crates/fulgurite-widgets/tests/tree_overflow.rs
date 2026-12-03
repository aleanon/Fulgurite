//! **A tree taller than its box scrolls, and the selection is always
//! drawn** — M95/T95.9 (R-i-widgets-2).
//!
//! Since M27/T27.11 a `Tree` clips its rows to its box, but it had no
//! scroll offset, no wheel and no reveal: Down walked the selection onto
//! rows clipped out of the box, the wheel was declined, and the rows past
//! the box could not be pressed. The fix is `OptionList`'s, per widget,
//! and the tree keeps it now that T95.8's request ships too (the owner's
//! Q11, `docs/reveal-decision.md` §7). A tree with no height of its own
//! grows to its rows and keeps none of this: the `ScrollView` round it
//! reveals the selected row, which the tree names through
//! `Node::reveal_rect` (the last test here).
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

/// **A tree with no height of its own, inside a `ScrollView`, reveals
/// its selected row through the scroller** — M95/T95.8 (R-i-widgets-2's
/// second half, on T95.8's request, shipped on the owner's Q11). The
/// tree grows to its 30 rows (780 px plus padding) in a 150 px page, so
/// its own scroll has nothing to do; Down walks the selection past the
/// fold and only the page can bring it back. The other direction:
/// PageUp turns the page away from the selection, and no reveal undoes
/// it.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Paged {
    #[widget_id("tree")]
    tree: Tree<40>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct PageUi {
    #[widget_id("page")]
    page: fulgurite_widgets::scroll::ScrollView<Paged>,
}

#[derive(DeriveApp, Default)]
struct PageApp {
    #[tree]
    ui: PageUi,
}

static PAGE: &[Rule] = &[Rule::new(Selector::Id("page"), Patch::new().height(Length::Fixed(150.0)))];

fn page_idx(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<PageUi as Widget>::SUB_TABLE, wid).unwrap()
}

fn in_a_page<I: Invalidation>(name: &str) {
    let mut app = PageApp::default();
    app.ui.page.content.tree = Tree::new((0..30).map(|_| Branch::new("row", 0)));
    let mut h: Host<PageApp, Incremental, I> = Host::new(app, 400, 400);
    h.set_stylesheet(PAGE);
    h.pump();
    h.post(Event::Key { key: Key::Tab, down: true });
    h.post(Event::Key { key: Key::Tab, down: false });
    h.pump();
    let (t, p) = (page_idx("tree"), page_idx("page"));
    assert_eq!(h.input.focus, Some(t as u32), "{name}: setup: Tab did not focus the tree");
    for _ in 0..20 {
        h.post(Event::Key { key: Key::Down, down: true });
        h.post(Event::Key { key: Key::Down, down: false });
        h.pump();
    }
    h.pump();
    let (ts, ps) = (h.states[t], h.states[p]);
    let tree = &h.app.ui.page.content.tree;
    let sel = tree.selected.expect("a selection");
    let top = ts.pos.y + ts.pad.1 + 26.0 * sel as f32 - tree.scroll();
    let page = h.app.ui.page.scroll;
    println!(
        "{name}: tree box {}..{} (own scroll {}), page {}..{} scrolled {page}; selected {sel} at {top}..{}",
        ts.pos.y,
        ts.pos.y + ts.size.h,
        tree.scroll(),
        ps.pos.y,
        ps.pos.y + ps.size.h,
        top + 26.0
    );
    assert_eq!(sel, 19, "{name}: setup: 20 Downs did not reach row 19");
    assert!(ts.size.h > ps.size.h, "{name}: setup: the tree fits its page, so nothing needs revealing");
    assert_eq!(tree.scroll(), 0.0, "{name}: setup: the tree scrolled its own rows; it should have grown to them");
    assert!(
        top >= ps.pos.y && top + 26.0 <= ps.pos.y + ps.size.h,
        "{name}: the selected row {top}..{} lies outside the page {}..{} (page scrolled {page})",
        top + 26.0,
        ps.pos.y,
        ps.pos.y + ps.size.h
    );
    // The other direction: a page turned away from the selection stays.
    h.post(Event::Key { key: Key::PageUp, down: true });
    h.post(Event::Key { key: Key::PageUp, down: false });
    h.pump();
    h.pump();
    let after = h.app.ui.page.scroll;
    println!("{name}: PageUp: page {page} -> {after}");
    assert!(after < page, "{name}: PageUp did not turn the page back ({page} -> {after})");
}

#[test]
fn a_tree_in_a_page_reveals_its_selection_boundaries() {
    in_a_page::<Boundaries<256>>("boundaries");
}

#[test]
fn a_tree_in_a_page_reveals_its_selection_everything() {
    in_a_page::<Everything>("everything");
}
