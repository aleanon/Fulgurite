//! **Every overlay rule about focus, with a passive overlay open on top**
//! — M96/T96.0 (`docs/plan-review-fixes-c2108d4e.md`, R-j-frame-2,
//! R-j-close-2).
//!
//! The rules asked about the topmost overlay of any kind. A tooltip opens
//! whenever its control has keyboard focus, and a toast can show over
//! anything, so the topmost entry was often passive: the focus ring of a
//! tipped control was suppressed. The driver's rules ask
//! `pass::top_active` now.
//!
//! Every case runs through a `Host` under both strategies and asserts
//! its setup: the tip or toast is open, and the overlay it sits over is
//! open, before the rule is exercised.

use fulgurite::display::Cmd;
use fulgurite::event::PointerButton;
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::prelude::*;
use fulgurite::retain::Incremental;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{Event, Key};
use fulgurite_shell::Host;
use fulgurite_widgets::popup::{Anchor, Popup};
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::Tooltip;

fn sheet() -> [Rule; 1] {
    [Rule::new(Selector::Kind("button"), Patch::new().width(Length::Fixed(80.0)).height(Length::Fixed(28.0)))]
}

// ---- site: paint_focus_ring ------------------------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct RingUi {
    #[widget_id("first")]
    first: Button<RingApp>,
    #[widget_id("tipped")]
    tipped: Tooltip<Button<RingApp>>,
    #[widget_id("plain")]
    plain: Button<RingApp>,
}

#[derive(DeriveApp, Default)]
struct RingApp {
    #[tree]
    ui: RingUi,
}

fn ring_idx(wid: &str) -> u32 {
    fulgurite::style::index_of_wid(<RingUi as Widget>::SUB_TABLE, wid).expect(wid) as u32
}

fn rings<I: Invalidation>(h: &Host<RingApp, Incremental, I>) -> usize {
    h.list.cmds.iter().filter(|c| matches!(c, Cmd::StrokedRect { .. })).count()
}

/// Tab from `first` onto the tipped button: its tip opens on focus and is
/// the topmost overlay. The ring is still drawn, and drawn once.
fn ring<I: Invalidation + Default>(name: &str) {
    let mut a = RingApp::default();
    a.ui.first.label = "first";
    a.ui.tipped = Tooltip::new(Button::default(), "a tip");
    a.ui.tipped.content.label = "tipped";
    a.ui.plain.label = "plain";
    let mut h: Host<RingApp, Incremental, I> = Host::new(a, 320, 320);
    h.set_stylesheet(&sheet());
    h.pump();
    h.input.focus = Some(ring_idx("first"));
    h.input.focus_visible = true;
    h.invalidate_all();
    h.pump();
    assert_eq!(rings(&h), 1, "{name}: setup: no ring on the first button");
    h.post(Event::Key { key: Key::Tab, down: true });
    h.post(Event::Key { key: Key::Tab, down: false });
    h.pump();
    h.pump();
    let tipped = ring_idx("tipped") + 1;
    assert_eq!(h.input.focus, Some(tipped), "{name}: setup: Tab did not reach the tipped button");
    assert!(h.app.ui.tipped.is_open(), "{name}: setup: the tip did not open on focus");
    assert!(h.open_overlays() > 0, "{name}: setup: the tip is not an overlay");
    let n = rings(&h);
    println!("{name}: focus {:?} (tipped {tipped}), tip open, rings {n} (want 1)", h.input.focus);
    assert_eq!(n, 1, "{name}: a tipped control drew no focus ring (R-j-frame-2)");
}

#[test]
fn the_ring_of_a_tipped_control_is_drawn_under_boundaries() {
    ring::<Boundaries<256>>("boundaries");
}

#[test]
fn the_ring_of_a_tipped_control_is_drawn_under_everything() {
    ring::<Everything>("everything");
}

// ---- site: settle_overlay_focus, and site: pump (step 13) ------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Item {
    #[widget_id("item")]
    item: Button<MenuApp>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct MenuUi {
    #[widget_id("field")]
    field: TextInput,
    #[widget_id("menu")]
    menu: Popup<Item>,
    #[widget_id("t1")]
    t1: Popup<Label>,
    #[widget_id("t2")]
    t2: Popup<Label>,
    #[widget_id("t3")]
    t3: Popup<Label>,
    #[widget_id("t4")]
    t4: Popup<Label>,
}

