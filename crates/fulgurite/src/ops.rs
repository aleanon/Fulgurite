//! The layout helpers the derive calls — M30.
//!
//! `ops` is called that because it once held the per-kind op tables M0
//! deleted. It then held two audiences at once: the widget vocabulary
//! (`Label`, `Fixed`, `Spacer`, `Button`) and the machinery
//! derive-generated code calls. This module's own rustdoc named the fix
//! — *"splitting the two into a widgets module and a hidden private one
//! is the honest end state (`docs/plan-review-fixes.md` F6.1)"* — and
//! deferred it for churn.
//!
//! M30 moved the widgets to `fulgurite-widgets` and the split came
//! with them, because the crate boundary made it compulsory rather than
//! merely honest: `inner_limits`, `loose_child`, `fill_child`,
//! `align_offset`, `spaced` and `hide_subtree` are what the derive emits
//! calls to, so they cannot live in an optional crate. `resolve_self`,
//! `record`, `record_painted` and `rect_of` are public because widgets
//! outside this crate genuinely use them — which is now every widget.
//!
//! **The wrapper kit** (M92/T92.94, R-g-trait-9): `hide_subtree`,
//! `within_own_size` and `inner_limits` are documented too, because a
//! container written by hand outside this crate calls them, with
//! `fulgurite::wrapper_tables!` for its tables. The flow helpers stay
//! hidden: laying several children out along an axis is the derive's.

use crate::desc::{Constraints, NodeState, Size};
use crate::style::{Align, Length, Limits, Style};

/// Zero a whole subtree's geometry and return the zero size.
///
/// What `Style::visible = false` means, for every widget that honours
/// it. Zeroing only the node itself is not enough: descendants keep the
/// previous frame's `size` and `pos`, and `paint` walks into them
/// unconditionally, so a hidden container drew its children at their old
/// boxes. `hatch::hide` did this correctly for `Option`; the derive did
/// not, and the two mechanisms disagreed
/// (`docs/plan-review-fixes.md` F1.6).
///
/// A zero-area node paints nothing a renderer can see and fails every
/// `contains` test, which is what makes this sufficient without threading
/// `&[Style]` into `paint` and `hit`.
///
/// **Part of the wrapper kit** (M92/T92.94, R-g-trait-9): a hand-written
/// container's `layout` begins `if !style[i].visible { return
/// hide_subtree(st, i, limits, Self::NODE_COUNT); }`. Hidden from rustdoc
/// until then, though every wrapper needs it and none can write it
/// wrongly more quietly than by leaving it out.
pub fn hide_subtree(st: &mut [NodeState], i: usize, limits: Constraints, count: usize) -> Size {
    for s in st.iter_mut().skip(i).take(count) {
        s.size = Size::default();
        s.constraints = limits;
    }
    Size::default()
}

/// Draw the keyboard focus ring around `s` — **called once per frame by
/// the host, not by widgets** (M57/A6, `docs/plan-widget-fixes.md`).
///
/// **An outline with a gap, outside the node, in the palette's `focus`
/// colour, drawn after the tree.** The ring used to be a larger rounded
/// rect *underneath* each widget, in `s.fg`, relying on the widget to
/// paint an opaque full-box body over its middle. The widget audit
/// (`docs/widget-audit.md` X4) found every way that fails: a `Tabs`
/// strip has no body and turned into a solid dark block; a `Slider`
/// paints only a thin track and became a solid blue bar with the knob
/// gone; a primary button's `fg` is white, so its ring was white on a
/// white card; a checked toggle's ring was its own blue with no gap.
///
/// Before that, a ring of four `Cmd::Line`s over a rounded button covered
/// the antialiased corner (`ui_check.py`'s corner test). A
/// `stroked_rect` follows the radius the renderer already antialiases,
/// and the `gap` keeps it off the control's own pixels, so it can neither
/// cover the content nor merge with a body of the same colour.
///
/// There is one focus, so there is one ring, and the host — which knows
/// `input.focus`, whether focus is keyboard-visible, and the palette —
/// draws it. A widget opts out with `Style::focus_ring == 0`.
pub fn focus_ring(s: &crate::desc::NodeState, color: crate::display::Color, out: &mut dyn crate::Painter) {
    if let Some((rect, radius, w)) = ring_of(s) {
        out.stroked_rect(rect, color, radius, w);
    }
}

/// **The ring [`focus_ring`] strokes around `s`**: its outer edge, radius
/// and width, or `None` for a node with no ring or no area — M99/T99.2,
/// so `driver::focus_ring_of` answers it as data. `stroked_rect` strokes
/// *inside* its rect (T27.1), so the rect is the ring's outer edge and the
/// stroke fills `[gap, gap + w]`.
#[inline]
pub fn ring_of(s: &crate::desc::NodeState) -> Option<(crate::display::Rect, f32, f32)> {
    if s.focus_ring == 0 || s.size.w <= 0.0 || s.size.h <= 0.0 {
        return None;
    }
    let (w, gap) = (s.focus_ring as f32, FOCUS_GAP);
    let r = rect_of(s);
    let o = gap + w;
    Some(([r[0] - o, r[1] - o, r[2] + o, r[3] + o], s.radius + o, w))
}

/// The transparent space between a control and its focus ring, so a
/// ring the colour of the control's body still reads as a ring.
pub const FOCUS_GAP: f32 = 2.0;

/// What a keyboard user must see of `s`: its box and its focus ring, the
/// rect [`focus_ring`] strokes — M95/T95.8 (`docs/reveal-decision.md`).
/// What the pass reveals for a node whose
/// [`Node::reveal_rect`](crate::widget::Node::reveal_rect) is `None`.
pub fn ring_rect(s: &crate::desc::NodeState) -> crate::display::Rect {
    let r = rect_of(s);
    if s.focus_ring == 0 {
        return r;
    }
    let o = FOCUS_GAP + s.focus_ring as f32;
    [r[0] - o, r[1] - o, r[2] + o, r[3] + o]
}

/// **How far to scroll so the span `lo..hi` shows in the viewport
/// `v0..v1`** — the least distance, CSS's `"nearest"`; positive scrolls
/// further on — M95/T95.8 (`docs/reveal-decision.md`).
///
/// Nothing when the span already shows or already covers the viewport.
/// Otherwise its near edge goes to the viewport's near edge, or its far
/// edge when it is the longer of the two, so a span taller than the
/// viewport shows as much of itself as fits from the side it came from.
/// A non-finite span compares false everywhere and moves nothing.
pub fn reveal_by(lo: f32, hi: f32, v0: f32, v1: f32) -> f32 {
    if lo < v0 && hi < v1 {
        (lo - v0).max(hi - v1)
    } else if hi > v1 && lo > v0 {
        (hi - v1).min(lo - v0)
    } else {
        0.0
    }
}

/// Draw `i`'s border, if it has one.
///
/// One helper rather than a copy in every widget that fills, for the
/// reason `focus_ring` gives two functions up: a border that differs
/// between widgets is a border a user cannot learn. Every call site is
/// immediately after the node's own `rounded_rect`, because a border is
/// drawn over the fill it encloses.
///
/// **Inset, so it costs the node no space.** A border drawn as a larger
/// rect underneath — which is how `focus_ring` does it, correctly, for a
/// ring that means "this has focus" — would make a bordered control
/// wider than an unbordered one beside it.
pub fn border(st: &[NodeState], i: usize, out: &mut dyn crate::Painter) {
    let s = &st[i];
    if s.border_width == 0 || s.border_color.3 == 0 {
        return;
    }
    out.stroked_rect(rect_of(s), s.border_color, s.radius, s.border_width as f32);
}

/// Draw `i`'s own drop shadow, if it has one — M63/T63.6
/// (`docs/plan-style-capabilities.md`).
///
/// The spread, colour and offset are the node's resolved
/// [`NodeState::shadow`], [`NodeState::shadow_color`] and
/// [`NodeState::shadow_offset`], so a shadow looks as its style says
/// wherever it is painted from. Every container that draws a shadow under
/// its own box calls this, before its fill and its children: the derive's
/// emitted `paint`, `Repeat`, and the widgets that paint a panel. One out-of-line
/// call per container rather than the five arguments at every site.
///
/// **`#[inline(always)]`, measured**: out of line it cost the paint-only
/// firmware 46 B more `.text` than inlined (the derive's call sites lose
/// their constant node index, and `paint` had inlined the old guard and
/// call at each one), `docs/plan-style-capabilities.md` T63.6.
#[inline(always)]
pub fn shadow(st: &[NodeState], i: usize, out: &mut dyn crate::Painter) {
    let s = &st[i];
    if s.shadow > 0.0 {
        let (offset, color) = shadow_look(s);
        out.shadow(rect_of(s), s.radius, s.shadow, offset, color);
    }
}

/// The offset and colour node `s`'s shadow is painted with — M63/T63.6:
/// its style's ([`NodeState::shadow_offset`], [`NodeState::shadow_color`])
/// where the build honours them ([`HONOURS_SHADOW_LOOK`]), and otherwise
/// the drop and [`crate::display::SHADOW_COLOR`], what every shadow was
/// before. For a widget that paints a shadow of its own spread
/// (`Surface`'s elevation) as well as [`shadow`].
///
/// **Faded with the node** — M97/T97.6, R-k-close-8: a disabled node's
/// colours are 40% of their alpha ([`record_painted`]), and its shadow was
/// drawn at full strength under them.
#[inline]
pub fn shadow_look(s: &NodeState) -> (Option<crate::desc::Point>, crate::display::Color) {
    let (at, c) = if HONOURS_SHADOW_LOOK {
        (s.shadow_offset.point(), s.shadow_color)
    } else {
        (None, crate::display::SHADOW_COLOR)
    };
    if s.disabled {
        return (at, crate::display::Color(c.0, c.1, c.2, (c.3 as u16 * 2 / 5) as u8));
    }
    (at, c)
}

/// Copy `style`'s shadow colour and offset into node `i`'s state, for
/// [`shadow_look`] at paint — M63/T63.6. [`record_painted`] does this for a
/// node whose style has a shadow; a widget that paints a shadow of its own
/// spread whatever its style says (`Card`'s elevation) calls this after it.
#[inline]
pub fn stamp_shadow_look(st: &mut [NodeState], i: usize, style: &Style) {
    st[i].shadow_color = style.shadow_color;
    st[i].shadow_offset = style.shadow_offset;
}

