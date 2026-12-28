//! Content that floats above the tree — `docs/plan-capabilities.md`
//! T15.0/T15.1.
//!
//! `Popup<W>` is the widget half of the overlay phase. It is
//! **out of flow**: it measures its content but reports **zero size**
//! for itself, so opening one does not move its siblings — which is the
//! whole point of a dropdown, a tooltip or a menu. Nor does it take a gap
//! in a spaced row or column (`Node::in_flow`, M104/T104.0).
//!
//! # What it costs when closed
//!
//! A closed popup lays out nothing, paints nothing and hits nothing. Its
//! content's nodes stay in the table (the topology is a `const`), and
//! `layout` zeroes them exactly as a hidden subtree is zeroed.
//!
//! # What happens with no overlay sink
//!
//! [`fulgurite::Painter::defer`] returns `false` and the content paints
//! **inline** — clipped by its ancestors and possibly under its later
//! siblings, which is what it would have looked like before overlays
//! existed. Degraded, not broken, and that is deliberate: a host that
//! has not opted into an overlay sink still gets a working application.

use fulgurite::cx::LayoutCx;
use fulgurite::desc::{Constraints, NodeDesc, NodeState, Point, Size, NO_PARENT};
use fulgurite::display::Painter;
use fulgurite::hit::Hit;
use fulgurite::style::{Seed, Style};
use fulgurite::widget::{Node, Widget};

// ANCHOR: anchor
/// Where a popup puts itself relative to its anchor.
///
/// The anchor is the popup's **parent**, whose rect is already resolved
/// by the time `place` runs — which is what lets positioning be the
/// widget's job rather than the layout model's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Anchor {
    /// Below the parent, left edges aligned — a dropdown.
    #[default]
    Below,
    /// Above the parent, left edges aligned.
    Above,
    /// Over the parent, top-left aligned — a modal's backdrop child.
    Over,
    /// The window's bottom centre, 24 px up — a toast (M57/B34). Where
    /// the parent is does not matter; with no known window it falls back
    /// to `Below`.
    WindowBottom,
    /// **At a window point**, top-left there, in logical px — M90/T90.4: a
    /// context menu opens where it was asked for (`Event::ContextRequest`'s
    /// point), not against its parent. Where the parent is does not
    /// matter. Kept on the window by the same clamp as every other anchor,
    /// so near the right or bottom edge it moves in rather than running
    /// off. Integer pixels keep this enum's `Eq` (a context menu needs no
    /// sub-pixel placement); no in-tree code compares an `Anchor` with
    /// `==`.
    At { x: i32, y: i32 },
}
// ANCHOR_END: anchor

// ANCHOR: popup
/// A subtree painted in the overlay phase.
pub struct Popup<W: Widget> {
    pub content: W,
    /// Whether it is showing. A closed popup costs a `bool` test.
    pub open: bool,
    pub anchor: Anchor,
    /// A **passive** popup is dismissed by a press outside it without
    /// consuming that press — a tooltip, which must not take the click
    /// from the control it explains. `false` (consuming) by default,
    /// which is what a menu wants (M33/T33.3). Nor does a passive popup
    /// take focus when it opens, unless it is also `modal`
    /// (`fulgurite::pass::overlay_takes_focus`, M95/T95.2): a toast with
    /// an Undo button leaves the keyboard on the field being typed into.
    pub passive: bool,
    /// A **modal** popup traps Tab inside itself — a dialog. `false` by
    /// default, which is what a menu and a tooltip want: Tab dismisses a
    /// menu and passes a tooltip by (M44/T44.9). `Popup` is the general
    /// overlay primitive, so it cannot answer for every use; a `Veil` is
    /// always modal.
    pub modal: bool,
    /// **The group of openers it belongs to** — M104/T104.18 (GitHub
    /// #22). `0` (the default) is none. Give the popups of a menu bar, a
    /// row of dropdowns or a sidebar of panels one group, and keep each
    /// beside its opener under a parent of their own (a `Select`'s trigger
    /// and menu are): a press on another member's opener then closes this
    /// one *and* opens that one, where it only closed this one. A press on
    /// this popup's own opener still only closes it, and a press anywhere
    /// else is consumed as before (`fulgurite::widget::Node::dismissal_group`).
    /// Two members under **one** parent are ambiguous (the tree does not
    /// say which control opens which), so a press there is consumed.
    /// A popup whose parent is the tree's root has the whole window as its
    /// opener, so grouping it changes nothing.
    pub group: u8,
    /// **Made to fit on its anchor's side** — M104/T104.16 (GitHub #20).
    /// `false` (the default) lays the content out against the whole
    /// window's height, and content taller than the room below its anchor
    /// is moved up over the anchor by the clamp that keeps it on the
    /// window. `true` limits the content's height to the room on its
    /// side: below the anchor for `Below` and `At`, above it (less
    /// `above_by`) for `Above`; `Over` and `WindowBottom` ignore it. So a
    /// `height: fill` panel under a top bar reaches the window's bottom
    /// and no further, and a list near the bottom edge scrolls instead of
    /// covering what opened it (and, fitting, never needs to flip).
    ///
    /// The room is measured from where the popup was **last placed**, the
    /// one position layout can know (`place` runs after it and records the
    /// position whether open or closed). An anchor that moves without a
    /// new layout of the popup is fitted to its old place until the next
    /// one, and the window clamp still holds meanwhile.
    pub fit: bool,
    /// The content's measured size, kept from `layout` so `place` can
    /// position it. The same reason `ScrollView` keeps its overflow:
    /// `place` does not re-measure.
    measured: Size,
    /// How far above its anchor point the popup goes when it has to flip
    /// — the height of whatever it hangs from, plus any gap — M57/A18.
    ///
    /// A `Below` popup is placed *at* its anchor, which its owner puts at
    /// the bottom of its trigger; flipping above has to clear the trigger
    /// too, and only the owner knows how tall it is. `0` (the default)
    /// flips to end at the anchor point itself.
    pub above_by: f32,
    /// The window, as the last layout saw it (`LayoutCx::viewport`).
    viewport: Size,
    /// Its top-left corner (`LayoutCx::viewport_at`): off the origin by an
    /// inset (M92/T92.53).
    viewport_at: Point,
}
// ANCHOR_END: popup