#[derive(DeriveApp, Default)]
struct MenuApp {
    #[tree]
    ui: MenuUi,
}

fn menu_idx(wid: &str) -> u32 {
    fulgurite::style::index_of_wid(<MenuUi as Widget>::SUB_TABLE, wid).expect(wid) as u32
}

fn toast(text: &'static str) -> Popup<Label> {
    let mut t = Popup::new(Label::default());
    t.passive = true;
    t.anchor = Anchor::WindowBottom;
    t.content.set(text);
    t.open = true;
    t
}

/// A field is focused by a click and four passive toasts show (painted
/// after the menu, so one is the topmost entry throughout). A menu opened
/// from code takes focus; closed from code, it gives focus back to the
/// field.
///
/// **Four toasts, not one**: `pass::settle_overlays` records the focus
/// each overlay opened over in `InputState::overlay_return`'s four slots
/// and makes the same moves, so with a slot free it covers the driver's
/// settle and an injection into the driver's sites stays green (it did,
/// with one toast). The toasts fill the slots, so the menu's moves are
/// the driver's: its settle, owed by the frame's step 13.
fn menu_under_toast<I: Invalidation + Default>(name: &str) {
    let mut a = MenuApp::default();
    a.ui.menu = Popup::new(Item::default());
    a.ui.menu.open = false;
    a.ui.menu.content.item.label = "item";
    a.ui.t1 = toast("one");
    a.ui.t2 = toast("two");
    a.ui.t3 = toast("three");
    a.ui.t4 = toast("four");
    let mut h: Host<MenuApp, Incremental, I> = Host::new(a, 400, 300);
    h.set_stylesheet(&sheet());
    h.pump();
    let field = menu_idx("field");
    let s = h.states[field as usize];
    let (x, y) = (s.pos.x + 5.0, s.pos.y + 5.0);
    h.post(Event::PointerMove { x, y });
    h.post(Event::down(x, y));
    h.post(Event::PointerUp { x, y, button: PointerButton::Left });
    h.pump();
    assert_eq!(h.input.focus, Some(field), "{name}: setup: the field was not focused");
    assert_eq!(h.open_overlays(), 4, "{name}: setup: the four toasts are not the overlays");
    assert!(h.input.overlay_return.iter().all(Option::is_some), "{name}: setup: the toasts did not fill the pass's return slots");

    h.app.ui.menu.open = true;
    h.invalidate_all();
    h.pump();
    assert_eq!(h.open_overlays(), 5, "{name}: setup: the menu did not open under the toasts");
    // Step 13: the menu that opened owes focus a move, whatever is above it.
    let owed = h.driver.more();
    let mut n = 0;
    while h.driver.more() && n < 4 {
        h.pump();
        n += 1;
    }
    let item = menu_idx("item");
    println!("{name}: menu opened under the toast: owed {owed}, focus {:?} after {n} more pumps (item {item})", h.input.focus);
    assert!(owed, "{name}: a menu opening under a passive toast asked for no frame to take focus");
    assert_eq!(h.input.focus, Some(item), "{name}: the menu that opened under a toast did not take focus");

    h.app.ui.menu.open = false;
    h.invalidate_all();
    h.pump();
    let owed = h.driver.more();
    let mut n = 0;
    while h.driver.more() && n < 4 {
        h.pump();
        n += 1;
    }
    println!("{name}: menu closed under the toast: owed {owed}, focus {:?} after {n} more pumps (field {field})", h.input.focus);
    assert!(h.app.ui.t4.open, "{name}: setup: the toasts closed");
    assert_eq!(h.input.focus, Some(field), "{name}: focus did not come back from a menu that closed under a toast");
}

#[test]
fn a_menu_under_a_toast_takes_and_returns_focus_under_boundaries() {
    menu_under_toast::<Boundaries<256>>("boundaries");
}

#[test]
fn a_menu_under_a_toast_takes_and_returns_focus_under_everything() {
    menu_under_toast::<Everything>("everything");
}
