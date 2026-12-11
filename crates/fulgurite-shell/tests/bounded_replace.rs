//! **A bounded field that refuses an edit over a selection keeps the
//! selection** — M95/T95.5 (R-i-close-4).
//!
//! `insert` deleted the selection before `insert_str` could refuse, and
//! `compose` deleted it before calling `insert`, so on a full
//! `InlineText<N>` an edit that did not fit lost the selected text and
//! then reported no change: `TextInput<InlineText<6>>` holding "abcdef"
//! with "bc" selected answered `Preedit("wxyz")` false and `paste("wxyz")`
//! 0, and was left holding "adef". `paste`'s rustdoc promises all or
//! nothing ("a bounded storage takes all or nothing").
//!
//! Every edit path that replaces a selection is driven, on both editors:
//! a composition, a paste, and a typed key (a two-byte 'é' over a one-byte
//! selection of a full buffer). The other direction is in the same file:
//! an edit that fits after the selection is removed still replaces it.

use fulgurite::event::{Composition, Key, Mods};
use fulgurite::{App as DeriveApp, Event, InlineText, StaticTree};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct InUi {
    #[widget_id("f")]
    f: TextInput<InlineText<6>>,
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
    area: TextArea<InlineText<6>>,
}
#[derive(DeriveApp, Default)]
struct AreaApp {
    #[tree]
    ui: AreaUi,
}

/// What each editor answers, through one interface.
trait Field {
    fn text(&self) -> &str;
    fn sel(&self) -> Option<core::ops::Range<usize>>;
}

impl Field for Host<InApp> {
    fn text(&self) -> &str {
        self.app.ui.f.as_str()
    }
    fn sel(&self) -> Option<core::ops::Range<usize>> {
        self.app.ui.f.selection()
    }
}

impl Field for Host<AreaApp> {
    fn text(&self) -> &str {
        self.app.ui.area.as_str()
    }
    fn sel(&self) -> Option<core::ops::Range<usize>> {
        self.app.ui.area.selection()
    }
}

fn chord<A: fulgurite::App>(h: &mut Host<A>, mods: Mods, key: Key) {
    h.post(Event::Modifiers(mods));
    h.post(Event::Key { key, down: true });
    h.post(Event::Key { key, down: false });
    h.post(Event::Modifiers(Mods::NONE));
    h.pump();
}

/// "abcdef", focused, with `n` characters from offset 1 selected
/// rightwards (Home, Right, Shift+Right `n` times).
fn selected<A: fulgurite::App>(app: A, n: usize) -> Host<A>
where
    Host<A>: Field,
{
    let mut h: Host<A> = Host::new(app, 320, 120);
    h.pump();
    chord(&mut h, Mods::NONE, Key::Tab);
    assert!(h.input.focus.is_some(), "setup: Tab focused nothing");
    chord(&mut h, Mods::NONE, Key::Home);
    chord(&mut h, Mods::NONE, Key::Right);
    for _ in 0..n {
        chord(&mut h, Mods::SHIFT, Key::Right);
    }
    assert_eq!(h.text(), "abcdef", "setup: the field does not hold abcdef");
    assert_eq!(h.sel(), Some(1..1 + n), "setup: the selection is not 1..{}", 1 + n);
    h
}

fn input() -> InApp {
    let mut a = InApp::default();
    a.ui.f = TextInput::new("abcdef");
    a
}

fn area() -> AreaApp {
    let mut a = AreaApp::default();
    a.ui.area = TextArea::new("abcdef");
    a
}

/// Each refused edit, by name, with what it answered and what it left.
fn refused<A: fulgurite::App>(name: &str, app: impl Fn() -> A) -> Vec<String>
where
    Host<A>: Field,
{
    let mut bad = Vec::new();
    let mut check = |what: &str, answered: String, h: &Host<A>, sel: core::ops::Range<usize>| {
        println!("{name} {what}: answered {answered}, text {:?}, selection {:?}", h.text(), h.sel());
        if h.text() != "abcdef" || h.sel() != Some(sel.clone()) {
            bad.push(format!("{name} {what}: answered {answered}, left {:?} selection {:?}", h.text(), h.sel()));
        }
    };

    let mut h = selected(app(), 2);
    let took = h.compose(Composition::Preedit("wxyz", None));
    h.pump();
    check("Preedit(\"wxyz\") over \"bc\"", took.to_string(), &h, 1..3);

    let mut h = selected(app(), 2);
    let took = h.compose(Composition::Commit("wxyz"));
    h.pump();
    check("Commit(\"wxyz\") over \"bc\"", took.to_string(), &h, 1..3);

    let mut h = selected(app(), 2);
    let n = h.paste("wxyz");
    h.pump();
    check("paste(\"wxyz\") over \"bc\"", n.to_string(), &h, 1..3);

    let mut h = selected(app(), 1);
    h.post(Event::Text { ch: 'é' });
    h.pump();
    check("typed 'é' over \"b\"", "-".into(), &h, 1..2);
    bad
}

#[test]
fn a_refused_edit_keeps_the_selection() {
    let mut bad = refused("TextInput", input);
    bad.extend(refused("TextArea", area));
    assert!(bad.is_empty(), "a refused edit lost the selection: {bad:#?}");
}

/// The other direction: an edit that fits once the selection is gone
/// still replaces it, on a full buffer.
#[test]
fn an_edit_that_fits_still_replaces_the_selection() {
    let mut h = selected(input(), 2);
    assert_eq!(h.paste("xy"), 2);
    h.pump();
    assert_eq!(h.text(), "axydef");
    let mut h = selected(area(), 2);
    assert!(h.compose(Composition::Commit("xy")));
    h.pump();
    assert_eq!(h.text(), "axydef");
    let mut h = selected(input(), 2);
    h.post(Event::Text { ch: 'é' });
    h.pump();
    assert_eq!(h.text(), "aédef", "'é' over two bytes fits and did not replace them");
}
