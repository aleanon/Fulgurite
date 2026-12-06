//! **Key text arrives whole** — M45/T45.0 item 10, for R10-F8
//! (`docs/plan-text-correctness.md` §1.4).
//!
//! winit's `KeyEvent::text` can carry more than one character: a dead key
//! followed by a letter it cannot combine with (`^` then `a` on Windows's
//! US-International layout delivers `"^a"`), a decomposed accent, a flag,
//! an Indic conjunct from a layout that commits one per key. The
//! translation took the first non-control character and dropped the rest.
//!
//! Driven through `keys::deliver_key` — the function the window's event
//! handler calls for every `KeyboardInput` — into a real `Local` session,
//! under the window's default invalidation (`Boundaries`), so a string
//! that arrived but was never laid out is a failure here too.

use fulgurite::prelude::*;
use fulgurite::{Color, Event, Key, Mods};
use fulgurite_shell::session::{Local, Crashing, Session};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_winit::keys::deliver_key;
use fulgurite_winit::translate::keyboard;
use winit::keyboard::{Key as WKey, NamedKey};

/// The physical key, where it cannot matter: an ASCII or named logical
/// key is never replaced by its physical one (M94/T94.9).
const UNIDENTIFIED: winit::keyboard::PhysicalKey =
    winit::keyboard::PhysicalKey::Unidentified(winit::keyboard::NativeKeyCode::Unidentified);

#[derive(StaticTree, Default)]
#[widget(row, spacing = 4.0)]
struct Ui {
    #[widget_id("field")]
    field: TextInput,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const FIELD: usize = 1;

fn session() -> Local<App, Crashing> {
    let mut s = Local::from_host(Host::new(App::default(), 600, 60), "", Color(255, 255, 255, 255), Crashing);
    fulgurite_shell::fonts::lend(&mut s);
    s.frame(0.0, 600, 60);
    assert!(deliver_key(&mut s, &WKey::Named(NamedKey::Tab), UNIDENTIFIED, None, true, Mods::NONE), "setup: Tab reached nothing");
    s.frame(0.0, 600, 60);
    assert_eq!(s.host.input.focus, Some(FIELD as u32), "setup: Tab did not focus the field");
    s
}

/// One key press whose text is `text`, then a frame. Returns the value
/// and the field's width before and after.
fn press(text: &str) -> (String, f32, f32) {
    let mut s = session();
    let before = s.host.states[FIELD].size.w;
    let label: WKey = WKey::Character(text.into());
    deliver_key(&mut s, &label, UNIDENTIFIED, Some(text), true, Mods::NONE);
    deliver_key(&mut s, &label, UNIDENTIFIED, None, false, Mods::NONE);
    s.frame(0.0, 600, 60);
    s.frame(0.0, 600, 60);
    (s.host.app.ui.field.as_str().to_owned(), before, s.host.states[FIELD].size.w)
}

#[test]
fn multi_character_key_text_reaches_the_field_whole() {
    let cases = ["^a", "e\u{301}", "\u{1f1f3}\u{1f1f4}", "\u{915}\u{94d}\u{937}"];
    let mut whole = 0;
    for t in cases {
        let (v, w0, w1) = press(t);
        let ok = v == t && w1 > w0;
        println!("{t:?}: field holds {v:?} ({} of {} chars), width {w0} -> {w1} | bound: whole and wider -> {ok}", v.chars().count(), t.chars().count());
        whole += ok as usize;
    }
    println!("whole {whole} / {} (bound {})", cases.len(), cases.len());
    assert_eq!(whole, cases.len(), "{} of {} multi-character key texts arrived whole", whole, cases.len());
}

/// **The accept direction**: a single character still goes through
/// `Event::Text`, so recorded sessions do not change.
#[test]
fn a_single_character_is_still_an_event_text() {
    let t = keyboard(&WKey::Character("a".into()), UNIDENTIFIED, Some("a"), true, Mods::NONE);
    let evs: Vec<Event> = t.iter().collect();
    println!("trace for \"a\": {evs:?}");
    assert!(evs.contains(&Event::Text { ch: 'a' }), "a single 'a' did not produce Event::Text");
    assert!(evs.contains(&Event::Key { key: Key::Char('a'), down: true }));
    let (v, w0, w1) = press("a");
    println!("\"a\": field holds {v:?}, width {w0} -> {w1}");
    assert_eq!(v, "a");
}

// ---- M98/T98.5 (R-m-platform-1): a focus loss forgets held keys ------
//
// winit's Wayland back end sends no key release when keyboard focus
// leaves the window (its `Leave` sends only an empty `ModifiersChanged`),
// so an Enter held as focus left stayed held in M57/A10's latch, and the
// first whole Enter after focus came back read as an auto-repeat and
// activated nothing. `keys::window_focus` is what the window's handler
// calls for every `WindowEvent::Focused`; driven here as it is there,
// with the Enter's release never delivered, as on Wayland.

mod focus_loss {
    use super::UNIDENTIFIED;
    use fulgurite::event::EventCtx;
    use fulgurite::prelude::*;
    use fulgurite::{Color, Mods};
    use fulgurite_shell::session::{Crashing, Local, Session};
    use fulgurite_shell::Host;
    use fulgurite_widgets::prelude::*;
    use fulgurite_winit::keys::{deliver_key, window_focus};
    use winit::keyboard::{Key as WKey, NamedKey};

    #[derive(StaticTree, Default)]
    #[widget(row, spacing = 4.0)]
    struct Ui {
        #[widget_id("go")]
        go: Button<App>,
    }

    #[derive(DeriveApp, Default)]
    struct App {
        #[tree]
        ui: Ui,
        presses: u32,
    }

    fn key(s: &mut Local<App, Crashing>, k: NamedKey, down: bool) {
        deliver_key(s, &WKey::Named(k), UNIDENTIFIED, None, down, Mods::NONE);
        s.frame(0.0, 300, 60);
    }

    #[test]
    fn an_enter_held_as_focus_left_is_not_held_when_it_returns() {
        let mut app = App::default();
        app.ui.go.label = "Go";
        app.ui.go.on_click = Some(|a: &mut App, _: &EventCtx| a.presses += 1);
        let mut s = Local::from_host(Host::new(app, 300, 60), "", Color(255, 255, 255, 255), Crashing);
        fulgurite_shell::fonts::lend(&mut s);
        s.frame(0.0, 300, 60);
        key(&mut s, NamedKey::Tab, true);
        key(&mut s, NamedKey::Tab, false);
        assert!(s.host.input.focus.is_some(), "setup: Tab focused nothing");
        key(&mut s, NamedKey::Enter, true);
        let first = s.host.app.presses;
        assert_eq!(first, 1, "setup: an Enter down did not activate the focused button");
        // Focus leaves with Enter down, and its release never comes.
        window_focus(&mut s, false);
        window_focus(&mut s, true);
        key(&mut s, NamedKey::Enter, true);
        key(&mut s, NamedKey::Enter, false);
        println!(
            "Enter down, focus lost and back with no release, then a whole Enter: presses {} (want 2), held {:#04b}",
            s.host.app.presses, s.host.input.held
        );
        assert_eq!(s.host.app.presses, 2, "the whole Enter after focus came back read as an auto-repeat");
    }
}
