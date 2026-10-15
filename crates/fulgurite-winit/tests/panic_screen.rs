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
