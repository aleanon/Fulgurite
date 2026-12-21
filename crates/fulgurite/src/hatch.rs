//! The §6 dynamism escape hatches — plan M4.
//!
//! All four were marked **DECIDED** in the handoff and none existed;
//! only `Repeat` had been built. Every non-trivial UI needs conditional
//! subtrees, so this is load-bearing rather than nice to have.
//!
//! They share one mechanism: **visibility**. `Option` and `Either` both
//! reduce to "these table entries exist but this subtree is inactive
//! this frame". Inactive subtrees take zero size and are skipped by
//! paint and hit testing; they keep their state, which §6 correctly
//! calls a *win* — toggling is free and the hidden branch remembers
//! where it was.

// `alloc`, not the std prelude: this crate is `no_std` when the
// `std` feature is off (M13/T13.1), and absent entirely without the
// `alloc` feature (T13.4).
#[cfg(feature = "alloc")]
use alloc::boxed::Box;
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

use crate::cx::LayoutCx;
use crate::desc::{Constraints, NodeDesc, NodeState, Point, Size, NO_PARENT};
use crate::display::Painter;
use crate::hit::Hit;
use crate::style::{Seed, Style};
use crate::widget::{Node, Widget};

/// Lay out a subtree as absent: zero size, no descent.
#[inline]
fn hide(st: &mut [NodeState], i: usize, limits: Constraints, count: usize) -> Size {
    for s in st.iter_mut().skip(i).take(count) {
        s.size = Size::default();
        s.constraints = limits;
    }
    Size::default()
}

/// `Option<W>` — present or not, without changing `NODE_COUNT`.
///
/// The table always has `W`'s entries, so node indices, agent ids and
/// provenance are stable across a toggle. That is the property a
/// key-based reconciler has to work for.
impl<W: Widget + Default> Widget for Option<W> {
    const NODE_COUNT: usize = W::NODE_COUNT;
    const DEPTH: usize = W::DEPTH;
    /// Its own term over `W`'s (M100/T100.18): an `Option` adds no node
    /// and no depth, but its layout and paint are a frame of their own.
    const STACK: usize = crate::desc::OPTION_STACK_BYTES + W::STACK;
    const IS_RIGID: bool = W::IS_RIGID;
    const SUB_TABLE: &'static [NodeDesc] = W::SUB_TABLE;

    /// **The inner kind, present or not.** An `Option` adds no node of
    /// its own — `NODE_COUNT` and `SUB_TABLE` are `W`'s — so there is no
    /// node for an `"option"` kind to name. `kind_name` used to answer
    /// `"option"` while `None`, which made a `Kind` rule match a hidden
    /// subtree and stop matching when it was filled: state-dependent,
    /// which [`crate::style::Seed`] forbids for exactly this reason.
    const KIND: &'static str = W::KIND;
    const ARENA_NAMES: crate::widget::ArenaNames = W::ARENA_NAMES;

    fn type_defaults() -> Style {
        W::type_defaults()
    }

    const SEEDS: &'static [Seed] = W::SEEDS;
}

impl<W: Widget + Default> Node for Option<W> {
    crate::node_count!();
    fn kind_name(&self) -> &'static str {
        <Self as Widget>::KIND
    }

    /// The *inner kind's* defaults, whether or not there is a value.
    ///
    /// `defaults()` feeds the cascade, which runs when a stylesheet is
    /// set — not per frame — so a state-dependent answer is snapshotted
    /// once and never revisited. This returned `Style::default()` while
    /// `None`, so an `Option` empty at construction had its slot styled
    /// `Shrink` permanently: setting it to `Some(Spacer)` later laid the
    /// spacer out at 0x0 instead of filling, with nothing to say why.
    /// Absence is expressed by `layout` hiding the subtree, which is a
    /// per-frame decision and the right home for one.
    /// `docs/plan-review-fixes.md` F3.2.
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
        match self {
            Some(w) => w.layout(cx, limits, style, st, i),
            None => hide(st, i, limits, W::NODE_COUNT),
        }
    }

    fn place(&mut self, at: Point, style: &[Style], st: &mut [NodeState], i: usize) {
        if let Some(w) = self {
            w.place(at, style, st, i);
        } else {
            for s in st.iter_mut().skip(i).take(W::NODE_COUNT) {
                s.pos = at;
            }
        }
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        if let Some(w) = self {
            w.paint(st, i, out);
        }
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<Hit> {
        self.as_ref().and_then(|w| w.hit(st, i, x, y))
    }

    /// **Forwarded**: an `Option` shares its index with what it holds, so
    /// it is in its parent's flow exactly when it holds something that is
    /// (M104/T104.0). `None` takes no gap and no portion (GitHub #7, #10),
    /// and `Some(closed modal)` none either.
    fn in_flow(&self) -> bool {
        self.as_ref().is_some_and(|w| w.in_flow())
    }

    fn node(&self, i: usize) -> &dyn Node {
        match self {
            Some(w) => w.node(i),
            None => self,
        }
    }

    fn node_mut(&mut self, i: usize) -> &mut dyn Node {
        match self {
            Some(w) => w.node_mut(i),
            None => self,
        }
    }

    #[cfg(feature = "a11y")]
    fn observe(
        &self,
        st: &[NodeState],
        i: usize,
        id: u64,
        node: &mut accesskit::Node,
        extra: &mut Vec<(accesskit::NodeId, accesskit::Node)>,
    ) {
        match self {
            Some(w) => w.observe(st, i, id, node, extra),
            // An absent branch is announced as hidden rather than
            // silently reported with zero bounds, so an agent can tell
            // "not shown" from "shown but broken".
            None => node.set_hidden(),
        }
    }
}

impl<W, S> crate::event::Handlers<S> for Option<W>
where
    W: Widget + crate::event::Handlers<S>,
{
    fn handler(&self, sel: crate::event::NodeSel) -> Option<fn(&mut S, &crate::event::EventCtx)> {
        self.as_ref().and_then(|w| w.handler(sel))
    }
}

/// `Either<A, B>` — one of two subtrees, **both resident**.
///
/// A struct rather than a Rust `enum`, deliberately: §6 wants the hidden
/// branch to keep its state, so toggling a tab strip does not lose a
/// scroll position. An enum would drop it.
///
/// **Both branches are on the table** — `NODE_COUNT = 1 + A + B`, as §6
/// specified. M4/T4.2 shipped one table node with off-table arenas
/// instead, on the stated ground that a merged table "needs
/// `generic_const_exprs`". It does not: `[NodeDesc; A::N + B::N]` *as a
/// type* would, but `SUB_TABLE` is a slice, so the length is a value.
/// [`EitherTable`] builds `[NodeDesc; MAX_EITHER_NODES]` in const-eval,
/// and [`Fitted`](crate::widget::Fitted) re-homes the used prefix in an
/// array close to its length; exceeding the bound is a compile error.
/// Re-decided 2026-09-04 (`docs/either-reopened.md`, Option A; "Fitted
/// tables" for the second half, M92/T92.91).
///
/// What the merged table buys, and the old shape could not:
/// - branch internals get **tree-absolute** indices, so an agent
///   selector, a lint finding and a `#[widget_id]` inside a branch all
///   address them the way they address anything else;
/// - a stylesheet reaches each branch node's own style slot, rather than
///   both branches sharing one;
/// - **no heap at all**: the old shape held four `Vec`s per `Either`
///   (two state arenas, two style arenas).
///
/// What it costs: its entries. Until M92/T92.91 it was
/// `MAX_EITHER_NODES × size_of::<NodeDesc>()` of rodata wherever a pass
/// read an `Either`'s own table, whatever the branches' real size
/// (`docs/either-reopened.md` measured ~3 KB at 64 nodes); the padded
/// array is a compile-time value now.
///
/// The hidden branch is hidden the way an empty [`Option`] is: `layout`
/// zeroes its subtree every frame, so it holds no stale geometry for
/// `paint`, `hit`, the journal or the audit to read.
pub struct Either<A: Widget, B: Widget> {
    pub a: A,
    pub b: B,
    showing: Side,
}

