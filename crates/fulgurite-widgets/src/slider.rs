//! A slider — plan M11/T11.2.
//!
//! # The widget owns its value
//!
//! Unlike a [`Toggle`](crate::toggle::Toggle), whose `on` is a copy of
//! application state, a slider's value **originates at the widget**: it
//! is produced by a gesture, the way a text field's text is produced by
//! typing. So it is owned here, and the application reads it —
//! `ui.volume.value()` — which is B1 and B8 of
//! `docs/text-and-scrolling-decisions.md` applied to a second widget.
//!
//! The rule is the same in both cases and only *looks* opposite:
//! whoever can invalidate the derived state owns the storage.
//!
//! # And it says when the value moved — M92/T92.72 (R-g-api-3)
//!
//! **`on_change`**, T92.99's convention (`on_` and the event, an
//! `Option<fn(&mut S, &EventCtx)>`, `None` until assigned), runs with the
//! new value whenever a drag, a key or a reader's action moves it, so the
//! application writes it into its state where a `#[bind]` presents it
//! narrowed. Until then the only place a split application could copy the
//! value was `#[app(after_update)]`, and a hook that reports a change
//! marks the whole tree: `just grid`'s polled slider frame cost twice the
//! bound one (`docs/results-frame-cost.md`, "An event that changes
//! nothing"). This reopens M57's "`Slider::on_change`, not built" and B8
//! of `docs/text-and-scrolling-decisions.md`, on D14's condition.
//!
//! **Behind `std`.** The value reaches the handler through
//! `Node::take_action`, the core's route for a value a gesture produced,
//! which is `std`'s (the firmware dispatches presses and links none of
//! it). On the `alloc` and leaf tiers the field does not exist and the
//! application reads `value()`, as before. Unwired, a slider still moves:
//! it is not one of the controls `W1014` reports, whose press does
//! nothing without a handler.
//!
//! # Why this needed a routing change
//!
//! A drag has to keep reaching the control it started on after the
//! pointer has left it, and `PointerMove` fires continuously. M9
//! deliberately did not route moves at all rather than walk the ancestor
//! chain on every motion for a handler that is almost never there (C6).
//! **Pointer capture** answers both: the node that consumes a
//! `PointerDown` is addressed directly for every subsequent move, with
//! no walk, and nothing else sees them. `docs/results-capture-cost.md`
//! has the number.

// `alloc`, not the std prelude: this crate is `no_std` when the
// `std` feature is off (M13/T13.1).
// Only the accesskit `extra` arg needs it, and that is observe-gated.

use fulgurite::desc::{NodeDesc, NodeState, NO_PARENT};
use fulgurite::display::{Color, Painter};
use fulgurite::event::{Event, EventCtx, Key};
use fulgurite::hit::{contains, Hit};
use fulgurite::ops::{record_painted, rect_of, resolve_self};
use fulgurite::style::{Edges, Length, Seed, Style};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, LayoutCx, Point, Size};

/// A value in `0.0..=1.0`, dragged or stepped.
///
/// `S` is the state its change handler writes; `()` for a slider nobody
/// handles, which every tree's handlers accept (the impl of `Handlers`
/// below says how).
pub struct Slider<S: 'static = ()> {
    /// Run when the value moved, with the new value in `ctx.event`
    /// ([`changed_to`] reads it) — M92/T92.72. `std` only (the module's
    /// docs say why).
    #[cfg(feature = "std")]
    pub on_change: Option<fn(&mut S, &EventCtx)>,
    /// A value moved by the event `on_event` just consumed, for
    /// `take_action`.
    #[cfg(feature = "std")]
    pending: bool,
    #[cfg(not(feature = "std"))]
    _state: core::marker::PhantomData<fn(&mut S)>,
    value: f32,
    /// How far an arrow key moves it. A slider only draggable by mouse
    /// is not an accessible slider.
    pub step: f32,
    /// Track width from the last layout.
    ///
    /// `on_event` gets the node's `local` point and nothing else — no
    /// style array, no state array — so the width a fraction is computed
    /// against has to be remembered. `TextInput::pad_left` and
    /// `ScrollView::measured_overflow` exist for the same reason.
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
    /// The knob's diameter from the last layout: the knob's *centre*
    /// travels `[knob / 2, track_w - knob / 2]`, and a pointer maps over
    /// that span (M57/B14), so both ends are reachable with the knob under
    /// the pointer.
    knob: f32,
    /// Where on the knob the press landed, from its centre, for the
    /// gesture in flight: a press *on* the knob keeps that offset and the
    /// knob does not jump to centre on the pointer (M57/B14). Zero for a
    /// press on the track, which jumps there, as every toolkit does.
    grab: f32,
}

