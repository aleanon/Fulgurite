//! **Every overlay rule about focus, with a passive overlay open on top**
//! — M96/T96.0 (`docs/plan-review-fixes-c2108d4e.md`, R-j-frame-2,
//! R-j-frame-3).
//!
//! The rules asked about the topmost overlay of any kind. A tooltip opens
//! whenever its control has keyboard focus, and a toast can show over
//! anything, so the topmost entry was often passive: the focus ring of a
//! tipped control was suppressed, and a tip inside a modal turned the
//! modal's Tab trap off. They ask `pass::top_active` now.
//!
//! **One case per caller.** `tools/source-index/tests/overlay_readers.rs`
//! (in `just scans`, M98/T98.14) finds every function that calls
//! `top_active` and every function that reads an overlay sink whose type
//! is declared, and refuses one with no `site:` marker below unless it is
//! `top_active`, the trap routine or the listed overlay machinery. Escape
//! is the one rule that addresses the topmost entry of any kind,
//! deliberately (WCAG 1.4.13); its case pins that too. Any kind but a
//! window-anchored passive toast while something else is open
//! (`pass::escape_target`, M104/T104.2, #5), which its own case pins in
//! both directions.
//!
//! Every case runs through a `Host` under both strategies and asserts
//! its setup: the tip or toast is open, and the overlay it sits over is
//! open, before the rule is exercised.

use fulgurite::display::Cmd;
use fulgurite::event::{Mods, PointerButton};
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::prelude::*;
use fulgurite::retain::Incremental;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{Event, Key};
use fulgurite_shell::Host;
use fulgurite_widgets::popup::{Anchor, Popup};
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::{Modal, Tooltip};

fn sheet() -> [Rule; 1] {
    [Rule::new(Selector::Kind("button"), Patch::new().width(Length::Fixed(80.0)).height(Length::Fixed(28.0)))]
}

// ---- site: focus_ring_of (the ring paint_focus_ring draws) ----------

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

// ---- site: overlaid (the Tab rule, and Escape) -----------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Panel {
    #[widget_id("ok")]
    ok: Tooltip<Button<ModalApp>>,
    #[widget_id("cancel")]
    cancel: Button<ModalApp>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct ModalUi {
    #[widget_id("first")]
    first: Button<ModalApp>,
    #[widget_id("modal")]
    modal: Modal<Panel>,
    #[widget_id("last")]
    last: Button<ModalApp>,
}

#[derive(DeriveApp, Default)]
struct ModalApp {
    #[tree]
    ui: ModalUi,
}

fn modal_idx(wid: &str) -> u32 {
    fulgurite::style::index_of_wid(<ModalUi as Widget>::SUB_TABLE, wid).expect(wid) as u32
}

/// A modal opened from code: focus goes to `ok`, whose tip opens on it.
fn opened<I: Invalidation + Default>(name: &str) -> Host<ModalApp, Incremental, I> {
    let mut a = ModalApp::default();
    a.ui.first.label = "first";
    a.ui.last.label = "last";
    a.ui.modal.panel.cancel.label = "cancel";
    a.ui.modal.panel.ok = Tooltip::new(Button::default(), "tip");
    a.ui.modal.panel.ok.content.label = "ok";
    let mut h: Host<ModalApp, Incremental, I> = Host::new(a, 320, 320);
    h.set_stylesheet(&sheet());
    h.pump();
    h.app.ui.modal.open();
    h.invalidate_all();
    for _ in 0..3 {
        h.pump();
    }
    let ok = modal_idx("ok") + 1;
    assert_eq!(h.input.focus, Some(ok), "{name}: setup: the modal did not focus its first control");
    assert!(h.app.ui.modal.panel.ok.is_open(), "{name}: setup: the tip did not open on focus");
    assert!(h.open_overlays() >= 2, "{name}: setup: want the modal and the tip open, {} overlays", h.open_overlays());
    h
}