/// Draw `i`'s fill, if it has one — M82/T82.3
/// (`docs/plan-paint-vocabulary.md`).
///
/// [`NodeState::fill`] is an index into the table the painter answers
/// ([`crate::Painter::fills`]): `0` draws nothing, `n` draws entry
/// `n - 1` as an ordinary inline [`crate::Painter::gradient`] over the
/// node's box, rounded by its radius. So what reaches `Recording`,
/// `hash_into`, the journal and the window is the resolved stops, never
/// the index (`docs/plan-iced-roadmap.md` §2.9). An index past the table's
/// end draws nothing, which is also what a painter with no table (`&[]`,
/// the firmware's `Checksum`) does: it paints the flat `bg` alone.
///
/// Called at every one of [`border`]'s call sites, **before** the node's
/// flat `bg`, so the fill shows where the background is transparent and a
/// background colour still covers it; `scripts/check_fill_paint.sh` keeps
/// the two call sites paired. A disabled node's stops fade to 40% alpha,
/// as [`record_painted`] fades `bg` (M57/A16).
pub fn fill(st: &[NodeState], i: usize, out: &mut dyn crate::Painter) {
    let s = &st[i];
    if s.fill == 0 {
        return;
    }
    let Some(f) = out.fills().get(s.fill as usize - 1).copied() else {
        return;
    };
    let mut stops = f.stops;
    if s.disabled {
        for c in stops.color.iter_mut() {
            c.3 = (c.3 as u16 * 2 / 5) as u8;
        }
    }
    out.gradient(rect_of(s), stops, f.shape, s.radius);
}

/// A node's absolute box, for emitting commands.
#[inline]
pub fn rect_of(st: &NodeState) -> crate::display::Rect {
    [st.pos.x, st.pos.y, st.pos.x + st.size.w, st.pos.y + st.size.h]
}

/// Space consumed by gaps between `n` children.
#[inline]
#[doc(hidden)]
pub const fn spaced(n: usize, spacing: f32) -> f32 {
    if n > 1 {
        spacing * (n - 1) as f32
    } else {
        0.0
    }
}

/// Whether a child styled `cs` takes space in a derived row, column or
/// flow: a gap, a Fill or Flexible portion, a line or grid slot — M91,
/// R-macros-3.
///
/// False only for a child styled `visible: false` **whose kind honours
/// it**, read from its root's [`crate::style::Seed::reads`], which
/// `style_reads.rs` holds equal to what the kind's output does. An
/// `Either` is the kind that does not: hiding its own node changes nothing
/// (`Style::visible`'s rustdoc), so it keeps its gap and its share, or a
/// container would close the gap over a branch still drawn there. `seeds`
/// is a `const` slice, so the check folds to `cs.visible` or to `true`.
#[inline(always)]
#[doc(hidden)]
pub fn takes_space(seeds: &[crate::style::Seed], cs: &Style) -> bool {
    cs.visible
        || !matches!(seeds.first(), Some(s) if s.reads.contains(crate::style::Fields::VISIBLE))
}

/// Whether child `n`, styled `cs`, takes a place in its derived
/// container's flow: [`takes_space`] for what its style says, and
/// [`crate::widget::Node::in_flow`] for what it says of itself this frame
/// — an `Option` that is `None`, a closed `Veil`, a hidden `Toast`, a
/// `Popup` (M104/T104.0, GitHub #6, #7, #10). Every site the derive counts
/// a gap, a portion or a line slot at asks this, so a child that hides
/// itself inside its own `layout` is not counted before it does.
///
/// `n` is the field itself, statically typed, so for a kind that keeps
/// the provided `in_flow` this folds to [`takes_space`] alone.
#[inline(always)]
#[doc(hidden)]
pub fn occupies<N: crate::widget::Node + ?Sized>(seeds: &[crate::style::Seed], cs: &Style, n: &N) -> bool {
    takes_space(seeds, cs) && n.in_flow()
}

/// A container's own axis: which of width/height is the main one.
#[derive(Clone, Copy, PartialEq)]
pub enum Axis {
    Row,
    Column,
}

impl Axis {
    #[inline]
    pub fn main(&self, s: Size) -> f32 {
        match self {
            Axis::Row => s.w,
            Axis::Column => s.h,
        }
    }
    #[inline]
    pub fn cross(&self, s: Size) -> f32 {
        match self {
            Axis::Row => s.h,
            Axis::Column => s.w,
        }
    }
    #[inline]
    pub fn size(&self, main: f32, cross: f32) -> Size {
        match self {
            Axis::Row => Size { w: main, h: cross },
            Axis::Column => Size { w: cross, h: main },
        }
    }
    /// The child's `Length` along this container's main axis.
    #[inline]
    pub fn main_len(&self, s: &Style) -> Length {
        match self {
            Axis::Row => s.width,
            Axis::Column => s.height,
        }
    }

    /// …and along the cross axis.
    #[inline]
    pub fn cross_len(&self, s: &Style) -> Length {
        match self {
            Axis::Row => s.height,
            Axis::Column => s.width,
        }
    }
}

/// **What a container offers its own content**: on an axis where its
/// own length is `Fixed`, that length — clamped into the offer exactly
/// as [`resolve_self`] will clamp it — and not the whole offer.
///
/// Found by M56 (`docs/plan-showcase-design.md`,
/// `crates/fulgurite/tests/fixed_container.rs`): the derive computed
/// a container's content box from what it was *offered* and applied its
/// own `Fixed` size only when it resolved its box afterwards, so a
/// `Fixed(60)` column offered 400 px gave a `FILL` child 380 px of height
/// and a `Fixed(320)` column holding a grid laid the grid's rows out
/// 727 px wide. It stayed hidden while every such container sat in a
/// parent offering less than its fixed size.
///
/// **Part of the wrapper kit** (M92/T92.94, R-g-trait-9): a hand-written
/// container computes what it offers its content from this, never from
/// `limits`. Four wrappers were found laying out across their offer
/// before it was the rule (`docs/plan-widget-fixes.md`, B26).
///
/// **And the node's own [`Limits`]** (M63/T63.1): a `max_w` narrows what
/// the content is offered, a `min_w` raises it, and an aspect ratio makes
/// the open axis tight once the other is decided — the same answer
/// [`resolve_self`] reaches afterwards, so a `max-width: 200px` `Fill`
/// column offered 400 px gives its `Fill` child 200 px, not 400
/// (`crates/fulgurite/tests/size_limits.rs`). A node with no limits — every
/// node by default — takes the branch to the code below and nothing else.
#[inline]
pub fn within_own_size(limits: Constraints, style: &Style) -> Constraints {
    if HONOURS_LIMITS && !style.limits.is_none() {
        return limited_offer(limits.min_w, limits.max_w, limits.min_h, limits.max_h, style);
    }
    let mut c = limits;
    if let Length::Fixed(v) = style.width {
        let w = limits.clamp(Size { w: v, h: 0.0 }).w;
        c.min_w = w;
        c.max_w = w;
    }
    if let Length::Fixed(v) = style.height {
        let h = limits.clamp(Size { w: 0.0, h: v }).h;
        c.min_h = h;
        c.max_h = h;
    }
    c
}

/// The content box: the node's limits minus its own padding. Part of
/// the wrapper kit (M92/T92.94): what a padded container offers, after
/// [`within_own_size`].
#[inline]
pub fn inner_limits(limits: Constraints, pad: crate::style::Edges) -> Constraints {
    Constraints {
        min_w: (limits.min_w - pad.horizontal()).max(0.0),
        max_w: (limits.max_w - pad.horizontal()).max(0.0),
        min_h: (limits.min_h - pad.vertical()).max(0.0),
        max_h: (limits.max_h - pad.vertical()).max(0.0),
    }
}

/// Limits for a non-`Fill` child: it may take up to whatever is left.
#[inline]
#[doc(hidden)]
pub fn loose_child(
    axis: Axis,
    inner: Constraints,
    remaining_main: f32,
    align: Align,
) -> Constraints {
    let cross_min = if align == Align::Fill { axis.cross_of(inner) } else { 0.0 };
    match axis {
        Axis::Row => Constraints {
            min_w: 0.0,
            max_w: remaining_main.max(0.0),
            min_h: cross_min,
            max_h: inner.max_h,
        },
        Axis::Column => Constraints {
            min_w: cross_min,
            max_w: inner.max_w,
            min_h: 0.0,
            max_h: remaining_main.max(0.0),
        },
    }
}

/// One round of a derived row's or column's scan 2 — M85/T85.1
/// (`docs/plan-layout-input.md`).
///
/// Scan 2 runs twice over **one** emitted body per field: first the
/// `Flexible` children (`fills == false`), each under a loose maximum of
/// its share, then the `FillPortion` children (`fills == true`), each
/// tight at its share of what the first round left. Everything that
/// differs between the two rounds is decided out of line, in
/// [`round_takes`] and [`round_limits`], so the body the derive emits
/// per field carries no branch on the round for the optimiser to
/// duplicate it by: two bodies, or one body that was unrolled or split
/// by round, cost the embedded fixture 1,528–2,040 B of firmware
/// `.text`, over K4's 1,000 (`docs/results-layout-input.md` T85.1).
///
/// **A `Round` never needs memory of its own** (the T85.1 stack fix,
/// `docs/results-embedded.md` "The stack, measured"). Its methods are
/// inlined façades that pass every field to the out-of-line helpers as
/// a scalar, so the struct dissolves into registers. The first shape
/// was one `#[inline(never)] fn limits(&self, l: Length) ->
/// Option<Constraints>`: the `Round`, the `Length` (passed by
/// reference) and the `Option` (returned through a slot) were three
/// stack temporaries in every derived row's and column's `layout`
/// frame, and `just stack` measured that frame 72 B larger per level —
/// over the model's 272 B slope. Asking [`Round::takes`] and then
/// [`Round::limits`], which answers a bare `Constraints` straight into
/// the slot the child's `layout` is handed, keeps 48 B of the 72 back.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct Round {
    pub axis: Axis,
    pub inner: Constraints,
    pub align: Align,
    /// The fills' round, or the `Flexible` children's.
    pub fills: bool,
    /// What is left to divide.
    pub free: f32,
    /// The portions it is divided by: the fills' alone in their round,
    /// `Flexible` and fill portions together in the first.
    pub div: f32,
}

impl Round {
    /// Whether the child styled `cs` is this round's kind: a `Flexible`
    /// main-axis length in the first round, a `FillPortion` in the
    /// fills'. Out of line, in [`round_takes`]; inlining it measured
    /// worse on the stack and no better on `.text`.
    #[inline(always)]
    pub fn takes(&self, cs: &Style) -> bool {
        round_takes(cs, self.axis, self.fills)
    }

    /// The limits for a child styled `cs`, which [`Round::takes`]
    /// answered `true` for. A fill's share is computed as
    /// `free * k / div` — the expression scan 2 always used, so a row
    /// with no `Flexible` child divides bit for bit as before.
    #[inline(always)]
    pub fn limits(&self, cs: &Style) -> Constraints {
        let i = self.inner;
        round_limits(
            cs, self.axis, self.align, self.fills, self.free, self.div, i.min_w, i.max_w, i.min_h,
            i.max_h,
        )
    }

    /// What a child laid out in this round leaves the fills less: its
    /// main-axis size in the `Flexible` round, nothing in the fills'.
    #[inline]
    pub fn flexible_took(&self, main: f32) -> f32 {
        if self.fills {
            0.0
        } else {
            main
        }
    }
}

