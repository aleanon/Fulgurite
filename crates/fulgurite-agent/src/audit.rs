//! Ambient per-frame audit — parity plan P3.
//!
//! Lumen's own 2026-08 review names the gap this closes: its agent
//! surface is *interrogative* — you must already suspect a node and name
//! it — while human perception is **ambient** (the whole frame at once),
//! **push** (the anomaly announces itself), and **hypothesis-free**. So
//! the audit runs at every frame boundary and volunteers what it finds.
//!
//! Two mechanisms, split on principle (Lumen's organizing idea):
//!
//! | | `ui.lint` findings | `app.logs` entries |
//! |---|---|---|
//! | shape | conditions **currently true** | **transitions** (opened/closed) |
//! | access | pull, cached from the last frame | push, paged with `since` |
//!
//! Three scars from Lumen's rev2 plan, adopted rather than re-earned:
//!
//! 1. **Findings are keyed `(code, node)` structurally** — never by
//!    message text. Lumen shipped `.with_node()` with zero call sites, so
//!    its dedup key degenerated to `(code, None)` and swallowed every
//!    finding after the first per code.
//! 2. **Dedup is a per-frame presence diff**, not a monotonic seen-set: a
//!    finding that is fixed and then re-broken must report again.
//! 3. **The audit must not repeat expensive work.** Lumen's `lint()` was
//!    re-shaping every text node and deep-cloning the tree per call.
//!
//!    This scar was re-earned here and is now closed, which is worth
//!    recording rather than quietly fixing. The intrinsic probe measured
//!    every leaf twice per frame *through `layout`*, which writes
//!    `Label`'s memo — so the memo ended each frame keyed on the probe's
//!    constraints and missed on the next one: 400 of 400 labels
//!    re-measured per frame at 1k nodes, in the file whose own doc says
//!    not to. The probe now goes through [`Node::probe`], which does not
//!    touch the memo, and every buffer here is retained, so a frame
//!    boundary allocates nothing whatever the finding count.
//!    `docs/results-agent-cost.md`, `docs/plan-review-fixes.md` F2.
//!
//!    **"Does not touch the memo" was not "leaves no trace"** — M41/T41.4.
//!    `Node::probe`'s provided body is `layout`, and `TextInput` and
//!    `TextArea` wrote their scroll offset there, so the probe's 1e6 px
//!    box reset a scrolled field. Invisible under `Everything`, whose
//!    next layout put it back; painted under the `Boundaries` default,
//!    where an unrelated hover left the field unmarked (R1-F5). Both
//!    override `probe` now, and `tests/audit_is_inert.rs` sweeps the leaf
//!    kinds the widget crate ships, comparing each one's paint before and
//!    after a probe. **The sweep missed five kinds** until M41/T41.7 —
//!    `Pagination`, `Strip`, `RichText`, `Markdown`, `NumberInput` — by
//!    leaving them out, leaving them empty, and probing with the
//!    layout's own measurer, which writes back the value already there.
//!    This module probes with the block stand-in unless the host calls
//!    `Agent::set_text_measure`, so in a window that installs none the
//!    measurers differ; the live shadow oracle found two of the five in
//!    the showcase. All five override `probe` now. **It missed forty
//!    kinds again** until M94/T94.17 held its tree to the kinds read from
//!    the source; two of them, `List` and `Dyn`, were not inert.
//!
//! ## The intrinsic-size probe
//!
//! Several findings need to know what a node *wants* to be, which the
//! laid-out state cannot show. Rather than add vocabulary to every
//! widget, the audit asks the existing measure protocol twice, under two
//! different generous constraints:
//!
//! - equal answers ⇒ the node is **intrinsic** (a label sized by its
//!   text): the answer is its natural size;
//! - growing answers ⇒ the node is **filler** (a spacer): it has no
//!   natural size, and findings about "content that doesn't fit" do not
//!   apply to it.
//!
//! That distinction is what keeps a legitimately collapsed spacer from
//! being reported as invisible content — the class of false positive
//! Lumen's review warned would otherwise be the first thing an agent ever
//! sees.
//!
//! Probing is restricted to leaves: a container's `up` reads its
//! children's already-computed sizes out of the state array, so
//! re-measuring one under different constraints would not mean anything.

use std::collections::VecDeque;

use fulgurite::desc::{NodeState, NodeStats};
use fulgurite::widget::Node;
use fulgurite::{Constraints, Size};
use serde_json::{json, Value};

use crate::{TreeMut, TreeRef};

/// Two generous, *different* constraint sets: a node whose measurement is
/// the same under both is sized by its content, not by its container.
const PROBE_A: Constraints = Constraints { min_w: 0.0, max_w: 1.0e6, min_h: 0.0, max_h: 1.0e6 };
const PROBE_B: Constraints = Constraints { min_w: 0.0, max_w: 2.0e6, min_h: 0.0, max_h: 2.0e6 };

/// Slack before a size or overflow difference counts. Layout arithmetic
/// is f32; a finding that fires on rounding noise is worse than none.
const EPS: f32 = 0.5;

/// Frames of transitions kept for `app.logs`.
const LOG_CAPACITY: usize = 256;

/// How many of a container's children `W1004` compares pairwise.
///
/// The check is O(n²) in the children of **one** container, and a
/// container with hundreds of direct children is a `List` or a `Repeat`
/// — which place sequentially and cannot overlap anyway. Bounded rather
/// than unbounded so a pathological tree cannot make the audit the most
/// expensive thing in the frame; a container wider than this reports on
/// its first 32, which is where a layout bug will be visible if it is
/// visible at all.
const MAX_CHECKED_SIBLINGS: usize = 32;

