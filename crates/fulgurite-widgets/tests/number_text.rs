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
    let pre = h.compose(Composition::Preedit("４２", None));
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

/// **A change of `decimals` keeps the value** — M96/T96.15 (R-j-text-4).
///
/// `decimals` was a public field read at its current value: `typed()`
/// asked whether the text was the one `set_value` wrote by formatting the
/// value at today's `decimals`, so after `n.decimals = 3` on a field
/// written at 2 the old "1.23" no longer matched "1.234", was parsed, and
/// the next commit dropped the digits R-i-text-2 had kept. It is set
/// through `set_decimals` now, which rewrites an untouched text.
#[test]
fn a_change_of_decimals_keeps_the_value() {
    let mut n = NumberInput::new(1.234, 0.0, 10.0, 1.0);
    assert_eq!(n.as_str(), "1.23", "setup: the field shows two decimals");
    n.set_decimals(3);
    let shown = n.as_str().to_owned();
    n.commit();
    println!("decimals 2 -> 3, then commit: text {shown:?} -> {:?}, value {} (want 1.234)", n.as_str(), n.value());
    assert_eq!(n.value(), 1.234, "a change of decimals then a commit dropped the value's digits");
    assert_eq!(shown, "1.234", "a change of decimals left the old text standing");
    // And down: an untouched field shows fewer and keeps its value.
    n.set_decimals(1);
    n.commit();
    assert_eq!((n.as_str(), n.value()), ("1.2", 1.234), "a change down lost the value");
    // A selection is not an edit: a selected, untyped text is rewritten.
    let mut t = NumberInput::new(1.0, 0.0, 10.0, 1.0);
    assert!(t.select_all());
    t.set_decimals(3);
    assert_eq!(t.as_str(), "1.000", "a selected, untyped text was not rewritten");
}

/// **`decimals` is capped at three, and says so** — M96/T96.15
/// (R-j-text-4): `format_fixed` wrote every count above 3 as `{:.3}`
/// while the field read back whatever was asked, so `decimals = 5` showed
/// "1.235" and claimed five. An `f32` holds about seven significant
/// digits, so the cap stays; it is applied where it is set.
#[test]
fn decimals_past_three_are_three() {
    let mut m = NumberInput::new(0.0, 0.0, 10.0, 1.0);
    m.set_decimals(5);
    m.set_value(1.23456);
    println!("set_decimals(5): decimals() {} (want 3), text {:?}", m.decimals(), m.as_str());
    assert_eq!(m.decimals(), 3, "a count past three is not capped where it is set");
    assert_eq!(m.as_str(), "1.235");
}

/// **A retyped number is the number typed** — M97/T97.25
/// (R-k-widgets-text-2). `typed()` decided nothing was typed by
/// comparing the text with the value's rounding, so a field holding 2.499
/// (shown "2.50") whose user selected all and typed "2.50" kept 2.499:
/// the converse of R-i-text-2, from the same comparison. An `edited` flag
/// set by every edit, cleared by `set_value`, answers it instead.
///
/// Every path that ends an edit is driven -- Enter, a blur, a step -- and
/// every path that edits: keys, a composition, a paste. The last case is
/// one a "did the text change" flag would miss: at zero decimals 2.499
/// shows "2", and typing "2" over the selected "2" leaves the text as it
/// was.
#[test]
fn a_retyped_rounding_is_the_number_typed() {
    use fulgurite::event::Composition;
    fn retyped(how: &str, end: Key) -> (f32, String) {
        let mut h = focused(2.499);
        assert_eq!(h.app.ui.num.as_str(), "2.50", "setup: 2.499 shows as 2.50");
        h.app.ui.num.select_all();
        match how {
            "keys" => {
                for ch in "2.50".chars() {
                    h.post(Event::Text { ch });
                }
                h.pump();
            }
            "compose" => {
                assert!(h.compose(Composition::Commit("2.50")), "setup: the composition was refused");
                h.pump();
            }
            "paste" => {
                assert_eq!(h.paste("2.50"), 4, "setup: the paste was refused");
                h.pump();
            }
            _ => unreachable!(),
        }
        assert_eq!(h.app.ui.num.as_str(), "2.50", "setup: {how} did not leave 2.50 typed");
        key(&mut h, end);
        h.pump();
        if end == Key::Tab {
            assert_eq!(h.input.focus, Some(2), "setup: Tab did not move focus on");
        }
        (h.app.ui.num.value(), h.app.ui.num.as_str().to_owned())
    }
    let mut wrong = Vec::new();
    for how in ["keys", "compose", "paste"] {
        for (end, want) in [(Key::Enter, 2.5), (Key::Tab, 2.5), (Key::Up, 3.5)] {
            let (v, text) = retyped(how, end);
            println!("2.499, {how} \"2.50\", {end:?}: value {v} (want {want}), text {text:?}");
            if (v - want).abs() > 1e-6 {
                wrong.push(format!("{how} then {end:?}: {v}, want {want}"));
            }
        }
    }
    // Zero decimals: the text does not change at all.
    let mut h = focused(2.499);
    h.app.ui.num.set_decimals(0);
    assert_eq!(h.app.ui.num.as_str(), "2", "setup: 2.499 at zero decimals shows 2");
    h.app.ui.num.select_all();
    h.post(Event::Text { ch: '2' });
    h.pump();
    key(&mut h, Key::Enter);
    let v = h.app.ui.num.value();
    println!("2.499 at 0 decimals, \"2\" typed over \"2\", Enter: value {v} (want 2)");
    if v != 2.0 {
        wrong.push(format!("\"2\" over \"2\" then Enter: {v}, want 2"));
    }
    assert!(wrong.is_empty(), "{} of 10 retypes kept the old value:\n{}", wrong.len(), wrong.join("\n"));
}

/// The other direction in the same session: R-i-text-2's untouched field
/// still keeps its digits, and a caret move, a selection and a refused
/// letter are not edits.
#[test]
fn a_caret_move_a_selection_or_a_refused_letter_is_not_an_edit() {
    let mut h = focused(1.234);
    h.app.ui.num.select_all();
    key(&mut h, Key::Left);
    key(&mut h, Key::End);
    h.post(Event::Text { ch: 'a' });
    h.pump();
    key(&mut h, Key::Tab);
    h.pump();
    assert_eq!(h.input.focus, Some(2), "setup: Tab did not move focus on");
    let v = h.app.ui.num.value();
    println!("1.234, select, Left, End, 'a', Tab: value {v} (want 1.234)");
    assert_eq!(v, 1.234, "a non-edit made the shown text the value");
}
