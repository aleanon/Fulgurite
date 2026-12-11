//! **The input method follows focus** — M92/T92.52 (R-g-desk-4,
//! R-g-mob-4).
//!
//! The window called `set_ime_allowed(true)` once, when it opened, and
//! never said otherwise. On a desktop that let an active composing engine
//! (IBus, fcitx) capture a shortcut typed at a button into a composition;
//! on Android and iOS, where winit answers `true` with the soft keyboard,
//! it asked for the keyboard at launch in an application with nothing to
//! type into, and nothing put it away.
//!
//! The session already knew the answer: [`Session::caret_rect`] is `Some`
//! exactly when the focused node takes text, and `None` for a button, for
//! nothing focused and for a read-only field. What was wrong was the call.
//! [`Ime`] holds **what was last sent** and sends again only on a change,
//! through [`ImeWindow`], so a test can record every call a window would
//! have made: `tests/ime_focus.rs`.

use fulgurite_shell::session::Session;

/// What [`Ime`] asks of a window: winit's two input-method calls. A trait
/// so a test can stand a recorder in for the window (`tests/ime_focus.rs`).
pub trait ImeWindow {
    /// winit's `Window::set_ime_allowed`.
    fn set_ime_allowed(&self, allowed: bool);
    /// winit's `Window::set_ime_cursor_area`, from a rect in physical
    /// pixels, `[x0, y0, x1, y1]`.
    fn set_ime_cursor_area(&self, area: [f32; 4]);
}

impl ImeWindow for winit::window::Window {
    fn set_ime_allowed(&self, allowed: bool) {
        winit::window::Window::set_ime_allowed(self, allowed);
    }
    fn set_ime_cursor_area(&self, r: [f32; 4]) {
        winit::window::Window::set_ime_cursor_area(
            self,
            winit::dpi::PhysicalPosition::new(r[0] as f64, r[1] as f64),
            winit::dpi::PhysicalSize::new((r[2] - r[0]).max(1.0) as f64, (r[3] - r[1]).max(1.0) as f64),
        );
    }
}

/// **What a winit input-method event asks of the session** — M100/T100.31
/// (R-o-platform-2): the composition step it is, or `None` for
/// `Ime::Enabled`, which composes nothing. The window's `WindowEvent::Ime`
/// arm is this and a [`Session::compose`] call, so a test can feed it an
/// event no input method on the test machine would send
/// (`tests/ime_cursor.rs`).
pub fn composition_of(ime: &winit::event::Ime) -> Option<fulgurite::event::Composition<'_>> {
    use fulgurite::event::Composition;
    use winit::event::Ime;
    match ime {
        Ime::Preedit(text, cursor) => Some(Composition::Preedit(text, *cursor)),
        Ime::Commit(text) => Some(Composition::Commit(text)),
        Ime::Disabled => Some(Composition::Cancel),
        Ime::Enabled => None,
    }
}

/// **Whether the input method is wanted**: the focused node takes text.
/// The whole decision, as a function, so it is not a constant somewhere
/// in a window's open path again.
pub fn ime_wanted(accepts_text: bool) -> bool {
    accepts_text
}

/// **Whether focus moving from one text field to another resets the
/// input method** (M91/T91.27): disabling and enabling it drops a
/// composition the field focus left did not commit. **Not on Android or
/// iOS**, where disabling hides the soft keyboard and enabling shows it,
/// so the reset is the keyboard dropping and rising between two fields.
pub const RESET_BETWEEN_FIELDS: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// One window's input-method state: what was last sent, and the caret
/// area and focus that were last placed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ime {
    allowed: Option<bool>,
    area: Option<[f32; 4]>,
    focus: Option<u32>,
}

impl Ime {
    /// What was last sent to `set_ime_allowed`: `None` before the window
    /// opened. `app.diagnostics` publishes it as `ime_allowed`.
    pub fn allowed(&self) -> Option<bool> {
        self.allowed
    }

    /// The caret area last passed to `set_ime_cursor_area`, physical
    /// pixels (M80/T80.5) — `app.imeArea`.
    pub fn area(&self) -> Option<[f32; 4]> {
        self.area
    }

    /// Forget the area: a panic screen has no caret (M36). winit has no
    /// call that clears one, so nothing is sent.
    pub fn clear_area(&mut self) {
        self.area = None;
    }

    /// **A window has just opened**: nothing is focused, so the input
    /// method is not allowed. Sent, not assumed, so `allowed` is what the
    /// platform was told.
    pub fn open(&mut self, w: &dyn ImeWindow) {
        self.allowed = None;
        self.area = None;
        self.focus = None;
        self.send(w, false);
    }

    fn send(&mut self, w: &dyn ImeWindow, want: bool) {
        if self.allowed != Some(want) {
            w.set_ime_allowed(want);
            self.allowed = Some(want);
        }
    }

    /// **After a frame**: allow the input method exactly while the
    /// focused node has a caret, and put the candidate window beside it.
    ///
    /// Answers whether the session is showing M36's screen, which the
    /// caller must draw (a caret that panicked raised it inside the
    /// session). The screen takes no text, so the method is disallowed
    /// under it.
    ///
    /// Focus moving between two nodes that both take text resets the
    /// method where [`RESET_BETWEEN_FIELDS`] says so (M91/T91.27); focus
    /// moving off a field needs no reset, because disallowing is one.
    pub fn place(&mut self, session: &mut dyn Session, w: &dyn ImeWindow) -> bool {
        let area = session.caret_rect();
        if session.failed() {
            self.area = None;
            self.send(w, false);
            return true;
        }
        let want = ime_wanted(area.is_some());
        let focus = session.focus();
        if focus != self.focus {
            if RESET_BETWEEN_FIELDS && want && self.allowed == Some(true) {
                w.set_ime_allowed(false);
                w.set_ime_allowed(true);
            }
            self.focus = focus;
        }
        self.send(w, want);
        if area != self.area {
            if let Some(r) = area {
                w.set_ime_cursor_area(r);
            }
            self.area = area;
        }
        false
    }
}
