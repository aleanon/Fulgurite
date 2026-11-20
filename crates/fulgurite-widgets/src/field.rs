//! M27/T27.5 — the fields: `NumberInput`, `RangeSlider`, `SearchField`.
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
    /// Digits after the point when the value is written back.
    pub decimals: u8,
    /// Whether it had focus last frame, so `layout` can see a blur.
    was_focused: bool,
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
            label: fulgurite::widget::SpokenName::NONE,
        };
        n.set_value(value);
        n
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn as_str(&self) -> &str {
        self.field.as_str()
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
    pub fn set_value(&mut self, v: f32) -> bool {
        let v = clamp_finite(v, self.min, self.max, self.value);
        let text = format_fixed(v, self.decimals);
        let changed = v != self.value || self.field.as_str() != text;
        self.value = v;
        if self.field.as_str() != text {
            self.field.set_str(&text);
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
        match parse_decimal(self.field.as_str()) {
            Some(v) => self.set_value(v),
            None => self.set_value(self.value),
        }
    }

    /// Step by `by` **from what the field shows** — M57/B24. This added to
    /// the last committed value and threw the typed text away: type "3"
    /// into a field holding 10, press Up, and it read 10.00 rather than
    /// 3.50 (`docs/widget-audit.md`, NumberInput). Text that does not parse
    /// steps from the committed value, as before.
    fn nudge(&mut self, by: f32) -> bool {
        let base = parse_decimal(self.field.as_str()).unwrap_or(self.value);
        self.set_value(base + by)
    }
}

/// `clamp` that keeps a NaN out of the stored value.
///
/// `f32::clamp` panics when the bounds are unordered and returns NaN for
/// a NaN input; a field whose value is NaN formats as "NaN" and never
/// parses back, so it is a state with no way out. The last good value is
/// the honest answer, and it is what this returns: `last` for a
/// non-finite `v`. **That was not true until M55/T55.7** (R16-F11) -- it
/// returned `lo`, so a NaN step reset a field to its minimum and a range
/// handle to 0. A non-finite step is therefore no step.
fn clamp_finite(v: f32, lo: f32, hi: f32, last: f32) -> f32 {
    if !v.is_finite() {
        return last;
    }
    fulgurite::num::clamp(v, lo, hi.max(lo))
}

/// `{:.n}` without `std`'s formatter — `alloc` has one, but the rounding
/// has to be explicit anyway to keep the text and the value in step.
fn format_fixed(v: f32, decimals: u8) -> alloc::string::String {
    use alloc::format;
    match decimals {
        0 => format!("{:.0}", v),
        1 => format!("{:.1}", v),
        2 => format!("{:.2}", v),
        _ => format!("{:.3}", v),
    }
}

/// Parse a decimal, refusing everything `is_number_char` would have let
/// through that is not actually a number.
fn parse_decimal(s: &str) -> Option<f32> {
    let t = s.trim();
    if t.is_empty() || t == "-" || t == "." || t == "-." {
        return None;
    }
    t.parse::<f32>().ok().filter(|v| v.is_finite())
}

/// The characters a number field accepts at all.
///
/// Checked here rather than left to `parse` on commit, because a field
/// that accepts `abc` and silently reverts on blur has taught the user
/// nothing and lost their keystrokes twice.
fn is_number_char(ch: char) -> bool {
    ch.is_ascii_digit() || ch == '.' || ch == '-'
}

impl Widget for NumberInput {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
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
            Event::Text { ch } => {
                if !is_number_char(*ch) {
                    // Consumed: the field must not see it, and the
                    // parent must not treat it as unhandled text.
                    return true;
                }
                self.field.on_event(ev, cx)
            }
            Event::Key { key: Key::Up, down: true } => self.nudge(self.step),
            Event::Key { key: Key::Down, down: true } => self.nudge(-self.step),
            Event::Key { key: Key::PageUp, down: true } => self.nudge(self.step * 10.0),
            Event::Key { key: Key::PageDown, down: true } => self.nudge(self.step * -10.0),
            Event::Key { key: Key::Enter, down: true } => self.commit(),
            // A screen reader's step and set (M54/T54.4), as the arrow
            // keys and a typed number do.
            Event::Action { action: fulgurite::Action::Increment, .. } => self.nudge(self.step),
            Event::Action { action: fulgurite::Action::Decrement, .. } => self.nudge(-self.step),
            Event::Action { action: fulgurite::Action::SetValue(v), .. } => self.set_value(*v),
            _ => self.field.on_event(ev, cx),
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
        let t = match c {
            Composition::Cancel => return self.field.compose(c),
            Composition::Preedit(t) | Composition::Commit(t) => t,
        };
        let digits: alloc::string::String = t.chars().filter(|c| is_number_char(*c)).collect();
        match c {
            Composition::Preedit(_) => self.field.compose(Composition::Preedit(&digits)),
            _ => self.field.compose(Composition::Commit(&digits)),
        }
    }

    /// **Forwarded, filtered** — M45/T45.7. This node shares its index
    /// with the field it owns, so the host's paste reaches here and not
    /// the field; the provided `None` would have turned a paste back into
    /// typing. The number rule `on_event` applies to a keystroke applies
    /// here to the whole string: what is not a digit, a point or a sign
    /// is dropped, and the rest is one edit.
    fn paste(&mut self, text: &str) -> Option<usize> {
        let digits: alloc::string::String = text.chars().filter(|c| is_number_char(*c)).collect();
        Some(self.field.paste(&digits))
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
        node.add_action(fulgurite::observe::accesskit::Action::Increment);
        node.add_action(fulgurite::observe::accesskit::Action::Decrement);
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

// ---- RangeSlider -----------------------------------------------------

/// Two handles on one track: a low bound and a high one.
///
/// **They cannot cross**, and that is the whole widget. A pair of
/// `Slider`s side by side is not a range: nothing stops the low one
/// passing the high one, and the moment it does the filled span between
/// them is inverted and the control lies about what it selects.
///
/// One node, like `Slider`, and for the same reason: two handles on one
/// track is one thing to click, and splitting it would make the track a
/// container whose children overlap — which is what `W1004` reports.
pub struct RangeSlider {
    low: f32,
    high: f32,
    /// How far an arrow key moves the focused handle. A range only
    /// draggable by mouse is not an accessible range — `Slider::step`'s
    /// argument, unchanged.
    pub step: f32,
    /// Which handle the keyboard and the current drag address.
    high_active: bool,
    /// Track width from the last layout; `on_event` sees only `local`.
    /// `Slider::track_w` exists for exactly this and says why.
    track_w: f32,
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

impl Default for RangeSlider {
    fn default() -> Self {
        RangeSlider { low: 0.0, high: 1.0, step: 0.05, high_active: false, track_w: 0.0,
            label: fulgurite::widget::SpokenName::NONE,
        }
    }
}

impl RangeSlider {
    /// A range from `low` to `high`, put in order once (M55/T55.7).
    pub fn new(low: f32, high: f32) -> Self {
        let (low, high) = if low > high { (high, low) } else { (low, high) };
        let mut r = RangeSlider::default();
        r.set_low(low);
        r.set_high(high);
        r
    }

    pub fn low(&self) -> f32 {
        self.low
    }

    pub fn high(&self) -> f32 {
        self.high
    }

    /// Set the low bound. Clamped to `0.0..=high`, so it can meet the
    /// high handle but never pass it.
    pub fn set_low(&mut self, v: f32) -> bool {
        let v = clamp_finite(v, 0.0, self.high, self.low);
        let changed = v != self.low;
        self.low = v;
        changed
    }

    /// Set the high bound. Clamped to `low..=1.0`.
    pub fn set_high(&mut self, v: f32) -> bool {
        let v = clamp_finite(v, self.low, 1.0, self.high);
        let changed = v != self.high;
        self.high = v;
        changed
    }

    /// Which handle a press at `x` (a fraction of the track) should take.
    ///
    /// The nearer one, and the **high** one when they are equal — so a
    /// range collapsed to a point can still be opened. Taking the low
    /// one there would pin it: `set_low` clamps to `high`, so dragging
    /// right would move nothing.
    fn nearest(&self, at: f32) -> bool {
        // **Collapsed, the side of the press decides** — M57/B25. Taking
        // the high handle whenever the two were equal opened the range to
        // the right only: `set_high` clamps to `low`, so a drag left moved
        // nothing, and the low bound could never be reached again by
        // pointer (`docs/widget-audit.md`, RangeSlider).
        if self.low == self.high {
            return at >= self.high;
        }
        let (dl, dh) = ((at - self.low).abs(), (at - self.high).abs());
        dh <= dl
    }

    fn drag_to(&mut self, at: f32) -> bool {
        if self.high_active {
            self.set_high(at)
        } else {
            self.set_low(at)
        }
    }

    fn nudge(&mut self, by: f32) -> bool {
        if self.high_active {
            self.set_high(self.high + by)
        } else {
            self.set_low(self.low + by)
        }
    }
}

impl Widget for RangeSlider {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] =
        &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::FOCUSABLE)];
    const KIND: &'static str = "rangeslider";
    const SEEDS: &'static [Seed] =
        &[Seed::new(<RangeSlider as Widget>::KIND, <RangeSlider as Widget>::type_defaults, Fields::of(&[
                Fields::WIDTH,
                Fields::HEIGHT,
                Fields::BACKGROUND,
                Fields::BORDER,
                Fields::COLOR,
                Fields::FOCUS_RING,
                Fields::CURSOR,
                Fields::VISIBLE,
            ])).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Accent).background(fulgurite::style::Role::Track))];

    fn type_defaults() -> Style {
        Style {
            width: Length::FILL,
            height: Length::Fixed(24.0),
            background: Color(0xd6, 0xdc, 0xe6, 0xff),
            color: Color(0x2f, 0x6b, 0xff, 0xff),
            ..Style::default()
        }
    }
}

