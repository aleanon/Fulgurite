//! **The input method's cursor reaches the widget** — M100/T100.31
//! (R-o-platform-2, `docs/plan-review-fixes-fc924cb5.md`).
//!
//! winit's `Ime::Preedit(text, cursor)` carries where the engine's cursor
//! is inside the provisional text, a byte range; `None` asks for it to be
//! hidden. The window dropped it (`Ime::Preedit(text, _)`), and
//! `Composition::Preedit` had no field to carry it, so a field always drew
//! its caret at the preedit's end and the platform's candidate window
//! followed it there, wherever the engine was converting.
//!
//! What is tested is the window's own mapping ([`composition_of`], the
//! whole of its `WindowEvent::Ime` arm besides the `compose` call) and
//! what a real `Local` session answers after it: [`Session::caret_rect`],
//! which the window hands the platform as the cursor area. No input method
//! is needed; the events are built here.

use fulgurite::prelude::*;
use fulgurite::Color;
use fulgurite_shell::session::{Crashing, Local, Session};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_winit::ime::composition_of;
use winit::event::Ime;

/// Three characters of three bytes each.
const KANA: &str = "\u{3042}\u{3044}\u{3046}";

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("input")]
    input: TextInput,
    #[widget_id("area")]
    area: TextArea<String>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const W: u32 = 400;
const H: u32 = 200;

fn preedit(cursor: Option<(usize, usize)>) -> Ime {
    Ime::Preedit(KANA.to_owned(), cursor)
}

#[test]
fn the_mapping_keeps_the_cursor() {
    let (at0, at3) = (preedit(Some((0, 0))), preedit(Some((3, 3))));
    let (a, b) = (composition_of(&at0), composition_of(&at3));
    println!("Preedit({KANA:?}, Some((0, 0))) -> {a:?}; Some((3, 3)) -> {b:?}");
    assert!(a.is_some() && b.is_some(), "setup: a preedit mapped to no composition");
    assert_ne!(a, b, "two preedits with different cursors map to one composition: the cursor is dropped");
    // The accepting direction: one event maps to one composition.
    assert_eq!(composition_of(&at3), composition_of(&preedit(Some((3, 3)))));
    assert_eq!(composition_of(&Ime::Enabled), None);
}

/// The caret x each cursor puts in field `wid`, after an empty field
/// takes the preedit.
fn caret_x(wid: &str, cursor: Option<(usize, usize)>) -> f32 {
    let host: Host<App> = Host::new(App::default(), W, H);
    let mut s = Local::from_host(host, "", Color(255, 255, 255, 255), Crashing);
    fulgurite_shell::fonts::lend(&mut s);
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid) as u32;
    s.host.input.focus = Some(i);
    s.frame(0.0, W, H);
    let ev = preedit(cursor);
    let c = composition_of(&ev).expect("a preedit composes");
    assert!(s.compose(c), "setup: #{wid} did not take the preedit");
    s.frame(0.0, W, H);
    s.caret_rect().unwrap_or_else(|| panic!("setup: #{wid} answered no caret"))[0]
}

#[test]
fn the_caret_sits_at_the_input_methods_cursor() {
    for wid in ["input", "area"] {
        let xs: Vec<(Option<(usize, usize)>, f32)> =
            [Some((0, 0)), Some((3, 3)), Some((9, 9)), None].into_iter().map(|c| (c, caret_x(wid, c))).collect();
        println!("#{wid}: caret x by cursor {xs:?}");
        let (x0, x3, x9, none) = (xs[0].1, xs[1].1, xs[2].1, xs[3].1);
        assert!(x0 < x3 && x3 < x9, "#{wid}: the caret did not follow the cursor: {xs:?}");
        assert_eq!(x9, none, "#{wid}: a cursor at the end and no cursor put the caret apart: {xs:?}");
    }
}

#[test]
fn a_cursor_range_puts_the_caret_at_its_end_and_a_wild_one_is_clamped() {
    let x3 = caret_x("input", Some((3, 3)));
    let span = caret_x("input", Some((0, 3)));
    let past = caret_x("input", Some((9, 900)));
    let inside = caret_x("input", Some((4, 4)));
    let end = caret_x("input", Some((9, 9)));
    println!("Some((0, 3)) {span}, Some((3, 3)) {x3}; Some((9, 900)) {past}, end {end}; Some((4, 4)) {inside}");
    assert_eq!(span, x3, "a range's caret is not at its end");
    assert_eq!(past, end, "a cursor past the preedit was not clamped to its end");
    assert_eq!(inside, x3, "a cursor inside a character was not snapped back to its start");
}
