//! **A `SearchField`'s × clears where it is drawn** — M95/T95.5
//! (R-i-text-3).
//!
//! `on_x` hard-coded 12 px of right padding while `paint` drew the × from
//! the resolved padding, so under a stylesheet's `padding-right: 40` a
//! press on the drawn × focused the field and left the query. Its twin,
//! `Toast`'s ×, already kept its resolved padding from layout and holds.
//!
//! Driven through a real `Host`, pressing where `paint` draws the ×:
//! `right - pad.r - CLEAR_W / 2`, with `CLEAR_W` 20.

use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, StaticTree};
use fulgurite_shell::Host;
use fulgurite_widgets::SearchField;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("sf")]
    sf: SearchField,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

/// Press at `dx` from the drawn ×'s centre, under `padding-right: pr`;
/// the text after and where the × was drawn.
fn press_near_x(pr: f32, dx: f32) -> (String, f32) {
    let mut app = App::default();
    app.ui.sf = SearchField::new("query");
    let mut h: Host<App> = Host::new(app, 300, 60);
    h.set_stylesheet(&[Rule::new(
        Selector::Id("sf"),
        Patch::new().width(Length::Fixed(260.0)).padding_right(pr),
    )]);
    h.pump();
    let s = h.states[1];
    assert_eq!(s.pad.2, pr, "setup: the rule did not set the padding");
    let right = s.pos.x + s.size.w;
    let cx = right - s.pad.2 - 10.0;
    let cy = s.pos.y + s.size.h / 2.0;
    h.post(Event::down(cx + dx, cy));
    h.post(Event::up(cx + dx, cy));
    h.pump();
    (h.app.ui.sf.as_str().to_owned(), cx)
}

#[test]
fn a_press_on_the_drawn_x_clears_under_any_padding() {
    let mut bad = Vec::new();
    for pr in [12.0f32, 4.0, 40.0] {
        let (text, cx) = press_near_x(pr, 0.0);
        println!("padding-right {pr}: x drawn at {cx}, press there -> {text:?}");
        if !text.is_empty() {
            bad.push(format!("padding-right {pr}: press on the × at {cx} left {text:?}"));
        }
    }
    assert!(bad.is_empty(), "the × did not clear: {bad:?}");
}

/// The other direction: a press on the text, 15 px left of the ×'s centre (5 px left of its column), does
/// not clear, under the same paddings.
#[test]
fn a_press_left_of_the_x_does_not_clear() {
    for pr in [12.0f32, 4.0, 40.0] {
        let (text, cx) = press_near_x(pr, -15.0);
        println!("padding-right {pr}: press 15 px left of the × at {cx} -> {text:?}");
        assert_eq!(text, "query", "padding-right {pr}: a press on the text cleared it");
    }
}
