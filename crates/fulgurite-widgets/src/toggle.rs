//! Checkbox, radio and switch — plan M11/T11.1.
//!
//! One type with three presentations, chosen by a **const** parameter
//! rather than a field. That matters here: `kind_name` feeds the
//! cascade and the agent's selectors, and `defaults` is snapshotted once
//! when a stylesheet is set. A shape held in a field would make both
//! state-dependent — the hazard `Option::defaults` was fixed for
//! (`docs/plan-review-fixes.md` F3.2) — so `Toggle<S, CHECKBOX>` and
//! `Toggle<S, SWITCH>` are different types that answer differently at
//! compile time.
//!
//! # `on` is a presentation copy, not the truth
//!
//! A toggle does **not** flip itself. The application owns the boolean
//! and `#[bind]` keeps this copy in step, exactly as a `Label`'s text is
//! a copy of application state
//! (`docs/layout-and-storage-decisions.md` §1). A click runs the app's
//! handler, the handler flips the app's field, and the binding writes
//! the result back here before the frame that shows it.
//!
//! That is why there is no `on_event` impl: a widget that flipped itself
//! would consume the event (C3's contract is that `true` stops the
//! walk), the app's handler would never run, and the two copies would be
//! free to disagree. The one place the widget owning state *is* right is
//! a text field, where the data originates at the widget because the
//! user typed it — which is B1, pointing the other way for the same
//! reason.
//!
//! # Border
//!
//! Each shape strokes the border its style names (M104/T104.4, #3) with
//! the radius its body is filled with — a checkbox its style's radius, a
//! radio and a switch half their height — over the body and under the
//! mark. Not `ops::border`, which strokes with the style's radius and
//! would put a square ring around a round radio. No border records no
//! command, so an unbordered toggle paints what it always did.
//!
//! # Radio
//!
//! A radio's "am I selected" is a comparison against a shared value, so
//! the selection lives in application state and each radio binds to it
//! with a `with =` function. That costs one small function per option
//! and it is the honest cost of not inventing a group container
//! (`docs/plan-widgets.md` T11.1 records the alternative).

// `alloc`, not the std prelude: this crate is `no_std` when the
// `std` feature is off (M13/T13.1).
// Only the accesskit `extra` arg needs it, and that is observe-gated.

use fulgurite::desc::{NodeDesc, NodeState, NO_PARENT};
use fulgurite::display::{Color, Painter};
use fulgurite::event::{EventCtx, NodeSel};
use fulgurite::hit::{contains, Hit};
use fulgurite::ops::{record_painted, rect_of, resolve_self};
use fulgurite::style::{Edges, Length, Seed, Style};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, LayoutCx, Point, Size};

/// A square box with a tick.
pub const CHECKBOX: u8 = 0;
/// A circle with a dot — one of a set.
pub const RADIO: u8 = 1;
/// A sliding pill.
pub const SWITCH: u8 = 2;

