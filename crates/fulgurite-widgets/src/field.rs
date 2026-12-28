//! M27/T27.5 — the fields: `NumberInput`, `RangeSlider`, `SearchField`.
//! (`RangeSlider` is in `range.rs` since M92/T92.44: it needs no
//! allocator, and this module is behind `alloc` for the other two.)
//!
//! All three are composites over things the core already has, which is
//! what makes them the cheap tranche. What they add is the part nobody
//! wants to write twice: a number field that refuses letters and clamps
//! to a range, a slider with two handles that cannot cross, and a text
//! field that looks like a search box.
//!
//! # `NumberInput` is not Lumen's
//!
//! It is `docs/plan-widget-parity.md`'s addition, and it is a different
//! widget from the Stepper the ask drops precisely by having **no
//! `+`/`−` buttons**: a text field constrained to a number, with min,
//! max, step, keyboard increment and commit-on-blur.
//!
//! **One node, not two.** It owns a `TextInput` and forwards every
//! `Node` method to it *at the same index*, so a number field costs
//! exactly what a text field costs and a stylesheet rule reaches it
//! without a part id. `on_event` gets first refusal on the keys it cares
//! about and hands the rest over. **"Every" includes the provided
//! methods** — `selection`, `compose` and `paste` — which it did not
//! forward until M45/T45.7 and T45.9: it could not copy (R10-F13) and
//! refused every composition (R10-F15), because the provided defaults are
//! right for a leaf and wrong for a wrapper. `compose` and `paste` go
//! through the number rule on the way.
//!
//! **Commit on blur is read in `layout`, not from an event.** It was
//! written when there was no blur event: focus lives in `NodeState`, and
//! `layout` is the one method holding both `&mut self` and the state
//! array (`Tooltip`'s hover trick and `Glass`'s press trick, for the
//! third time). A blur event exists since M57/A7,
//! `Event::Focus { gained: false }`, and the inner `TextInput` answers
//! it; this check was not moved onto it, so it still reads the focus bit
//! as `layout` sees it change.

use fulgurite::desc::{Constraints, NodeDesc, NodeState, Point, Size, NO_PARENT};
use fulgurite::display::{Color, Painter};
use fulgurite::event::{Event, EventCtx, Key};
use fulgurite::style::{Fields, Length, Seed, Style};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Edges, LayoutCx};

use crate::range::clamp_finite;
use crate::trim::{Icon, Symbol};

// ---- NumberInput -----------------------------------------------------

/// A one-line field constrained to a number.
pub struct NumberInput {
    field: crate::input::TextInput<alloc::string::String>,
    /// The committed value. The text may differ while it is being typed.
    value: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    /// Digits after the point when the value is written back, **at most
    /// three** — through [`NumberInput::set_decimals`] since M96/T96.15
    /// (R-j-text-4). It was a public field read at its current value, so
    /// a change after the text was written made the untouched text look
    /// typed, and the next commit read the shown digits back.
    decimals: u8,
    /// Whether it had focus last frame, so `layout` can see a blur.
    was_focused: bool,
    /// **Whether anything was typed since [`NumberInput::set_value`]
    /// wrote the text** — M97/T97.25 (R-k-widgets-text-2). Set by every
    /// edit (a key that inserts, one that changes the text, a composition
    /// committed, a paste) and cleared by `set_value`, which every commit
    /// and step ends in. [`NumberInput::commit`] and a step read the text
    /// back only when it is set. It replaced asking whether the text was
    /// the value's rounding, which could not tell an untouched text from
    /// one the user retyped: 2.499 shown as "2.50", with "2.50" typed over
    /// it, kept 2.499.
    edited: bool,
    /// What a screen reader announces this control as — M54/T54.3
    /// (R15-F3). Empty by default, and an empty one is not published: a
    /// control with no visible text of its own needs its application to
    /// say what it is for. A field rather than a relation to a sibling
    /// `Label`, so it works inside a `Repeat` row.
    ///
    /// **Only with `a11y`**: a build nobody can read aloud — the firmware
    /// — does not carry it (its `Ui` is a const-asserted size). Write it
    /// through `set_label`, which every build has.
    label: fulgurite::widget::SpokenName,
}

impl Default for NumberInput {
    fn default() -> Self {
        NumberInput::new(0.0, 0.0, 100.0, 1.0)
    }
}