fn inside_modal(f: Option<u32>) -> bool {
    let span = fulgurite::style::subtree_range(<ModalUi as Widget>::SUB_TABLE, modal_idx("modal") as usize);
    f.is_some_and(|f| span.contains(&(f as usize)))
}

/// Shift+Tab from the tipped first control wraps to the modal's last;
/// Tab from it goes to `cancel`. Focus never leaves the modal, not even
/// for the frame before the settle would pull it back.
fn tab_trap<I: Invalidation + Default>(name: &str) {
    let cancel = modal_idx("cancel");
    let mut h = opened::<I>(name);
    h.post(Event::Modifiers(Mods::SHIFT));
    h.post(Event::Key { key: Key::Tab, down: true });
    h.pump();
    let down = h.input.focus;
    h.post(Event::Key { key: Key::Tab, down: false });
    h.post(Event::Modifiers(Mods::default()));
    for _ in 0..3 {
        h.pump();
    }
    println!("{name}: Shift+Tab with the tip open: {down:?} at the key, {:?} settled (cancel {cancel})", h.input.focus);
    assert!(inside_modal(down), "{name}: Shift+Tab left the modal while a tip showed (R-j-frame-3): {down:?}");
    assert_eq!(h.input.focus, Some(cancel), "{name}: Shift+Tab inside a modal did not wrap to its last control");

    let mut h = opened::<I>(name);
    h.post(Event::Key { key: Key::Tab, down: true });
    h.pump();
    let down = h.input.focus;
    h.post(Event::Key { key: Key::Tab, down: false });
    for _ in 0..3 {
        h.pump();
    }
    println!("{name}: Tab with the tip open: {down:?} at the key, {:?} settled", h.input.focus);
    assert!(inside_modal(down), "{name}: Tab left the modal while a tip showed: {down:?}");
    assert_eq!(h.input.focus, Some(cancel), "{name}: Tab from ok did not reach cancel");
}

#[test]
fn the_modal_tab_trap_holds_with_a_tip_open_under_boundaries() {
    tab_trap::<Boundaries<256>>("boundaries");
}

#[test]
fn the_modal_tab_trap_holds_with_a_tip_open_under_everything() {
    tab_trap::<Everything>("everything");
}

/// Escape addresses the topmost entry of any kind: the first closes the
/// tip and leaves focus and the modal, the second dismisses the modal.
fn escape<I: Invalidation + Default>(name: &str) {
    let ok = modal_idx("ok") + 1;
    let mut h = opened::<I>(name);
    h.post(Event::Key { key: Key::Escape, down: true });
    h.post(Event::Key { key: Key::Escape, down: false });
    for _ in 0..3 {
        h.pump();
    }
    println!("{name}: first Escape: tip open {}, focus {:?}", h.app.ui.modal.panel.ok.is_open(), h.input.focus);
    assert!(!h.app.ui.modal.panel.ok.is_open(), "{name}: Escape did not close the tip shown on focus");
    assert!(!h.app.ui.modal.take_dismissed(), "{name}: the Escape that closed the tip dismissed the modal too");
    assert_eq!(h.input.focus, Some(ok), "{name}: closing the tip moved focus");
    h.post(Event::Key { key: Key::Escape, down: true });
    h.post(Event::Key { key: Key::Escape, down: false });
    for _ in 0..3 {
        h.pump();
    }
    // A veil is controlled: Escape raises its flag, the application closes it.
    assert!(h.app.ui.modal.take_dismissed(), "{name}: the second Escape did not dismiss the modal");
}

#[test]
fn escape_closes_the_tip_then_the_modal_under_boundaries() {
    escape::<Boundaries<256>>("boundaries");
}

