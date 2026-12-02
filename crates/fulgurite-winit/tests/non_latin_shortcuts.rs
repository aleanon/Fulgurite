//! **Shortcuts on a non-Latin layout read the physical key** — M94/T94.9
//! (R-h-platform-1, `docs/results-review-282f4ac4.md`; owner decision D2,
//! `docs/plan-review-fixes-282f4ac4.md` §4).
//!
//! winit's `logical_key` is the active layout's keysym, so with a
//! Russian, Greek or Hebrew layout Ctrl plus the physical C key arrives as
//! `Character("с")` (Cyrillic), and every comparison against a Latin
//! letter missed: no copy, cut or paste, no Ctrl accelerator, no Ctrl+A.
//! On D2, when Ctrl, Alt or Super is held and the logical key is not
//! ASCII, the key is read from the physical key instead; text entry keeps
//! the logical key.
//!
//! Ported from the review's probe (`target/review-probes/platform/layout`,
//! `ru 'с' -> None`) as a translate-level table, then driven end to end
//! through `keys::deliver_key` and `keys::clipboard_shortcut` -- the two
//! functions the window's handler calls, in its order -- into a real
//! `Local` session built by `Program::host`. The live xkb leg (a real `ru`
//! group under Xephyr) is a measurement, not a gate.

use fulgurite::{Key, Mods};
use fulgurite_winit::keys::{clipboard_decision, Clip, Os, Shortcut};
use fulgurite_winit::translate::shortcut_key;
use winit::keyboard::{Key as WKey, KeyCode, PhysicalKey};

struct Row {
    name: &'static str,
    logical: &'static str,
    physical: KeyCode,
    mods: Mods,
    want: Key,
}

fn table() -> Vec<Row> {
    use KeyCode::*;
    let (ctrl, none) = (Mods::CTRL, Mods::NONE);
    vec![
        // The probe's four layouts, the physical C key with Ctrl held.
        Row { name: "us 'c', Ctrl", logical: "c", physical: KeyC, mods: ctrl, want: Key::Char('c') },
        Row { name: "ru 'с', Ctrl", logical: "\u{441}", physical: KeyC, mods: ctrl, want: Key::Char('c') },
        Row { name: "el 'ψ', Ctrl", logical: "\u{3c8}", physical: KeyC, mods: ctrl, want: Key::Char('c') },
        Row { name: "he 'ב', Ctrl", logical: "\u{5d1}", physical: KeyC, mods: ctrl, want: Key::Char('c') },
        // Every shortcut modifier, and Shift beside one.
        Row { name: "ru 'ы', Alt", logical: "\u{44b}", physical: KeyS, mods: Mods::ALT, want: Key::Char('s') },
        Row { name: "ru 'ф', Super", logical: "\u{444}", physical: KeyA, mods: Mods::META, want: Key::Char('a') },
        Row { name: "ru 'С', Ctrl+Shift", logical: "\u{421}", physical: KeyC, mods: ctrl.with(Mods::SHIFT), want: Key::Char('c') },
        Row { name: "ru '.', Ctrl (the / key)", logical: ".", physical: Slash, mods: ctrl, want: Key::Char('.') },
        Row { name: "ru 'ю', Ctrl (the . key)", logical: "\u{44e}", physical: Period, mods: ctrl, want: Key::Char('.') },
        Row { name: "fr 'é', Ctrl (the 2 key)", logical: "\u{e9}", physical: Digit2, mods: ctrl, want: Key::Char('2') },
        // Refuse: the logical key stands.
        Row { name: "de 'z', Ctrl (the Y key)", logical: "z", physical: KeyY, mods: ctrl, want: Key::Char('z') },
        Row { name: "ru 'с', no modifier", logical: "\u{441}", physical: KeyC, mods: none, want: Key::Char('\u{441}') },
        // Shift alone is not a shortcut modifier: the layout's own
        // character, lower-cased as `Key::Char` says (R-h-close-30).
        Row { name: "ru 'С', Shift alone", logical: "\u{421}", physical: KeyC, mods: Mods::SHIFT, want: Key::Char('\u{441}') },
        Row { name: "ru 'ё', Ctrl, no Latin key", logical: "\u{451}", physical: IntlBackslash, mods: ctrl, want: Key::Char('\u{451}') },
    ]
}