/// [`Round::takes`], out of line (see [`Round`] for why).
#[inline(never)]
#[doc(hidden)]
pub fn round_takes(cs: &Style, axis: Axis, fills: bool) -> bool {
    // A hidden child divides nothing: scan 1 laid it out (its own `layout`
    // zeroed it) and counted no portion for it (M91, R-macros-3).
    matches!(
        (fills, axis.main_len(cs)),
        (true, Length::FillPortion(_)) | (false, Length::Flexible(_))
    )
}

/// [`Round::limits`], out of line, with the round and the content box
/// passed as scalars so they travel in registers rather than in a struct
/// the caller keeps on its stack (see [`Round`]). Called only for a
/// child [`round_takes`] accepted; any other length divides nothing.
#[inline(never)]
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn round_limits(
    cs: &Style,
    axis: Axis,
    align: Align,
    fills: bool,
    free: f32,
    div: f32,
    min_w: f32,
    max_w: f32,
    min_h: f32,
    max_h: f32,
) -> Constraints {
    let k = match axis.main_len(cs) {
        Length::FillPortion(k) | Length::Flexible(k) => k,
        _ => 0,
    };
    let inner = Constraints { min_w, max_w, min_h, max_h };
    let share = if div == 0.0 { 0.0 } else { free * k as f32 / div };
    // The child's own `align-self` over the container's (M64/T64.10).
    let align = align_for(align, cs);
    if fills {
        fill_child(axis, inner, share, align)
    } else {
        loose_child(axis, inner, share, align)
    }
}

/// Tight main-axis limits for a `Fill` child's share.
#[inline]
#[doc(hidden)]
pub fn fill_child(axis: Axis, inner: Constraints, share: f32, align: Align) -> Constraints {
    let cross_min = if align == Align::Fill { axis.cross_of(inner) } else { 0.0 };
    match axis {
        Axis::Row => Constraints {
            min_w: share.max(0.0),
            max_w: share.max(0.0),
            min_h: cross_min,
            max_h: inner.max_h,
        },
        Axis::Column => Constraints {
            min_w: cross_min,
            max_w: inner.max_w,
            min_h: share.max(0.0),
            max_h: share.max(0.0),
        },
    }
}

impl Axis {
    #[inline]
    pub fn main_of(&self, c: Constraints) -> f32 {
        match self {
            Axis::Row => c.max_w,
            Axis::Column => c.max_h,
        }
    }

    #[inline]
    fn cross_of(&self, c: Constraints) -> f32 {
        match self {
            Axis::Row => c.max_h,
            Axis::Column => c.max_w,
        }
    }
}

/// Resolve a container's own size from its content, honouring its own
/// `Length`s: `Fill` takes the whole limit, `Fixed` takes its value,
/// `Shrink` and `Flexible` take the content size — then clamped.
#[inline]
pub fn resolve_self(limits: Constraints, style: &Style, content: Size) -> Size {
    // Every leaf resolves its own box here, so this is the one place a
    // leaf can honour `visible`. Before 2026-09-02 no leaf read the flag
    // at all: `ops.rs` contained zero occurrences of it, so hiding a
    // `Label` changed nothing — it kept its size and kept painting
    // (`docs/plan-review-fixes.md` F1.6).
    if !style.visible {
        return Size::default();
    }
    // M63/T63.1: the node's own limits and ratio, out of line, so a node
    // with none pays one byte compare (`Limits::is_none`); the offer goes
    // as scalars (`limited_offer` says why).
    if HONOURS_LIMITS && !style.limits.is_none() {
        return limited_box(limits.min_w, limits.max_w, limits.min_h, limits.max_h, style, content);
    }
    // An unbounded axis is a scroll region's (A5). `Fill` there cannot
    // mean the maximum — it is infinite — so it means the content, and
    // the enclosing scroller's viewport reaches the *children* through
    // `LayoutCx::fill_extent`. Either way no infinity reaches a `Size`.
    // `Flexible` resolves as `Shrink`: a derived row or column has
    // already capped it at its share through the limits (M85/T85.1), and
    // everywhere else it divides nothing.
    let w = match style.width {
        Length::Fixed(v) => v,
        Length::Shrink | Length::Flexible(_) => content.w,
        Length::FillPortion(_) if !limits.max_w.is_finite() => content.w,
        Length::FillPortion(_) => limits.max_w,
    };
    let h = match style.height {
        Length::Fixed(v) => v,
        Length::Shrink | Length::Flexible(_) => content.h,
        Length::FillPortion(_) if !limits.max_h.is_finite() => content.h,
        Length::FillPortion(_) => limits.max_h,
    };
    limits.clamp(Size { w, h })
}

/// Whether this build honours [`Limits`] — the core's `rich-style` feature
/// (M63/T63.1), which `std` implies. Without it a node's limits are stored
/// and not applied, and the no_std firmware links none of the code below:
/// with it, the interactive firmware grew 1,950 B against K4's 550
/// (`docs/plan-style-capabilities.md` T63.1). A `const`, so a widget's own
/// check folds away too (`text_room` in `fulgurite-widgets`).
pub const HONOURS_LIMITS: bool = cfg!(feature = "rich-style");

/// Whether this build honours [`crate::style::Margin`] — the core's
/// **opt-in** `margin` feature (M63/T63.2), which `std` does not imply.
/// Without it a margin is stored and not applied, the derive's per-child
/// margin code folds away to what it emitted before M63/T63.2, and the
/// derived seeds do not declare [`crate::style::Fields::MARGIN`], so the
/// lint reports a margin rule. Opt-in because K63.2 fired with it on by
/// default: a tree with no margin paid +1.2–3.8% of its layout's
/// instructions and +3–7% of its cycles for the per-child checks
/// (`docs/plan-style-capabilities.md` T63.2).
pub const HONOURS_MARGIN: bool = cfg!(feature = "margin");

/// Whether this build honours a shadow's colour and offset
/// ([`crate::style::Style::shadow_color`],
/// [`crate::style::Style::shadow_offset`]) — M63/T63.6, behind
/// `rich-style` as [`HONOURS_LIMITS`] is. Without it both are stored and
/// not applied, and every shadow is painted as before M63: dropped by
/// 0.35 × its spread, in [`crate::display::SHADOW_COLOR`]. Gated because
/// materialising the offset cost the paint-only firmware +196 B of
/// `.text`, past K63.2's 1% of its headline, though no firmware sets one
/// (`docs/plan-style-capabilities.md` T63.6).
pub const HONOURS_SHADOW_LOOK: bool = cfg!(feature = "rich-style");

/// Whether this build honours a node's [`crate::style::TextAlign`] —
/// M63/T63.3, behind `rich-style` as [`HONOURS_LIMITS`] is. Without it no
/// alignment is stored ([`crate::style::TextFlow`] is the overflow alone,
/// and `Style` the 104 B it was), [`record_painted`] copies no
/// [`crate::NodeState::text_look`], so every `Label` hands
/// `Painter::text_run` `Start`, and a [`crate::font::BakedFace`], which
/// finds a line's ink by shaping the run again because it holds no buffer,
/// links none of that code. With a field of its own in every build the
/// paint-only firmware grew +198 B (`docs/plan-style-capabilities.md`
/// T63.3). A [`crate::text::TextPaint`] that is handed an alignment applies
/// it in every build.
pub const HONOURS_TEXT_ALIGN: bool = cfg!(feature = "rich-style");

/// Whether this build applies a node's opacity ([`crate::style::Opacity`])
/// — M63/T63.4, behind the core's **opt-in** `opacity` feature, which
/// nothing implies (T63.2's fallback, the owner's decision of 2026-11-26):
/// with it on by default, [`paint_child`]'s check per child cost a tree with
/// no opacity +2.5–2.9% of `crossover`'s instructions against K63.2's 2%,
/// and +2.2% after the best of four recoveries
/// (`docs/plan-style-capabilities.md` T63.4). Without it [`record_painted`]
/// stamps no fade, [`paint_child`] is the plain call, the seeds do not
/// declare [`crate::style::Fields::OPACITY`] and the sheet lint reports an
/// opacity rule. `opacity` implies `rich-style`, which **stores** the byte:
/// a host build keeps a sheet's opacity and does not apply it, and the
/// firmware, whose `Style` has no byte to spare, stores none.
pub const HONOURS_OPACITY: bool = cfg!(feature = "opacity");

/// Whether this build honours a derived row's or column's
/// [`crate::style::Justify`] — M64/T64.9, behind `rich-style` as
/// [`HONOURS_LIMITS`] is, because the byte it lives in
/// ([`crate::style::Arrange`]) is stored only there. Without it the derive's
/// `place` folds to what it emitted before M64, and the seeds do not declare
/// [`crate::style::Fields::JUSTIFY`], so the lint reports a justify rule.
pub const HONOURS_JUSTIFY: bool = cfg!(feature = "rich-style");

/// **Whether this build lays a shrinking container's cross-`Fill` children
/// out twice more** — M104/T104.13 (GitHub #15). A derived row or column
/// leaves a cross-`Fill` child out of its cross extent, so a `Fill` spacer
/// cannot inflate a `Shrink` row to the viewport; so a `Shrink` column of
/// only `Fill` children settled at 0, and a `Fill` child's descendants were
/// measured against the looser bound it was offered, not the extent the
/// container settled on (a 120 px fill row held two 300 px fill labels).
/// With this, a container whose own cross axis resolves from its content
/// ([`shrinks_across`]) lays each such child out once under an unbounded
/// cross axis — where `Fill` means the content ([`resolve_self`]) — and
/// counts that natural size, then once more at the extent it settles on
/// ([`shrink_extent`]). The derive seeds a container `width: Fill`,
/// `height: Shrink`, so a column fills across and pays one comparison, and
/// a row shrinks across and checks each child's height: only a child that
/// fills it is laid out the two more times, and under `Boundaries` its
/// subtree is laid out every frame, since the three calls offer it three
/// different limits. `rich-style`, as [`HONOURS_LIMITS`] is: the two more
/// per-field calls are emitted into every derived container, and the
/// firmware links none of them (`docs/plan-issues-m104.md` T104.13).
pub const HONOURS_SHRINK_FILL: bool = cfg!(feature = "rich-style");

/// Whether a derived container's own cross axis resolves from its content
/// (`Shrink`, or `Flexible`, which resolves as it) — [`HONOURS_SHRINK_FILL`].
#[inline]
#[doc(hidden)]
pub fn shrinks_across(axis: Axis, me: &Style) -> bool {
    matches!(axis.cross_len(me), Length::Shrink | Length::Flexible(_))
}

/// A child's last limits with the cross axis unbounded: where its `Fill`
/// resolves to its content — [`HONOURS_SHRINK_FILL`]'s first pass.
#[inline]
#[doc(hidden)]
pub fn natural_limits(axis: Axis, c: Constraints) -> Constraints {
    match axis {
        Axis::Row => Constraints { min_h: 0.0, max_h: f32::INFINITY, ..c },
        Axis::Column => Constraints { min_w: 0.0, max_w: f32::INFINITY, ..c },
    }
}

