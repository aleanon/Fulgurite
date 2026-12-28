//! The [`Node`] and [`Widget`] traits, and the const splicing helpers
//! the derive uses.
//!
//! Two traits, split by what they can carry. [`Node`] holds the methods
//! and is object-safe, so a container can reach a child as `&mut dyn
//! Node`. [`Widget`] adds the associated consts — `NODE_COUNT`, `DEPTH`,
//! `SUB_TABLE` — which is exactly what a trait object cannot have. Every
//! widget implements both; the split is what lets compile-time facts and
//! runtime traversal coexist.
//!
//! Traversal is recursive descent: the vtable arrives with the child
//! reference, so there is no per-node kind lookup to pay. That replaced
//! a flat table walk over a static array of `fn` pointers, and was
//! measured 34–39% faster (`docs/results-traversal.md`).
//!
//! Code is emitted per widget *kind*, not per tree position — §4's trap
//! is avoided exactly as §5 intended, by the `&dyn` coercion rather than
//! by a table. `#[widget(fuse)]` emits the same bodies with static calls,
//! which is the monomorphization dial and nothing more.

// `alloc`, not the std prelude: this crate is `no_std` when the
// `std` feature is off (M13/T13.1).
// Only the accesskit `extra` arg needs it, and that is `a11y`-gated.
#[cfg(feature = "a11y")]
use alloc::vec::Vec;

use crate::desc::{Constraints, NodeDesc, NodeState, Point, Size};
use crate::cx::LayoutCx;
use crate::display::Painter;
use crate::style::{Seed, Style};
use crate::hit::Hit;

/// The object-safe half: everything traversal calls.
///
/// Split from [`Widget`] because associated consts are not
/// dyn-compatible, and children are reached as `&mut dyn Node`.
pub trait Node {
    /// Lay out this subtree under `limits`, writing into `st` from index
    /// `i`, and return this node's size.
    ///
    /// `&mut self` because each node is visited exactly once, which makes
    /// exclusive access free and lets stateful widgets (a repeater's
    /// window, a measure cache) mutate without interior mutability.
    ///
    /// `style` is the parallel computed-style array (plan M1), read for
    /// this node's `Length`s, padding, spacing and alignment.
    fn layout(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size;

    /// Position this subtree with its origin at `at`.
    ///
    /// `&mut self` for the same reason as `layout`: one visit per node,
    /// and a widget owning off-table geometry (a repeater's window) must
    /// write it without interior mutability.
    fn place(&mut self, at: Point, style: &[Style], st: &mut [NodeState], i: usize);

    /// Emit drawing commands into whatever the caller supplies.
    ///
    /// `&mut dyn Painter`, not `&mut DisplayList`, since M10a: a widget
    /// describes *what* to draw and does not name where it goes. A
    /// desktop host collects into a `DisplayList` (behind `alloc`); a host with
    /// no allocator implements [`crate::Painter`] on a rasteriser and
    /// no list is ever built. The renderer likewise never appears in a
    /// widget signature — it consumes the list afterwards.
    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter);

    /// Deepest node under `(x, y)`, or `None` if the point misses.
    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<Hit>;

    /// How many off-table arenas this node owns.
    ///
    /// Zero for everything in the table. A repeater owns one (its
    /// window), an `Either` owns two (one per branch), `List` and `Dyn`
    /// own one each. See [`crate::arena::ArenaMut`] for why the
    /// cross-cutting walks need to know.
    /// Behind `alloc`: the only implementors are `Repeat`, `List` and
    /// `Dyn`, which are the escape hatches T13.4 gates. A tree with no
    /// allocator has no off-table content to reach.
    #[cfg(feature = "alloc")]
    fn arena_count(&self) -> usize {
        0
    }