/// Upper bound on `1 + A::NODE_COUNT + B::NODE_COUNT` for one
/// [`Either`].
///
/// The length of the array a merged table is *built* in. Exceeding it
/// is a compile error naming the type, not a runtime surprise. It was
/// also the length of the array in the binary, which is why it is 64:
/// ~3 KB per instantiation there, and +138 KB across a probe's
/// instantiations when raised to 1024 (`docs/either-reopened.md`). Since
/// M92/T92.91 the published table is [`Fitted`](crate::widget::Fitted),
/// so the bound costs compile time and no bytes.
pub const MAX_EITHER_NODES: usize = 64;

/// The merged table for one `Either<A, B>`, built at compile time.
///
/// A helper type rather than a `const` inside the `Widget` impl because
/// the array must be an *associated* const to be generic in `A` and `B`
/// and still promotable to `&'static`.
pub struct EitherTable<A, B>(core::marker::PhantomData<(A, B)>);

/// The tables as this wrapper builds them, padded; [`crate::widget::Fitted`]
/// is what it publishes (M92/T92.91).
impl<A: Widget, B: Widget> crate::widget::Padded for EitherTable<A, B> {
    const NODES: &'static [NodeDesc] = Self::ARRAY.split_at(1 + A::NODE_COUNT + B::NODE_COUNT).0;
    const SEEDS: &'static [Seed] = Self::SEED_ARRAY.split_at(1 + A::NODE_COUNT + B::NODE_COUNT).0;
}

impl<A: Widget, B: Widget> EitherTable<A, B> {
    const ARRAY: [NodeDesc; MAX_EITHER_NODES] = {
        assert!(
            1 + A::NODE_COUNT + B::NODE_COUNT <= MAX_EITHER_NODES,
            "Either<A, B> exceeds MAX_EITHER_NODES; raise it or split the branches"
        );
        let mut t = [NodeDesc::EMPTY; MAX_EITHER_NODES];
        t[0] = NodeDesc::new(1, NO_PARENT, 0, 2, NodeDesc::CONTAINER);
        crate::widget::splice_child(&mut t, 1, A::SUB_TABLE, 0);
        crate::widget::splice_child(&mut t, 1 + A::NODE_COUNT, B::SUB_TABLE, 0);
        // A's root is B's root's previous sibling; B's is the last.
        t[1].next_sibling = (1 + A::NODE_COUNT) as u32;
        t
    };

    /// The used prefix.
    pub const SLICE: &'static [NodeDesc] = crate::widget::Fitted::<Self>::NODES;

    /// The seed counterpart of [`Self::ARRAY`], spliced the same way.
    const SEED_ARRAY: [Seed; MAX_EITHER_NODES] = {
        let mut s = [Seed::WIDGET; MAX_EITHER_NODES];
        // Resolves no style of its own, its opacity included (M63/T63.4).
        s[0] = Seed::new("either", crate::style::plain_style, crate::style::Fields::NONE).unfaded();
        crate::widget::splice_seeds(&mut s, 1, A::SEEDS);
        crate::widget::splice_seeds(&mut s, 1 + A::NODE_COUNT, B::SEEDS);
        s
    };
    pub const SEED_SLICE: &'static [Seed] = crate::widget::Fitted::<Self>::SEEDS;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    A,
    B,
}

impl<A: Widget + Default, B: Widget + Default> Default for Either<A, B> {
    fn default() -> Self {
        Either::new(A::default(), B::default())
    }
}

impl<A: Widget, B: Widget> Either<A, B> {
    pub fn new(a: A, b: B) -> Self {
        Either { a, b, showing: Side::A }
    }

    /// Table index of branch A's root, relative to this node.
    const A_AT: usize = 1;
    /// Table index of branch B's root, relative to this node.
    const B_AT: usize = 1 + A::NODE_COUNT;

    pub fn showing(&self) -> Side {
        self.showing
    }

    /// Toggle. Free: both branches are resident and keep their state.
    pub fn show(&mut self, side: Side) {
        self.showing = side;
    }

    /// Where the active branch's root sits, relative to this node.
    ///
    /// `1` for A, `1 + A::NODE_COUNT` for B — the same arithmetic
    /// `layout` uses, exposed because a caller holding a `NodeState`
    /// slice needs it to find the branch's geometry.
    pub fn active_at(&self) -> usize {
        match self.showing {
            Side::A => Self::A_AT,
            Side::B => Self::B_AT,
        }
    }

    /// Layout state of a node of the active branch, `node` being an
    /// index within that branch's own subtree.
    ///
    /// Takes the table slice now, where the arena version needed none:
    /// branch state lives in the caller's array since 2026-09-04.
    pub fn active_state(&self, st: &[NodeState], i: usize, node: usize) -> NodeState {
        st[i + self.active_at() + node]
    }
}

impl<A: Widget, B: Widget> Widget for Either<A, B> {
    const NODE_COUNT: usize = 1 + A::NODE_COUNT + B::NODE_COUNT;
    const DEPTH: usize = 1 + if A::DEPTH > B::DEPTH { A::DEPTH } else { B::DEPTH };
    /// Its own measured term (M100/T100.18), not a wrapper's 304 B.
    const STACK: usize = crate::desc::EITHER_STACK_BYTES + if A::STACK > B::STACK { A::STACK } else { B::STACK };
    const IS_RIGID: bool = A::IS_RIGID && B::IS_RIGID;
    const SUB_TABLE: &'static [NodeDesc] = EitherTable::<A, B>::SLICE;

    const KIND: &'static str = "either";
    const ARENA_NAMES: crate::widget::ArenaNames =
        crate::widget::ArenaNames::union(&[A::ARENA_NAMES, B::ARENA_NAMES]);

    const SEEDS: &'static [Seed] = EitherTable::<A, B>::SEED_SLICE;

    /// A plain container's defaults.
    ///
    /// Until 2026-09-04 this returned branch A's, because both branches
    /// shared one style slot and `defaults()` had to name a kind. With
    /// both branches on the table each node has its own slot and answers
    /// for itself, so this node answers for itself too.
    fn type_defaults() -> Style {
        Style::default()
    }
}