/// Diagnostic codes. Reserved entries are documented rather than shipped
/// unreachable — Lumen's review found finished-but-uncallable analysis
/// sitting in its tree for months.
pub mod codes {
    /// Intrinsic content laid out with zero area: in the tree, absent on
    /// screen.
    pub const INVISIBLE: &str = "W1001";
    /// Non-empty node entirely outside the root's bounds **and not
    /// clipped away**: a node outside its nearest clipping ancestor
    /// ([`fulgurite::widget::Node::clips_children`] — a scroller's
    /// rows below the fold) is scrolled-out content, and is not this.
    /// Until M55/T55.6 it compared every node with the root and fired on
    /// those rows (R16-F1).
    pub const OFFSCREEN: &str = "W1002";
    /// A child's bounds escape its parent's, and nothing between them
    /// clips — M55/T55.6 (R16-F2).
    ///
    /// **Reserved until M55**, on the claim that constraints flow down and
    /// every node clamps to them, so a child is never allotted more space
    /// than its slot; `tests/lint.rs`'s tripwire was meant to announce the
    /// first construct that broke it, and could not, because its fixture
    /// held no scroller and no negative padding (R16-F2). Both escape.
    /// Negative padding is repaired by the cascade since T55.5
    /// ([`NON_FINITE_STYLE`]); a scroller's content escapes on purpose and
    /// is clipped. What still escapes, found by T55.6's probe, is **a
    /// container sized smaller than the limits it was given** — a row
    /// with `width: Fixed(50)` inside 200 px lays its children out against
    /// the 200 px it was offered, so they run past its own 50 px edge,
    /// painted and not hit.
    ///
    /// Exempt: a parent that clips its children
    /// ([`fulgurite::widget::Node::clips_children`] — the escape is
    /// scrolled-out content) and one that overlaps them on purpose
    /// ([`fulgurite::widget::Node::overlaps_children`] — a stack's
    /// children are [`OVERLAP`]'s business), and one that places them out
    /// of flow ([`fulgurite::widget::Node::floats_children`] — a
    /// `Popup`, zero-sized at its anchor, whose open content is outside
    /// it by design; T55.6 shipped without this and every open tooltip
    /// fired, found by `just widget-drive`). A child with no area is not
    /// an escape.
    pub const OVERFLOW: &str = "W1003";
    /// Two direct children of the same container overlap.
    ///
    /// **Shipped 2026-09-10 with `#[widget(stack)]`** (M11/T11.6), which
    /// is the layout mode this code was reserved against: it was
    /// "structurally impossible while containers place children
    /// sequentially by measured size", and a stack is the first mode
    /// that does not.
    ///
    /// A stack's children overlap *on purpose*, so it is exempt — by
    /// declaration, through [`fulgurite::widget::Node::overlaps_children`],
    /// not by inspecting geometry, which cannot tell an intended overlap
    /// from an accidental one. What is left is what the code was always
    /// for: a row or a column whose children collide, which means a
    /// child took more room than its slot.
    pub const OVERLAP: &str = "W1004";
    /// Intrinsic content allotted less room than it needs.
    pub const TRUNCATED: &str = "W1005";
    /// Nothing with area and content anywhere in the frame.
    pub const BLANK: &str = "W1006";
    /// A collection with items that occupies no space.
    pub const COLLAPSED_COLLECTION: &str = "W1007";
    /// A virtualizing collection nested inside a scroll region.
    ///
    /// A7 of `docs/text-and-scrolling-decisions.md`. `Repeat` derives
    /// its window from the constraint it is given; a scroller hands its
    /// content an unbounded main axis, so the repeater's window becomes
    /// "all of it" and a million-row list materializes every row —
    /// silently, and it is the first composition anyone writes. A
    /// `Repeat` *is* a scroller. `ScrollView::layout` debug-asserts
    /// against it; this is what a release build reports.
    pub const NESTED_VIRTUALIZER: &str = "W1008";
    /// A collection with more rows than its scroll offset can address.
    ///
    /// `Repeat` picks the first visible row with `scroll / item_extent`
    /// in `f32`, which represents consecutive integers exactly only to
    /// 2^24. Past `count * item_extent = 16,777,216` one ulp of the
    /// offset is wider than a row, so some rows have no offset that
    /// selects them — scrolling skips them, silently and worse the
    /// further down you are. `Repeat::MAX_ADDRESSABLE_EXTENT`.
    pub const UNADDRESSABLE_ROWS: &str = "W1009";
    /// A stylesheet rule that cannot change the frame — M25/T25.2.
    ///
    /// Either its selector matches no node (`Kind("Label")` against a
    /// tree of `label`s), or every field it sets that no node it matches
    /// reads — a checkbox given a `font_weight`. Both compiled and did
    /// nothing before this, silently. Computed by the core's
    /// `style::lint_sheet_deep` against each kind's declared
    /// `Seed::reads`, and reported per *rule* rather than per node,
    /// because the rule is what is wrong.
    pub const SHEET_NO_EFFECT: &str = "W1010";
    /// Two nodes carry the same `#[widget_id]` — M27/T27.3.
    ///
    /// An author id is "the agent-facing stable address" and an `#id`
    /// selector for the cascade. Two nodes sharing one makes both
    /// **unaddressable**: `ui.resolve` refuses the ambiguity, every
    /// `input.*` that takes a selector refuses with it, and a stylesheet
    /// rule silently styles whichever nodes it finds. The host's own
    /// id operations are the exception: `Host::invalidate` and
    /// `Host::restyle_subtree` act on the id as a set, every match
    /// (M46/T46.2), so they are addressable there — the agent's single-node
    /// selectors are not.
    ///
    /// **It is easy to write by accident and nothing caught it.** An id
    /// lives on a *type's* field, so any composite instantiated twice
    /// duplicates every id inside it — which is exactly how the
    /// showcase's `PairCheck` came to carry `d_checkbox_a` on two live
    /// checkboxes. Found by the first run of `just widget-drive`, which
    /// could not address either of them.
    ///
    /// Static: it depends on the const table alone, so it is computed
    /// beside the sheet lint rather than per frame by the auditor.
    ///
    /// **Judged by the resolver** (M91, R-agent-5): a node is reported
    /// when its most specific id selector — the chain of its id-bearing
    /// ancestors, `#a > #b > #x` — is ambiguous. Copies under different
    /// owners are not reported, since a descendant step separates them;
    /// a copy nested under its twin's owner is, since `#a > #x` matches
    /// at any depth.
    pub const DUPLICATE_ID: &str = "W1011";
    /// A stylesheet length the cascade repaired instead of applying —
    /// M55/T55.5 (R16-F5, R16-F6).
    ///
    /// A non-finite length (NaN spacing, infinite padding, a NaN font
    /// size or radius) takes its field's type default, and a
    /// negative padding edge becomes zero. Before, one NaN made most of
    /// the tree's `NodeState` non-finite and the window blank and
    /// unclickable with no panic and no diagnostic, and a negative
    /// padding put children outside their parent, painted and never hit.
    /// The repair is in the cascade, where author lengths enter;
    /// this is what says it happened. Per rule and field, like
    /// [`SHEET_NO_EFFECT`], and static like it: computed when a sheet is
    /// set. Named NON_FINITE_STYLE by the re-triage and widened to
    /// negative padding, which is not non-finite but is the same
    /// decision (`docs/plan-derive-dx.md` §2.2).
    pub const NON_FINITE_STYLE: &str = "W1012";
    /// A fixed-capacity widget was handed more entries than it holds —
    /// M92/T92.92, under T92.36's rule that a truncation is counted and
    /// never silent.
    ///
    /// A strip, a chooser, a tree, a file list, a grid's columns and a
    /// chart's series each hold a const number of entries and keep the
    /// first that many. Before this, the rest were dropped with nothing
    /// said: a pick list given twenty options showed sixteen, and
    /// geometry cannot tell, since the widget lays out exactly as one
    /// given sixteen. Asked through `NodeStats::dropped`, every frame,
    /// so the finding closes when the list fits again.
    pub const CAPACITY_EXCEEDED: &str = "W1013";
    /// A control that cannot do its job without a handler, and has none —
    /// M92/T92.99 (R-g-api-11).
    ///
    /// A handler is `Option<fn(&mut S, &EventCtx)>`, `None` until the
    /// application assigns it, in every widget of `fulgurite-widgets`
    /// that runs application code. `Default` builds a tree of such
    /// controls, and until T92.99 each held a no-op function instead: a
    /// button the application forgot looked, laid out and consumed its
    /// press exactly as one it meant, and nothing could tell them apart.
    /// Asked through `NodeStats::unwired`, which names the field, every
    /// frame, so the finding closes when the handler is assigned.
    ///
    /// Reported: a `Button` (`on_click`), a toggle (`on_toggle`), a
    /// `Select` (`on_dismiss`, without which its menu cannot be closed),
    /// a `Video` (`on_seek`; its play button answers as a button) and a
    /// linked `Markdown` that has a link (`on_link`). Not reported: a
    /// `Chip`, which is a tag until it is given a handler, and a `Pop`,
    /// which wraps its content whether or not anyone is told. **A
    /// repeater's rows are seen since M102/T102.3**: a row is wired by its
    /// bind, and a bind that forgot is reported with the row.
    pub const UNWIRED: &str = "W1014";
}

