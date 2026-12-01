//! **Every focus move tells the node focus left** — M94/T94.1
//! (`docs/plan-review-fixes-282f4ac4.md`), closing R-h-frame-1
//! (`docs/results-review-282f4ac4.md`).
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
    assert!(h.compose(Composition::Preedit("ka")), "setup: preedit not taken");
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
    assert!(h.compose(Composition::Preedit("x")));
    assert!(h.compose(Composition::Commit("x")));
    h.pump();
    println!("after the next composition: value {:?}", h.app.ui.field.as_str());
    assert_eq!(h.app.ui.field.as_str(), "kax", "the text seen before the popup was replaced by the next composition");
}
