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
