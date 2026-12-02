//! **The wheel scrolls a `TextArea`** — M94/T94.20, R-h-text-5
//! (`docs/results-review-282f4ac4.md`).
//!
//! `TextArea::on_event` had no `Event::Scroll` arm, and its scroll was
//! written only by `layout`, to bring the caret into view. A default area
//! is 96 px tall, so a longer document could not be scrolled by a wheel or
//! a touchpad at all: the wheel went unhandled to the ancestor. M27/T27.4
//! closed the same gap for `Repeat`.
//!
//! A forty-line document opens with its caret at the end, so its view is
//! at the bottom. A wheel up must scroll it (the first line painted moves
//! up the document); a wheel down at the bottom has nowhere to go and must
//! decline, so the gesture chains to what is behind; and a key typed after
//! the wheel brings the caret, and the view, back.
//!
//! Shaped with the pinned face: the host's stand-in measurer reports no
//! clusters, so it puts no caret on a line and never scrolls at all.
#![cfg(feature = "fonts")]

use fulgurite::display::{Cmd, DisplayList};
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::TextArea;

#[path = "fonts/pinned.rs"]
mod pinned;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_id("area")]
    area: TextArea<String>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

/// The first line the area painted: the lowest "line k" drawn, one run
/// per visible line (`TextArea::paint_lines`).
fn first_line(list: &DisplayList) -> Option<u32> {
    list.cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Text { text, .. } => list.str_of(*text).trim().strip_prefix("line ")?.parse().ok(),
            _ => None,
        })
        .min()
}

#[test]
fn a_wheel_over_a_long_text_area_scrolls_it() {
    let mut app = App::default();
    let doc: String = (0..40).map(|k| format!("line {k}\n")).collect();
    app.ui.area = TextArea::new(&doc);
    let font = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    let mut m = FontMetrics::new(font);
    let mut h: Host<App> = Host::new(app, 400, 300);
    h.pump_with(&mut m);
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "area").unwrap();
    let s = h.states[i];
    let (x, y) = (s.pos.x + 20.0, s.pos.y + 20.0);
    let before = first_line(&h.list);
    println!("area box {:?} {:?}; first line painted {before:?}", s.pos, s.size);
    assert!(before.is_some_and(|k| k > 0), "setup: the view is not scrolled to the caret at the end: {before:?}");

    // Down, to the bottom: then nowhere to go. The caret's line is not
    // quite the document's foot (the shaped height keeps the face's
    // descent below the last line), so the first wheel may take a few px.
    let mut downs = Vec::new();
    for _ in 0..8 {
        h.post(Event::Scroll { x, y, dx: fulgurite::Pan::ZERO, dy: -60.0 });
        let took = h.pump_with(&mut m);
        downs.push(took);
        if !took {
            break;
        }
    }
    // Up: three lines' worth and more.
    h.post(Event::Scroll { x, y, dx: fulgurite::Pan::ZERO, dy: 60.0 });
    let up = h.pump_with(&mut m);
    let after = first_line(&h.list);
    println!("wheel down to the bottom handled: {downs:?}; wheel up handled: {up}; first line painted {after:?}");
    assert!(up, "a wheel over a TextArea whose text overflows its box did nothing");
    assert!(after < before, "the wheel was taken and the view did not move: {before:?} -> {after:?}");
    assert_eq!(downs.last(), Some(&false), "a wheel past the bottom was taken, so it cannot chain to what is behind");
    assert!(downs.len() <= 2, "the bottom took {} wheels of 60 px to reach", downs.len());

    // The next frame keeps the view where the wheel put it.
    h.invalidate_all();
    h.pump_with(&mut m);
    assert_eq!(first_line(&h.list), after, "a frame after the wheel scrolled back to the caret");

    // Typing brings the caret, and the view, back.
    h.input.focus = Some(i as u32);
    h.post(Event::Text { ch: 'x' });
    h.pump_with(&mut m);
    let typed = first_line(&h.list);
    println!("after typing: first line painted {typed:?}");
    assert_eq!(typed, before, "typing after a wheel did not bring the caret back into view");
}
