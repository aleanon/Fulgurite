//! **A container written outside the framework** — M92/T92.94
//! (R-g-trait-9).
//!
//! [`Framed`] holds one child, insets it, and draws a border around it.
//! It is the widget the book's "Writing your own widget" chapter builds
//! second, and it is written from documented items only:
//! `scripts/check_extender_surface.sh` refuses any name in this crate
//! that the core marks `#[doc(hidden)]`. Before the kit was documented
//! this file named four of them, and its tables were thirty lines of
//! const arithmetic that `fulgurite::wrapper_tables!` writes now.

// ANCHOR: imports
use fulgurite::cx::LayoutCx;
use fulgurite::desc::{Constraints, NodeDesc, NodeState, Point, Size};
use fulgurite::display::Painter;
use fulgurite::event::{EventCtx, Handlers, NodeSel};
use fulgurite::ops::{hide_subtree, rect_of, record_painted, resolve_self, within_own_size};
use fulgurite::style::{plain_style, Fields, Seed, Style};
use fulgurite::widget::{ArenaNames, Node, Widget};
// ANCHOR_END: imports

// ANCHOR: type
/// One child, inset by `inset` px on every side, inside a border.
#[derive(Default)]
pub struct Framed<W> {
    pub content: W,
    /// The gap between the border and the child, px.
    pub inset: f32,
}
// ANCHOR_END: type

// ANCHOR: tables
fulgurite::wrapper_tables! {
    /// `Framed`'s node table and seed table: its own entry, then its
    /// content's.
    pub struct FramedTable<W>;
    max = 64;
    flags = NodeDesc::CONTAINER;
    // The frame reads its size, whether it is shown, and its border.
    seed = Seed::new(
        "framed",
        plain_style,
        Fields::of(&[Fields::WIDTH, Fields::HEIGHT, Fields::VISIBLE, Fields::BORDER]),
    );
}

impl<W: Widget> Widget for Framed<W> {
    const NODE_COUNT: usize = 1 + W::NODE_COUNT;
    const DEPTH: usize = 1 + W::DEPTH;
    const STACK: usize = ::fulgurite::desc::WRAPPER_STACK_BYTES + W::STACK;
    // As rigid as what it holds: a `Shrink` frame is its content plus the gap.
    const IS_RIGID: bool = W::IS_RIGID;
    const SUB_TABLE: &'static [NodeDesc] = FramedTable::<W>::NODES;
    const KIND: &'static str = "framed";
    const SEEDS: &'static [Seed] = FramedTable::<W>::SEEDS;
    // Every child's, so a row template's names beneath a frame still
    // reach `include_lss!`. No default: `NONE` would drop them in silence.
    const ARENA_NAMES: ArenaNames = ArenaNames::union(&[W::ARENA_NAMES]);
}
// ANCHOR_END: tables

// ANCHOR: node
impl<W: Widget> Node for Framed<W> {
    fulgurite::node_count!();

    // The type-level answers, which `leaf_common!` writes for a leaf. The
    // provided ones say "widget" and `Style::default()`, and the agent
    // tells a node that stands in for its parent from one of its own by
    // address AND kind, so a frame at its child's address must not report
    // a kind the child could share.
    fn kind_name(&self) -> &'static str {
        <Self as Widget>::KIND
    }

    fn defaults(&self) -> Style {
        <Self as Widget>::type_defaults()
    }

    fn layout(&mut self, cx: &mut LayoutCx, limits: Constraints, style: &[Style], st: &mut [NodeState], i: usize) -> Size {
        let me = style[i];
        // Hidden: zero the whole subtree, or the child paints at last
        // frame's box.
        if !me.visible {
            return hide_subtree(st, i, limits, Self::NODE_COUNT);
        }
        // What the frame offers is inside its OWN size, not its offer: a
        // `Fixed(100)` frame offered 400 px gives its child 100 less the gap.
        let own = within_own_size(limits, &me);
        let gap = 2.0 * self.inset;
        // Loose: the maximum is inherited, the minimum is not, so the
        // child may shrink to its content.
        let inner = Constraints { min_w: 0.0, max_w: (own.max_w - gap).max(0.0), min_h: 0.0, max_h: (own.max_h - gap).max(0.0) };
        // The child's index is this node's plus one: the table's order.
        let c = self.content.layout(cx, inner, style, st, i + 1);
        let size = resolve_self(limits, &me, Size { w: c.w + gap, h: c.h + gap });
        // Stamps what `paint` will read, which gets no `&[Style]`.
        record_painted(st, i, limits, size, &me)
    }

    fn place(&mut self, at: Point, style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = at;
        self.content.place(Point { x: at.x + self.inset, y: at.y + self.inset }, style, st, i + 1);
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        if st[i].size.w <= 0.0 || st[i].size.h <= 0.0 {
            return;
        }
        out.stroked_rect(rect_of(&st[i]), st[i].border_color, st[i].radius, st[i].border_width as f32);
        fulgurite::ops::paint_child(&self.content, st, i + 1, out);
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<fulgurite::Hit> {
        if !fulgurite::hit::contains(&st[i], x, y) {
            return None;
        }
        // Transparent: what the child does not take is not the frame's.
        self.content.hit(st, i + 1, x, y)
    }

    // Index 0 is the frame; everything after is the child's, shifted.
    fn node(&self, k: usize) -> &dyn Node {
        if k == 0 {
            self
        } else {
            self.content.node(k - 1)
        }
    }

    fn node_mut(&mut self, k: usize) -> &mut dyn Node {
        if k == 0 {
            self
        } else {
            self.content.node_mut(k - 1)
        }
    }
}
// ANCHOR_END: node

// ANCHOR: handlers
/// A frame has no handler of its own; its content owns every one. The
/// derive asks this of every field, so a container without it cannot be
/// placed in a tree that has an application.
impl<S, W: Widget + Handlers<S>> Handlers<S> for Framed<W> {
    fn handler(&self, sel: NodeSel) -> Option<fn(&mut S, &EventCtx)> {
        if sel.i == 0 {
            return None;
        }
        self.content.handler(NodeSel { i: sel.i - 1, inner: sel.inner })
    }
}
// ANCHOR_END: handlers