impl<S: 'static> Default for Slider<S> {
    fn default() -> Self {
        Slider {
            #[cfg(feature = "std")]
            on_change: None,
            #[cfg(feature = "std")]
            pending: false,
            #[cfg(not(feature = "std"))]
            _state: core::marker::PhantomData,
            value: 0.0, step: 0.05, track_w: 0.0, knob: 0.0, grab: 0.0,
            label: fulgurite::widget::SpokenName::NONE,
        }
    }
}

/// The value a slider's `on_change` was run with: what `take_action`
/// handed over, `0.0..=1.0` — M92/T92.72. `None` for any other event.
pub fn changed_to(ctx: &EventCtx) -> Option<f32> {
    match ctx.event {
        Event::Action { action: fulgurite::Action::SetValue(v), .. } if v.is_finite() => Some(clamp01(v)),
        _ => None,
    }
}

impl Slider {
    /// A slider at `value`, clamped, that nobody handles.
    /// [`with_value`](Slider::with_value) builds one whose `on_change`
    /// writes a state `S`: a default type parameter is not inferred in an
    /// expression, so this one names `()`.
    pub fn new(value: f32) -> Self {
        Slider::with_value(value)
    }
}

impl<S: 'static> Slider<S> {
    /// A slider at `value`, clamped, for state `S`.
    pub fn with_value(value: f32) -> Self {
        Slider { value: clamp01(value), ..Slider::default() }
    }

    /// The current value, `0.0..=1.0` (B8: the application reads it).
    pub fn value(&self) -> f32 {
        self.value
    }

    /// Set it, clamped. Returns whether it moved.
    pub fn set_value(&mut self, v: f32) -> bool {
        let v = clamp01(v);
        let moved = v != self.value;
        self.value = v;
        moved
    }

    /// The value a pointer at `local_x` selects: the knob's centre
    /// travels between half a knob in from either end.
    fn at(&self, local_x: f32) -> f32 {
        let span = self.track_w - self.knob;
        if span <= 0.0 {
            return self.value;
        }
        clamp01((local_x - self.grab - self.knob / 2.0) / span)
    }

    /// The knob's centre, from the track's left edge.
    fn knob_x(&self) -> f32 {
        self.knob / 2.0 + (self.track_w - self.knob).max(0.0) * self.value
    }

    /// What an event does to the value — `on_event`'s answer, before it
    /// decides whether `on_change` runs.
    fn respond(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        match ev {
            Event::PointerDown { .. } => {
                // On the knob: keep where it was grabbed. On the track:
                // jump the knob's centre there.
                let off = cx.local.x - self.knob_x();
                self.grab = if off.abs() <= self.knob / 2.0 { off } else { 0.0 };
                self.set_value(self.at(cx.local.x));
                // Consumed even when the value did not move: the press
                // still claims the gesture, and returning false here
                // would hand the drag to an ancestor.
                true
            }
            Event::PointerMove { .. } => self.set_value(self.at(cx.local.x)),
            Event::Key { key: Key::Left, down: true } => {
                let v = self.value - self.step;
                self.set_value(v)
            }
            Event::Key { key: Key::Right, down: true } => {
                let v = self.value + self.step;
                self.set_value(v)
            }
            // Up/Down as well as Left/Right, and a page is ten steps —
            // M57/B14; only the horizontal arrows moved it.
            Event::Key { key: Key::Up, down: true } => {
                let v = self.value + self.step;
                self.set_value(v)
            }
            Event::Key { key: Key::Down, down: true } => {
                let v = self.value - self.step;
                self.set_value(v)
            }
            // **The page keys and the ends are consumed at an end too**
            // (M95/T95.4, R-i-close-2): one that moved nothing bubbled to
            // an enclosing `ScrollView`, and Home at the minimum scrolled
            // the page to its top.
            Event::Key { key: Key::PageUp, down: true } => {
                let v = self.value + self.step * 10.0;
                self.set_value(v);
                true
            }
            Event::Key { key: Key::PageDown, down: true } => {
                let v = self.value - self.step * 10.0;
                self.set_value(v);
                true
            }
            Event::Key { key: Key::Home, down: true } => {
                self.set_value(0.0);
                true
            }
            Event::Key { key: Key::End, down: true } => {
                self.set_value(1.0);
                true
            }
            // What a screen reader asks (M54/T54.4), one step as an arrow
            // key takes, and published in `observe` — each one here.
            Event::Action { action: fulgurite::Action::Increment, .. } => {
                let v = self.value + self.step;
                self.set_value(v)
            }
            Event::Action { action: fulgurite::Action::Decrement, .. } => {
                let v = self.value - self.step;
                self.set_value(v)
            }
            Event::Action { action: fulgurite::Action::SetValue(v), .. } => self.set_value(*v),
            _ => false,
        }
    }
}