    /// Arena `a`, for a walk that must reach off-table content.
    #[cfg(feature = "alloc")]
    fn arena_mut(&mut self, _a: usize) -> Option<crate::arena::ArenaMut<'_>> {
        None
    }

    /// **Node `node` of arena row `row`, with that row's states** — the
    /// address a [`Hit::inner`](crate::hit::Hit) and a deferred overlay
    /// ([`Deferred`](crate::overlay::Deferred)) carry, resolved.
    ///
    /// `row` means what this node's `hit` puts in `Inner::row`: a
    /// `List`'s item index, a `Repeat`'s *data* row (through its ring,
    /// as its `Handlers` impl does — M44/T44.7), `0` for a `Dyn`. `None`
    /// for a row that is not materialized, a node past the template, or
    /// a node that owns no arena — the default, right for everything in
    /// the table. The overlay pass repaints and hit-tests a popup inside
    /// an arena through this (M85/T85.6).
    #[cfg(feature = "alloc")]
    fn arena_node(&self, row: u64, node: usize) -> Option<(&dyn Node, &[NodeState])> {
        let _ = (row, node);
        None
    }

    /// [`arena_node`](Self::arena_node), mutably and without the states:
    /// what the pass dismisses an overlay inside an arena through.
    #[cfg(feature = "alloc")]
    fn arena_node_mut(&mut self, row: u64, node: usize) -> Option<&mut dyn Node> {
        let _ = (row, node);
        None
    }

    /// **The rows this node's arena has materialized** — M102/T102.3
    /// (R-g-close-38): what the agent's per-frame audit walks so a
    /// finding inside a row template is reported, keyed with its row.
    /// `None`, the default, for a node that owns no arena. Behind
    /// `observe`, the only caller's feature, so a build without the agent
    /// carries neither this nor [`arena_row_stats`](Self::arena_row_stats).
    ///
    /// **A wrapper must not forward either**, unlike
    /// [`arena_count`](Self::arena_count), which `Select`, `ContextMenu`
    /// and `DataGrid` forward for the sheet lint: the arena's owner is a
    /// main-table node of its own, and the audit asks every one, so a
    /// forwarding wrapper would report each row twice (the injection that
    /// showed it: `fulgurite-agent`'s `tests/lint.rs`,
    /// `a_row_nobody_wired_is_found_with_its_row`).
    #[cfg(feature = "observe")]
    fn arena_rows(&self) -> Option<crate::arena::Rows<'_>> {
        None
    }

    /// **Materialized data row `row`'s nodes, for the audit** —
    /// M102/T102.3: [`stats_walk`](Self::stats_walk) over the row, so `f`
    /// is called once per row node in table order with its index, its
    /// object's node count and its [`stats`](Self::stats). `false` when
    /// `row` is not materialized.
    ///
    /// **Not a `&dyn Node` per row node** (M102/T102.20). T102.3 first
    /// answered [`arena_node`](Self::arena_node)'s shape without its
    /// `DEFERS` guard, and coercing a row to `&dyn Node` in a reachable
    /// branch built the row widget's vtable: `List::paint` then called
    /// `Label::paint` out of line in every `observe` build, which is
    /// exactly what `just observe-inlining` (M35) refuses. The walk
    /// reaches the row statically, as [`observe_walk`](Self::observe_walk)
    /// does.
    #[cfg(feature = "observe")]
    fn arena_row_stats(&self, row: u64, f: &mut dyn FnMut(usize, usize, &crate::desc::NodeStats)) -> bool {
        let _ = (row, f);
        false
    }

    /// **Materialized data row `row`'s root dynamic classes**, as a
    /// style-row index — M104 (GitHub #8): the bits
    /// [`StyleRows::for_bits`](crate::arena::StyleRows::for_bits) takes, so
    /// the agent's per-row audit reads the style row that styles the row
    /// (a class rule that hides a row's node hides it from the audit too)
    /// rather than the template's. `0`, the default, for an owner whose
    /// rows carry no classes and for a row that is not materialized; a
    /// wrapper must not forward it, as [`arena_rows`](Self::arena_rows).
    #[cfg(feature = "observe")]
    fn arena_row_classes(&self, row: u64) -> u8 {
        let _ = row;
        0
    }

    /// **This subtree's [`stats`](Self::stats), node by node** —
    /// M102/T102.20, `observe` only: `f(k, count, stats)` for each of
    /// the subtree's `len` nodes in table order, `count` being the
    /// object's [`node_count`](Self::node_count) that answers `k` (a
    /// stand-in for a branch that is not laid out answers with a larger
    /// subtree, as [`node`](Self::node) does).
    ///
    /// **Provided, with the fallback in the default body**, for
    /// [`observe_walk`](Self::observe_walk)'s reason: the default reaches
    /// each node as `&dyn Node`, and a default body is compiled only for
    /// the types that use it. The leaf macro and the struct derive
    /// override it and call their fields statically, so a derived row in
    /// a `List` or `Repeat` is never coerced for the audit's sake.
    #[cfg(feature = "observe")]
    fn stats_walk(&self, len: usize, f: &mut dyn FnMut(usize, usize, &crate::desc::NodeStats)) {
        for k in 0..len {
            let n = self.node(k);
            let mut s = crate::desc::NodeStats::default();
            n.stats(&mut s);
            f(k, n.node_count(), &s);
        }
    }

    /// This kind's own style defaults, before any rule applies.
    ///
    /// **Must depend only on the type, never on `self`'s current
    /// state.** The cascade calls this when a stylesheet is set, not per
    /// frame, and the arena containers snapshot it once per template —
    /// so a state-dependent answer is frozen at whatever the state
    /// happened to be, and never revisited. `Option::defaults` returned
    /// `Style::default()` while `None`, which meant an `Option` empty at
    /// construction had its slot styled `Shrink` permanently: setting it
    /// to `Some(Spacer)` later laid the spacer out at 0x0 instead of
    /// filling, with nothing to indicate why.
    ///
    /// Runtime state belongs in `layout` — which runs every frame — not
    /// here. `Option` hides its subtree when empty; that is the same
    /// information expressed where it can change.
    /// `docs/plan-review-fixes.md` F3.2.
    fn defaults(&self) -> Style {
        Style::default()
    }

    /// This widget kind's name, for agent selectors and diagnostics.
    /// Replaces the name field the old per-kind ops table carried.
    fn kind_name(&self) -> &'static str {
        "widget"
    }

    /// The widget at table index `i` of this subtree (`i == 0` is self).
    /// Index addressing for the observability surface only.
    fn node(&self, i: usize) -> &dyn Node;

    /// Mutable counterpart, for tools that must call `layout` on a single
    /// node (the audit's intrinsic probe).
    fn node_mut(&mut self, i: usize) -> &mut dyn Node;

    /// Handle an event addressed to this node, returning whether it was
    /// consumed (C3, C4 of `docs/text-and-scrolling-decisions.md`).
    ///
    /// The seam a widget edits *itself* through. `Handlers` carries the
    /// application's `fn(&mut S, &EventCtx)` — the click that changes
    /// app state — and cannot reach widget state, because from `&mut S`
    /// a widget is only reachable as `&mut dyn Node`. That is why a
    /// scroller could not consume a wheel event and a text field could
    /// not accept a keystroke, however well the events were routed.
    ///
    /// `dispatch` offers the event to each node on the chain, deepest
    /// first, and stops at the first `true`. **The `bool` is what makes
    /// scroll chaining work** (C4): a scroller at its end returns
    /// `false` and the event continues to its parent, which is what
    /// "nested scrollers, at my end take it" means. Returning `true`
    /// from a node that did nothing silently swallows input.
    ///
    /// Runs *before* the application's activation handler, so a widget
    /// may claim a key the app would otherwise treat as a click.
    fn on_event(&mut self, ev: &crate::event::Event, cx: &crate::event::EventCtx) -> bool {
        let _ = (ev, cx);
        false
    }

    /// This node's selected text, if it has one — `docs/plan-desktop.md`
    /// T14.5.
    ///
    /// What a copy asks the focused node for. `None` is both "I have no
    /// selection" and "I am not the kind of thing that has one", and a
    /// caller cannot tell them apart because it does not need to: there
    /// is nothing to copy either way.
    ///
    /// A borrowed `&str`, so the core never allocates to answer. The
    /// *host* owns the copy into a clipboard, because a clipboard is a
    /// platform, and this crate has no platform.
    fn selection(&self) -> Option<&str> {
        None
    }

    /// Close whatever this node has open, if anything —
    /// `docs/plan-capabilities.md` T15.1.
    ///
    /// Returns whether it closed something, so a caller knows whether
    /// to redraw. `false` from a node with nothing to close, which is
    /// what lets `dispatch_overlaid` offer dismissal to every open
    /// overlay without asking what kind of thing each one is.
    ///
    /// **This is the answer to the one input case `dispatch` could not
    /// express**: a click outside every node. It reaches no widget, so
    /// no widget can react to it; the pass has to.
    fn dismiss(&mut self) -> bool {
        false
    }

    /// Whether a press outside this overlay, which dismisses it, is
    /// **consumed** — M33/T33.3.
    ///
    /// `true` for a menu or a modal: the click that closes a dropdown
    /// must not also press what is under it (`tests/dismiss_click.rs`).
    /// `false` for a *passive* overlay — a tooltip — whose dismissal must
    /// not take the press from the control it was describing. Asked of
    /// the overlay node itself, by its own index, so this is a leaf's
    /// answer and never a wrapper's to forward.
    fn dismissal_consumes_press(&self) -> bool {
        true
    }

    /// **The group of openers this overlay belongs to** — M104/T104.18
    /// (GitHub #22). `0`, the default, is no group.
    ///
    /// A press outside an open overlay that consumes its press
    /// ([`dismissal_consumes_press`](Self::dismissal_consumes_press))
    /// closes it and goes no further, so moving from one menu to the next
    /// took two presses. When this overlay answers a group `g` and the
    /// press lands inside the parent of **another** main-table overlay
    /// answering `g` (its opener sits beside it there, as a `Select`'s
    /// trigger does), the press closes this one and is then dispatched as
    /// if nothing had been open, so that opener opens the other in one
    /// press. The nearest ancestor of the press holding a member decides:
    /// this overlay alone there is a press on its own opener, consumed as
    /// before, so it only closes; this overlay *and* another there is
    /// ambiguous and consumed too. Asked of the overlay node
    /// itself, by its own index, as `dismissal_consumes_press` is: a
    /// leaf's answer, never a wrapper's to forward. Not for an overlay in
    /// an arena, or a press that lands in one (`pass::dismiss_outside`).
    fn dismissal_group(&self) -> u8 {
        0
    }

    /// Whether this node **owns the arrow keys** while it has focus —
    /// M44/T44.1 (`docs/plan-input-semantics.md` §2.1).
    ///
    /// `false` by default: an arrow on a focused control moves focus
    /// within its parent's group of focusable children, which is what a
    /// radio group, a toolbar or a menu row wants (T15.6). `true` for a
    /// widget that *uses* arrows — a text field's caret, a slider's
    /// value, a divider's position — and then the group rule does not run
    /// at all, whether or not the widget consumes the key. That is the
    /// platform convention: an arrow never leaves a text field, even from
    /// its first character or its first line; Tab and Shift+Tab do.
    ///
    /// Asked of the node at the focused index, like
    /// [`dismissal_consumes_press`](Node::dismissal_consumes_press), so it
    /// is a **leaf's answer and never a wrapper's to forward**. The one
    /// trap is a composite whose `node(i)` resolves to *itself* for an
    /// inner field's index — `NumberInput` does — which must answer for
    /// the field it wraps.
    fn owns_arrows(&self) -> bool {
        false
    }

    /// A number that changes whenever the **items** this node's rows
    /// stand for may have changed — M44/T44.2
    /// (`docs/plan-input-semantics.md` §2.2).
    ///
    /// A click is a press and a release on the same logical item. For a
    /// node without rows that is "the same node"; for a virtualizer a row
    /// index is only an index, and an insertion between press and release
    /// puts a different item under a pointer that never moved. The pass
    /// latches this at the press and compares it at the release, and a
    /// mismatch cancels the click. `0` by default, so every non-repeater
    /// keeps plain `(node, row)` semantics. Asked of the hit's table node,
    /// which for a row is the virtualizer itself.
    fn row_generation(&self) -> u64 {
        0
    }

    /// The pointer shape over template node `inner.node` of one of this
    /// node's rows — M44/T44.8.
    ///
    /// A row is not in the main table, so the host's style array has no
    /// entry for a `Button` inside a list row, and the cursor over it read
    /// as the list's own (R15-F7). `None` by default; a virtualizer
    /// answers from its rows' resolved styles. Asked of the hit's table
    /// node, like [`row_generation`](Node::row_generation).
    fn inner_cursor(&self, _inner: crate::hit::Inner) -> Option<crate::style::Cursor> {
        None
    }

    /// Whether this overlay is **modal**: Tab is trapped inside it —
    /// M44/T44.9 (`docs/plan-input-semantics.md` §2.3) — and so is an
    /// assistive technology's [`Event::Action`](crate::event::Event::Action)
    /// (M97/T97.1).
    ///
    /// `false` by default. A modal answers `true` (`Veil`, and a `Popup`
    /// whose `modal` field is set); a menu answers `false` and is
    /// dismissed by Tab; a passive overlay — one whose
    /// [`dismissal_consumes_press`](Node::dismissal_consumes_press) is
    /// `false`, a tooltip — lets Tab through. Asked of the overlay node
    /// itself, like that method, so it is a leaf's answer and never a
    /// wrapper's to forward.
    fn is_modal(&self) -> bool {
        false
    }

    /// The row the keyboard has made **active**, if this node keeps one —
    /// M44/T44.10 (`docs/plan-input-semantics.md`).
    ///
    /// Enter or Space on a focused node that answers `Some` activates that
    /// row's handler: the pass builds the selection with the row's part
    /// and sets `ctx.row`, exactly as a click on the row would. `None` by
    /// default; a virtualizer that keeps an active row answers it.
    fn active_row(&self) -> Option<crate::hit::Inner> {
        None
    }

    /// The row a key activation should reach instead of the focused node —
    /// M57/B21 — as `(repeater's table index, row, template node)`.
    ///
    /// For a widget whose choices are virtual rows the keyboard cannot
    /// focus: a `Select` walks a highlight with the arrows, and Enter on its
    /// trigger must run the highlighted row's handler, not the trigger's.
    /// `i` is this node's own table index. `None` by default.
    fn activation_redirect(&self, i: usize) -> Option<(u32, u64, u32)> {
        let _ = i;
        None
    }

    /// **A handler to run for an event this node just consumed** —
    /// M84/T84.8 (`docs/plan-images-in-motion.md`, "What building found"),
    /// as `(k, action)`: node `i + k` of this node's own subtree, and the
    /// [`Action`](crate::event::Action) its handler is handed.
    ///
    /// A handler runs only on activation — a click's release, Enter,
    /// Space, a reader's default action — and a captured release activates
    /// nothing, so a controlled widget whose *gesture* produces a value the
    /// application owns had no way to hand it over: a video's seek track
    /// computes a fraction on a press and through a drag, and only the
    /// widget knows its track's width. After `on_event` answers `true`, in
    /// the ordinary walk and under pointer capture, the pass takes this
    /// once; `Some` runs that node's handler with
    /// `ctx.event = Event::Action { node, action }` and `ctx.node` set to
    /// it, and the handler reads the value from `ctx.event`. Taking clears
    /// it. `None` by default, which costs every other node one call per
    /// consumed event.
    ///
    /// **Behind `std`**, with the other routes deferred work takes
    /// (`App::outbox`, `App::subscriptions`): the one widget that needs it,
    /// `Video`, is a `std` widget, and the firmware — which dispatches
    /// presses and takes no `std` — links none of it (Δ 0 B on all four
    /// binaries, `docs/results-images.md` T84.8).
    #[cfg(feature = "std")]
    fn take_action(&mut self) -> Option<(u32, crate::event::Action)> {
        None
    }

    /// **The menu entry this node just chose, taken once** — M90/T90.4
    /// (`docs/plan-desktop-integration.md`, "A menu is data"): the chosen
    /// [`MenuEntry::id`](crate::menu::MenuEntry::id), or `None`.
    ///
    /// A drawn menu's row list answers it after the release or the Enter
    /// that chose a row; taking clears it, so one choice runs the
    /// application's hook once — the shape of `Chooser::take_chosen`. The
    /// host asks it of each node that **consumed** the event, by table
    /// index, right after that event — the row list itself, a leaf — so
    /// no wrapper forwards it and the provided-method trap (a default
    /// that acts on the wrapper instead) does not apply. On a `Consumed`
    /// overflow the host walks the table once instead. **Asked only when
    /// the program installed a menu hook** (`Program::on_menu`), so an
    /// application without one pays nothing per event (K90b).
    ///
    /// `None` by default, the documented degraded answer of a query hook,
    /// like [`dismiss`](Node::dismiss)'s `false`. Behind `std`, as
    /// [`take_action`](Node::take_action) is, so the firmware's vtables do
    /// not grow.
    #[cfg(feature = "std")]
    fn take_menu(&mut self) -> Option<u32> {
        None
    }

    /// How far this node's content is scrolled from its top, for a node
    /// that scrolls; `None` for one that does not — M57/B40.
    ///
    /// Asked by a parent that must act only at the top of what it holds: a
    /// pull-to-refresh pulled on every downward wheel, so inside a list it
    /// would have taken every scroll (`docs/widget-audit.md`,
    /// PullToRefresh). `ScrollView` and `Repeat` answer.
    fn scroll_offset(&self) -> Option<f32> {
        None
    }

    /// Whether a press **outside** this overlay dismisses it — M57/A13.
    ///
    /// `dismiss` answers two requests: Escape, and a press outside every
    /// open overlay. A menu wants both. A veil claims its whole box through
    /// `hit` — a press inside it is on the scrim or the panel — so a press
    /// outside that box never reached it, and must not ask it to close:
    /// the widget drive caught a showcase modal requesting dismissal for a
    /// click on the stage beside it. `false` makes Escape the only way
    /// the pass dismisses this node.
    fn dismissed_by_outside_press(&self) -> bool {
        true
    }

    /// Whether moving focus onto this node by an arrow key also
    /// activates it — M57/B13. A radio: the arrows in a radio group move
    /// the *selection*, as on every desktop, where they only moved focus
    /// and left the choice behind (`docs/widget-audit.md`, Radio).
    /// `false` by default; Tab never activates.
    fn selects_on_focus(&self) -> bool {
        false
    }

    /// **This node's widget states**, for a stylesheet's `:checked`,
    /// `:unchecked`, `:expanded` and `:collapsed` — M62/T62.7b
    /// (`docs/lss-selectors-decision.md` §3.3). Within
    /// [`StateSet::WIDGET`](crate::style::StateSet::WIDGET); empty by
    /// default, which matches none of them.
    ///
    /// **One source for the cascade and the agent**: a widget that
    /// overrides this publishes `toggled` and `expanded` from it
    /// (`fulgurite::observe::publish_style_state`), so a screen reader and
    /// a stylesheet cannot be told two different things.
    ///
    /// Asked by **table index** (`tree.node(i)`), of a node a widget-state
    /// rule names, never of the tree: it is a leaf's answer and never a
    /// wrapper's to forward — an `Option` around a toggle resolves to the
    /// toggle. The trap is a composite whose `node(i)` resolves to itself
    /// for an inner index (a `Picker`'s trigger), which then answers with
    /// the composite's state. Not behind `observe`: the cascade reads it in
    /// every build with `alloc` (`style::WidgetStates`).
    fn style_state(&self) -> crate::style::StateSet {
        crate::style::StateSet::NONE
    }

    /// The cursor at `local` (from this node's origin), where it depends
    /// on the point — M57/B48. A pane grid shows a column-resize cursor
    /// over its vertical divider and a row-resize one over the others;
    /// a style has one cursor per node. `None`, the default, leaves the
    /// style's.
    fn cursor_at(&self, local: crate::desc::Point) -> Option<crate::style::Cursor> {
        let _ = local;
        None
    }

    /// Whether a press at `local` (from this node's origin) is this
    /// node's to take, **for a node that is not focusable** — M100/T100.4
    /// (R-o-widgets-other-2). A focusable node takes a press by being
    /// focusable; this is for the parts that take one without: a
    /// scroller's bar. `false`, the default, is a node that never
    /// consumes a `PointerDown` itself.
    ///
    /// Read by [`crate::hit::claims_press`], which a container whose own
    /// hit target overlaps its children's (a split's grab margin) asks
    /// before taking a point from them. Asked by table index, of the leaf
    /// (as `cursor_at` is): never a wrapper's to forward. The catalogue
    /// holds it to what dispatch does (`split_yield.rs`): every press
    /// point a `PointerDown` is handled at is claimed, and no point this
    /// answers `true` at goes unhandled.
    fn takes_press(&self, local: crate::desc::Point) -> bool {
        let _ = local;
        false
    }

    /// One step of an input-method composition (T14.8).
    ///
    /// `false` from a node that does not edit text, which is what lets
    /// `Host::compose` route to the focused node without asking what
    /// kind of thing it is.
    ///
    /// **The answer is also the mark** (M41/T41.1): `Host::compose`
    /// marks this node's subtree when it returns `true`, and nothing
    /// otherwise. A node that changes and answers `false` is laid out
    /// only by a frame something else marked, so under `Boundaries` it
    /// paints stale.
    fn compose(&mut self, c: crate::event::Composition<'_>) -> bool {
        let _ = c;
        false
    }

    /// Take a pasted string **whole**, as one edit — M45/T45.7.
    ///
    /// `Some(n)` from a node that edits text, where `n` is how many
    /// characters it **kept** — its own newline policy applied (a
    /// multi-line editor normalises line endings and keeps them, a
    /// single-line one strips them) and whatever its storage refused left
    /// out. `None` from anything else, and `Host::paste_with` then falls
    /// back to delivering the string as typing, one event per character
    /// with each line ending as an Enter press and release, so a custom
    /// widget keeps working. A line ending reaches a node only once it has
    /// a caret or has taken a character of the paste (M94/T94.7): a
    /// `Button` is not activated by a pasted newline.
    ///
    /// Asked of `node_mut(i)` at the focused index, which resolves to the
    /// widget that owns the index — so a composite whose editable part is
    /// a node of its own (`SearchField`, `Combobox`, `RichTextEditor`)
    /// needs nothing. **A wrapper that shares its child's index must
    /// forward this**, as it forwards `compose`, `selection` and
    /// [`Node::caret_rect`]: the provided `None` is right for a leaf and
    /// wrong for a wrapper, which would silently turn every paste into it
    /// back into typing (`NumberInput`'s shape, R10-F13 and R10-F15).
    ///
    /// **The answer is also the mark**, as for `compose`: `Some(n)` with
    /// `n > 0` marks this node's subtree.
    fn paste(&mut self, text: &str) -> Option<usize> {
        let _ = text;
        None
    }

    /// Where this node's caret is, in **logical** window coordinates
    /// (`[x0, y0, x1, y1]`) — M80/T80.5 (`docs/plan-text-fit.md`). What an
    /// input method's candidate window is placed beside:
    /// `Host::caret_rect` asks the focused index and scales the answer to
    /// physical pixels, and the window passes it to the platform.
    ///
    /// `None` from a node with no caret: anything that does not edit
    /// text, and an editor that is read-only (it paints no caret). The
    /// rect is the one `paint` draws the caret in, **scroll offset
    /// included**: a full field's caret is where it shows, not where it
    /// would be in the unscrolled run.
    ///
    /// Asked at the focused index, so the rule is [`Node::paste`]'s: a
    /// composite whose editable part is a node of its own (`SearchField`,
    /// `Combobox`, `RichTextEditor`) needs nothing, and **a wrapper that
    /// shares its child's index must forward this** (`NumberInput` does).
    /// The provided `None` on such a wrapper would put every candidate
    /// window at the window's origin while composition itself still
    /// worked.
    fn caret_rect(&self, st: &[NodeState], i: usize) -> Option<crate::display::Rect> {
        let _ = (st, i);
        None
    }

    /// **What of this node a keyboard user must see**, in window
    /// coordinates — M95/T95.8 (`docs/reveal-decision.md`).
    ///
    /// Asked by the pass when keyboard focus reaches this node, or when it
    /// takes a key or an action while focused; the answer is offered as
    /// [`Event::Reveal`](crate::event::Event::Reveal) to this node and then
    /// to every ancestor, so each scroller around it brings it into view.
    /// `None`, the provided answer, means the node's box with its focus
    /// ring ([`crate::ops::ring_rect`]). A row list answers its keyboard
    /// row, from the last layout and the row its key just moved to.
    ///
    /// `None` rather than the box as the provided body because a provided
    /// method that reads the state array is copied into every implementing
    /// type of a firmware ([`crate::ops::clips_at`]). Asked at the
    /// focused index, so **a wrapper that shares its child's index and
    /// whose child answers must forward it**, as [`Node::caret_rect`].
    fn reveal_rect(&self, st: &[NodeState], i: usize) -> Option<crate::display::Rect> {
        let _ = (st, i);
        None
    }

    /// Whether this node derives how much of its content to materialize
    /// from the constraints it is given.
    ///
    /// `Repeat` does; nothing else does. It exists so
    /// `ScrollView` can refuse to contain
    /// one (A7 of `docs/text-and-scrolling-decisions.md`): a scroller
    /// hands its content the viewport, a `Repeat` reads that as "show
    /// this much", and a repeater inside a scroller therefore shows a
    /// viewport's worth *of the scroller's* — the two disagree about who
    /// is windowing. A `Repeat` is already a scroller.
    ///
    /// Not behind `observe`, deliberately: it guards an invariant, and
    /// an invariant that only holds in dev builds is not one.
    fn virtualizes(&self) -> bool {
        false
    }

    /// Whether this container places its children **on top of each
    /// other** rather than beside them — M11/T11.6.
    ///
    /// The audit's `W1004` (sibling overlap) exists because overlapping
    /// siblings are normally a layout bug. In a `stack` they are the
    /// entire point, so a code that fired on every stack would be noise,
    /// and noise is how a diagnostic stops being read. This is the
    /// distinction, declared by the container rather than guessed from
    /// the geometry — geometry cannot tell an intended overlap from an
    /// accidental one.
    ///
    /// Answered by `#[widget(stack)]`'s generated impl and by nothing
    /// else. Not behind `observe`: a lint that only exists in dev builds
    /// still has to agree with a release build about what the tree is.
    fn overlaps_children(&self) -> bool {
        false
    }

    /// Whether this node **clips what it contains to its own rect** —
    /// M55/T55.6 (R16-F1), **by its type**. A derived container styled
    /// `overflow: clip` (M64/T64.11) clips by its state, which a type
    /// cannot know: ask [`crate::ops::clips_at`], which answers both, and
    /// which the audit, the visibility pass and the agent's damage ask.
    ///
    /// A scroller's content runs past its box on purpose: the rows below
    /// the fold are laid out below it and clipped, and scrolling reaches
    /// them. The audit's `W1002` (a node entirely outside the frame) used
    /// to compare every node with the *root*, so it fired on exactly
    /// those rows; it compares with the nearest ancestor that answers
    /// `true` here instead, and a node outside that is scrolled-out
    /// content, not a misplaced one. `ScrollView`, `Repeat`, `List` and
    /// `Dyn` answer it — each pushes a clip of its own rect in `paint`,
    /// which the audit cannot see. A derived container styled `overflow:
    /// clip` does **not** answer it; [`crate::ops::clips_at`] adds it.
    ///
    /// **Provided, default `false`, and right that way for a wrapper**,
    /// for the reason [`Node::overlaps_children`] is: it is asked of each
    /// node by its own table index, so a wrapper is asked about itself
    /// and the scroller inside it about itself. Not behind `observe`: a
    /// lint must agree with a release build about what the tree is.
    fn clips_children(&self) -> bool {
        false
    }

    /// Whether this node places its content **out of flow** — beside or
    /// over an anchor, not inside its own box — M55 (the Tooltip
    /// regression T55.6 shipped).
    ///
    /// A `Popup` measures its content and reports zero size for itself,
    /// so opening one moves nothing; its content is then placed below,
    /// above or over the anchor and painted in the overlay phase. Every
    /// open popup's content therefore lies outside its parent's
    /// zero-sized rect by design, and the audit's `W1003` (a child escaping
    /// a parent that does not clip) fired on every open tooltip and menu
    /// until this existed. Answered by `Popup`, provided `false`, for the
    /// reason [`Node::overlaps_children`] is.
    fn floats_children(&self) -> bool {
        false
    }

    /// Whether this node's content is **deliberately absent** right now —
    /// a closed popup.
    ///
    /// The audit's `W1001` reports a leaf with content and no box, which
    /// is what a parent that squeezed its child to nothing produces. A
    /// closed popup produces the same geometry on purpose, and geometry
    /// cannot tell the two apart — so every closed chooser, picker and
    /// select reported its list as "present in the tree, absent on
    /// screen", all the time, and the drive only ever compared a finding
    /// with itself (M57, found by a combobox action whose list changed
    /// length while closed). Declared by the node, as
    /// [`Node::overlaps_children`] is for `W1004`. Asked of the node at
    /// its own index, so a wrapper never forwards it. Not behind
    /// `observe`, for the same reason as that one.
    fn content_absent(&self) -> bool {
        false
    }

    /// Whether this node **takes a place in its parent's flow** this
    /// frame — a gap, a `Fill` or `Flexible` portion, a line or grid slot
    /// — M104/T104.0 (GitHub #6, #7, #10).
    ///
    /// A derived row, column or flow counts its children's gaps and
    /// portions *before* it lays them out, and [`crate::ops::takes_space`]
    /// reads only the cascaded `visible` flag. A node that hides itself
    /// inside its own `layout` was counted and then laid out at zero, so
    /// its share and its gap stayed empty on screen: an `Option` that is
    /// `None`, a closed `Veil` (`Modal`, `Sheet`, `Drawer`), a hidden
    /// `Toast`, and a `Popup`, which is out of flow whether open or not.
    /// Those answer `false` here, and the parent asks before it counts
    /// (`ops::in_flow`, which the derive's every counting site reads).
    ///
    /// **Provided, `true`, and right for any node with a box of its own**,
    /// which is every node but one that is laid out as exactly what it
    /// holds. Those must **forward** — `Option` (it shares its index with
    /// what it holds), `Either` (it is its shown branch's box), `Tooltip`
    /// and `ContextMenu` (each is its content's box). A derived enum is
    /// not one: it resolves a box of its own from its width and height
    /// (`Fill` across by default), so an enum over an absent variant still
    /// takes its place, as an empty derived column does. That is the rule that a
    /// provided method is wrong for a wrapper (AGENT.md, `Deferring`), and
    /// it is held by behaviour rather than spelling:
    /// `fulgurite-shell/tests/wrapper_contract.rs`'s
    /// `every_wrapper_answers_in_flow_as_its_box_does` puts a `None` in
    /// every slotted wrapper and asks that a wrapper left with no area
    /// answer `false` and one left with an area answer `true`. Required
    /// would have been one more line in each of the 97 `impl Node`s, all
    /// but seven of them answering `true`.
    ///
    /// Not behind `observe`: it decides layout.
    #[inline]
    fn in_flow(&self) -> bool {
        true
    }

    /// The agent's audit asking for this node's natural size, under a
    /// million-pixel box. The provided body is `layout`.
    ///
    /// **A probe may not change what the next paint draws.** Since
    /// M57/A3 the audit lays the node out again under its real limits
    /// straight after probing, which restores any cache that is a
    /// function of the limits — so a widget needs no override just
    /// because it caches (`docs/widget-audit.md` X1 was five widgets
    /// that did). Override it only where layout itself would decide
    /// something a probe must not, as `Repeat` does with its scroll
    /// clamp (T27.10).
    ///
    /// **Why the rule exists.** The audit probes every leaf twice per
    /// frame, at 1e6 and 2e6 px. Through `layout`, that left a `Label`'s
    /// memo keyed on the probe's constraints, so it missed on every later
    /// frame (`docs/plan-review-fixes.md` F2.1); a scrolled `TextInput`
    /// reset to zero under the probe's box and `Boundaries` painted it
    /// (M41/T41.4, R1-F5); M41/T41.7 found the class in five more widgets.
    /// A **wrapper** must forward this to the widget it wraps: the
    /// provided body lays the inner widget out instead of probing it,
    /// which is the rule that a provided method is wrong for a wrapper.
    /// `audit_is_inert.rs`'s sweep probes every leaf of a tree holding
    /// every kind both framework crates ship (held to the kinds read from
    /// the source since M94/T94.17), with a measurer unlike the layout's,
    /// and compares each leaf's paint before and after.
    #[cfg(feature = "observe")]
    fn probe(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        self.layout(cx, limits, style, st, i)
    }

    /// **This node's accessibility entry** — what a screen reader and the
    /// agent are told. Behind `a11y` since M54/T54.1, which `observe`
    /// implies: a release application can carry the screen-reader tree
    /// without the agent's dev surface.
    #[cfg(feature = "a11y")]
    #[allow(unused_variables)]
    fn observe(
        &self,
        st: &[NodeState],
        i: usize,
        id: u64,
        node: &mut accesskit::Node,
        extra: &mut Vec<(accesskit::NodeId, accesskit::Node)>,
    ) {
    }

    /// **This subtree's accessibility entries** — M35/T35.1
    /// (`docs/plan-observe-cost.md`).
    ///
    /// The default walks `table` through [`Node::node`], which is correct
    /// for any widget and only slower for a type used as a repeated row.
    /// `leaf_common!` and the `StaticTree` derive override it with a walk
    /// that calls each widget's `observe` statically, so a `List`'s or
    /// `Repeat`'s row widget is never coerced to `&dyn Node` and stays
    /// inlinable with `observe` compiled in. `table` is this subtree's
    /// own; indices are local, and `id_of` maps them.
    ///
    /// **Provided, not required**, unlike the plan's first answer: a
    /// provided default that *dropped* a wrapper's children would be
    /// wrong, and this one drops nothing. **And the fallback lives here,
    /// not in the caller**: a caller that coerced in a branch dead for
    /// every widget with a walk still kept `Label::paint` address-taken
    /// (`just observe-inlining`). A default body is compiled only for the
    /// types that use it.
    #[cfg(feature = "a11y")]
    fn observe_walk(
        &self,
        table: &[crate::desc::NodeDesc],
        st: &[NodeState],
        id_of: &dyn Fn(usize) -> u64,
        out: &mut Vec<(accesskit::NodeId, accesskit::Node)>,
    ) {
        for i in 0..table.len() {
            crate::observe::emit_node(table, st, i, id_of, out, |n, o| {
                self.node(i).observe(st, i, id_of(i), n, o)
            });
        }
    }

    /// **This object's own node count** — `Self::NODE_COUNT`, answered
    /// dynamically (M48/T48.7, `docs/plan-agent-truth.md` §2.3).
    ///
    /// The agent tells a stand-in from a live node by structure: `node(i)`
    /// answers with the nearest enclosing container for an index inside a
    /// branch that is not laid out, and a container's subtree is always
    /// *larger* than the table's subtree at `i`, while a live node's object
    /// has exactly the table's. That needs each object's count, and `Node`
    /// is object-safe, so it cannot name `Self::NODE_COUNT` itself.
    ///
    /// **Required, not provided**: no default can be right, because a
    /// guessed default is the provided-method trap `Deferring` fell into.
    /// Write [`node_count!`](crate::node_count) in a hand-written impl —
    /// it names no child, so it cannot be forwarded wrongly;
    /// `leaf_common!` and the derive emit it.
    ///
    /// **Required in every build** since M92/T92.23 (R-g-feat-4), though
    /// only the agent calls it. While it existed only under `observe`, a
    /// hand-written impl without the line built in a default graph and
    /// failed with E0046 in any graph that turned the agent on, so the
    /// feature did not add: it reshaped the trait under a crate that had
    /// not asked. Its cost where nothing calls it is
    /// `docs/results-embedded.md`'s ("`node_count` in every build").
    fn node_count(&self) -> usize;

    /// Cheap scalar introspection for the per-frame audit.
    #[cfg(feature = "observe")]
    #[allow(unused_variables)]
    fn stats(&self, out: &mut crate::desc::NodeStats) {}}