#[test]
fn escape_closes_the_tip_then_the_modal_under_everything() {
    escape::<Everything>("everything");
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

// ---- site: escape_target (Escape and a window-anchored passive toast) -

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct BarItem {
    #[widget_id("item")]
    item: Button<BarApp>,
}

/// The issue's tree (#5): a bar holding a menu, and a toast declared
/// after it, so the toast paints over the menu and is the topmost entry.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct BarUi {
    #[widget_id("open")]
    open: Button<BarApp>,
    #[widget_id("menu")]
    menu: Popup<BarItem>,
    #[widget_id("toast")]
    toast: Popup<Label>,
}

#[derive(DeriveApp, Default)]
struct BarApp {
    #[tree]
    ui: BarUi,
}

fn escape_once<I: Invalidation + Default>(h: &mut Host<BarApp, Incremental, I>) -> bool {
    h.post(Event::Key { key: Key::Escape, down: true });
    let handled = h.pump();
    h.post(Event::Key { key: Key::Escape, down: false });
    for _ in 0..3 {
        h.pump();
    }
    handled
}

/// **M104/T104.2 (#5): Escape skips a window-anchored passive toast while
/// anything else is open, and closes it when it is alone.** Both
/// directions in one case: a toast shows, a menu opens under it (in
/// paint order), and the first Escape closes the menu and leaves the
/// toast; the second, with the toast alone, closes the toast.
fn escape_past_a_toast<I: Invalidation + Default>(name: &str) {
    let mut a = BarApp::default();
    a.ui.open.label = "open";
    a.ui.menu = Popup::new(BarItem::default());
    a.ui.menu.content.item.label = "item";
    a.ui.menu.open = false;
    a.ui.toast = toast("saved");
    let mut h: Host<BarApp, Incremental, I> = Host::new(a, 400, 300);
    h.set_stylesheet(&sheet());
    h.pump();
    assert_eq!(h.open_overlays(), 1, "{name}: setup: the toast is not the one overlay");
    h.app.ui.menu.open = true;
    h.invalidate_all();
    for _ in 0..3 {
        h.pump();
    }
    let item = fulgurite::style::index_of_wid(<BarUi as Widget>::SUB_TABLE, "item").expect("item") as u32;
    let (menu_at, toast_at) = (
        fulgurite::style::index_of_wid(<BarUi as Widget>::SUB_TABLE, "menu").unwrap(),
        fulgurite::style::index_of_wid(<BarUi as Widget>::SUB_TABLE, "toast").unwrap(),
    );
    assert_eq!(h.open_overlays(), 2, "{name}: setup: want the menu and the toast open");
    assert!(menu_at < toast_at, "{name}: setup: the toast must paint after the menu, as in #5");
    assert_eq!(h.input.focus, Some(item), "{name}: setup: the menu did not take focus");

    let handled = escape_once(&mut h);
    let (menu, toast) = (h.app.ui.menu.open, h.app.ui.toast.open);
    println!("{name}: first Escape (menu, then a toast over it): handled {handled}, menu open {menu} (want false), toast open {toast} (want true), {} overlays (want 1)", h.open_overlays());
    assert!(handled, "{name}: the first Escape was not handled");
    assert!(!menu, "{name}: the first Escape left the menu open: it closed the passive toast first (#5)");
    assert!(toast, "{name}: the first Escape closed the window-anchored passive toast while a menu was open (#5)");

    let handled = escape_once(&mut h);
    let toast = h.app.ui.toast.open;
    println!("{name}: second Escape (the toast alone): handled {handled}, toast open {toast} (want false), {} overlays (want 0)", h.open_overlays());
    assert!(handled, "{name}: the Escape on a lone toast was not handled");
    assert!(!toast, "{name}: Escape no longer closes a toast that is alone");
}

#[test]
fn escape_closes_the_menu_before_a_toast_over_it_under_boundaries() {
    escape_past_a_toast::<Boundaries<256>>("boundaries");
}

#[test]
fn escape_closes_the_menu_before_a_toast_over_it_under_everything() {
    escape_past_a_toast::<Everything>("everything");
}
