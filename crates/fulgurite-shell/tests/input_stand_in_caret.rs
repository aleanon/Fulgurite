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

/// **Every offset of multi-byte text at its column, the end included** —
/// M98/T98.31 (R-m-widgets-text-5). `x_of` answered the end with the run's
/// width, which the stand-in measures a *byte* at a time, so after `"é"`
/// (two bytes) the end caret sat one column right of the last character
/// drawn per character; every other offset already counted characters.
///
/// A no-face `Host`, Home, then Right to the end: at each offset the
/// caret's x from Home's is its character column times the advance, half
/// the font size. Prints every reading beside its column.
#[test]
fn every_offset_of_multibyte_text_is_at_its_column() {
    let text = "aé€ßb\u{1F600}";
    let mut app = App::default();
    app.ui.field = TextInput::new(text);
    let mut h: Host<App> = Host::new(app, 300, 200);
    h.pump();
    key(&mut h, Key::Tab);
    assert_eq!(h.input.focus, Some(1), "setup: Tab did not focus the field");
    key(&mut h, Key::Home);
    assert_eq!(h.app.ui.field.caret(), 0, "setup: Home did not move the caret to 0");
    let x0 = h.app.ui.field.caret_rect(&h.states, 1).expect("a caret rect")[0];
    let advance = h.states[1].font_size * 0.5;
    let chars = text.chars().count();
    let mut wrong = Vec::new();
    for col in 1..=chars {
        key(&mut h, Key::Right);
        let at = h.app.ui.field.caret();
        let x = h.app.ui.field.caret_rect(&h.states, 1).expect("a caret rect")[0] - x0;
        let want = col as f32 * advance;
        println!("  column {col} (byte {at} of {}): x {x} want {want}", text.len());
        assert_eq!(at, text.char_indices().nth(col).map_or(text.len(), |(b, _)| b), "setup: Right did not walk one character");
        if (x - want).abs() > 0.5 {
            wrong.push(format!("column {col} (byte {at}): x {x}, want {want}"));
        }
    }
    // The inverse, `offset_at`: a press just right of the last character
    // drawn lands at the end, not on the character before it.
    let s = h.states[1];
    let (px, py) = (x0 + chars as f32 * advance + 1.0, s.pos.y + s.size.h / 2.0);
    key(&mut h, Key::Home);
    h.post(Event::PointerDown { x: px, y: py, button: fulgurite::PointerButton::Left, clicks: 1 });
    h.post(Event::PointerUp { x: px, y: py, button: fulgurite::PointerButton::Left });
    h.pump();
    let pressed = h.app.ui.field.caret();
    println!("  press at x {px} (one px past column {chars}) -> caret {pressed} (want {})", text.len());
    if pressed != text.len() {
        wrong.push(format!("a press past the last character landed at byte {pressed}, want {}", text.len()));
    }
    assert!(wrong.is_empty(), "carets off their column: {wrong:#?}");
}
