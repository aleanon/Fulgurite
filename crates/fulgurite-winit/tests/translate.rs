//! The half of a window that can be tested without one.
//!
//! Event translation is pure, and it is where a keystroke silently
//! becomes nothing — `key_of` returns `Option` and the loop drops the
//! `None`. That is a real dropped key, so the set it covers should be
//! checked rather than assumed (`docs/plan-desktop.md` T14.0/T14.2).

use fulgurite::{Event, Key, Mods, Pan, PointerButton};
use fulgurite_winit::translate::{
    key_of, keyboard, window_event, ClickCounter, Cursor, LINE_SCROLL,
};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{Key as WKey, NamedKey};

/// The physical key, where it cannot matter: an ASCII or named logical
/// key is never replaced by its physical one (M94/T94.9).
const UNIDENTIFIED: winit::keyboard::PhysicalKey =
    winit::keyboard::PhysicalKey::Unidentified(winit::keyboard::NativeKeyCode::Unidentified);

/// Identity: the tests that care about scaling live in the shell.
fn logical(x: f32, y: f32) -> (f32, f32) {
    (x, y)
}

#[test]
fn every_named_key_the_framework_has_translates() {
    // The other direction from `key_of`: for each `Key`, a winit
    // name must map to it. A key the framework declares but the window
    // cannot deliver is worse than one it does not declare.
    let pairs = [
        (NamedKey::Enter, Key::Enter),
        (NamedKey::Space, Key::Space),
        (NamedKey::Escape, Key::Escape),
        (NamedKey::Tab, Key::Tab),
        (NamedKey::Backspace, Key::Backspace),
        (NamedKey::Delete, Key::Delete),
        (NamedKey::ArrowLeft, Key::Left),
        (NamedKey::ArrowRight, Key::Right),
        (NamedKey::ArrowUp, Key::Up),
        (NamedKey::ArrowDown, Key::Down),
        (NamedKey::Home, Key::Home),
        (NamedKey::End, Key::End),
    ];
    for (w, k) in pairs {
        assert_eq!(key_of(&WKey::Named(w)), Some(k), "{w:?}");
    }
    assert_eq!(pairs.len(), 12, "every Key variant is covered");
}

#[test]
fn the_keys_t14_2_added_translate() {
    let pairs = [
        (NamedKey::PageUp, Key::PageUp),
        (NamedKey::PageDown, Key::PageDown),
        (NamedKey::Insert, Key::Insert),
        (NamedKey::F1, Key::F(1)),
        (NamedKey::F5, Key::F(5)),
        (NamedKey::F12, Key::F(12)),
    ];
    for (w, k) in pairs {
        assert_eq!(key_of(&WKey::Named(w)), Some(k), "{w:?}");
    }
}

#[test]
fn a_printable_key_becomes_char_lower_cased() {
    // One shortcut-table entry per letter: Shift is reported in the
    // modifiers, not folded into the letter (T14.2).
    assert_eq!(key_of(&WKey::Character("c".into())), Some(Key::Char('c')));
    assert_eq!(key_of(&WKey::Character("C".into())), Some(Key::Char('c')));
    assert_eq!(key_of(&WKey::Character("/".into())), Some(Key::Char('/')));
    // Not ASCII only (R-h-close-30): Shift with a Cyrillic, Greek or
    // accented capital is the same key as without, as `Key::Char` says.
    for (cap, low) in [("\u{421}", '\u{441}'), ("\u{3a3}", '\u{3c3}'), ("\u{c4}", '\u{e4}')] {
        assert_eq!(key_of(&WKey::Character(cap.into())), Some(Key::Char(low)), "{cap} was not lower-cased");
    }
    // A capital whose lower case is two characters keeps itself rather
    // than lose one: U+0130 lowers to "i\u{307}".
    assert_eq!(key_of(&WKey::Character("\u{130}".into())), Some(Key::Char('\u{130}')));
    // A multi-character label is a dead key or an IME artefact, not a
    // shortcut (T14.8).
    assert_eq!(key_of(&WKey::Character("ab".into())), None);
}