/// A two-state control. See the module docs for why `SHAPE` is a const
/// and `on` is a copy.
pub struct Toggle<S: 'static, const SHAPE: u8 = CHECKBOX> {
    /// Whether it reads as on. A presentation copy — bind it.
    pub on: bool,
    /// Run on activation: click, Enter or Space. Flip the application's
    /// own field here; the binding writes `on` back. `None` until wired
    /// (the crate's convention, [`crate::ops::Button`]), and a toggle
    /// nobody wired cannot change: `W1014`.
    pub on_toggle: Option<fn(&mut S, &EventCtx)>,
    /// What the control draws *on* itself: the tick, the dot, the knob —
    /// M25/T25.10.
    ///
    /// A field on the widget, where it was a hard-coded white constant
    /// because a third colour on every node of every tree was too dear for
    /// one part of one widget. A field costs bytes only where a toggle is,
    /// which is the shape `Image::tint` already had. White by default.
    ///
    /// **Not `Style::background`, which is what it was before that.** The
    /// original scheme inverted `(body, mark)` across the on/off boundary,
    /// so making the resting grey dark enough to *see* on a light page also
    /// made the tick on a checked box that grey.
    pub mark: Color,
    /// What a screen reader announces this control as — M54/T54.3
    /// (R15-F3). Empty by default, and an empty one is not published: a
    /// control with no visible text of its own needs its application to
    /// say what it is for. A field rather than a relation to a sibling
    /// `Label`, so it works inside a `Repeat` row.
    ///
    /// **A field in every build, and stored only with the core's `a11y`**
    /// (M92/T92.23, R-g-widgets-8): [`SpokenName`](fulgurite::widget::SpokenName)
    /// is zero-sized without it, so the firmware — which nobody can read
    /// aloud, and whose `Ui` is a const-asserted size — carries nothing.
    /// It was `#[cfg(feature = "a11y")] pub label: &'static str`: a
    /// literal naming every field compiled in one graph and not in the
    /// other. **Public, unlike the other widgets' names**, because every
    /// other field here is: a private one would refuse
    /// `Toggle { on, on_toggle, ..Default::default() }` outside this crate
    /// (E0451), which is how a toggle is written.
    pub label: fulgurite::widget::SpokenName,
}

pub type CheckBox<S> = Toggle<S, CHECKBOX>;
pub type Radio<S> = Toggle<S, RADIO>;
pub type Switch<S> = Toggle<S, SWITCH>;

/// A toggle's mark when nothing sets one.
const WHITE: Color = Color(255, 255, 255, 255);

impl<S, const SHAPE: u8> Default for Toggle<S, SHAPE> {
    fn default() -> Self {
        Toggle { on: false, on_toggle: None, mark: WHITE,
            label: fulgurite::widget::SpokenName::NONE,
        }
    }
}

impl<S: 'static, const SHAPE: u8> Widget for Toggle<S, SHAPE> {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    /// Its size comes from its style, never from content.
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [NodeDesc] =
        &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::FOCUSABLE)];

    const KIND: &'static str = match SHAPE {
        RADIO => "radio",
        SWITCH => "switch",
        _ => "checkbox",
    };

    /// A visible control with no stylesheet at all.
    ///
    /// Both colours are opaque deliberately. `Style::background`
    /// defaults to transparent, and `rounded_rect` drops a transparent
    /// command — so the first version of this widget, which inverted
    /// `fg`/`bg` for the on state, drew an "on" switch with **no knob**:
    /// the mark was the transparent default. A control whose default
    /// styling is invisible in one of its two states is not a default.
    fn type_defaults() -> Style {
        Style {
            width: Length::Fixed(if SHAPE == SWITCH { TRACK_W } else { BOX }),
            height: Length::Fixed(BOX),
            radius: if SHAPE == RADIO { BOX / 2.0 } else { 5.0 },
            padding: Edges::all(0.0),
            // `background` is the resting body and `color` the on body.
            // **Dark enough to see on a light page.** This was
            // `(226, 232, 240)` — about sixteen levels from a typical
            // page colour, so an *unchecked* box and an *unselected*
            // radio were all but invisible, and the switch's white knob
            // had nothing to sit against. Lumen's resting control is
            // `#bfc4cc` on white; this is that. A control whose resting
            // state cannot be seen is the same defect as one whose
            // default styling draws nothing.
            background: Color(0xbf, 0xc4, 0xcc, 255),
            color: ON,
            pressed_dim: 0.18,
            hover_dim: 0.07,
            cursor: fulgurite::style::Cursor::Pointer,
            ..Style::default()
        }
    }

    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, fulgurite::style::Fields::of(&[
            fulgurite::style::Fields::WIDTH,
            fulgurite::style::Fields::HEIGHT,
            fulgurite::style::Fields::CURSOR,
            fulgurite::style::Fields::FOCUS_RING,
            fulgurite::style::Fields::VISIBLE,
            fulgurite::style::Fields::COLOR,
            fulgurite::style::Fields::BACKGROUND,
            // M104/T104.4 (#3): stroked in the shape's own radius (`paint`).
            fulgurite::style::Fields::BORDER,
            fulgurite::style::Fields::RADIUS,
            fulgurite::style::Fields::PRESSED_DIM,
            fulgurite::style::Fields::HOVER_DIM,
            fulgurite::style::Fields::TRANSITION,
        ])).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Accent).background(fulgurite::style::Role::Control))];
}

