//! winit's input vocabulary to this framework's — `docs/plan-desktop.md`
//! T14.0.
//!
//! Split out from the event loop because translation is the half worth
//! testing: it is pure, it is where a key silently becomes nothing, and
//! it is what T14.1–T14.3 extend. The loop around it is untestable
//! without a display; this is not.

use std::time::{Duration, Instant};

use fulgurite::{Event, Key, Mods, Pan, PointerButton, TouchPhase};
use winit::event::{ElementState, MouseScrollDelta, WindowEvent};
use winit::keyboard::{Key as WKey, KeyCode, NamedKey, PhysicalKey};

/// How far one wheel *line* scrolls, in logical px.
///
/// winit reports lines on X11 and pixels on a trackpad, and a line has
/// no inherent size. 20 px is what the tally has always used.
pub const LINE_SCROLL: f32 = 20.0;

/// How long after a press a second one still counts as a double click.
///
/// 500 ms is the platform-conventional value. It is a constant so an
/// application can say what it means rather than discovering it.
pub const MULTI_CLICK_TIME: Duration = Duration::from_millis(500);

/// How far a second press may land and still count as a double click,
/// in **logical** px — so a scale factor does not change the feel
/// (M10b).
pub const MULTI_CLICK_SLOP: f32 = 5.0;

/// Counts single, double and triple clicks — `docs/plan-desktop.md`
/// T14.3.
///
/// Lives here rather than in `dispatch` because it needs a clock, and
/// the core is `no_std`. The count is then carried *on the event*, so a
/// recorded session replays as the same double click it was recorded as.
#[derive(Clone, Copy, Debug, Default)]
pub struct ClickCounter {
    last: Option<(Instant, f32, f32, PointerButton)>,
    count: u8,
}

impl ClickCounter {
    /// Register a press and return whether it is the 1st, 2nd or 3rd.
    ///
    /// Wraps back to 1 after a triple: a fourth click starts a new
    /// sequence, which is what every toolkit does and what a
    /// select-word-then-select-line gesture expects.
    pub fn press(&mut self, x: f32, y: f32, button: PointerButton) -> u8 {
        let now = Instant::now();
        let continues = self.last.is_some_and(|(t, lx, ly, b)| {
            b == button
                && now.duration_since(t) <= MULTI_CLICK_TIME
                && (x - lx).abs() <= MULTI_CLICK_SLOP
                && (y - ly).abs() <= MULTI_CLICK_SLOP
        });
        self.count = if continues && self.count < 3 { self.count + 1 } else { 1 };
        self.last = Some((now, x, y, button));
        self.count
    }
}

/// Pointer position, kept between events.
///
/// winit reports a move and a click separately, and the click carries no
/// coordinates — so a host that does not remember the last move cannot
/// say where a click landed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cursor {
    pub x: f32,
    pub y: f32,
}

/// What a translated event needs from its host, so translation stays a
/// pure function of the event plus this.
pub struct Translated {
    /// The events to post, in order. A keystroke can produce two — a
    /// `Key` and the `Text` it types.
    pub events: [Option<Event>; 2],
    /// Whether this was user input, as opposed to a resize or an
    /// expose. The host stamps input arrival from this, for the
    /// click-to-presented latency in `docs/results-frame-cost.md`.
    pub is_input: bool,
}

impl Translated {
    const NONE: Translated = Translated { events: [None, None], is_input: false };

    fn one(e: Event) -> Self {
        Translated { events: [Some(e), None], is_input: true }
    }

    /// Everything this produced, in order.
    pub fn iter(&self) -> impl Iterator<Item = Event> + '_ {
        self.events.iter().flatten().copied()
    }
}

/// **Whether a key event reaches the application** — M94/T94.22
/// (R-h-platform-3). X11 tells a window that gains focus of every key
/// still held with a *synthetic* press (winit's `is_synthetic`), so a key
/// that closed one of this framework's windows, or opened one, pressed
/// again in the window that took focus: Escape closing a window ran the
/// other's Escape, and Up held across a focus change stepped a counter
/// once. A synthetic press is dropped; a synthetic release still
/// reaches, since it lets go of what a real press latched.
///
/// Every reader of `KeyboardInput` asks this: the window's key arm and
/// its clipboard keys, [`window_event`], and the panic screen's
/// [`crate::panic_screen::seen`].
pub fn key_reaches(is_synthetic: bool, pressed: bool) -> bool {
    !(is_synthetic && pressed)
}