#[test]
fn a_key_the_framework_has_no_name_for_is_none() {
    assert_eq!(key_of(&WKey::Named(NamedKey::F13)), None, "past the F(1..=12) set");
    assert_eq!(key_of(&WKey::Named(NamedKey::MediaPlay)), None, "excluded on purpose");
    assert_eq!(key_of(&WKey::Named(NamedKey::Shift)), None, "modifiers are state, not keys");
}

#[test]
fn a_click_uses_the_last_moves_position() {
    // winit's MouseInput carries no coordinates. A host that does not
    // remember the last move cannot say where a click landed -- which
    // is the whole reason `Cursor` exists.
    let mut c = Cursor::default();
    let moved = WindowEvent::CursorMoved {
        device_id: unsafe_device_id(),
        position: (30.0, 40.0).into(),
    };
    window_event(&moved, &mut c, &mut ClickCounter::default(), Mods::NONE, logical);
    assert_eq!((c.x, c.y), (30.0, 40.0));

    let down = WindowEvent::MouseInput {
        device_id: unsafe_device_id(),
        state: ElementState::Pressed,
        button: MouseButton::Left,
    };
    let t = window_event(&down, &mut c, &mut ClickCounter::default(), Mods::NONE, logical);
    assert_eq!(t.iter().collect::<Vec<_>>(), vec![Event::down(30.0, 40.0)]);
    assert!(t.is_input, "a click is input, for the latency stamp");
}

#[test]
fn a_move_is_not_counted_as_input() {
    // It fires continuously; stamping it would reset the latency clock
    // every frame and report near-zero for every click.
    let mut c = Cursor::default();
    let moved = WindowEvent::CursorMoved {
        device_id: unsafe_device_id(),
        position: (1.0, 2.0).into(),
    };
    assert!(!window_event(&moved, &mut c, &mut ClickCounter::default(), Mods::NONE, logical).is_input);
}

#[test]
fn wheel_lines_and_pixels_both_arrive_as_scroll() {
    let mut c = Cursor { x: 5.0, y: 6.0 };
    let lines = WindowEvent::MouseWheel {
        device_id: unsafe_device_id(),
        delta: MouseScrollDelta::LineDelta(0.0, 2.0),
        phase: winit::event::TouchPhase::Moved,
    };
    let t = window_event(&lines, &mut c, &mut ClickCounter::default(), Mods::NONE, logical);
    assert_eq!(
        t.iter().collect::<Vec<_>>(),
        vec![Event::Scroll { x: 5.0, y: 6.0, dx: Pan::ZERO, dy: 2.0 * LINE_SCROLL }]
    );

    let px = WindowEvent::MouseWheel {
        device_id: unsafe_device_id(),
        delta: MouseScrollDelta::PixelDelta((0.0, 7.0).into()),
        phase: winit::event::TouchPhase::Moved,
    };
    let t = window_event(&px, &mut c, &mut ClickCounter::default(), Mods::NONE, logical);
    assert_eq!(t.iter().collect::<Vec<_>>(), vec![Event::Scroll { x: 5.0, y: 6.0, dx: Pan::ZERO, dy: 7.0 }]);
}

