//! Progress, and the two ways of saying "not yet": a spinner and a
//! skeleton.
//!
//! All three are leaves, and two of them animate. Neither animates
//! *itself*: there is no framework-walked per-node tick — `App::tick`
//! records why — so the application advances the phase and binds it,
//! exactly as it does for `Glass`'s press. A widget that drove its own
//! clock would need a virtual call per node per frame on trees that
//! animate nothing.

use fulgurite::desc::{NodeDesc, NodeState, NO_PARENT};
use fulgurite::display::{Color, Painter};
use fulgurite::ops::{record_painted, rect_of, resolve_self};
use fulgurite::style::{Length, Seed, Style};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, LayoutCx, Point, Size};

const LEAF: &[NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, 0)];

/// A determinate bar.
///
/// `value` is a presentation copy in `0..=1`, clamped on the way to the
/// screen rather than on the way in: a binding that produced 1.4 should
/// draw a full bar, not panic, and clamping at the edge keeps the
/// application's own number untouched.
#[derive(Default)]
pub struct ProgressBar {
    /// How full, `0.0..=1.0`. Bind it.
    pub value: f32,
}

impl ProgressBar {
    pub fn new(value: f32) -> Self {
        ProgressBar { value }
    }
    /// The drawn fraction: clamped, and **NaN lands at zero**. Spelled
    /// with the comparison this way round because every comparison
    /// against NaN is false, so `v > 0.0` is the arm that rejects it —
    /// the same trick `Animated::settled` uses.
    fn fraction(&self) -> f32 {
        if self.value > 0.0 {
            self.value.min(1.0)
        } else {
            0.0
        }
    }
}

impl Widget for ProgressBar {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [NodeDesc] = LEAF;

    const KIND: &'static str = "progressbar";

    fn type_defaults() -> Style {
        Style {
            width: Length::FILL,
            height: Length::Fixed(BAR_H),
            radius: BAR_H / 2.0,
            background: Color(0xe2, 0xe8, 0xf0, 0xff),
            color: Color(0x2f, 0x6b, 0xff, 0xff),
            ..Style::default()
        }
    }

    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, fulgurite::style::Fields::of(&[
            fulgurite::style::Fields::WIDTH,
            fulgurite::style::Fields::HEIGHT,
            fulgurite::style::Fields::VISIBLE,
            fulgurite::style::Fields::COLOR,
            fulgurite::style::Fields::BACKGROUND,
            fulgurite::style::Fields::BORDER,
            fulgurite::style::Fields::BACKGROUND_FILL,
            fulgurite::style::Fields::RADIUS,
        ])).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Accent).background(fulgurite::style::Role::Track))];
}

const BAR_H: f32 = 8.0;

impl Node for ProgressBar {
    fn layout(
        &mut self,
        _cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let me = style[i];
        let size = resolve_self(limits, &me, Size { w: 0.0, h: BAR_H });
        record_painted(st, i, limits, size, &me)
    }

    fulgurite::a11y_items! {
    /// What a screen reader and the agent are told — M57/A17
    /// (`docs/plan-widget-fixes.md`). This published nothing at all
    /// (`GenericContainer`, no value) until M57.
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        use fulgurite::observe::accesskit as ak;
        node.set_role(ak::Role::ProgressIndicator);
        let v = if self.value.is_finite() { self.value.clamp(0.0, 1.0) } else { 0.0 };
        node.set_min_numeric_value(0.0);
        node.set_max_numeric_value(1.0);
        node.set_numeric_value(v as f64);
        node.set_value(fulgurite::observe::alloc::format!("{:.0}%", v * 100.0));
    }
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = rect_of(s);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let radius = s.radius.min(h / 2.0);
        fulgurite::ops::fill(st, i, out);
        out.rounded_rect(r, s.bg, radius);
        fulgurite::ops::border(st, i, out);
        let filled = w * self.fraction();
        // **Not painted at all when empty.** A zero-width rounded rect
        // with a radius still covers `2 × radius` of pixels at the
        // renderer's clamp, so a 0% bar would show a dot.
        if filled > 0.5 {
            out.rounded_rect([r[0], r[1], r[0] + filled.max(radius * 2.0), r[3]], s.fg, radius);
        }
    }

    fulgurite::leaf_common!(ProgressBar, 0, nohit);
}

/// An indeterminate spinner: a ring with a travelling gap.
///
/// `phase` is turns, `0.0..=1.0`, and **the application advances it**.
/// A spinner that owned its own clock would be the per-node tick the
/// framework does not have.
#[derive(Default)]
pub struct Spinner {
    /// Where the gap is, in turns. Bind it from `App::tick`.
    pub phase: f32,
}

impl Spinner {
    pub fn new(phase: f32) -> Self {
        Spinner { phase }
    }
}

impl Widget for Spinner {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [NodeDesc] = LEAF;

    const KIND: &'static str = "spinner";

