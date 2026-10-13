//! **Enter at the end of a `TextArea` puts the caret on the new line** —
//! `docs/results-review-26ff183.md` R-shell-text-1.
//!
//! Under `Shaping::Basic`, the default, `FontStack::shape_into` reported
//! the insertion point after a trailing `\n` on the newline's own line. Its
//! x was the newline glyph's position plus that glyph's advance. fontdue
//! only opens a line when a later character arrives, so after Enter at the
//! end of "ab" the caret stayed on line 0, to the right of "b". The area
//! did not grow until something was typed.
//!
//! Through a `Host` with the pinned face, as a window measures. The
//! quantities are printed beside their bounds:
//! - the caret's line;
//! - the reported caret rect's left edge against the box's padded left
//!   edge;
//! - the area's height before and after Enter, sized to its content
//!   (`Shrink`), because a `TextArea`'s seeded height is a fixed 96 px
//!   that no amount of text moves.
#![cfg(feature = "truetype")]

use fulgurite::event::Key;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Color, Event, StaticTree};
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[path = "fonts/pinned.rs"]
mod pinned;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("area")]
    area: TextArea<String>,
}

#[derive(DeriveApp, Default)]
struct Page {
    #[tree]
    ui: Ui,
}

fn key(h: &mut Host<Page>, m: &mut FontMetrics, k: Key) {
    h.post(Event::Key { key: k, down: true });
    h.post(Event::Key { key: k, down: false });
    h.pump_with(m);
}

#[test]
fn enter_at_the_end_moves_the_caret_to_a_new_line() {
    let font = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    let mut app = Page::default();
    app.ui.area = TextArea::new("ab");
    let mut h: Host<Page> = Host::new(app, 240, 200);
    h.set_stylesheet(&[Rule::new(
        Selector::Id("area"),
        Patch::new().font_size(16.0).color(Color(0, 0, 0, 255)).width(Length::FILL).height(Length::Shrink),
    )]);
    let mut m = FontMetrics::new(font);
    h.pump_with(&mut m);

    let i = fulgurite::style::index_of_wid(<Ui as fulgurite::Widget>::SUB_TABLE, "area").expect("#area");
    let s = h.states[i];
    h.click(s.pos.x + s.size.w - 4.0, s.pos.y + s.size.h / 2.0);
    h.pump_with(&mut m);
    key(&mut h, &mut m, Key::End);
    assert_eq!(h.input.focus.map(|f| f as usize), Some(i), "setup: the press did not focus the area");
    assert_eq!(h.app.ui.area.caret(), 2, "setup: the caret is not at the end of \"ab\"");
    let before_h = h.states[i].size.h;
    let line0 = h.caret_rect().expect("setup: no caret rect with the area focused");

    key(&mut h, &mut m, Key::Enter);
    h.pump_with(&mut m);
    let text = h.app.ui.area.as_str().to_owned();
    assert_eq!(text, "ab\n", "setup: Enter did not insert a newline");

    let s = h.states[i];
    let line = h.app.ui.area.caret_line();
    let r = h.caret_rect().expect("no caret rect after Enter");
    let left = s.pos.x + s.pad.0;
    println!(
        "after Enter in \"ab\": caret line {line} (want 1); caret x {:.1} against the padded left {left:.1} (bound 1.0); \
         caret top {:.1} against line 0's {:.1}; area height {before_h} -> {}",
        r[0], r[1], line0[1], s.size.h
    );
    assert_eq!(line, 1, "the caret after a trailing newline is not on the new line");
    assert!((r[0] - left).abs() <= 1.0, "the caret after a trailing newline is not at the line's start: x {} vs {left}", r[0]);
    assert!(r[1] > line0[1] + 1.0, "the caret rect did not move down a line: top {} vs {}", r[1], line0[1]);
    assert!(s.size.h > before_h, "the area did not grow by a line for the new empty one: {before_h} -> {}", s.size.h);
}
