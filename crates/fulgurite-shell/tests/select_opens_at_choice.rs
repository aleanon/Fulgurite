//! **A `Select` opens on its current option** — M95/T95.9, R-i-close-13
//! (R-i-widgets-4's sibling).
//!
//! A `Select` marks its `current` option when its menu opens (M57/B21),
//! but nothing scrolled the menu's repeater to it: a 40-row menu with
//! option 35 current opened at the top, the mark off-screen. The other
//! direction, in the same file: a menu whose current option already
//! shows opens unscrolled, and a menu reopened after the user scrolled
//! it away from the choice comes back to the choice.

use fulgurite::{App as DeriveApp, EventCtx, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::select::Row;
use fulgurite_widgets::Select;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("sel")]
    sel: Select<App, ()>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    pick: Option<u64>,
}

fn bind(r: &mut Row<App>, _i: usize, _: &()) {
    r.label.clear();
    r.label.push_str("option");
    r.on_click = Some(|s: &mut App, cx: &EventCtx| s.pick = cx.row);
}

/// The repeater's index: the one node that scrolls.
fn rep(h: &Host<App>) -> usize {
    let t = <Ui as Widget>::SUB_TABLE;
    (0..t.len()).find(|&k| fulgurite::widget::Node::node(&h.app.ui, k).scroll_offset().is_some()).unwrap()
}

/// Open the menu with `current`; the repeater's box, its scroll, and
/// the current row's top as drawn.
fn open_on(h: &mut Host<App>, current: usize) -> (f32, f32, f32, f32) {
    h.app.ui.sel.current = Some(current);
    h.app.ui.sel.menu.open = true;
    h.invalidate_all();
    // One frame: what it lays out is what the user sees and clicks.
    h.pump();
    let r = rep(h);
    let s = h.states[r];
    let off = fulgurite::widget::Node::node(&h.app.ui, r).scroll_offset().unwrap();
    (s.pos.y, s.pos.y + s.size.h, off, s.pos.y + 30.0 * current as f32 - off)
}

fn host() -> Host<App> {
    let mut app = App::default();
    app.ui.sel = Select::new(40, 30.0, bind);
    let mut h: Host<App> = Host::new(app, 400, 300);
    h.pump();
    h
}

#[test]
fn a_select_opens_on_its_current_option() {
    let mut h = host();
    let (b0, b1, off, top) = open_on(&mut h, 35);
    println!("current 35: repeater {b0}..{b1}, scroll {off}, row 35 at {top}..{}", top + 30.0);
    assert!(h.app.ui.sel.menu.open, "setup: the menu is not open");
    assert!(top >= b0 && top + 30.0 <= b1, "a Select opened with its current option 35 drawn at {top}, outside its menu's {b0}..{b1}");
    // The row there is row 35 to a click as well: the repeater
    // materialized the window it scrolled to, not the one it opened at.
    let x = h.states[rep(&h)].pos.x + 20.0;
    h.post(fulgurite::Event::down(x, top + 15.0));
    h.post(fulgurite::Event::up(x, top + 15.0));
    h.pump();
    println!("a click on it picked {:?}", h.app.pick);
    assert_eq!(h.app.pick, Some(35), "a click on the row drawn as option 35 picked {:?}", h.app.pick);
}

/// The other direction: a current option already shown moves nothing.
#[test]
fn a_select_whose_choice_shows_opens_unscrolled() {
    let mut h = host();
    let (b0, b1, off, top) = open_on(&mut h, 2);
    println!("current 2: repeater {b0}..{b1}, scroll {off}, row 2 at {top}");
    assert_eq!(off, 0.0, "a Select whose current option already showed scrolled on opening");
}

/// Reopened after closing, it comes back to the choice.
#[test]
fn a_select_reopened_comes_back_to_its_choice() {
    let mut h = host();
    open_on(&mut h, 35);
    h.app.ui.sel.menu.open = false;
    h.invalidate_all();
    h.pump();
    let (b0, b1, off, top) = open_on(&mut h, 3);
    println!("reopened on 3: repeater {b0}..{b1}, scroll {off}, row 3 at {top}");
    assert!(top >= b0 && top + 30.0 <= b1, "a Select reopened on option 3 drew it at {top}, outside {b0}..{b1}");
}

/// Only the opening frame scrolls: a wheel on the open menu stands.
#[test]
fn a_wheel_on_the_open_menu_is_not_undone() {
    let mut h = host();
    let (_, _, off, _) = open_on(&mut h, 35);
    let r = rep(&h);
    let s = h.states[r];
    let (x, y) = (s.pos.x + 20.0, s.pos.y + 20.0);
    h.post(fulgurite::Event::Scroll { x, y, dx: fulgurite::event::Pan::ZERO, dy: 200.0 });
    h.pump();
    h.pump();
    let after = fulgurite::widget::Node::node(&h.app.ui, r).scroll_offset().unwrap();
    println!("wheel up 200 on the open menu: scroll {off} -> {after}");
    assert_eq!(after, off - 200.0, "the open menu's wheel was undone, scroll {off} -> {after}");
}
