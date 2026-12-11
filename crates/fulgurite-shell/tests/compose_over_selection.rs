//! **A composition that starts over a selection replaces it, and records
//! the range it wrote** — M95/T95.0 (`docs/plan-review-fixes-7536906f.md`),
//! closing R-i-text-1 (`docs/results-review-7536906f.md` §4).
//!
//! `compose` read the caret before `insert` deleted the selection, and
//! recorded the provisional range from that stale caret. With the caret at
//! the selection's end -- Ctrl+A, a rightward drag, Shift+Right -- the range
//! came out reversed or over the wrong bytes: select-all over "hello world"
//! then `Preedit("k")` recorded 11..1 in a one-byte text, and the next
//! `Preedit` panicked removing it; "bc" selected in "abcdef", then
//! `Preedit("xyz")` and `Commit("Q")`, gave "axyQdef".
//!
//! Both editors, and the composites that reach them (`NumberInput`
//! forwards its `compose`; `SearchField` and `Combobox` own a `TextInput`
//! that is itself the focused node). The siblings that hold -- a commit
//! with nothing composing, a paste, a leftward selection -- are here too,
//! so a fix that breaks them is seen.
//!
//! Every case runs through a `Host`, catches a panic by name, and prints
//! the text beside what it should be.

use fulgurite::event::{Composition, Key, Mods};
use fulgurite::{App as DeriveApp, Event, StaticTree};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct InUi {
    #[widget_id("f")]
    f: TextInput<String>,
}
#[derive(DeriveApp, Default)]
struct InApp {
    #[tree]
    ui: InUi,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct AreaUi {
    #[widget_id("area")]
    area: TextArea<String>,
}
#[derive(DeriveApp, Default)]
struct AreaApp {
    #[tree]
    ui: AreaUi,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct NumUi {
    #[widget_id("num")]
    num: NumberInput,
}
#[derive(DeriveApp, Default)]
struct NumApp {
    #[tree]
    ui: NumUi,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct SearchUi {
    #[widget_id("sf")]
    sf: SearchField,
}
#[derive(DeriveApp, Default)]
struct SearchApp {
    #[tree]
    ui: SearchUi,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ComboUi {
    #[widget_id("cb")]
    cb: Combobox<2, String>,
}
#[derive(DeriveApp, Default)]
struct ComboApp {
    #[tree]
    ui: ComboUi,
}

/// A host over `app`, laid out, with the first focusable focused by Tab.
fn focused<A: fulgurite::App>(app: A, h_px: u32) -> Host<A> {
    let mut h = Host::new(app, 320, h_px);
    h.pump();
    h.post(Event::Key { key: Key::Tab, down: true });
    h.post(Event::Key { key: Key::Tab, down: false });
    h.pump();
    assert!(h.input.focus.is_some(), "setup: Tab focused nothing");
    h
}

/// The panic `f` raised, by its message, or `None`.
fn panics<R>(f: impl FnOnce() -> R) -> Option<String> {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let r = catch_unwind(AssertUnwindSafe(f));
    std::panic::set_hook(prev);
    r.err().map(|p| {
        p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
    })
}

/// Post `key` with `mods` held, then release both, and pump.
fn chord<A: fulgurite::App>(h: &mut Host<A>, mods: Mods, key: Key) {
    h.post(Event::Modifiers(mods));
    h.post(Event::Key { key, down: true });
    h.post(Event::Key { key, down: false });
    h.post(Event::Modifiers(Mods::NONE));
    h.pump();
}

/// Select "bc" in "abcdef" rightwards: Home, Right, Shift+Right twice.
/// The caret ends at 3, the selection's end.
fn select_bc<A: fulgurite::App>(h: &mut Host<A>) {
    chord(h, Mods::NONE, Key::Home);
    chord(h, Mods::NONE, Key::Right);
    chord(h, Mods::SHIFT, Key::Right);
    chord(h, Mods::SHIFT, Key::Right);
}

/// Select "bc" in "abcdef" leftwards: End, Left three times, Shift+Left
/// twice. The caret ends at 1, the selection's start.
fn select_bc_leftwards<A: fulgurite::App>(h: &mut Host<A>) {
    chord(h, Mods::NONE, Key::End);
    for _ in 0..3 {
        chord(h, Mods::NONE, Key::Left);
    }
    chord(h, Mods::SHIFT, Key::Left);
    chord(h, Mods::SHIFT, Key::Left);
}

/// Leg 1 for one editor: over a select-all of "hello world",
/// `Preedit("k")` then `Preedit("ka")`. No panic, text "ka", preedit 0..2.
fn leg_select_all<A: fulgurite::App>(
    name: &str,
    mut h: Host<A>,
    select_all: impl Fn(&mut Host<A>) -> bool,
    text: impl Fn(&Host<A>) -> String,
    preedit: impl Fn(&Host<A>) -> Option<core::ops::Range<usize>>,
) {
    assert!(select_all(&mut h), "{name}: setup: select_all selected nothing");
    let p = panics(|| {
        h.compose(Composition::Preedit("k", None));
        h.pump();
        println!("{name}: after Preedit k: text {:?}, preedit {:?} (want Some(0..1))", text(&h), preedit(&h));
        h.compose(Composition::Preedit("ka", None));
        h.pump();
    });
    println!("{name}: select-all, Preedit k, ka: panic {p:?}, text {:?} (want \"ka\"), preedit {:?} (want Some(0..2))", text(&h), preedit(&h));
    assert_eq!(p, None, "{name}: a preedit over a selection recorded a range the next one could not remove");
    assert_eq!(text(&h), "ka", "{name}: the composition did not replace the selection");
    assert_eq!(preedit(&h), Some(0..2), "{name}: the provisional range is not where the composed text is");
}

/// What replaces the selection in [`leg_short`].
#[derive(Clone, Copy)]
enum Edit {
    Compose(&'static [Composition<'static>]),
    Paste(&'static str),
}

/// Leg 2 for one editor: "bc" selected in "abcdef" by `select`, then
/// `edit`; the text must be `want`.
fn leg_short<A: fulgurite::App>(
    name: &str,
    mut h: Host<A>,
    select: impl Fn(&mut Host<A>),
    selected: impl Fn(&Host<A>) -> Option<String>,
    edit: Edit,
    text: impl Fn(&Host<A>) -> String,
    want: &str,
) {
    select(&mut h);
    assert_eq!(selected(&h).as_deref(), Some("bc"), "{name}: setup: \"bc\" is not selected");
    let p = panics(|| {
        match edit {
            Edit::Compose(steps) => {
                for s in steps {
                    h.compose(*s);
                    h.pump();
                }
            }
            Edit::Paste(t) => {
                assert_eq!(h.paste(t), t.chars().count(), "{name}: the paste was refused");
                h.pump();
            }
        }
    });
    println!("{name}: panic {p:?}, text {:?} (want {want:?})", text(&h));
    assert_eq!(p, None, "{name}: panicked");
    assert_eq!(text(&h), want, "{name}: the edit did not replace the selection");
}

fn input(s: &str) -> Host<InApp> {
    let mut a = InApp::default();
    a.ui.f = TextInput::new(s);
    focused(a, 60)
}

fn area(s: &str) -> Host<AreaApp> {
    let mut a = AreaApp::default();
    a.ui.area = TextArea::new(s);
    focused(a, 200)
}

fn in_text(h: &Host<InApp>) -> String {
    h.app.ui.f.as_str().into()
}
fn area_text(h: &Host<AreaApp>) -> String {
    h.app.ui.area.as_str().into()
}
fn in_sel(h: &Host<InApp>) -> Option<String> {
    h.app.ui.f.selected_str().map(Into::into)
}
fn area_sel(h: &Host<AreaApp>) -> Option<String> {
    h.app.ui.area.selected_str().map(Into::into)
}

// ---- The finding's two legs, in both editors -------------------------

/// The finding's second leg: a preedit, then a different commit.
const STEPS: [Composition<'static>; 2] = [Composition::Preedit("xyz", None), Composition::Commit("Q")];

#[test]
fn a_preedit_over_select_all_replaces_it_in_a_text_input() {
    leg_select_all("TextInput", input("hello world"), |h| h.app.ui.f.select_all(), in_text, |h| h.app.ui.f.preedit());
}

#[test]
fn a_preedit_over_select_all_replaces_it_in_a_text_area() {
    leg_select_all("TextArea", area("hello world"), |h| h.app.ui.area.select_all(), area_text, |h| h.app.ui.area.preedit());
}

#[test]
fn a_composition_over_a_rightward_selection_commits_in_place_in_a_text_input() {
    leg_short("TextInput preedit+commit", input("abcdef"), select_bc, in_sel, Edit::Compose(&STEPS), in_text, "aQdef");
}

#[test]
fn a_composition_over_a_rightward_selection_commits_in_place_in_a_text_area() {
    leg_short("TextArea preedit+commit", area("abcdef"), select_bc, area_sel, Edit::Compose(&STEPS), area_text, "aQdef");
}

// ---- Siblings: the composites that reach the editors -----------------

#[test]
fn a_preedit_over_select_all_replaces_it_in_a_number_input() {
    let mut a = NumApp::default();
    a.ui.num = NumberInput::new(12.5, 0.0, 100.0, 1.0);
    let mut h = focused(a, 60);
    assert_eq!(h.app.ui.num.as_str(), "12.50", "setup");
    assert!(h.app.ui.num.select_all(), "setup: select_all");
    let p = panics(|| {
        h.compose(Composition::Preedit("4", None));
        h.pump();
        h.compose(Composition::Preedit("42", None));
        h.pump();
    });
    println!("NumberInput: select-all, Preedit 4, 42: panic {p:?}, text {:?} (want \"42\")", h.app.ui.num.as_str());
    assert_eq!(p, None, "NumberInput: a preedit over a selection panicked");
    assert_eq!(h.app.ui.num.as_str(), "42", "NumberInput: the composition did not replace the selection");
}

#[test]
fn a_preedit_over_select_all_replaces_it_in_a_search_field() {
    let mut a = SearchApp::default();
    a.ui.sf = SearchField::new("hello world");
    let h = focused(a, 60);
    leg_select_all(
        "SearchField",
        h,
        |h| h.app.ui.sf.field.select_all(),
        |h| h.app.ui.sf.as_str().into(),
        |h| h.app.ui.sf.field.preedit(),
    );
}

#[test]
fn a_preedit_over_select_all_replaces_it_in_a_combobox() {
    let mut a = ComboApp::default();
    a.ui.cb = Combobox::new([String::from("hello world"), String::from("other")]);
    let h = focused(a, 200);
    leg_select_all(
        "Combobox",
        h,
        |h| {
            assert_eq!(h.app.ui.cb.trigger.as_str(), "hello world", "setup: the trigger shows the chosen option");
            h.app.ui.cb.trigger.select_all()
        },
        |h| h.app.ui.cb.trigger.as_str().into(),
        |h| h.app.ui.cb.trigger.preedit(),
    );
}

// ---- Siblings that hold: no caret read before the delete -------------

#[test]
fn a_commit_with_nothing_composing_replaces_a_rightward_selection() {
    const COMMIT: [Composition<'static>; 1] = [Composition::Commit("Q")];
    leg_short("TextInput commit", input("abcdef"), select_bc, in_sel, Edit::Compose(&COMMIT), in_text, "aQdef");
    leg_short("TextArea commit", area("abcdef"), select_bc, area_sel, Edit::Compose(&COMMIT), area_text, "aQdef");
}

#[test]
fn a_paste_replaces_a_rightward_selection() {
    leg_short("TextInput paste", input("abcdef"), select_bc, in_sel, Edit::Paste("Q"), in_text, "aQdef");
    leg_short("TextArea paste", area("abcdef"), select_bc, area_sel, Edit::Paste("Q"), area_text, "aQdef");
}

#[test]
fn a_composition_over_a_leftward_selection_commits_in_place() {
    leg_short("TextInput leftward", input("abcdef"), select_bc_leftwards, in_sel, Edit::Compose(&STEPS), in_text, "aQdef");
    leg_short("TextArea leftward", area("abcdef"), select_bc_leftwards, area_sel, Edit::Compose(&STEPS), area_text, "aQdef");
}