/// Whether `event` is a key press [`key_reaches`] drops.
pub fn is_synthetic_press(event: &WindowEvent) -> bool {
    matches!(event, WindowEvent::KeyboardInput { event, is_synthetic, .. }
        if !key_reaches(*is_synthetic, event.state == ElementState::Pressed))
}

/// **The window's own input state, as one plain value** — M97/T97.8
/// (R-k-platform-1). What [`window_input`] writes as it translates: where
/// the pointer is (a press is placed there, since winit's press carries
/// no position) and the modifiers held (they decide whether a key types).
/// One value, so a test can feed it every `WindowEvent` kind and ask the
/// panic screen to keep each change current
/// (`crate::panic_screen::while_failed`): a pointer move swallowed under
/// the screen left a click after R at the pre-panic position.
///
/// The click counter is not in it, on purpose: a sequence of clicks is a
/// gesture, not the window's state, and a press the screen swallows must
/// not count toward a double click after R.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowInput {
    /// The last position the pointer moved to, logical.
    pub cursor: Cursor,
    /// As of the last `ModifiersChanged` (T14.2).
    pub mods: Mods,
}

impl Default for WindowInput {
    fn default() -> Self {
        WindowInput { cursor: Cursor::default(), mods: Mods::NONE }
    }
}

/// [`window_event`], writing [`WindowInput`]: the cursor as ever, and the
/// modifiers, which the loop wrote beside it until M97/T97.8.
///
/// A shim over one body taking `&dyn Fn`: each caller's closure is its own
/// type, so a generic body was compiled once per call site (two copies,
/// +1,209 B of `.text` in every window, M101/T101.2b,
/// `docs/results-measured-regressions.md`).
#[inline]
pub fn window_input(
    event: &WindowEvent,
    state: &mut WindowInput,
    clicks: &mut ClickCounter,
    to_logical: impl Fn(f32, f32) -> (f32, f32),
) -> Translated {
    window_input_dyn(event, state, clicks, &to_logical)
}

fn window_input_dyn(
    event: &WindowEvent,
    state: &mut WindowInput,
    clicks: &mut ClickCounter,
    to_logical: &dyn Fn(f32, f32) -> (f32, f32),
) -> Translated {
    let t = window_event_dyn(event, &mut state.cursor, clicks, state.mods, to_logical);
    if let WindowEvent::ModifiersChanged(m) = event {
        state.mods = mods(m.state());
    }
    t
}

/// Translate one `WindowEvent`.
///
/// `to_logical` converts winit's physical coordinates to the logical
/// ones everything above the renderer speaks (M10b) — it is
/// `Host::to_logical`, taken as a closure so this function does not need
/// the host's type parameter. It converts positions and a trackpad's
/// `PixelDelta` alike; it must be a scale, with no offset, for the delta
/// to come out right.
///
/// `held` is the modifier state as of the last `ModifiersChanged`. It is
/// needed here, not just by the host, because it decides whether a
/// keystroke types (T14.2).
///
/// Like [`window_input`], a shim over one body taking `&dyn Fn`.
#[inline]
pub fn window_event(
    event: &WindowEvent,
    cursor: &mut Cursor,
    clicks: &mut ClickCounter,
    held: Mods,
    to_logical: impl Fn(f32, f32) -> (f32, f32),
) -> Translated {
    window_event_dyn(event, cursor, clicks, held, &to_logical)
}

