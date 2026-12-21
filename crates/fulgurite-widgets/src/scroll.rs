//! A scroll region — plan M8, Cluster A of
//! `docs/text-and-scrolling-decisions.md`.
//!
//! One node plus its content's subtree, both on the table: the content
//! is a fixed shape, so there is nothing to virtualize and no arena.
//! What makes it a scroller is that the content is measured against the
//! viewport but *allowed to exceed it*, placed at an offset, and clipped
//! back to the viewport when painted and when hit.
//!
//! # A5 — what constraints the content gets, and why there is no NaN
//!
//! The content gets **the viewport's own constraints, unchanged**. That
//! is A5's decision ("`Fill` inside a scroller means the viewport, never
//! the content") and it is also what avoids the hazard A5 was raised
//! about. The tempting implementation is to loosen the main axis to
//! infinity so the content can exceed the viewport; then a `FillPortion`
//! child inside computes `used += ∞`, `free = (∞ − ∞).max(0.0)` =
//! **NaN**, and NaN sizes land in `NodeState`, make every `contains`
//! false, hash by bit pattern into the journal and slip past the audit's
//! `EPS` comparisons.
//!
//! No infinity is needed. `resolve_self` gives a `Shrink` node its
//! *content* size and does not clamp it to `max`, so content already
//! exceeds a finite viewport by construction. `tests/scroll_view.rs`
//! pins both halves: content taller than the viewport, and not one
//! non-finite number anywhere in the state array.
//!
//! # A6 — who clamps the offset
//!
//! `layout` does, after measuring, because that is the first moment the
//! content's extent is known — the same reasoning B5 uses to put
//! caret-into-view in `layout`. A wheel handler writes `scroll` freely;
//! an offset past the end is corrected on the next frame rather than
//! rejected at the setter, which no setter could do correctly anyway.
//!
//! # A7 — a `Repeat` inside a `ScrollView`
//!
//! Forbidden, and **reported rather than refused**. `Repeat` derives its
//! window from the constraint it is given; a scroller hands its content
//! an unbounded main axis, so the repeater's window becomes "all of it"
//! and a million-row list materializes every row. A `Repeat` *is* a
//! scroller; nesting them asks one of them to be wrong.
//!
//! `ui.lint` reports it as `W1008`, naming both nodes. The first
//! implementation also had `layout` assert against it in debug, and that
//! was wrong twice over: it turned a slow frame into a crash, and — the
//! part that settled it — it made the release-path lint impossible to
//! test, because the assert fired before any frame the lint could
//! examine. A check that prevents its own verification is not a check.
//! `crates/fulgurite-agent/tests/lint.rs` covers it now.

use fulgurite::desc::{NodeDesc, NodeState, NO_PARENT};
use fulgurite::display::Painter;
use fulgurite::hit::Hit;
use fulgurite::ops::{Axis, inner_limits, rect_of, resolve_self};
use fulgurite::style::{Length, Seed, Style};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, LayoutCx, Point, Size};

/// **The keys a scroller takes from a control inside it** — M44/T44.10,
/// named once by M97/T97.1 (R-k-widgets-other-3). [`ScrollView`] scrolls
/// by these when they bubble to it; a modal [`Modal`](crate::Modal),
/// [`Sheet`](crate::Sheet) or [`Drawer`](crate::Drawer) swallows them
/// when they bubble out of its panel, so a page behind an open dialog
/// does not turn. One list, so a key a scroller learns is one the veil
/// stops.
pub const PAGE_KEYS: [fulgurite::event::Key; 4] = {
    use fulgurite::event::Key;
    [Key::PageUp, Key::PageDown, Key::Home, Key::End]
};