/// **A widget's accessible name, stored only where something can read
/// it** — M92/T92.23 (R-g-widgets-8).
///
/// A name when the core is built with `a11y`, and a zero-sized type
/// otherwise: a firmware's `Ui` is a const-asserted size and nobody can
/// read it aloud, so it does not carry one. The type is the same in both
/// builds, so a widget declares one **private** field of it and offers
/// `set_label` and `label` in every build.
///
/// **Built at run time as well as at compile time** — M104/T104.15
/// (GitHub #19). It held a `&'static str`, so a dialog whose title is
/// built from data ("Start the workflow Release?") could only be named
/// by a fixed phrase per kind of dialog. Under `a11y` it is a
/// `Cow<'static, str>`: a literal is borrowed as before, and a `String`
/// is kept ([`From<String>`](#impl-From%3CString%3E-for-SpokenName)).
/// Every widget's `set_label` takes `impl Into<SpokenName>`, so both
/// spellings reach every one. It is no longer `Copy`; a setter that names
/// an inner part as well clones it.
///
/// Before M92 the widgets declared `#[cfg(feature = "a11y")] pub label:
/// &'static str` beside their other public fields, on a feature of the
/// widget crate's own. A struct literal, or a read of the field, that
/// compiled in one graph stopped compiling when anything in another
/// turned that feature on, so the feature did not add.
///
/// ```
/// use fulgurite::widget::SpokenName;
/// let n = SpokenName::new("Volume");
/// // The name where the core has `a11y`, the empty string where it has not.
/// assert_eq!(n.get(), if fulgurite::A11Y { "Volume" } else { "" });
/// assert_eq!(SpokenName::NONE.get(), "");
/// // Built at run time.
/// let title = format!("Start the workflow {}?", "Release");
/// let n = SpokenName::from(title);
/// assert_eq!(n.get(), if fulgurite::A11Y { "Start the workflow Release?" } else { "" });
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpokenName(#[cfg(feature = "a11y")] alloc::borrow::Cow<'static, str>);

impl SpokenName {
    /// No name: what a control that shows its own text needs.
    pub const NONE: Self = Self::new("");

    /// `name`, kept where the core has `a11y` and dropped where it has not.
    #[allow(unused_variables)]
    pub const fn new(name: &'static str) -> Self {
        SpokenName(
            #[cfg(feature = "a11y")]
            alloc::borrow::Cow::Borrowed(name),
        )
    }

    /// The name, or the empty string: when none was set, and in every
    /// build without the core's `a11y`.
    pub fn get(&self) -> &str {
        #[cfg(feature = "a11y")]
        {
            &self.0
        }
        #[cfg(not(feature = "a11y"))]
        {
            ""
        }
    }
}

impl From<&'static str> for SpokenName {
    fn from(name: &'static str) -> Self {
        Self::new(name)
    }
}

