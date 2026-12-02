//! **A space typed into a focused text field is the field's** —
//! M94/T94.8 (R-h-shell-3, `docs/results-review-282f4ac4.md`).
//!
//! M90/T90.5 withheld a typed `Key::Char` from the accelerators and
//! `Program::on_key` while a node with a caret holds focus, because a
//! field takes the character's `Event::Text` and declines its key, so the
//! unconsumed press went on to the application: typing `s` ran an `s`
//! shortcut. A space is its own variant, `Key::Space`, and was not in
//! that set, so an application binding Space (play/pause, a toggle) fired
//! on every space typed into a field. Ported from the review's probe
//! (`target/review-probes/shell/probe/tests/space_hook.rs`).
//!
//! Both directions, under `Everything` and `Boundaries<256>`: with the
//! field focused, typing "a b" reaches neither the menu's Space
//! accelerator nor `on_key`; with nothing focused, Space runs the
//! accelerator; and Ctrl+Space in the focused field is a shortcut, offered
//! to `on_key` as before.

use fulgurite::event::PointerButton;
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::menu::{MenuEntry, MenuMask, MenuSection};
use fulgurite::prelude::*;
use fulgurite::retain::Incremental;
use fulgurite::{Event, Key, Mods};
use fulgurite_shell::program::{application, KeyOutcome, Program};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

const PLAY: u32 = 9;
const MEDIA: [MenuEntry; 1] = [MenuEntry::new("Play", PLAY).accel(Key::Space, Mods::NONE)];
const SECTIONS: [MenuSection; 1] = [MenuSection { title: "Media", entries: &MEDIA }];

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("field")]
    field: TextInput<String>,
}

#[derive(Default)]
struct Ran {
    /// Every id `on_menu` was handed.
    menu: Vec<u32>,
    /// Every key `on_key` was handed.
    keys: Vec<(Key, Mods)>,
    /// Play disabled, so an unowned Space goes on to `on_key`.
    play_off: bool,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    #[state]
    ran: Ran,
}

fn program() -> Program<App> {
    application(App::default)
        .size(320, 120)
        .menu(&SECTIONS, |r: &Ran| MenuMask::ALL.with(0, !r.play_off))
        .on_menu(|r: &mut Ran, id: u32| {
            r.menu.push(id);
            KeyOutcome::Handled
        })
        .on_key(|r: &mut Ran, key: Key, mods: Mods| {
            r.keys.push((key, mods));
            KeyOutcome::Handled
        })
}

type Hst<I> = Host<App, Incremental, I>;

fn field() -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "field").expect("#field")
}

/// A key typed as a keyboard delivers it: the press, its text, the release.
fn type_key<I: Invalidation>(h: &mut Hst<I>, key: Key, ch: char) {
    h.post(Event::Key { key, down: true });
    h.post(Event::Text { ch });
    h.post(Event::Key { key, down: false });
    h.pump();
}

fn space_in_a_field<I: Invalidation>(name: &str) {
    let mut h: Hst<I> = program().host();
    h.pump();

    // Accept: nothing focused, Space is the application's accelerator.
    assert_eq!(h.input.focus, None, "setup: something is focused");
    h.post(Event::Key { key: Key::Space, down: true });
    h.post(Event::Key { key: Key::Space, down: false });
    h.pump();
    let (menu, keys) = (h.app.ran.menu.clone(), h.app.ran.keys.len());
    println!("[{name}] Space, nothing focused: on_menu {menu:?} (want [{PLAY}]), on_key {keys} (want 0)");
    assert_eq!(menu, vec![PLAY], "Space with nothing focused did not run its accelerator");
    assert_eq!(keys, 0, "Space with nothing focused reached on_key as well");

    // Focus the field.
    let s = h.states[field()];
    h.post(Event::PointerDown { x: s.pos.x + 8.0, y: s.pos.y + s.size.h / 2.0, button: PointerButton::Left, clicks: 1 });
    h.post(Event::up(s.pos.x + 8.0, s.pos.y + s.size.h / 2.0));
    h.pump();
    assert_eq!(h.input.focus, Some(field() as u32), "setup: the field did not take focus");

    // Refuse: typing "a b" into it offers the application nothing.
    for (k, c) in [(Key::Char('a'), 'a'), (Key::Space, ' '), (Key::Char('b'), 'b')] {
        type_key(&mut h, k, c);
    }
    let text = h.app.ui.field.as_str().to_owned();
    let (menu, keys) = (h.app.ran.menu.len(), h.app.ran.keys.clone());
    let spaces = keys.iter().filter(|(k, _)| *k == Key::Space).count();
    println!("[{name}] \"a b\" into the focused field: text {text:?}, on_menu {menu} (want 1, unchanged), on_key Space {spaces} (want 0), all {keys:?}");
    assert_eq!(text, "a b", "setup: the field did not type \"a b\"");
    assert_eq!(menu, 1, "a space typed into a field ran the Space accelerator");
    assert_eq!(spaces, 0, "a space typed into a field reached on_key");
    assert!(keys.is_empty(), "a key typed into a field reached on_key");

    // Refuse, with the accelerator disabled: the same space reaches no
    // `on_key` either (the probe's leg).
    h.app.ran.play_off = true;
    type_key(&mut h, Key::Space, ' ');
    let text = h.app.ui.field.as_str().to_owned();
    let spaces = h.app.ran.keys.iter().filter(|(k, _)| *k == Key::Space).count();
    println!("[{name}] a space with Play disabled: text {text:?}, on_key Space {spaces} (want 0)");
    assert_eq!(text, "a b ", "setup: the field did not type the space");
    assert_eq!(spaces, 0, "a space typed into a field reached on_key");

    // Accept: Ctrl+Space in the field is a shortcut, not typing.
    h.post(Event::Modifiers(Mods::CTRL));
    h.post(Event::Key { key: Key::Space, down: true });
    h.post(Event::Key { key: Key::Space, down: false });
    h.post(Event::Modifiers(Mods::NONE));
    h.pump();
    let keys = h.app.ran.keys.clone();
    println!("[{name}] Ctrl+Space in the field: on_key {keys:?} (want one Ctrl+Space)");
    assert_eq!(keys, vec![(Key::Space, Mods::CTRL)], "Ctrl+Space in a field was not offered to on_key");
    assert_eq!(h.app.ui.field.as_str(), "a b ", "Ctrl+Space typed into the field");
}

#[test]
fn a_space_typed_into_a_field_is_the_fields_everything() {
    space_in_a_field::<Everything>("Everything");
}

#[test]
fn a_space_typed_into_a_field_is_the_fields_boundaries() {
    space_in_a_field::<Boundaries<256>>("Boundaries<256>");
}
