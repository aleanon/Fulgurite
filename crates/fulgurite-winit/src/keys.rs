//! What a keystroke becomes before any widget sees it: a clipboard
//! shortcut, or text for the focused field — `docs/plan-text-correctness.md`
//! T45.0 items 10 and 11.
//!
//! Both decisions used to live inline in the window's event handler,
//! where a test could not reach them without a display. They are
//! functions here so `tests/key_text.rs` and `tests/clipboard_shortcut.rs`
//! drive the same code the window runs.

use fulgurite::{Key, Mods};
use fulgurite_shell::session::Session;
use winit::keyboard::{Key as WKey, PhysicalKey};

use crate::translate;

/// The platform whose shortcut modifier applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    /// Cmd is the shortcut modifier.
    MacOs,
    /// Ctrl is.
    Other,
}

impl Os {
    /// The platform this build targets.
    pub const CURRENT: Os = if cfg!(target_os = "macos") { Os::MacOs } else { Os::Other };

    /// The clipboard shortcuts' modifier: Cmd on macOS, Ctrl elsewhere.
    pub fn shortcut(self) -> Mods {
        match self {
            Os::MacOs => Mods::META,
            Os::Other => Mods::CTRL,
        }
    }
}

/// What a clipboard shortcut does, when it is one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clip {
    /// Put the selection on the clipboard.
    Copy,
    /// Copy, then delete the selection.
    Cut,
    /// Type the clipboard into the focused node.
    Paste,
    /// Consume the key and do nothing.
    Swallow,
}

/// Everything the shortcut decision depends on.
#[derive(Clone, Copy, Debug)]
pub struct Shortcut {
    pub mods: Mods,
    /// The key as [`translate::shortcut_key`] reports it: the physical
    /// key's Latin letter under a shortcut modifier on a non-Latin layout
    /// (M94/T94.9).
    pub key: Option<Key>,
    /// Whether any node has focus.
    pub focused: bool,
    /// Whether the focused node has a selection to copy.
    pub selection: bool,
    /// Whether the clipboard holds text.
    pub clipboard: bool,
    pub os: Os,
}

/// Whether a keystroke is a clipboard shortcut, and what it does — T14.5.
///
/// `None` routes the key on to the application, as any other key — and
/// since M45/T45.9 (R10-F13) that is the answer whenever the shortcut has
/// nothing to act on: nothing focused, nothing selected for `c`/`x`,
/// nothing on the clipboard for `v`. It used to consume the key in every
/// one of those cases, so an application never saw Ctrl+C or Ctrl+V at
/// all, not even with nothing focused.
///
/// **The modifier is the platform's**: Cmd on macOS, Ctrl everywhere
/// else. It accepted either on every OS, so Super+C copied on Linux —
/// where Super belongs to the desktop — and Ctrl+C did on macOS, where it
/// is a terminal's interrupt.
///
/// [`Clip::Swallow`] is no longer an answer this gives; it stays for a
/// caller that wants to consume a key without acting.
pub fn clipboard_decision(s: Shortcut) -> Option<Clip> {
    if !s.mods.has(s.os.shortcut()) || !s.focused {
        return None;
    }
    match s.key? {
        Key::Char('c') if s.selection => Some(Clip::Copy),
        Key::Char('x') if s.selection => Some(Clip::Cut),
        Key::Char('v') if s.clipboard => Some(Clip::Paste),
        _ => None,
    }
}

/// The platform clipboard's text, as [`clipboard_shortcut`] uses it: a
/// trait so a test can hand it a clipboard that is not the desktop's.
pub trait ClipText {
    /// The clipboard's text, if it has any.
    fn read(&mut self) -> Option<String>;
    /// Put `text` on it.
    fn write(&mut self, text: &str);
}

impl ClipText for crate::Clipboard {
    fn read(&mut self) -> Option<String> {
        self.get()
    }
    fn write(&mut self, text: &str) {
        self.set(text);
    }
}