fn window_event_dyn(
    event: &WindowEvent,
    cursor: &mut Cursor,
    clicks: &mut ClickCounter,
    held: Mods,
    to_logical: &dyn Fn(f32, f32) -> (f32, f32),
) -> Translated {
    match event {
        WindowEvent::CursorMoved { position, .. } => {
            let (x, y) = to_logical(position.x as f32, position.y as f32);
            *cursor = Cursor { x, y };
            // A move is not "input" for latency purposes: it fires
            // continuously and would reset the stamp every frame,
            // reporting a latency of nearly zero for every click.
            Translated {
                events: [Some(Event::PointerMove { x, y }), None],
                is_input: false,
            }
        }

        WindowEvent::MouseInput { state, button, .. } => {
            // Back and forward are not pointer buttons (T14.3): their press
            // is a request to the program, once, and their release nothing
            // (M104/T104.20, issue #23, [`navigate_button`]).
            if let Some(forward) = navigate_button(*button) {
                return match state {
                    ElementState::Pressed => Translated::one(Event::Navigate { forward }),
                    ElementState::Released => Translated::NONE,
                };
            }
            let Some(button) = pointer_button(*button) else { return Translated::NONE };
            let (x, y) = (cursor.x, cursor.y);
            Translated::one(match state {
                ElementState::Pressed => {
                    Event::PointerDown { x, y, button, clicks: clicks.press(x, y, button) }
                }
                ElementState::Released => Event::PointerUp { x, y, button },
            })
        }

        WindowEvent::Touch(t) => {
            let (x, y) = to_logical(t.location.x as f32, t.location.y as f32);
            // winit's id is a u64 per-session sequence; `Event` is 16
            // bytes and a u64 id would make it 24, taking the queue from
            // 1 048 to 1 560 (T15.5, measured before the design). It
            // never approaches 2^32, so the low half is the id.
            Translated::one(Event::Touch { id: t.id as u32, x, y, phase: touch_phase(t.phase) })
        }

        WindowEvent::MouseWheel { delta, .. } => {
            // Both axes (M92/T92.93, R-g-trait-11): the horizontal half
            // of a line and of a pixel delta was dropped here, so a tilt
            // wheel and a sideways pan reached nothing.
            let (dx, dy) = match delta {
                MouseScrollDelta::LineDelta(x, y) => (x * LINE_SCROLL, y * LINE_SCROLL),
                // Physical, as every position winit reports is; the
                // deltas are logical (M91/T91.15, R-winit-3). The
                // conversion is a scale, so converting the delta as a
                // point is exact.
                MouseScrollDelta::PixelDelta(p) => to_logical(p.x as f32, p.y as f32),
            };
            Translated::one(Event::Scroll { x: cursor.x, y: cursor.y, dx: Pan::from_px(dx), dy })
        }

        WindowEvent::ModifiersChanged(m) => {
            // Into the queue, not beside it: modifier state held outside
            // the queue makes a recorded session unreplayable exactly
            // when modifiers matter (T14.1).
            Translated {
                events: [Some(Event::Modifiers(mods(m.state()))), None],
                is_input: false,
            }
        }

        // The pointer left the window (M92/T92.51, R-g-mob-8): the host's
        // `PointerLeft`, which clears the hover and tells the node it was
        // on. Not input for latency: nobody pressed anything.
        WindowEvent::CursorLeft { .. } => Translated { events: [Some(Event::PointerLeft), None], is_input: false },

        WindowEvent::KeyboardInput { .. } if is_synthetic_press(event) => Translated::NONE,
        WindowEvent::KeyboardInput { event, .. } => keyboard(
            &event.logical_key,
            event.physical_key,
            event.text.as_deref(),
            event.state == ElementState::Pressed,
            held,
        ),

        // The desktop's theme changed (M92/T92.94, R-g-close-26). Not
        // input for latency: nobody pressed anything in this window.
        WindowEvent::ThemeChanged(theme) => Translated { events: [Some(theme_event(*theme)), None], is_input: false },

        _ => Translated::NONE,
    }
}

/// The platform's theme as the core's event — M92/T92.94. Also posted
/// once when a window opens, for a platform that says which it has
/// (`Window::theme`): an application that follows the desktop
/// (`Program::on_theme`) then starts in its theme, with no change to wait
/// for.
pub fn theme_event(theme: winit::window::Theme) -> Event {
    Event::Theme { dark: theme == winit::window::Theme::Dark }
}