/// A child's last limits with the cross axis pinned at `extent` —
/// [`HONOURS_SHRINK_FILL`]'s second pass, so its descendants are measured
/// against the extent the container settled on.
#[inline]
#[doc(hidden)]
pub fn at_extent(axis: Axis, c: Constraints, extent: f32) -> Constraints {
    match axis {
        Axis::Row => Constraints { min_h: extent, max_h: extent, ..c },
        Axis::Column => Constraints { min_w: extent, max_w: extent, ..c },
    }
}

/// **The cross extent a shrinking container settles on**, inside its
/// padding: its own box resolved from `used` along the main axis and
/// `cross` across, as `settle` will resolve it — [`HONOURS_SHRINK_FILL`].
#[inline(never)]
#[doc(hidden)]
pub fn shrink_extent(axis: Axis, limits: Constraints, me: &Style, used: f32, cross: f32) -> f32 {
    let pad = match axis {
        Axis::Row => me.padding.vertical(),
        Axis::Column => me.padding.horizontal(),
    };
    let c = axis.size(used, cross);
    let padded = Size { w: c.w + me.padding.horizontal(), h: c.h + me.padding.vertical() };
    let s = if HONOURS_LIMITS && !me.limits.is_none() {
        limited_box(limits.min_w, limits.max_w, limits.min_h, limits.max_h, me, padded)
    } else {
        resolve_self(limits, me, padded)
    };
    (axis.cross(s) - pad).max(0.0)
}

/// Whether this build honours a derived wrap's or grid's
/// [`crate::style::LineGap`] — M64/T64.9, [`HONOURS_JUSTIFY`]'s reason.
/// Without it a flow's lines are `spacing` apart, as before M64.
pub const HONOURS_LINE_GAP: bool = cfg!(feature = "rich-style");

/// Whether this build honours a child's `align-self`
/// ([`crate::style::Arrange::align_self`]) — M64/T64.10, behind the core's
/// **opt-in `margin` feature** (with `rich-style`, which stores the bits):
/// both are a read the parent makes of every child at every layout site,
/// and one opt-in is simpler to explain than two (`docs/plan-lss-parity.md`
/// Q4). K64.2 fired with it on under `rich-style` — a tree with no
/// `align-self` paid up to +3.6% of `crossover`'s instructions, and +2.3%
/// after one recovery (`docs/results-lss-parity.md` §15) — so the plan's
/// fallback, approved by the owner in advance, is taken. Without it a
/// derived row, column and stack align every child by their own `align`,
/// as before M64, the cascade applies no `align-self`, the seeds do not
/// declare [`crate::style::Fields::ALIGN_SELF`], and the sheet lint reports
/// an `align-self` rule as doing nothing.
pub const HONOURS_ALIGN_SELF: bool = cfg!(all(feature = "margin", feature = "rich-style"));

/// Whether this build honours a derived container's
/// [`crate::style::Overflow`] — M64/T64.11, behind `rich-style` as
/// [`HONOURS_JUSTIFY`] is, because the bit lives in the same byte
/// ([`crate::style::Arrange`]). Without it [`stamp_clip`] and [`clips`]
/// fold away, every derived container draws its children unclipped as
/// before M64, and the seeds do not declare
/// [`crate::style::Fields::BOX_OVERFLOW`], so the lint reports the rule.
pub const HONOURS_OVERFLOW: bool = cfg!(feature = "rich-style");

/// Whether this build honours a `Label`'s [`crate::style::TextDecoration`]
/// — M64/T64.12, behind `rich-style` as [`HONOURS_TEXT_ALIGN`] is, because
/// it lives in the alignment's byte ([`crate::style::TextLook`]). Without it
/// no decoration is stored, `Label`'s seed does not declare
/// [`crate::style::Fields::TEXT_DECORATION`], and the lint reports the rule.
pub const HONOURS_TEXT_DECORATION: bool = cfg!(feature = "rich-style");

/// Whether this build gives a repeater's rows their looks — M64/T64.15
/// (`docs/lss-selectors-decision.md` §7, `arena::RowLooks`, with `alloc`):
/// `:hovered` and `:selected` on a row template's root. Behind
/// `rich-style`, a host-only capability as every run-time one M64 adds is
/// (`docs/plan-lss-parity.md` §2.1), so the `alloc` tier's firmware links
/// none of it. Without it no look is resolved, the matcher holds no row
/// state, a repeater keeps its tints, and the lint reports such a rule
/// unmatched.
pub const HONOURS_ROW_LOOKS: bool = cfg!(feature = "rich-style");

/// [`NodeState::paint_mix`]'s clip bit — M64/T64.11: set when a derived
/// container clips its children ([`crate::style::Overflow::Clip`]).
pub const CLIP_BIT: u32 = 1 << 24;

/// **Whether the node clips its children by its style**, as its last
/// layout stamped it — M64/T64.11. What a derived container's `paint`
/// pushes a clip by and what [`clips_at`] adds to the type's answer, so
/// paint, the audit, the visibility pass and the agent's damage read one
/// bit. `false` where the build stores no [`crate::style::Overflow`].
#[inline(always)]
pub fn clips(n: &NodeState) -> bool {
    HONOURS_OVERFLOW && n.paint_mix & CLIP_BIT != 0
}

/// **Whether node `n`, whose state is `st`, clips its children** — by its
/// type ([`crate::widget::Node::clips_children`]: `ScrollView`, `Pin`, the
/// arena owners) or by its style ([`clips`], a derived container styled
/// `overflow: clip`, M64/T64.11). The one question the audit, the
/// visibility pass ([`crate::pass::in_view`]) and the agent's damage ask,
/// so none can see one kind of clip and miss the other.
///
/// **A function and not the trait method's answer**, because a method that
/// took the state grew every firmware's `.text` by a copy of the provided
/// body per implementing type, past K64.3's 16 B
/// (`docs/results-lss-parity.md` §16).
#[inline]
pub fn clips_at<N: crate::widget::Node + ?Sized>(n: &N, st: &NodeState) -> bool {
    clips(st) || n.clips_children()
}

/// Copy `style`'s clip bit into [`NodeState::paint_mix`]'s bit 24 —
/// M64/T64.11, at the tail of a derived container's `layout` and nowhere
/// else: a leaf has no children to clip, so no leaf pays the copy. Keeps
/// every other bit. Nothing where the build does not honour an overflow.
#[inline(always)]
pub fn stamp_clip(st: &mut [NodeState], i: usize, style: &Style) {
    if HONOURS_OVERFLOW {
        let n = &mut st[i];
        n.paint_mix = (n.paint_mix & !CLIP_BIT) | if style.arrange.clips() { CLIP_BIT } else { 0 };
    }
}

/// The cross alignment a derived container gives the child styled `cs`:
/// the child's own `align-self` where it has one and the build honours it
/// ([`HONOURS_ALIGN_SELF`]), else the container's `align` — M64/T64.10.
///
/// **One masked test a child, and the decode out of line** (T64.10's
/// recovery): decoding inline put a jump table on every child at every
/// site of every derived row, column and stack, which cost a tree with no
/// `align-self` K64.2's 2% and more (`docs/results-lss-parity.md` §15).
#[inline(always)]
#[doc(hidden)]
pub fn align_for(parent: Align, cs: &Style) -> Align {
    if HONOURS_ALIGN_SELF && cs.arrange.has_align_self() {
        own_align(cs)
    } else {
        parent
    }
}

/// [`align_for`]'s answer for a child that has an `align-self`, cold.
#[inline(never)]
#[cold]
#[doc(hidden)]
pub fn own_align(cs: &Style) -> Align {
    match cs.arrange.align_self() {
        Some(a) => a,
        None => Align::Start,
    }
}

/// The gap a derived wrap or grid leaves between its lines — M64/T64.9:
/// the node's [`crate::style::LineGap`] where the build honours one
/// ([`HONOURS_LINE_GAP`]), else, and by default, its `spacing`.
#[inline(always)]
#[doc(hidden)]
pub fn line_gap(me: &Style) -> f32 {
    if HONOURS_LINE_GAP {
        me.line_gap.or(me.spacing)
    } else {
        me.spacing
    }
}

/// Where a derived row's or column's first child starts past the content
/// box's start, and what each gap between children gains — M64/T64.9:
/// `free` main-axis px (none if negative) spread by `j` over `shown`
/// children that take space. Out of line and cold, because only a node
/// whose justify is not `Start` calls it.
#[inline(never)]
#[cold]
#[doc(hidden)]
pub fn justify_space(j: crate::style::Justify, free: f32, shown: usize) -> (f32, f32) {
    use crate::style::Justify;
    let free = free.max(0.0);
    let n = shown as f32;
    match j {
        _ if shown == 0 => (0.0, 0.0),
        Justify::Start => (0.0, 0.0),
        Justify::Center => (free / 2.0, 0.0),
        Justify::End => (free, 0.0),
        Justify::SpaceBetween if shown > 1 => (0.0, free / (n - 1.0)),
        Justify::SpaceBetween => (0.0, 0.0),
        Justify::SpaceAround => (free / n / 2.0, free / n),
        Justify::SpaceEvenly => (free / (n + 1.0), free / (n + 1.0)),
    }
}

/// A node's **fade**, 255 minus the alpha its subtree paints at — M63/T63.4:
/// bits 16–23 of [`NodeState::paint_mix`], which [`record_painted`]
/// stamps from [`crate::style::Style::opacity`]. `0`, opaque, in a build
/// that does not honour an opacity ([`HONOURS_OPACITY`]).
#[inline(always)]
pub fn fade_of(n: &NodeState) -> u8 {
    (n.paint_mix >> 16) as u8
}

/// **Paint `child` at `at`, as faded as its style says** — M63/T63.4.
///
/// The one call a node's parent paints it through: the derive's struct and
/// enum bodies, every hand-written container that paints a child at its
/// own index, the arena owners (`List`, `Repeat`, `Dyn`, `Assembled`, each
/// item's root at index 0 of its slice) and the pass's root. A node whose
/// fade ([`fade_of`]) is `0` is painted **exactly as before**: the hot arm
/// is the static, inlined call, kept in one body because splitting the
/// derive's paint in two was what T63.2 found must not happen. Otherwise a
/// cold, out-of-line arm wraps `out` in a [`crate::display::Faded`] and
/// paints the child through `&dyn Node` (`child.node(0)`, which is the
/// child itself), so a nested fade is a wrapper around a wrapper and the
/// alphas multiply.
///
/// **A wrapper that paints its child at its own index does not call this**
/// (an `Option`, a `TextInput`'s field): that child *is* the node, whose
/// fade its parent's call already applied. Hit testing ignores opacity, as
/// CSS does; so does the focus ring, which `driver::paint_focus_ring`
/// paints after the tree, outside every subtree's call.
#[inline(always)]
pub fn paint_child<N: crate::widget::Node + ?Sized>(
    child: &N,
    st: &[NodeState],
    at: usize,
    out: &mut dyn crate::display::Painter,
) {
    // M99/T99.1: the journal signing a container by its own paint — the
    // child is signed on its own (`Painter::elides_children`). Only with
    // `observe`: no firmware pays the call.
    #[cfg(feature = "observe")]
    if out.elides_children() {
        return;
    }
    if HONOURS_OPACITY {
        let f = fade_of(&st[at]);
        if f != 0 {
            return paint_faded(child.node(0), st, at, out, f);
        }
    }
    child.paint(st, at, out);
}