impl NumberInput {
    /// A field over `min..=max`, opening at `value` (clamped).
    ///
    /// **The bounds are put in order here, once** (M55/T55.7, R16-F11):
    /// `min 10, max 0` is the range `[0, 10]`. Before, the clamp pinned
    /// every value to `min` -- above the stated maximum.
    pub fn new(value: f32, min: f32, max: f32, step: f32) -> Self {
        let (min, max) = if min > max { (max, min) } else { (min, max) };
        let mut n = NumberInput {
            field: crate::input::TextInput::default(),
            value: 0.0,
            min,
            max,
            step,
            decimals: 2,
            was_focused: false,
            edited: false,
            label: fulgurite::widget::SpokenName::NONE,
        };
        n.set_value(value);
        n
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    /// Digits after the point the text shows (2 by default).
    pub fn decimals(&self) -> u8 {
        self.decimals
    }

    /// Show `d` digits after the point, **at most three** — M96/T96.15
    /// (R-j-text-4). An `f32` holds about seven significant digits, so
    /// more would print noise; a larger count is three, here where it is
    /// set, where the text used to show three while the field held five.
    ///
    /// **An untouched text is rewritten at the new count, and the value
    /// keeps its digits** (R-i-text-2's rule): whether anything was typed
    /// is asked at the count the text was written with, before it
    /// changes. A text someone typed stays as typed.
    pub fn set_decimals(&mut self, d: u8) -> bool {
        let d = d.min(3);
        if d == self.decimals {
            return false;
        }
        // Untouched is "nothing typed" (M97/T97.25), the rule `typed()`
        // reads: a text the user typed stays as typed.
        let untouched = !self.edited;
        self.decimals = d;
        if untouched {
            self.field.set_str(format_fixed(&mut FixedText::new(), self.value, d));
        }
        true
    }

    pub fn as_str(&self) -> &str {
        self.field.as_str()
    }

    /// The field it edits through, read-only — M100/T100.6: its caret,
    /// selection and composition, which a test holds to the rules every
    /// text field keeps (on a grapheme boundary after every edit).
    pub fn field(&self) -> &crate::input::TextInput<alloc::string::String> {
        &self.field
    }

    /// Select the whole value, so the next keystroke replaces it.
    ///
    /// Inventory row 10 (`docs/plan-widget-parity.md` §4). **Typing into
    /// a number field appends at the caret**, like any other field —
    /// which is right, and is also why "type 5 and get 5" needs this
    /// first. A test that assumed replacement found `0.05` where it
    /// wanted `5`, which is the widget being correct and the test being
    /// wrong about it.
    pub fn select_all(&mut self) -> bool {
        self.field.select_all()
    }

    /// Clamp, store, and rewrite the text to match.
    ///
    /// **The value keeps its digits; the text shows `decimals` of them**
    /// (M95/T95.5, R-i-text-2). Reading the text back is left to an edit:
    /// [`NumberInput::commit`] and a step take the stored value while the
    /// text is still the one written here, so focus passing through a
    /// field holding 1.234 leaves 1.234, where it used to commit the shown
    /// 1.23.
    ///
    /// **A step allocates nothing** (M98/T98.28, R-m-gates-6): the text is
    /// formatted into a stack buffer and written into the field's own
    /// string only when it differs; it was a `format!` before the compare,
    /// one allocation and one free a step.
    pub fn set_value(&mut self, v: f32) -> bool {
        let v = clamp_finite(v, self.min, self.max, self.value);
        let mut buf = FixedText::new();
        let text = format_fixed(&mut buf, v, self.decimals);
        let changed = v != self.value || self.field.as_str() != text;
        self.value = v;
        self.edited = false;
        if self.field.as_str() != text {
            self.field.set_str(text);
        }
        changed
    }

    /// Parse what is typed and commit it, or put the last good value
    /// back.
    ///
    /// **Reverting, not clearing.** A field left holding `-` is
    /// mid-thought, not an error; blanking it loses the number the user
    /// had before they started editing, which is the one thing they
    /// cannot retype from the screen.
    pub fn commit(&mut self) -> bool {
        match self.typed() {
            Some(v) => self.set_value(v),
            None => self.set_value(self.value),
        }
    }

    /// The number the field holds: the stored value while nothing was
    /// typed since [`NumberInput::set_value`] wrote the text, else what the
    /// text parses to (M97/T97.25: by the `edited` flag, not by comparing
    /// the text with the value's rounding).
    fn typed(&self) -> Option<f32> {
        if !self.edited {
            return Some(self.value);
        }
        parse_decimal(self.field.as_str())
    }

    /// Step by `by` **from what the field shows** — M57/B24. This added to
    /// the last committed value and threw the typed text away: type "3"
    /// into a field holding 10, press Up, and it read 10.00 rather than
    /// 3.50 (`docs/widget-audit.md`, NumberInput). Text that does not parse
    /// steps from the committed value, as before.
    fn nudge(&mut self, by: f32) -> bool {
        let base = self.typed().unwrap_or(self.value);
        self.set_value(base + by)
    }
}


/// `{:.n}` without `std`'s formatter and **without the heap** — the
/// rounding has to be explicit anyway: the text shows `decimals` of the
/// value's digits, written into `buf` (M98/T98.28: it was `alloc::format!`,
/// one allocation a step). **The two are not kept in step**: since
/// M95/T95.5 (R-i-text-2) the value keeps all its digits and the text is
/// this rounding of it until an edit, when the text is read back
/// ([`NumberInput::set_value`]). This said "to keep the text and the value
/// in step" until M95/T95.19.
///
/// A count past three is three: [`NumberInput::set_decimals`] caps it
/// where it is set (M96/T96.15, R-j-text-4), so the field never claims
/// more than this writes.
fn format_fixed(buf: &mut FixedText, v: f32, decimals: u8) -> &str {
    use core::fmt::Write;
    buf.len = 0;
    // `FixedText` holds any finite `f32` at three decimals (a sign, 39 digits,
    // a point and three), and the value is finite (`clamp_finite`).
    let _ = match decimals {
        0 => write!(buf, "{:.0}", v),
        1 => write!(buf, "{:.1}", v),
        2 => write!(buf, "{:.2}", v),
        _ => write!(buf, "{:.3}", v),
    };
    buf.as_str()
}

/// A stack buffer [`format_fixed`] writes into: 64 bytes, more than the
/// longest finite `f32` at three decimals.
struct FixedText {
    bytes: [u8; 64],
    len: usize,
}

impl FixedText {
    fn new() -> FixedText {
        FixedText { bytes: [0; 64], len: 0 }
    }