    fn type_defaults() -> Style {
        Style {
            width: Length::Fixed(SPIN),
            height: Length::Fixed(SPIN),
            color: Color(0x2f, 0x6b, 0xff, 0xff),
            ..Style::default()
        }
    }

    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, fulgurite::style::Fields::of(&[
            fulgurite::style::Fields::WIDTH,
            fulgurite::style::Fields::HEIGHT,
            fulgurite::style::Fields::VISIBLE,
            fulgurite::style::Fields::COLOR,
        ])).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Accent))];
}

const SPIN: f32 = 28.0;
/// Segments in the ring. Twelve reads as a circle at these sizes and is
/// twelve commands; the renderer has no arc.
impl Node for Spinner {
    fn layout(
        &mut self,
        _cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let me = style[i];
        let size = resolve_self(limits, &me, Size { w: SPIN, h: SPIN });
        record_painted(st, i, limits, size, &me)
    }

    fulgurite::a11y_items! {
    /// What a screen reader and the agent are told — M57/A17
    /// (`docs/plan-widget-fixes.md`). This published nothing at all
    /// (`GenericContainer`, no value) until M57.
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        use fulgurite::observe::accesskit as ak;
        // Indeterminate: a progress indicator with no value, and busy.
        node.set_role(ak::Role::ProgressIndicator);
        node.set_busy();
        node.set_value("busy");
    }
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = rect_of(s);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        // **A ring with a gap, not a sunburst.** The first version drew
        // twelve *radial* spokes fading around the circle, which is the
        // Windows-95 hourglass look; every toolkit's spinner — Lumen's
        // included — is a stroked circle with a arc missing, turning.
        // The difference is the direction of the segments: tangential,
        // not radial.
        let d = w.min(h);
        let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
        let radius = d * 0.40;
        let stroke = (d * 0.10).max(1.5);
        let steps = crate::chart::STEPS_ROUND;
        // How much of the circle is missing. A quarter reads as a
        // spinner; much less and it is a circle, much more and it is a
        // comma.
        let gap = steps / 4;
        // `rem_euclid`, so a clock that went backwards still lands
        // inside the ring rather than lighting nothing.
        let lead = (fulgurite::num::fract_euclid(self.phase) * steps as f32) as usize;
        for k in 0..steps - gap {
            let a = crate::chart::unit((lead + k) % steps);
            let b = crate::chart::unit((lead + k + 1) % steps);
            out.line(
                Point { x: cx + a.0 * radius, y: cy + a.1 * radius },
                Point { x: cx + b.0 * radius, y: cy + b.1 * radius },
                stroke,
                s.fg,
            );
        }
    }

    fulgurite::leaf_common!(Spinner, 0, nohit);
}

/// The shimmer band's width, and the distance between bands, in logical
/// px — M57/B29. Fixed rather than a share of each block, so a group of
/// skeletons shows one band of one shape.
pub const SHIMMER_BAND: f32 = 120.0;
pub const SHIMMER_PERIOD: f32 = 480.0;

/// A placeholder block for content that has not arrived.
///
/// The shimmer is a `phase` the application advances, like [`Spinner`]'s.
/// At `phase == 0` a band is centred on the window's left edge and on
/// every `SHIMMER_PERIOD` after it — what a host that animates nothing
/// gets, a still band, and still the right picture. Every copy that
/// crosses the block is drawn, however wide the block (M91, R-l-13).
#[derive(Default)]
pub struct Skeleton {
    /// Where the highlight is in its sweep, `0.0..=1.0` of
    /// `SHIMMER_PERIOD` in window coordinates (M57/B29), so every
    /// skeleton given the same phase shows the same band.
    pub phase: f32,
}

impl Skeleton {
    pub fn new(phase: f32) -> Self {
        Skeleton { phase }
    }
}

impl Widget for Skeleton {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [NodeDesc] = LEAF;

    const KIND: &'static str = "skeleton";

    fn type_defaults() -> Style {
        Style {
            width: Length::FILL,
            height: Length::Fixed(16.0),
            radius: 4.0,
            background: Color(0xe4, 0xe9, 0xf2, 0xff),
            color: Color(0xf4, 0xf7, 0xfc, 0xff),
            ..Style::default()
        }
    }

    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, fulgurite::style::Fields::of(&[
            fulgurite::style::Fields::WIDTH,
            fulgurite::style::Fields::HEIGHT,
            fulgurite::style::Fields::VISIBLE,
            fulgurite::style::Fields::COLOR,
            fulgurite::style::Fields::BACKGROUND,
            fulgurite::style::Fields::BORDER,
            fulgurite::style::Fields::BACKGROUND_FILL,
            fulgurite::style::Fields::RADIUS,
        ])).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Raised).background(fulgurite::style::Role::Placeholder))];
}

impl Node for Skeleton {
    fn layout(
        &mut self,
        _cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let me = style[i];
        let size = resolve_self(limits, &me, Size { w: 0.0, h: 16.0 });
        record_painted(st, i, limits, size, &me)
    }

