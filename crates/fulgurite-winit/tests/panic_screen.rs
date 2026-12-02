//! **What the panic screen lets through, per event kind** — M91/T91.37.
//!
//! The window's failed branch (M36 §2.2) was inline in the event loop,
//! which no headless test reaches, so nothing pinned what it swallowed.
//! `fulgurite_winit::panic_screen` is that branch's decision as a pure
//! function: one test per kind the decision reads, and [`seen`] checked
//! on every kind a test can build (a `KeyEvent` cannot be built outside
//! winit, which is why the decision takes a digest).

use fulgurite::Key;
use fulgurite_winit::panic_screen::{seen, while_failed, Seen, WhileFailed};
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;

#[test]
fn a_close_closes() {
    assert_eq!(seen(&WindowEvent::CloseRequested), Seen::CloseRequested);
    assert_eq!(while_failed(Seen::CloseRequested), WhileFailed::Close);
}

#[test]
fn a_resize_and_a_redraw_draw_the_screen() {
    assert_eq!(seen(&WindowEvent::Resized(PhysicalSize::new(10, 10))), Seen::Resized);
    assert_eq!(seen(&WindowEvent::RedrawRequested), Seen::RedrawRequested);
    assert_eq!(while_failed(Seen::Resized), WhileFailed::Redraw);
    assert_eq!(while_failed(Seen::RedrawRequested), WhileFailed::Redraw);
}

#[test]
fn r_pressed_retries_and_nothing_else_does() {
    for c in ['r', 'R'] {
        assert_eq!(while_failed(Seen::Key { pressed: true, key: Some(Key::Char(c)) }), WhileFailed::Retry, "{c}");
        assert_eq!(
            while_failed(Seen::Key { pressed: false, key: Some(Key::Char(c)) }),
            WhileFailed::Swallow,
            "{c} released"
        );
    }
    for k in [Some(Key::Char('v')), Some(Key::Enter), Some(Key::Escape), None] {
        assert_eq!(while_failed(Seen::Key { pressed: true, key: k }), WhileFailed::Swallow, "{k:?}");
    }
}

#[test]
fn other_input_is_swallowed() {
    assert_eq!(seen(&WindowEvent::Focused(true)), Seen::Other);
    assert_eq!(while_failed(Seen::Other), WhileFailed::Swallow);
}

/// **M91/T91.37 (R-shell-host-2 / R-winit-2): window state the screen
/// must not swallow.** The window tracks the keyboard's modifiers and
/// its scale from these two events, and nothing re-reads either on
/// retry. Swallowed, a Ctrl released under the screen stayed held after
/// R ("v" pasted, "c" copied), and a window dragged to another monitor
/// kept laying out at the old scale. Both are state, not input: passing
/// them through queues nothing for the application.
#[test]
fn modifiers_and_scale_pass_through() {
    use winit::event::Modifiers;
    use winit::keyboard::ModifiersState;
    let mods = WindowEvent::ModifiersChanged(Modifiers::from(ModifiersState::empty()));
    assert_eq!(seen(&mods), Seen::ModifiersChanged, "setup: the digest");
    // ScaleFactorChanged carries a writer winit alone can build, so its
    // digest is read by the loop and only the decision is tested here.
    let (m, s) = (while_failed(Seen::ModifiersChanged), while_failed(Seen::ScaleFactorChanged));
    println!("while failed: ModifiersChanged -> {m:?}, ScaleFactorChanged -> {s:?} (want Pass, Pass)");
    assert_eq!(m, WhileFailed::Pass, "a modifier change under the panic screen was swallowed");
    assert_eq!(s, WhileFailed::Pass, "a scale change under the panic screen was swallowed");
}

/// R-h-close-31 (M94/T94.22, D7 -- built on the recommended answer, the
/// owner to confirm): R retries on any layout. On a Russian layout the
/// key marked R types 'к', so the digest the screen read from the
/// logical key alone never retried, and only `app.retry` could.
#[test]
fn r_retries_on_a_non_latin_layout() {
    use fulgurite_winit::panic_screen::seen_key;
    use winit::keyboard::{Key as WKey, KeyCode, PhysicalKey};
    let at = |logical: &str, code: KeyCode| seen_key(&WKey::Character(logical.into()), PhysicalKey::Code(code), true);
    for (name, logical, code) in [
        ("ru 'к' (the R key)", "\u{43a}", KeyCode::KeyR),
        ("el 'ρ' (the R key)", "\u{3c1}", KeyCode::KeyR),
        ("he 'ר' (the R key)", "\u{5e8}", KeyCode::KeyR),
        ("us 'r'", "r", KeyCode::KeyR),
        ("dvorak 'r' (the O key)", "r", KeyCode::KeyO),
    ] {
        assert_eq!(while_failed(at(logical, code)), WhileFailed::Retry, "{name} did not retry");
    }
    // The other direction: another key on a Russian layout, and a Latin
    // layout's own letter on the R key, do not retry.
    for (name, logical, code) in [
        ("ru 'р' (the H key)", "\u{440}", KeyCode::KeyH),
        ("dvorak 'p' (the R key)", "p", KeyCode::KeyR),
    ] {
        assert_eq!(while_failed(at(logical, code)), WhileFailed::Swallow, "{name} retried");
    }
    // A release still does nothing.
    let up = seen_key(&WKey::Character("\u{43a}".into()), PhysicalKey::Code(KeyCode::KeyR), false);
    assert_eq!(while_failed(up), WhileFailed::Swallow, "a released R retried");
}

/// **M95/T95.1 (R-i-platform-1): occlusion and the desktop's theme are
/// window state too.** T91.37 passed modifiers and scale through and
/// left these two swallowed; M94/T94.22 then gated every present on
/// `visible`, which only `Occluded(false)` sets back. So a window
/// covered when its panic screen went up never presented again — not
/// the screen, and after R not the application either (live on Xephyr,
/// presents stuck at 2 while the timer's ticks ran 18 → 35).
#[test]
fn occlusion_and_theme_are_not_swallowed() {
    use winit::window::Theme;
    for covered in [true, false] {
        let ev = WindowEvent::Occluded(covered);
        let got = while_failed(seen(&ev));
        println!("while failed: Occluded({covered}) -> {got:?} (want Pass)");
        assert_eq!(got, WhileFailed::Pass, "Occluded({covered}) under the panic screen was swallowed");
    }
    // The theme is the application's to hear and a failed session
    // refuses it, so the window holds it for the retry; the digest
    // carries which theme, so the window can.
    for (theme, dark) in [(Theme::Dark, true), (Theme::Light, false)] {
        let s = seen(&WindowEvent::ThemeChanged(theme));
        assert_eq!(s, Seen::ThemeChanged { dark }, "setup: the digest");
        let got = while_failed(s);
        println!("while failed: ThemeChanged({theme:?}) -> {got:?} (want Hold)");
        assert_eq!(got, WhileFailed::Hold, "ThemeChanged({theme:?}) under the panic screen was swallowed");
    }
    // The other direction: input the window does not keep is still
    // swallowed, so nothing piles up to replay on retry.
    assert_eq!(while_failed(seen(&WindowEvent::Focused(false))), WhileFailed::Swallow, "a focus change passed");
}