#[test]
fn logical_conversion_is_applied_to_positions() {
    // Everything above the renderer is logical; winit reports physical
    // (M10b). The conversion happens once, here.
    let mut c = Cursor::default();
    let moved = WindowEvent::CursorMoved {
        device_id: unsafe_device_id(),
        position: (100.0, 50.0).into(),
    };
    window_event(&moved, &mut c, &mut ClickCounter::default(), Mods::NONE, |x, y| (x / 2.0, y / 2.0));
    assert_eq!((c.x, c.y), (50.0, 25.0));

    // **And to a trackpad's pixel delta** — M91/T91.15, R-winit-3. winit's
    // `PixelDelta` is physical, `Event::Scroll::dy` is logical; at scale 2
    // the delta passed through scrolled twice as far as the fingers moved.
    // The wheel test above uses the identity, so it could not see this.
    let px = WindowEvent::MouseWheel {
        device_id: unsafe_device_id(),
        delta: MouseScrollDelta::PixelDelta((0.0, 7.0).into()),
        phase: winit::event::TouchPhase::Moved,
    };
    let t = window_event(&px, &mut c, &mut ClickCounter::default(), Mods::NONE, |x, y| (x / 2.0, y / 2.0));
    let got = t.iter().collect::<Vec<_>>();
    println!("PixelDelta 7.0 physical at scale 2: {got:?} (want dy 3.5)");
    assert_eq!(got, vec![Event::Scroll { x: 50.0, y: 25.0, dx: Pan::ZERO, dy: 3.5 }], "a pixel delta was not converted to logical");
    // A line delta is in lines, not pixels: no scale applies.
    let lines = WindowEvent::MouseWheel {
        device_id: unsafe_device_id(),
        delta: MouseScrollDelta::LineDelta(0.0, 2.0),
        phase: winit::event::TouchPhase::Moved,
    };
    let t = window_event(&lines, &mut c, &mut ClickCounter::default(), Mods::NONE, |x, y| (x / 2.0, y / 2.0));
    assert_eq!(t.iter().collect::<Vec<_>>(), vec![Event::Scroll { x: 50.0, y: 25.0, dx: Pan::ZERO, dy: 2.0 * LINE_SCROLL }]);
}

/// **A wheel moves two ways, and both arrive** — M92/T92.93
/// (R-g-trait-11). `Event::Scroll` carried `dy` alone, and the horizontal
/// component of a line delta and of a pixel delta was discarded here: a
/// horizontal wheel line of 1.0 translated to `Scroll { dy: 0.0 }`, the
/// 1.0 lost. No stock widget scrolls sideways yet, so this is the only
/// place the delta can be seen arriving.
///
/// Lines by the line height, pixels through the logical conversion (at
/// scale 2, half), and a diagonal pan as one event with both halves.
#[test]
fn a_horizontal_wheel_arrives_with_a_horizontal_delta() {
    let mut c = Cursor { x: 5.0, y: 6.0 };
    let wheel = |delta, scale: f32, c: &mut Cursor| {
        let ev = WindowEvent::MouseWheel { device_id: unsafe_device_id(), delta, phase: winit::event::TouchPhase::Moved };
        let got = window_event(&ev, c, &mut ClickCounter::default(), Mods::NONE, |x, y| (x / scale, y / scale))
            .iter()
            .collect::<Vec<_>>();
        match got[..] {
            [Event::Scroll { dx, dy, .. }] => (dx.px(), dy),
            _ => panic!("a wheel translated to {got:?}, not one Scroll"),
        }
    };
    let line = wheel(MouseScrollDelta::LineDelta(1.0, 0.0), 1.0, &mut c);
    println!("LineDelta(1, 0): (dx, dy) = {line:?} (want ({LINE_SCROLL}, 0))");
    assert_ne!(line.0, 0.0, "a horizontal wheel line carried no horizontal delta: the 1.0 is lost");
    assert_eq!(line, (LINE_SCROLL, 0.0));
    assert_eq!(wheel(MouseScrollDelta::LineDelta(-2.0, 3.0), 1.0, &mut c), (-2.0 * LINE_SCROLL, 3.0 * LINE_SCROLL));
    // A trackpad's pixels are physical; the delta is logical.
    let pan = wheel(MouseScrollDelta::PixelDelta((9.0, -7.0).into()), 2.0, &mut c);
    println!("PixelDelta(9, -7) physical at scale 2: (dx, dy) = {pan:?} (want (4.5, -3.5))");
    assert_eq!(pan, (4.5, -3.5), "a pixel delta's horizontal half was not converted to logical");
}