/// A name built at run time — M104/T104.15. Kept where the core has
/// `a11y`, dropped (and its buffer freed) where it has not.
#[cfg(feature = "alloc")]
impl From<alloc::string::String> for SpokenName {
    #[allow(unused_variables)]
    fn from(name: alloc::string::String) -> Self {
        SpokenName(
            #[cfg(feature = "a11y")]
            alloc::borrow::Cow::Owned(name),
        )
    }
}

/// The compile-time half: facts about a widget's shape.
pub trait Widget: Node {
    /// Nodes in this widget's subtree, itself included (handoff §3).
    const NODE_COUNT: usize;
    /// Deepest chain of nested widgets, itself included. Asserted against
    /// [`crate::desc::MAX_DEPTH`] by the derive, so a statically-typed
    /// tree that could overflow the stack does not compile.
    ///
    /// **One exception:** `Dyn` (behind `alloc`) erases its content's
    /// type, so the content's depth cannot reach this arithmetic. `Dyn`
    /// reports a constant and checks its content at construction
    /// instead; a shallow island nested deeply is not caught. See its
    /// `DEPTH` for what that does and does not cover.
    const DEPTH: usize;
    /// Stack this subtree's levels cost on a cold frame, in bytes, beyond
    /// the frame's own [`crate::desc::STACK_BASE_BYTES`] — M98/T98.24
    /// (R-m-embedded-docs-goals-1; the owner's Q1). **Required, not
    /// provided**: a default would be right for a leaf and wrong for every
    /// container, which must add its own level to the largest of its
    /// children's ([`crate::desc::max_stack`]), as `DEPTH` takes a maximum.
    ///
    /// The derive emits it from the container's shape and child count
    /// ([`crate::desc::level_stack_bytes`]); a hand-written leaf names
    /// [`crate::desc::LEAF_STACK_BYTES`] or the figure it measured over
    /// that, and a hand-written container adds
    /// [`crate::desc::WRAPPER_STACK_BYTES`] to its children's (`Option`
    /// and `Either` their own measured terms, M100/T100.18). Every
    /// hand-written container is swept by `just stack` or says on its
    /// impl why not (`// stack series:`, `tools/source-index/tests/stack_series.rs`).
    /// [`crate::desc::tree_stack_bytes`] reads it, and so does
    /// [`crate::assert_stack_budget!`]; `just stack` judges it under qemu.
    ///
    /// `Dyn` is the exception `DEPTH` has: its content's type is erased, so
    /// it reports a wrapper over a leaf.
    const STACK: usize;
    /// Size provably independent of content (handoff §2's relayout boundary).
    const IS_RIGID: bool;
    /// Structural descriptors for this subtree — index addressing for the
    /// agent surface, journal and audit. Not read during layout.
    const SUB_TABLE: &'static [NodeDesc];

