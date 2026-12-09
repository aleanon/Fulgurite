//! `RangeSlider` — M27/T27.5, moved out of `field.rs` by M92/T92.44
//! (R-g-widgets-5).
//!
//! `field.rs` is behind `alloc` because `NumberInput` and `SearchField`
//! hold a `TextInput<String>`. This widget holds two numbers and
//! allocates in neither layout, paint nor events, so it was unavailable to
//! the leaf tier only by where it was written. Its accessible body is the
//! core's `a11y` feature's, as every widget's is.

use fulgurite::desc::{Constraints, NodeDesc, NodeState, Size, NO_PARENT};
use fulgurite::display::{Color, Painter};
use fulgurite::event::{Event, EventCtx, Key};
use fulgurite::style::{Fields, Length, Seed, Style};
use fulgurite::widget::{Node, Widget};
use fulgurite::LayoutCx;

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
    /// A handle's diameter from the last layout. A handle's *centre*
    /// travels `[knob / 2, track_w - knob / 2]`, and the pointer maps over
    /// that span, so the value under a handle is the value drawn there —
    /// `Slider::knob`'s rule (M57/B14), which this widget missed
    /// (R-h-widgets-3).
    knob: f32,
    /// Where on the handle the press landed, from its centre, for the
    /// gesture in flight: a press on a handle keeps that offset and the
    /// handle does not jump. Zero for a press on the track, which jumps
    /// the nearer handle there. `Slider::grab`, for either handle.
    grab: f32,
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
        RangeSlider { low: 0.0, high: 1.0, step: 0.05, high_active: false, track_w: 0.0, knob: 0.0, grab: 0.0,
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

    /// The value a pointer at `local_x` selects, less the grip: a handle's
    /// centre travels half a knob in from either end, as `Slider::at`'s.
    fn at(&self, local_x: f32) -> f32 {
        let span = self.track_w - self.knob;
        if span <= 0.0 {
            return if self.high_active { self.high } else { self.low };
        }
        fulgurite::num::clamp((local_x - self.grab - self.knob / 2.0) / span, 0.0, 1.0)
    }

    /// A handle's centre at value `v`, from the track's left edge.
    fn centre(&self, v: f32) -> f32 {
        self.knob / 2.0 + (self.track_w - self.knob).max(0.0) * v
    }

    fn drag_to(&mut self, at: f32) -> bool {
        if self.high_active {
            self.set_high(at)
        } else {
            self.set_low(at)
        }
    }

    /// Step the active handle by `by`. **Collapsed, the step's direction
    /// picks the handle** — M100/T100.5 (R-o-widgets-other-3), `nearest`'s
    /// M57/B25 rule for the keyboard and a reader's `Increment`: a forward
    /// step takes the high handle, a backward one the low, and the handle
    /// taken stays active. Stepping the low handle forward there moved
    /// nothing, since `set_low` clamps to `high`, so a range collapsed by
    /// key or by `SetValue` could not be opened again but by pointer.
    fn nudge(&mut self, by: f32) -> bool {
        if self.low == self.high && by.is_finite() && by != 0.0 {
            self.high_active = by > 0.0;
        }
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
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] =
        &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::FOCUSABLE)];
    const KIND: &'static str = "rangeslider";
    /// **`Slider`'s mask, measured** (`tests/style_reads.rs`, M94/T94.12).
    /// It declared `BORDER`, which nothing here paints, and left out what a
    /// focused, hovered or pressed range reads: the host's ring takes
    /// `radius`, and `record_painted` shades the track by the dims. A
    /// border is not drawn, as on `Slider`: two handles on a track have no
    /// box a frame would outline, so a `border` rule is reported by `W1010`.
    const SEEDS: &'static [Seed] =
        &[Seed::new(<RangeSlider as Widget>::KIND, <RangeSlider as Widget>::type_defaults, Fields::of(&[
                Fields::WIDTH,
                Fields::HEIGHT,
                Fields::BACKGROUND,
                Fields::COLOR,
                Fields::FOCUS_RING,
                Fields::CURSOR,
                Fields::VISIBLE,
                Fields::RADIUS,
                Fields::PRESSED_DIM,
                Fields::HOVER_DIM,
                Fields::TRANSITION,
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
        self.knob = s.h * 0.75;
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
        // A handle's centre travels half a knob in from either end, so the
        // value the pointer picks is the value drawn under it (`Slider`'s
        // M57/B14 geometry; R-h-widgets-3).
        let d = h * 0.75;
        let span = (w - d).max(0.0);
        let (xl, xh) = (r[0] + d / 2.0 + span * self.low, r[0] + d / 2.0 + span * self.high);
        if xh > xl {
            out.rounded_rect([xl, mid - t / 2.0, xh, mid + t / 2.0], s.fg, t / 2.0);
        }
        for (x, high) in [(xl, false), (xh, true)] {
            // The handle the keyboard moves is drawn larger while focused
            // (M57/B25): with two identical handles nothing said which.
            let d = if s.focused && high == self.high_active { d * 1.25 } else { d };
            // **Inside the box** — M95/T95.11 (R-i-widgets-7). About its
            // centre, the larger handle at an end reached an eighth of a
            // knob past the box (2.25 px at 24 px), ink a parent's clip
            // cut and no hit could reach; it is moved in instead, which
            // at an end is the same 0.125 of a knob.
            let x0 = (x - d / 2.0).max(r[0]).min(r[2] - d);
            out.rounded_rect([x0, mid - d / 2.0, x0 + d, mid + d / 2.0], s.fg, d / 2.0);
        }
    }

    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        match ev {
            // **On a handle, keep the grip; on the track, jump the nearer
            // one there** — `Slider`'s M57/B14 rule (R-h-widgets-3). The
            // pointer mapped over the whole width while the handles were
            // drawn half a knob in, so a press on a handle's drawn centre
            // at either end moved it.
            Event::PointerDown { .. } => {
                self.grab = 0.0;
                self.high_active = self.nearest(self.at(cx.local.x));
                let v = if self.high_active { self.high } else { self.low };
                let off = cx.local.x - self.centre(v);
                if off.abs() <= self.knob / 2.0 {
                    self.grab = off;
                }
                self.drag_to(self.at(cx.local.x));
                true
            }
            // Only while a press is held: `dispatch` gives the captured
            // node every move, and a range that followed an unpressed
            // pointer would be unusable.
            Event::PointerMove { .. } => self.drag_to(self.at(cx.local.x)),
            Event::Key { key: Key::Right, down: true } => self.nudge(self.step),
            Event::Key { key: Key::Left, down: true } => self.nudge(-self.step),
            // Up/Down as well as Left/Right, and a page is ten steps, on
            // the active handle — `Slider`'s M57/B14 keys. This widget
            // holds the arrows (`owns_arrows`), so Up and Down were
            // swallowed and did nothing (R-h-widgets-3).
            Event::Key { key: Key::Up, down: true } => self.nudge(self.step),
            Event::Key { key: Key::Down, down: true } => self.nudge(-self.step),
            // **Consumed at an end too** (M95/T95.4, R-i-close-3), with
            // Home and End below: a key that moved no handle bubbled to an
            // enclosing `ScrollView` and scrolled the page.
            Event::Key { key: Key::PageUp, down: true } => {
                self.nudge(self.step * 10.0);
                true
            }
            Event::Key { key: Key::PageDown, down: true } => {
                self.nudge(-self.step * 10.0);
                true
            }
            // A screen reader's step and set, on the active handle, as
            // the arrow keys do (M54/T54.4).
            Event::Action { action: fulgurite::Action::Increment, .. } => self.nudge(self.step),
            Event::Action { action: fulgurite::Action::Decrement, .. } => self.nudge(-self.step),
            Event::Action { action: fulgurite::Action::SetValue(v), .. } => self.drag_to(*v),
            Event::Key { key: Key::Home, down: true } => {
                self.high_active = false;
                self.set_low(0.0);
                true
            }
            Event::Key { key: Key::End, down: true } => {
                self.high_active = true;
                self.set_high(1.0);
                true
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
        // A step only where `nudge` would move a handle (M100/T100.5,
        // R-o-close-5; M99's Q6 (a), "advertise what dispatch does"):
        // collapsed, forward is the high handle's and backward the low's;
        // otherwise the active handle's, which the other one bounds.
        let (up, down) = if self.low == self.high {
            (self.high < 1.0, self.low > 0.0)
        } else if self.high_active {
            (self.high < 1.0, self.high > self.low)
        } else {
            (self.low < self.high, self.low > 0.0)
        };
        if up {
            node.add_action(fulgurite::observe::accesskit::Action::Increment);
        }
        if down {
            node.add_action(fulgurite::observe::accesskit::Action::Decrement);
        }
        node.add_action(fulgurite::observe::accesskit::Action::SetValue);
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        // Both bounds as a readable value, so a drive need not compare
        // screenshots to see a handle move.
        node.set_value(fulgurite::observe::alloc::format!("{:.2}..{:.2}", self.low, self.high));
        // The numeric value is the handle the keyboard and a reader's
        // Increment move, and the step is theirs, as `Slider` publishes it
        // (R-h-widgets-3: it published `low` whichever handle was active,
        // and no step).
        node.set_numeric_value(if self.high_active { self.high } else { self.low } as f64);
        node.set_min_numeric_value(0.0);
        node.set_max_numeric_value(1.0);
        node.set_numeric_value_step(self.step as f64);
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

/// `clamp` that keeps a NaN out of the stored value.
///
/// `f32::clamp` panics when the bounds are unordered and returns NaN for
/// a NaN input; a field whose value is NaN formats as "NaN" and never
/// parses back, so it is a state with no way out. The last good value is
/// the honest answer, and it is what this returns: `last` for a
/// non-finite `v`. **That was not true until M55/T55.7** (R16-F11) -- it
/// returned `lo`, so a NaN step reset a field to its minimum and a range
/// handle to 0. A non-finite step is therefore no step.
pub(crate) fn clamp_finite(v: f32, lo: f32, hi: f32, last: f32) -> f32 {
    if !v.is_finite() {
        return last;
    }
    fulgurite::num::clamp(v, lo, hi.max(lo))
}