/// Logical pixels. 24 is the WCAG 2.5.8 minimum pointer target, and a
/// control that ships below its own accessibility floor is a control
/// whose default is wrong (`scripts/ui_check.py targets`).
const BOX: f32 = 24.0;
const TRACK_W: f32 = 40.0;

impl<S: 'static, const SHAPE: u8> Node for Toggle<S, SHAPE> {
    fulgurite::node_count!();
    fn kind_name(&self) -> &'static str {
        <Self as Widget>::KIND
    }

    fn defaults(&self) -> Style {
        <Self as Widget>::type_defaults()
    }

    fn layout(
        &mut self,
        _cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let me = style[i];
        let size = resolve_self(limits, &me, Size { w: BOX, h: BOX });
        let out = record_painted(st, i, limits, size, &me);
        // An *on* body is `color`, which `record_painted` does not shade
        // (M57/B11): hover and press read on it as they do on the rest.
        if !me.disabled {
            st[i].fg = fulgurite::ops::shaded(me.color, &st[i], &me);
        }
        out
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = rect_of(s);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        // `bg` is the resting body and `fg` the on body; the mark is
        // always [`Toggle::mark`]. Nothing draws a mark when off — a
        // checkbox has no tick, a radio no dot — and the switch's knob is
        // drawn in both states, so it takes the mark too.
        // The mark is the widget's own colour, so it is faded here when the
        // control is disabled (M97/T97.6, R-k-close-9).
        let mark = fulgurite::ops::shown(s, self.mark);
        let (body, mark) = if self.on { (s.fg, mark) } else { (s.bg, mark) };
        // **The body, then its border in the body's own radius**
        // (M104/T104.4, #3), then the mark: [`body`].
        match SHAPE {
            SWITCH => {
                self::body(out, s, r, body, h / 2.0);
                // The knob travels; its diameter is the track's height
                // less a hairline, so it reads as inside the track.
                //
                // **The knob is always light, and does not invert with
                // the track.** The `(body, mark)` swap above is right
                // for a checkbox and a radio, where the mark exists only
                // when the control is on — so the two colours really do
                // cover four states. A switch is the odd one out: its
                // knob is drawn in *both* states, so inverting put the
                // accent colour on the knob of an **off** switch, which
                // reads as on. Every toolkit draws a light knob on a
                // grey track and a light knob on a coloured one, and
                // that is what this does.
                let d = (h - 4.0).max(1.0);
                let x = if self.on { r[2] - d - 2.0 } else { r[0] + 2.0 };
                out.rounded_rect([x, r[1] + 2.0, x + d, r[1] + 2.0 + d], mark, d / 2.0);
            }
            RADIO => {
                self::body(out, s, r, body, w.min(h) / 2.0);
                if self.on {
                    let inset = w.min(h) * 0.3;
                    out.rounded_rect(
                        [r[0] + inset, r[1] + inset, r[2] - inset, r[3] - inset],
                        mark,
                        (w.min(h) - inset * 2.0) / 2.0,
                    );
                }
            }
            _ => {
                self::body(out, s, r, body, s.radius);
                if self.on {
                    tick(out, r, mark);
                }
            }
        }
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<Hit> {
        contains(&st[i], x, y).then(|| Hit {
            node: i as u32,
            inner: None,
            local: Point { x: x - st[i].pos.x, y: y - st[i].pos.y },
        })
    }

    fn place(&mut self, at: Point, _style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = at;
    }

    /// A radio's arrows move the selection (M57/B13).
    fn selects_on_focus(&self) -> bool {
        SHAPE == RADIO
    }

    /// `:checked` when on, `:unchecked` when off, for all three shapes
    /// (M62/T62.7b) — what `observe` publishes as `toggled`.
    fn style_state(&self) -> fulgurite::style::StateSet {
        fulgurite::style::StateSet::checked(self.on)
    }

    fn node(&self, _i: usize) -> &dyn Node {
        self
    }

    fn node_mut(&mut self, _i: usize) -> &mut dyn Node {
        self
    }

    fulgurite::observe_items! {
    /// Whether nobody wired it, for `W1014` (M92/T92.99).
    fn stats(&self, out: &mut fulgurite::desc::NodeStats) {
        out.unwired = self.on_toggle.is_none().then_some("on_toggle");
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
        use fulgurite::observe::accesskit::Role;
        node.set_role(match SHAPE {
            RADIO => Role::RadioButton,
            SWITCH => Role::Switch,
            _ => Role::CheckBox,
        });
        // The state a screen reader announces. Without it a checkbox is
        // read as a checkbox and never as a *checked* one. The role,
        // `toggled` in both states and the name are checked off the
        // emitted node by `tests/a11y_roles.rs` (M54/T54.3), which went red
        // by name when the role line was deleted.
        // From `style_state` (M62/T62.7b), so the agent's `toggled` and a
        // stylesheet's `:checked` are one answer.
        fulgurite::observe::publish_style_state(node, self.style_state());
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        // Only a wired toggle can be flipped (M92/T92.99).
        if self.on_toggle.is_some() {
            node.add_action(fulgurite::observe::accesskit::Action::Click);
        }
    }
    }
}