    /// The kind name a [`crate::style::Selector::Kind`] rule matches.
    ///
    /// The type-level half of [`Node::kind_name`], which forwards here.
    const KIND: &'static str;

    /// This kind's own defaults, before any rule applies.
    ///
    /// The type-level half of [`Node::defaults`], which forwards here —
    /// and the home that method's contract always described. See
    /// [`crate::style::Seed`] for what reading it off an instance cost.
    fn type_defaults() -> Style {
        Style::default()
    }

    /// One [`crate::style::Seed`] per node of this subtree, in
    /// `SUB_TABLE` order — so `SEEDS.len() == NODE_COUNT`.
    ///
    /// **No default**, deliberately. A default correct for a leaf is
    /// silently wrong for a container, and a container that cascades as
    /// `"widget"` with `Style::default()` is precisely the failure this
    /// exists to end. Requiring it makes the compiler name every site.
    const SEEDS: &'static [Seed];

    /// **The names a stylesheet can reach in this subtree's arenas** —
    /// M91/T91.42 (R-macros-4 / R-lss-2, `docs/plan-lss.md` §2.3).
    ///
    /// A `Repeat`'s or a `List`'s rows are not in [`Self::SUB_TABLE`]: they
    /// live in an arena, styled from their template by the arena cascade
    /// (`style::cascade_arenas_marked`). So an `#id` or `.class` that only
    /// a row template carries is styled at run time, and `include_lss!`,
    /// which checks names against `SUB_TABLE`, refused it. It checks
    /// against this as well now ([`ArenaNames::contains`]).
    ///
    /// - A leaf, or a widget that holds no other widget:
    ///   [`ArenaNames::NONE`].
    /// - A widget that splices children into its table: the union of
    ///   every spliced type's `ARENA_NAMES`, as
    ///   [`ArenaNames::union`] — **all of them**. A wrapper that answers
    ///   `NONE` makes every row name beneath it a build error.
    /// - `Repeat<T, S>` and `List<W>`: their template's own table, as
    ///   [`ArenaNames::template`]. Not the template's own arenas: the
    ///   arena cascade does not descend into an arena's template, so a
    ///   name there is styled by nothing, and the build says so.
    /// - `Dyn`: `NONE`. Its content's type is erased, so its names cannot
    ///   be known at compile time; a sheet reaches a `Dyn`'s rows by kind,
    ///   and `W1010` reports a rule that matches nothing at run time.
    ///
    /// **No default**, as [`Self::SEEDS`] has none and for the same
    /// reason: a default of `NONE` would be right for a leaf and silently
    /// wrong for a wrapper, which would inherit it and drop every name
    /// below it — the provided-method trap `Deferring` fell into. So the
    /// compiler names every impl. It is a `const`, read only by
    /// `include_lss!`'s `const` assertions, so it links nothing.
    const ARENA_NAMES: ArenaNames;

