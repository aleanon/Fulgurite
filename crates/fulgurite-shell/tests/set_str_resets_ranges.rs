//! **`set_str` drops every byte range into the old text** —
//! `docs/results-review-26ff183.md` R-widgets-text-2 and R-widgets-text-1.
//!
//! A field keeps two ranges into its own text: the selection's anchor and
//! the IME composition's provisional range. `set_str` is how an
//! application resets a field, for example clearing a message box after
//! Send. It replaced the text and left one or both ranges behind, so the
//! next edit removed a range past the end of the new text and panicked
//! in `String::replace_range`:
//! - `TextArea::set_str` kept the anchor: select a word, clear the box,
//!   type, and the window crashed. The anchor has to be past the new
//!   text's end: after Ctrl+A it is 0, which the reset caret also is.
//! - `TextInput::set_str` and `TextArea::set_str` kept the composition:
//!   compose, clear the box, compose again, and the window crashed.
//!
//! Each case is driven through a `Host`. A panic is caught and reported
//! by name, so the red is an assertion and not a crashed test binary.

use fulgurite::event::{Composition, Key, Mods};
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("input")]
    input: TextInput<String>,
    #[widget_id("area")]
    area: TextArea<String>,
    #[widget_id("number")]
    number: NumberInput,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn host() -> Host<App> {
    let mut app = App::default();
    app.ui.input = TextInput::new("hello world");
    app.ui.area = TextArea::new("hello world");
    app.ui.number = NumberInput::new(5.0, 0.0, 100_000.0, 1.0);
    // Whole numbers, so composed digits survive the blur's own commit
    // (which writes the value back at `decimals` places).
    app.ui.number.set_decimals(0);
    app.ui.number.set_value(5.0);
    let mut h = Host::new(app, 320, 300);
    h.set_stylesheet(&[
        Rule::new(Selector::Id("input"), Patch::new().width(Length::Fixed(240.0))),
        Rule::new(Selector::Id("area"), Patch::new().width(Length::Fixed(240.0))),
        Rule::new(Selector::Id("number"), Patch::new().width(Length::Fixed(240.0))),
    ]);
    h.pump();
    h.pump();
    h
}

fn focus(h: &mut Host<App>, wid: &str) -> usize {
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid);
    let s = h.states[i];
    assert!(s.size.w > 0.0 && s.size.h > 0.0, "setup: #{wid} has no area");
    h.click(s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
    h.pump();
    assert_eq!(h.input.focus.map(|f| f as usize), Some(i), "setup: the press did not focus #{wid}");
    i
}

/// Run `f`, and answer the panic's message if it panicked.
fn panics(f: impl FnOnce()) -> Option<String> {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let r = catch_unwind(AssertUnwindSafe(f));
    std::panic::set_hook(prev);
    r.err().map(|p| {
        p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
    })
}

#[test]
fn typing_after_a_text_area_is_reset_under_a_selection_does_not_panic() {
    let mut h = host();
    focus(&mut h, "area");
    // Select "world" from the end, so the anchor is at 11. **Not Ctrl+A**:
    // that puts the anchor at 0, and after `set_str("")` moves the caret
    // to 0 the stale selection is the empty 0..0, which removes nothing.
    // This test was first written that way and passed with the defect
    // in place.
    h.post(Event::Key { key: Key::End, down: true });
    h.post(Event::Key { key: Key::End, down: false });
    h.post(Event::Modifiers(Mods::SHIFT));
    for _ in 0..5 {
        h.post(Event::Key { key: Key::Left, down: true });
        h.post(Event::Key { key: Key::Left, down: false });
    }
    h.post(Event::Modifiers(Mods::NONE));
    h.pump();
    let sel = h.app.ui.area.selection();
    println!("area: after End, Shift+Left x5: selection {sel:?} (want 6..11, anchored at the end)");
    assert_eq!(sel, Some(6..11), "setup: Shift+Left did not select \"world\"");

    h.app.ui.area.set_str("");
    let panic = panics(|| {
        h.post(Event::Text { ch: 'x' });
        h.pump();
    });
    println!("area: typed 'x' after set_str(\"\"): panic {panic:?}, text {:?}", h.app.ui.area.as_str());
    assert_eq!(panic, None, "typing after TextArea::set_str panicked on the old selection");
    assert_eq!(h.app.ui.area.as_str(), "x", "the keystroke after set_str did not land");
}

