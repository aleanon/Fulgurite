//! **A control on an open overlay gets the same dispatch as one off it** —
//! `docs/results-review-26ff183.md` R-core-pass-1 / R-core-event-1.
//!
//! `pass::overlaid` offered an overlay hit to its node directly, and
//! returned as soon as the node consumed it, without reaching
//! `dispatch_at`. That skipped all the pointer bookkeeping `dispatch_at`
//! does:
//! - a press inside a `Modal` did not move focus;
//! - a press did not set capture;
//! - a move was not re-asked as `Event::Hover`.
//!
//! So a `Slider` on a panel read a plain, unpressed move as a drag, and a
//! `TextInput` clicked on a panel was never focused.
//!
//! Through a `Host` under its default strategy, so the overlay list is the
//! one paint produced, as in a window.

use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, PointerButton, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::{Modal, Slider, TextInput};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Panel {
    #[widget_id("a")]
    a: TextInput,
    #[widget_id("b")]
    b: TextInput,
    #[widget_id("level")]
    level: Slider,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("modal")]
    modal: Modal<Panel>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn host() -> Host<App> {
    let mut app = App::default();
    app.ui.modal = Modal::new(Panel::default());
    app.ui.modal.panel.level = Slider::new(0.5);
    app.ui.modal.open();
    let mut h = Host::new(app, 400, 300);
    h.set_stylesheet(&[
        Rule::new(Selector::Kind("textinput"), Patch::new().width(Length::Fixed(200.0)).height(Length::Fixed(28.0))),
        Rule::new(Selector::Kind("slider"), Patch::new().width(Length::Fixed(200.0)).height(Length::Fixed(24.0))),
    ]);
    h.pump();
    h.pump();
    h
}

fn idx(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid)
}

fn centre(h: &Host<App>, i: usize) -> (f32, f32) {
    let s = h.states[i];
    assert!(s.size.w > 0.0 && s.size.h > 0.0, "setup: node {i} has no area: {:?}", (s.pos, s.size));
    (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
}

fn click(h: &mut Host<App>, (x, y): (f32, f32)) {
    h.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 });
    h.post(Event::PointerUp { x, y, button: PointerButton::Left });
    h.pump();
}

#[test]
fn clicking_a_field_on_a_modal_focuses_it_and_typing_lands_there() {
    let mut h = host();
    let (a, b) = (idx("a"), idx("b"));

    let p = centre(&h, a);
    click(&mut h, p);
    println!("after clicking a (node {a}): focus {:?}", h.input.focus);
    assert_eq!(h.input.focus, Some(a as u32), "a press on a field inside an open modal did not focus it");

    let p = centre(&h, b);
    click(&mut h, p);
    println!("after clicking b (node {b}): focus {:?}", h.input.focus);
    assert_eq!(h.input.focus, Some(b as u32), "a press on the second field did not move focus to it");

    h.post(Event::Text { ch: 'x' });
    h.pump();
    let (ta, tb) = (h.app.ui.modal.panel.a.as_str(), h.app.ui.modal.panel.b.as_str());
    println!("typed 'x': a = {ta:?}, b = {tb:?}");
    assert_eq!(tb, "x", "the keystroke did not reach the field that was clicked");
    assert_eq!(ta, "", "the keystroke reached a field nobody clicked");
}

#[test]
fn an_unpressed_move_across_a_slider_on_a_modal_does_not_move_it() {
    let mut h = host();
    let l = idx("level");
    let (cx, cy) = centre(&h, l);
    let s = h.states[l];
    let before = h.app.ui.modal.panel.level.value();
    // From near the left end to near the right end, with no button held.
    for k in 1..=9 {
        let x = s.pos.x + s.size.w * k as f32 / 10.0;
        h.post(Event::PointerMove { x, y: cy });
        h.pump();
    }
    let after = h.app.ui.modal.panel.level.value();
    println!("slider at ({cx}, {cy}), hovered across: value {before} -> {after}, hovered {:?}", h.input.hovered);
    assert_eq!(after, before, "a move nobody pressed changed the slider's value");
    assert_eq!(h.input.hovered, Some(l as u32), "hover tracking did not run for a move over an overlay");

    // And the same slider still follows a real drag, so the assertion
    // above is not passing because the slider ignores the pointer.
    h.post(Event::PointerDown { x: s.pos.x + s.size.w * 0.2, y: cy, button: PointerButton::Left, clicks: 1 });
    h.post(Event::PointerMove { x: s.pos.x + s.size.w * 0.8, y: cy });
    h.post(Event::PointerUp { x: s.pos.x + s.size.w * 0.8, y: cy, button: PointerButton::Left });
    h.pump();
    let dragged = h.app.ui.modal.panel.level.value();
    println!("dragged 0.2 -> 0.8 of the track: value {dragged}");
    assert!(dragged > 0.7, "the slider did not follow a pressed drag ({dragged})");
}