/// A clipped, offset window onto a taller (or wider) content subtree.
pub struct ScrollView<W: Widget> {
    pub content: W,
    /// Offset along [`ScrollView::axis`], in px. Clamped in `layout`
    /// (A6); a handler may write anything.
    pub scroll: f32,
    /// Which way it scrolls. Vertical is the default and the common
    /// case; the cross axis is not scrolled, it is fitted.
    pub axis: Axis,
    /// How far the content exceeded the viewport at the last layout.
    ///
    /// Kept because `on_event` has no state array and must still know
    /// whether it is at an end — which is what decides chaining. Not
    /// `pub`: it is a cache of the last frame, and a caller that sets it
    /// is lying to the chaining rule.
    measured_overflow: f32,
    /// The scrollbar's track colour; a tint of the text colour when `None`
    /// — M25/T25.10.
    pub track: Option<fulgurite::display::Color>,
    /// The scrollbar's thumb colour; the text colour when `None` —
    /// M25/T25.10.
    pub thumb: Option<fulgurite::display::Color>,
    /// **Thickness of the scrollbar**, in logical px: 8 by default. A
    /// field since M92/T92.56 (R-g-mob-11): on a touch screen the bar is
    /// the only pointer affordance a scroller draws, and a finger wants a
    /// wider one than a mouse.
    pub bar: f32,
    /// The viewport's size at the last layout, for `on_event`, which has
    /// no state array: the bar's geometry and a page's length both come
    /// from it (M44/T44.10).
    box_size: Size,
    /// Where along the thumb a bar drag took hold, while one is in
    /// progress (M44/T44.10).
    grab: Option<f32>,
    /// The viewport this scroller last published as its content's `Fill`
    /// span — M91, R-core-pass-4.
    ///
    /// `Fill` inside divides the span, not the content's limits, and a
    /// derived container's relayout boundary keys on the limits alone. A
    /// scroller offered a loose height hands its content the same limits
    /// whatever its viewport, so a clean content subtree kept the old
    /// viewport's Fill shares. When the span changes, the content is laid
    /// out under [`fulgurite::invalidate::Changed::ALL`]. Kept here, on
    /// the one widget that publishes a span, rather than as a skip key on
    /// every `NodeState`, which would grow it past its 96 B
    /// (`docs/plan-review-fixes-26ff183.md` T91.19, K91a).
    published: Size,
    /// The padding `layout` last resolved, for `on_event`: a reveal
    /// (M95/T95.8) shows its rect inside the padding, where the content
    /// sits at a scroll of zero.
    pad: fulgurite::Edges,
    /// The offset `place` last put the content at. The state array a
    /// reveal's rect comes from was placed at this offset, so a wheel or a
    /// key that scrolled since, in the same pump, is taken out of it.
    placed: f32,
}

impl<W: Widget + Default> Default for ScrollView<W> {
    fn default() -> Self {
        ScrollView::new(W::default())
    }
}

impl<W: Widget> ScrollView<W> {
    pub fn new(content: W) -> Self {
        ScrollView {
            content,
            scroll: 0.0,
            axis: Axis::Column,
            measured_overflow: 0.0,
            track: None,
            thumb: None,
            bar: 8.0,
            box_size: Size { w: 0.0, h: 0.0 },
            grab: None,
            // No viewport is negative, so the first layout publishes.
            published: Size { w: -1.0, h: -1.0 },
            pad: fulgurite::Edges::all(0.0),
            placed: 0.0,
        }
    }

    /// A horizontal scroller. A sideways pan or a tilt wheel scrolls it
    /// (`Event::Scroll`'s `dx`), and so does a plain wheel.
    ///
    /// **Inside a vertical scroller, give it a height.** A scroller fills
    /// its parent on both axes, and a vertical page hands its content no
    /// height to fill: `Fill` there takes what the page's viewport has
    /// left, which is nothing once the page overflows. A strip left on
    /// its default is then laid out 0 px tall with its content squeezed
    /// to nothing, and `ui.lint` reports each leaf in it as `W1001`
    /// (M92/T92.99, R-g-close-32; `crates/fulgurite-agent/tests/lint.rs`).
    /// A `height: Fixed(..)` rule on the strip is the whole fix.
    pub fn horizontal(content: W) -> Self {
        ScrollView { axis: Axis::Row, ..ScrollView::new(content) }
    }

