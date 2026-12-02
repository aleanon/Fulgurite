//! **What a `NumberInput` holds is what its owner gave it until someone
//! edits it** — M95/T95.5.
//!
//! R-i-text-2: `set_value` stores the unrounded value and writes the text
//! rounded to `decimals`, and the blur commit parsed the text back, so a
//! field whose value had more digits than it shows changed value when
//! focus only passed through it (1.234 became 1.23 on Tab in, Tab out),
//! and on Enter with nothing typed. The siblings are every path that read
//! the text back as the value: Enter, a step from an untouched field, and
//! a screen reader's `SetValue` followed by a blur.
//!
//! Driven through a real `Host`, so the blur is the one `layout` sees.

use fulgurite::event::Key;
use fulgurite::{App as DeriveApp, Event, StaticTree};
use fulgurite_shell::Host;
use fulgurite_widgets::{Button, NumberInput};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Form {
    #[widget_id("num")]
    num: NumberInput,
    #[widget_id("next")]
    next: Button<App>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Form,
}

/// A host over a field holding `v` (two decimals shown), focused.
fn focused(v: f32) -> Host<App> {
    let mut app = App::default();
    app.ui.num = NumberInput::new(v, 0.0, 10.0, 1.0);
    app.ui.next.label = "Next";
    let mut h = Host::new(app, 300, 120);
    h.pump();
    key(&mut h, Key::Tab);
    assert_eq!(h.input.focus, Some(1), "setup: Tab did not focus the number field");
    h
}

fn key(h: &mut Host<App>, k: Key) {
    h.post(Event::Key { key: k, down: true });
    h.post(Event::Key { key: k, down: false });
    h.pump();
}

#[test]
fn focus_passing_through_keeps_the_value() {
    let mut h = focused(1.234);
    assert_eq!(h.app.ui.num.as_str(), "1.23", "setup: the field shows two decimals");
    key(&mut h, Key::Tab);
    h.pump();
    assert_eq!(h.input.focus, Some(2), "setup: the second Tab did not move focus on");
    let v = h.app.ui.num.value();
    println!("Tab in, Tab out: value 1.234 -> {v}, text {:?}", h.app.ui.num.as_str());
    assert_eq!(v, 1.234, "a blur with nothing typed rewrote the value");
}

#[test]
fn enter_with_nothing_typed_keeps_the_value() {
    let mut h = focused(1.234);
    key(&mut h, Key::Enter);
    let v = h.app.ui.num.value();
    println!("Enter: value 1.234 -> {v}");
    assert_eq!(v, 1.234, "Enter with nothing typed rewrote the value");
}

#[test]
fn a_step_from_an_untouched_field_steps_the_value() {
    let mut h = focused(1.234);
    key(&mut h, Key::Up);
    let v = h.app.ui.num.value();
    println!("Up from 1.234: value {v}, text {:?}", h.app.ui.num.as_str());
    assert!((v - 2.234).abs() < 1e-5, "Up stepped from the shown text, not the value: {v}");
    assert_eq!(h.app.ui.num.as_str(), "2.23");
}

#[test]
fn a_set_value_then_a_blur_keeps_it() {
    let mut h = focused(1.0);
    h.app.ui.num.set_value(4.567);
    key(&mut h, Key::Tab);
    h.pump();
    let v = h.app.ui.num.value();
    println!("set_value(4.567), blur: value {v}");
    assert_eq!(v, 4.567, "a blur after set_value rewrote the value");
}

/// The other direction: what the user typed still commits on blur, and
/// still steps from what they typed.
#[test]
fn a_typed_number_still_commits_and_steps() {
    let mut h = focused(1.234);
    h.app.ui.num.select_all();
    for ch in "7.5".chars() {
        h.post(Event::Text { ch });
    }
    h.pump();
    key(&mut h, Key::Tab);
    h.pump();
    assert_eq!(h.app.ui.num.value(), 7.5, "a typed number did not commit on blur");
    assert_eq!(h.app.ui.num.as_str(), "7.50");

    let mut h = focused(1.234);
    h.app.ui.num.select_all();
    h.post(Event::Text { ch: '3' });
    h.pump();
    key(&mut h, Key::Up);
    assert_eq!(h.app.ui.num.value(), 4.0, "Up after typing did not step from the typed value");
}

/// **R-i-text-4: an input method's full-width digits are digits** (Q6).
/// A CJK input method in its default mode composes "４２"; the field
/// refused the preedit, the commit and the typed key alike. Each path the
/// number rule is applied on is driven: a composition, a typed key, a
/// paste, and the full-width point and sign beside U+2212.
#[test]
fn full_width_digits_are_digits() {
    use fulgurite::event::Composition;

    let mut h = focused(0.0);
    h.app.ui.num.select_all();
    let pre = h.compose(Composition::Preedit("４２"));
    let took = h.compose(Composition::Commit("４２"));
    h.pump();
    let composed = h.app.ui.num.as_str().to_owned();
    println!("compose \"４２\": preedit {pre}, commit {took}, text {composed:?}");

    let mut h = focused(0.0);
    h.app.ui.num.select_all();
    for ch in ['－', '４', '．', '５'] {
        h.post(Event::Text { ch });
    }
    h.pump();
    let typed = h.app.ui.num.as_str().to_owned();
    println!("typed \"－４．５\": text {typed:?}");

    let mut h = focused(0.0);
    h.app.ui.num.select_all();
    let n = h.paste("\u{2212}３");
    let pasted = h.app.ui.num.as_str().to_owned();
    println!("paste \"\\u{{2212}}３\": {n:?}, text {pasted:?}");

    assert!(pre && took, "the composition was refused (preedit {pre}, commit {took})");
    assert_eq!(composed, "42");
    assert_eq!(typed, "-4.5", "full-width keys were refused");
    assert_eq!(pasted, "-3", "a pasted minus sign and full-width digit were refused");
}

/// The other direction: what is not a number is still refused, full width
/// or not.
#[test]
fn full_width_letters_are_still_refused() {
    let mut h = focused(1.0);
    for ch in ['Ａ', 'a', '＋'] {
        h.post(Event::Text { ch });
    }
    h.pump();
    assert_eq!(h.app.ui.num.as_str(), "1.00", "a letter reached the number field");
}