impl<A: Widget, B: Widget> Node for Either<A, B> {
    crate::node_count!();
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
        // The hidden branch is zeroed every frame, not merely skipped:
        // stale geometry left in the table is what `paint`, `hit`, the
        // journal and the audit would otherwise read, and an `Option`
        // that only zeroed its own node put a hidden panel on screen at
        // last frame's position (`docs/plan-review-fixes.md` F1.6).
        let size = match self.showing {
            Side::A => {
                hide(st, i + Self::B_AT, limits, B::NODE_COUNT);
                self.a.layout(cx, limits, style, st, i + Self::A_AT)
            }
            Side::B => {
                hide(st, i + Self::A_AT, limits, A::NODE_COUNT);
                self.b.layout(cx, limits, style, st, i + Self::B_AT)
            }
        };
        st[i].constraints = limits;
        st[i].size = size;
        size
    }

    fn place(&mut self, at: Point, style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = at;
        match self.showing {
            Side::A => self.a.place(at, style, st, i + Self::A_AT),
            Side::B => self.b.place(at, style, st, i + Self::B_AT),
        }
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        match self.showing {
            Side::A => crate::ops::paint_child(&self.a, st, i + Self::A_AT, out),
            Side::B => crate::ops::paint_child(&self.b, st, i + Self::B_AT, out),
        }
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<Hit> {
        if !crate::hit::contains(&st[i], x, y) {
            return None;
        }
        // The hidden branch cannot be hit: its subtree is zeroed, so
        // `contains` rejects it — but ask only the showing one anyway,
        // so the answer does not depend on that.
        let inner = match self.showing {
            Side::A => self.a.hit(st, i + Self::A_AT, x, y),
            Side::B => self.b.hit(st, i + Self::B_AT, x, y),
        };
        inner.or(Some(Hit {
            node: i as u32,
            inner: None,
            local: Point { x: x - st[i].pos.x, y: y - st[i].pos.y },
        }))
    }

    /// **Forwarded to the shown branch** (M104/T104.0): an `Either` is laid
    /// out as exactly its shown branch, with no box of its own, so it is in
    /// its parent's flow when that branch is.
    fn in_flow(&self) -> bool {
        match self.showing {
            Side::A => self.a.in_flow(),
            Side::B => self.b.in_flow(),
        }
    }

    /// Delegate by index range. Branch nodes are ordinary table nodes
    /// now, so an agent selector, a lint finding and a stylesheet rule
    /// all reach them without a special case.
    fn node(&self, i: usize) -> &dyn Node {
        if i == 0 {
            self
        } else if i < Self::B_AT {
            self.a.node(i - Self::A_AT)
        } else {
            self.b.node(i - Self::B_AT)
        }
    }

    fn node_mut(&mut self, i: usize) -> &mut dyn Node {
        if i == 0 {
            self
        } else if i < Self::B_AT {
            self.a.node_mut(i - Self::A_AT)
        } else {
            self.b.node_mut(i - Self::B_AT)
        }
    }
}

impl<A, B, S> crate::event::Handlers<S> for Either<A, B>
where
    A: Widget + crate::event::Handlers<S>,
    B: Widget + crate::event::Handlers<S>,
{
    /// Delegate by index range, like [`Node::node`].
    ///
    /// Branch nodes are ordinary table nodes since 2026-09-04, so a
    /// `Hit` names one directly and no `(row, node)` pair is involved.
    /// The showing branch is not checked here: `hit` cannot produce an
    /// index inside the hidden one, because its subtree is zeroed.
    fn handler(&self, sel: crate::event::NodeSel) -> Option<fn(&mut S, &crate::event::EventCtx)> {
        if sel.i == 0 {
            return None;
        }
        if sel.i < 1 + A::NODE_COUNT {
            self.a.handler(crate::event::NodeSel { i: sel.i - 1, inner: sel.inner })
        } else {
            self.b
                .handler(crate::event::NodeSel { i: sel.i - (1 + A::NODE_COUNT), inner: sel.inner })
        }
    }
}

/// `Vec<W>` as a widget — plan T4.3.
///
/// The non-virtualized sibling of `Repeat`: every element is
/// materialized, and arity comes from the data. One table node — unlike
/// `Either`, whose branch count is a compile-time two and which
/// therefore merges both into its table (T8.0) — so `NODE_COUNT` stays
/// independent of how many items there are, which is §6's scaling law
/// applied to a plain list.
///
/// **Requires the `alloc` feature** (default-on). This is one of the
/// escape hatches M13/T13.4 moved behind it, so that "what does
/// dynamism cost me" is answerable in the type system rather than in
/// prose: a `--no-default-features` build simply does not have it, and
/// the compiler names the line that wanted one.
#[cfg(feature = "alloc")]
pub struct List<W: Widget> {
    pub items: Vec<W>,
    /// Gap between items along the column.
    pub spacing: f32,
    arena: crate::arena::Arena,
    /// The item count and the spacing's bits at the last layout that
    /// walked the items — M92/T92.63: the relayout boundary skips only a
    /// list whose rows are the ones it laid out, so an item pushed or a
    /// gap changed without a mark is laid out rather than painted from an
    /// arena that does not hold it.
    laid: (usize, u32),
    /// The rows [`mark_row`](List::mark_row) named since the last layout,
    /// sorted — M92/T92.70 (R-g-frame-7's open half).
    rows: Vec<usize>,
    /// **The rows that hold placed content outside their own box**, sorted
    /// — M104/T104.12 (#14): an open popup, which is zero-sized in the
    /// row's flow and placed at its anchor. `paint` culls a row by its box,
    /// and a popup joins the overlay list only when its own `paint` runs,
    /// so a popup in a row the surface does not show was never deferred,
    /// drawn or hit. These rows are painted whatever the cull says. Filled
    /// by `place`, only for an item type that can defer (`Self::DEFERS`),
    /// so a list of anything else keeps it empty and never walks for it.
    floats: Vec<u32>,
}

/// **Whether a placed row holds a node with area outside the row's own
/// box** — M104/T104.12: an open popup's content, placed at its anchor
/// while the popup is zero-sized in the row's flow. A closed popup's
/// subtree is hidden at zero size, so it does not count.
#[cfg(feature = "alloc")]
fn outside_its_row(row: &[NodeState]) -> bool {
    let r = crate::ops::rect_of(&row[0]);
    row[1..].iter().any(|s| {
        s.size.w > 0.0
            && s.size.h > 0.0
            && (s.pos.x < r[0] || s.pos.y < r[1] || s.pos.x + s.size.w > r[2] || s.pos.y + s.size.h > r[3])
    })
}

/// The arena refusal for a [`List`] item — M85/T85.4
/// (`crate::widget::refuse_watched_in_arena`).
#[cfg(feature = "alloc")]
#[track_caller]
fn refuse_watched_item<W: Widget>() {
    crate::widget::refuse_watched_in_arena(
        W::SUB_TABLE,
        "List item",
        "Put the `Pop` around the list, in the tree, or use a `Repeat` and read its window range.",
    );
}

#[cfg(feature = "alloc")]
impl<W: Widget> Default for List<W> {
    #[track_caller]
    fn default() -> Self {
        refuse_watched_item::<W>();
        List { items: Vec::new(), spacing: 0.0, arena: crate::arena::Arena::new(W::NODE_COUNT), laid: (usize::MAX, 0), rows: Vec::new(), floats: Vec::new() }
    }
}