    /// Shortest a thumb may get, so a very long list still has one a
    /// person can see and grab.
    pub const MIN_THUMB: f32 = 24.0;

    /// Track and thumb rects, or `None` when there is nothing to scroll.
    ///
    /// A scroller with no overflow paints **no bar at all** rather than
    /// a full-length one: a bar that is always present says "this
    /// scrolls" about something that does not.
    fn bar_rects(&self, s: &NodeState) -> Option<([f32; 4], [f32; 4])> {
        // Spelled positively rather than as `!(over > 0.0)`: NaN must
        // land in the "no bar" arm, and `is_finite` says so where a
        // negated comparison only implies it — the same rule
        // `visible_range` already follows two methods down.
        let over = self.measured_overflow;
        if !over.is_finite() || over <= 0.0 {
            return None;
        }
        let r = rect_of(s);
        let (vw, vh) = (r[2] - r[0], r[3] - r[1]);
        // The thumb is as long a fraction of the track as the viewport
        // is of the content -- the conventional proportion, and the one
        // that makes the bar readable as "how much of this am I seeing".
        let pos = fulgurite::num::clamp(self.scroll / over, 0.0, 1.0);
        Some(match self.axis {
            Axis::Column => {
                let frac = fulgurite::num::clamp(vh / (vh + over), 0.0, 1.0);
                let thumb_h = fulgurite::num::clamp(vh * frac, Self::MIN_THUMB.min(vh), vh);
                let y = r[1] + (vh - thumb_h) * pos;
                ([r[2] - self.bar, r[1], r[2], r[3]], [r[2] - self.bar, y, r[2], y + thumb_h])
            }
            Axis::Row => {
                let frac = fulgurite::num::clamp(vw / (vw + over), 0.0, 1.0);
                let thumb_w = fulgurite::num::clamp(vw * frac, Self::MIN_THUMB.min(vw), vw);
                let x = r[0] + (vw - thumb_w) * pos;
                ([r[0], r[3] - self.bar, r[2], r[3]], [x, r[3] - self.bar, x + thumb_w, r[3]])
            }
        })
    }

    /// Content index, relative to this node.
    const AT: usize = 1;

    /// The bar's track and thumb in this node's own coordinates, from
    /// the last layout — what `on_event` measures a drag against.
    fn local_bar(&self) -> Option<([f32; 4], [f32; 4])> {
        let s = NodeState { size: self.box_size, ..NodeState::default() };
        self.bar_rects(&s)
    }

    /// Scroll to put the thumb's leading edge at `edge` along the track
    /// (local px) — the arithmetic `bar_rects` does, inverted.
    fn scroll_to_thumb(&mut self, edge: f32) -> bool {
        let Some((track, thumb)) = self.local_bar() else { return false };
        let (t0, t1, len) = match self.axis {
            Axis::Column => (track[1], track[3], thumb[3] - thumb[1]),
            Axis::Row => (track[0], track[2], thumb[2] - thumb[0]),
        };
        let room = (t1 - t0 - len).max(0.0);
        let frac = if room > 0.0 { fulgurite::num::clamp((edge - t0) / room, 0.0, 1.0) } else { 0.0 };
        let want = frac * self.measured_overflow;
        let moved = want != self.scroll;
        self.scroll = want;
        moved
    }

    /// Scroll by `by` px, clamped; whether it moved.
    fn scroll_by(&mut self, by: f32) -> bool {
        let want = fulgurite::num::clamp(self.scroll + by, 0.0, self.measured_overflow);
        let moved = want != self.scroll;
        self.scroll = want;
        moved
    }