/// [`paint_child`]'s faded arm: out of line and `#[cold]`, so a tree that
/// sets no opacity pays one byte load, compare and branch per child.
#[cold]
#[inline(never)]
fn paint_faded(
    child: &dyn crate::widget::Node,
    st: &[NodeState],
    at: usize,
    out: &mut dyn crate::display::Painter,
    fade: u8,
) {
    child.paint(st, at, &mut crate::display::Faded::new(out, fade));
}

/// An offer less a margin on both axes — M63/T63.2. An unbounded axis
/// stays unbounded.
///
/// **Every margin helper here is out of line and `#[cold]`** behind one
/// compare ([`crate::style::Margin::is_none`]), so the compiler can neither
/// hoist the work into the hot path as branch-free selects (it did, with
/// the sums inline: `crossover`'s `1k/static` +13% instructions) nor keep a
/// `Constraints` in memory for it ([`limited_offer`]'s store-forwarding
/// stall); an offer goes as four `f32`s.
#[inline]
#[doc(hidden)]
pub fn less_margin(min_w: f32, max_w: f32, min_h: f32, max_h: f32, m: crate::style::Margin) -> Constraints {
    let (h, v) = (m.horizontal(), m.vertical());
    Constraints {
        min_w: (min_w - h).max(0.0),
        max_w: (max_w - h).max(0.0),
        min_h: (min_h - v).max(0.0),
        max_h: (max_h - v).max(0.0),
    }
}

/// Lay a child with a margin out: offered `min_w`…`max_h` less its
/// margin, answering its box plus the margin — M63/T63.2, the cold arm of
/// every layout site in the derive, which emits
/// `if HONOURS_MARGIN && !style[at].margin.is_none() { lay_in_margin(..) }
/// else { d.layout(..) }`, so a child with none costs **one compare and a
/// branch** beside the call it always made.
///
/// **A child that takes no space takes no margin** (`shown`, the caller's
/// [`takes_space`]), or a hidden child would keep a gap the size of its
/// margin. The offer arrives as four `f32`s for [`limited_offer`]'s reason.
#[inline(never)]
#[cold]
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn lay_in_margin(
    d: &mut dyn crate::widget::Node,
    cx: &mut crate::LayoutCx,
    min_w: f32,
    max_w: f32,
    min_h: f32,
    max_h: f32,
    style: &[Style],
    st: &mut [NodeState],
    at: usize,
    shown: bool,
) -> Size {
    let m = style[at].margin;
    let s = d.layout(cx, less_margin(min_w, max_w, min_h, max_h, m), style, st, at);
    if shown {
        with_margin(s.w, s.h, m)
    } else {
        s
    }
}

/// A child's margin as its container's `place` reads it: loaded once per
/// child, and [`crate::style::Margin::NONE`] in a build that does not
/// honour margins, so [`outer_by`] and [`inset_margin`] fold away there.
#[inline(always)]
#[doc(hidden)]
pub fn margin_of(cs: &Style) -> crate::style::Margin {
    if HONOURS_MARGIN {
        cs.margin
    } else {
        crate::style::Margin::NONE
    }
}

/// A child's box `s` plus its margin `m` — what it takes along its
/// container's line, and what is aligned. A test of a register for a child
/// with none. `place` asks it of a hidden child too, whose box is 0×0 and
/// whose advance the caller already skips ([`takes_space`]).
#[inline(always)]
#[doc(hidden)]
pub fn outer_by(m: crate::style::Margin, s: Size) -> Size {
    if !m.is_none() {
        return with_margin(s.w, s.h, m);
    }
    s
}

/// [`outer_by`]'s answer for a child with a margin, out of line.
#[inline(never)]
#[cold]
#[doc(hidden)]
pub fn with_margin(w: f32, h: f32, m: crate::style::Margin) -> Size {
    Size { w: w + m.horizontal(), h: h + m.vertical() }
}

/// Where a derived container places a child with margin `m` whose margin
/// box starts at `p`: inset by its left and top margin — M63/T63.2.
#[inline(always)]
#[doc(hidden)]
pub fn inset_margin(p: crate::Point, m: crate::style::Margin) -> crate::Point {
    if !m.is_none() {
        return inset_margin_by(p.x, p.y, m);
    }
    p
}

/// [`inset_margin`]'s answer for a child with a margin, out of line.
#[inline(never)]
#[cold]
#[doc(hidden)]
pub fn inset_margin_by(x: f32, y: f32, m: crate::style::Margin) -> crate::Point {
    crate::Point { x: x + m.left() as f32, y: y + m.top() as f32 }
}

/// `extent` less a child's margin on the axis `horizontal` names, for a
/// stretch — M63/T63.2, out of line for [`less_margin`]'s reason.
#[inline(never)]
#[cold]
#[doc(hidden)]
pub fn less_side(extent: f32, m: crate::style::Margin, horizontal: bool) -> f32 {
    (extent - if horizontal { m.horizontal() } else { m.vertical() }).max(0.0)
}

/// Whether the derive's emitted bodies borrow a node's own `Style` rather
/// than copy it (M63/T63.1): with `std`, yes. **Measured both ways, and
/// the two targets want opposite answers.** On a host the copy made every
/// container's layout pay for `Style`'s size — eight bytes no code read
/// cost `crossover`'s `10/static` 4.3% and `1k/wrap+grid+stack` 2.6% —
/// and borrowing removed that (the same eight bytes, borrowed: −4.5% and
/// +0.4%). On the `size`-profile firmware the borrow grew the cascade
/// fixture 540 B under fat LTO's inlining and the copy does not, so a
/// build without `std` copies (`docs/plan-style-capabilities.md` T63.1).
#[doc(hidden)]
pub const BORROW_OWN_STYLE: bool = cfg!(feature = "std");

/// The offer narrowed by a node's own [`Limits`] — M63/T63.1.
///
/// **The offer's maximum wins over every limit; a limit's maximum wins
/// over the offer's minimum; a minimum wins over a maximum.** So a node is
/// never wider than its parent offers, but a `max-height` `Fill` child of
/// a column takes 120 px of a 400 px share rather than the share — the
/// share is a tight offer (`fill_child`), and CSS's flex item stops at its
/// maximum too; its parent counts the size the child returns.
#[inline]
fn narrowed(c: Constraints, l: &Limits) -> Constraints {
    let one = |lo: f32, hi: f32, min: u16, max: u16| {
        let hi2 = if max != 0 && (max as f32) < hi { max as f32 } else { hi };
        let lo2 = if lo > hi2 { hi2 } else { lo };
        let lo2 = if min != 0 && (min as f32) > lo2 { if (min as f32) < hi { min as f32 } else { hi } } else { lo2 };
        (lo2, if lo2 > hi2 { lo2 } else { hi2 })
    };
    let (min_w, max_w) = one(c.min_w, c.max_w, l.min_w(), l.max_w());
    let (min_h, max_h) = one(c.min_h, c.max_h, l.min_h(), l.max_h());
    Constraints { min_w, max_w, min_h, max_h }
}

/// Whether an axis is decided by the style rather than by the content —
/// the one answer [`limited_offer`] and [`limited_box`] both take
/// (M100/T100.33, R-o-core-style-lss-2): `Fixed`, `Fill` under a finite
/// **offer** (`offered`, the parent's maximum before the node's own
/// limits), or an axis already tight (`lo == hi`). A `max-width` does not
/// make an unbounded scroll axis bounded, so `Fill` there is the content's.
/// Before T100.33 the offer read `Fill` against the maximum the limits had
/// narrowed, so under an unbounded width a `max-width` `Fill` node with a
/// ratio offered its content a height derived from the maximum while its box
/// derived it from the content (`crates/fulgurite/tests/size_limits.rs`).
#[inline(always)]
fn axis_set(l: Length, lo: f32, hi: f32, offered: f32) -> bool {
    matches!(l, Length::Fixed(_)) || (l.is_fill() && offered.is_finite()) || lo == hi
}

/// [`within_own_size`] for a node with [`Limits`], out of line — M63/T63.1.
///
/// The offer narrowed by the limits, then the `Fixed` lengths clamped into
/// that, then — with a ratio — the open axis made tight at the decided
/// one through it, as [`limited_box`] will resolve it. An axis is decided
/// when it is `Fixed`, `Fill` under a finite offer, or already tight
/// ([`axis_set`], which `limited_box` asks too).
///
/// **The offer arrives as four `f32`s, not a `Constraints`** (M63/T63.1,
/// the shape [`round_limits`] took in M85). Passed as a struct, a caller
/// that tested for limits had to hold the whole offer in memory for this
/// call, and loaded it with one 16-byte read right after the caller's
/// caller had stored it field by field: a store-forwarding stall on every
/// node, limits or not, which was 48% of `text_limits`' cycles and the
/// `grid` bench's layout 20.40 → 30.48 µs. Four scalars travel in
/// registers (`docs/plan-style-capabilities.md` T63.1).
#[inline(never)]
#[cold]
#[doc(hidden)]
pub fn limited_offer(min_w: f32, max_w: f32, min_h: f32, max_h: f32, style: &Style) -> Constraints {
    let (width, height, l) = (style.width, style.height, style.limits);
    let mut c = narrowed(Constraints { min_w, max_w, min_h, max_h }, &l);
    // The limits alone, before a `Fixed` length made its axis tight: the
    // range a followed axis may move in (R-o-close-13, below).
    let n = c;
    if let Length::Fixed(v) = width {
        let w = c.clamp(Size { w: v, h: 0.0 }).w;
        c.min_w = w;
        c.max_w = w;
    }
    if let Length::Fixed(v) = height {
        let h = c.clamp(Size { w: 0.0, h: v }).h;
        c.min_h = h;
        c.max_h = h;
    }
    if let [rw @ 1..=255, rh @ 1..=255] = l.ratio() {
        let (rw, rh) = (rw as f32, rh as f32);
        let (w_set, h_set) = (axis_set(width, c.min_w, c.max_w, max_w), axis_set(height, c.min_h, c.max_h, max_h));
        // As `limited_box` resolves it: when a limit cuts the derived axis,
        // the decided one follows it, so the content is offered the box. It
        // follows inside its limits, not inside the tight range a `Fixed`
        // length gave it above: the box moves a `Fixed` axis too, and before
        // M100/T100.33 (R-o-close-13) the offer kept `height: 250px` under a
        // `max-width` that cut its 16 / 9 width to 300 while the box took
        // 168.75.
        if w_set && !h_set {
            let want = c.max_w * rh / rw;
            let h = crate::num::clamp(want, c.min_h, c.max_h);
            if h != want {
                let w = crate::num::clamp(h * rw / rh, n.min_w, n.max_w);
                c.min_w = w;
                c.max_w = w;
            }
            c.min_h = h;
            c.max_h = h;
        } else if h_set && !w_set {
            let want = c.max_h * rw / rh;
            let w = crate::num::clamp(want, c.min_w, c.max_w);
            if w != want {
                let h = crate::num::clamp(w * rh / rw, n.min_h, n.max_h);
                c.min_h = h;
                c.max_h = h;
            }
            c.min_w = w;
            c.max_w = w;
        }
    }
    c
}