impl<W: Widget + Default> Default for Popup<W> {
    fn default() -> Self {
        Popup {
            content: W::default(),
            open: false,
            anchor: Anchor::default(),
            passive: false,
            modal: false,
            group: 0,
            fit: false,
            measured: Size::default(),
            above_by: 0.0,
            viewport: Size { w: f32::INFINITY, h: f32::INFINITY },
            viewport_at: Point { x: 0.0, y: 0.0 },
        }
    }
}

impl<W: Widget> Popup<W> {
    /// Content index, relative to this node.
    const AT: usize = 1;

    /// The content's size as the last layout measured it — so an owner can
    /// place the popup against it, as `Tooltip` centres its tip (M57/B35).
    pub fn measured(&self) -> Size {
        self.measured
    }

    /// The height the content may take, the popup last placed at `at`: the
    /// window's, or with [`fit`](Self::fit) the room on its anchor's side
    /// (M104/T104.16), never below zero.
    fn room(&self, at: Point, view_at: Point, view: Size) -> f32 {
        if !self.fit || !view.h.is_finite() {
            return view.h;
        }
        let (y0, y1) = (view_at.y, view_at.y + view.h);
        let room = match self.anchor {
            Anchor::Below => y1 - at.y,
            Anchor::At { y, .. } => y1 - y as f32,
            Anchor::Above => at.y - self.above_by - y0,
            Anchor::Over | Anchor::WindowBottom => view.h,
        };
        room.clamp(0.0, view.h)
    }

    pub fn new(content: W) -> Self {
        Popup {
            content,
            open: false,
            anchor: Anchor::default(),
            passive: false,
            modal: false,
            group: 0,
            fit: false,
            measured: Size::default(),
            above_by: 0.0,
            viewport: Size { w: f32::INFINITY, h: f32::INFINITY },
            viewport_at: Point { x: 0.0, y: 0.0 },
        }
    }
}

// stack series: the sweep builds every tree by `Default`, which is closed, and a closed popup lays out nothing below it (M98/T98.24's probe read 0); priced as a wrapper.
impl<W: Widget> Widget for Popup<W> {
    const NODE_COUNT: usize = 1 + W::NODE_COUNT;
    const DEPTH: usize = 1 + W::DEPTH;
    const STACK: usize = ::fulgurite::desc::WRAPPER_STACK_BYTES + W::STACK;
    /// Zero-sized in flow, so its parent never asks it to stretch.
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [NodeDesc] = PopupTable::<W>::SLICE;

    const KIND: &'static str = "popup";
    /// Every spliced child's, so a row template's names reach
    /// `include_lss!` through this widget (M91/T91.42).
    const ARENA_NAMES: fulgurite::widget::ArenaNames =
        fulgurite::widget::ArenaNames::union(&[<W as Widget>::ARENA_NAMES]);