    /// How far the content exceeds the viewport, from the last layout —
    /// the range `scroll` is clamped to, so `scroll = overflow(..)` is
    /// the end and `scroll >= overflow(..)` is "at the end".
    ///
    /// **The viewport is the box inside the padding.** This answers with
    /// the figure layout clamped against, which it keeps. Until M91
    /// (R-l-43) it was recomputed from the state array as content minus
    /// the scroller's *outer* box, which is short by the padding on the
    /// main axis; a state array has no padding in it, which is why the
    /// two arguments are no longer read. They stay so that a caller
    /// holding last frame's states keeps compiling.
    pub fn overflow(&self, st: &[NodeState], i: usize) -> f32 {
        let _ = (st, i);
        self.measured_overflow
    }
}

impl<W: Widget> Widget for ScrollView<W> {
    const NODE_COUNT: usize = 1 + W::NODE_COUNT;
    const DEPTH: usize = 1 + W::DEPTH;
    const STACK: usize = ::fulgurite::desc::WRAPPER_STACK_BYTES + W::STACK;
    /// **Not rigid** — M104/T104.1 (GitHub #9). A scroller's size comes
    /// from its parent by default (`Fill` on both axes), but a sheet may
    /// make an axis `Shrink` or `Flexible`, and then it sizes to its
    /// content up to its offer. A type cannot know its instance's style,
    /// so it cannot promise a size independent of its content. Only the
    /// agent's structural count reads the flag (`NodeDesc::RIGID`).
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] = ScrollTable::<W>::SLICE;

    const KIND: &'static str = "scrollview";
    /// Every spliced child's, so a row template's names reach
    /// `include_lss!` through this widget (M91/T91.42).
    const ARENA_NAMES: fulgurite::widget::ArenaNames =
        fulgurite::widget::ArenaNames::union(&[<W as Widget>::ARENA_NAMES]);

    const SEEDS: &'static [Seed] = ScrollTable::<W>::SEED_SLICE;

    /// Fills its parent on both axes. A `Shrink` axis sizes to its
    /// content, clamped to its offer, and scrolls past that (M104/T104.1).
    fn type_defaults() -> Style {
        Style { width: Length::FILL, height: Length::FILL, ..Style::default() }
    }
}

/// The merged table for one `ScrollView<W>`, built at compile time —
/// the same technique [`fulgurite::hatch::EitherTable`] uses, and for the
/// same reason: `SUB_TABLE` is a slice, so its length is a value.
pub struct ScrollTable<W>(core::marker::PhantomData<W>);

/// The tables as this wrapper builds them, padded; [`fulgurite::widget::Fitted`]
/// is what it publishes (M92/T92.91).
impl<W: Widget> fulgurite::widget::Padded for ScrollTable<W> {
    const NODES: &'static [NodeDesc] = Self::ARRAY.split_at(1 + W::NODE_COUNT).0;
    const SEEDS: &'static [Seed] = Self::SEED_ARRAY.split_at(1 + W::NODE_COUNT).0;
}

impl<W: Widget> ScrollTable<W> {
    const ARRAY: [NodeDesc; MAX_SCROLL_NODES] = {
        assert!(W::NODE_COUNT < MAX_SCROLL_NODES, "ScrollView content exceeds MAX_SCROLL_NODES");
        let mut t = [NodeDesc::EMPTY; MAX_SCROLL_NODES];
        t[0] = NodeDesc::new(1, NO_PARENT, 0, 1, NodeDesc::CONTAINER);
        fulgurite::widget::splice_child(&mut t, 1, W::SUB_TABLE, 0);
        t
    };
    pub const SLICE: &'static [NodeDesc] = fulgurite::widget::Fitted::<Self>::NODES;