/// `0.0..=1.0`, with NaN mapped to 0.0.
///
/// NaN is special-cased because `f32::clamp` *returns* NaN for it, and a
/// non-finite value would reach `NodeState` through the knob's rect —
/// where every `contains` against it is false and the control silently
/// stops being clickable. `±inf` needs no special case: clamping takes
/// them to the ends, which is what a gesture past either end means.
///
/// A *stylesheet* length that is non-finite never gets this far: the
/// cascade repairs it where it enters and the agent reports it as
/// `W1012` (`Patch::needs_repair`, M55/T55.5). This guards the one value no
/// stylesheet carries — a gesture's fraction of the track.
fn clamp01(v: f32) -> f32 {
    if v.is_nan() {
        0.0
    } else {
        fulgurite::num::clamp(v, 0.0, 1.0)
    }
}

impl<S: 'static> Widget for Slider<S> {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [NodeDesc] =
        &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::FOCUSABLE)];

    const KIND: &'static str = "slider";

    fn type_defaults() -> Style {
        Style {
            width: Length::FILL,
            height: Length::Fixed(H),
            radius: H / 2.0,
            padding: Edges::all(0.0),
            background: Color(226, 232, 240, 255),
            color: Color(53, 99, 239, 255),
            pressed_dim: 0.10,
            hover_dim: 0.05,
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
            fulgurite::style::Fields::RADIUS,
            fulgurite::style::Fields::PRESSED_DIM,
            fulgurite::style::Fields::HOVER_DIM,
            fulgurite::style::Fields::TRANSITION,
        ])).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Accent).background(fulgurite::style::Role::Track))];
}

/// Logical pixels; 24 is the WCAG 2.5.8 pointer-target floor.
const H: f32 = 24.0;