/// The keyboard half of [`window_event`], as a function of what a key
/// event *says* rather than of winit's `KeyEvent`.
///
/// Split out because `KeyEvent::platform_specific` has no public
/// constructor, so a test cannot build one — and this is the branch most
/// worth testing, since it is where the shortcut/typing rule lives.
///
/// The key is [`shortcut_key`]'s, so `physical` stands in for a
/// non-Latin logical key under a shortcut modifier (M94/T94.9).
pub fn keyboard(logical: &WKey, physical: PhysicalKey, text: Option<&str>, down: bool, held: Mods) -> Translated {
    // The browser keys are [`Event::Navigate`] (M104/T104.20, issue #23),
    // as a mouse's side buttons are, which some drivers send instead: the
    // press once, the release nothing, and never a `Key`.
    if let WKey::Named(n @ (NamedKey::BrowserBack | NamedKey::BrowserForward)) = logical {
        return if down {
            Translated { events: [Some(Event::Navigate { forward: *n == NamedKey::BrowserForward }), None], is_input: true }
        } else {
            Translated::NONE
        };
    }
    let key = shortcut_key(logical, physical, held).map(|key| Event::Key { key, down });
            // Text only on the way down, never for a control character,
            // and **never while a shortcut modifier is held**.
            //
            // The control-character rule: winit reports "\r" as the text
            // of Enter, and typing it into a field would insert a
            // carriage return beside the `Key` that already means
            // "activate".
            //
            // The modifier rule (T14.2): without it Ctrl+C both fires
            // the shortcut and types a "c". Shift is excluded from
            // "shortcut" because Shift+A *is* how a capital arrives —
            // which is why `Mods::is_shortcut` masks it off rather than
            // testing for an empty set.
    //
    // **One character only** (M45/T45.8). Text of more than one — a dead
    // key that did not combine, a decomposed accent, a flag — is
    // `key_text`'s `Whole`, which the window routes as a composition
    // commit (`keys::deliver_key`), because an `Event` carries one `char`
    // and this used to keep the first and drop the rest (R10-F8).
    let text = match key_text(text, down, held) {
        KeyText::Char(ch) => Some(Event::Text { ch }),
        KeyText::None | KeyText::Whole(_) => None,
    };
    Translated { events: [key, text], is_input: true }
}

/// What a key press's text becomes — M45/T45.8.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyText<'a> {
    /// Nothing to type: a key up, a shortcut, a control character.
    None,
    /// One character: an `Event::Text`, as it always was, so a recorded
    /// session of ordinary typing does not change.
    Char(char),
    /// Several: the whole string, which the window commits to the
    /// focused node in one step (`Session::compose`).
    Whole(&'a str),
}

/// The text half of a key press, as [`keyboard`] and the window see it.
///
/// Text only on the way down, and never while a shortcut modifier is
/// held. A string of several characters is `Whole` when none of them is
/// a control character; one that mixes in a control character keeps its
/// first printable one, as every key did before M45/T45.8.
pub fn key_text(text: Option<&str>, down: bool, held: Mods) -> KeyText<'_> {
    let Some(t) = text.filter(|_| down && !held.is_shortcut()) else { return KeyText::None };
    let mut printable = t.chars().filter(|c| !c.is_control());
    match (printable.next(), printable.next()) {
        (None, _) => KeyText::None,
        (Some(c), None) => KeyText::Char(c),
        (Some(c), Some(_)) if t.chars().any(|c| c.is_control()) => KeyText::Char(c),
        _ => KeyText::Whole(t),
    }
}

/// A file the platform dropped on the window — T15.7's other half.
///
/// Behind the default-off `dnd` feature: platform drag and drop is a
/// stack, and an application that does not accept drops should not link
/// one. The *within-application* half is `fulgurite::Drag` and needs
/// no feature and no platform at all.
///
/// **No turnkey path routes a drop** (M54/T54.7, R15-F5): [`run`](crate::run)
/// and a `Program` send every window event through [`window_event`],
/// which has no arm for a file, so a `dnd` build of either discards
/// drops. An application with its own event loop calls [`dropped`]
/// itself. `docs/plan-capabilities.md` T15.7 records the platform half as
/// shipped types, never assembled; `docs/plan-a11y-platform.md` §4 names
/// what would reopen it.
#[cfg(feature = "dnd")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dropped {
    /// The pointer is over the window carrying files — once per file.
    Hovering,
    /// One file was released on it. **One per event**, as winit delivers
    /// them: a drop of three files is three events (M54/T54.7). This was
    /// `Files(Vec<PathBuf>)`, a `Vec` that always held exactly one path
    /// and told a caller it might hold several.
    File(std::path::PathBuf),
    /// The pointer left without dropping.
    Cancelled,
}

/// Translate a platform drag-and-drop event, if this is one. No turnkey
/// path calls it (see [`Dropped`]).
#[cfg(feature = "dnd")]
pub fn dropped(event: &WindowEvent) -> Option<Dropped> {
    match event {
        WindowEvent::HoveredFile(_) => Some(Dropped::Hovering),
        WindowEvent::HoveredFileCancelled => Some(Dropped::Cancelled),
        WindowEvent::DroppedFile(p) => Some(Dropped::File(p.clone())),
        _ => None,
    }
}