#[test]
fn a_shortcut_on_a_non_latin_layout_reads_the_physical_key() {
    let mut wrong = 0;
    for r in table() {
        let got = shortcut_key(&WKey::Character(r.logical.into()), PhysicalKey::Code(r.physical), r.mods);
        let ok = got == Some(r.want);
        println!("{:<28} got {:<22} want {:<22} {}", r.name, format!("{got:?}"), format!("{:?}", Some(r.want)), if ok { "ok" } else { "WRONG" });
        wrong += !ok as usize;
    }
    println!("wrong {wrong} / {} (bound 0)", table().len());
    assert_eq!(wrong, 0, "{wrong} shortcut keys differ from the table");
}

/// The probe's own figure: the clipboard decision for the physical C key
/// with Ctrl held, on a focused field with a selection.
#[test]
fn ctrl_c_copies_on_every_layout() {
    let mut copies = 0;
    let layouts = [("us", "c"), ("ru", "\u{441}"), ("el", "\u{3c8}"), ("he", "\u{5d1}")];
    for (layout, ch) in layouts {
        let key = shortcut_key(&WKey::Character(ch.into()), PhysicalKey::Code(KeyCode::KeyC), Mods::CTRL);
        let d = clipboard_decision(Shortcut { mods: Mods::CTRL, key, focused: true, selection: true, clipboard: true, os: Os::Other });
        println!("{layout} {ch:?} -> {d:?} (want Some(Copy))");
        copies += (d == Some(Clip::Copy)) as usize;
    }
    println!("copies {copies} / {} (bound {})", layouts.len(), layouts.len());
    assert_eq!(copies, layouts.len(), "Ctrl+C did not copy on {} of {} layouts", layouts.len() - copies, layouts.len());
}

// ---- end to end, through the window's two functions ---------------------

mod session {
    use fulgurite::event::PointerButton;
    use fulgurite::menu::{MenuEntry, MenuMask, MenuSection};
    use fulgurite::prelude::*;
    use fulgurite::{Event, Key, Mods};
    use fulgurite_shell::program::{application, KeyOutcome, Program};
    use fulgurite_shell::session::{Crashing, Local};
    use fulgurite_widgets::prelude::*;
    use fulgurite_winit::keys::{clipboard_shortcut, deliver_key, ClipText, Os};
    use fulgurite_winit::translate::shortcut_key;
    use winit::keyboard::{Key as WKey, KeyCode, PhysicalKey};