    /// **Which node of this subtree holds address `target`** — the
    /// static half of [`crate::bind::node_of`], M52/T52.5
    /// (`docs/plan-embedded-footprint.md` §2.3, F-NEW-2). A local index,
    /// or `None` when `target` is outside `self`.
    ///
    /// The `StaticTree` derive overrides it with a walk over its fields'
    /// own `bind_walk`s, called on their concrete types — no `&dyn Node`
    /// anywhere, which is the point: the old walk coerced every table
    /// node to `&dyn Node`, and that instantiated every method of every
    /// node type in a bound tree, `hit` and `place` included, in a
    /// firmware that calls neither (+3.5 KB on the re-triage's probe).
    ///
    /// **Provided, not required**, as M35's `observe_walk` is. A leaf
    /// (one node) answers from its own address and size, and links
    /// nothing. A hand-written container with children falls back to the
    /// address walk through [`Node::node`] — which is correct for any
    /// container and **costs its children's vtables**; the default drops
    /// nothing. Answers are identical either way; `tests/bind_index.rs`
    /// holds the derived walk to the vtable one.
    ///
    /// **The node that is the target first** (M94/T94.24, R-h-close-43):
    /// a node whose span is exactly the target's, with the target's node
    /// count when it has one, is the answer before any child is asked --
    /// so a container whose first byte is also a child's names itself.
    /// See [`crate::bind::Target`].
    #[doc(hidden)]
    fn bind_walk(&self, target: crate::bind::Target) -> Option<usize>
    where
        Self: Sized,
    {
        let lo = self as *const Self as usize;
        if !target.within(lo, core::mem::size_of::<Self>()) {
            return None;
        }
        if Self::NODE_COUNT == 1 || target.is(lo, core::mem::size_of::<Self>(), Self::NODE_COUNT) {
            return Some(0);
        }
        Some(crate::bind::deepest_child(self, Self::SUB_TABLE, target, Self::KIND).unwrap_or(0))
    }
}

/// **The row templates a subtree's arenas are styled from** — the type of
/// [`Widget::ARENA_NAMES`], M91/T91.42.
///
/// A tree, not a flat list, because a parent's answer is the union of its
/// children's and a `const` built from generic children cannot flatten
/// slices of unknown length into one. Walked by [`Self::contains`] in
/// `const` evaluation, and only for a name the main table lacks.
#[derive(Clone, Copy, Debug)]
pub struct ArenaNames {
    /// One row template's table — its ids and classes — or empty.
    pub template: &'static [NodeDesc],
    /// Further subtrees' answers.
    pub inner: &'static [ArenaNames],
}

impl ArenaNames {
    /// No arena anywhere below: a leaf's answer.
    pub const NONE: ArenaNames = ArenaNames { template: &[], inner: &[] };

    /// The answer of a `Repeat` or a `List` whose rows are built from a
    /// template whose table is `table`.
    pub const fn template(table: &'static [NodeDesc]) -> ArenaNames {
        ArenaNames { template: table, inner: &[] }
    }

    /// The answer of a widget whose table splices the children whose
    /// answers are `children` — every one of them.
    pub const fn union(children: &'static [ArenaNames]) -> ArenaNames {
        ArenaNames { template: &[], inner: children }
    }

    /// Whether there is any row template below at all — M94/T94.4
    /// (R-h-style-1): `include_lss!` refuses a `:selected` rule whose
    /// subject names no id or class (a kind, or `*`) in a tree that has
    /// none, since no main-table node is ever selected. A kind is not
    /// checked against the template (`NodeDesc` carries none), and a
    /// `List`'s template counts as a `Repeat`'s does, as in
    /// [`Self::contains_root`]; `W1010` reports what this lets through.
    /// `const`, for `include_lss!`.
    pub const fn any_template(&self) -> bool {
        if !self.template.is_empty() {
            return true;
        }
        let mut k = 0;
        while k < self.inner.len() {
            if self.inner[k].any_template() {
                return true;
            }
            k += 1;
        }
        false
    }

    /// Whether some template below carries `name` **on its root**, as an
    /// author id when `id` and as a style class otherwise — M64/T64.15:
    /// where a rule on a row's state (`:hovered`, `:selected`) may name a
    /// row, since a row's look is its root's
    /// (`docs/lss-selectors-decision.md` §7). `const`, for `include_lss!`.
    pub const fn contains_root(&self, name: &str, id: bool) -> bool {
        if name.is_empty() {
            return false;
        }
        if !self.template.is_empty() {
            let d = &self.template[0];
            if id {
                if crate::style::str_eq(d.wid, name) {
                    return true;
                }
            } else {
                let mut j = 0;
                while j < d.classes.len() {
                    // A dynamic class too (M104/T104.6): a row template's
                    // root may declare one.
                    if crate::style::str_eq(d.classes[j], name) || crate::style::is_dyn_of(d.classes[j], name) {
                        return true;
                    }
                    j += 1;
                }
            }
        }
        let mut k = 0;
        while k < self.inner.len() {
            if self.inner[k].contains_root(name, id) {
                return true;
            }
            k += 1;
        }
        false
    }