/// A toggle's body and its border, both at `radius` — M104/T104.4 (#3).
///
/// The border is stroked with the radius the body is filled with, over the
/// body and under the mark the caller draws next: a radio and a switch are
/// filled at half their height whatever the style's radius says, so
/// `ops::border`, which strokes with the style's radius, would put a square
/// ring around a round radio. A style with no border records no command,
/// so an unbordered toggle paints what it always did.
///
/// **Out of line and not generic**, measured (T104.4's commit): the three
/// shapes share one copy, where a stroke in each arm cost the firmwares
/// with toggles a copy per shape.
#[inline(never)]
fn body(out: &mut dyn Painter, s: &NodeState, r: fulgurite::display::Rect, color: Color, radius: f32) {
    out.rounded_rect(r, color, radius);
    if s.border_width != 0 && s.border_color.3 != 0 {
        out.stroked_rect(r, s.border_color, radius, s.border_width as f32);
    }
}

/// A checkmark: two strokes, down-right to the corner, then up-right.
///
/// **Two lines with round caps** since M92/T92.72 (R-g-widgets-13). It
/// was a staircase of thirteen rounded squares, from when the display
/// list had no line command; `Painter::line` draws a stroke whose ends
/// are round on both canvases, so the two strokes meet in a round joint
/// at the corner. On a device canvas a line is the `line` feature's
/// rasteriser; a tier without it counts the tick as uncarried.
fn tick(out: &mut dyn Painter, r: fulgurite::display::Rect, mark: Color) {
    let (w, h) = (r[2] - r[0], r[3] - r[1]);
    let t = (w * 0.13).max(1.5);
    let at = |(x, y): (f32, f32)| fulgurite::Point { x: r[0] + x * w, y: r[1] + y * h };
    let (a, b, c) = (at((0.26, 0.50)), at((0.44, 0.68)), at((0.76, 0.32)));
    out.line(a, b, t, mark);
    out.line(b, c, t, mark);
}

impl<S: 'static, const SHAPE: u8> fulgurite::event::Handlers<S> for Toggle<S, SHAPE> {
    fn handler(&self, sel: NodeSel) -> Option<fn(&mut S, &EventCtx)> {
        if sel.i == 0 { self.on_toggle } else { None }
    }
}

/// The colour a toggle reads as "on" with no stylesheet.
pub const ON: Color = Color(53, 99, 239, 255);

impl<S, const SHAPE: u8> Toggle<S, SHAPE> {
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