    fn as_str(&self) -> &str {
        // Only `write_str` fills it, from `str`s, whole.
        core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")
    }
}

impl core::fmt::Write for FixedText {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.len + s.len();
        self.bytes.get_mut(self.len..end).ok_or(core::fmt::Error)?.copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// A text's length and an FNV-1a hash of it: whether an event changed
/// the text, asked without copying it (M97/T97.25).
fn text_sig(s: &str) -> (usize, u64) {
    let h = s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
    (s.len(), h)
}

/// Parse a decimal, refusing everything `number_char` would have let
/// through that is not actually a number.
fn parse_decimal(s: &str) -> Option<f32> {
    let t = s.trim();
    if t.is_empty() || t == "-" || t == "." || t == "-." {
        return None;
    }
    t.parse::<f32>().ok().filter(|v| v.is_finite())
}

/// The characters a number field accepts at all, as the ASCII it stores.
///
/// Checked here rather than left to `parse` on commit, because a field
/// that accepts `abc` and silently reverts on blur has taught the user
/// nothing and lost their keystrokes twice.
///
/// **An input method's full-width forms are the same characters**
/// (M95/T95.5, R-i-text-4, the owner's Q6): a Japanese or Chinese input
/// method in its default mode sends U+FF10..U+FF19 for the digits, U+FF0E
/// for the point and U+FF0D for the sign, and U+2212 is the typographic
/// minus. Each is written as its ASCII twin; refusing them meant such an
/// input method could not enter a number at all.
fn number_char(ch: char) -> Option<char> {
    match ch {
        '0'..='9' | '.' | '-' => Some(ch),
        '\u{FF10}'..='\u{FF19}' => char::from_u32(ch as u32 - 0xFF10 + '0' as u32),
        '\u{FF0E}' => Some('.'),
        '\u{FF0D}' | '\u{2212}' => Some('-'),
        _ => None,
    }
}

/// `text` through [`number_char`]: what is not a number dropped, the rest
/// as ASCII.
fn number_text(text: &str) -> alloc::string::String {
    text.chars().filter_map(number_char).collect()
}

impl Widget for NumberInput {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    /// Measured over [`fulgurite::desc::LEAF_STACK_BYTES`]: 740 B as a tree of
    /// its own under qemu, 324 B over the base (M98/T98.24,
    /// `docs/results-embedded.md`, "The stack model per derived type").
    const STACK: usize = 352;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] =
        &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::FOCUSABLE)];
    const KIND: &'static str = "numberinput";
    const SEEDS: &'static [Seed] =
        &[Seed::new(<NumberInput as Widget>::KIND, <NumberInput as Widget>::type_defaults, Fields::of(&[
                Fields::WIDTH,
                Fields::HEIGHT,
                Fields::PADDING,
                Fields::BACKGROUND,
                Fields::BORDER,
                Fields::COLOR,
                Fields::RADIUS,
                Fields::FONT_SIZE,
                Fields::FONT_WEIGHT,
                Fields::FOCUS_RING,
                Fields::CURSOR,
                Fields::VISIBLE,
                // What its `TextInput` paints with this node's state
                // (M94/T94.12, R-h-close-5, measured by
                // `tests/style_reads.rs`): the fill under the box, and the
                // background `record_painted` shades by the dims.
                Fields::BACKGROUND_FILL,
                Fields::PRESSED_DIM,
                Fields::HOVER_DIM,
                Fields::TRANSITION,
            ])).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Text).background(fulgurite::style::Role::Raised).border(fulgurite::style::Role::Border))];

    /// A field's look, plus the border M27/T27.1 made possible. Narrower
    /// than a text field, because a number is short and a wide box
    /// invites a sentence.
    fn type_defaults() -> Style {
        Style {
            width: Length::Fixed(120.0),
            height: Length::Fixed(36.0),
            padding: Edges { left: 10.0, right: 10.0, top: 8.0, bottom: 8.0 },
            background: Color(0xf3, 0xf5, 0xf9, 0xff),
            border_width: 1,
            border_color: Color(0xc6, 0xcd, 0xd8, 0xff),
            radius: 8.0,
            cursor: fulgurite::style::Cursor::Text,
            ..Style::default()
        }
    }
}