    const SAVE: u32 = 2;
    const FILE: [MenuEntry; 1] = [MenuEntry::new("Save", SAVE).accel(Key::Char('s'), Mods::CTRL)];
    const SECTIONS: [MenuSection; 1] = [MenuSection { title: "File", entries: &FILE }];

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 8.0)]
    struct Ui {
        #[widget_id("field")]
        field: TextInput<String>,
    }

    #[derive(Default)]
    struct Ran {
        ids: Vec<u32>,
    }

    #[derive(DeriveApp, Default)]
    struct App {
        #[tree]
        ui: Ui,
        #[state]
        ran: Ran,
    }

    fn program() -> Program<App> {
        application(App::default).size(400, 120).menu(&SECTIONS, |_: &Ran| MenuMask::ALL).on_menu(|r: &mut Ran, id: u32| {
            r.ids.push(id);
            KeyOutcome::Handled
        })
    }

    struct Fake(Option<String>);
    impl ClipText for Fake {
        fn read(&mut self) -> Option<String> {
            self.0.clone()
        }
        fn write(&mut self, text: &str) {
            self.0 = Some(text.to_owned());
        }
    }

    /// One key as the window handles it on a Russian layout: the
    /// clipboard shortcut first, then `deliver_key` for the press and the
    /// release when that did not consume it. Returns whether the
    /// clipboard consumed it.
    fn key(s: &mut Local<App, Crashing>, clip: &mut Fake, logical: &str, physical: KeyCode, text: Option<&str>, mods: Mods) -> bool {
        let (logical, physical) = (WKey::Character(logical.into()), PhysicalKey::Code(physical));
        s.host.post(Event::Modifiers(mods));
        s.host.pump();
        let consumed = clipboard_shortcut(s, shortcut_key(&logical, physical, mods), mods, Os::Other, clip);
        if !consumed {
            deliver_key(s, &logical, physical, text, true, mods);
            deliver_key(s, &logical, physical, None, false, mods);
        }
        s.host.post(Event::Modifiers(Mods::NONE));
        s.host.pump();
        consumed
    }

    #[test]
    fn a_russian_layout_types_cyrillic_and_its_shortcuts_act() {
        let mut s: Local<App, Crashing> = Local::from_program(program(), Crashing);
        fulgurite_shell::fonts::lend(&mut s);
        s.host.pump();
        let mut clip = Fake(None);
        let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "field").expect("#field");
        let st = s.host.states[i];
        let (x, y) = (st.pos.x + 6.0, st.pos.y + st.size.h / 2.0);
        s.host.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 });
        s.host.post(Event::up(x, y));
        s.host.pump();
        assert_eq!(s.host.input.focus, Some(i as u32), "setup: the field did not take focus");

        // Accept: typing keeps the logical key, so 'с' types 'с'.
        key(&mut s, &mut clip, "\u{441}", KeyCode::KeyC, Some("\u{441}"), Mods::NONE);
        key(&mut s, &mut clip, "\u{44b}", KeyCode::KeyS, Some("\u{44b}"), Mods::NONE);
        let text = s.host.app.ui.field.as_str().to_owned();
        println!("typed 'с', 'ы' with no modifier: field {text:?} (want \"сы\"), on_menu {:?} (want [])", s.host.app.ran.ids);
        assert_eq!(text, "\u{441}\u{44b}", "a Cyrillic letter typed with no modifier did not type itself");
        assert!(s.host.app.ran.ids.is_empty(), "typing 'ы' ran Save");

        // A widget shortcut: Ctrl+A as 'ф' over the physical A key.
        key(&mut s, &mut clip, "\u{444}", KeyCode::KeyA, None, Mods::CTRL);
        let selected = s.host.copy().map(str::to_owned);
        println!("Ctrl+'ф' (physical A): selection {selected:?} (want Some(\"сы\"))");
        assert_eq!(selected.as_deref(), Some("\u{441}\u{44b}"), "Ctrl+A on a Russian layout did not select all");

        // The clipboard: Ctrl+C as 'с' over the physical C key.
        let consumed = key(&mut s, &mut clip, "\u{441}", KeyCode::KeyC, None, Mods::CTRL);
        println!("Ctrl+'с' (physical C): consumed {consumed} (want true), clipboard {:?} (want Some(\"сы\"))", clip.0);
        assert!(consumed, "Ctrl+C on a Russian layout was not a copy");
        assert_eq!(clip.0.as_deref(), Some("\u{441}\u{44b}"), "Ctrl+C on a Russian layout copied nothing");

        // An accelerator: Ctrl+S as 'ы' over the physical S key.
        key(&mut s, &mut clip, "\u{44b}", KeyCode::KeyS, None, Mods::CTRL);
        let ids = s.host.app.ran.ids.clone();
        println!("Ctrl+'ы' (physical S): on_menu {ids:?} (want [{SAVE}]); field {:?} (want \"сы\")", s.host.app.ui.field.as_str());
        assert_eq!(ids, vec![SAVE], "Ctrl+S on a Russian layout did not run Save");
        assert_eq!(s.host.app.ui.field.as_str(), "\u{441}\u{44b}", "a shortcut typed into the field");
    }
}