/// **Ctrl+C, Ctrl+X and Ctrl+V (Cmd on macOS) in `session`** — T14.5, a
/// free function since M90/T90.5 so a test drives what the window runs
/// (as [`deliver_key`] is, M45/T45.0 item 10). `key` is the press as
/// [`translate::shortcut_key`] reports it (M94/T94.9: Ctrl+C on a
/// Russian layout is `c`), `mods` the modifiers held. Returns
/// whether the keystroke was **consumed** as a clipboard shortcut; `false`
/// routes it on through [`deliver_key`] like any key, to a widget, the
/// program's accelerators (`Program::menu`) and its key hook.
///
/// [`clipboard_decision`] decides whether it is a shortcut at all. A copy
/// or a cut consumes the key whenever the focused node answers a
/// selection; a cut deletes only in a node with a caret (M96/T96.6), so
/// on read-only text it is a copy and posts no key at all. **A paste consumes it only when the focused node took the
/// paste** ([`Session::paste`] answered `Some`; `docs/plan-desktop-integration.md`,
/// X3): before, Ctrl+V with a `Button` or a menu bar focused and text on
/// the clipboard was swallowed, so an Edit menu's Paste accelerator never
/// fired, and no agent input passes through here to have seen it.
pub fn clipboard_shortcut(session: &mut dyn Session, key: Option<Key>, mods: Mods, os: Os, clip: &mut dyn ClipText) -> bool {
    // **The modifier and the focus first** (M91/T91.15, R-winit-4): they
    // are free, and the clipboard is not. A read is a synchronous
    // selection round trip on X11, and this ran it for every plain "v"
    // typed, so a busy or hung clipboard owner stalled typing.
    // `clipboard_decision` answers `None` for either anyway.
    if !mods.has(os.shortcut()) || !session.has_focus() {
        return false;
    }
    // Only what the decision needs is read: the selection for c/x, the
    // clipboard for v.
    let copied = match key {
        Some(Key::Char('c' | 'x')) => session.copy(),
        _ => None,
    };
    // **A selection read that panicked raised M36's screen** (M98/T98.4,
    // R-m-close-3): the keystroke is spent on it, and the caller's redraw
    // is what draws the screen.
    if session.failed() {
        return true;
    }
    let pasted = match key {
        Some(Key::Char('v')) => clip.read().filter(|t| !t.is_empty()),
        _ => None,
    };
    let decision = clipboard_decision(Shortcut {
        mods,
        key,
        focused: session.has_focus(),
        selection: copied.is_some(),
        clipboard: pasted.is_some(),
        os,
    });
    match decision {
        None => false,
        Some(Clip::Swallow) => true,
        Some(Clip::Copy) | Some(Clip::Cut) => {
            if let Some(text) = copied {
                clip.write(&text);
            }
            // Cut is copy plus the delete the field already does: one
            // edit path, so the caret and the shaped cache cannot disagree
            // with a bespoke one. **Only to a node with a caret, and as a
            // press and its release** (M96/T96.6, R-j-platform-1): a
            // node that cannot delete (a `Selectable`, a read-only field)
            // declined the made-up Backspace, which then went on to the
            // program's `on_key` and a Ctrl+Backspace accelerator while
            // Ctrl was held, and the press was never released. A caret is
            // the question a paste's line ending asks (M94/T94.7).
            if decision == Some(Clip::Cut) && session.caret_rect().is_some() {
                session.post(fulgurite::Event::Key { key: Key::Backspace, down: true });
                session.post(fulgurite::Event::Key { key: Key::Backspace, down: false });
            }
            true
        }
        // The focused node took it, or the key goes on (X3).
        Some(Clip::Paste) => pasted.is_some_and(|text| session.paste(&text).is_some()),
    }
}

/// **The window's keyboard focus changed** — M98/T98.5 (R-m-platform-1).
/// On a loss the session forgets the activation keys it holds
/// ([`Session::forget_held_keys`]): winit's Wayland back end sends no key
/// release when focus leaves, so an Enter held then stayed held and the
/// first whole press after focus returned did nothing. The window's
/// handler calls this for every `WindowEvent::Focused`, so a test drives
/// the same path.
pub fn window_focus(session: &mut dyn Session, focused: bool) {
    if !focused {
        session.forget_held_keys();
    }
}

/// Deliver one keyboard event to `session`, as the window does.
///
/// **Key text arrives whole** (M45/T45.8, R10-F8). A single character is
/// an `Event::Text`, queued, as it always was. Text of several characters
/// — a dead key followed by a consonant it cannot combine with (`"^a"` on
/// a US-International layout), a decomposed accent, a flag, an Indic
/// conjunct a layout commits per key — is committed to the focused node
/// in one step through [`Session::compose`], which the widgets accept and
/// `Host::compose` marks. `translate` stays one event out; the routing is
/// here, where a test can call it.
///
/// The key is [`translate::shortcut_key`]'s, from `logical` and
/// `physical`: under Ctrl, Alt or Super a non-Latin character reads the
/// physical key, so an accelerator and a widget's Ctrl+A act on any
/// layout (M94/T94.9); the text is the key's own.
///
/// Returns whether anything reached the session, which is whether the
/// window asks for a redraw.
pub fn deliver_key(session: &mut dyn Session, logical: &WKey, physical: PhysicalKey, text: Option<&str>, down: bool, held: Mods) -> bool {
    let t = translate::keyboard(logical, physical, text, down, held);
    let mut any = false;
    for ev in t.iter() {
        session.post(ev);
        any = true;
    }
    if let translate::KeyText::Whole(s) = translate::key_text(text, down, held) {
        any |= session.compose(fulgurite::event::Composition::Commit(s));
    }
    any
}