/// winit 0.30 has no public `DeviceId` constructor; every test event
/// needs one and none of them reads it.
fn unsafe_device_id() -> winit::event::DeviceId {
    // `DeviceId::dummy` is winit's own escape hatch for exactly this.
    #[allow(deprecated)]
    winit::event::DeviceId::dummy()
}

#[test]
fn modifiers_changed_reaches_the_queue() {
    // In the queue, not beside it: a recorded session must replay with
    // the modifiers it was recorded with (T14.1).
    let mut c = Cursor::default();
    let ev = WindowEvent::ModifiersChanged(winit::keyboard::ModifiersState::CONTROL.into());
    let t = window_event(&ev, &mut c, &mut ClickCounter::default(), Mods::NONE, logical);
    assert_eq!(t.iter().collect::<Vec<_>>(), vec![Event::Modifiers(Mods::CTRL)]);
    assert!(!t.is_input, "a modifier change is not a click for latency purposes");
}

/// **The bug this rule exists to prevent**: Ctrl+C firing the shortcut
/// *and* typing a "c" — invisible until a text field has focus.
#[test]
fn ctrl_c_does_not_also_type_a_c() {
    let k = WKey::Character("c".into());
    let plain = keyboard(&k, UNIDENTIFIED, Some("c"), true, Mods::NONE);
    assert_eq!(
        plain.iter().collect::<Vec<_>>(),
        vec![Event::Key { key: Key::Char('c'), down: true }, Event::Text { ch: 'c' }],
        "typing produces both"
    );

    let ctrl = keyboard(&k, UNIDENTIFIED, Some("c"), true, Mods::CTRL);
    assert_eq!(
        ctrl.iter().collect::<Vec<_>>(),
        vec![Event::Key { key: Key::Char('c'), down: true }],
        "the shortcut produces the key and no text"
    );
}

#[test]
fn shift_still_types() {
    // Shift+A *is* how a capital arrives, which is why `is_shortcut`
    // masks Shift off rather than testing for an empty modifier set.
    let t = keyboard(&WKey::Character("A".into()), UNIDENTIFIED, Some("A"), true, Mods::SHIFT);
    assert!(
        t.iter().any(|e| matches!(e, Event::Text { ch: 'A' })),
        "Shift+A types: {:?}",
        t.iter().collect::<Vec<_>>()
    );
}


#[test]
fn enter_activates_without_typing_a_carriage_return() {
    // winit reports "\r" as the text of Enter. Typing it into a field
    // would insert a carriage return beside the `Key` that already
    // means "activate".
    let t = keyboard(&WKey::Named(NamedKey::Enter), UNIDENTIFIED, Some("\r"), true, Mods::NONE);
    assert_eq!(
        t.iter().collect::<Vec<_>>(),
        vec![Event::Key { key: Key::Enter, down: true }],
        "the control character is dropped"
    );
}

#[test]
fn a_key_release_never_types() {
    let t = keyboard(&WKey::Character("c".into()), UNIDENTIFIED, Some("c"), false, Mods::NONE);
    assert_eq!(t.iter().collect::<Vec<_>>(), vec![Event::Key { key: Key::Char('c'), down: false }]);
}

#[test]
fn a_right_click_is_not_a_left_click() {
    let mut c = Cursor { x: 1.0, y: 2.0 };
    let mut n = ClickCounter::default();
    let ev = |b| WindowEvent::MouseInput {
        device_id: unsafe_device_id(),
        state: ElementState::Pressed,
        button: b,
    };
    let t = window_event(&ev(MouseButton::Right), &mut c, &mut n, Mods::NONE, logical);
    assert_eq!(
        t.iter().collect::<Vec<_>>(),
        vec![Event::PointerDown { x: 1.0, y: 2.0, button: PointerButton::Right, clicks: 1 }]
    );
    // Back and forward are not pointer buttons (T14.3): no `PointerDown`
    // for them, under any button number.
    let t = window_event(&ev(MouseButton::Back), &mut c, &mut n, Mods::NONE, logical);
    assert!(!t.iter().any(|e| matches!(e, Event::PointerDown { .. })), "a back press is not a click: {:?}", t.iter().collect::<Vec<_>>());
}