impl Node for NumberInput {
    fulgurite::node_count!();
    /// Arrows move the caret of the field it wraps (its `node` answers itself for that index), and Up/Down step, so they never leave this control
    /// (M44/T44.1; [`Node::owns_arrows`]).
    fn owns_arrows(&self) -> bool {
        true
    }

    fn kind_name(&self) -> &'static str {
        <Self as Widget>::KIND
    }

    fn defaults(&self) -> Style {
        <Self as Widget>::type_defaults()
    }

    fn layout(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        // **Blur commits**, read from the focus bit rather than from
        // `Event::Focus { gained: false }` (M57/A7), which postdates
        // this; the module docs say why it stays here.
        let focused = st[i].focused;
        if self.was_focused && !focused {
            self.commit();
        }
        self.was_focused = focused;
        self.field.layout(cx, limits, style, st, i)
    }

    fulgurite::observe_items! {
    /// Forwarded, without the blur commit — M41/T41.7. The provided
    /// `probe` is this `layout`, which laid the inner `TextInput` out
    /// (resetting its scroll, re-shaping with the audit's measurer: the
    /// live oracle named `#d_number_a`, `field: "paint"`), and which also
    /// ran the blur check against the audit's *scratch* focus bit, so a
    /// probe could commit the number or forget that it was focused.
    fn probe(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        self.field.probe(cx, limits, style, st, i)
    }
    }

    fn place(&mut self, origin: Point, style: &[Style], st: &mut [NodeState], i: usize) {
        self.field.place(origin, style, st, i);
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        self.field.paint(st, i, out);
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<fulgurite::Hit> {
        self.field.hit(st, i, x, y)
    }

    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        match ev {
            // A digit, a point or a sign goes to the field; anything
            // else is refused *here*, so the keystroke is never lost and
            // then silently undone on blur.
            Event::Text { ch } => match number_char(*ch) {
                // Consumed: the field must not see it, and the parent
                // must not treat it as unhandled text.
                None => true,
                // An edit even when the text comes out as it was: "2"
                // typed over a selected "2" (M97/T97.25).
                Some(ch) => {
                    let took = self.field.on_event(&Event::Text { ch }, cx);
                    self.edited |= took;
                    took
                }
            },
            Event::Key { key: Key::Up, down: true } => self.nudge(self.step),
            Event::Key { key: Key::Down, down: true } => self.nudge(-self.step),
            // **Consumed at the bound too** (M95/T95.4, R-i-close-1): a
            // page that stepped nothing bubbled to an enclosing
            // `ScrollView` and scrolled the page.
            Event::Key { key: Key::PageUp, down: true } => {
                self.nudge(self.step * 10.0);
                true
            }
            Event::Key { key: Key::PageDown, down: true } => {
                self.nudge(self.step * -10.0);
                true
            }
            Event::Key { key: Key::Enter, down: true } => self.commit(),
            // A screen reader's step and set (M54/T54.4), as the arrow
            // keys and a typed number do.
            Event::Action { action: fulgurite::Action::Increment, .. } => self.nudge(self.step),
            Event::Action { action: fulgurite::Action::Decrement, .. } => self.nudge(-self.step),
            Event::Action { action: fulgurite::Action::SetValue(v), .. } => self.set_value(*v),
            // Backspace, Delete, a cut: an edit when the text changed. A
            // caret move or a selection is not one.
            _ => {
                let before = text_sig(self.field.as_str());
                let composing = self.field.preedit().is_some();
                let took = self.field.on_event(ev, cx);
                // A composition the event ended as typed text (a focus
                // loss, a caret move) is an edit too: its text is kept.
                self.edited |= text_sig(self.field.as_str()) != before
                    || (composing && self.field.preedit().is_none());
                took
            }
        }
    }

    /// **Forwarded** — M45/T45.9 (R10-F13). This node shares its index
    /// with its field, so the host asks *it* what is selected; answering
    /// the provided `None` meant Ctrl+A highlighted the number and a copy
    /// found nothing.
    fn selection(&self) -> Option<&str> {
        self.field.selected_str()
    }

    /// **Forwarded, filtered** — M45/T45.9 (R10-F15). The provided `false`
    /// refused every composition, digits included, so an input method
    /// could not enter a number at all. A composed string goes through
    /// the number rule `on_event` applies to a keystroke; what survives is
    /// forwarded **even when nothing is left** (M91/T91.24,
    /// R-widgets-text-3): an input method cancels by sending an empty
    /// preedit, and the field must drop what was provisional. Refusing it
    /// here kept a cancelled "1" in the value for the blur to commit. The
    /// field answers whether anything changed, so a commit of letters with
    /// nothing composing still changes nothing and says so.
    fn compose(&mut self, c: fulgurite::event::Composition<'_>) -> bool {
        use fulgurite::event::Composition;
        let (t, cursor) = match c {
            Composition::Cancel => return self.field.compose(c),
            Composition::Preedit(t, cursor) => (t, cursor),
            Composition::Commit(t) => (t, None),
        };
        let digits = number_text(t);
        match c {
            // Provisional: a cancel takes it back, so it is not an edit
            // until it is committed (M97/T97.25). The input method's
            // cursor (M100/T100.31) is carried through the filter: where
            // it falls in the filtered text is what the filter keeps of
            // the text before it.
            Composition::Preedit(..) => {
                let cursor = cursor.map(|(_, e)| {
                    let k = Composition::preedit_caret(Some((e, e)), t.len(), |b| t.is_char_boundary(b));
                    let k = number_text(&t[..k]).len();
                    (k, k)
                });
                self.field.compose(Composition::Preedit(&digits, cursor))
            }
            _ => {
                let took = self.field.compose(Composition::Commit(&digits));
                self.edited |= took;
                took
            }
        }
    }

    /// **Forwarded, filtered** — M45/T45.7. This node shares its index
    /// with the field it owns, so the host's paste reaches here and not
    /// the field; the provided `None` would have turned a paste back into
    /// typing. The number rule `on_event` applies to a keystroke applies
    /// here to the whole string: what is not a digit, a point or a sign
    /// is dropped, and the rest is one edit.
    fn paste(&mut self, text: &str) -> Option<usize> {
        let before = text_sig(self.field.as_str());
        let n = self.field.paste(&number_text(text));
        // An edit when it inserted anything or replaced a selection
        // (M97/T97.25).
        self.edited |= n > 0 || text_sig(self.field.as_str()) != before;
        Some(n)
    }

    /// **Forwarded** — M80/T80.5. This node shares its index with its
    /// field, so the host asks *it* where the caret is; the provided
    /// `None` would put an input method's candidate window at the
    /// window's origin while the composition itself, forwarded above,
    /// still worked.
    fn caret_rect(&self, st: &[NodeState], i: usize) -> Option<fulgurite::display::Rect> {
        self.field.caret_rect(st, i)
    }

    fn node(&self, _i: usize) -> &dyn Node {
        self
    }

    fn node_mut(&mut self, _i: usize) -> &mut dyn Node {
        self
    }

    fulgurite::a11y_items! {
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_role(fulgurite::observe::accesskit::Role::SpinButton);
        // A step only where it would move (M100/T100.5, R-o-close-4): at
        // `max` an Increment moves nothing, so it is not offered — M99's
        // Q6 (a), "advertise what dispatch does".
        if self.value < self.max {
            node.add_action(fulgurite::observe::accesskit::Action::Increment);
        }
        if self.value > self.min {
            node.add_action(fulgurite::observe::accesskit::Action::Decrement);
        }
        node.add_action(fulgurite::observe::accesskit::Action::SetValue);
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        node.set_value(self.field.as_str());
        node.set_numeric_value(self.value as f64);
        node.set_min_numeric_value(self.min as f64);
        node.set_max_numeric_value(self.max as f64);
        node.set_numeric_value_step(self.step as f64);
    }
    }

}