#[cfg(feature = "alloc")]
impl<W: Widget> List<W> {
    /// A list of `items`.
    ///
    /// # Panics
    ///
    /// **If an item watches its own visibility** (a `Pop`, a
    /// `NodeDesc::WATCHES_VIEW` entry) — M85/T85.4, the arena refusal:
    /// a list's items live in an arena, which the host's visibility pass
    /// never sees. So does [`Default`].
    #[track_caller]
    pub fn new(items: Vec<W>) -> Self {
        refuse_watched_item::<W>();
        List { items, spacing: 0.0, arena: crate::arena::Arena::new(W::NODE_COUNT), laid: (usize::MAX, 0), rows: Vec::new(), floats: Vec::new() }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Say that row `k`'s content changed — M92/T92.70 (R-g-frame-7).
    ///
    /// A mark on the list tells every row that everything changed, so one
    /// row's new text re-laid all of them: 261 µs at 10,000 rows
    /// (`docs/results-frame-cost.md`, "The rest of the frame path").
    /// **With rows named, the next layout of a marked list tells those rows
    /// everything changed and the rest nothing**, which leaves each of the
    /// others to its own constraint check. The list itself must still be
    /// marked — by the binding or the host's invalidation that marked it
    /// before — since a clean list is not laid out at all; a list marked
    /// with no row named re-lays every row, as it always did. The names
    /// are spent by that layout. An index past the end is ignored.
    ///
    /// **A named row that changes height moves the rows after it**: a list
    /// offers each row the height left above it, so those rows are offered
    /// something new and are laid out (each a constraint check and its own
    /// memos); a row that keeps its height costs the frame that row alone
    /// (`crates/fulgurite/tests/hatch_containment.rs` counts both).
    /// Naming a row that did not change is harmless; *not* naming one that
    /// did keeps its old box, as an unmarked derived container does.
    pub fn mark_row(&mut self, k: usize) {
        if k < self.items.len() {
            if let Err(at) = self.rows.binary_search(&k) {
                self.rows.insert(at, k);
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Layout state of item `k`'s node `node`.
    pub fn item_state(&self, k: usize, node: usize) -> NodeState {
        self.arena.node_state(k, node)
    }

    fn ensure(&mut self) {
        // Disjoint field borrows: `items` shared, `arena` exclusive.
        let List { items, arena, .. } = self;
        match items.first() {
            // The template's seeds style every item, which is sound only
            // because `Node::defaults` depends on the type rather than on
            // an instance's state (F3.2); no instance is asked
            // (M26/T26.10).
            Some(_) => arena.ensure(items.len(), W::SEEDS),
            None => arena.clear_instances(),
        }
    }

    fn slice(&self, k: usize) -> &[NodeState] {
        self.arena.slice(k)
    }

    /// The first item whose box ends below `y` (M92/T92.63): the rows are
    /// laid out down the list, so with a gap that is not negative their
    /// bottoms do not decrease, and the answer is a partition point.
    fn first_ending_below(&self, y: f32) -> usize {
        let n = self.items.len().min(self.arena.len());
        let (mut lo, mut hi) = (0usize, n);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let s = &self.slice(mid)[0];
            if s.pos.y + s.size.h <= y {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    }

    /// Whether row `k` holds content outside its own box — M104/T104.12.
    fn floats_out(&self, k: usize) -> bool {
        Self::DEFERS && self.floats.binary_search(&(k as u32)).is_ok()
    }

    /// Paint row `k` of the list at `i` — `paint`'s body for one row.
    fn paint_row(&self, i: usize, k: usize, out: &mut dyn Painter) {
        // **Item `k` is being painted** (M85/T85.6): a popup inside it
        // defers an item-local index, and the overlay pass needs the list
        // and the row to find it again.
        if Self::DEFERS {
            out.in_arena(Some((i as u32, k as u64)));
        }
        crate::ops::paint_child(&self.items[k], self.slice(k), 0, out);
        if Self::DEFERS {
            out.in_arena(None);
        }
    }

    /// Whether an item can ask for the overlay phase — M85/T85.6
    /// (`NodeDesc::DEFERS`, which says why this is a `const`).
    const DEFERS: bool = crate::widget::table_has_flag(W::SUB_TABLE, NodeDesc::DEFERS);
}

#[cfg(feature = "alloc")]
// stack series: the `alloc` tier, which `fwq` (the leaf tier) cannot build; its items are an arena laid out one at a time, priced as a wrapper over one.
impl<W: Widget> Widget for List<W> {
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1 + W::DEPTH;
    const STACK: usize = crate::desc::WRAPPER_STACK_BYTES + W::STACK;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] =
        &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::CONTAINER)];

    const KIND: &'static str = "list";

    /// The template's own names, as `Repeat`'s — see
    /// [`Widget::ARENA_NAMES`].
    const ARENA_NAMES: crate::widget::ArenaNames = crate::widget::ArenaNames::template(W::SUB_TABLE);

    /// **One seed, for the list's own node.** Its rows are off-table —
    /// they live in an arena the main cascade cannot reach — and are
    /// styled by `cascade_arenas` from the template's seeds instead
    /// (`W::SEEDS`; no instance is built for it, M26/T26.10).
    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, crate::style::Fields::of(&[
            crate::style::Fields::WIDTH,
            crate::style::Fields::HEIGHT,
            crate::style::Fields::CURSOR,
            crate::style::Fields::VISIBLE,
        ]))];
}

#[cfg(feature = "alloc")]
impl<W: Widget> Node for List<W> {
    /// Its content is clipped to its rect in `paint` (M55/T55.6).
    fn clips_children(&self) -> bool {
        true
    }

    crate::node_count!();
    fn defaults(&self) -> Style {
        <Self as Widget>::type_defaults()
    }

    fn arena_count(&self) -> usize {
        1
    }

