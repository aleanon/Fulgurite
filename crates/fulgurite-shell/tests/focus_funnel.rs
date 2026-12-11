//! **Every focus move tells the node focus left** — M94/T94.1
//! (`docs/plan-review-fixes-282f4ac4.md`), closing R-h-frame-1, and
//! R-h-gates-4 below (`docs/results-review-282f4ac4.md`).
//!
//! Focus moves along four paths: dispatch (`pass::dispatch_overlaid_into`),
//! the driver's `settle_overlay_focus`, and `pass::settle_overlays` called
//! by the driver at the head of a pump and after paint (step 15). The last
//! two moved focus and published it, and told nobody: a non-passive
//! `Popup` opened from code or the keyboard took focus at step 15, and the
//! next pump's `settle_overlay_focus` found focus already inside it and
//! returned. A composing `TextInput` was never sent
//! `Event::Focus { gained: false }`, so its preedit stayed provisional and
//! the next composition replaced text the user had seen. A `Modal` takes
//! focus through `settle_overlay_focus`, which told the field, so the two
//! overlay kinds disagreed.
//!
//! Through a `Host` under `Boundaries`, so the overlay list is the one
//! paint produced, as in a window.

use fulgurite::event::Composition;
use fulgurite::invalidate::Boundaries;
use fulgurite::prelude::*;
use fulgurite::retain::Incremental;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{Event, Key};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::{Modal, Popup};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct PopPanel {
    #[widget_id("pop-ok")]
    ok: Button<App>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct ModPanel {
    #[widget_id("mod-ok")]
    ok: Button<App>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("field")]
    field: TextInput,
    #[widget_id("other")]
    other: Button<App>,
    #[widget_id("popup")]
    popup: Popup<PopPanel>,
    #[widget_id("modal")]
    modal: Modal<ModPanel>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

type H = Host<App, Incremental, Boundaries<256>>;

fn host() -> H {
    let mut a = App::default();
    a.ui.other.label = "other";
    a.ui.popup.content.ok.label = "ok";
    a.ui.modal.panel.ok.label = "ok";
    let mut h: H = Host::new(a, 320, 320);
    h.set_stylesheet(&[Rule::new(
        Selector::Kind("button"),
        Patch::new().width(Length::Fixed(80.0)).height(Length::Fixed(28.0)),
    )]);
    h.pump();
    h.pump();
    h
}

fn idx(wid: &str) -> u32 {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid) as u32
}

/// Focus the field and compose "ka", left provisional.
fn compose(h: &mut H) {
    h.input.focus = Some(idx("field"));
    h.post(Event::Modifiers(fulgurite::Mods::NONE));
    h.pump();
    assert!(h.compose(Composition::Preedit("ka", None)), "setup: preedit not taken");
    h.pump();
    assert!(h.app.ui.field.preedit().is_some(), "setup: no preedit");
}

/// Which overlay the application opens from code.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Popup,
    Modal,
}

fn open(h: &mut H, kind: Kind) {
    match kind {
        Kind::Popup => h.app.ui.popup.open = true,
        Kind::Modal => {
            h.app.ui.modal.open();
        }
    }
    h.invalidate_all();
}

fn inside(kind: Kind) -> u32 {
    match kind {
        Kind::Popup => idx("pop-ok"),
        Kind::Modal => idx("mod-ok"),
    }
}

/// The control: Tab away from a composing field commits the preedit
/// (M91/D1), through dispatch's `tell_focus`.
#[test]
fn tab_away_from_a_composing_field_commits_its_preedit() {
    let mut h = host();
    compose(&mut h);
    h.post(Event::Key { key: Key::Tab, down: true });
    h.pump();
    println!("tab: focus {:?}, value {:?}, preedit {:?}", h.input.focus, h.app.ui.field.as_str(), h.app.ui.field.preedit());
    assert_ne!(h.input.focus, Some(idx("field")), "setup: Tab did not move focus");
    assert!(h.app.ui.field.preedit().is_none(), "Tab left the preedit provisional");
    assert_eq!(h.app.ui.field.as_str(), "ka");
}