impl<S> fulgurite::event::Handlers<S> for NumberInput {
    fn handler(
        &self,
        _sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &EventCtx)> {
        None
    }
}

// ---- SearchField -----------------------------------------------------

/// The icon's index within a `SearchField`, and the field's.
const SF_ICON: usize = 1;
const SF_FIELD: usize = 2;

/// Part ids — a composite has to publish its insides or nothing can
/// address them (`docs/plan-select.md`). Same caveat as
/// [`crate::surface::PART_CONTENT`]: two in one tree collide, and
/// `W1011` says so.
pub const PART_SEARCH_ICON: &str = "search-icon";
/// The editable field inside a `SearchField`.
pub const PART_SEARCH_FIELD: &str = "search-field";

/// A text field that looks like one: a magnifier, then the text.
///
/// **Escape clears, and so does its ×** — M57/B26. `clear()` existed and
/// nothing called it (`docs/widget-audit.md`, SearchField). The field
/// declines Escape when it has no selection, so the pill takes it; the ×
/// is drawn at the right while there is a query, and a press on it is
/// routed to the pill rather than the field. Enter is
/// [`SearchField::take_submitted`].
pub struct SearchField {
    pub icon: Icon,
    pub field: SearchInput,
    /// What a screen reader announces this control as — M54/T54.3
    /// (R15-F3). Empty by default, and an empty one is not published: a
    /// control with no visible text of its own needs its application to
    /// say what it is for. A field rather than a relation to a sibling
    /// `Label`, so it works inside a `Repeat` row.
    ///
    /// **Only with `a11y`**: a build nobody can read aloud — the firmware
    /// — does not carry it (its `Ui` is a const-asserted size). Write it
    /// through `set_label`, which every build has.
    label: fulgurite::widget::SpokenName,
    /// Its own width from layout, for which part a press is on.
    width: f32,
    /// Its resolved right padding from layout, which the × is drawn
    /// inside — M95/T95.5 (R-i-text-3). `on_x` hard-coded 12, so under
    /// any other padding a press on the drawn × focused the field instead.
    /// `Toast` keeps the same for its ×.
    pad_right: f32,
    /// A press began on the ×: the release clears only if so.
    on_clear: bool,
}

