//! **A menu taller than the window scrolls, and the keyboard's row is
//! always drawn** — M95/T95.9 (R-i-widgets-1).
//!
//! A `CommandList` holds up to 64 rows of 30 px, and `Popup` gives it at
//! most the window's height, clipping the rest. It had no scroll offset
//! and no reveal: End put the keyboard's row on entry 39, drawn at
//! y 1176 in a 600 px box, so Enter ran a command nobody could see; the
//! wheel was declined; and the rows past the box could not be pressed.
//! This is the defect M91 fixed in `OptionList` (R-widgets-other-5) and
//! M57/A18 gave it a wheel for, not carried to the other row list. The
//! fix is that one, per widget, and the list keeps it now that T95.8's
//! framework request ships too (the owner's Q11,
//! `docs/reveal-decision.md` §7): a popup is out of flow, so no scroller
//! outside it can reveal its rows.
//!
//! Driven through a `Host` (a context menu opened at a point, its list
//! focused as the host's overlay focus leaves it), under both
//! strategies. The other direction: a menu that fits does not scroll and
//! declines the wheel, so it reaches what is behind.

use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::menu::MenuEntry;
use fulgurite::retain::Incremental;
use fulgurite::{App as DeriveApp, Event, Key, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::{ContextMenu, Label};

static MANY: [MenuEntry; 40] = {
    let mut a = [MenuEntry::new("cmd", 0); 40];
    let mut k = 0;
    while k < 40 {
        a[k] = MenuEntry::new("cmd", k as u32);
        k += 1;
    }
    a
};

static FEW: [MenuEntry; 3] = [MenuEntry::new("a", 0), MenuEntry::new("b", 1), MenuEntry::new("c", 2)];

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("ctx")]
    ctx: ContextMenu<Label>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn list_idx() -> usize {
    let t = <Ui as Widget>::SUB_TABLE;
    let o = fulgurite::style::index_of_wid(t, "ctx").unwrap();
    fulgurite::style::subtree_range(t, o).find(|&k| t[k].wid == fulgurite_widgets::menu::PART_LIST).unwrap()
}

fn open<I: Invalidation>(entries: &'static [MenuEntry]) -> Host<App, Incremental, I> {
    let mut app = App::default();
    app.ui.ctx = ContextMenu::new(Label::new("area"), entries);
    let mut h: Host<App, Incremental, I> = Host::new(app, 400, 600);
    h.pump();
    h.app.ui.ctx.open_at(10.0, 0.0);
    h.invalidate_all();
    h.pump();
    h.pump();
    assert!(h.app.ui.ctx.is_open(), "setup: the menu did not open");
    assert_eq!(h.input.focus, Some(list_idx() as u32), "setup: the open menu's list is not focused");
    h
}

fn key<I: Invalidation>(h: &mut Host<App, Incremental, I>, k: Key) {
    h.post(Event::Key { key: k, down: true });
    h.post(Event::Key { key: k, down: false });
    h.pump();
    h.pump();
}

/// The keyboard row's top and bottom in the window, and the list's box.
fn row<I: Invalidation>(h: &Host<App, Incremental, I>) -> (usize, f32, f32, f32, f32) {
    let l = h.states[list_idx()];
    let list = &h.app.ui.ctx.menu.content;
    let k = list.highlight().expect("a keyboard row");
    let top = l.pos.y + l.pad.1 + 30.0 * k as f32 - list.scroll();
    (k, top, top + 30.0, l.pos.y, l.pos.y + l.size.h)
}

fn end_reveals<I: Invalidation>(name: &str) {
    let mut h = open::<I>(&MANY);
    key(&mut h, Key::End);
    let (k, top, bottom, b0, b1) = row(&h);
    println!("{name}: End: highlight {k}, its row {top}..{bottom}, box {b0}..{b1}, scroll {}", h.app.ui.ctx.menu.content.scroll());
    assert_eq!(k, 39, "{name}: setup: End did not reach the last entry");
    assert!(top >= b0 && bottom <= b1, "{name}: End's row {top}..{bottom} lies outside the menu's box {b0}..{b1}");
    key(&mut h, Key::Home);
    let (k, top, bottom, b0, b1) = row(&h);
    println!("{name}: Home: highlight {k}, its row {top}..{bottom}, box {b0}..{b1}");
    assert_eq!(k, 0, "{name}: setup: Home did not reach the first entry");
    assert!(top >= b0 && bottom <= b1, "{name}: Home's row {top}..{bottom} lies outside the menu's box {b0}..{b1}");
}

#[test]
fn end_and_home_show_their_row_boundaries() {
    end_reveals::<Boundaries<256>>("boundaries");
}

#[test]
fn end_and_home_show_their_row_everything() {
    end_reveals::<Everything>("everything");
}

fn wheel<I: Invalidation>(name: &str, entries: &'static [MenuEntry]) -> (bool, f32) {
    let mut h = open::<I>(entries);
    let l = h.states[list_idx()];
    let (x, y) = (l.pos.x + 20.0, l.pos.y + 20.0);
    h.post(Event::PointerMove { x, y });
    h.pump();
    h.post(Event::Scroll { x, y, dx: fulgurite::event::Pan::ZERO, dy: -100.0 });
    let handled = h.pump();
    h.pump();
    let s = h.app.ui.ctx.menu.content.scroll();
    println!("{name}: {} entries, wheel handled {handled}, scroll {s}", entries.len());
    (handled, s)
}

#[test]
fn a_menu_taller_than_the_window_takes_the_wheel() {
    for (name, (handled, s)) in [("boundaries", wheel::<Boundaries<256>>("boundaries", &MANY)), ("everything", wheel::<Everything>("everything", &MANY))] {
        assert!(handled, "{name}: the wheel over a menu taller than the window was declined");
        assert_eq!(s, 100.0, "{name}: the wheel did not scroll the menu by its delta");
    }
}

/// The other direction: a menu that fits keeps no scroll and lets the
/// wheel go.
#[test]
fn a_menu_that_fits_declines_the_wheel() {
    let (handled, s) = wheel::<Boundaries<256>>("fits", &FEW);
    assert_eq!(s, 0.0, "a menu that fits scrolled");
    assert!(!handled, "a menu that fits took the wheel");
}

/// A release on the top row after the wheel chooses the row drawn
/// there, not entry 0.
#[test]
fn a_release_after_the_wheel_chooses_the_row_drawn() {
    let mut h = open::<Boundaries<256>>(&MANY);
    let l = h.states[list_idx()];
    let (x, y) = (l.pos.x + 20.0, l.pos.y + l.pad.1 + 15.0);
    h.post(Event::PointerMove { x, y });
    h.post(Event::Scroll { x, y, dx: fulgurite::event::Pan::ZERO, dy: -300.0 });
    h.pump();
    h.post(Event::down(x, y));
    h.post(Event::up(x, y));
    h.pump();
    let picked = fulgurite::widget::Node::take_menu(&mut h.app.ui.ctx.menu.content);
    println!("after a 300 px wheel, the top row chose {picked:?}");
    assert_eq!(picked, Some(10), "a release on the top row after the wheel chose {picked:?}, not the row drawn there");
}