/// [`resolve_self`] for a node with [`Limits`], out of line — M63/T63.1.
///
/// Each axis resolves as `resolve_self` resolves it, inside the narrowed
/// offer; then the ratio fills in an open axis from the decided one (the
/// height from the width when both are open), and when a limit cuts the
/// derived axis the other follows it, so the ratio holds whenever a box
/// inside both axes' limits has it. `limits` is the offer, as for
/// `resolve_self`: whether `Fill` means the maximum is the offer's
/// question, and a `max_w` does not make an unbounded scroll axis bounded.
/// The offer is four scalars for [`limited_offer`]'s reason.
#[inline(never)]
#[cold]
#[doc(hidden)]
pub fn limited_box(min_w: f32, max_w: f32, min_h: f32, max_h: f32, style: &Style, content: Size) -> Size {
    let limits = Constraints { min_w, max_w, min_h, max_h };
    let (width, height, l) = (style.width, style.height, style.limits);
    let c = narrowed(limits, &l);
    let w = match width {
        Length::Fixed(v) => v,
        Length::Shrink | Length::Flexible(_) => content.w,
        Length::FillPortion(_) if !limits.max_w.is_finite() => content.w,
        Length::FillPortion(_) => c.max_w,
    };
    let h = match height {
        Length::Fixed(v) => v,
        Length::Shrink | Length::Flexible(_) => content.h,
        Length::FillPortion(_) if !limits.max_h.is_finite() => content.h,
        Length::FillPortion(_) => c.max_h,
    };
    let Size { mut w, mut h } = c.clamp(Size { w, h });
    if let [rw @ 1..=255, rh @ 1..=255] = l.ratio() {
        let (rw, rh) = (rw as f32, rh as f32);
        let w_open = !axis_set(width, c.min_w, c.max_w, limits.max_w);
        let h_open = !axis_set(height, c.min_h, c.max_h, limits.max_h);
        // The derived axis through the ratio's two whole numbers, so 320
        // wide at 16 / 9 is 180 exactly; the other axis is recomputed only
        // when a limit cut the derived one.
        if h_open {
            let want = w * rh / rw;
            h = crate::num::clamp(want, c.min_h, c.max_h);
            if h != want {
                w = crate::num::clamp(h * rw / rh, c.min_w, c.max_w);
            }
        } else if w_open {
            let want = h * rw / rh;
            w = crate::num::clamp(want, c.min_w, c.max_w);
            if w != want {
                h = crate::num::clamp(w * rh / rw, c.min_h, c.max_h);
            }
        }
    }
    Size { w, h }
}

/// A child's box after its container stretches a cross-`Fill` child to
/// the extent it settled on — the step a derived row's or column's `place`
/// takes, for a visible child whose cross length is `Fill` (the caller
/// asks that first, so a build without `rich-style` emits what it did
/// before M63).
///
/// **The stretch honours the child's own [`Limits`]** (M63/T63.1): a
/// `max-width` `Fill` child of a column is stretched to its maximum, not to
/// the column, or `place` undoes what [`resolve_self`] clamped
/// (`crates/fulgurite/tests/size_limits.rs`). A child with an aspect ratio
/// is not stretched at all: its layout already decided that axis from what
/// it was offered, and the other from the ratio.
///
/// **And its margin** (M63/T63.2): `extent` is the container's, and a
/// child stretches to it less its own cross-axis margin.
#[inline(always)]
#[doc(hidden)]
pub fn stretch_cross(axis: Axis, cs: &Style, size: Size, extent: f32) -> Size {
    let extent = if HONOURS_MARGIN && !cs.margin.is_none() {
        less_side(extent, cs.margin, matches!(axis, Axis::Column))
    } else {
        extent
    };
    match axis {
        Axis::Row => {
            let h = if HONOURS_LIMITS && !cs.limits.is_none() { stretched(cs.limits, extent, false, size.h) } else { extent };
            Size { w: size.w, h }
        }
        Axis::Column => {
            let w = if HONOURS_LIMITS && !cs.limits.is_none() { stretched(cs.limits, extent, true, size.w) } else { extent };
            Size { w, h: size.h }
        }
    }
}

/// [`stretch_cross`]'s and [`stretch_stack`]'s answer for a child with
/// [`Limits`], out of line: `extent` clamped by the limits of the axis
/// (`horizontal` for the width), the minimum winning but never past the
/// extent; `current` for a child with a ratio.
#[inline(never)]
#[cold]
#[doc(hidden)]
pub fn stretched(l: Limits, extent: f32, horizontal: bool, current: f32) -> f32 {
    if l.ratio()[0] != 0 && l.ratio()[1] != 0 {
        return current;
    }
    let (min, max) = if horizontal { (l.min_w(), l.max_w()) } else { (l.min_h(), l.max_h()) };
    let hi = if max != 0 && (max as f32) < extent { max as f32 } else { extent };
    let lo = if (min as f32) < extent { min as f32 } else { extent };
    if lo > hi {
        lo
    } else {
        hi
    }
}

/// A visible stack child's box after its container stretches it to the
/// box it settled on, on each axis whose length is `Fill` — a stack's
/// [`stretch_cross`], on both axes because a stack has none. Honours the
/// child's [`Limits`] the same way, and its margin.
#[inline(always)]
#[doc(hidden)]
pub fn stretch_stack(cs: &Style, size: Size, inner_w: f32, inner_h: f32) -> Size {
    let (fw, fh) = (cs.width.is_fill(), cs.height.is_fill());
    // Less the child's margin (M63/T63.2): a stack insets each child.
    let (inner_w, inner_h) = if HONOURS_MARGIN && !cs.margin.is_none() {
        (less_side(inner_w, cs.margin, true), less_side(inner_h, cs.margin, false))
    } else {
        (inner_w, inner_h)
    };
    if HONOURS_LIMITS && !cs.limits.is_none() {
        return Size {
            w: if fw { stretched(cs.limits, inner_w, true, size.w) } else { size.w },
            h: if fh { stretched(cs.limits, inner_h, false, size.h) } else { size.h },
        };
    }
    Size { w: if fw { inner_w } else { size.w }, h: if fh { inner_h } else { size.h } }
}

/// Limits for a child of a `stack` container — M11/T11.6.
///
/// **A stack has no main axis**, which is why this cannot be
/// [`loose_child`] with an argument and why `Axis` gained no third
/// variant: every method on that enum presupposes that one of
/// width/height is the main one.
///
/// Every child is offered the container's whole inner box, because a
/// stack's children *share* its rect instead of dividing it. Nothing
/// else is needed for the two `Length` cases: [`resolve_self`] already
/// answers `FillPortion` with `limits.max_w`/`max_h`, so a `Fill` child
/// takes the box and a `Shrink` child measures its content.
///
/// `Align::Fill` is the one that also sets the *minimum*, so a child
/// stretches to the box rather than merely being allowed to — the same
/// meaning it has on a row's cross axis, applied to both axes here.
#[inline]
#[doc(hidden)]
pub fn stack_child(inner: Constraints, align: Align) -> Constraints {
    let (min_w, min_h) = if align == Align::Fill { (inner.max_w, inner.max_h) } else { (0.0, 0.0) };
    Constraints { min_w, max_w: inner.max_w, min_h, max_h: inner.max_h }
}

/// Whether an axis is the vertical one — for [`LayoutCx::fill_extent`].
#[inline]
#[doc(hidden)]
pub fn is_vertical(axis: Axis) -> bool {
    matches!(axis, Axis::Column)
}

/// Cross-axis offset for a child inside a container of `cross` extent.
#[inline]
#[doc(hidden)]
pub fn align_offset(align: Align, cross: f32, child_cross: f32) -> f32 {
    match align {
        Align::Start | Align::Fill => 0.0,
        Align::Center => ((cross - child_cross) / 2.0).max(0.0),
        Align::End => (cross - child_cross).max(0.0),
    }
}

/// Only the root of a subtree is stored by its parent; this records a
/// node's own laid-out box.
#[inline]
pub fn record(st: &mut [NodeState], i: usize, limits: Constraints, size: Size) -> Size {
    st[i].constraints = limits;
    st[i].size = size;
    size
}

/// [`record_painted`] of [`resolve_self`]'s box — the tail of a layout
/// whose box is its content resolved against the offer (M63/T63.1).
///
/// **The same answer, with the limits' call moved to the tail.** A leaf
/// such as `Fixed` ends in a tail call to `record_painted`; with the
/// limits' cold call inlined into the middle of it through `resolve_self`,
/// the function had to save four registers on entry to keep its arguments
/// across a call that never happens, which every node paid
/// (`docs/plan-style-capabilities.md` T63.1). Here both arms end in a call,
/// so the hot one saves nothing. The derive's containers and the widgets
/// whose layout ends in `record_painted(resolve_self(..))` use it.
#[inline(always)]
pub fn settle(st: &mut [NodeState], i: usize, limits: Constraints, content: Size, style: &Style) -> Size {
    if HONOURS_LIMITS && !style.limits.is_none() {
        return settle_limited(st, i, limits.min_w, limits.max_w, limits.min_h, limits.max_h, content, style);
    }
    record_painted(st, i, limits, resolve_self(limits, style, content), style)
}

#[inline(never)]
#[cold]
#[allow(clippy::too_many_arguments)]
fn settle_limited(st: &mut [NodeState], i: usize, min_w: f32, max_w: f32, min_h: f32, max_h: f32, content: Size, style: &Style) -> Size {
    let limits = Constraints { min_w, max_w, min_h, max_h };
    record_painted(st, i, limits, resolve_self(limits, style, content), style)
}