/// An overlay opened from code takes focus from a composing field, and
/// the field is told: its preedit is committed. Both overlay kinds, so
/// the two paths focus takes into an overlay are held to one rule.
fn opening_commits_the_preedit(kind: Kind) {
    let mut h = host();
    compose(&mut h);
    open(&mut h, kind);
    for k in 0..4 {
        h.pump();
        println!(
            "{kind:?} pump {k}: focus {:?} preedit {:?} overlays {}",
            h.input.focus,
            h.app.ui.field.preedit(),
            h.open_overlays()
        );
    }
    assert_eq!(h.input.focus, Some(inside(kind)), "setup: focus did not move into the {kind:?}");
    assert!(
        h.app.ui.field.preedit().is_none(),
        "{kind:?}: focus left a composing field and the field was never told: preedit {:?} still provisional",
        h.app.ui.field.preedit()
    );
    assert_eq!(h.app.ui.field.as_str(), "ka", "the committed text is what was composed");
}

#[test]
fn a_popup_opened_from_code_commits_the_preedit() {
    opening_commits_the_preedit(Kind::Popup);
}

#[test]
fn a_modal_opened_from_code_commits_the_preedit() {
    opening_commits_the_preedit(Kind::Modal);
}

/// The user-visible result of the defect: after the popup closes and
/// focus returns, the next composition must not replace what was shown.
#[test]
fn text_seen_before_a_popup_survives_the_next_composition() {
    let mut h = host();
    compose(&mut h);
    open(&mut h, Kind::Popup);
    for _ in 0..3 {
        h.pump();
    }
    assert_eq!(h.input.focus, Some(idx("pop-ok")), "setup: the popup did not take focus");
    h.post(Event::Key { key: Key::Escape, down: true });
    for _ in 0..3 {
        h.pump();
    }
    assert_eq!(h.input.focus, Some(idx("field")), "setup: focus did not return to the field");
    assert!(h.compose(Composition::Preedit("x", None)));
    assert!(h.compose(Composition::Commit("x")));
    h.pump();
    println!("after the next composition: value {:?}", h.app.ui.field.as_str());
    assert_eq!(h.app.ui.field.as_str(), "kax", "the text seen before the popup was replaced by the next composition");
}

// ---------------------------------------------------------------------
// **R-h-gates-4: the old holder of a focus dispatch moved is marked.**
// `Driver::mark_pointer_focus` marks the node focus left and the node it
// reached, and deleting the first mark left every test and oracle green
// (`docs/results-review-282f4ac4.md`). Paint reads the focus bit live on
// every frame that is not skipped, so a mark is needed only for what
// *layout* reads from focus, in a node that does not consume the
// `Event::Focus { gained: false }` it is sent. A `NumberInput` is that
// node: it commits typed text on blur from its layout, reading the focus
// bit (`field.rs`), and its `TextInput` declines the blur event so a
// composite above it still hears it. With the old-focus mark gone, Tab
// off it under `Boundaries` lays out only the node focus reached, and
// the typed text is never committed.
// ---------------------------------------------------------------------

