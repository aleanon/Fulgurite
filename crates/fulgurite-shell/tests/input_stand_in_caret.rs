//! **A `TextInput`'s caret under the block stand-in is at its column** —
//! M95/T95.19 (R-i-close-10, R-i-close-9's sibling).
//!
//! With no face the field has no clusters, and `x_of` answered 0 for the
//! start and the run's width for any other offset: a caret moved left from
//! the end was painted, and reported to an input method, at the end.
//!
//! A no-face `Host`, "abc", focused (the caret at the end, 3), then Left:
//! the caret's rect must move left by one column of the stand-in's
//! advance, half the font size.

use fulgurite::event::Key;
use fulgurite::widget::Node;
use fulgurite::{App as DeriveApp, Event, StaticTree};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("field")]
    field: TextInput<String>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn key(h: &mut Host<App>, k: Key) {
    h.post(Event::Key { key: k, down: true });
    h.post(Event::Key { key: k, down: false });
    h.pump();
}

#[test]
fn the_caret_is_at_its_column_under_the_stand_in() {
    let mut app = App::default();
    app.ui.field = TextInput::new("abc");
    let mut h: Host<App> = Host::new(app, 300, 200);
    h.pump();
    key(&mut h, Key::Tab);
    assert_eq!(h.input.focus, Some(1), "setup: Tab did not focus the field");
    key(&mut h, Key::End);
    let end = (h.app.ui.field.caret(), h.app.ui.field.caret_rect(&h.states, 1).expect("a caret rect"));
    key(&mut h, Key::Left);
    let left = (h.app.ui.field.caret(), h.app.ui.field.caret_rect(&h.states, 1).expect("a caret rect"));
    let advance = h.states[1].font_size * 0.5;
    let moved = end.1[0] - left.1[0];
    println!("stand-in: End -> caret {} x {}; Left -> caret {} x {}; moved {moved} px (want one advance, {advance})", end.0, end.1[0], left.0, left.1[0]);
    assert_eq!((end.0, left.0), (3, 2), "setup: End and Left did not move the caret");
    assert!((moved - advance).abs() < 0.5, "the caret stayed at the run's end: moved {moved} px, a column is {advance}");
}