/// Compose in `wid`, reset it with `set_str`, compose again.
fn compose_across_a_reset(wid: &str, reset: fn(&mut App), read: fn(&App) -> String) {
    let mut h = host();
    focus(&mut h, wid);
    let took = h.compose(Composition::Preedit("abc", None));
    println!("{wid}: Preedit(\"abc\"): took {took}, text {:?}", read(&h.app));
    assert!(took && read(&h.app).contains("abc"), "setup: the preedit did not reach #{wid}");

    reset(&mut h.app);
    let panic = panics(|| {
        h.compose(Composition::Preedit("x", None));
        h.compose(Composition::Commit("x"));
        h.pump();
    });
    println!("{wid}: composed \"x\" after set_str(\"\"): panic {panic:?}, text {:?}", read(&h.app));
    assert_eq!(panic, None, "composing after set_str panicked on the old composition range in #{wid}");
    assert_eq!(read(&h.app), "x", "the composition after set_str did not land in #{wid}");
}

#[test]
fn composing_after_a_text_input_is_reset_does_not_panic() {
    compose_across_a_reset("input", |a| { a.ui.input.set_str(""); }, |a| a.ui.input.as_str().to_owned());
}

#[test]
fn composing_after_a_text_area_is_reset_does_not_panic() {
    compose_across_a_reset("area", |a| { a.ui.area.set_str(""); }, |a| a.ui.area.as_str().to_owned());
}

/// **A keyboard edit under a live composition does not leave its range
/// past the text** — M91/T91.9, the review's first cross-cutting risk
/// (R-core-event-4 with R-widgets-text-1).
///
/// `backspace`, `delete` and `insert` never touched `preedit`. So with a
/// composition live, Backspace three times removed the provisional "abc"
/// and left the range 11..14 behind in an 11-byte text; the next
/// composition step removed it first and panicked. `ime.rs`'s test of
/// typing over a composition claimed this case and committed before it
/// typed, so it never edited under a live one (until T91.26 rebuilt it as
/// `typing_over_a_composition_commits_it`).
///
/// A keyboard edit with a live composition now commits it first (D1's
/// rule: the user saw the text). Setup asserted: the composition landed,
/// and the three Backspaces landed (the text is back to "hello world").
fn backspace_under_a_composition(wid: &str, read: fn(&App) -> String, pre: fn(&App) -> Option<core::ops::Range<usize>>) {
    let mut h = host();
    focus(&mut h, wid);
    h.post(Event::Key { key: Key::End, down: true });
    h.pump();
    assert!(h.compose(Composition::Preedit("abc", None)), "setup: the preedit did not reach #{wid}");
    println!("{wid}: Preedit(\"abc\"): text {:?}, preedit {:?}", read(&h.app), pre(&h.app));
    assert_eq!(read(&h.app), "hello worldabc", "setup: the preedit is not at the end of #{wid}");
    for _ in 0..3 {
        h.post(Event::Key { key: Key::Backspace, down: true });
        h.post(Event::Key { key: Key::Backspace, down: false });
    }
    h.pump();
    let (text, range) = (read(&h.app), pre(&h.app));
    println!("{wid}: Backspace x3: text {text:?}, preedit {range:?} (a range must lie inside {} bytes)", text.len());
    assert_eq!(text, "hello world", "setup: the Backspaces did not land in #{wid}");
    let panic = panics(|| {
        h.compose(Composition::Preedit("x", None));
        h.pump();
    });
    println!("{wid}: then Preedit(\"x\"): panic {panic:?}, text {:?}", read(&h.app));
    assert_eq!(panic, None, "composing after Backspace under a live composition panicked in #{wid}");
    assert_eq!(read(&h.app), "hello worldx", "the next composition did not land in #{wid}");
    if let Some(r) = pre(&h.app) {
        assert!(r.end <= read(&h.app).len(), "#{wid}: the composition range {r:?} is past the text");
    }
}

#[test]
fn backspace_under_a_live_composition_in_a_text_input_does_not_panic() {
    backspace_under_a_composition("input", |a| a.ui.input.as_str().to_owned(), |a| a.ui.input.preedit());
}

#[test]
fn backspace_under_a_live_composition_in_a_text_area_does_not_panic() {
    backspace_under_a_composition("area", |a| a.ui.area.as_str().to_owned(), |a| a.ui.area.preedit());
}

/// One field's value and live composition, by id.
fn read(a: &App, wid: &str) -> (String, Option<core::ops::Range<usize>>) {
    match wid {
        "input" => (a.ui.input.as_str().to_owned(), a.ui.input.preedit()),
        "area" => (a.ui.area.as_str().to_owned(), a.ui.area.preedit()),
        _ => (a.ui.number.as_str().to_owned(), None),
    }
}