/// A condition that is true of the current frame.
pub(crate) struct Finding {
    pub code: &'static str,
    /// The main-table node: for a finding inside an arena, its owner.
    pub idx: u32,
    /// Where inside `idx`'s arena, or [`MAIN`] — M102/T102.3
    /// (R-g-close-38): the data row and the template node, as
    /// `Node::arena_row_stats` hands them over.
    pub row: (u64, u32),
    pub what: What,
}

/// A finding's `row` when it is on the main table, not in an arena.
pub(crate) const MAIN: (u64, u32) = (u64::MAX, u32::MAX);

/// A finding key: structural, never text — the code, the main-table
/// node, and the row and template node inside its arena (M102/T102.3).
pub(crate) type Key = (&'static str, u32, (u64, u32));

/// What a finding found, as numbers.
///
/// Findings are built for every node every frame and *most are thrown
/// away*: a 900-node tree in a short viewport legitimately carries ~130
/// below-the-fold nodes, and building a `String` and a `serde_json::Value`
/// for each, every frame, to discover that nothing changed, was the
/// audit's largest single cost after the probe
/// (`docs/plan-review-fixes.md` F2.3). This is `Copy` and allocates
/// nothing; the text is written in `message()`/`detail()`, which run
/// only when a finding is reported by `ui.lint` or crosses an
/// open/close transition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum What {
    Invisible { natural: Size, size: Size },
    Truncated { natural: Size, size: Size },
    Collapsed { items: u64, shown: u32, size: Size },
    Offscreen { bounds: [f32; 4], viewport: [f32; 4] },
    Blank { nodes: usize },
    NestedVirtualizer { scroller: u32, items: u64 },
    UnaddressableRows { rows: u64, addressable: u64, extent: f32 },
    Dropped { dropped: u32, capacity: u32 },
    Unwired { handler: &'static str },
    Overlap { a: u32, b: u32, over: [f32; 4] },
    Escape { parent: u32, bounds: [f32; 4], parent_bounds: [f32; 4] },
}

impl Finding {
    /// The identity used for the presence diff: structural, never text.
    fn key(&self) -> Key {
        (self.code, self.idx, self.row)
    }

    /// The row and template node inside `idx`'s arena, when the finding
    /// is in one.
    pub fn in_row(&self) -> Option<(u64, u32)> {
        (self.row != MAIN).then_some(self.row)
    }

    pub fn message(&self) -> String {
        match self.what {
            What::Invisible { natural, size } => format!(
                "content wants {:.0}x{:.0} but was laid out {:.0}x{:.0} — \
                 present in the tree, absent on screen",
                natural.w, natural.h, size.w, size.h
            ),
            What::Truncated { natural, size } => format!(
                "content wants {:.0}x{:.0} but only got {:.0}x{:.0}",
                natural.w, natural.h, size.w, size.h
            ),
            What::Collapsed { items, shown, .. } => format!(
                "collection has {items} items but shows {shown} — \
                 check the item extent and the space it was given"
            ),
            What::Offscreen { bounds: r, viewport: v } => format!(
                "laid out at [{:.0},{:.0},{:.0},{:.0}], entirely outside the \
                 root's [{:.0},{:.0},{:.0},{:.0}]",
                r[0], r[1], r[2], r[3], v[0], v[1], v[2], v[3]
            ),
            What::Escape { parent, bounds: r, parent_bounds: p } => format!(
                "laid out at [{:.0},{:.0},{:.0},{:.0}], outside its parent {parent}'s \
                 [{:.0},{:.0},{:.0},{:.0}], which does not clip — painted there, and \
                 unreachable by the pointer",
                r[0], r[1], r[2], r[3], p[0], p[1], p[2], p[3]
            ),
            What::Overlap { a, b, over } => format!(
                "children {a} and {b} overlap over [{:.0},{:.0},{:.0},{:.0}] — \
                 a sequential container's children should not collide",
                over[0], over[1], over[2], over[3]
            ),
            What::Blank { nodes } => {
                format!("nothing with both area and content in {nodes} nodes — the frame is blank")
            }
            What::UnaddressableRows { rows, addressable, extent } => format!(
                "{rows} rows at {extent} px: only the first {addressable} have a scroll \
                 offset that selects them, because f32 holds consecutive integers to 2^24. \
                 The rest are not laid out: the repeater stops at the ceiling"
            ),
            What::Dropped { dropped, capacity } => format!(
                "holds {capacity} entries and was given {} — the last {dropped} are not \
                 shown. The capacity is the widget's const parameter: raise it",
                capacity as u64 + dropped as u64
            ),
            What::Unwired { handler } => format!(
                "this control has no handler: `{handler}` is `None`, so activating it does \
                 nothing. Assign it where the application is built"
            ),
            What::NestedVirtualizer { scroller, items } => format!(
                "a virtualizing collection of {items} rows is inside the scroll region at \
                 node {scroller}: it will materialize every row. A Repeat is already a \
                 scroller — drop the ScrollView, or put a fixed-size subtree in it"
            ),
        }
    }

    pub fn detail(&self) -> Value {
        match self.what {
            What::Invisible { natural, size } => json!({
                "natural": [natural.w, natural.h],
                "size": [size.w, size.h],
            }),
            What::Truncated { natural, size } => json!({
                "natural": [natural.w, natural.h],
                "size": [size.w, size.h],
                "missing": [
                    (natural.w - size.w).max(0.0),
                    (natural.h - size.h).max(0.0),
                ],
            }),
            What::Overlap { a, b, over } => json!({
                "a": a,
                "b": b,
                "overlap": over,
                "area": ((over[2] - over[0]) * (over[3] - over[1])).max(0.0),
            }),
            What::Collapsed { items, shown, size } => json!({
                "items": items,
                "materialized": shown,
                "size": [size.w, size.h],
            }),
            What::Escape { parent, bounds, parent_bounds } => json!({
                "parent": parent, "bounds": bounds, "parent_bounds": parent_bounds,
            }),
            What::Offscreen { bounds, viewport } => json!({
                "bounds": bounds, "viewport": viewport,
            }),
            What::Blank { nodes } => json!({ "nodes": nodes }),
            What::NestedVirtualizer { scroller, items } => {
                json!({ "scroller": scroller, "items": items })
            }
            What::UnaddressableRows { rows, addressable, extent } => {
                json!({ "rows": rows, "addressable": addressable, "item_extent": extent })
            }
            What::Dropped { dropped, capacity } => json!({ "dropped": dropped, "capacity": capacity }),
            What::Unwired { handler } => json!({ "handler": handler }),
        }
    }
}

/// A transition — the push half of the surface.
pub(crate) struct LogEntry {
    pub frame: u64,
    pub event: &'static str,
    pub code: &'static str,
    pub idx: u32,
    /// As [`Finding::row`].
    pub row: (u64, u32),
    pub message: String,
}

pub(crate) struct Auditor {
    /// Findings true as of the last recorded frame; `ui.lint` reads this,
    /// so queries cost nothing and the work happens once per frame.
    current: Vec<Finding>,
    /// What the intrinsic probe measures text with. The block stand-in
    /// unless the host installs its own — see `natural`.
    pub(crate) measure: Box<dyn fulgurite::TextMeasure>,
    /// The host's row density (M92/T92.56): the probe's re-layout restores
    /// a widget's row extent, so it lays out at the density the frame did.
    pub(crate) density: f32,
    /// The host's palette in force (M64/T64.12): a widget can read a
    /// palette role at layout for its paint (`Selectable`'s highlight), so
    /// the probe's re-layout must see the frame's palette or it leaves
    /// [`LayoutCx::new`](fulgurite::LayoutCx::new)'s light one behind it.
    pub(crate) palette: fulgurite::style::Palette,
    /// Scratch state array for the intrinsic probe. Kept across frames so
    /// it stops allocating after the first.
    scratch: Vec<NodeState>,
    log: VecDeque<LogEntry>,
    dropped: u64,
    seeded: bool,
    /// Sorted finding keys for this frame and the previous one, retained
    /// so the presence diff allocates nothing. See `record`.
    now_keys: Vec<Key>,
    was_keys: Vec<Key>,
    /// The findings buffer not currently held by `current`.
    spare: Vec<Finding>,
    /// Each node's nearest ancestor that clips its children
    /// ([`fulgurite::ops::clips_at`]: by type or, M64/T64.11, by
    /// `overflow: clip`), or [`NO_CLIP`] —
    /// what `W1002` compares a node with before the root (M55/T55.6).
    /// Kept across frames, like `scratch`.
    clip_of: Vec<u32>,
    /// A row template's subtree sizes and liveness — M102/T102.3;
    /// retained like `clip_of`.
    row_sizes: Vec<u32>,
    row_live: Vec<bool>,
    /// Whether each node is under a closed popup (`Node::content_absent`),
    /// retained between frames like `clip_of`.
    absent: Vec<bool>,
}

/// `clip_of`'s "no clipping ancestor".
const NO_CLIP: u32 = u32::MAX;

/// Whether rect `r` lies entirely outside rect `v`.
fn outside(r: [f32; 4], v: [f32; 4]) -> bool {
    r[2] <= v[0] || r[0] >= v[2] || r[3] <= v[1] || r[1] >= v[3]
}

impl Default for Auditor {
    fn default() -> Self {
        Auditor {
            current: Vec::new(),
            measure: Box::new(fulgurite::BlockMetrics),
            density: 1.0,
            palette: fulgurite::style::Palette::LIGHT,
            scratch: Vec::new(),
            log: VecDeque::new(),
            dropped: 0,
            seeded: false,
            now_keys: Vec::new(),
            was_keys: Vec::new(),
            spare: Vec::new(),
            clip_of: Vec::new(),
            row_sizes: Vec::new(),
            row_live: Vec::new(),
            absent: Vec::new(),
        }
    }
}

impl Auditor {
    /// **`W1013` and `W1014` inside every arena's materialized rows** —
    /// M102/T102.3 (R-g-close-38, `docs/plan-cleanup-m102.md`).
    ///
    /// The walk above reads the main table, and a `Repeat`'s, `List`'s or
    /// `Dyn`'s rows are off it: a row whose bind forgot a button's
    /// handler, or a row chooser given more entries than it holds, was
    /// never reported. Each finding here is keyed with its owner's index,
    /// its data row and its template node, so a row that closes and
    /// another that opens are two transitions, not none.
    ///
    /// Only the two findings a node answers for itself (`NodeStats`):
    /// the geometric ones need the probe, which lays a node out in the
    /// main state array, and a row's states are its owner's. The owner is
    /// a main-table node of its own, so asking each one reaches every
    /// arena once (`Node::arena_rows`: a wrapper does not forward it).
    /// **Not walked: an arena inside a row** (a repeater in a repeater's
    /// row), whose rows no main-table node can name.
    fn rows(&mut self, tree: &TreeRef, out: &mut Vec<Finding>, live: &[bool]) {
        for (i, &alive) in live.iter().enumerate().take(tree.table.len()) {
            if !alive || !tree.styles[i].visible {
                continue;
            }
            let node = tree.root.node(i);
            let Some(rows) = node.arena_rows() else { continue };
            crate::subtree_sizes(rows.table, &mut self.row_sizes);
            for row in rows.first..rows.first.saturating_add(rows.len) {
                // The style row this row's own classes pick (M104, #8).
                let style = rows.styles.for_bits(node.arena_row_classes(row));
                self.row_live.clear();
                self.row_live.resize(rows.table.len(), false);
                let (sizes, live) = (&self.row_sizes, &mut self.row_live);
                // Table order, so a parent's liveness is known before its
                // children's (M102/T102.20: a walk, not `&dyn Node` per
                // index, which cost every `observe` build its row
                // inlining).
                node.arena_row_stats(row, &mut |k, count, stats: &NodeStats| {
                    let Some(desc) = rows.table.get(k) else { return };
                    // As `live_nodes_with` on the main table: a stand-in
                    // answers with a larger subtree, and its liveness
                    // carries down.
                    let p = desc.parent;
                    let alive = count == sizes[k] as usize && (p == fulgurite::NO_PARENT || live[p as usize]);
                    live[k] = alive;
                    if !alive || !style.get(k).is_none_or(|s| s.visible) {
                        return;
                    }
                    let at = (row, k as u32);
                    if let Some(dropped) = stats.dropped.filter(|&d| d > 0) {
                        out.push(Finding {
                            code: codes::CAPACITY_EXCEEDED,
                            idx: i as u32,
                            row: at,
                            what: What::Dropped { dropped, capacity: stats.capacity.unwrap_or(0) },
                        });
                    }
                    if let Some(handler) = stats.unwired {
                        out.push(Finding { code: codes::UNWIRED, idx: i as u32, row: at, what: What::Unwired { handler } });
                    }
                });
            }
        }
    }
}

/// Rows a virtualizer holds that no scroll offset can select.
///
/// Since M44/T44.7 a `Repeat` clamps its geometry to the ceiling, so
/// these rows are cut rather than overlapping; this is the only report
/// that they were (`Repeat::MAX_ADDRESSABLE_EXTENT`).
///
/// Asks the node for its row count and extent through the same
/// `NodeStats`/`Node` surface everything else here uses, so a widget
/// that starts virtualizing is covered without touching this.
fn unaddressable(tree: &TreeRef, i: usize) -> Option<(u64, u64, f32)> {
    let node = tree.root.node(i);
    if !node.virtualizes() {
        return None;
    }
    let mut s = fulgurite::desc::NodeStats::default();
    node.stats(&mut s);
    let rows = s.items?;
    let extent = s.item_extent?;
    if !(extent.is_finite() && extent > 0.0) {
        return None;
    }
    let addressable = (fulgurite::repeat::MAX_ADDRESSABLE_EXTENT / extent) as u64;
    (rows > addressable).then_some((rows, addressable, extent))
}

/// The nearest ancestor of `i` that is a scroll region, if any.
///
/// By kind name rather than by a flag, because that is what the
/// selector vocabulary already uses and what a finding can name back to
/// the author.
fn scrolling_ancestor(
    tree: &TreeRef,
    table: &[fulgurite::desc::NodeDesc],
    i: usize,
) -> Option<usize> {
    let mut p = table[i].parent;
    while p != fulgurite::desc::NO_PARENT {
        let k = p as usize;
        if tree.root.node(k).kind_name() == "scrollview" {
            return Some(k);
        }
        p = table[k].parent;
    }
    None
}

/// What a leaf measured under the two probes.
struct Natural {
    intrinsic: bool,
    size: Size,
}

fn rect(st: &NodeState) -> [f32; 4] {
    [st.pos.x, st.pos.y, st.pos.x + st.size.w, st.pos.y + st.size.h]
}

fn area(st: &NodeState) -> f32 {
    st.size.w.max(0.0) * st.size.h.max(0.0)
}

impl Auditor {
    /// Run the audit for one frame and record transitions.
    ///
    /// `structural_reset` comes from the journal's fingerprint: after a
    /// hot reload the previous frame's node indices address different
    /// nodes, so the old finding set is discarded and everything true now
    /// re-announces itself. An agent that just swapped a dylib wants the
    /// current state of the world, not a diff against a vanished one.
    /// `live` as the journal's — `Agent::frame_done` computes it once
    /// (M48/T48.8) — and the host's own measure and scale for this frame
    /// when it has them (M57/A3).
    pub fn record(
        &mut self,
        frame: u64,
        tree: &mut TreeMut,
        structural_reset: bool,
        live: &[bool],
        host: Option<(&mut dyn fulgurite::TextMeasure, f32)>,
    ) {
        // `found` is the buffer the previous frame's findings vacated:
        // the two alternate, so a frame with findings allocates nothing
        // once both have grown.
        let mut found = std::mem::take(&mut self.spare);
        self.collect(tree, &mut found, live, host);

        if structural_reset {
            self.current.clear();
            self.push_log(LogEntry {
                frame,
                event: "reset",
                code: "",
                idx: 0,
                row: MAIN,
                message: "tree structure changed; findings re-evaluated".into(),
            });
        }

        // Presence diff (never a monotonic seen-set): closed first, so a
        // fix-then-re-break cycle reads in causal order.
        //
        // Membership goes through sorted key buffers rather than a
        // nested `any`: the old form was O(previous x found), and a
        // 1k-node tree in a short viewport legitimately carries ~200
        // below-the-fold findings, so it ran 40,000 comparisons every
        // frame to discover that nothing had changed
        // (`docs/plan-review-fixes.md` F2.3). The buffers are retained,
        // so the diff allocates nothing in steady state.
        let previously = std::mem::take(&mut self.current);
        let (mut now_keys, mut was_keys) =
            (std::mem::take(&mut self.now_keys), std::mem::take(&mut self.was_keys));
        now_keys.clear();
        now_keys.extend(found.iter().map(Finding::key));
        now_keys.sort_unstable();
        was_keys.clear();
        was_keys.extend(previously.iter().map(Finding::key));
        was_keys.sort_unstable();

        for old in &previously {
            if now_keys.binary_search(&old.key()).is_err() {
                self.push_log(LogEntry {
                    frame,
                    event: "closed",
                    code: old.code,
                    idx: old.idx,
                    row: old.row,
                    message: old.message(),
                });
            }
        }
        for f in &found {
            if was_keys.binary_search(&f.key()).is_err() {
                self.push_log(LogEntry {
                    frame,
                    event: "opened",
                    code: f.code,
                    idx: f.idx,
                    row: f.row,
                    message: f.message(),
                });
            }
        }

        self.now_keys = now_keys;
        self.was_keys = was_keys;
        self.spare = previously;
        self.current = found;
        self.seeded = true;
    }

    pub fn current(&self) -> &[Finding] {
        &self.current
    }

    pub fn log_since(&self, since: u64) -> (Vec<&LogEntry>, bool) {
        let entries: Vec<&LogEntry> = self.log.iter().filter(|e| e.frame > since).collect();
        // The ring dropped entries the caller may still be owed.
        let truncated =
            self.dropped > 0 && self.log.front().is_some_and(|e| since.saturating_add(1) < e.frame);
        (entries, truncated)
    }

    fn push_log(&mut self, e: LogEntry) {
        self.log.push_back(e);
        while self.log.len() > LOG_CAPACITY {
            self.log.pop_front();
            self.dropped += 1;
        }
    }

    /// Measure a leaf under both probes: same answer twice means the node
    /// is sized by its own content.
    ///
    /// Goes through [`Node::probe`], not `layout`: probing through
    /// `layout` left every `Label`'s memo keyed on `PROBE_B` and so
    /// forced a re-measure on every following frame — the scar this
    /// module's own docs claim to have learned from, re-earned
    /// (`docs/plan-review-fixes.md` F2.1).
    ///
    /// M2 could retire this entirely: `Shrink` results *are* the
    /// intrinsic sizes. Kept for now because the truncation lint needs
    /// the *unclamped* natural size, which a laid-out `Shrink` node no
    /// longer carries once its parent has squeezed it.
    fn natural(
        root: &mut dyn Node,
        styles: &[fulgurite::Style],
        scratch: &mut [NodeState],
        cx: &mut fulgurite::LayoutCx<'_>,
        i: usize,
    ) -> Natural {
        // Measured with the host's own text stack (`Agent::
        // set_text_measure`), because the question is what *this*
        // frame's layout would have wanted. Measuring with the block
        // stand-in while the window laid out with a real face reported
        // every button of the live tally as truncated — the block's
        // 0.5 em advance is wider than any real digit. The caller builds
        // `cx` once per audit under the frame's scale, density and palette
        // (M92/T92.56, M64/T64.12): a leaf caching a look laid out under
        // any other context paints it on the next frame that skips it.
        let real = scratch[i].constraints;
        let a = root.node_mut(i).probe(cx, PROBE_A, styles, scratch, i);
        let b = root.node_mut(i).probe(cx, PROBE_B, styles, scratch, i);
        // **Put back what the probe disturbed** — M57/A3
        // (`docs/plan-widget-fixes.md`). A widget that caches a layout
        // result — `RichText`'s placed words, a text field's clusters, a
        // strip's label widths, a slider's track — kept the probe's,
        // measured inside a million-pixel box, and painted from it on
        // every frame that did not lay it out again: paragraphs on one
        // line, words split, a caret that always went to the end
        // (`docs/widget-audit.md` X1). `Repeat` met this first (T27.10)
        // and was fixed by an override, which left the shape waiting for
        // the next widget. Laying the leaf out again under the limits the
        // frame gave it restores any cache that is a function of its
        // limits, with no per-widget code.
        //
        // **It also repairs what the frame left stale** (R-agent-7, shown
        // in M91/T91.3): a leaf cache an unmarked write left behind is
        // re-laid here, so a bounded frame after it paints correctly and
        // an agent-attached drive cannot see the missing mark on screen.
        // `fulgurite-shell`'s `tests/shadow_masking.rs`,
        // `the_audit_alone_repairs_the_stale_cache`.
        root.node_mut(i).layout(cx, real, styles, scratch, i);
        Natural { intrinsic: a == b, size: a }
    }

    fn stats(tree: &TreeRef, i: usize) -> NodeStats {
        let mut out = NodeStats::default();
        tree.root.node(i).stats(&mut out);
        out
    }

    fn collect(
        &mut self,
        tree: &mut TreeMut,
        out: &mut Vec<Finding>,
        live: &[bool],
        host: Option<(&mut dyn fulgurite::TextMeasure, f32)>,
    ) {
        // The host's own measure and scale for this frame when it passed
        // them (M57/A3), the installed one otherwise.
        let density = self.density;
        let palette = self.palette;
        let (measure, scale): (&mut dyn fulgurite::TextMeasure, f32) = match host {
            Some((m, s)) => (m, s),
            None => (&mut *self.measure, 1.0),
        };
        let mut cx = fulgurite::LayoutCx::new(measure)
            .with_scale(scale)
            .with_density(density)
            .with_palette(&palette);
        out.clear();
        let st = tree.states;

        self.scratch.clear();
        self.scratch.extend_from_slice(st);

        let viewport = rect(&st[0]);
        let viewport_ok = area(&st[0]) > 0.0;
        let mut anything_visible = false;
        // Content the audit cannot see into. A node that owns an arena
        // keeps its children off the table, so `collect`'s walk never
        // examines them — and asserting "the frame is blank" on the
        // strength of a walk that could not look is exactly the false
        // positive this module's own docs call "the first thing an agent
        // ever sees". `List` escaped it only by accident, because it
        // implements `stats()`; `Either` and `Dyn` did not
        // (`docs/plan-review-fixes.md` F4.4).
        let mut opaque_content = false;

        let table = tree.table;
        // Each node's nearest clipping ancestor, in one pre-order pass: a
        // parent precedes its children in the table, so its entry is
        // already written (M55/T55.6). Only containers are asked.
        self.clip_of.clear();
        self.clip_of.resize(table.len(), NO_CLIP);
        for (i, d) in table.iter().enumerate() {
            if d.parent == fulgurite::desc::NO_PARENT {
                continue;
            }
            let p = d.parent as usize;
            self.clip_of[i] = if fulgurite::ops::clips_at(tree.as_ref().root.node(p), &st[p]) {
                p as u32
            } else {
                self.clip_of[p]
            };
        }
        // Under a node whose content is deliberately absent — a closed
        // popup (`Node::content_absent`). Its leaves have content and no
        // box by design, which is `W1001`'s geometry without its defect.
        // Table order is parents first, so one pass settles each subtree.
        // A retained buffer, as `clip_of` is: `frame_done` allocates
        // nothing in steady state (`tests/alloc_frame_done.rs`), and a
        // fresh `vec!` here was one allocation a frame.
        self.absent.clear();
        self.absent.resize(table.len(), false);
        for (i, d) in table.iter().enumerate() {
            let p = d.parent;
            if p != fulgurite::NO_PARENT {
                self.absent[i] = self.absent[p as usize] || tree.as_ref().root.node(p as usize).content_absent();
            }
        }
        let absent = &self.absent;
        for (i, d) in table.iter().enumerate() {
            let leaf = d.child_count == 0 && !d.is_container();
            let a = area(&st[i]);

            if a > 0.0 && tree.as_ref().root.node(i).arena_count() > 0 {
                opaque_content = true;
            }

            // -- content-bearing checks, leaves only (see module docs) --
            // Only leaves `node_mut(i)` actually answers for. For an
            // index inside a branch that is not laid out it answers with
            // the enclosing container, and probing that at `i` lays its
            // children out from `i` and off the end of `scratch` — see
            // `crate::live_nodes`. Note this is *not* "has area": a leaf
            // with content and no room is `W1001`, which must still
            // fire, and gating on area turned that lint off.
            if leaf && live[i] && !absent[i] {
                let nat = Self::natural(tree.root, tree.styles, &mut self.scratch, &mut cx, i);
                let has_content = nat.intrinsic && nat.size.w > 0.0 && nat.size.h > 0.0;

                if has_content && a > 0.0 {
                    anything_visible = true;
                }

                if has_content && a <= 0.0 {
                    out.push(Finding {
                        code: codes::INVISIBLE,
                        idx: i as u32, row: MAIN,
                        what: What::Invisible { natural: nat.size, size: st[i].size },
                    });
                } else if has_content
                    && (st[i].size.w + EPS < nat.size.w || st[i].size.h + EPS < nat.size.h)
                {
                    out.push(Finding {
                        code: codes::TRUNCATED,
                        idx: i as u32, row: MAIN,
                        what: What::Truncated { natural: nat.size, size: st[i].size },
                    });
                }
            }

            // -- the f32 scroll ceiling (`Repeat::MAX_ADDRESSABLE_EXTENT`) --
            if let Some((rows, addressable, extent)) = unaddressable(&tree.as_ref(), i) {
                out.push(Finding {
                    code: codes::UNADDRESSABLE_ROWS,
                    idx: i as u32, row: MAIN,
                    what: What::UnaddressableRows { rows, addressable, extent },
                });
            }

            // -- W1004: two children of a sequential container collide --
            //
            // Shipped with `#[widget(stack)]` (M11/T11.6), the layout
            // mode this code was reserved against. A stack is exempt by
            // **declaration**, not by geometry: overlapping children are
            // what it is for, and a code that fires on every stack is
            // noise rather than a diagnostic.
            //
            // Direct children only. A child escaping its parent is
            // W1003's business (M55/T55.6); this is about
            // siblings that were each given a slot and did not stay in
            // it.
            if d.child_count > 1 && !tree.as_ref().root.node(i).overlaps_children() {
                let mut kids = [0u32; MAX_CHECKED_SIBLINGS];
                let mut k = 0usize;
                let mut c = d.first_child as usize;
                while k < kids.len() && c != 0 && c < table.len() {
                    if area(&st[c]) > 0.0 {
                        kids[k] = c as u32;
                        k += 1;
                    }
                    c = table[c].next_sibling as usize;
                }
                'pairs: for x in 0..k {
                    for y in (x + 1)..k {
                        let (ra, rb) = (rect(&st[kids[x] as usize]), rect(&st[kids[y] as usize]));
                        let over = [
                            ra[0].max(rb[0]),
                            ra[1].max(rb[1]),
                            ra[2].min(rb[2]),
                            ra[3].min(rb[3]),
                        ];
                        // Strictly greater: sequential placement puts a
                        // child's edge exactly on its neighbour's, and a
                        // shared edge is not an overlap. `EPS` because
                        // those edges are accumulated sums of f32.
                        if over[2] - over[0] > EPS && over[3] - over[1] > EPS {
                            out.push(Finding {
                                code: codes::OVERLAP,
                                idx: i as u32, row: MAIN,
                                what: What::Overlap { a: kids[x], b: kids[y], over },
                            });
                            // One finding per container: the pair is
                            // enough to send someone to the right node,
                            // and N children that all collide would
                            // otherwise report N*(N-1)/2 times.
                            break 'pairs;
                        }
                    }
                }
            }

            // -- A7: a virtualizer inside a scroll region --
            if tree.as_ref().root.node(i).virtualizes() {
                if let Some(scroller) = scrolling_ancestor(&tree.as_ref(), table, i) {
                    let mut s = fulgurite::desc::NodeStats::default();
                    tree.as_ref().root.node(i).stats(&mut s);
                    out.push(Finding {
                        code: codes::NESTED_VIRTUALIZER,
                        idx: i as u32, row: MAIN,
                        what: What::NestedVirtualizer {
                            scroller: scroller as u32,
                            items: s.items.unwrap_or(0),
                        },
                    });
                }
            }

            // -- collections: geometry alone cannot tell an empty list
            //    from a broken one, so ask the widget (NodeStats) --
            let stats = Self::stats(&tree.as_ref(), i);
            // -- W1013: a fixed-capacity widget cut its input (M92/T92.92).
            //    Closed or zero-sized makes no difference: the entries are
            //    missing either way. Only a node that answers for itself
            //    (`live`): a dead index answers with its enclosing container. --
            if let Some(dropped) = stats.dropped.filter(|&n| n > 0 && live[i]) {
                out.push(Finding {
                    code: codes::CAPACITY_EXCEEDED,
                    idx: i as u32, row: MAIN,
                    what: What::Dropped { dropped, capacity: stats.capacity.unwrap_or(0) },
                });
            }
            // -- W1014: a control with no handler (M92/T92.99). Geometry
            //    cannot tell: it lays out and paints as a wired one. Only
            //    a node that answers for itself (`live`), and not one
            //    hidden with its subtree, which nobody can activate. --
            if let Some(handler) = stats.unwired.filter(|_| live[i] && tree.styles[i].visible) {
                out.push(Finding { code: codes::UNWIRED, idx: i as u32, row: MAIN, what: What::Unwired { handler } });
            }
            if let Some(items) = stats.items {
                let shown = stats.materialized.unwrap_or(0);
                // Under the `Length` model a list *fills* its scrollport,
                // so zero height is no longer the signal — a list with
                // rows that materializes nothing is. **Not under a closed
                // popup**: a closed `Select`'s menu is a list with rows
                // and no box by design, the leaves' `W1001` exemption
                // above in collection form (found by the M56 merge's
                // Select drive, the first to lint a menu after it closed).
                if items > 0 && !absent[i] && (shown == 0 || a <= 0.0) {
                    out.push(Finding {
                        code: codes::COLLAPSED_COLLECTION,
                        idx: i as u32, row: MAIN,
                        what: What::Collapsed { items, shown, size: st[i].size },
                    });
                } else if items > 0 && a > 0.0 {
                    anything_visible = true;
                }
            }

            if i == 0 {
                continue;
            }

            // -- W1003: a child outside its parent, and nothing clips it
            //    (M55/T55.6). Geometry first, then the two questions, so
            //    a healthy frame asks no node anything here. --
            let p = d.parent as usize;
            if a > 0.0 {
                let (r, q) = (rect(&st[i]), rect(&st[p]));
                let escaped = r[0] + EPS < q[0] || r[1] + EPS < q[1] || r[2] > q[2] + EPS || r[3] > q[3] + EPS;
                let parent = tree.as_ref().root.node(p);
                if escaped
                    && self.clip_of[i] != p as u32
                    && !parent.overlaps_children()
                    && !parent.floats_children()
                {
                    out.push(Finding {
                        code: codes::OVERFLOW,
                        idx: i as u32, row: MAIN,
                        what: What::Escape { parent: p as u32, bounds: r, parent_bounds: q },
                    });
                }
            }

            // -- offscreen: skip when the root itself is degenerate, or
            //    W1006 would drag every node along with it --
            //
            // **Against the nearest clip first** (M55/T55.6, R16-F1). A
            // node outside its clipping ancestor's rect is scrolled-out
            // content — a row below a scroller's fold — and the review
            // found this firing on exactly those rows, because it
            // compared every node with the root. Only a node inside its
            // clip (or with none) and outside the root is misplaced.
            let c = self.clip_of[i];
            let scrolled_out = c != NO_CLIP && outside(rect(&st[i]), rect(&st[c as usize]));
            if viewport_ok && a > 0.0 && !scrolled_out {
                let r = rect(&st[i]);
                if outside(r, viewport) {
                    out.push(Finding {
                        code: codes::OFFSCREEN,
                        idx: i as u32, row: MAIN,
                        what: What::Offscreen { bounds: r, viewport },
                    });
                }
            }
        }

        self.rows(&tree.as_ref(), out, live);

        if !anything_visible && !opaque_content {
            out.push(Finding {
                code: codes::BLANK,
                idx: 0, row: MAIN,
                what: What::Blank { nodes: tree.table.len() },
            });
        }
    }
}