    fn arena_mut(&mut self, a: usize) -> Option<crate::arena::ArenaMut<'_>> {
        if a != 0 {
            return None;
        }
        // **By its index alone, never by its rows** — M96/T96.14
        // (R-j-style-2). This began `items.first()?`, left from the
        // template-instance era M26/T26.10 removed: an empty list answered
        // no arena, so the sheet lint never saw its template and reported
        // a rule styling its rows `W1010` Unmatched, at startup, when such
        // lists are usually empty. `fulgurite-widgets/tests/arena_owners.rs`
        // builds every owner empty and filled, and the parsed source index
        // (`tools/source-index`, M98/T98.8) holds it to every owner.
        let List { arena, .. } = self;
        arena.ensure_style(W::SEEDS);
        Some(crate::arena::ArenaMut {
            table: W::SUB_TABLE,
            style: arena.style_mut(),
            seeds: W::SEEDS,
            looks: None,
            #[cfg(feature = "rich-style")]
            classed: None,
        })
    }

    /// Item `row`'s node `node` — M85/T85.6. Only for an item type that
    /// can defer (`NodeDesc::DEFERS`); for any other the body compiles
    /// away, and with it the item's `dyn Node` vtable.
    fn arena_node(&self, row: u64, node: usize) -> Option<(&dyn Node, &[NodeState])> {
        if !Self::DEFERS {
            return None;
        }
        let k = usize::try_from(row).ok()?;
        let item = self.items.get(k).filter(|_| node < W::NODE_COUNT)?;
        Some((item.node(node), self.slice(k)))
    }

    #[cfg(feature = "observe")]
    fn arena_rows(&self) -> Option<crate::arena::Rows<'_>> {
        Some(crate::arena::Rows { first: 0, len: self.items.len() as u64, table: W::SUB_TABLE, styles: self.arena.style_rows() })
    }

    #[cfg(feature = "observe")]
    fn arena_row_stats(&self, row: u64, f: &mut dyn FnMut(usize, usize, &crate::desc::NodeStats)) -> bool {
        let Some(item) = usize::try_from(row).ok().and_then(|k| self.items.get(k)) else { return false };
        // Statically: `W`'s own walk, never `item.node(k)` (T102.20).
        Node::stats_walk(item, W::NODE_COUNT, f);
        true
    }

    fn arena_node_mut(&mut self, row: u64, node: usize) -> Option<&mut dyn Node> {
        if !Self::DEFERS {
            return None;
        }
        let k = usize::try_from(row).ok()?;
        let item = self.items.get_mut(k).filter(|_| node < W::NODE_COUNT)?;
        Some(item.node_mut(node))
    }

    fn kind_name(&self) -> &'static str {
        "list"
    }

    fn layout(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        // **The relayout boundary** — M92/T92.63 (R-g-frame-7), the
        // derive's: a list nothing marked, offered what it was offered
        // last time, has the rows it had. Without it a list was laid out,
        // every row asked, whenever its parent was: a label beside a clean
        // list of 10,000 rows cost the frame a walk of all of them
        // (`benches --bin invalidation`, `docs/results-frame-cost.md`,
        // "The rest of the frame path"). `laid` holds what the last walk
        // laid out, so a list whose items or gap moved without a mark is
        // still laid out.
        if cx.changed.can_skip()
            && cx.changed.is_clean(i..i + 1)
            && st[i].constraints == limits
            && self.laid == (self.items.len(), self.spacing.to_bits())
        {
            return st[i].size;
        }
        // A frame that marks everything is not a row's change: the names
        // are spent either way, and only a narrowed frame reads them.
        let named = core::mem::take(&mut self.rows);
        self.ensure();
        self.laid = (self.items.len(), self.spacing.to_bits());
        let n = W::NODE_COUNT;
        let spacing = self.spacing;
        let List { items, arena, .. } = self;
        let (istyle, states) = arena.parts();
        let last = items.len().saturating_sub(1);
        let mut sum = 0.0f32;
        let mut mx = 0.0f32;
        // **An item's indices are its arena's** — M41/T41.3, the shape
        // `Repeat` had. The frame's `Changed` holds main-table ranges, so
        // handing an item `cx` as it came asked a derived item whether an
        // unrelated main-table range was clean, and after
        // `Host::invalidate` on this list it kept last frame's box
        // (`repeat_data.rs` case 5). A marked list tells its items
        // everything changed; an unmarked one tells them nothing did,
        // which leaves each to its own constraint check.
        let frame = cx.changed;
        let view = crate::invalidate::Changed::arena_view(frame, i);
        let by_row = frame.can_skip() && !named.is_empty();
        cx.changed = view;
        // **Inside its own box** — M97/T97.5, R-k-core-frame-2, M57/B26's
        // rule: an item was offered `limits`, so a `Fixed(100)` list in a
        // 400 px column laid a filling row out 400 wide, past its own
        // edge (`event_matrix.rs`, `layout`). `Repeat` resolved its box
        // first from M24/T24.2 on.
        let own = crate::ops::within_own_size(limits, &style[i]);
        for (k, item) in items.iter_mut().enumerate() {
            let cc = Constraints {
                min_w: 0.0,
                max_w: own.max_w,
                min_h: 0.0,
                max_h: (own.max_h - sum).max(0.0),
            };
            let s = if by_row {
                // A row nobody named, offered what it was offered last
                // time, has the box it had: the boundary its own layout
                // would draw under `Changed::NONE`, without the call.
                if named.binary_search(&k).is_ok() {
                    cx.changed = crate::invalidate::Changed::ALL;
                } else if states[k * n].constraints == cc {
                    let s = states[k * n].size;
                    sum += s.h + if k < last { spacing } else { 0.0 };
                    mx = mx.max(s.w);
                    continue;
                } else {
                    cx.changed = crate::invalidate::Changed::NONE;
                }
                item.layout(cx, cc, istyle, &mut states[k * n..(k + 1) * n], 0)
            } else {
                item.layout(cx, cc, istyle, &mut states[k * n..(k + 1) * n], 0)
            };
            sum += s.h + if k < last { spacing } else { 0.0 };
            mx = mx.max(s.w);
        }
        cx.changed = frame;
        // A disabled list's items look it (M97/T97.6): they are not on the
        // main table, where the cascade carries the flag down.
        if style[i].disabled {
            crate::ops::fade_rows(states, istyle);
        }
        // Kept for its capacity: a list that names a row a frame
        // allocates for it once.
        self.rows = named;
        self.rows.clear();
        let size = crate::ops::resolve_self(limits, &style[i], Size { w: mx, h: sum });
        st[i].constraints = limits;
        st[i].size = size;
        // Its opacity, for its parent's `ops::paint_child` (M63/T63.4).
        crate::ops::record_fade(st, i, &style[i]);
        size
    }

    /// **Measured from the rows the frame laid out, not by laying them
    /// out** — M94/T94.17, R-h-close-25.
    ///
    /// The provided body is `layout`, and a list's layout writes every
    /// row's box into its own arena, which is not the scratch state the
    /// audit hands a probe: the probe's 1e6 px box was left where paint
    /// reads it, and under `Boundaries` the next frame skipped the clean
    /// list and painted it (`audit_is_inert.rs`'s sweep, the first to hold
    /// a `List`). The rows' sum and widest box, as the frame left them,
    /// resolved against the probe's limits, is the answer `layout` would
    /// give for the content it has, with nothing written. `Repeat` and
    /// `Dyn` answer the same way.
    #[cfg(feature = "observe")]
    fn probe(
        &mut self,
        _cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        _st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let rows = self.items.len().min(self.arena.len());
        let (mut sum, mut mx) = (0.0f32, 0.0f32);
        for k in 0..rows {
            let s = self.slice(k)[0].size;
            sum += s.h + if k + 1 < rows { self.spacing } else { 0.0 };
            mx = mx.max(s.w);
        }
        crate::ops::resolve_self(limits, &style[i], Size { w: mx, h: sum })
    }

    fn place(&mut self, at: Point, _style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = at;
        let n = W::NODE_COUNT;
        let spacing = self.spacing;
        let List { items, arena, floats, .. } = self;
        let (istyle, states) = arena.parts();
        // Refilled in place (a kept buffer), and only where a row can hold
        // a popup (M104/T104.12).
        floats.clear();
        let mut y = at.y;
        for (k, item) in items.iter_mut().enumerate() {
            let row = &mut states[k * n..(k + 1) * n];
            item.place(Point { x: at.x, y }, istyle, row, 0);
            if Self::DEFERS && outside_its_row(row) {
                floats.push(k as u32);
            }
            y += row[0].size.h + spacing;
        }
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        // Items live in an arena this node places; `resolve_self` can
        // size the node below their sum (a `Fixed` height), and `hit`
        // gates on that size. Clip to the same rect so paint agrees —
        // the invariant is scoped to the clipping ancestor
        // (`docs/text-and-scrolling-decisions.md` A1).
        out.push_clip(crate::ops::rect_of(&st[i]));
        // **Cull to the surface** — `docs/plan-invalidation.md` T16.12.
        //
        // A `List` materializes every element, deliberately: that is
        // what makes it comparable with `GtkBox` and `QVBoxLayout`, and
        // `Repeat` is the virtualizing one. Materializing is a *layout*
        // property though, and painting ten thousand rows into an
        // 800 px viewport so the renderer can discard 9 960 of them one
        // command at a time is not comparability, it is waste. GTK and
        // Qt both cull in their paint paths.
        //
        // `clip_bounds` is the surface, not the enclosing clip stack —
        // a superset, so this discards less than it could and never
        // more than it may. `None` (a bare `DisplayList`, every test
        // and every benchmark arm that does not opt in) culls nothing
        // and emits exactly what it emitted before.
        //
        // **From the first row the surface can show** (M92/T92.63): rows
        // are stacked down the list in order, so with a gap that is not
        // negative their tops and bottoms only grow, and the first row
        // ending below the surface's top is found by halving rather than
        // by testing the rows above it one by one. The walk stops at the
        // first row starting at or below the surface's bottom.
        let bounds = out.clip_bounds();
        let (from, sorted) = match bounds {
            Some(b) if self.spacing >= 0.0 => (self.first_ending_below(b[1]), true),
            _ => (0, false),
        };
        let mut stop = self.items.len();
        for k in from..self.items.len() {
            if let (Some(b), true) = (bounds, sorted) {
                if self.slice(k)[0].pos.y >= b[3] {
                    stop = k;
                    break;
                }
            }
            if let Some(b) = bounds {
                let r = crate::ops::rect_of(&self.slice(k)[0]);
                // Half-open in both axes, and `>=` rather than `>`: a
                // row whose bottom edge is exactly the surface's top
                // contributes no pixel.
                if (r[2] <= b[0] || r[0] >= b[2] || r[3] <= b[1] || r[1] >= b[3]) && !self.floats_out(k) {
                    continue;
                }
            }
            self.paint_row(i, k, out);
        }
        // **The rows the cull passed over that hold a popup** — M104/T104.12
        // (#14): painted after the rows the surface shows, so their popups
        // are deferred (and drawn, and hit) wherever their rows are. Empty
        // unless an item can defer.
        if Self::DEFERS {
            for &k in &self.floats {
                let k = k as usize;
                if k < from || k >= stop {
                    self.paint_row(i, k, out);
                }
            }
        }
        out.pop_clip();
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<Hit> {
        if !crate::hit::contains(&st[i], x, y) {
            return None;
        }
        // **Halved to the row under `y`** (M92/T92.63), for the reason
        // paint is: a list of 10,000 rows tested every row above the
        // pointer on every move. An item claims no point outside its own
        // box (a derived item declines one, `contains`), so the rows that
        // can hold `y` start at the first ending below it and stop at the
        // first starting below it. A negative gap overlaps the rows, and
        // is walked whole.
        let sorted = self.spacing >= 0.0;
        let from = if sorted { self.first_ending_below(y) } else { 0 };
        for k in from..self.items.len() {
            if sorted && self.slice(k)[0].pos.y > y {
                break;
            }
            if let Some(h) = self.items[k].hit(self.slice(k), 0, x, y) {
                return Some(Hit {
                    node: i as u32,
                    inner: Some(crate::hit::Inner { row: k as u64, node: h.node }),
                    local: h.local,
                });
            }
        }
        Some(Hit {
            node: i as u32,
            inner: None,
            local: Point { x: x - st[i].pos.x, y: y - st[i].pos.y },
        })
    }

    fn node(&self, _i: usize) -> &dyn Node {
        self
    }
    fn node_mut(&mut self, _i: usize) -> &mut dyn Node {
        self
    }

    #[cfg(feature = "a11y")]
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        id: u64,
        node: &mut accesskit::Node,
        extra: &mut Vec<(accesskit::NodeId, accesskit::Node)>,
    ) {
        node.set_role(accesskit::Role::List);
        node.set_size_of_set(self.items.len());
        for k in 0..self.items.len() {
            let id_of = move |t: usize| crate::observe::instance_id(id, k as u64, t);
            crate::observe::emit_subtree(&self.items[k], self.slice(k), &id_of, extra);
            node.push_child(accesskit::NodeId(id_of(0)));
        }
    }

    #[cfg(feature = "observe")]
    fn stats(&self, out: &mut crate::desc::NodeStats) {
        out.items = Some(self.items.len() as u64);
        out.materialized = Some(self.items.len() as u32);
    }
}