/// **Focus leaving a field commits its composition** — M91/T91.27, the
/// focus-loss half of R-widgets-text-1 (D1: commit). The composition
/// stayed provisional after a press elsewhere: underlined in a field
/// nobody was typing in, and replaced by the next composition step that
/// came back to it. Then, as the window routes it, a late `Commit` of the
/// same text arrives — the platform's input method never saw the blur —
/// and goes to the field focus moved to.
///
/// Per field (`input`, `area`, and `number`, which forwards to its
/// field): End, `Preedit`, a press on another field. Setup asserted: the
/// preedit landed, the press moved focus. Then: the old field holds the
/// provisional text **once**, as typed text (no range); the new one holds
/// only what is sent to it; and composing in the old field again, after
/// focusing it, appends rather than replacing (and does not panic).
fn blur_mid_composition(wid: &str, other: &str, pre: &str) {
    let mut h = host();
    focus(&mut h, wid);
    h.post(Event::Key { key: Key::End, down: true });
    h.pump();
    let (before, _) = read(&h.app, wid);
    assert!(h.compose(Composition::Preedit(pre, None)), "setup: the preedit did not reach #{wid}");
    h.pump();
    let (composing, range) = read(&h.app, wid);
    assert_eq!(composing, format!("{before}{pre}"), "setup: the preedit is not at the end of #{wid}");
    if wid != "number" {
        assert!(range.is_some(), "setup: #{wid} has no live composition");
    }
    let (other_before, _) = read(&h.app, other);
    focus(&mut h, other);
    let (after, range) = read(&h.app, wid);
    println!(
        "#{wid}: Preedit({pre:?}) then a press on #{other}: {after:?}, composition {range:?} \
         (want {composing:?}, None; the blur changes no byte)"
    );
    assert_eq!(range, None, "#{wid}: the composition stayed provisional after focus left");
    assert_eq!(after, composing, "#{wid}: the blur changed the value");
    // Leg 2: the late commit, routed to the new focus.
    h.compose(Composition::Commit(pre));
    h.pump();
    let (old, _) = read(&h.app, wid);
    let (new, _) = read(&h.app, other);
    println!("then Commit({pre:?}) to #{other}: #{wid} {old:?}, #{other} {new:?} (want {after:?}; {other_before:?} + what it was sent)");
    assert_eq!(old, after, "#{wid}: a late commit reached the field focus had left");
    assert_eq!(old.matches(pre).count(), after.matches(pre).count(), "#{wid}: the composed text is there twice");
    if other != "number" {
        assert_eq!(new, format!("{other_before}{pre}"), "#{other}: took other than what it was sent");
    }
    // T91.9's sequence, across the blur: back to the old field, compose.
    focus(&mut h, wid);
    h.post(Event::Key { key: Key::End, down: true });
    h.pump();
    let (back, _) = read(&h.app, wid);
    let panic = panics(|| {
        h.compose(Composition::Preedit("7", None));
        h.pump();
    });
    let (last, _) = read(&h.app, wid);
    println!("back in #{wid}, Preedit(\"7\"): panic {panic:?}, {back:?} -> {last:?} (want the 7 appended)");
    assert_eq!(panic, None, "#{wid}: composing after the blur panicked");
    assert_eq!(last, format!("{back}7"), "#{wid}: the next composition replaced the committed text");
}

#[test]
fn focus_leaving_a_text_input_commits_its_composition() {
    blur_mid_composition("input", "area", "abc");
}

#[test]
fn focus_leaving_a_text_area_commits_its_composition() {
    blur_mid_composition("area", "input", "abc");
}

#[test]
fn focus_leaving_a_number_input_commits_its_composition() {
    blur_mid_composition("number", "input", "123");
}

/// **T91.9's ordering, with a composition live across the blur**: a Tab
/// queued before a commit is applied first (`Host::intake_now`), so the
/// blur commits the old field's composition and the commit lands in the
/// field Tab moved to.
#[test]
fn a_queued_tab_then_a_commit_with_a_composition_live() {
    let mut h = host();
    focus(&mut h, "input");
    h.post(Event::Key { key: Key::End, down: true });
    h.pump();
    assert!(h.compose(Composition::Preedit("ab", None)), "setup: the preedit did not land");
    h.post(Event::Key { key: Key::Tab, down: true });
    h.post(Event::Key { key: Key::Tab, down: false });
    h.compose(Composition::Commit("c"));
    h.pump();
    let area = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "area").unwrap();
    assert_eq!(h.input.focus.map(|f| f as usize), Some(area), "setup: Tab did not move focus to #area");
    let (input, range) = read(&h.app, "input");
    let (area_text, _) = read(&h.app, "area");
    println!("Preedit(ab), Tab, Commit(c): #input {input:?} {range:?}, #area {area_text:?}");
    assert_eq!((input.as_str(), range), ("hello worldab", None), "#input: the blur did not commit its composition");
    assert!(area_text.ends_with('c') && !area_text.contains("ab"), "#area took other than the commit: {area_text:?}");
}