    const SEEDS: &'static [Seed] = PopupTable::<W>::SEED_SLICE;
}

/// The merged table for one `Popup<W>`, built at compile time — the
/// same technique [`crate::scroll::ScrollTable`] uses, and for the same
/// reason: `SUB_TABLE` is a slice, so its length is a value.
pub struct PopupTable<W>(core::marker::PhantomData<W>);

/// The tables as this wrapper builds them, padded; [`fulgurite::widget::Fitted`]
/// is what it publishes (M92/T92.91).
impl<W: Widget> fulgurite::widget::Padded for PopupTable<W> {
    const NODES: &'static [NodeDesc] = Self::ARRAY.split_at(1 + W::NODE_COUNT).0;
    const SEEDS: &'static [Seed] = Self::SEED_ARRAY.split_at(1 + W::NODE_COUNT).0;
}

impl<W: Widget> PopupTable<W> {
    const ARRAY: [NodeDesc; MAX_POPUP_NODES] = {
        assert!(W::NODE_COUNT < MAX_POPUP_NODES, "Popup content exceeds MAX_POPUP_NODES");
        let mut t = [NodeDesc::EMPTY; MAX_POPUP_NODES];
        // `DEFERS`: `paint` asks for the overlay phase (M85/T85.6).
        t[0] = NodeDesc::new(1, NO_PARENT, 0, 1, NodeDesc::CONTAINER | NodeDesc::DEFERS);
        fulgurite::widget::splice_child(&mut t, 1, W::SUB_TABLE, 0);
        t
    };
    pub const SLICE: &'static [NodeDesc] = fulgurite::widget::Fitted::<Self>::NODES;

    /// The seed counterpart of [`Self::ARRAY`], spliced the same way.
    const SEED_ARRAY: [Seed; MAX_POPUP_NODES] = {
        let mut s = [Seed::WIDGET; MAX_POPUP_NODES];
        s[0] = Seed::new(<Popup<W> as Widget>::KIND, <Popup<W> as Widget>::type_defaults, fulgurite::style::Fields::of(&[fulgurite::style::Fields::VISIBLE]));
        fulgurite::widget::splice_seeds(&mut s, 1, W::SEEDS);
        s
    };
    pub const SEED_SLICE: &'static [Seed] = fulgurite::widget::Fitted::<Self>::SEEDS;
}

/// Upper bound on `1 + W::NODE_COUNT` for one [`Popup`].
pub const MAX_POPUP_NODES: usize = 1024;

impl<W: Widget> Node for Popup<W> {
    fulgurite::node_count!();
    fn defaults(&self) -> Style {
        <Self as Widget>::type_defaults()
    }

