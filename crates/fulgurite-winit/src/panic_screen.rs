//! **What a window does with an event while M36's panic screen is up** —
//! `docs/plan-panic-recovery.md` §2.2, extracted into a pure function by
//! M91/T91.37 so each event kind can be tested without a window.
//!
//! The screen draws the report and runs no application code, so the
//! loop's failed branch lets only a few events through: a close closes,
//! a resize or a redraw draws the screen again, and **R** retries. **A
//! modifier or scale change passes** to the ordinary handler (M91/T91.37):
//! it is the window's state. The modifier change updates the modifiers
//! the window holds (a failed session refuses the post, and its retry
//! empties the queue), and R hands the host those as
//! `Event::Modifiers`, which runs no handler. Everything else is
//! swallowed, so no input piles up in the queue to replay into the
//! application on retry.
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
    /// The keyboard's modifiers changed.
    ModifiersChanged,
    /// The window's scale factor changed (a move to another monitor).
    ScaleFactorChanged,
    /// A key went down or up, translated as the loop translates it.
    Key {
        /// Pressed, not released.
        pressed: bool,
        /// [`crate::translate::latin_key`]'s answer (M94/T94.22, D7).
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
    /// Handle it as an unfailed window would.
    Pass,
}

/// Digest a window event for [`while_failed`].
pub fn seen(event: &WindowEvent) -> Seen {
    match event {
        WindowEvent::CloseRequested => Seen::CloseRequested,
        WindowEvent::Resized(_) => Seen::Resized,
        WindowEvent::RedrawRequested => Seen::RedrawRequested,
        WindowEvent::ModifiersChanged(_) => Seen::ModifiersChanged,
        WindowEvent::ScaleFactorChanged { .. } => Seen::ScaleFactorChanged,
        // A press X11 synthesises on focus-in is not R pressed (M94/T94.22).
        e @ WindowEvent::KeyboardInput { .. } if crate::translate::is_synthetic_press(e) => Seen::Other,
        WindowEvent::KeyboardInput { event, .. } => {
            seen_key(&event.logical_key, event.physical_key, event.state == ElementState::Pressed)
        }
        _ => Seen::Other,
    }
}

/// [`seen`]'s digest of a key, from its logical and physical keys: a
/// `KeyEvent` cannot be built outside winit, so this is the half a test
/// reaches.
///
/// **The physical R retries on any layout** (M94/T94.22, R-h-close-31,
/// D7: the recommended answer, built; the owner to confirm). The key
/// marked R types 'к' on a Russian layout, so the logical key alone
/// never retried there; a character outside ASCII falls back to the
/// physical key's US character, as D2 does for shortcuts. A Latin layout
/// keeps its own letters: Dvorak's R retries wherever it sits.
pub fn seen_key(logical: &winit::keyboard::Key, physical: winit::keyboard::PhysicalKey, pressed: bool) -> Seen {
    Seen::Key { pressed, key: crate::translate::latin_key(logical, physical) }
}

/// The failed branch's decision.
pub fn while_failed(seen: Seen) -> WhileFailed {
    match seen {
        Seen::CloseRequested => WhileFailed::Close,
        Seen::Resized | Seen::RedrawRequested => WhileFailed::Redraw,
        Seen::Key { pressed: true, key: Some(fulgurite::Key::Char('r' | 'R')) } => WhileFailed::Retry,
        // **The window's own state, kept current** (M91/T91.37,
        // R-shell-host-2 / R-winit-2). Nothing re-reads either on retry:
        // swallowed, a Ctrl released under the screen stayed held after
        // R, and a move to another monitor kept the old scale.
        Seen::ModifiersChanged | Seen::ScaleFactorChanged => WhileFailed::Pass,
        Seen::Key { .. } | Seen::Other => WhileFailed::Swallow,
    }
}