/// `record`, plus the resolved paint attributes.
///
/// Every widget that draws calls this instead, so `paint` — which has no
/// `&[Style]` — can read the cascade's answer out of the state array it
/// already has.
///
/// **Which fields it derives**: `fg`, `bg`, `border_color`, `radius`,
/// `focus_ring`, `border_width`, `font_size`, `font_weight`,
/// `line_height`, `text_look` (the alignment and decoration, where the build keeps them), `fill`, `shadow` (with its colour and offset), `pad`,
/// `disabled` and the fade in `paint_mix`'s bits 16–23 (where the build
/// applies an opacity, M63/T63.4), all from
/// `style`. `bg` is [`shaded`]'s answer, so it follows the node's
/// `pressed` and `hovered` bits and, while a transition runs, its
/// [`NodeState::paint_mix`] level (M86/T86.1). It reads `paint_mix`'s
/// low half and **never writes it**: the level belongs to the host's
/// transition table, and a layout that reset it would end a transition
/// early. Where the build honours an opacity ([`HONOURS_OPACITY`]) it
/// stamps the node's fade into bits 16–23 (M63/T63.4), keeping the rest.
/// **A colour a widget paints of its own, as node `s` shows it** — M97/T97.6
/// (R-k-close-9). [`record_painted`] fades the colours a node's state
/// carries to 40% of their alpha when it is disabled; a check mark, a
/// knob, a chart's series, a swatch, a stripe derived from `fg` at an alpha
/// of its own is not in that state, and was drawn live on a faded control.
/// Every such colour goes through here.
#[inline]
pub fn shown(s: &NodeState, c: crate::display::Color) -> crate::display::Color {
    if s.disabled {
        crate::display::Color(c.0, c.1, c.2, (c.3 as u16 * 2 / 5) as u8)
    } else {
        c
    }
}

/// **An arena's rows, faded as their disabled owner's** — M97/T97.6
/// (R-k-core-style-lss-1). The cascade carries `disabled` down the main
/// table (`style::cascade_nodes`), and a row is not on it: its style row is
/// its template's, shared by every row. So an owner whose own style is
/// disabled (`hatch::List`, `hatch::Dyn`, `repeat::Repeat`) calls this on
/// its rows' states after laying them out: every node not already faded
/// takes [`record_painted`]'s disabled colours from its template style
/// (`style[k % style.len()]`) and the flag. A row its layout skipped is
/// already faded, so this is idempotent. Cold: only a disabled owner calls it.
#[cold]
#[inline(never)]
pub fn fade_rows(states: &mut [NodeState], style: &[Style]) {
    if style.is_empty() {
        return;
    }
    let fade = |c: crate::display::Color| crate::display::Color(c.0, c.1, c.2, (c.3 as u16 * 2 / 5) as u8);
    for (k, s) in states.iter_mut().enumerate() {
        if s.disabled {
            continue;
        }
        let t = &style[k % style.len()];
        s.disabled = true;
        s.fg = fade(t.color);
        s.bg = fade(t.background);
        s.border_color = fade(t.border_color);
    }
}

pub fn record_painted(
    st: &mut [NodeState],
    i: usize,
    limits: Constraints,
    size: Size,
    style: &Style,
) -> Size {
    st[i].disabled = style.disabled;
    if style.disabled {
        // **Unavailable reads as faded** — M57/A16. Both colours at 40%
        // alpha, and no hover or press shade: nothing will happen.
        let fade = |c: crate::display::Color| crate::display::Color(c.0, c.1, c.2, (c.3 as u16 * 2 / 5) as u8);
        st[i].fg = fade(style.color);
        st[i].bg = fade(style.background);
        st[i].border_color = fade(style.border_color);
        st[i].radius = style.radius;
        st[i].focus_ring = style.focus_ring;
        st[i].border_width = style.border_width;
        st[i].font_size = style.font_size;
        st[i].font_weight = style.font_weight;
        st[i].line_height = style.line_height;
        if HONOURS_TEXT_ALIGN {
            st[i].text_look = style.text_flow.look();
        }
        // M82/T82.3: the index; `ops::fill` fades the stops it resolves.
        st[i].fill = style.background_fill;
        if HONOURS_OPACITY {
            stamp_fade(&mut st[i], style);
        }
        st[i].shadow = style.shadow;
        if HONOURS_SHADOW_LOOK && style.shadow > 0.0 {
            stamp_shadow_look(st, i, style);
        }
        st[i].pad = (style.padding.left, style.padding.top, style.padding.right, style.padding.bottom);
        return record(st, i, limits, size);
    }
    st[i].fg = style.color;
    // C6: the pointer affordance is resolved here, with the rest of the
    // paint attributes, so `paint` — which has no `&[Style]` — needs no
    // second array and no per-frame cascade. Pressed wins over hovered:
    // a control under a held pointer is pressed, not merely hovered.
    st[i].bg = shaded(style.background, &st[i], style);
    st[i].radius = style.radius;
    st[i].focus_ring = style.focus_ring;
    st[i].border_color = style.border_color;
    st[i].border_width = style.border_width;
    st[i].font_size = style.font_size;
    st[i].font_weight = style.font_weight;
    // M80/T80.2: the line pitch, for a `Label`'s `text_run`.
    st[i].line_height = style.line_height;
    // M63/T63.3: where a `Label`'s lines sit and (M64/T64.12) what line it
    // draws with them, one raw byte for its `text_run`, where the build
    // keeps them; a firmware stores none and copies nothing.
    if HONOURS_TEXT_ALIGN {
        st[i].text_look = style.text_flow.look();
    }
    // M82/T82.3: the fill table index, for `ops::fill` at paint.
    st[i].fill = style.background_fill;
    // M63/T63.4: the node's fade, for its parent's `paint_child`, where the
    // build applies one (the opt-in `opacity`); any other build stamps nothing.
    if HONOURS_OPACITY {
        stamp_fade(&mut st[i], style);
    }
    st[i].shadow = style.shadow;
    // M63/T63.6: the shadow's look, for `ops::shadow` at paint, where the
    // build honours it — and **only for a node that has a shadow**, which
    // `ops::shadow` is the only reader of. Copied for every node, the six
    // bytes cost `crossover` +2.2–2.6% of its instructions, past K63.2's 2%;
    // behind the spread, −0.2–0.4% (`docs/plan-style-capabilities.md`
    // T63.6). A widget that paints a shadow its style does not have stamps
    // the look itself ([`stamp_shadow_look`]).
    if HONOURS_SHADOW_LOOK && style.shadow > 0.0 {
        stamp_shadow_look(st, i, style);
    }
    st[i].pad = (style.padding.left, style.padding.top, style.padding.right, style.padding.bottom);
    record(st, i, limits, size)
}

/// [`fade_of`]'s byte, written: `style`'s fade into bits 16–23 of
/// `paint_mix`, the transition levels below it and the clip bit above it
/// (M64/T64.11) kept — M63/T63.4.
#[inline(always)]
fn stamp_fade(n: &mut NodeState, style: &Style) {
    n.paint_mix = (n.paint_mix & !0x00FF_0000) | ((style.opacity.fade() as u32) << 16);
}

/// **The fade alone, for a layout that does not call [`record_painted`]**
/// — M63/T63.4: an `Image`, a `Popup`, a `List`, a `Dyn` and a derived
/// enum resolve no paint state of their own and set their box directly, so
/// without this an opacity on them would be stored and never reach their
/// parent's [`paint_child`]. Nothing where the build honours no opacity.
#[inline(always)]
pub fn record_fade(st: &mut [NodeState], i: usize, style: &Style) {
    if HONOURS_OPACITY {
        stamp_fade(&mut st[i], style);
    }
}

/// How many steps each level in [`NodeState::paint_mix`] has — M86/T86.1.
///
/// Seven bits each for hover and press, so a level is `0..=127` and both
/// fit beside the active bit in a `u16`. 127 steps is finer than any
/// transition shows at 60 Hz: the longest, 2,550 ms, is 153 frames.
pub const MIX_LEVELS: u32 = 127;

/// [`NodeState::paint_mix`] for a hover level `h` and a press level `p`,
/// each out of [`MIX_LEVELS`] (larger values saturate) — M86/T86.1.
///
/// Sets bit 15, so even `encode_mix(0, 0)` is an active level (the rest
/// colour, drawn by the blend), distinct from the settled `0` that sends
/// [`shaded`] down the bit path. Bits 16–31 are never set: the fade is
/// stamped beside the levels by [`record_painted`] and the clip by
/// [`stamp_clip`] (M64/T64.11), so a host that writes a level keeps bits
/// 16–24 as it found them ([`NodeState::paint_mix`]).
pub const fn encode_mix(h: u32, p: u32) -> u32 {
    let h = if h > MIX_LEVELS { MIX_LEVELS } else { h };
    let p = if p > MIX_LEVELS { MIX_LEVELS } else { p };
    0x8000 | (h << 7) | p
}

/// `c` as the pointer affordance shows it on `n`: darkened by the style's
/// `pressed_dim` while pressed, else by `hover_dim` while hovered.
///
/// What [`record_painted`] does to `background`, public — M57/B11 —
/// for a widget whose visible body is another colour. A toggle that is
/// on is drawn in `color`, so it showed no hover and no press at all:
/// `record_painted` shades only the background, which an on toggle does
/// not paint.
///
/// **While a transition runs** (M86/T86.1, under the core `transitions`
/// feature) `n.paint_mix` has bit 15 set and carries a hover level `h`
/// and a press level `p` ([`encode_mix`]). Then the shade is blended in
/// `u8` integer arithmetic, rounding to nearest:
/// `base = lerp(c, dim(c, hover_dim), h)`, then
/// `lerp(base, dim(c, pressed_dim), p)` when `pressed_dim > 0`. At the
/// four endpoint pairs (each level 0 or [`MIX_LEVELS`]) that is the bit
/// path exactly, including "pressed with no `pressed_dim` shows the hover
/// shade" (`crates/fulgurite/tests/transition_shade.rs`). A
/// settled level (bit 15 clear, whatever the fade above it) takes the bit path unchanged, so a tree
/// that sets no `transition` draws today's frame.
///
/// **Without the feature the field is ignored** — "no transition", which
/// is the documented contract, not a degraded default: the firmware
/// never writes the level, so it does not link the blend
/// (`docs/results-transitions.md`, K86a). Nothing wraps `shaded`, so
/// this is not a provided method a wrapper could inherit wrongly.
pub fn shaded(c: crate::display::Color, n: &NodeState, style: &Style) -> crate::display::Color {
    #[cfg(feature = "transitions")]
    if n.paint_mix & 0x8000 != 0 {
        return blend(c, n.paint_mix, style);
    }
    if n.pressed && style.pressed_dim > 0.0 {
        dim(c, style.pressed_dim)
    } else if n.hovered && style.hover_dim > 0.0 {
        dim(c, style.hover_dim)
    } else {
        c
    }
}

/// [`shaded`]'s blend, for an active `mix` — M86/T86.1.
///
/// **Out of line and cold**, K86b's written response
/// (`docs/results-transitions.md` T86.1): inlined into `shaded`, which
/// every drawing node's layout calls, the blend cost the `appearance`
/// bench's `still` row about 9% on a tree where no level is ever set.
#[cfg(feature = "transitions")]
#[cold]
#[inline(never)]
fn blend(c: crate::display::Color, mix: u32, style: &Style) -> crate::display::Color {
    let h = (mix >> 7) & MIX_LEVELS;
    let p = mix & MIX_LEVELS;
    let base = lerp(c, dim(c, style.hover_dim), h);
    if style.pressed_dim > 0.0 {
        lerp(base, dim(c, style.pressed_dim), p)
    } else {
        base
    }
}