impl Node for RangeSlider {
    /// Arrows move a thumb, so they never leave this control
    /// (M44/T44.1; [`Node::owns_arrows`]).
    fn owns_arrows(&self) -> bool {
        true
    }

    // `kind_name` and `defaults` come from `fulgurite::leaf_common!` below.
    fn layout(
        &mut self,
        _cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let me = style[i];
        if !me.visible {
            return fulgurite::ops::hide_subtree(st, i, limits, 1);
        }
        let s = fulgurite::ops::resolve_self(limits, &me, Size { w: limits.max_w, h: 24.0 });
        self.track_w = s.w;
        fulgurite::ops::record_painted(st, i, limits, s, &me)
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = fulgurite::ops::rect_of(s);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        // `Slider`'s geometry, with the fill between the handles rather
        // than from the left edge — which is the only visual difference
        // and the one that says "range" rather than "amount".
        let t = (h * 0.25).max(2.0);
        let mid = r[1] + h / 2.0;
        out.rounded_rect([r[0], mid - t / 2.0, r[2], mid + t / 2.0], s.bg, t / 2.0);
        let (xl, xh) = (r[0] + w * self.low, r[0] + w * self.high);
        if xh > xl {
            out.rounded_rect([xl, mid - t / 2.0, xh, mid + t / 2.0], s.fg, t / 2.0);
        }
        let d = h * 0.75;
        for (x, high) in [(xl, false), (xh, true)] {
            // The handle the keyboard moves is drawn larger while focused
            // (M57/B25): with two identical handles nothing said which.
            let d = if s.focused && high == self.high_active { d * 1.25 } else { d };
            let kx = fulgurite::num::clamp(x - d / 2.0, r[0], r[2] - d);
            out.rounded_rect([kx, mid - d / 2.0, kx + d, mid + d / 2.0], s.fg, d / 2.0);
        }
    }

    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        let at = |x: f32, w: f32| if w > 0.0 { fulgurite::num::clamp(x / w, 0.0, 1.0) } else { 0.0 };
        match ev {
            Event::PointerDown { .. } => {
                let f = at(cx.local.x, self.track_w);
                self.high_active = self.nearest(f);
                self.drag_to(f);
                true
            }
            // Only while a press is held: `dispatch` gives the captured
            // node every move, and a range that followed an unpressed
            // pointer would be unusable.
            Event::PointerMove { .. } => self.drag_to(at(cx.local.x, self.track_w)),
            Event::Key { key: Key::Right, down: true } => self.nudge(self.step),
            Event::Key { key: Key::Left, down: true } => self.nudge(-self.step),
            // A screen reader's step and set, on the active handle, as
            // the arrow keys do (M54/T54.4).
            Event::Action { action: fulgurite::Action::Increment, .. } => self.nudge(self.step),
            Event::Action { action: fulgurite::Action::Decrement, .. } => self.nudge(-self.step),
            Event::Action { action: fulgurite::Action::SetValue(v), .. } => self.drag_to(*v),
            Event::Key { key: Key::Home, down: true } => {
                self.high_active = false;
                self.set_low(0.0)
            }
            Event::Key { key: Key::End, down: true } => {
                self.high_active = true;
                self.set_high(1.0)
            }
            // Arriving by Tab starts at the low handle, by Shift+Tab at the
            // high one, so the next Tab has a stop left to take (M57/B25).
            Event::Focus { gained: true } if cx.target == cx.node => {
                self.high_active = cx.mods.has(fulgurite::event::Mods::SHIFT);
                false
            }
            // **Tab moves between the two handles, then on** — M57/B25.
            // The pass offers Tab to the focused widget first now; this arm
            // was dead code while it did not. Forward from the low handle
            // stops on the high one; backward from the high stops on the
            // low; past either end the Tab is declined and focus moves.
            Event::Key { key: Key::Tab, down: true } => {
                let back = cx.mods.has(fulgurite::event::Mods::SHIFT);
                if back == self.high_active {
                    self.high_active = !back;
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    fulgurite::leaf_common!(RangeSlider, 0);

    fulgurite::a11y_items! {
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_role(fulgurite::observe::accesskit::Role::Slider);
        node.add_action(fulgurite::observe::accesskit::Action::Increment);
        node.add_action(fulgurite::observe::accesskit::Action::Decrement);
        node.add_action(fulgurite::observe::accesskit::Action::SetValue);
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        // Both bounds as a readable value, so a drive need not compare
        // screenshots to see a handle move.
        node.set_value(fulgurite::observe::alloc::format!("{:.2}..{:.2}", self.low, self.high));
        node.set_numeric_value(self.low as f64);
        node.set_min_numeric_value(0.0);
        node.set_max_numeric_value(1.0);
    }
    }

}

impl<S> fulgurite::event::Handlers<S> for RangeSlider {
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
    pub field: crate::input::TextInput<alloc::string::String>,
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
    /// A press began on the ×: the release clears only if so.
    on_clear: bool,
}

impl Default for SearchField {
    fn default() -> Self {
        SearchField {
            icon: Icon::new(Symbol::Search),
            // Answering the kind its seed carries (M92/T92.96).
            field: crate::input::TextInput::default().with_kind(SEARCH_INPUT),
            label: fulgurite::widget::SpokenName::NONE,
            width: 0.0,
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

    /// Whether a point `x` from the pill's left edge is on the ×.
    fn on_x(&self, x: f32) -> bool {
        self.has_clear() && x >= self.width - Self::CLEAR_W - 12.0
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
            ])).with_roles(fulgurite::style::SeedRoles::NONE.background(fulgurite::style::Role::Raised).border(fulgurite::style::Role::Border));
        s[SF_ICON] = <Icon as Widget>::SEEDS[0];
        // **Its own kind, `searchinput`** — M57/C5. The field inside the
        // pill is a `TextInput`, and seeded as one it answered to every
        // `Kind("textinput")` rule: the showcase's gave it a 220 px
        // bordered box of its own, and the pill drew a box inside a box
        // with 60 px of dead space (`docs/widget-audit.md`, SearchField).
        // The same defaults and reads; a different name, so a sheet
        // styling text fields does not reach into this one.
        let mut field = <crate::input::TextInput<alloc::string::String> as Widget>::SEEDS[0];
        field.kind = SEARCH_INPUT;
        s[SF_FIELD] = field;
        s
    };
    pub const SEED_SLICE: &'static [Seed] = &Self::SEED_ARRAY;
}

/// The kind of a `SearchField`'s field, in its seed and on its instance.
const SEARCH_INPUT: &str = "searchinput";

impl Widget for SearchField {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = SearchFieldTable::N;
    const DEPTH: usize = 2;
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
        self.icon.paint(st, i + SF_ICON, out);
        self.field.paint(st, i + SF_FIELD, out);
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
        node.set_value(self.field.as_str());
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
    pub fn set_label(&mut self, label: &'static str) {
        self.label = fulgurite::widget::SpokenName::new(label);
    }