#[cfg(feature = "alloc")]
impl<W, S> crate::event::Handlers<S> for List<W>
where
    W: Widget + crate::event::Handlers<S>,
{
    fn handler(&self, sel: crate::event::NodeSel) -> Option<fn(&mut S, &crate::event::EventCtx)> {
        let (row, node) = sel.inner?;
        let item = self.items.get(row as usize)?;
        item.handler(crate::event::NodeSel { i: node as usize, inner: None })
    }
}

/// A `dyn` island — plan T4.5, the last of §6's hatches.
///
/// One table node owning a runtime-provided subtree: the escape hatch
/// for content whose shape is genuinely unknown at compile time
/// (plugins, server-driven fragments). §6 calls this "the one place
/// indirection is paid", and it is a generalization of machinery that
/// already exists — `Repeat` with a single, boxed instance.
///
/// The island captures its content's node count and table at
/// construction, since a `Box<dyn Node>` cannot supply associated
/// consts.
///
/// **Requires the `alloc` feature** (default-on). This is one of the
/// escape hatches M13/T13.4 moved behind it, so that "what does
/// dynamism cost me" is answerable in the type system rather than in
/// prose: a `--no-default-features` build simply does not have it, and
/// the compiler names the line that wanted one.
/// A [`Node`] that can also route a handler for `S` — M23.
///
/// **The supertrait that makes an island interactive.** `Dyn` boxes its
/// content, and a `Box<dyn Node>` has no `Handlers<S>`: the application
/// type is exactly what the erasure erased. So the island boxes *this*
/// instead, and the blanket impl below means any widget that already
/// answers `Handlers<S>` qualifies without writing anything.
///
/// It exists because the alternative shipped and was silently broken:
/// `examples/showcase` put its demos in an island, and every button,
/// checkbox and field in it could be hit-tested, hovered and pressed
/// while no handler ever ran.
#[cfg(feature = "alloc")]
pub trait NodeFor<S>: Node {
    fn handler_for(
        &self,
        sel: crate::event::NodeSel,
    ) -> Option<fn(&mut S, &crate::event::EventCtx)>;
}

#[cfg(feature = "alloc")]
impl<S, W: Node + crate::event::Handlers<S>> NodeFor<S> for W {
    fn handler_for(
        &self,
        sel: crate::event::NodeSel,
    ) -> Option<fn(&mut S, &crate::event::EventCtx)> {
        crate::event::Handlers::handler(self, sel)
    }
}

