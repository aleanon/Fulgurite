//! **Back and forward are the program's** — M104/T104.20 (issue #23,
//! `docs/plan-issues-m104.md`).
//!
//! A window posts `Event::Navigate` for a mouse's side buttons and the
//! keyboard's browser keys (`fulgurite_winit::translate`, whose tests hold
//! that half). This file holds the pump's half, under `Everything` and
//! `Boundaries<256>`: the request reaches `Program::on_navigate` with its
//! direction and reaches no node, so a focused text field keeps its text,
//! caret and focus, and the key hook hears nothing; a hook answering
//! `Ignored` leaves the pump unhandled; an open modal does not hold it
//! back; and a program with no hook is told nothing and changes nothing.

use fulgurite::event::PointerButton;
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::prelude::*;
use fulgurite::retain::Incremental;
use fulgurite::{Event, Key, Mods};
use fulgurite_shell::program::{application, KeyOutcome, Program};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::Modal;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct PanelUi {
    body: Label<&'static str>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("field")]
    field: TextInput<String>,
    #[widget_id("dialog")]
    dialog: Modal<PanelUi>,
}

#[derive(Default)]
struct Ran {
    /// Every direction `on_navigate` was handed (`true` is forward).
    heard: Vec<bool>,
    /// Every key `on_key` was handed.
    keys: Vec<(Key, Mods)>,
    /// Answer `Ignored`, as a history at its end would.
    ignore: bool,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    #[state]
    ran: Ran,
}

fn on_key(r: &mut Ran, key: Key, mods: Mods) -> KeyOutcome {
    r.keys.push((key, mods));
    KeyOutcome::Handled
}

fn with_hook() -> Program<App> {
    application(App::default).size(320, 200).on_key(on_key).on_navigate(|r: &mut Ran, forward: bool| {
        r.heard.push(forward);
        if r.ignore {
            KeyOutcome::Ignored
        } else {
            KeyOutcome::Handled
        }
    })
}

fn without_hook() -> Program<App> {
    application(App::default).size(320, 200).on_key(on_key)
}

type Hst<I> = Host<App, Incremental, I>;

fn field() -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "field").expect("#field")
}

/// Focus the field by a click and type "ab", so there is a caret and text
/// a stray arrow or edit would move.
fn focus_and_type<I: Invalidation>(h: &mut Hst<I>) {
    h.pump();
    let s = h.states[field()];
    h.post(Event::PointerDown { x: s.pos.x + 8.0, y: s.pos.y + s.size.h / 2.0, button: PointerButton::Left, clicks: 1 });
    h.post(Event::up(s.pos.x + 8.0, s.pos.y + s.size.h / 2.0));
    h.pump();
    assert_eq!(h.input.focus, Some(field() as u32), "setup: the field did not take focus");
    for c in ['a', 'b'] {
        h.post(Event::Key { key: Key::Char(c), down: true });
        h.post(Event::Text { ch: c });
        h.post(Event::Key { key: Key::Char(c), down: false });
    }
    h.pump();
    assert_eq!(h.app.ui.field.as_str(), "ab", "setup: the field did not type");
    h.app.ran.keys.clear();
}

fn navigate<I: Invalidation>(h: &mut Hst<I>, forward: bool) -> bool {
    h.post(Event::Navigate { forward });
    h.pump()
}

fn back_and_forward<I: Invalidation>(name: &str) {
    let mut h: Hst<I> = with_hook().host();
    focus_and_type(&mut h);
    let caret = h.app.ui.field.caret();

    // Accept: both directions reach the hook, in order, and nothing else.
    let took = [navigate(&mut h, false), navigate(&mut h, true)];
    let heard = h.app.ran.heard.clone();
    println!(
        "[{name}] back, forward with the field focused: handled {took:?} (want [true, true]), on_navigate {heard:?} (want [false, true]), \
         on_key {:?} (want []), text {:?} caret {} (want \"ab\" {caret}), focus {:?}",
        h.app.ran.keys,
        h.app.ui.field.as_str(),
        h.app.ui.field.caret(),
        h.input.focus
    );
    assert_eq!(heard, vec![false, true], "on_navigate was not handed both requests");
    assert_eq!(took, [true, true], "a request the hook handled was not counted as handled");
    assert!(h.app.ran.keys.is_empty(), "a navigation request reached on_key");
    assert_eq!(h.app.ui.field.as_str(), "ab", "a navigation request edited the focused field");
    assert_eq!(h.app.ui.field.caret(), caret, "a navigation request moved the focused field's caret");
    assert_eq!(h.input.focus, Some(field() as u32), "a navigation request moved focus");

    // An `Ignored` answer is not handled.
    h.app.ran.ignore = true;
    let took = navigate(&mut h, false);
    println!("[{name}] back answered Ignored: handled {took} (want false)");
    assert!(!took, "a request the hook ignored was counted as handled");
    h.app.ran.ignore = false;

    // Accept, with a modal open: it does not hold the request back.
    // Opened from outside a handler, so marked by hand: `Boundaries`
    // re-lays only what is marked.
    assert!(h.app.ui.dialog.open(), "setup: the modal did not open");
    h.invalidate_all();
    h.pump();
    assert!(h.open_overlays() > 0, "setup: the modal is not an open overlay");
    let before = h.app.ran.heard.len();
    navigate(&mut h, true);
    let got = &h.app.ran.heard[before..];
    println!("[{name}] forward under an open modal: on_navigate {got:?} (want [true]), modal open {}", h.app.ui.dialog.open);
    assert_eq!(got, [true], "an open modal held the request back");
    assert!(h.app.ui.dialog.open, "a navigation request closed the modal");
}

fn no_hook<I: Invalidation>(name: &str) {
    let mut h: Hst<I> = without_hook().host();
    focus_and_type(&mut h);
    let caret = h.app.ui.field.caret();
    let took = [navigate(&mut h, false), navigate(&mut h, true)];
    println!(
        "[{name}] back, forward with no hook: handled {took:?} (want [false, false]), on_key {:?}, text {:?}",
        h.app.ran.keys,
        h.app.ui.field.as_str()
    );
    assert_eq!(took, [false, false], "a request with no hook was counted as handled");
    assert!(h.app.ran.heard.is_empty() && h.app.ran.keys.is_empty(), "a request with no hook reached a hook");
    assert_eq!((h.app.ui.field.as_str(), h.app.ui.field.caret()), ("ab", caret), "a request with no hook edited the field");
    assert_eq!(h.input.focus, Some(field() as u32), "a request with no hook moved focus");
}

#[test]
fn back_and_forward_reach_the_program_and_no_node_everything() {
    back_and_forward::<Everything>("Everything");
}

#[test]
fn back_and_forward_reach_the_program_and_no_node_boundaries() {
    back_and_forward::<Boundaries<256>>("Boundaries<256>");
}

#[test]
fn with_no_hook_a_request_changes_nothing_everything() {
    no_hook::<Everything>("Everything");
}

#[test]
fn with_no_hook_a_request_changes_nothing_boundaries() {
    no_hook::<Boundaries<256>>("Boundaries<256>");
}
