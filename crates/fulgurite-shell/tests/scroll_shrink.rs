//! **A content-sized scroller sizes to its content, clamped to its offer**
//! — M104/T104.1 (GitHub #9, `docs/plan-issues-m104.md`).
//!
//! `ScrollView::layout` resolved its own box against a zero content size,
//! so `height: shrink` laid it out at 0 px over 90 px of content that it
//! had measured correctly (`docs/results-issues-2026-12-20.md`, #9). Two
//! cases, both printed beside what they should be:
//!
//! - over 90 px of content, a shrink scroller is 90 px tall (0 at the
//!   base), and has nothing to scroll;
//! - over more content than its offer, it is the offer's height and
//!   scrolls: a wheel moves its offset.

use fulgurite::prelude::*;
use fulgurite::style::{Patch, Rule, Selector};
use fulgurite::Event;
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Rows {
    a: Label<&'static str>,
    b: Label<&'static str>,
    c: Label<&'static str>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("sv")]
    sv: ScrollView<Rows>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

/// A host whose scroller is `height: shrink` over three rows `row` px tall.
fn host(window_h: u32, row: f32) -> Host<App> {
    let mut a = App::default();
    a.ui.sv.content.a = Label::new("one");
    a.ui.sv.content.b = Label::new("two");
    a.ui.sv.content.c = Label::new("three");
    let mut h: Host<App> = Host::new(a, 300, window_h);
    h.set_stylesheet(&[
        Rule::new(Selector::Id("sv"), Patch::new().height(Length::Shrink)),
        Rule::new(Selector::Kind("label"), Patch::new().height(Length::Fixed(row))),
    ]);
    h.pump();
    h.pump();
    h
}

fn sv() -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "sv").expect("#sv")
}

#[test]
fn a_shrink_scroller_is_its_contents_height() {
    let h = host(400, 30.0);
    let i = sv();
    let content = h.states[i + 1].size.h;
    let own = h.states[i].size.h;
    println!("a shrink scroller over {content} px of content in a 400 px window: {own} px tall (wanted {content})");
    assert_eq!(content, 90.0, "setup: the content is not three 30 px rows");
    assert_eq!(own, content, "a shrink scroller did not size to its {content} px of content");
    assert_eq!(h.states[i].size.w, 300.0, "a shrink height moved the scroller's fill width");
}

#[test]
fn a_shrink_scroller_over_more_than_its_offer_is_the_offer_and_scrolls() {
    let mut h = host(200, 150.0);
    let i = sv();
    let content = h.states[i + 1].size.h;
    let own = h.states[i].size.h;
    println!("a shrink scroller over {content} px of content in a 200 px window: {own} px tall (wanted 200)");
    assert_eq!(content, 450.0, "setup: the content is not three 150 px rows");
    assert_eq!(own, 200.0, "a shrink scroller over more than its offer is not clamped to it");
    let s = h.states[i];
    let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
    let before = h.app.ui.sv.scroll_offset().unwrap();
    h.post(Event::Scroll { x, y, dx: fulgurite::Pan::ZERO, dy: -60.0 });
    h.pump();
    h.pump();
    let after = h.app.ui.sv.scroll_offset().unwrap();
    println!("a wheel over it moved the offset {before} -> {after} (of {} to scroll)", content - own);
    assert!(after > before, "the clamped scroller did not scroll: offset {before} -> {after}");
}