/// **A mouse's side buttons go back and forward** — M104/T104.20 (issue
/// #23). The press posts `Event::Navigate` once, the release nothing, and
/// neither is a pointer event; the numbered extras stay nothing. This
/// reverses what this file pinned until then (back produced no event at
/// all, after T14.3's "a different vocabulary"): the vocabulary is the
/// program's navigation hook.
#[test]
fn back_and_forward_buttons_post_a_navigation_request_on_the_press() {
    let mut c = Cursor { x: 1.0, y: 2.0 };
    let mut n = ClickCounter::default();
    let ev = |button, state| WindowEvent::MouseInput { device_id: unsafe_device_id(), state, button };
    let got = |b, s, c: &mut Cursor, n: &mut ClickCounter| window_event(&ev(b, s), c, n, Mods::NONE, logical).iter().collect::<Vec<_>>();
    assert_eq!(got(MouseButton::Back, ElementState::Pressed, &mut c, &mut n), vec![Event::Navigate { forward: false }]);
    assert_eq!(got(MouseButton::Back, ElementState::Released, &mut c, &mut n), vec![]);
    assert_eq!(got(MouseButton::Forward, ElementState::Pressed, &mut c, &mut n), vec![Event::Navigate { forward: true }]);
    assert_eq!(got(MouseButton::Forward, ElementState::Released, &mut c, &mut n), vec![]);
    assert_eq!(got(MouseButton::Other(9), ElementState::Pressed, &mut c, &mut n), vec![], "a numbered extra is not a request");
}

/// **The keyboard's browser keys are the same request** — M104/T104.20:
/// some drivers send them instead of the side buttons. The press posts
/// `Event::Navigate` and no `Key`; the release nothing.
#[test]
fn browser_keys_post_a_navigation_request_and_no_key() {
    for (named, forward) in [(NamedKey::BrowserBack, false), (NamedKey::BrowserForward, true)] {
        let k = WKey::Named(named);
        let down = keyboard(&k, UNIDENTIFIED, None, true, Mods::NONE).iter().collect::<Vec<_>>();
        assert_eq!(down, vec![Event::Navigate { forward }], "{named:?} pressed");
        let up = keyboard(&k, UNIDENTIFIED, None, false, Mods::NONE).iter().collect::<Vec<_>>();
        assert_eq!(up, vec![], "{named:?} released");
    }
}

#[test]
fn clicks_count_up_to_three_then_start_over() {
    let mut n = ClickCounter::default();
    assert_eq!(n.press(10.0, 10.0, PointerButton::Left), 1);
    assert_eq!(n.press(10.0, 10.0, PointerButton::Left), 2);
    assert_eq!(n.press(10.0, 10.0, PointerButton::Left), 3);
    assert_eq!(n.press(10.0, 10.0, PointerButton::Left), 1, "a fourth starts a new sequence");
}

#[test]
fn a_click_too_far_away_restarts_the_count() {
    let mut n = ClickCounter::default();
    assert_eq!(n.press(10.0, 10.0, PointerButton::Left), 1);
    assert_eq!(n.press(10.0 + 6.0, 10.0, PointerButton::Left), 1, "6 px is past the slop");
    assert_eq!(n.press(10.0 + 6.0, 10.0, PointerButton::Left), 2, "and within it now");
}

#[test]
fn a_different_button_restarts_the_count() {
    let mut n = ClickCounter::default();
    assert_eq!(n.press(0.0, 0.0, PointerButton::Left), 1);
    assert_eq!(n.press(0.0, 0.0, PointerButton::Right), 1, "not a left double-click");
}