impl Default for SearchField {
    fn default() -> Self {
        SearchField {
            icon: Icon::new(Symbol::Search),
            field: crate::input::TextInput::default(),
            label: fulgurite::widget::SpokenName::NONE,
            width: 0.0,
            pad_right: 0.0,
            on_clear: false,
        }
    }
}

impl SearchField {
    pub fn new(text: &str) -> Self {
        let mut s = SearchField::default();
        s.field.set_str(text);
        s
    }

    pub fn as_str(&self) -> &str {
        self.field.as_str()
    }

    /// Empty the query. Returns whether anything changed, so a caller
    /// can skip a re-search.
    pub fn clear(&mut self) -> bool {
        if self.field.as_str().is_empty() {
            return false;
        }
        self.field.set_str("");
        true
    }

    /// Whether Enter was pressed since the last call — and clears it.
    pub fn take_submitted(&mut self) -> bool {
        self.field.take_submitted()
    }

    /// Gap between the magnifier and the text.
    const GAP: f32 = 8.0;
    /// The ×'s column, inside the right padding.
    const CLEAR_W: f32 = 20.0;

    fn has_clear(&self) -> bool {
        !self.field.as_str().is_empty()
    }

    /// Whether a point `x` from the pill's left edge is on the ×: its
    /// column as `paint` draws it, and the padding right of it.
    fn on_x(&self, x: f32) -> bool {
        self.has_clear() && x >= self.width - self.pad_right - Self::CLEAR_W
    }
}

pub struct SearchFieldTable;

impl SearchFieldTable {
    const N: usize = 3;
    const ARRAY: [NodeDesc; Self::N] = {
        let mut t = [NodeDesc::EMPTY; Self::N];
        t[0] = NodeDesc::new(1, NO_PARENT, 0, 2, NodeDesc::CONTAINER);
        t[SF_ICON] = NodeDesc::new(0, 0, SF_FIELD as u32, 0, 0).with_id(PART_SEARCH_ICON);
        t[SF_FIELD] =
            NodeDesc::new(0, 0, 0, 0, NodeDesc::FOCUSABLE).with_id(PART_SEARCH_FIELD);
        t
    };
    pub const SLICE: &'static [NodeDesc] = &Self::ARRAY;

    const SEED_ARRAY: [Seed; Self::N] = {
        let mut s = [Seed::WIDGET; Self::N];
        s[0] = Seed::new(<SearchField as Widget>::KIND, <SearchField as Widget>::type_defaults, Fields::of(&[
                Fields::WIDTH,
                Fields::HEIGHT,
                Fields::PADDING,
                Fields::BACKGROUND,
                Fields::BORDER,
                Fields::BACKGROUND_FILL,
                Fields::RADIUS,
                Fields::CURSOR,
                Fields::VISIBLE,
                // The pill's x is its own hit (M94/T94.12, R-h-close-6,
                // measured by `tests/style_reads.rs`), so the pointer on it
                // shades the pill's background by the dims.
                Fields::PRESSED_DIM,
                Fields::HOVER_DIM,
                Fields::TRANSITION,
            ])).with_roles(fulgurite::style::SeedRoles::NONE.background(fulgurite::style::Role::Raised).border(fulgurite::style::Role::Border));
        s[SF_ICON] = <Icon as Widget>::SEEDS[0];
        // **Its own kind, `searchinput`** — M57/C5. The field inside the
        // pill is a `TextInput`, and seeded as one it answered to every
        // `Kind("textinput")` rule: the showcase's gave it a 220 px
        // bordered box of its own, and the pill drew a box inside a box
        // with 60 px of dead space (`docs/widget-audit.md`, SearchField).
        // The same defaults and reads; a different name, so a sheet
        // styling text fields does not reach into this one.
        // Since M92/T92.96 the kind is the field's type's
        // ([`crate::input::InputKind`]), so the seed and the instance agree.
        s[SF_FIELD] = <SearchInput as Widget>::SEEDS[0];
        s
    };
    pub const SEED_SLICE: &'static [Seed] = &Self::SEED_ARRAY;
}