#[cfg(feature = "alloc")]
pub struct Dyn<S = ()> {
    content_depth: usize,
    inner: Box<dyn NodeFor<S>>,
    table: &'static [NodeDesc],
    /// The boxed content's seeds, captured at construction exactly as
    /// `table` is (M26/T26.10).
    ///
    /// **Type erasure is about the *instance*, not the type.** `Dyn::new`
    /// is generic over `W`, so `W::SEEDS` is in hand at exactly the
    /// moment `W::SUB_TABLE` is — the island only stops knowing `W`
    /// afterwards. Capturing both closes the one case where the cascade
    /// still read a live node for its defaults and its kind, which is
    /// the defect M24 was entirely about, in the last place it survived.
    seeds: &'static [crate::style::Seed],
    /// One instance's worth. `Arena` is keyed on a runtime node count,
    /// which is what lets a type-erased island share it with the other
    /// off-table owners (F4.1).
    arena: crate::arena::Arena,
}

#[cfg(feature = "alloc")]
impl<S> Dyn<S> {
    /// Box a widget as an island.
    ///
    /// # Panics
    ///
    /// If the content's own `DEPTH` does not fit [`MAX_DEPTH`](crate::desc::MAX_DEPTH).
    /// This is
    /// the only depth check an island can make: `W::DEPTH` is known
    /// here, but the island's *own* position in the tree is not, because
    /// the type erasure is the point. See `content_depth`.
    ///
    /// **If the content watches its own visibility** (a `Pop`, a
    /// `NodeDesc::WATCHES_VIEW` entry) — M85/T85.4, the arena refusal:
    /// an island's nodes live in its arena, not in the table the host's
    /// visibility pass lists.
    #[track_caller]
    pub fn new<W: Widget + crate::event::Handlers<S> + 'static>(w: W) -> Self {
        crate::widget::refuse_watched_in_arena(
            W::SUB_TABLE,
            "Dyn island",
            "Put the `Pop` around the island, in the tree.",
        );
        assert!(
            W::DEPTH < crate::desc::MAX_DEPTH,
            "Dyn island content is {} deep, over MAX_DEPTH ({})",
            W::DEPTH,
            crate::desc::MAX_DEPTH,
        );
        let mut arena = crate::arena::Arena::new(W::NODE_COUNT);
        arena.ensure(1, W::SEEDS);
        Dyn {
            inner: Box::new(w),
            table: W::SUB_TABLE,
            seeds: W::SEEDS,
            arena,
            content_depth: W::DEPTH,
        }
    }

    /// How deep the boxed content is. Recorded because [`Widget::DEPTH`]
    /// cannot carry it: the ancestors' compile-time arithmetic sees only
    /// the constant below.
    pub fn content_depth(&self) -> usize {
        self.content_depth
    }

    /// Swap the island's content at runtime — the point of the hatch.
    pub fn replace<W: Widget + crate::event::Handlers<S> + 'static>(&mut self, w: W) {
        *self = Dyn::new(w);
    }

    pub fn inner_state(&self, node: usize) -> NodeState {
        self.arena.node_state(0, node)
    }

    pub fn node_count(&self) -> usize {
        self.table.len()
    }
}

/// What an island holds before anything is put in it — M30.
///
/// A zero-sized leaf that lays out to nothing and paints nothing.
/// `Dyn::default()` used `ops::Spacer`, and core cannot name that since
/// the widgets moved to `fulgurite-widgets`.
///
/// **Private, and not a widget.** It exists only so `Dyn<S>` can be
/// `Default` — which the app derives need, because an application
/// struct holding an island derives `Default` like any other. `Dyn`
/// type-erases its content, so nothing outside this module can observe
/// the type, and adding a *user-placeable* widget back into core to
/// solve this would have undone what M30 was for.
///
/// It is `IS_RIGID` and zero-sized where `Spacer` filled its parent:
/// an empty island should occupy nothing, and the old default silently
/// claimed the whole box until something was put in it.
#[cfg(feature = "alloc")]
#[derive(Default)]
struct Vacant;

#[cfg(feature = "alloc")]
impl Widget for Vacant {
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = crate::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, 0)];
    const KIND: &'static str = "vacant";
    const ARENA_NAMES: crate::widget::ArenaNames = crate::widget::ArenaNames::NONE;
    const SEEDS: &'static [crate::style::Seed] = &[crate::style::Seed::new(
        Self::KIND,
        Self::type_defaults,
        crate::style::Fields::of(&[crate::style::Fields::VISIBLE]),
    )];
}

#[cfg(feature = "alloc")]
impl Node for Vacant {
    fn layout(
        &mut self,
        _cx: &mut crate::cx::LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        crate::ops::record_painted(st, i, limits, Size::default(), &style[i])
    }
    fn paint(&self, _st: &[NodeState], _i: usize, _out: &mut dyn Painter) {}

    // `nohit`: an empty island is not a click target. It has no box to
    // speak of, but saying so is what keeps a `Dyn` that has not been
    // filled from swallowing a press meant for whatever is under it.
    crate::leaf_common!(Vacant, NodeDesc::RIGID, nohit);
}

#[cfg(feature = "alloc")]
impl<S> crate::event::Handlers<S> for Vacant {
    fn handler(&self, _: crate::event::NodeSel) -> Option<fn(&mut S, &crate::EventCtx)> {
        None
    }
}

#[cfg(feature = "alloc")]
impl<S> Default for Dyn<S> {
    fn default() -> Self {
        Dyn::new(Vacant)
    }
}

#[cfg(feature = "alloc")]
impl<S> Widget for Dyn<S> {
    const NODE_COUNT: usize = 1;
    /// **A lower bound, and the one hole in the `MAX_DEPTH` guarantee.**
    ///
    /// An island's content is type-erased, which is its whole purpose, so
    /// its depth cannot reach an ancestor's compile-time arithmetic. This
    /// constant used to be documented as "charged the maximum, which is
    /// what keeps `MAX_DEPTH` a sound bound" — it is a constant `2`, and
    /// the claim was false: a 40-deep tree inside a `Dyn` compiled and
    /// recursed 40 deep (found by review, 2026-09-02).
    ///
    /// Charging the real maximum is not available either: `DEPTH` for a
    /// container is `1 + max(children)`, so `Dyn::DEPTH = MAX_DEPTH`
    /// would make an island fail the derive's assert inside *any*
    /// container, i.e. everywhere it is used.
    ///
    /// What is checked instead, in [`Dyn::new`]: the content's own depth
    /// fits `MAX_DEPTH`. That catches a deep tree being boxed — the
    /// realistic failure — and does not catch a shallow island nested
    /// deeply, which needs a depth counter threaded through `layout` and
    /// is left for the recursion budget work. `docs/plan-review-fixes.md`
    /// F1.1.
    const DEPTH: usize = 2;
    const STACK: usize = crate::desc::WRAPPER_STACK_BYTES + crate::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] =
        &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::CONTAINER)];

    const KIND: &'static str = "dyn";

    /// **None, and it cannot be otherwise**: the content's type is
    /// erased, so its names are not known at compile time and
    /// `include_lss!` refuses an `#id` or `.class` only a `Dyn`'s content
    /// carries. A sheet reaches it by kind, and `W1010` reports at run
    /// time a rule that matches nothing (`docs/plan-lss.md` §2.3).
    const ARENA_NAMES: crate::widget::ArenaNames = crate::widget::ArenaNames::NONE;

    /// **One seed, and the island's content gets none.** Type erasure is
    /// the point: the content's kinds are not knowable to this type, so
    /// they cannot be seeds. `cascade_arenas` styles them from the boxed
    /// instance, which is the one place they *are* reachable.
    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, crate::style::Fields::of(&[
            crate::style::Fields::WIDTH,
            crate::style::Fields::HEIGHT,
            crate::style::Fields::CURSOR,
            crate::style::Fields::VISIBLE,
        ]))];
}