    /// The name [`set_label`](Self::set_label) wrote. Empty when
    /// nothing did, and in a build without the core's `a11y`, which
    /// stores none (M92/T92.23, R-g-widgets-8).
    pub fn label(&self) -> &'static str {
        self.label.get()
    }
}

impl RangeSlider {
    /// Name this control for a screen reader (M54/T54.3). A no-op in a build without `a11y`, which
    /// carries no name.
    pub fn set_label(&mut self, label: &'static str) {
        self.label = fulgurite::widget::SpokenName::new(label);
    }

    /// The name [`set_label`](Self::set_label) wrote. Empty when
    /// nothing did, and in a build without the core's `a11y`, which
    /// stores none (M92/T92.23, R-g-widgets-8).
    pub fn label(&self) -> &'static str {
        self.label.get()
    }
}

impl SearchField {
    /// Name this control for a screen reader (M54/T54.3). A no-op in a build without `a11y`, which
    /// carries no name.
    pub fn set_label(&mut self, label: &'static str) {
        self.label = fulgurite::widget::SpokenName::new(label);
    }

    /// The name [`set_label`](Self::set_label) wrote. Empty when
    /// nothing did, and in a build without the core's `a11y`, which
    /// stores none (M92/T92.23, R-g-widgets-8).
    pub fn label(&self) -> &'static str {
        self.label.get()
    }
}
