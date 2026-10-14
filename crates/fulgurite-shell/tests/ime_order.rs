//! **A composition and a paste land in order with the input queued
//! before them** — M91/T91.9, R-core-event-4
//! (`docs/plan-review-fixes-26ff183.md`).
//!
//! `Host::post` queues; `Host::compose` and `Host::paste_taken_with`
//! wrote into the focused node at once. So input still in the queue from
//! the same turn was applied *after* a commit or a paste that arrived
//! after it: `post(Text('a'))` then `Commit("b")` gave "ba", and
//! `post(Tab)` then `Commit("c")` put "c" in the field the Tab had left.
//! A window delivers several events per frame with an input method
//! active, which is the ordinary case for one.
//!
//! No test queued input before composing. `compose_marks.rs`, the one file
//! that routes `compose` through a `Host`, composes against an empty
//! queue by design: it models the window's "compose, then pump an empty
//! queue". Each case here asserts its setup (the click focused the field
//! meant) and prints the text beside what it should be.

use fulgurite::event::Composition::Commit;
use fulgurite::event::Key;
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("one")]
    one: TextInput<String>,
    #[widget_id("two")]
    two: TextInput<String>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn index(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid)
}

/// Two empty fields, the first focused by a click (asserted).
fn host() -> Host<App> {
    let mut h = Host::new(App::default(), 240, 120);
    h.pump();
    h.pump();
    let i = index("one");
    let s = h.states[i];
    assert!(s.size.w > 0.0 && s.size.h > 0.0, "setup: #one has no area: {s:?}");
    h.click(s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
    h.pump();
    assert_eq!(h.input.focus, Some(i as u32), "setup: the click did not focus #one");
    h
}

#[test]
fn a_commit_lands_after_the_typing_queued_before_it() {
    let mut h = host();
    h.post(Event::Text { ch: 'a' });
    let took = h.compose(Commit("b"));
    h.pump();
    let got = h.app.ui.one.as_str().to_string();
    println!("post(Text 'a'), Commit(\"b\"): compose took {took}, #one {got:?} (want \"ab\")");
    assert!(took, "setup: the commit did not reach a field");
    assert_eq!(got, "ab", "the commit was applied ahead of the typing queued before it");
}

#[test]
fn a_commit_after_a_queued_tab_lands_in_the_field_tab_moved_to() {
    let mut h = host();
    h.post(Event::Key { key: Key::Tab, down: true });
    h.post(Event::Key { key: Key::Tab, down: false });
    h.compose(Commit("c"));
    h.pump();
    let (one, two) = (h.app.ui.one.as_str().to_string(), h.app.ui.two.as_str().to_string());
    println!(
        "post(Tab), Commit(\"c\"): #one {one:?}, #two {two:?} (want \"\" and \"c\"), focus {:?} (want {})",
        h.input.focus,
        index("two")
    );
    assert_eq!(h.input.focus, Some(index("two") as u32), "setup: Tab did not move focus to #two");
    assert_eq!((one.as_str(), two.as_str()), ("", "c"), "the commit landed in the field Tab had left");
}

#[test]
fn a_paste_lands_after_the_typing_queued_before_it() {
    let mut h = host();
    h.post(Event::Text { ch: 'a' });
    let kept = h.paste("b");
    let got = h.app.ui.one.as_str().to_string();
    println!("post(Text 'a'), paste(\"b\"): kept {kept}, #one {got:?} (want \"ab\")");
    assert_eq!(kept, 1, "setup: the paste was not taken");
    assert_eq!(got, "ab", "the paste was applied ahead of the typing queued before it");
}

/// The accept direction: with nothing queued, a commit and a paste land
/// where they always did.
#[test]
fn with_nothing_queued_a_commit_and_a_paste_land_as_before() {
    let mut h = host();
    assert!(h.compose(Commit("x")), "the commit was not taken");
    assert_eq!(h.paste("y"), 1, "the paste was not taken");
    h.pump();
    println!("Commit(\"x\"), paste(\"y\"): #one {:?} (want \"xy\")", h.app.ui.one.as_str());
    assert_eq!(h.app.ui.one.as_str(), "xy");
}