#[cfg(feature = "alloc")]
impl<S> Node for Dyn<S> {
    /// Its content is clipped to its rect in `paint` (M55/T55.6).
    fn clips_children(&self) -> bool {
        true
    }

    crate::node_count!();
    fn defaults(&self) -> Style {
        <Self as Widget>::type_defaults()
    }

    fn arena_count(&self) -> usize {
        1
    }

    fn arena_mut(&mut self, a: usize) -> Option<crate::arena::ArenaMut<'_>> {
        if a != 0 {
            return None;
        }
        let Dyn { inner, table, seeds, arena, .. } = self;
        let t: &dyn Node = &**inner;
        arena.ensure_style(seeds);
        // **`seeds: Some`, since M26/T26.10.** This said `None` — "the
        // island's content is type-erased, so its kinds cannot reach a
        // const array" — and the erasure happens *after* `Dyn::new`,
        // which is generic over `W` and therefore holds `W::SEEDS` at
        // exactly the moment it holds `W::SUB_TABLE`. With `None` the
        // cascade fell back to reading the live instance, and the lint
        // reported every field as read for an island because it had no
        // mask to consult.
        let _ = t;
        Some(crate::arena::ArenaMut {
            table,
            style: arena.style_mut(),
            seeds,
            looks: None,
            #[cfg(feature = "rich-style")]
            classed: None,
        })
    }

    /// The island's node `node`; its one row is `0` — M85/T85.6.
    fn arena_node(&self, row: u64, node: usize) -> Option<(&dyn Node, &[NodeState])> {
        if row != 0 || node >= self.table.len() {
            return None;
        }
        Some((self.inner.node(node), self.arena.slice(0)))
    }

    #[cfg(feature = "observe")]
    fn arena_rows(&self) -> Option<crate::arena::Rows<'_>> {
        Some(crate::arena::Rows { first: 0, len: 1, table: self.table, styles: self.arena.style_rows() })
    }

    #[cfg(feature = "observe")]
    fn arena_row_stats(&self, row: u64, f: &mut dyn FnMut(usize, usize, &crate::desc::NodeStats)) -> bool {
        if row != 0 {
            return false;
        }
        // The island is a `dyn Node` already; nothing here is coerced.
        self.inner.stats_walk(self.table.len(), f);
        true
    }

    fn arena_node_mut(&mut self, row: u64, node: usize) -> Option<&mut dyn Node> {
        if row != 0 || node >= self.table.len() {
            return None;
        }
        Some(self.inner.node_mut(node))
    }

    fn kind_name(&self) -> &'static str {
        "dyn"
    }

    fn layout(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let Dyn { inner, arena, .. } = self;
        let (istyle, states) = arena.parts();
        // The island's indices are its arena's: the same view `List` and
        // `Repeat` give their content (M41/T41.3).
        let frame = cx.changed;
        cx.changed = crate::invalidate::Changed::arena_view(frame, i);
        // Inside its own box (M97/T97.5, R-k-core-frame-2), as `List`.
        let own = crate::ops::within_own_size(limits, &style[i]);
        let size = inner.layout(cx, own, istyle, states, 0);
        cx.changed = frame;
        // A disabled island looks it (M97/T97.6), as `List`'s items.
        if style[i].disabled {
            crate::ops::fade_rows(states, istyle);
        }
        let size = crate::ops::resolve_self(limits, &style[i], size);
        st[i].constraints = limits;
        st[i].size = size;
        // Its opacity, for its parent's `ops::paint_child` (M63/T63.4).
        crate::ops::record_fade(st, i, &style[i]);
        size
    }

    /// **Measured from the island the frame laid out** — M94/T94.17,
    /// R-h-close-26, `List::probe`'s reason: the provided body is
    /// `layout`, which lays the island out into this node's own arena
    /// under the probe's box, where paint reads it. Its root's box as the
    /// frame left it, resolved against the probe's limits, writes nothing.
    #[cfg(feature = "observe")]
    fn probe(
        &mut self,
        _cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        _st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let content = if self.arena.is_empty() { Size::default() } else { self.arena.slice(0)[0].size };
        crate::ops::resolve_self(limits, &style[i], content)
    }

    fn place(&mut self, at: Point, _style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = at;
        let Dyn { inner, arena, .. } = self;
        let (istyle, states) = arena.parts();
        inner.place(at, istyle, states, 0);
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        // Same shape as `List`: the island's content may exceed the box
        // `resolve_self` gave it; `hit` stops at the box, so paint must.
        out.push_clip(crate::ops::rect_of(&st[i]));
        // Row 0 of this island's arena, for a deferral from inside it
        // (M85/T85.6) — `List::paint` says why.
        out.in_arena(Some((i as u32, 0)));
        crate::ops::paint_child(&*self.inner, self.arena.slice(0), 0, out);
        out.in_arena(None);
        out.pop_clip();
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<Hit> {
        if !crate::hit::contains(&st[i], x, y) {
            return None;
        }
        let inner = self.inner.hit(self.arena.slice(0), 0, x, y);
        Some(Hit {
            node: i as u32,
            inner: inner.map(|h| crate::hit::Inner { row: 0, node: h.node }),
            local: inner.map_or(Point { x: x - st[i].pos.x, y: y - st[i].pos.y }, |h| h.local),
        })
    }

    fn node(&self, _i: usize) -> &dyn Node {
        self
    }
    fn node_mut(&mut self, _i: usize) -> &mut dyn Node {
        self
    }

    #[cfg(feature = "a11y")]
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        id: u64,
        node: &mut accesskit::Node,
        extra: &mut Vec<(accesskit::NodeId, accesskit::Node)>,
    ) {
        // Row 0: a `Dyn` island has exactly one instance, so the row
        // field is unused rather than absent — one layout, one meaning.
        let id_of = |t: usize| crate::observe::instance_id(id, 0, t);
        crate::observe::emit_table(self.table, &*self.inner, self.arena.slice(0), &id_of, extra);
        node.push_child(accesskit::NodeId(id_of(0)));
    }
}

/// **Routes into the island** — M23.
///
/// This returned `None` unconditionally until the supertrait above
/// existed, and the comment explaining why was correct about the cause
/// and wrong about it being unavoidable: nothing can be forwarded to a
/// `Box<dyn Node>`, so the island boxes a `dyn NodeFor<S>` instead.
///
/// **The selector is unwrapped, as `List`'s and `Repeat`'s are** — M91,
/// R-core-pass-2. [`Dyn`]'s `hit` reports the content's node as `inner:
/// Some((0, k))`, and the pass hands that on with `i` naming the island.
/// This forwarded it unchanged, so the content was asked about its own
/// index 0 — its root — and a derived container answers `None` there: no
/// handler inside a multi-node island ran. A lone leaf ignores the
/// selector, which is why a one-button island worked.
#[cfg(feature = "alloc")]
impl<S> crate::event::Handlers<S> for Dyn<S> {
    fn handler(&self, sel: crate::event::NodeSel) -> Option<fn(&mut S, &crate::event::EventCtx)> {
        let (_, node) = sel.inner?;
        self.inner.handler_for(crate::event::NodeSel { i: node as usize, inner: None })
    }
}