/// winit's touch phases to the framework's.
///
/// `Cancelled` maps to `Cancel` and not to `End`: the system took the
/// touch away, and a widget that treats that as a release commits an
/// action the user did not finish.
pub fn touch_phase(p: winit::event::TouchPhase) -> TouchPhase {
    use winit::event::TouchPhase as P;
    match p {
        P::Started => TouchPhase::Begin,
        P::Moved => TouchPhase::Move,
        P::Ended => TouchPhase::End,
        P::Cancelled => TouchPhase::Cancel,
    }
}

/// winit's buttons to the framework's three.
///
/// `None` for the back and forward buttons, which are excluded for the
/// same reason as media keys — an application that wants them wants a
/// different vocabulary than "the buttons every mouse has" (T14.3). That
/// vocabulary is [`Event::Navigate`]: [`navigate_button`] (M104/T104.20).
pub fn pointer_button(b: winit::event::MouseButton) -> Option<PointerButton> {
    use winit::event::MouseButton as B;
    Some(match b {
        B::Left => PointerButton::Left,
        B::Right => PointerButton::Right,
        B::Middle => PointerButton::Middle,
        _ => return None,
    })
}

/// Whether a mouse button is a request to go forward (`Some(true)`) or
/// back (`Some(false)`) — M104/T104.20, issue #23. `None` for every other
/// button, the three [`pointer_button`] maps and the numbered extras.
pub fn navigate_button(b: winit::event::MouseButton) -> Option<bool> {
    use winit::event::MouseButton as B;
    match b {
        B::Back => Some(false),
        B::Forward => Some(true),
        _ => None,
    }
}

/// winit's modifier state to [`Mods`].
///
/// `META` is winit's `SUPER`, which is Command on macOS and the Windows
/// or Super key elsewhere — one name for the platform's own modifier, so
/// an application writes one shortcut table (T14.1).
pub fn mods(m: winit::keyboard::ModifiersState) -> Mods {
    let mut out = Mods::NONE;
    if m.shift_key() {
        out = out.with(Mods::SHIFT);
    }
    if m.control_key() {
        out = out.with(Mods::CTRL);
    }
    if m.alt_key() {
        out = out.with(Mods::ALT);
    }
    if m.super_key() {
        out = out.with(Mods::META);
    }
    out
}

/// The key a press means, **with the physical key standing in for a
/// non-Latin one under a shortcut modifier** — M94/T94.9 (R-h-platform-1,
/// owner decision D2).
///
/// [`key_of`] reads winit's `logical_key`, which is the active layout's
/// keysym: on a Russian, Greek, Hebrew or Arabic layout, Ctrl plus the
/// physical C key arrives as `Character("с")`, and every shortcut compared
/// against a Latin letter — the clipboard keys
/// ([`crate::keys::clipboard_decision`]), the program's accelerators
/// (`Program::menu`), a widget's Ctrl+A — missed. So when Ctrl, Alt or
/// Super is held and the logical key is a character outside ASCII, the
/// answer is the US-layout character of the physical key, as GTK and Qt
/// do. Otherwise it is [`key_of`]'s: a Latin layout keeps its own letters
/// (Ctrl+Z on a German layout is the key marked Z, not the one in Y's
/// place), and **typing is untouched** — text arrives as `Event::Text`
/// from the key's own text, and a key with no shortcut modifier keeps its
/// logical character. Shift alone is not a shortcut modifier. A physical
/// key with no US character (the ISO key beside left Shift) keeps the
/// logical key.
///
/// A release reads the modifiers held when it arrives, so Ctrl let go
/// before C gives a press of `c` and a release of `с`; nothing in the
/// framework pairs a character key's press with its release (the held
/// bits are Enter's and Space's, M57/A10).
pub fn shortcut_key(logical: &WKey, physical: PhysicalKey, held: Mods) -> Option<Key> {
    let shortcut = held.has(Mods::CTRL) || held.has(Mods::ALT) || held.has(Mods::META);
    if shortcut {
        latin_key(logical, physical)
    } else {
        key_of(logical)
    }
}

/// [`key_of`], with a character outside ASCII replaced by the US-layout
/// character of the physical key when it has one: [`shortcut_key`]'s
/// fallback, without its modifier test. The panic screen's R reads it
/// (M94/T94.22, D7), since a bare R on a Russian layout is 'к'.
pub fn latin_key(logical: &WKey, physical: PhysicalKey) -> Option<Key> {
    let key = key_of(logical);
    match key {
        Some(Key::Char(c)) if !c.is_ascii() => us_char(physical).map(Key::Char).or(key),
        _ => key,
    }
}