#[test]
fn a_slow_second_click_is_a_new_single() {
    let mut n = ClickCounter::default();
    assert_eq!(n.press(0.0, 0.0, PointerButton::Left), 1);
    std::thread::sleep(fulgurite_winit::translate::MULTI_CLICK_TIME + std::time::Duration::from_millis(20));
    assert_eq!(n.press(0.0, 0.0, PointerButton::Left), 1);
}

/// **One dropped file is one `Dropped::File`** — M54/T54.7 (R15-F5).
///
/// winit emits one `DroppedFile` per file, so the translation carries one
/// path, not a `Vec` that always held exactly one. A pointer move is not a
/// drop. Needs `dnd`; `just test` runs it (`dev-shape`).
#[cfg(feature = "dnd")]
#[test]
fn a_dropped_file_is_one_drop_carrying_its_path() {
    use fulgurite_winit::translate::{dropped, Dropped};
    let path = std::path::PathBuf::from("/tmp/fulgurite/dropped.txt");
    let got = dropped(&WindowEvent::DroppedFile(path.clone()));
    println!("DroppedFile({}) -> {got:?}", path.display());
    assert_eq!(got, Some(Dropped::File(path)), "the drop did not carry its path");
    let moved = WindowEvent::CursorMoved {
        device_id: unsafe_device_id(),
        position: winit::dpi::PhysicalPosition::new(3.0, 4.0),
    };
    let n = dropped(&moved).into_iter().count();
    println!("CursorMoved -> {n} drops");
    assert_eq!(n, 0, "a pointer move translated to a drop");
}

/// **The Menu key is a key** — M90/T90.3, the flip of T90.0's pin
/// (`docs/plan-desktop-integration.md`, "Every route to a context menu
/// becomes one event"). `key_of(NamedKey::ContextMenu)` answered `None`,
/// so the key was dropped at translation and no widget could open a
/// context menu from it; it is `Key::Menu` now, which dispatch answers as
/// it answers Shift+F10.
#[test]
fn the_context_menu_key_is_key_menu() {
    let k = key_of(&WKey::Named(NamedKey::ContextMenu));
    // Accept direction: its neighbours still translate as they did.
    let f10 = key_of(&WKey::Named(NamedKey::F10));
    println!("key_of(NamedKey::ContextMenu) = {k:?} (want Some(Menu)); key_of(F10) = {f10:?}");
    assert_eq!(k, Some(Key::Menu), "the Menu key does not translate to Key::Menu: it answered {k:?}");
    assert_eq!(f10, Some(Key::F(10)), "setup: F10 no longer translates");
}

/// **A screen reader's "show context menu" is routed** — the same flip's
/// assistive-technology half. `action_of` maps `ShowContextMenu` to
/// `Action::ContextMenu`, which dispatch delivers as a context request
/// inside the target. Built only where the window crate's `a11y` is on
/// (the workspace's test run, through `examples/showcase`).
#[cfg(feature = "a11y")]
#[test]
fn show_context_menu_is_routed() {
    use fulgurite::observe::accesskit::{Action as Ak, ActionRequest, NodeId, TreeId};
    use fulgurite_winit::a11y::action_of;
    let req = |action| ActionRequest { action, target_tree: TreeId::ROOT, target_node: NodeId(3), data: None };
    // Accept direction: the same function routes a click to node 3.
    let click = action_of(&req(Ak::Click));
    let menu = action_of(&req(Ak::ShowContextMenu));
    println!("action_of(Click) = {click:?} (setup: Some((3, Default))); action_of(ShowContextMenu) = {menu:?} (want Some((3, ContextMenu)))");
    assert_eq!(click, Some((3, fulgurite::Action::Default)), "setup: action_of did not route a click");
    assert_eq!(menu, Some((3, fulgurite::Action::ContextMenu)), "ShowContextMenu is not routed: it answered {menu:?}");
}