    /// Whether some template below carries `name`, as an author id when
    /// `id` and as a style class otherwise. An empty `name` is never
    /// carried. `const`, for `include_lss!`'s assertions.
    pub const fn contains(&self, name: &str, id: bool) -> bool {
        if name.is_empty() {
            return false;
        }
        let mut i = 0;
        while i < self.template.len() {
            let d = &self.template[i];
            if id {
                if crate::style::str_eq(d.wid, name) {
                    return true;
                }
            } else {
                let mut j = 0;
                while j < d.classes.len() {
                    // A dynamic class too (M104/T104.6): a row template's
                    // root may declare one.
                    if crate::style::str_eq(d.classes[j], name) || crate::style::is_dyn_of(d.classes[j], name) {
                        return true;
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        let mut k = 0;
        while k < self.inner.len() {
            if self.inner[k].contains(name, id) {
                return true;
            }
            k += 1;
        }
        false
    }
}

/// Copy a child's `SEEDS` into a parent's array being built. The seed
/// counterpart of [`splice_child`] — and simpler, because a seed holds
/// no indices to rebase.
///
/// Part of the wrapper kit (M92/T92.94): documented, and kept, for a
/// hand-written container. A wrapper with one child does not call it;
/// [`wrapper_tables!`](crate::wrapper_tables) does.
pub const fn splice_seeds(dst: &mut [Seed], write_at: usize, src: &[Seed]) {
    let mut j = 0;
    while j < src.len() {
        dst[write_at + j] = src[j];
        j += 1;
    }
}

/// Copy a child's `SUB_TABLE` into a parent table being built, rebasing
/// indices by `write_at`. The child's root is re-parented to
/// `parent_index`. Const, so derives run it at compile time; runtime
/// assembly (handoff §8) calls the same fn, and since M46/T46.3 also
/// checks its result with [`table_is_well_formed`] in debug builds and
/// refuses more instances than a `u16` child count holds
/// (`assemble::concat_table`).
///
/// **Part of the wrapper kit** (M92/T92.94, R-g-trait-9): until then it
/// was `#[doc(hidden)]`, so the one function a hand-written container
/// cannot do without was not on the documented surface. What it leaves
/// to the caller, for a container with more than one child: the spliced
/// root's `next_sibling` (0 here; set it to the next child's index), and
/// the container's own entry, whose `first_child` and `child_count` must
/// describe what was spliced. A wrapper with one child writes neither:
/// [`wrapper_tables!`](crate::wrapper_tables) builds both tables.
pub const fn splice_child(
    dst: &mut [NodeDesc],
    write_at: usize,
    src: &[NodeDesc],
    parent_index: u32,
) {
    let mut j = 0;
    while j < src.len() {
        let mut d = src[j];
        if d.child_count > 0 {
            d.first_child += write_at as u32;
        }
        if d.next_sibling != 0 {
            d.next_sibling += write_at as u32;
        }
        d.parent = if j == 0 { parent_index } else { d.parent + write_at as u32 };
        dst[write_at + j] = d;
        j += 1;
    }
    // The spliced root's sibling link is the caller's to set.
    dst[write_at].next_sibling = 0;
}

/// **A wrapper's tables as it can build them: padded.** M92/T92.91
/// (`docs/either-reopened.md`, "Fitted tables").
///
/// A hand-written wrapper is generic over its content, and its
/// [`Widget::SUB_TABLE`] is its own entry followed by the content's. An
/// array of that length cannot be named inside the generic impl (the
/// length is `1 + W::NODE_COUNT`, and an array length may not depend on
/// a type parameter), so a wrapper builds both tables in an array of a
/// fixed, generous length and slices the used prefix off it:
///
/// ```
/// use fulgurite::desc::{NodeDesc, NO_PARENT};
/// use fulgurite::style::{Fields, Seed};
/// use fulgurite::widget::{splice_child, splice_seeds, Fitted, Padded, Widget};
///
/// const MAX: usize = 64;
/// struct BoxTable<W>(core::marker::PhantomData<W>);
///
/// impl<W: Widget> BoxTable<W> {
///     const ARRAY: [NodeDesc; MAX] = {
///         assert!(W::NODE_COUNT < MAX, "the content is too large for this wrapper");
///         let mut t = [NodeDesc::EMPTY; MAX];
///         t[0] = NodeDesc::new(1, NO_PARENT, 0, 1, NodeDesc::CONTAINER);
///         splice_child(&mut t, 1, W::SUB_TABLE, 0);
///         t
///     };
///     const SEED_ARRAY: [Seed; MAX] = {
///         let mut s = [Seed::WIDGET; MAX];
///         s[0] = Seed::new("box", fulgurite::style::plain_style, Fields::NONE);
///         splice_seeds(&mut s, 1, W::SEEDS);
///         s
///     };
/// }
///
/// impl<W: Widget> Padded for BoxTable<W> {
///     const NODES: &'static [NodeDesc] = Self::ARRAY.split_at(1 + W::NODE_COUNT).0;
///     const SEEDS: &'static [Seed] = Self::SEED_ARRAY.split_at(1 + W::NODE_COUNT).0;
/// }
///
/// // What the wrapper's `Widget` impl publishes, here around one label:
/// use fulgurite_widgets::Label as Leaf;
/// let table: &'static [NodeDesc] = Fitted::<BoxTable<Leaf>>::NODES;
/// assert_eq!(table.len(), 2);
/// assert_eq!(Fitted::<BoxTable<Leaf>>::CAPACITY, 2, "two entries live in an array of two, not of 64");
/// ```
///
/// Published as they stand, those slices keep the whole padded array in
/// the binary wherever a pass reads them: for a wrapper that is a tree's
/// root, or a repeater's row, 1,024 entries of each table for a content of
/// a dozen nodes (`docs/results-embedded.md`, "Wrapper tables"). So a
/// wrapper implements this trait with the padded slices and publishes
/// [`Fitted`]'s, which are the same entries in an array close to their
/// number. The padded arrays are then compile-time values only.
///
/// `scripts/check_fitted_tables.sh`, in `just static`, holds the widget
/// crate, this crate and the derive to that: a table sliced off an array
/// anywhere but in an impl of this trait is refused (M92/T92.99).
pub trait Padded {
    /// The node table: the used prefix of the padded array.
    const NODES: &'static [NodeDesc];
    /// The seed table, entry for entry beside [`Padded::NODES`].
    const SEEDS: &'static [Seed];
}

/// **Both tables of a wrapper with one child** — M92/T92.94
/// (R-g-trait-9): the supported way to write a container by hand.
///
/// A widget that holds one other widget and lays it out its own way (a
/// frame, a pin, a clip, a scroller) is generic over its content, so its
/// [`Widget::SUB_TABLE`] and [`Widget::SEEDS`] are its own entry followed
/// by the content's. Building them means an array of a length the impl
/// cannot name, two splices and a [`Padded`] impl published through
/// [`Fitted`]: thirty lines of const arithmetic, identical in every
/// wrapper but for three values. This writes them:
///
/// ```
/// use fulgurite::desc::NodeDesc;
/// use fulgurite::style::{plain_style, Fields, Seed};
/// use fulgurite::widget::Widget;
///
/// fulgurite::wrapper_tables! {
///     /// `Boxed`'s tables.
///     pub struct BoxedTable<W>;
///     max = 64;
///     flags = NodeDesc::CONTAINER;
///     seed = Seed::new("boxed", plain_style, Fields::of(&[Fields::WIDTH, Fields::HEIGHT, Fields::VISIBLE]));
/// }
///
/// // What `impl<W: Widget> Widget for Boxed<W>` then publishes:
/// //     const SUB_TABLE: &'static [NodeDesc] = BoxedTable::<W>::NODES;
/// //     const SEEDS: &'static [Seed] = BoxedTable::<W>::SEEDS;
/// use fulgurite_widgets::Label;
/// let table = BoxedTable::<Label>::NODES;
/// assert_eq!(table.len(), 2, "the wrapper's entry, then the label's");
/// assert_eq!((table[0].first_child, table[0].child_count, table[1].parent), (1, 1, 0));
/// assert_eq!(BoxedTable::<Label>::SEEDS[0].kind, "boxed");
/// assert!(fulgurite::widget::table_is_well_formed(table));
/// ```
///
/// - `struct Name<W>` is a marker type the macro declares; `W` is the
///   content's type parameter, in scope in `seed`.
/// - `max` bounds the content: one more node than `max - 1` is a compile
///   error that says so. It is a compile-time length only and costs no
///   bytes to raise, up to [`MAX_FITTED_NODES`], because what is
///   published is [`Fitted`]'s array (`docs/results-embedded.md`,
///   "Wrapper tables").
/// - `flags` are the wrapper's own [`NodeDesc`] flags: `CONTAINER`,
///   plus whatever the wrapper also is (`NodeDesc::FOCUSABLE`,
///   `NodeDesc::DEFERS`).
/// - `seed` is the wrapper's own [`Seed`]: its kind, its type defaults
///   and the style fields it reads, which is what the `W1010` lint
///   compares a rule against.
///
/// The rest of the wrapper is its own: `NODE_COUNT` is `1 +
/// W::NODE_COUNT`, `DEPTH` is `1 + W::DEPTH`, [`Widget::ARENA_NAMES`] is
/// the union of the content's, and `node`, `node_mut` and
/// [`Handlers`](crate::event::Handlers) route index 0 to itself and
/// `k - 1` to the content. [`Node::kind_name`] and [`Node::defaults`]
/// answer `KIND` and `type_defaults()`, as `leaf_common!` writes them for
/// a leaf: the provided answers are `"widget"` and `Style::default()`.
/// `fixtures/widget-ext`'s `Framed` is a whole
/// one, written outside the framework, and the book's "Writing your own
/// widget" chapter walks through it. A container with **more than one**
/// child is what `#[derive(StaticTree)]` is for; one that must be written
/// by hand calls [`splice_child`] and [`splice_seeds`] itself, as
/// [`Padded`]'s example does.
#[macro_export]
macro_rules! wrapper_tables {
    (
        $(#[$meta:meta])*
        $vis:vis struct $table:ident<$w:ident>;
        max = $max:expr;
        flags = $flags:expr;
        seed = $seed:expr $(;)?
    ) => {
        $(#[$meta])*
        $vis struct $table<$w>(::core::marker::PhantomData<$w>);

        impl<$w: $crate::widget::Widget> $table<$w> {
            const PADDED_NODES: [$crate::desc::NodeDesc; $max] = {
                assert!(
                    <$w as $crate::widget::Widget>::NODE_COUNT < $max,
                    concat!("the content is too large for `", stringify!($table), "`: raise its `max`")
                );
                let mut t = [$crate::desc::NodeDesc::EMPTY; $max];
                t[0] = $crate::desc::NodeDesc::new(1, $crate::desc::NO_PARENT, 0, 1, $flags);
                $crate::widget::splice_child(&mut t, 1, <$w as $crate::widget::Widget>::SUB_TABLE, 0);
                t
            };
            const PADDED_SEEDS: [$crate::style::Seed; $max] = {
                let mut s = [$crate::style::Seed::WIDGET; $max];
                s[0] = $seed;
                $crate::widget::splice_seeds(&mut s, 1, <$w as $crate::widget::Widget>::SEEDS);
                s
            };
            /// The wrapper's node table: its own entry, then the
            /// content's, in an array sized to them.
            $vis const NODES: &'static [$crate::desc::NodeDesc] = $crate::widget::Fitted::<Self>::NODES;
            /// The wrapper's seed table, entry for entry beside `NODES`.
            $vis const SEEDS: &'static [$crate::style::Seed] = $crate::widget::Fitted::<Self>::SEEDS;
        }

        impl<$w: $crate::widget::Widget> $crate::widget::Padded for $table<$w> {
            const NODES: &'static [$crate::desc::NodeDesc] =
                Self::PADDED_NODES.split_at(1 + <$w as $crate::widget::Widget>::NODE_COUNT).0;
            const SEEDS: &'static [$crate::style::Seed] =
                Self::PADDED_SEEDS.split_at(1 + <$w as $crate::widget::Widget>::NODE_COUNT).0;
        }
    };
}

/// **A [`Padded`] wrapper's tables, in arrays sized to their content.**
///
/// The array a slice lives in has to have a length the compiler can
/// name, and inside a generic impl that cannot be the content's. It can
/// be *chosen*, though: this holds one constant array per length on a
/// fixed ladder, fills each from `P`'s slices at compile time, and its
/// [`Fitted::NODES`] and [`Fitted::SEEDS`] are slices of the smallest
/// one the entries fit. Only the chosen array is referenced by the
/// value, so only it reaches the binary.
///
/// The ladder is every length to 8 and then steps of a quarter or less
/// ([`Fitted::CAPACITY`] says which was taken), so an array is never
/// more than a quarter longer than its entries, and exact for the small
/// wrappers that are most of them. Past the ladder's last rung,
/// [`MAX_FITTED_NODES`], the build fails and names this type.
pub struct Fitted<P>(core::marker::PhantomData<P>);

/// The longest table [`Fitted`] can hold: its ladder's last rung. 1,024
/// since M104/T104.5 (GitHub #4), when the ladder grew past 256; what it
/// cost a build is in `docs/plan-issues-m104.md`, T104.5.
pub const MAX_FITTED_NODES: usize = 1024;

const fn fit_nodes<const N: usize>(src: &[NodeDesc]) -> [NodeDesc; N] {
    let mut t = [NodeDesc::EMPTY; N];
    let mut j = 0;
    while j < N && j < src.len() {
        t[j] = src[j];
        j += 1;
    }
    t
}

const fn fit_seeds<const N: usize>(src: &[Seed]) -> [Seed; N] {
    let mut t = [Seed::WIDGET; N];
    let mut j = 0;
    while j < N && j < src.len() {
        t[j] = src[j];
        j += 1;
    }
    t
}

macro_rules! fitted_ladder {
    ($($n:literal $nodes:ident $seeds:ident),* $(,)?) => {
        impl<P: Padded> Fitted<P> {
            $(
                const $nodes: [NodeDesc; $n] = fit_nodes::<$n>(P::NODES);
                const $seeds: [Seed; $n] = fit_seeds::<$n>(P::SEEDS);
            )*

            /// How many entries the tables hold.
            pub const LEN: usize = {
                assert!(
                    P::NODES.len() == P::SEEDS.len(),
                    "a wrapper's node table and seed table differ in length"
                );
                assert!(
                    P::NODES.len() <= MAX_FITTED_NODES,
                    "a wrapper's tables exceed MAX_FITTED_NODES"
                );
                P::NODES.len()
            };

            /// The length of the array the tables live in: the ladder's
            /// smallest rung that holds [`Fitted::LEN`] entries.
            pub const CAPACITY: usize = {
                let n = Self::LEN;
                $( if n <= $n { $n } else )* { MAX_FITTED_NODES }
            };

            /// `P`'s node table, in an array of [`Fitted::CAPACITY`].
            pub const NODES: &'static [NodeDesc] = {
                let n = Self::LEN;
                $( if n <= $n { Self::$nodes.split_at(n).0 } else )* { P::NODES }
            };

            /// `P`'s seed table, in an array of [`Fitted::CAPACITY`].
            pub const SEEDS: &'static [Seed] = {
                let n = Self::LEN;
                $( if n <= $n { Self::$seeds.split_at(n).0 } else )* { P::SEEDS }
            };
        }
    };
}

fitted_ladder!(
    1 N1 S1, 2 N2 S2, 3 N3 S3, 4 N4 S4, 5 N5 S5, 6 N6 S6, 7 N7 S7, 8 N8 S8,
    10 N10 S10, 12 N12 S12, 14 N14 S14, 16 N16 S16, 20 N20 S20, 24 N24 S24,
    28 N28 S28, 32 N32 S32, 40 N40 S40, 48 N48 S48, 56 N56 S56, 64 N64 S64,
    80 N80 S80, 96 N96 S96, 112 N112 S112, 128 N128 S128, 160 N160 S160,
    192 N192 S192, 224 N224 S224, 256 N256 S256, 320 N320 S320,
    384 N384 S384, 448 N448 S448, 512 N512 S512, 640 N640 S640,
    768 N768 S768, 896 N896 S896, 1024 N1024 S1024,
);

/// Structural well-formedness of a table, as a `const fn` so the derive
/// can assert it at compile time for every table it generates —
/// proof-carrying tables (`docs/verification-notes.md`, Tier 0).
///
/// **What it guarantees** is what [`crate::style::subtree_range`] and
/// every child-chain walk assume: the table is DFS pre-order — node
/// `j`'s parent is `j - 1` or an ancestor of `j - 1`, so a subtree is one
/// contiguous range — each parent's children are linked forward from
/// `first_child = parent + 1`, and **a last child's `next_sibling` is
/// 0**. Until M41/T41.6 it checked only that a parent *precedes* its
/// child, and let a last child point at "a later node", which accepted
/// four tables whose `subtree_range` is wrong or whose sibling chain
/// runs into an uncle (`crates/fulgurite/tests/table_invariants.rs`,
/// R2-F5). The reach of that gap grew when the `Boundaries` default made
/// `subtree_range` decide what a precise mark covers.
pub const fn table_is_well_formed(t: &[NodeDesc]) -> bool {
    if t.is_empty() {
        return false;
    }
    if t[0].parent != crate::desc::NO_PARENT {
        return false;
    }

    // DFS pre-order: node j's parent is j - 1 or one of j - 1's
    // ancestors. "Parent precedes child" is weaker — it accepts a
    // child stored after its uncle, which splits its parent's subtree
    // into two ranges. The walk up is bounded by the depth, and each
    // step moves strictly toward the root, so it terminates on any
    // table that passed the precedes check on the way.
    // The declared child counts add up to "every node but the root is
    // somebody's child".
    let mut declared = 0usize;
    let mut i = 0;
    while i < t.len() {
        if i > 0 {
            let p = t[i].parent as usize;
            if p >= i {
                return false;
            }
            let mut a = i - 1;
            while a != p {
                if a == 0 {
                    return false;
                }
                a = t[a].parent as usize;
            }
        }
        declared += t[i].child_count as usize;
        i += 1;
    }
    if declared != t.len() - 1 {
        return false;
    }

    // Each parent's declared children are real, linked, and claim it.
    // Walking the sibling chains visits every non-root node exactly
    // once, so this whole loop is O(n) rather than the O(n^2) rescan it
    // replaces — which took 20 s of const-eval at 3.2k nodes and tripped
    // `long_running_const_eval` at 10k, i.e. a tree that large could not
    // be compiled at all (`docs/plan-review-fixes.md` F5.1).
    let mut n = 0;
    while n < t.len() {
        let c = t[n].child_count as usize;
        if c > 0 {
            if t[n].first_child as usize != n + 1 {
                return false;
            }
            let mut k = n + 1;
            let mut seen = 0;
            while seen < c {
                if k >= t.len() || t[k].parent as usize != n {
                    return false;
                }
                seen += 1;
                let next = t[k].next_sibling as usize;
                if seen < c {
                    // More to come: the link must move forward and stay
                    // inside the table.
                    if next <= k || next >= t.len() {
                        return false;
                    }
                } else if next != 0 {
                    // The last child terminates with 0. The allowance
                    // this replaced — "or points at a later node, its
                    // parent's own next sibling" — let a chain walk run
                    // on into the uncle (M41/T41.6).
                    return false;
                }
                k = next;
            }
        }
        n += 1;
    }
    true
}

/// **Whether any entry of table `t` carries flag `f`** — M85/T85.4,
/// beside [`table_is_well_formed`] and `const` for the same reason: it
/// reads a widget's `SUB_TABLE`, which is known at compile time, so a
/// check written with it folds away when the answer is `false`.
///
/// `f` is one of [`NodeDesc`]'s flag bits
/// (`NodeDesc::WATCHES_VIEW`, …); a mask of several answers whether any
/// entry carries any of them. Every entry is read, the root and the
/// most deeply nested alike — a flag on a row's grandchild is a flag on
/// the row.
///
/// Its first user is the **arena refusal**: `Repeat::new`, `List`'s
/// constructors and `Dyn::new` assert
/// `!table_has_flag(T::SUB_TABLE, NodeDesc::WATCHES_VIEW)`, because the
/// host's visibility pass lists table nodes and an arena's instances are
/// not in the table (`docs/plan-layout-input.md`, Decisions, X4). A
/// `Pop` inside a repeater would never be told anything, so it is
/// refused where it is built rather than silently never loading.
pub const fn table_has_flag(t: &[crate::desc::NodeDesc], f: u8) -> bool {
    let mut i = 0;
    while i < t.len() {
        if t[i].flags & f != 0 {
            return true;
        }
        i += 1;
    }
    false
}

/// **The arena refusal** — M85/T85.4. Panics when `table` (an arena's
/// template: a repeater's row, a list's item, an island's content) has an
/// entry carrying `NodeDesc::WATCHES_VIEW`, with `owner` and the
/// alternative named. Called by `Repeat::new`, `List`'s constructors and
/// `Dyn::new`; the table is a `const`, so the call folds away when it has
/// no such entry.
#[doc(hidden)]
#[track_caller]
pub fn refuse_watched_in_arena(table: &[crate::desc::NodeDesc], owner: &str, instead: &str) {
    if table_has_flag(table, crate::desc::NodeDesc::WATCHES_VIEW) {
        panic!(
            "a {owner} cannot hold a node that watches its visibility (a `Pop`, \
             NodeDesc::WATCHES_VIEW): the host's visibility pass lists table nodes, and \
             an arena's instances are not in the table, so it would never be told. {instead}"
        );
    }
}