    /// The seed counterpart of [`Self::ARRAY`], spliced the same way.
    const SEED_ARRAY: [Seed; MAX_SCROLL_NODES] = {
        let mut s = [Seed::WIDGET; MAX_SCROLL_NODES];
        s[0] = Seed::new(<ScrollView<W> as Widget>::KIND, <ScrollView<W> as Widget>::type_defaults, fulgurite::style::Fields::of(&[
                fulgurite::style::Fields::WIDTH,
                fulgurite::style::Fields::HEIGHT,
                fulgurite::style::Fields::PADDING,
                fulgurite::style::Fields::CURSOR,
                fulgurite::style::Fields::VISIBLE,
                fulgurite::style::Fields::BACKGROUND,
                fulgurite::style::Fields::BORDER,
                fulgurite::style::Fields::BACKGROUND_FILL,
                fulgurite::style::Fields::RADIUS,
                fulgurite::style::Fields::PRESSED_DIM,
                fulgurite::style::Fields::HOVER_DIM,
                fulgurite::style::Fields::TRANSITION,
            ]));
        fulgurite::widget::splice_seeds(&mut s, 1, W::SEEDS);
        s
    };
    pub const SEED_SLICE: &'static [Seed] = fulgurite::widget::Fitted::<Self>::SEEDS;
}

/// Upper bound on `1 + W::NODE_COUNT` for one [`ScrollView`]: the length
/// of the array its tables are built in at compile time. The tables it
/// publishes are [`fulgurite::widget::Fitted`], sized to their entries,
/// so the bound costs no bytes (M92/T92.91). It was 256 until
/// M104/T104.5 (GitHub #4), with the seven other wrappers' bounds and
/// [`fulgurite::widget::MAX_FITTED_NODES`]; what raising it cost a build
/// is in `docs/plan-issues-m104.md`, T104.5.
pub const MAX_SCROLL_NODES: usize = 1024;

impl<W: Widget> Node for ScrollView<W> {
    fulgurite::node_count!();
    /// Its content is clipped to the viewport: a row below the fold is
    /// scrolled out, not misplaced (M55/T55.6, `W1002`).
    fn clips_children(&self) -> bool {
        true
    }

    /// How far the content is scrolled — M57/B40 (`Node::scroll_offset`).
    fn scroll_offset(&self) -> Option<f32> {
        Some(self.scroll)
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
        let me = style[i];
        if !me.visible {
            return fulgurite::ops::hide_subtree(st, i, limits, Self::NODE_COUNT);
        }
        // Inside its own `Fixed` size, not across the offer (M57/B26:
        // the same defect M56 found in the derive, in a hand-written
        // wrapper; `tests/wrapper_contract.rs`).
        let inner = inner_limits(fulgurite::ops::within_own_size(limits, &me), me.padding);

        // The span a `Fill` inside divides, resolved before the content,
        // which needs it. An axis sized by the parent (`Fixed`, or `Fill`
        // under a bounded offer) does not depend on the content and this
        // is its box. An axis sized by the content (`Shrink`, `Flexible`)
        // is given the most it could be, the offer, and is resolved again
        // below from what the content measured (M104/T104.1, GitHub #9:
        // it was resolved here alone, against a zero content, so a shrink
        // scroller was 0 px tall over 90 px of content).
        let most = Size {
            w: if limits.max_w.is_finite() { limits.max_w } else { 0.0 },
            h: if limits.max_h.is_finite() { limits.max_h } else { 0.0 },
        };
        let span = resolve_self(limits, &me, most);
        let viewport = Size {
            w: (span.w - me.padding.horizontal()).max(0.0),
            h: (span.h - me.padding.vertical()).max(0.0),
        };

        // A5. The main axis is unbounded so `Shrink` content can exceed
        // the viewport — `resolve_self` clamps every node to the limits
        // it is given, so a finite maximum would simply squeeze the
        // content and there would be nothing to scroll. `Fill` inside
        // resolves against the viewport instead, published through the
        // context; no infinity reaches a `Size`.
        let loosened = match self.axis {
            Axis::Column => Constraints { max_h: f32::INFINITY, ..inner },
            Axis::Row => Constraints { max_w: f32::INFINITY, ..inner },
        };
        // A new span re-divides every Fill inside, and nothing in the
        // content's limits says so (R-core-pass-4): lay it out whole.
        let spanned = viewport != self.published;
        self.published = viewport;
        let content = cx.with_fill_span(viewport, |cx| {
            if spanned {
                let kept = core::mem::replace(&mut cx.changed, fulgurite::invalidate::Changed::ALL);
                let size = self.content.layout(cx, loosened, style, st, i + Self::AT);
                cx.changed = kept;
                size
            } else {
                self.content.layout(cx, loosened, style, st, i + Self::AT)
            }
        });

        // **Its own box, from the content**: an axis sized by the parent
        // resolves as it did above, and one sized by the content takes it,
        // padded, clamped to the offer — so a shrink scroller is as tall
        // as what it holds until that passes what it was offered, and
        // scrolls from there.
        let size = resolve_self(
            limits,
            &me,
            Size { w: content.w + me.padding.horizontal(), h: content.h + me.padding.vertical() },
        );
        let viewport = Size {
            w: (size.w - me.padding.horizontal()).max(0.0),
            h: (size.h - me.padding.vertical()).max(0.0),
        };
        self.box_size = size;
        self.pad = me.padding;

        // A6: clamp here, because this is the first moment the content's
        // extent is known.
        let over = (self.axis.main(content) - self.axis.main(viewport)).max(0.0);
        self.measured_overflow = over;
        self.scroll =
            if self.scroll.is_finite() { fulgurite::num::clamp(self.scroll, 0.0, over) } else { 0.0 };

        fulgurite::ops::record_painted(st, i, limits, size, &me)
    }

