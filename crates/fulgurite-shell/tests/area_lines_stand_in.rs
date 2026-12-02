//! **A `TextArea`'s Up and Down move a line under the block stand-in** —
//! M95/T95.5 (R-i-close-5).
//!
//! `BlockMetrics::shape` reports no clusters, but a layout still sets the
//! area's `shaped_key`, so `move_line` read clusters that were not there,
//! found none at the caret, and answered "did not move" instead of
//! falling back to `move_line_logical`, the text's own lines. Every
//! window built without fonts, and every headless `Host` pumped without a
//! face, had a text area whose Up and Down did nothing.
//!
//! Driven through a headless `Host` with no face (`pump`, the stand-in).
//! The other direction is the shaped case: under the pinned face Down
//! still moves by the shaped line (`own_keys_in_scroll.rs` holds the
//! paging; here one Up and one Down are asserted).

use fulgurite::event::Key;
use fulgurite::{App as DeriveApp, Event, StaticTree};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("area")]
    area: TextArea<String>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn key(h: &mut Host<App>, k: Key, face: &mut Option<&mut dyn fulgurite::TextMeasure>) {
    h.post(Event::Key { key: k, down: true });
    h.post(Event::Key { key: k, down: false });
    match face {
        Some(m) => h.pump_with(&mut **m),
        None => h.pump(),
    };
}

/// A focused area over "line 0\nline 1\nline 2", caret at its end (20); the caret
/// after each key in `keys`.
fn carets(keys: &[Key], mut face: Option<&mut dyn fulgurite::TextMeasure>) -> Vec<usize> {
    let mut app = App::default();
    app.ui.area = TextArea::new("line 0\nline 1\nline 2");
    let mut h: Host<App> = Host::new(app, 300, 200);
    match &mut face {
        Some(m) => h.pump_with(&mut **m),
        None => h.pump(),
    };
    key(&mut h, Key::Tab, &mut face);
    assert_eq!(h.input.focus, Some(1), "setup: Tab did not focus the area");
    assert_eq!(h.app.ui.area.caret(), 20, "setup: the caret is not at the end");
    keys.iter()
        .map(|&k| {
            key(&mut h, k, &mut face);
            h.app.ui.area.caret()
        })
        .collect()
}

#[test]
fn up_and_down_move_a_line_under_the_stand_in() {
    let got = carets(&[Key::Up, Key::Up, Key::Down, Key::Down], None);
    println!("stand-in: Up, Up, Down, Down from 20 -> carets {got:?}");
    assert_eq!(got, vec![13, 6, 13, 20], "Up and Down did not move by the text's lines");
}

#[cfg(feature = "fonts")]
#[test]
fn up_and_down_still_move_a_shaped_line() {
    #[path = "fonts/pinned.rs"]
    mod pinned;
    let font = fulgurite_shell::text::FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    let mut m = fulgurite_shell::text::FontMetrics::new(font);
    let got = carets(&[Key::Up, Key::Down], Some(&mut m));
    println!("pinned face: Up, Down from 20 -> carets {got:?}");
    assert_eq!(got, vec![13, 20]);
}