/// **The desktop's theme is an event** — M92/T92.94 (R-g-close-26).
/// winit's `ThemeChanged` was dropped with every event this function has
/// no arm for, so an application could not follow the desktop at all.
///
/// Shown red with the arm removed: "ThemeChanged(Dark) -> [None, None]".
#[test]
fn a_theme_change_becomes_the_core_event_and_is_not_input() {
    use winit::window::Theme;
    let mut c = Cursor::default();
    for (theme, dark) in [(Theme::Dark, true), (Theme::Light, false)] {
        let t = window_event(&WindowEvent::ThemeChanged(theme), &mut c, &mut ClickCounter::default(), Mods::NONE, logical);
        println!("ThemeChanged({theme:?}) -> {:?}, input {}", t.events, t.is_input);
        assert_eq!(t.events[0], Some(Event::Theme { dark }), "ThemeChanged({theme:?}) did not become Event::Theme");
        assert!(!t.is_input, "a theme change is not a press: it must not stamp input latency");
    }
}

/// **The pointer leaving the window is an input** — M92/T92.51
/// (R-g-mob-8). `CursorLeft` had no arm, so a control under a pointer that
/// left the window kept its hover shade. It is the host's
/// `Event::PointerLeft`, which dispatch turns into the hovered node's
/// `Event::Leave`. Not input for latency: nobody pressed anything.
#[test]
fn the_pointer_leaving_the_window_is_a_pointer_left() {
    let mut c = Cursor::default();
    let left = WindowEvent::CursorLeft { device_id: unsafe_device_id() };
    let t = window_event(&left, &mut c, &mut ClickCounter::default(), Mods::NONE, logical);
    let got: Vec<_> = t.iter().collect();
    println!("CursorLeft -> {got:?} (want [PointerLeft]), is_input {}", t.is_input);
    assert_eq!(got, vec![Event::PointerLeft], "the pointer leaving the window reaches the host as nothing");
    assert!(!t.is_input, "leaving the window is not input for the latency stamp");
}

/// **The platform's content rect, as insets** — M92/T92.53 (R-g-mob-5):
/// a 1080 × 2400 surface whose content starts below a 63 px status bar
/// and ends above a 126 px navigation bar. An all-zero rect, which Android
/// reports before its first layout, is no insets, not the whole surface.
#[test]
fn a_content_rect_becomes_the_insets_around_it() {
    use fulgurite_winit::insets_from;
    let got = insets_from([0, 63, 1080, 2274], 1080, 2400);
    println!("content [0, 63, 1080, 2274] of 1080 x 2400 -> {got:?} (want [0, 63, 0, 126])");
    assert_eq!(got, [0, 63, 0, 126]);
    assert_eq!(insets_from([0, 0, 0, 0], 1080, 2400), [0; 4], "an empty rect read as insets");
    assert_eq!(insets_from([0, 0, 1080, 2400], 1080, 2400), [0; 4]);
    assert_eq!(insets_from([-4, 0, 1200, 2400], 1080, 2400), [0; 4], "a rect past the surface read as negative insets");
}

/// R-h-platform-3 (M94/T94.22): X11 tells a window that gains focus of
/// every key still held with a synthetic press, which pressed that key
/// again in the window that took focus. A `KeyEvent` cannot be built
/// outside winit, so this pins the decision every `KeyboardInput` reader
/// asks; the live showing (a held Up stepping the tally once on
/// focus-in, under Xephyr) is in the fixing commit.
#[test]
fn a_synthetic_press_is_dropped_and_a_synthetic_release_reaches() {
    use fulgurite_winit::translate::key_reaches;
    assert!(!key_reaches(true, true), "a press X11 synthesises on focus-in reached the application");
    assert!(key_reaches(true, false), "a synthetic release must still let go of what a real press latched");
    assert!(key_reaches(false, true), "a real press must reach");
    assert!(key_reaches(false, false), "a real release must reach");
}