    fn place(&mut self, at: Point, style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = at;
        self.placed = self.scroll;
        let pad = style[i].padding;
        let origin = Point { x: at.x + pad.left, y: at.y + pad.top };
        let shifted = match self.axis {
            Axis::Column => Point { x: origin.x, y: origin.y - self.scroll },
            Axis::Row => Point { x: origin.x - self.scroll, y: origin.y },
        };
        self.content.place(shifted, style, st, i + Self::AT);
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let r = rect_of(&st[i]);
        fulgurite::ops::fill(st, i, out);
        out.rounded_rect(r, st[i].bg, st[i].radius);
        fulgurite::ops::border(st, i, out);
        // The scoped containment invariant: content may extend past the
        // viewport by construction, and the clip is what stops it
        // (`docs/text-and-scrolling-decisions.md` A1). A renderer that
        // ignores the clip would draw rows no click can reach.
        out.push_clip(r);
        fulgurite::ops::paint_child(&self.content, st, i + Self::AT, out);
        out.pop_clip();

        // The scrollbar, *outside* the clip: it belongs to the viewport,
        // not to the content, so clipping it would be right by accident
        // rather than by construction (M14/T14.7).
        if let Some((track, thumb)) = self.bar_rects(&st[i]) {
            out.rect(track, self.track.unwrap_or_else(|| crate::input::selection_tint(st[i].fg)));
            out.rect(thumb, self.thumb.unwrap_or(st[i].fg));
        }
    }