    fulgurite::a11y_items! {
    /// What a screen reader and the agent are told — M57/A17
    /// (`docs/plan-widget-fixes.md`). This published nothing at all
    /// (`GenericContainer`, no value) until M57.
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        use fulgurite::observe::accesskit as ak;
        // A placeholder has nothing to read yet: busy, and hidden from a
        // reader, so it announces the loading rather than a grey block.
        node.set_role(ak::Role::GenericContainer);
        node.set_busy();
        node.set_hidden();
    }
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = rect_of(s);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        fulgurite::ops::fill(st, i, out);
        out.rounded_rect(r, s.bg, s.radius.min(h / 2.0));
        fulgurite::ops::border(st, i, out);
        // The highlight, clipped to the block so a band near either end
        // does not paint past it. `push_clip`/`pop_clip` rather than
        // arithmetic, because the renderer's clip is a hard test and
        // the arithmetic would have to repeat the rounded corner.
        //
        // **A soft band, and one sweep for a group** — M57/B29. It was a
        // hard-edged block a fraction of *this* skeleton's width, placed
        // along *this* skeleton, so three stacked rows flashed three
        // separate blocks of three sizes. The band is a gradient now,
        // clear → highlight → clear, a fixed `SHIMMER_BAND` wide, and it
        // travels in window coordinates with period `SHIMMER_PERIOD`: rows
        // that line up show one band passing down them.
        let t = fulgurite::num::fract_euclid(self.phase);
        let c = t * SHIMMER_PERIOD;
        // The copy of the band at or left of this block's start, and every
        // copy after it that still meets the block. It was a fixed three,
        // which covers about 1020 px: a full-width row on a desktop window
        // lost its band on the right (M91, R-l-13).
        let k = fulgurite::num::floor((r[0] - c) / SHIMMER_PERIOD);
        let clear = Color(s.fg.0, s.fg.1, s.fg.2, 0);
        let stops = fulgurite::display::Stops {
            // 1/255 steps (M82/T82.1): 128 is the band's middle, 0.502.
            at: [0, 128, 255, 255],
            color: [clear, s.fg, clear, clear],
            len: 3,
        };
        out.push_clip(r);
        // How many copies start left of the block's end. A count, not a
        // `loop` until `x >= r[2]`: a NaN edge casts to 0 copies here, and
        // would never end that loop.
        let first = c + k * SHIMMER_PERIOD - SHIMMER_BAND / 2.0;
        let copies = fulgurite::num::ceil((r[2] - first) / SHIMMER_PERIOD) as usize;
        for n in 0..copies {
            let x = first + n as f32 * SHIMMER_PERIOD;
            if x + SHIMMER_BAND > r[0] {
                out.gradient(
                    [x, r[1], x + SHIMMER_BAND, r[3]],
                    stops,
                    fulgurite::display::GradShape::Linear { angle: 0.0 },
                    0.0,
                );
            }
        }
        out.pop_clip();
    }

    // **No name and no value, on purpose** (M48/T48.6): a loading
    // placeholder is decoration, so it stays `GenericContainer`, allowed
    // by name in the agent's coverage walk. Its `observe`, above, is what
    // marks it busy and hides it from a reader (M57/A17, D7); this
    // comment said it had none until M91 (R-l-53).
    fulgurite::leaf_common!(Skeleton, 0, nohit);
}

/// **No handlers.** Every widget in a tree must answer `Handlers`, and a
/// widget that carries no `on_*` field answers `None` — dispatch then
/// walks past it. This is one impl per type rather than a blanket one
/// because a blanket `impl<W, S> Handlers<S> for W` would collide with
/// every widget that *does* have handlers.
impl<S> fulgurite::event::Handlers<S> for ProgressBar {
    fn handler(
        &self,
        _sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &fulgurite::EventCtx)> {
        None
    }
}

/// **No handlers.** Every widget in a tree must answer `Handlers`, and a
/// widget that carries no `on_*` field answers `None` — dispatch then
/// walks past it. This is one impl per type rather than a blanket one
/// because a blanket `impl<W, S> Handlers<S> for W` would collide with
/// every widget that *does* have handlers.
impl<S> fulgurite::event::Handlers<S> for Spinner {
    fn handler(
        &self,
        _sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &fulgurite::EventCtx)> {
        None
    }
}

/// **No handlers.** Every widget in a tree must answer `Handlers`, and a
/// widget that carries no `on_*` field answers `None` — dispatch then
/// walks past it. This is one impl per type rather than a blanket one
/// because a blanket `impl<W, S> Handlers<S> for W` would collide with
/// every widget that *does* have handlers.
impl<S> fulgurite::event::Handlers<S> for Skeleton {
    fn handler(
        &self,
        _sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &fulgurite::EventCtx)> {
        None
    }
}