/// The character a physical key types on a US layout, unshifted: the
/// letters, the digits and the punctuation keys. `None` for every other
/// key, and for a key the platform could not identify.
fn us_char(physical: PhysicalKey) -> Option<char> {
    use KeyCode as K;
    let PhysicalKey::Code(code) = physical else { return None };
    const LETTERS: [KeyCode; 26] = [
        K::KeyA, K::KeyB, K::KeyC, K::KeyD, K::KeyE, K::KeyF, K::KeyG, K::KeyH, K::KeyI, K::KeyJ, K::KeyK, K::KeyL, K::KeyM,
        K::KeyN, K::KeyO, K::KeyP, K::KeyQ, K::KeyR, K::KeyS, K::KeyT, K::KeyU, K::KeyV, K::KeyW, K::KeyX, K::KeyY, K::KeyZ,
    ];
    const DIGITS: [KeyCode; 10] =
        [K::Digit0, K::Digit1, K::Digit2, K::Digit3, K::Digit4, K::Digit5, K::Digit6, K::Digit7, K::Digit8, K::Digit9];
    if let Some(n) = LETTERS.iter().position(|&k| k == code) {
        return Some((b'a' + n as u8) as char);
    }
    if let Some(n) = DIGITS.iter().position(|&k| k == code) {
        return Some((b'0' + n as u8) as char);
    }
    Some(match code {
        K::Minus => '-',
        K::Equal => '=',
        K::BracketLeft => '[',
        K::BracketRight => ']',
        K::Backslash => '\\',
        K::Semicolon => ';',
        K::Quote => '\'',
        K::Backquote => '`',
        K::Comma => ',',
        K::Period => '.',
        K::Slash => '/',
        _ => return None,
    })
}

/// winit's named keys to the framework's, for the keys [`Key`] names.
///
/// `None` for a key this framework has no name for. That is a real
/// dropped keystroke, which is why T14.2 exists: the set is small on
/// purpose, but it should be small *deliberately*.
pub fn key_of(k: &WKey) -> Option<Key> {
    // A printable key becomes `Key::Char`, lower-cased so a shortcut
    // table needs one entry rather than two — Shift is reported in the
    // modifiers, not folded into the letter (T14.2). On every script,
    // through `Key::fold_char`: ASCII only until M94/T94.22
    // (R-h-close-30), so Shift+С was a second key.
    if let WKey::Character(s) = k {
        let mut it = s.chars();
        return match (it.next(), it.next()) {
            (Some(c), None) => Some(Key::Char(Key::fold_char(c))),
            // A multi-character key label is a dead-key or IME artefact,
            // not a shortcut. T14.8 is where those get an answer.
            _ => None,
        };
    }
    let WKey::Named(n) = k else { return None };
    Some(match n {
        NamedKey::Enter => Key::Enter,
        NamedKey::Space => Key::Space,
        NamedKey::Escape => Key::Escape,
        NamedKey::Tab => Key::Tab,
        NamedKey::Backspace => Key::Backspace,
        NamedKey::Delete => Key::Delete,
        NamedKey::ArrowLeft => Key::Left,
        NamedKey::ArrowRight => Key::Right,
        NamedKey::ArrowUp => Key::Up,
        NamedKey::ArrowDown => Key::Down,
        NamedKey::Home => Key::Home,
        NamedKey::End => Key::End,
        NamedKey::PageUp => Key::PageUp,
        NamedKey::PageDown => Key::PageDown,
        NamedKey::Insert => Key::Insert,
        // The Menu (application) key: a context request at the focused
        // node, as Shift+F10 is (M90/T90.3).
        NamedKey::ContextMenu => Key::Menu,
        NamedKey::F1 => Key::F(1),
        NamedKey::F2 => Key::F(2),
        NamedKey::F3 => Key::F(3),
        NamedKey::F4 => Key::F(4),
        NamedKey::F5 => Key::F(5),
        NamedKey::F6 => Key::F(6),
        NamedKey::F7 => Key::F(7),
        NamedKey::F8 => Key::F(8),
        NamedKey::F9 => Key::F(9),
        NamedKey::F10 => Key::F(10),
        NamedKey::F11 => Key::F(11),
        NamedKey::F12 => Key::F(12),
        _ => return None,
    })
}