    /// **The bar takes a press** (M100/T100.4, R-o-widgets-other-2): the
    /// drag `on_event` starts there, from a node that is not focusable.
    /// A split's grab margin over this bar yields it (`hit::claims_press`).
    fn takes_press(&self, local: Point) -> bool {
        self.local_bar()
            .is_some_and(|(t, _)| local.x >= t[0] && local.x < t[2] && local.y >= t[1] && local.y < t[3])
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<Hit> {
        // Outside the viewport is outside the scroller, whatever the
        // content's own geometry says — the half of A1 that keeps paint
        // and hit agreeing.
        if !fulgurite::hit::contains(&st[i], x, y) {
            return None;
        }
        // **The bar is this node's, before any content under it**
        // (M44/T44.10): it is drawn over the content's edge, and a press
        // there is a drag of the bar, not a click on a row beneath it.
        if let Some((track, _)) = self.bar_rects(&st[i]) {
            if x >= track[0] && x < track[2] && y >= track[1] && y < track[3] {
                return Some(Hit {
                    node: i as u32,
                    inner: None,
                    local: Point { x: x - st[i].pos.x, y: y - st[i].pos.y },
                });
            }
        }
        self.content.hit(st, i + Self::AT, x, y).or(Some(Hit {
            node: i as u32,
            inner: None,
            local: Point { x: x - st[i].pos.x, y: y - st[i].pos.y },
        }))
    }

    /// Consume a wheel event, or decline it so a parent scroller gets
    /// it (C3, and C4's chaining).
    ///
    /// Declining at the end of travel is the whole of scroll chaining:
    /// an inner list scrolled to its bottom hands the rest of the
    /// gesture to the page, which is what every platform does and what
    /// people notice immediately when it is missing. `dispatch` walks
    /// the chain and stops at the first `true`, so nothing else is
    /// needed for it.
    ///
    /// Uses the overflow `layout` measured, not the state array: an
    /// event handler has no `&[NodeState]`, and the last frame's extent
    /// is the right answer anyway — it is the frame the user is looking
    /// at while they turn the wheel.
    fn on_event(&mut self, ev: &fulgurite::event::Event, cx: &fulgurite::event::EventCtx) -> bool {
        use fulgurite::event::{Event, Key};
        let main = |p: Point, axis: Axis| match axis {
            Axis::Column => p.y,
            Axis::Row => p.x,
        };
        match *ev {
            Event::Scroll { dx, dy, .. } => {
                // Wheel-up scrolls content down: the offset moves against
                // the delta. At an end, or with nothing to scroll, this
                // declines, and the parent gets the rest of the gesture.
                //
                // **Along its own axis** (M92/T92.93). A vertical scroller
                // reads `dy` and nothing else, so a sideways pan passes
                // through it to a horizontal one outside. A horizontal
                // scroller reads `dx` when the gesture has one, and `dy`
                // when it has not: a plain wheel over a strip still
                // scrolls it, as it did when the event had only `dy`.
                let along = match self.axis {
                    Axis::Column => dy,
                    Axis::Row if !dx.is_zero() => dx.px(),
                    Axis::Row => dy,
                };
                self.scroll_by(-along)
            }
            // **A drag on the bar** (M44/T44.10). The press takes the
            // thumb where it landed — or, on the track beside it, centres
            // the thumb there first — and consumes, so the pass captures
            // and every move until the release reaches this node.
            Event::PointerDown { .. } => {
                let Some((track, thumb)) = self.local_bar() else { return false };
                let (x, y) = (cx.local.x, cx.local.y);
                if !(x >= track[0] && x < track[2] && y >= track[1] && y < track[3]) {
                    return false;
                }
                let at = main(cx.local, self.axis);
                let (lo, hi) = match self.axis {
                    Axis::Column => (thumb[1], thumb[3]),
                    Axis::Row => (thumb[0], thumb[2]),
                };
                let grab = if at >= lo && at < hi { at - lo } else { (hi - lo) / 2.0 };
                self.grab = Some(grab);
                self.scroll_to_thumb(at - grab);
                true
            }
            Event::PointerMove { .. } => match self.grab {
                Some(grab) => {
                    self.scroll_to_thumb(main(cx.local, self.axis) - grab);
                    true
                }
                None => false,
            },
            Event::PointerUp { .. } | Event::PointerCancel { .. } => self.grab.take().is_some(),
            // **The keyboard scrolls** (M44/T44.10): PageUp and PageDown by
            // most of a viewport, Home and End to the ends. A scroller is
            // not focusable, so these arrive from a focused control inside
            // it, bubbling — and a scroller at its end declines, so an
            // outer one gets the key, as with the wheel.
            Event::Key { key, down: true } if PAGE_KEYS.contains(&key) => {
                let page = 0.9 * main(Point { x: self.box_size.w, y: self.box_size.h }, self.axis);
                match key {
                    Key::PageDown => self.scroll_by(page),
                    Key::PageUp => self.scroll_by(-page),
                    Key::Home => self.scroll_by(-self.scroll),
                    Key::End => self.scroll_by(self.measured_overflow - self.scroll),
                    _ => false,
                }
            }
            // **The reveal request** (M95/T95.8, `docs/reveal-decision.md`):
            // the least scroll along this scroller's axis that shows the
            // rect inside the padding, consumed only when it moved, so a
            // rect already in view leaves the walk to the scrollers
            // outside. A bar drag in progress is the user's, and wins.
            Event::Reveal { w, h } if self.grab.is_none() => {
                // Where the rect is now: the state array was placed at
                // `placed`, and anything that scrolled since moved it.
                let since = self.scroll - self.placed;
                let (lo, len, v0, v1) = match self.axis {
                    Axis::Column => (cx.local.y - since, h, self.pad.top, self.box_size.h - self.pad.bottom),
                    Axis::Row => (cx.local.x - since, w, self.pad.left, self.box_size.w - self.pad.right),
                };
                self.scroll_by(fulgurite::ops::reveal_by(lo, lo + len, v0, v1))
            }
            // **A reader's scroll request** (M92/T92.96, R-g-close-35): a
            // page along this scroller's own axis, as PageDown and PageUp
            // move it; the other axis's request is declined, so an outer
            // scroller on that axis gets it.
            Event::Action { action: fulgurite::Action::ScrollPage { dx, dy }, .. } => {
                let page = 0.9 * main(Point { x: self.box_size.w, y: self.box_size.h }, self.axis);
                let pages = match self.axis {
                    Axis::Column => dy,
                    Axis::Row => dx,
                };
                pages != 0 && self.scroll_by(f32::from(pages) * page)
            }
            _ => false,
        }
    }

    fn node(&self, i: usize) -> &dyn Node {
        if i == 0 {
            self
        } else {
            self.content.node(i - Self::AT)
        }
    }

    fn node_mut(&mut self, i: usize) -> &mut dyn Node {
        if i == 0 {
            self
        } else {
            self.content.node_mut(i - Self::AT)
        }
    }

    fulgurite::a11y_items! {
    /// A scroll view — M54/T54.3; it reported `GenericContainer`.
    ///
    /// **It says it clips, where it is, and how to move it** (M92/T92.96,
    /// R-g-close-35). Until then it published its role and nothing else:
    /// content scrolled out of view sat in the tree at bounds outside the
    /// viewport, unhidden, and could not be scrolled to. Now it publishes
    /// `clips_children` (so the walk hides what lies outside it,
    /// `fulgurite::observe`), its offset and range along its axis, and
    /// the scroll actions that would move it: down (or right) unless at
    /// the end, up (or left) unless at the start.
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        use fulgurite::observe::accesskit::{Action as Ak, Role};
        node.set_role(Role::ScrollView);
        node.set_clips_children();
        let over = if self.measured_overflow.is_finite() { self.measured_overflow.max(0.0) } else { 0.0 };
        let (at, max) = (f64::from(self.scroll.clamp(0.0, over)), f64::from(over));
        let (back, forward) = match self.axis {
            Axis::Column => {
                node.set_scroll_y(at);
                node.set_scroll_y_min(0.0);
                node.set_scroll_y_max(max);
                (Ak::ScrollUp, Ak::ScrollDown)
            }
            Axis::Row => {
                node.set_scroll_x(at);
                node.set_scroll_x_min(0.0);
                node.set_scroll_x_max(max);
                (Ak::ScrollLeft, Ak::ScrollRight)
            }
        };
        if at > 0.0 {
            node.add_action(back);
        }
        if at < max {
            node.add_action(forward);
        }
    }
    }
}

impl<W, S> fulgurite::event::Handlers<S> for ScrollView<W>
where
    W: Widget + fulgurite::event::Handlers<S>,
{
    fn handler(&self, sel: fulgurite::event::NodeSel) -> Option<fn(&mut S, &fulgurite::event::EventCtx)> {
        if sel.i == 0 {
            return None;
        }
        self.content.handler(fulgurite::event::NodeSel { i: sel.i - 1, inner: sel.inner })
    }
}