/// A `SearchField`'s field: a text input of its own kind, `searchinput`
/// (M57/C5, and M92/T92.96 for the instance).
pub type SearchInput = crate::input::TextInput<alloc::string::String, SearchKind>;

/// [`SearchInput`]'s kind.
#[derive(Debug, Clone, Copy, Default)]
pub struct SearchKind;

impl crate::input::InputKind for SearchKind {
    const KIND: &'static str = "searchinput";
}

impl Widget for SearchField {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = SearchFieldTable::N;
    const DEPTH: usize = 2;
    const STACK: usize = ::fulgurite::desc::WRAPPER_STACK_BYTES + ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] = SearchFieldTable::SLICE;
    const KIND: &'static str = "searchfield";
    const SEEDS: &'static [Seed] = SearchFieldTable::SEED_SLICE;

    fn type_defaults() -> Style {
        Style {
            width: Length::FILL,
            height: Length::Fixed(38.0),
            padding: Edges { left: 12.0, right: 12.0, top: 8.0, bottom: 8.0 },
            background: Color(0xf3, 0xf5, 0xf9, 0xff),
            border_width: 1,
            border_color: Color(0xc6, 0xcd, 0xd8, 0xff),
            radius: 19.0,
            cursor: fulgurite::style::Cursor::Text,
            ..Style::default()
        }
    }
}

impl Node for SearchField {
    /// The × takes a press (`on_event`), from the pill, which is not
    /// focusable (its field is); so a split's grab margin over it yields
    /// (M100/T100.4, `hit::claims_press`).
    fn takes_press(&self, local: Point) -> bool {
        self.on_x(local.x)
    }
    fulgurite::node_count!();
    fn kind_name(&self) -> &'static str {
        <Self as Widget>::KIND
    }

    fn defaults(&self) -> Style {
        <Self as Widget>::type_defaults()
    }

    fn layout(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let me = style[i];
        if !me.visible {
            return fulgurite::ops::hide_subtree(st, i, limits, Self::NODE_COUNT);
        }
        // **Its own width first** — M57/B26. The children were laid out
        // across the *offered* width, so a `Fixed(220)` pill in a 400 px
        // row put a 328 px field in it, running 148 px past its right
        // edge; the caret at a long query's end was drawn outside the
        // pill. `within_own_size` is M56's answer to the same defect in
        // the derive; a hand-written wrapper has to ask for it.
        let inner = fulgurite::ops::inner_limits(fulgurite::ops::within_own_size(limits, &me), me.padding);
        // **Loose limits for the icon.** A `SearchField` is `FILL`, so
        // its own `min_w` is the width its parent insisted on — and
        // `resolve_self` clamps a `Fixed` *up* to `min_w`. Handing the
        // icon `inner` unchanged made a 20 px magnifier resolve to 296,
        // centred in the pill, with the text pushed off the right edge:
        // `ui.getAppliedStyles` reported `Fixed(20.0)` while the box was
        // 296 wide, which is the tell.
        //
        // A wrapper that wants a child to shrink has to say so; the
        // maximum is inherited, the minimum is not.
        let loose = Constraints { min_w: 0.0, max_w: inner.max_w, min_h: 0.0, max_h: inner.max_h };
        let ic = self.icon.layout(cx, loose, style, st, i + SF_ICON);
        // The field takes what is left after the icon and the gap.
        let clear = if self.has_clear() { Self::CLEAR_W } else { 0.0 };
        let rest = Constraints {
            min_w: 0.0,
            max_w: (inner.max_w - ic.w - Self::GAP - clear).max(0.0),
            min_h: 0.0,
            max_h: inner.max_h,
        };
        let f = self.field.layout(cx, rest, style, st, i + SF_FIELD);
        let content = Size {
            w: limits.max_w,
            h: ic.h.max(f.h) + me.padding.vertical(),
        };
        let s = fulgurite::ops::resolve_self(limits, &me, content);
        self.width = s.w;
        self.pad_right = me.padding.right;
        fulgurite::ops::record_painted(st, i, limits, s, &me)
    }

    fn place(&mut self, origin: Point, style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = origin;
        let p = style[i].padding;
        let h = st[i].size.h;
        // Both centred on the field's own middle, so the magnifier sits
        // on the text's line rather than on the box's top edge.
        let iw = st[i + SF_ICON].size.w;
        let ih = st[i + SF_ICON].size.h;
        let fh = st[i + SF_FIELD].size.h;
        self.icon.place(
            Point { x: origin.x + p.left, y: origin.y + (h - ih) / 2.0 },
            style,
            st,
            i + SF_ICON,
        );
        self.field.place(
            Point { x: origin.x + p.left + iw + Self::GAP, y: origin.y + (h - fh) / 2.0 },
            style,
            st,
            i + SF_FIELD,
        );
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        if st[i].size.w <= 0.0 || st[i].size.h <= 0.0 {
            return;
        }
        let r = fulgurite::ops::rect_of(&st[i]);
        fulgurite::ops::fill(st, i, out);
        out.rounded_rect(r, st[i].bg, st[i].radius);
        fulgurite::ops::border(st, i, out);
        fulgurite::ops::paint_child(&self.icon, st, i + SF_ICON, out);
        fulgurite::ops::paint_child(&self.field, st, i + SF_FIELD, out);
        if self.has_clear() {
            // The ×, in the icon's colour: it is the same kind of mark.
            let c = st[i + SF_ICON].fg;
            let (cx, cy, d) = (r[2] - st[i].pad.2 - Self::CLEAR_W / 2.0, (r[1] + r[3]) / 2.0, 4.0);
            out.line(Point { x: cx - d, y: cy - d }, Point { x: cx + d, y: cy + d }, 1.5, c);
            out.line(Point { x: cx - d, y: cy + d }, Point { x: cx + d, y: cy - d }, 1.5, c);
        }
    }

    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        match ev {
            // The field declined it: it had no selection to drop.
            Event::Key { key: Key::Escape, down: true } => self.clear(),
            // Only a press aimed at the pill itself — the × — and not one
            // the field declined on its way up.
            Event::PointerDown { .. } if cx.target == cx.node => {
                self.on_clear = self.on_x(cx.local.x);
                self.on_clear
            }
            Event::PointerUp { .. } if cx.target == cx.node => {
                let hit = core::mem::take(&mut self.on_clear) && self.on_x(cx.local.x);
                hit && self.clear()
            }
            // **A cancel forgets the press** (M96/T96.4, R-j-close-4): it
            // stayed latched, so a later release over the × from a press
            // that began elsewhere cleared the field.
            Event::PointerCancel { .. } => {
                self.on_clear = false;
                false
            }
            _ => false,
        }
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<fulgurite::Hit> {
        if !fulgurite::hit::contains(&st[i], x, y) {
            return None;
        }
        // The × is the pill's own: a press there must not put a caret in
        // the field.
        if self.on_x(x - st[i].pos.x) {
            return Some(fulgurite::Hit {
                node: i as u32,
                inner: None,
                local: Point { x: x - st[i].pos.x, y: y - st[i].pos.y },
            });
        }
        // **The field, wherever inside the box the click landed.** The
        // icon is decoration and `Icon` declines a hit anyway; falling
        // through to the *container* would focus nothing, so clicking
        // the padding would do nothing and the control would feel dead
        // at its edges.
        self.field.hit(st, i + SF_FIELD, x, y).or(Some(fulgurite::Hit {
            node: (i + SF_FIELD) as u32,
            inner: None,
            local: Point {
                x: x - st[i + SF_FIELD].pos.x,
                y: y - st[i + SF_FIELD].pos.y,
            },
        }))
    }

    fn node(&self, k: usize) -> &dyn Node {
        match k {
            SF_ICON => &self.icon,
            SF_FIELD => &self.field,
            _ => self,
        }
    }

    fn node_mut(&mut self, k: usize) -> &mut dyn Node {
        match k {
            SF_ICON => &mut self.icon,
            SF_FIELD => &mut self.field,
            _ => self,
        }
    }

    fulgurite::a11y_items! {
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_role(fulgurite::observe::accesskit::Role::SearchInput);
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        // What the field shows (M104/T104.8): bullets, if an application
        // masked it.
        node.set_value(self.field.shown());
    }
    }
}