/// `a` toward `b` by `t / MIX_LEVELS`, per channel, rounded to nearest;
/// alpha from `b` (the dimmed colours keep `a`'s, so it is `a`'s).
///
/// `(a·(127 − t) + b·t + 63) / 127` is `a + (b − a)·t/127` rounded half
/// up, in unsigned integers: the sum is never negative, so the division
/// floors, and an exact half cannot occur because 127 is odd.
#[cfg(feature = "transitions")]
#[inline]
fn lerp(a: crate::display::Color, b: crate::display::Color, t: u32) -> crate::display::Color {
    let s = MIX_LEVELS - t;
    let ch = |x: u8, y: u8| ((x as u32 * s + y as u32 * t + 63) / MIX_LEVELS) as u8;
    crate::display::Color(ch(a.0, b.0), ch(a.1, b.1), ch(a.2, b.2), b.3)
}

/// `c` darkened by `f` (0.0–1.0), alpha untouched.
///
/// Multiplicative rather than a fixed subtraction so the affordance
/// scales with the colour: 12% off a near-black surface is a shade, 12%
/// off a bright accent is a shade, and neither clips.
#[inline]
fn dim(c: crate::display::Color, f: f32) -> crate::display::Color {
    // Nothing to darken — the common case, a control at rest. Kept from
    // M25/T25.5's pilot, where it was measured to matter; the output is
    // identical, since a factor of 1.0 truncates to the same byte.
    if f <= 0.0 {
        return c;
    }
    let k = 1.0 - crate::num::clamp(f, 0.0, 1.0);
    let ch = |v: u8| (v as f32 * k) as u8;
    crate::display::Color(ch(c.0), ch(c.1), ch(c.2), c.3)
}

// ---- leaves ----------------------------------------------------------------

/// A leaf's boilerplate: one node, no children, `node`/`node_mut` are
/// self, `place` writes a position, `hit` is a bounds test, and
/// `kind_name`/`defaults` forward to the type-level [`crate::Widget`]
/// halves so the two spellings of one fact cannot drift (M24/T24.0).
///
/// **Exported, since M23.** `Node` has four methods that every leaf
/// answers identically, and a widget crate outside this one had no way
/// to reach them — so the first out-of-core widget set would have
/// written the same twenty lines per widget, which is the shape that let
/// `Shadow` and `Image` hash as the same tag for a year. Every path
/// inside is `$crate::`-qualified so it resolves wherever it is called
/// from.
#[macro_export]
macro_rules! leaf_common {
    ($ty:ty, $flags:expr) => {
        $crate::leaf_common!($ty, $flags, hit);
    };
    // `nohit`: the leaf is never a click target, whatever its box says.
    ($ty:ty, $flags:expr, nohit) => {
        fn place(
            &mut self,
            at: $crate::Point,
            _style: &[$crate::Style],
            st: &mut [$crate::NodeState],
            i: usize,
        ) {
            st[i].pos = at;
        }
        fn hit(
            &self,
            _st: &[$crate::NodeState],
            _i: usize,
            _x: f32,
            _y: f32,
        ) -> Option<$crate::Hit> {
            None
        }
        fn kind_name(&self) -> &'static str {
            <$ty as $crate::widget::Widget>::KIND
        }
        fn defaults(&self) -> $crate::Style {
            <$ty as $crate::widget::Widget>::type_defaults()
        }
        fn node(&self, _i: usize) -> &dyn $crate::Node {
            self
        }
        fn node_mut(&mut self, _i: usize) -> &mut dyn $crate::Node {
            self
        }
        $crate::node_count!();
        // The audit's row walk, statically for a leaf (M102/T102.20).
        $crate::observe_items! {
            fn stats_walk(&self, _len: usize, f: &mut dyn FnMut(usize, usize, &$crate::desc::NodeStats)) {
                let mut s = $crate::desc::NodeStats::default();
                $crate::widget::Node::stats(self, &mut s);
                f(0, 1, &s);
            }
        }
        $crate::a11y_items! {
            fn observe_walk(
                &self,
                _table: &[$crate::desc::NodeDesc],
                st: &[$crate::NodeState],
                id_of: &dyn Fn(usize) -> u64,
                out: &mut $crate::observe::ObsVec<($crate::observe::NodeId, $crate::observe::AkNode)>,
            ) {
                // A leaf is one node; its `observe` is called statically,
                // so the leaf is never coerced to `&dyn Node` (M35/T35.1).
                $crate::observe::emit_node(
                    <$ty as $crate::widget::Widget>::SUB_TABLE,
                    st,
                    0,
                    id_of,
                    out,
                    |n, o| $crate::widget::Node::observe(self, st, 0, id_of(0), n, o),
                );
            }
        }
    };
    ($ty:ty, $flags:expr, hit) => {
        fn place(
            &mut self,
            at: $crate::Point,
            _style: &[$crate::Style],
            st: &mut [$crate::NodeState],
            i: usize,
        ) {
            st[i].pos = at;
        }
        fn hit(&self, st: &[$crate::NodeState], i: usize, x: f32, y: f32) -> Option<$crate::Hit> {
            if $crate::hit::contains(&st[i], x, y) {
                Some($crate::Hit {
                    node: i as u32,
                    inner: None,
                    local: $crate::Point { x: x - st[i].pos.x, y: y - st[i].pos.y },
                })
            } else {
                None
            }
        }
        fn kind_name(&self) -> &'static str {
            <$ty as $crate::widget::Widget>::KIND
        }
        fn defaults(&self) -> $crate::Style {
            <$ty as $crate::widget::Widget>::type_defaults()
        }
        fn node(&self, _i: usize) -> &dyn $crate::Node {
            self
        }
        fn node_mut(&mut self, _i: usize) -> &mut dyn $crate::Node {
            self
        }
        $crate::node_count!();
        // The audit's row walk, statically for a leaf (M102/T102.20).
        $crate::observe_items! {
            fn stats_walk(&self, _len: usize, f: &mut dyn FnMut(usize, usize, &$crate::desc::NodeStats)) {
                let mut s = $crate::desc::NodeStats::default();
                $crate::widget::Node::stats(self, &mut s);
                f(0, 1, &s);
            }
        }
        $crate::a11y_items! {
            fn observe_walk(
                &self,
                _table: &[$crate::desc::NodeDesc],
                st: &[$crate::NodeState],
                id_of: &dyn Fn(usize) -> u64,
                out: &mut $crate::observe::ObsVec<($crate::observe::NodeId, $crate::observe::AkNode)>,
            ) {
                // A leaf is one node; its `observe` is called statically,
                // so the leaf is never coerced to `&dyn Node` (M35/T35.1).
                $crate::observe::emit_node(
                    <$ty as $crate::widget::Widget>::SUB_TABLE,
                    st,
                    0,
                    id_of,
                    out,
                    |n, o| $crate::widget::Node::observe(self, st, 0, id_of(0), n, o),
                );
            }
        }
    };
}

/// [`Node::node_count`](crate::widget::Node::node_count) for a
/// hand-written impl — M48/T48.7. One line inside `impl Node for X`, where
/// `X: Widget`: it answers `X::NODE_COUNT` and names no child, so it
/// cannot forward wrongly.
///
/// **The method is required in every build** (M92/T92.23, R-g-feat-4), so
/// this expands in every build. Until then both existed only under the
/// core's `observe`: a hand-written impl that left the line out compiled,
/// and stopped compiling the day any crate in its graph turned the agent
/// on. `fixtures/widget-ext` omits it on purpose and
/// `scripts/check_feature_seam.sh` reads E0046 both ways.
#[macro_export]
macro_rules! node_count {
    () => {
        fn node_count(&self) -> usize {
            <Self as $crate::widget::Widget>::NODE_COUNT
        }
    };
}

/// **Items that exist only when `fulgurite` is built with `observe`** —
/// M35/T35.1, public since M92/T92.23 (R-g-feat-9, R-g-api-7).
///
/// [`Node::probe`](crate::widget::Node::probe) and
/// [`Node::stats`](crate::widget::Node::stats) are on the trait only under
/// the core's `observe`, so an override of either has to be compiled in
/// exactly when the core's feature is on. A `cfg(feature = "observe")` in
/// another crate tests THAT crate's features, which is a second switch
/// someone has to keep equal to this one in every manifest above it.
/// Wrapping the override in this macro decides it where the feature lives:
///
/// ```
/// # struct Probe;
/// # impl Probe {
/// fulgurite::observe_items! {
///     fn only_with_the_agent(&self) -> bool { true }
/// }
/// # }
/// # #[allow(dead_code)] fn used(_: Probe) {}
/// ```
///
/// It takes items or statements and expands to them, or to nothing. A
/// widget crate written this way needs no `observe` feature of its own;
/// `fixtures/widget-ext` is one, and `fulgurite-widgets` is written this
/// way throughout.
#[cfg(feature = "observe")]
#[macro_export]
macro_rules! observe_items {
    ($($t:tt)*) => { $($t)* };
}

/// See the `observe` build of this macro.
#[cfg(not(feature = "observe"))]
#[macro_export]
macro_rules! observe_items {
    ($($t:tt)*) => {};
}

/// **Items that exist only when `fulgurite` is built with `a11y`** —
/// M54/T54.1, public since M92/T92.23 (R-g-feat-9, R-g-api-7).
///
/// [`Node::observe`](crate::widget::Node::observe) and
/// [`Node::observe_walk`](crate::widget::Node::observe_walk) are on the
/// trait only under the core's `a11y` (which `observe` implies), and the
/// `fulgurite::observe` module with them. A widget outside this crate
/// writes its accessibility entry inside this macro, and it is compiled
/// in exactly the graphs where a screen reader or the agent can ask:
///
/// ```
/// # struct W;
/// # impl W {
/// fulgurite::a11y_items! {
///     fn only_when_something_can_read_it(&self) -> &'static str { "spoken" }
/// }
/// # }
/// # #[allow(dead_code)] fn used(_: W) {}
/// ```
///
/// Name `Vec` inside it as `fulgurite::observe::ObsVec`, and accesskit as
/// `fulgurite::observe::accesskit`: the crate the macro is written in may
/// be `no_std` and need not depend on either. Before M92 the macro was
/// hidden, a widget crate gated on a feature of its own, and the
/// showcase's sidebar and status chip gated on the wrong one: its default
/// screen-reader build announced neither (R-g-api-7).
#[cfg(feature = "a11y")]
#[macro_export]
macro_rules! a11y_items {
    ($($t:tt)*) => { $($t)* };
}

/// See the `a11y` build of this macro.
#[cfg(not(feature = "a11y"))]
#[macro_export]
macro_rules! a11y_items {
    ($($t:tt)*) => {};
}
