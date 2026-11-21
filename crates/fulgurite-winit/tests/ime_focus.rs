//! **The input method follows focus** — M92/T92.52 (R-g-desk-4,
//! R-g-mob-4).
//!
//! The window called `set_ime_allowed(true)` once at open and never
//! again, so an active engine could compose over a focused button and a
//! phone asked for its keyboard at launch. What is tested is **the calls
//! the window makes**, through a recorder standing in for the window
//! ([`ImeWindow`]) and the function the window calls after every frame
//! ([`Ime::place`]), over a real `Local` session whose focus is moved by
//! Tab, as a user moves it. The session's own answer (`caret_rect`) was
//! already right and is not what this checks.

use std::cell::RefCell;

use fulgurite::prelude::*;
use fulgurite::{Color, Event, Key};
use fulgurite_shell::session::{Crashing, Local, Session};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_winit::ime::{Ime, ImeWindow};

#[derive(StaticTree, Default)]
#[widget(row, spacing = 4.0)]
struct Ui {
    #[widget_id("first")]
    first: Button<App>,
    #[widget_id("field")]
    field: TextInput,
    #[widget_id("second")]
    second: Button<App>,
    #[widget_id("locked")]
    locked: TextInput,
}

#[derive(DeriveApp)]
struct App {
    #[tree]
    ui: Ui,
}

impl Default for App {
    fn default() -> Self {
        let mut ui = Ui::default();
        ui.first.label = "one";
        ui.second.label = "two";
        ui.locked.read_only = true;
        ui.locked.set_str("fixed");
        App { ui }
    }
}

/// Every call the window would have made, in order.
#[derive(Default)]
struct Recorder {
    allowed: RefCell<Vec<bool>>,
    areas: RefCell<u32>,
}

impl ImeWindow for Recorder {
    fn set_ime_allowed(&self, allowed: bool) {
        self.allowed.borrow_mut().push(allowed);
    }
    fn set_ime_cursor_area(&self, _: [f32; 4]) {
        *self.areas.borrow_mut() += 1;
    }
}

const W: u32 = 600;
const H: u32 = 60;

fn tab(s: &mut Local<App, Crashing>) {
    s.post(Event::Key { key: Key::Tab, down: true });
    s.post(Event::Key { key: Key::Tab, down: false });
    s.frame(0.0, W, H);
}

/// The id of the node focused now, by its table position.
fn focused(s: &Local<App, Crashing>) -> Option<u32> {
    s.host.input.focus
}

#[test]
fn the_input_method_is_allowed_exactly_while_a_text_field_has_focus() {
    let host: Host<App> = Host::new(App::default(), W, H);
    let mut s = Local::from_host(host, "", Color(255, 255, 255, 255), Crashing);
    fulgurite_shell::fonts::lend(&mut s);
    s.frame(0.0, W, H);
    let rec = Recorder::default();
    let mut ime = Ime::default();
    // The window opens, and then places after its first frame.
    ime.open(&rec);
    ime.place(&mut s, &rec);
    let at_open = rec.allowed.borrow().clone();
    // Nodes 1..=4 are the two buttons and the two fields, in order.
    let mut seen = Vec::new();
    for (want, what) in [(1, "first button"), (2, "field"), (3, "second button"), (4, "read-only field")] {
        tab(&mut s);
        let f = focused(&s);
        assert_eq!(f, Some(want), "setup: Tab did not focus the {what} (node {want}); focus is {f:?}");
        ime.place(&mut s, &rec);
        seen.push((what, ime.allowed(), rec.allowed.borrow().clone()));
    }
    for (what, allowed, calls) in &seen {
        println!("focus on the {what}: last sent {allowed:?}, calls so far {calls:?}");
    }
    let calls = rec.allowed.borrow().clone();
    println!("at open {at_open:?}; every call {calls:?} (want [false, true, false]); areas placed {}", rec.areas.borrow());
    assert_eq!(at_open, vec![false], "the window allowed an input method with nothing focused");
    assert_eq!(seen[0].1, Some(false), "a focused button left the input method allowed");
    assert_eq!(seen[1].1, Some(true), "a focused text field did not allow the input method");
    assert_eq!(seen[2].1, Some(false), "focus leaving the field for a button did not disallow the input method");
    // **The read-only field, both ways** (as current behaviour): it has no
    // caret, so it is not offered the input method, and nothing is sent.
    assert_eq!(seen[3].1, Some(false), "a read-only field was offered the input method");
    assert_eq!(calls, vec![false, true, false], "the window's calls were not one per change");
    assert_eq!(*rec.areas.borrow(), 1, "the caret area was placed other than once, for the one editable field");
}

/// **Between two fields the composition is reset** (M91/T91.27) on a
/// desktop: allowed stays true, so the reset is the only call. Not on a
/// phone, where it would drop and raise the keyboard.
#[test]
fn moving_between_two_fields_resets_the_composition_on_a_desktop_only() {
    #[derive(StaticTree, Default)]
    #[widget(row, spacing = 4.0)]
    struct Two {
        a: TextInput,
        b: TextInput,
    }
    #[derive(DeriveApp, Default)]
    struct TwoApp {
        #[tree]
        ui: Two,
    }
    let host: Host<TwoApp> = Host::new(TwoApp::default(), W, H);
    let mut s = Local::from_host(host, "", Color(255, 255, 255, 255), Crashing);
    fulgurite_shell::fonts::lend(&mut s);
    s.frame(0.0, W, H);
    let rec = Recorder::default();
    let mut ime = Ime::default();
    ime.open(&rec);
    for _ in 0..2 {
        s.post(Event::Key { key: Key::Tab, down: true });
        s.post(Event::Key { key: Key::Tab, down: false });
        s.frame(0.0, W, H);
        ime.place(&mut s, &rec);
    }
    let calls = rec.allowed.borrow().clone();
    println!("open, field a, field b: {calls:?}");
    let want = if fulgurite_winit::ime::RESET_BETWEEN_FIELDS { vec![false, true, false, true] } else { vec![false, true] };
    assert_eq!(calls, want);
}
