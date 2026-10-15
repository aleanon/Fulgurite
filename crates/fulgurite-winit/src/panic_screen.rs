//! **What a window does with an event while M36's panic screen is up** —
//! `docs/plan-panic-recovery.md` §2.2, extracted into a pure function by
//! M91/T91.37 so each event kind can be tested without a window.
//!
//! The screen draws the report and runs no application code, so the
//! loop's failed branch lets only a few events through: a close closes,
//! a resize or a redraw draws the screen again, and **R** retries.
//! Everything else is swallowed, so nothing piles up in the queue to
//! replay into the application on retry.
//!
//! The loop digests a `WindowEvent` with [`seen`] and asks
//! [`while_failed`]; the two are split because a `KeyEvent` cannot be
//! built outside winit, and the decision is what needs testing.

use winit::event::{ElementState, WindowEvent};

/// The part of a `WindowEvent` the decision reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// The window's close button.
    CloseRequested,
    /// The surface was resized.
    Resized,
    /// The platform asked for a frame.
    RedrawRequested,
    /// A key went down or up, translated as the loop translates it.
    Key {
        /// Pressed, not released.
        pressed: bool,
        /// [`crate::translate::key_of`]'s answer.
        key: Option<fulgurite::Key>,
    },
    /// Anything else.
    Other,
}

/// What the failed branch does with an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhileFailed {
    /// Close the window.
    Close,
    /// Draw the screen again.
    Redraw,
    /// Clear the failure (R) and ask for a frame.
    Retry,
    /// Drop it.
    Swallow,
}

/// Digest a window event for [`while_failed`].
pub fn seen(event: &WindowEvent) -> Seen {
    match event {
        WindowEvent::CloseRequested => Seen::CloseRequested,
        WindowEvent::Resized(_) => Seen::Resized,
        WindowEvent::RedrawRequested => Seen::RedrawRequested,
        WindowEvent::KeyboardInput { event, .. } => Seen::Key {
            pressed: event.state == ElementState::Pressed,
            key: crate::translate::key_of(&event.logical_key),
        },
        _ => Seen::Other,
    }
}

/// The failed branch's decision.
pub fn while_failed(seen: Seen) -> WhileFailed {
    match seen {
        Seen::CloseRequested => WhileFailed::Close,
        Seen::Resized | Seen::RedrawRequested => WhileFailed::Redraw,
        Seen::Key { pressed: true, key: Some(fulgurite::Key::Char('r' | 'R')) } => WhileFailed::Retry,
        Seen::Key { .. } | Seen::Other => WhileFailed::Swallow,
    }
}