/// The field in a container of its own, so the path layout walks to the
/// node focus reaches does not pass through it: a sibling on that path
/// is laid out whatever is marked.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct NumBox {
    #[widget_id("num")]
    num: fulgurite_widgets::NumberInput,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct NextBox {
    #[widget_id("next")]
    next: fulgurite_widgets::Slider,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct NumUi {
    a: NumBox,
    b: NextBox,
}

#[derive(DeriveApp, Default)]
struct NumApp {
    #[tree]
    ui: NumUi,
}

/// Focus the number field, type over its text, Tab off it: the committed
/// value, the text shown, and whether Tab landed on the slider.
fn tab_off_a_typed_number<I: fulgurite::invalidate::Invalidation + Default>() -> (f32, String, bool) {
    let mut a = NumApp::default();
    a.ui.a.num = fulgurite_widgets::NumberInput::new(1.0, 0.0, 100.0, 1.0);
    let mut h: Host<NumApp, Incremental, I> = Host::new(a, 240, 120);
    h.pump();
    let table = <NumUi as Widget>::SUB_TABLE;
    let num = fulgurite::style::index_of_wid(table, "num").unwrap() as u32;
    let next = fulgurite::style::index_of_wid(table, "next").unwrap() as u32;
    h.post(Event::Key { key: Key::Tab, down: true });
    h.pump();
    assert_eq!(h.input.focus, Some(num), "setup: Tab did not reach the number field");
    h.app.ui.a.num.select_all();
    h.post(Event::Text { ch: '4' });
    h.post(Event::Text { ch: '2' });
    h.pump();
    assert_eq!(h.app.ui.a.num.as_str(), "42", "setup: the digits were not typed");
    assert_eq!(h.app.ui.a.num.value(), 1.0, "setup: typing committed before the blur");
    h.post(Event::Key { key: Key::Tab, down: true });
    h.pump();
    h.pump();
    (h.app.ui.a.num.value(), h.app.ui.a.num.as_str().to_string(), h.input.focus == Some(next))
}

#[test]
fn tab_off_a_number_field_commits_it_under_boundaries() {
    let everything = tab_off_a_typed_number::<fulgurite::invalidate::Everything>();
    let boundaries = tab_off_a_typed_number::<Boundaries<256>>();
    println!("after Tab off: Everything {everything:?}, Boundaries {boundaries:?}");
    assert!(everything.2 && boundaries.2, "setup: Tab did not reach the slider");
    assert_eq!(everything.0, 42.0, "setup: the blur did not commit even under Everything");
    assert_eq!(
        boundaries, everything,
        "under Boundaries the field focus left was not laid out, so its blur never committed: (value, text, landed)"
    );
}

/// The same rule on the driver's own path (T94.1's funnel): a `Popup`
/// opened from code takes focus from the number field after paint, and
/// the funnel's mark of the node focus left is what lays the field out
/// and commits it.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct NumPanel {
    #[widget_id("num-ok")]
    ok: Button<NumPopApp>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct NumPopUi {
    a: NumBox,
    #[widget_id("num-popup")]
    popup: Popup<NumPanel>,
}

#[derive(DeriveApp, Default)]
struct NumPopApp {
    #[tree]
    ui: NumPopUi,
}

fn popup_over_a_typed_number<I: fulgurite::invalidate::Invalidation + Default>() -> (f32, String, bool) {
    let mut a = NumPopApp::default();
    a.ui.a.num = fulgurite_widgets::NumberInput::new(1.0, 0.0, 100.0, 1.0);
    a.ui.popup.content.ok.label = "ok";
    let mut h: Host<NumPopApp, Incremental, I> = Host::new(a, 240, 160);
    h.pump();
    let table = <NumPopUi as Widget>::SUB_TABLE;
    let num = fulgurite::style::index_of_wid(table, "num").unwrap() as u32;
    let ok = fulgurite::style::index_of_wid(table, "num-ok").unwrap() as u32;
    h.post(Event::Key { key: Key::Tab, down: true });
    h.pump();
    assert_eq!(h.input.focus, Some(num), "setup: Tab did not reach the number field");
    h.app.ui.a.num.select_all();
    h.post(Event::Text { ch: '4' });
    h.post(Event::Text { ch: '2' });
    h.pump();
    assert_eq!(h.app.ui.a.num.as_str(), "42", "setup: the digits were not typed");
    // Opened from code; only the popup is marked, as a handler of a
    // split application would mark it.
    h.app.ui.popup.open = true;
    assert!(h.invalidate("num-popup"), "setup: the popup was not marked");
    for _ in 0..4 {
        h.pump();
    }
    (h.app.ui.a.num.value(), h.app.ui.a.num.as_str().to_string(), h.input.focus == Some(ok))
}

#[test]
fn a_popup_taking_focus_from_a_number_field_commits_it_under_boundaries() {
    let everything = popup_over_a_typed_number::<fulgurite::invalidate::Everything>();
    let boundaries = popup_over_a_typed_number::<Boundaries<256>>();
    println!("after the popup took focus: Everything {everything:?}, Boundaries {boundaries:?}");
    assert!(everything.2 && boundaries.2, "setup: the popup did not take focus");
    assert_eq!(everything.0, 42.0, "setup: the blur did not commit even under Everything");
    assert_eq!(boundaries, everything, "the funnel did not lay out the field focus left: (value, text, landed)");
}