impl<S: 'static> Node for Slider<S> {
    fulgurite::node_count!();
    /// Arrows move a value, so they never leave this control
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
        _cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let me = style[i];
        let size = resolve_self(limits, &me, Size { w: H * 4.0, h: H });
        self.track_w = size.w;
        self.knob = size.h * 0.75;
        record_painted(st, i, limits, size, &me)
    }

    fn place(&mut self, at: Point, _style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = at;
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = rect_of(s);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        // A thin track, the filled part in `color`, and a knob big
        // enough to grab. The track is inset vertically so the knob
        // reads as sitting on it.
        let t = (h * 0.25).max(2.0);
        let mid = r[1] + h / 2.0;
        out.rounded_rect([r[0], mid - t / 2.0, r[2], mid + t / 2.0], s.bg, t / 2.0);
        // The knob's centre travels half a knob in from either end, so
        // the value the pointer picks is the value drawn under it.
        let d = h * 0.75;
        let x = r[0] + d / 2.0 + (w - d).max(0.0) * self.value;
        if self.value > 0.0 {
            out.rounded_rect([r[0], mid - t / 2.0, x, mid + t / 2.0], s.fg, t / 2.0);
        }
        out.rounded_rect([x - d / 2.0, mid - d / 2.0, x + d / 2.0, mid + d / 2.0], s.fg, d / 2.0);
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<Hit> {
        contains(&st[i], x, y).then(|| Hit {
            node: i as u32,
            inner: None,
            local: Point { x: x - st[i].pos.x, y: y - st[i].pos.y },
        })
    }

    /// C3: the slider tracks its own gesture.
    ///
    /// Consuming the `PointerDown` is what makes `dispatch` capture the
    /// pointer, so every later move arrives here directly — including
    /// the ones after the pointer has left the control, which is the
    /// half a plain hit test cannot do.
    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        let before = self.value;
        let consumed = self.respond(ev, cx);
        // A value that moved is handed to `on_change` (M92/T92.72): the
        // pass takes it once, after this answers.
        #[cfg(feature = "std")]
        if self.value != before && self.on_change.is_some() {
            self.pending = true;
        }
        #[cfg(not(feature = "std"))]
        let _ = before;
        consumed
    }

    #[cfg(feature = "std")]
    fn take_action(&mut self) -> Option<(u32, fulgurite::Action)> {
        core::mem::take(&mut self.pending).then_some((0, fulgurite::Action::SetValue(self.value)))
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
        use fulgurite::observe::accesskit::Role;
        node.set_role(Role::Slider);
        // The actions `on_event` handles, and no others (M54/T54.4); a
        // step only where it would move (M100/T100.5, R-o-close-3: at an
        // end the action moves nothing, so it is not offered — M99's Q6
        // (a), "advertise what dispatch does", as `Strip` does).
        use fulgurite::observe::accesskit::Action as Ak;
        if self.value < 1.0 {
            node.add_action(Ak::Increment);
        }
        if self.value > 0.0 {
            node.add_action(Ak::Decrement);
        }
        node.add_action(Ak::SetValue);
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        node.set_numeric_value(self.value as f64);
        node.set_min_numeric_value(0.0);
        node.set_max_numeric_value(1.0);
        node.set_numeric_value_step(self.step as f64);
    }
    }
}

/// **`on_change`, for the state it was typed against** — M92/T92.72.
///
/// A slider is not activated, it is dragged, so its one handler runs only
/// through `take_action` with the new value. A tree asks every node for
/// a handler of *its* state type; a `Slider` (`Slider<()>`, nobody's
/// handler) sits in any tree and answers `None`, and a `Slider<S>` answers
/// its `on_change` to a tree whose state is `S`. The two cases are told
/// apart by type identity, which the compiler folds to a constant per
/// pair of types; nothing here runs at a frame's cost.
impl<S: 'static, T: 'static> fulgurite::event::Handlers<T> for Slider<S> {
    fn handler(&self, sel: fulgurite::event::NodeSel) -> Option<fn(&mut T, &EventCtx)> {
        #[cfg(feature = "std")]
        if sel.i == 0 {
            let h: &dyn core::any::Any = &self.on_change;
            return h.downcast_ref::<Option<fn(&mut T, &EventCtx)>>().copied().flatten();
        }
        let _ = sel;
        None
    }
}

impl<S: 'static> Slider<S> {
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