impl<S> fulgurite::event::Handlers<S> for SearchField {
    fn handler(
        &self,
        _sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &EventCtx)> {
        None
    }
}

impl NumberInput {
    /// Name this control for a screen reader (M54/T54.3). A no-op in a build without `a11y`, which
    /// carries no name.
    pub fn set_label(&mut self, label: impl Into<fulgurite::widget::SpokenName>) {
        self.label = label.into();
    }

    /// The name [`set_label`](Self::set_label) wrote. Empty when
    /// nothing did, and in a build without the core's `a11y`, which
    /// stores none (M92/T92.23, R-g-widgets-8).
    pub fn label(&self) -> &str {
        self.label.get()
    }
}

impl SearchField {
    /// Name this control for a screen reader (M54/T54.3). A no-op in a build without `a11y`, which
    /// carries no name.
    ///
    /// **The field takes the name too** (R-h-text-7): focus goes to the
    /// inner field (`PART_SEARCH_FIELD`), which is the node a reader
    /// announces, and it was left unnamed while the pill, which never
    /// takes focus, carried the name.
    pub fn set_label(&mut self, label: impl Into<fulgurite::widget::SpokenName>) {
        let label: fulgurite::widget::SpokenName = label.into();
        self.label = label.clone();
        self.field.set_label(label.clone());
    }

    /// The name [`set_label`](Self::set_label) wrote. Empty when
    /// nothing did, and in a build without the core's `a11y`, which
    /// stores none (M92/T92.23, R-g-widgets-8).
    pub fn label(&self) -> &str {
        self.label.get()
    }
}
