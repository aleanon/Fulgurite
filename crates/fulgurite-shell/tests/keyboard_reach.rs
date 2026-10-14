//! **The keyboard reaches containers, and focus follows an overlay** —
//! M57/A12 (`docs/plan-widget-fixes.md`).
//!
//! `SplitPane`, `PaneGrid`, `Collapsible`, `Tree` and a picker's pad
//! handled keys in code that never ran: none of them was focusable, so
//! Tab walked past them (`docs/widget-audit.md` X8). And a modal that
//! opened left focus behind it, where a keyboard user could not reach
//! the dialog at all.

use fulgurite::event::Key;
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::{Button, Label};
use fulgurite_widgets::{Collapsible, Modal, SplitPane};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Dialog {
    #[widget_id("confirm")]
    confirm: Button<App>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
struct Ui {
    #[widget_id("before")]
    before: Button<App>,
    #[widget_id("split")]
    split: SplitPane<Label, Label>,
    #[widget_id("acc")]
    acc: Collapsible<Label>,
    #[widget_id("modal")]
    modal: Modal<Dialog>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn index(wid: &str) -> u32 {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).unwrap() as u32
}

fn host() -> Host<App> {
    let mut app = App::default();
    app.ui.before.label = "Before";
    app.ui.split = SplitPane::new(Label::new("left"), Label::new("right"));
    app.ui.acc = Collapsible::new("Section", Label::new("body"));
    app.ui.modal = Modal::new(Dialog::default());
    app.ui.modal.panel.confirm.label = "Confirm";
    let mut h = Host::new(app, 500, 400);
    h.set_stylesheet(&[fulgurite::style::Rule::new(
        fulgurite::style::Selector::Id("split"),
        fulgurite::style::Patch::new().width(fulgurite::style::Length::Fixed(300.0)).height(fulgurite::style::Length::Fixed(60.0)),
    )]);
    h.pump();
    h
}

fn key(h: &mut Host<App>, k: Key) -> bool {
    h.post(Event::Key { key: k, down: true });
    let handled = h.pump();
    h.post(Event::Key { key: k, down: false });
    h.pump();
    handled
}

fn tab_to(h: &mut Host<App>, wid: &str) {
    for _ in 0..8 {
        if h.input.focus == Some(index(wid)) {
            return;
        }
        key(h, Key::Tab);
    }
    panic!("Tab never reached #{wid}; focus is {:?}", h.input.focus);
}

#[test]
fn tab_reaches_a_split_pane_and_arrows_move_its_divider() {
    let mut h = host();
    tab_to(&mut h, "split");
    let before = h.app.ui.split.split();
    assert!(key(&mut h, Key::Right), "Right on the focused split pane was not handled");
    println!("split {before} -> {}", h.app.ui.split.split());
    assert!(h.app.ui.split.split() > before, "Right did not move the divider");
}

#[test]
fn tab_reaches_a_section_and_enter_toggles_it() {
    let mut h = host();
    tab_to(&mut h, "acc");
    let was = h.app.ui.acc.is_open();
    key(&mut h, Key::Enter);
    assert_ne!(h.app.ui.acc.is_open(), was, "Enter on the focused section did not toggle it");
}

#[test]
fn focus_moves_into_an_opened_modal_and_back_when_it_closes() {
    let mut h = host();
    tab_to(&mut h, "before");
    h.app.ui.modal.open();
    h.invalidate_all();
    h.pump(); // paints the veil: the overlay exists from here
    assert!(h.more_deferred(), "an overlay opened and the host asked for no frame to move focus");
    h.pump();
    println!("focus after open: {:?} (confirm is {})", h.input.focus, index("confirm"));
    assert_eq!(h.input.focus, Some(index("confirm")), "focus did not move into the dialog");

    h.app.ui.modal.close();
    h.invalidate_all();
    h.pump();
    h.pump();
    assert_eq!(h.input.focus, Some(index("before")), "focus did not come back from the closed dialog");
}

// ---- M57/B25: a range slider's two handles are two Tab stops ----------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
struct RangeUi {
    #[widget_id("range")]
    range: fulgurite_widgets::RangeSlider,
    #[widget_id("after")]
    after: Button<RangeApp>,
}

#[derive(DeriveApp, Default)]
struct RangeApp {
    #[tree]
    ui: RangeUi,
}

/// Tab reaches the low handle, Tab again moves to the high one, Right then
/// moves *that* handle, and a third Tab leaves. The `Key::Tab` arm that
/// was meant to do this was dead: the pass consumed every Tab first.
#[test]
fn tab_walks_a_range_sliders_two_handles_then_leaves() {
    let mut app = RangeApp::default();
    app.ui.range = fulgurite_widgets::RangeSlider::new(0.25, 0.75);
    app.ui.after.label = "After";
    let mut h: Host<RangeApp> = Host::new(app, 400, 200);
    h.set_stylesheet(&[fulgurite::style::Rule::new(
        fulgurite::style::Selector::Id("range"),
        fulgurite::style::Patch::new().width(fulgurite::style::Length::Fixed(300.0)),
    )]);
    h.pump();
    let t = <RangeUi as Widget>::SUB_TABLE;
    let range = fulgurite::style::index_of_wid(t, "range").unwrap() as u32;
    let after = fulgurite::style::index_of_wid(t, "after").unwrap() as u32;
    let tab = |h: &mut Host<RangeApp>| {
        h.post(Event::Key { key: Key::Tab, down: true });
        h.post(Event::Key { key: Key::Tab, down: false });
        h.pump();
    };
    let right = |h: &mut Host<RangeApp>| {
        h.post(Event::Key { key: Key::Right, down: true });
        h.post(Event::Key { key: Key::Right, down: false });
        h.pump();
    };
    tab(&mut h);
    assert_eq!(h.input.focus, Some(range), "setup: Tab did not reach the range slider");
    right(&mut h);
    let r = &h.app.ui.range;
    assert!(r.low() > 0.25 && r.high() == 0.75, "Right on arrival moved {:.2}..{:.2}; the low handle should", r.low(), r.high());
    tab(&mut h);
    assert_eq!(h.input.focus, Some(range), "the second Tab left the slider instead of moving to its high handle");
    right(&mut h);
    let r = &h.app.ui.range;
    println!("after Tab, Right, Tab, Right: {:.2}..{:.2}", r.low(), r.high());
    assert!(r.high() > 0.75, "Right after the second Tab did not move the high handle");
    tab(&mut h);
    assert_eq!(h.input.focus, Some(after), "the third Tab did not leave the slider");
}

/// And a collapsed range reopens to the left, which a pointer could never
/// do: the high handle took every press once the two met.
#[test]
fn a_collapsed_range_reopens_to_the_left() {
    let mut app = RangeApp::default();
    app.ui.range = fulgurite_widgets::RangeSlider::new(0.75, 0.75);
    let mut h: Host<RangeApp> = Host::new(app, 400, 200);
    h.set_stylesheet(&[fulgurite::style::Rule::new(
        fulgurite::style::Selector::Id("range"),
        fulgurite::style::Patch::new().width(fulgurite::style::Length::Fixed(300.0)),
    )]);
    h.pump();
    let i = fulgurite::style::index_of_wid(<RangeUi as Widget>::SUB_TABLE, "range").unwrap();
    let s = h.states[i];
    let (x, y) = (s.pos.x + s.size.w * 0.3, s.pos.y + s.size.h / 2.0);
    h.post(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
    h.post(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
    h.pump();
    let r = &h.app.ui.range;
    println!("collapsed at 0.75, pressed at 30%: {:.2}..{:.2}", r.low(), r.high());
    assert!(r.low() < 0.5 && r.high() == 0.75, "the low handle did not come left");
}

// ---- M91/T91.12: the same stops inside a modal ---------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
struct Stops {
    #[widget_id("mrange")]
    range: fulgurite_widgets::RangeSlider,
    #[widget_id("grid")]
    grid: fulgurite_widgets::PaneGrid<Label, Label, Label, Label>,
    #[widget_id("done")]
    done: Button<ModalApp>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
struct ModalUi {
    #[widget_id("outside")]
    outside: Button<ModalApp>,
    #[widget_id("dialog")]
    dialog: Modal<Stops>,
}

#[derive(DeriveApp, Default)]
struct ModalApp {
    #[tree]
    ui: ModalUi,
}

/// **Tab inside a modal reaches the focused widget first** — M91/T91.12,
/// R-core-event-7 (`docs/results-review-26ff183.md`).
///
/// The modal's Tab trap moved focus and returned, so M57/B25's offer —
/// the focused widget takes Tab first — never ran inside a modal: a range
/// slider's high handle and a pane grid's two horizontal dividers were
/// unreachable by keyboard there. [`tab_walks_a_range_sliders_two_handles_then_leaves`]
/// put the slider in the window and nothing put one in a modal. Here the
/// walk is the window's, inside a `Modal`: range low, range high, the
/// grid's three dividers, the button, and then the trap wraps — focus
/// never leaves the dialog.
#[test]
fn tab_inside_a_modal_walks_each_widgets_own_stops() {
    let mut app = ModalApp::default();
    app.ui.outside.label = "Outside";
    app.ui.dialog = Modal::new(Stops::default());
    app.ui.dialog.panel.range = fulgurite_widgets::RangeSlider::new(0.25, 0.75);
    app.ui.dialog.panel.done.label = "Done";
    let mut h: Host<ModalApp> = Host::new(app, 500, 500);
    use fulgurite::style::{Length, Patch, Rule, Selector};
    h.set_stylesheet(&[
        Rule::new(Selector::Id("mrange"), Patch::new().width(Length::Fixed(300.0))),
        Rule::new(Selector::Id("grid"), Patch::new().width(Length::Fixed(300.0)).height(Length::Fixed(160.0))),
    ]);
    h.pump();
    let t = <ModalUi as Widget>::SUB_TABLE;
    let at = |w: &str| fulgurite::style::index_of_wid(t, w).unwrap() as u32;
    let (range, grid, done) = (at("mrange"), at("grid"), at("done"));
    h.app.ui.dialog.open();
    h.invalidate_all();
    h.pump();
    h.pump();
    assert_eq!(h.open_overlays(), 1, "setup: the modal is not an open overlay");
    let tab = |h: &mut Host<ModalApp>| {
        h.post(Event::Key { key: Key::Tab, down: true });
        h.post(Event::Key { key: Key::Tab, down: false });
        h.pump();
        h.input.focus
    };
    let key1 = |h: &mut Host<ModalApp>, k: Key| {
        h.post(Event::Key { key: k, down: true });
        h.post(Event::Key { key: k, down: false });
        h.pump();
    };
    // Opening focused the dialog's first focusable: the range's low handle.
    println!("setup: focus on open {:?}, range {range}", h.input.focus);
    assert_eq!(h.input.focus, Some(range), "setup: opening the modal did not focus the range slider");

    let f = tab(&mut h);
    key1(&mut h, Key::Right);
    let r = &h.app.ui.dialog.panel.range;
    println!("Tab, Right in the modal: focus {f:?} (want {range}), range {:.2}..{:.2} (want high > 0.75)", r.low(), r.high());
    assert_eq!(f, Some(range), "the second Tab left the range slider inside a modal");
    assert!(r.high() > 0.75 && r.low() == 0.25, "Right after Tab did not move the high handle inside a modal");

    assert_eq!(tab(&mut h), Some(grid), "setup: the third Tab did not reach the pane grid");
    let before = h.app.ui.dialog.panel.grid.horizontal(1);
    let f1 = tab(&mut h);
    let f2 = tab(&mut h);
    key1(&mut h, Key::Down);
    let after = h.app.ui.dialog.panel.grid.horizontal(1);
    println!("pane grid: Tab, Tab -> {f1:?}, {f2:?} (want {grid} twice); right column's divider {before:.2} -> {after:.2}");
    assert_eq!((f1, f2), (Some(grid), Some(grid)), "Tab left the pane grid before its third divider inside a modal");
    assert!(after > before, "Down after two Tabs did not move the right column's divider inside a modal");

    assert_eq!(tab(&mut h), Some(done), "Tab past the grid's last divider did not reach the button");
    let wrapped = tab(&mut h);
    println!("Tab past the last stop: {wrapped:?} (want {range}: the trap wraps inside the dialog)");
    assert_eq!(wrapped, Some(range), "Tab escaped the modal");
}