    fn kind_name(&self) -> &'static str {
        "popup"
    }

    fn layout(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        if !self.open || !style[i].visible {
            // Closed is exactly a hidden subtree: zero size, zero area,
            // no hit, no paint — the machinery `Style::visible` already
            // has, reused rather than re-implemented.
            self.measured = Size::default();
            return fulgurite::ops::hide_subtree(st, i, limits, Self::NODE_COUNT);
        }

        // Measured **loosely**, not against the parent's remaining
        // space: a popup is out of flow, so the space its siblings left
        // is not the space it has. It gets the whole viewport's width as
        // an upper bound and its natural height.
        //
        // **At most the window's height** (M57/A18): content taller than
        // the screen is given the screen, and a list inside scrolls
        // rather than running off the bottom.
        //
        // **And the window's width, not the parent's** (M57/A18): a tip
        // on a 30 px button was given 30 px and wrapped into a column 174
        // px tall. Out of flow means the parent's width is not its limit.
        self.viewport = cx.viewport;
        self.viewport_at = cx.viewport_at;
        let max_w = if cx.viewport.w.is_finite() { cx.viewport.w } else { limits.max_w };
        let loose = Constraints { min_w: 0.0, max_w, min_h: 0.0, max_h: self.room(st[i].pos, cx.viewport_at, cx.viewport) };
        self.measured = self.content.layout(cx, loose, style, st, i + Self::AT);

        // Zero in flow. The parent lays its siblings out as if this were
        // not here, which is what "out of flow" means and what stops a
        // dropdown from pushing the rest of a form down the screen.
        st[i].size = Size::default();
        st[i].constraints = limits;
        // Its opacity, for its parent's `ops::paint_child` (M63/T63.4), and
        // with it the overlay phase's: the deferral carries it.
        fulgurite::ops::record_fade(st, i, &style[i]);
        Size::default()
    }

    fn place(&mut self, at: Point, style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = at;
        if !self.open {
            return;
        }
        // Relative to the anchor — this node's own position, which its
        // parent has just assigned from the flow it is not part of.
        let above = at.y - self.above_by - self.measured.h;
        let mut to = match self.anchor {
            Anchor::Below => Point { x: at.x, y: at.y },
            Anchor::Above => Point { x: at.x, y: above },
            Anchor::Over => at,
            Anchor::WindowBottom if self.viewport.w.is_finite() && self.viewport.h.is_finite() => Point {
                x: self.viewport_at.x + (self.viewport.w - self.measured.w) / 2.0,
                y: self.viewport_at.y + self.viewport.h - self.measured.h - 24.0,
            },
            Anchor::WindowBottom => at,
            Anchor::At { x, y } => Point { x: x as f32, y: y as f32 },
        };
        // **Kept on the window** — M57/A18. `Below` flips above its
        // trigger when it would cross the bottom edge and there is more
        // room above; then both axes are clamped inside. Before this a
        // tooltip by the right edge ran off it and a list near the bottom
        // ran off the screen (`docs/widget-audit.md`, Tooltip).
        // **The usable part of it** (M92/T92.53): `[x0, x1) x [y0, y1)`,
        // which an inset moves off the origin, so a menu is not drawn
        // under a status bar or a soft keyboard.
        let (x0, y0) = (self.viewport_at.x, self.viewport_at.y);
        let (x1, y1) = (x0 + self.viewport.w, y0 + self.viewport.h);
        if y1.is_finite() && matches!(self.anchor, Anchor::Below) && to.y + self.measured.h > y1 {
            let room_below = y1 - at.y;
            let room_above = at.y - self.above_by - y0;
            if room_above > room_below {
                to.y = above;
            }
        }
        if x1.is_finite() {
            to.x = to.x.min(x1 - self.measured.w).max(x0);
        }
        if y1.is_finite() {
            to.y = to.y.min(y1 - self.measured.h).max(y0);
        }
        self.content.place(to, style, st, i + Self::AT);
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        if !self.open {
            return;
        }
        // Phase 1 records it and returns; phase 2 (or a painter with no
        // overlay sink) is told `false` and paints here.
        if out.defer(i as u32, 0) {
            return;
        }
        fulgurite::ops::paint_child(&self.content, st, i + Self::AT, out);
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<Hit> {
        if !self.open {
            return None;
        }
        // The popup itself has no area — it is zero-sized in flow — so
        // only its content can be hit. Not `contains(&st[i], ..)` first,
        // which would reject every point.
        self.content.hit(st, i + Self::AT, x, y)
    }

    fn dismiss(&mut self) -> bool {
        core::mem::replace(&mut self.open, false)
    }

    /// Out of flow: zero-sized itself, its content placed at the anchor
    /// (M55; `W1003` exempts it).
    fn floats_children(&self) -> bool {
        true
    }

    /// **Never in its parent's flow**, open or closed — M104/T104.0: its box
    /// is zero either way, so a spaced row kept a gap for it.
    fn in_flow(&self) -> bool {
        false
    }

    /// Closed is on purpose, not a squeeze — see `Node::content_absent`.
    fn content_absent(&self) -> bool {
        !self.open
    }

    fn dismissal_consumes_press(&self) -> bool {
        !self.passive
    }

    fn dismissal_group(&self) -> u8 {
        self.group
    }

    fn is_modal(&self) -> bool {
        self.modal
    }

    /// **A window-anchored popup has no outside** — M57/B34. It hangs
    /// from nothing, so a press elsewhere is not a press "outside" it:
    /// the showcase's Save button dismissed the toast it had just asked
    /// for, in the same press. Escape still closes it, when it is the
    /// only overlay open: a **passive** window-anchored popup (a toast)
    /// is skipped by Escape while anything else is (M104/T104.2,
    /// `pass::escape_target`).
    fn dismissed_by_outside_press(&self) -> bool {
        !matches!(self.anchor, Anchor::WindowBottom)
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
}

impl<W: Widget + fulgurite::event::Handlers<S>, S> fulgurite::event::Handlers<S> for Popup<W> {
    fn handler(&self, sel: fulgurite::event::NodeSel) -> Option<fn(&mut S, &fulgurite::event::EventCtx)> {
        if sel.i == 0 {
            return None;
        }
        self.content.handler(fulgurite::event::NodeSel { i: sel.i - Self::AT, ..sel })
    }
}
