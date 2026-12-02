//! What a frame knows about which subtrees changed —
//! `docs/plan-invalidation.md` T16.7.
//!
//! # The property this exists for
//!
//! The design spec's §2 ranks it first of the four that produce
//! performance: *"a mutation sets a dirty flag that propagates up only
//! until it reaches a relayout boundary… a text change deep in a list
//! costs O(depth-to-boundary), not O(tree)."*
//!
//! It was not built. [`crate::desc::NodeDesc::RIGID`] has been computed
//! by the derive since M8 and read by exactly one thing in the
//! workspace — a diagnostic counter in the agent crate — so every frame
//! lays out, places and paints every node whatever changed. Measured on
//! 2026-09-08: a one-row change in a 10 000-row list spends **176 µs of
//! a 231 µs frame** in layout + place + paint, 76% of it, for 9 999 rows
//! that did not change (`docs/results-competitive.md` §5b).
//!
//! # Why a type parameter, and why the whole-tree walk stays
//!
//! [`Everything`] is a ZST that reports every subtree dirty — today's
//! behaviour exactly — and it is **the oracle**, not a legacy path. This
//! crate has used that shape twice already: `Rebuild` is what
//! `Incremental` is tested against, and a full repaint is what
//! `damage_oracle.rs` compares a partial one to. A bounded walk that
//! cannot be checked against the full walk is a bounded walk nobody can
//! trust, so both live in one binary and a cargo feature is the wrong
//! mechanism (the reasoning M8b/T8b.0 recorded for retention).
//!
//! # Why subtree *ranges*, not a bit per node
//!
//! [`crate::NodeState`] was exactly full at 76 bytes when this was
//! decided — 72 of payload, then `pressed`, `hovered`, `focused` and
//! `focus_ring` filling the last four — and `fixtures/embedded` asserts
//! its size against the RAM budget in `docs/results-embedded.md` (88 B
//! since M86/T86.1, which grew it by four for the same reason). A dirty
//! bit would cost 4 bytes on every node of every tree, including trees
//! that never invalidate anything.
//!
//! It is also unnecessary. The table is DFS pre-order, so **a subtree is
//! a contiguous index range** ([`crate::style::subtree_range`]) — the
//! same property that makes a scoped cascade a slice. "This subtree
//! changed" is therefore two `u32`s, and a set of them is a small array
//! with no allocator behind it.
//!
//! # How a mutation reaches the set
//!
//! Not from here: this module holds the set, and the host fills it. The
//! question was left open when the set was built
//! (`docs/plan-invalidation.md` T16.7) and settled by M33 and M29
//! (`docs/results-damage-precision.md` T29.6 owns the figures). There
//! are two answers, chosen by [`crate::event::App::STATE_IS_SPLIT`]:
//!
//! - **A split application narrows.** Its handlers receive a state type
//!   that excludes the tree, so a handled event can have changed only
//!   the nodes that consumed it, which the host marks, and what the
//!   bindings then wrote. A `#[bind]` marks the node it writes: found by
//!   address, size and node count ([`crate::bind::node_of`],
//!   [`crate::bind::Target`]) and cached per binding site
//!   ([`crate::bind::BindSite`]), so the walk runs once per build — a
//!   cached lookup per write, not nothing.
//! - **An unsplit application marks everything.** A handler taking the
//!   whole application can touch any widget and cannot be narrowed by
//!   its dispatch target without being wrong, so a handler that ran
//!   marks the whole tree. That is the conservative answer, and it
//!   degrades to [`Everything`]'s cost rather than to a wrong frame. A
//!   hand-written [`crate::event::App`] is unsplit unless it says
//!   otherwise.
//!
//! `fulgurite-shell`'s `tests/conservative_marks.rs` pins both.
//!
//! # Pointer and focus state is marked by the host
//!
//! A hover, a press, a release, a focus move and focus becoming visible
//! all change what a node paints without any handler running. The host
//! compares [`crate::event::InputState`]'s `hovered`, `pressed`, `focus`
//! and `focus_visible` across dispatch and marks the subtree of every
//! node whose state changed — the old one and the new one. Until
//! M25/T25.0 nothing did, and under [`Boundaries`] a hovered button kept
//! its resting shade: the derive skipped the clean subtree before the
//! shade was resolved. [`Everything`] lays out every node regardless,
//! which is why the oracle, whose session never hovered, did not see it
//! (`docs/plan-appearance.md` T25.0).
//!
//! **A hover only where something shows it** (M92/T92.62): a node whose
//! style dims or blends on hover, a container, or one under an ancestor
//! carrying `NodeDesc::READS_HOVER` (`crate::driver::shows_hover`). A
//! hover between two plain labels marks nothing and the frame is idle.
//! And **a handled event marks the whole tree only when application code
//! ran** (`crate::pass::Consumed::ran`): a wheel a scroller took marks the
//! scroller, split or not.

use core::ops::Range;

/// How many marked ranges [`Changed::is_clean`] scans rather than
/// halves — M92/T92.61.
const LINEAR_RANGES: usize = 8;

/// The **read** side of a frame's dirty set, borrowed.
///
/// [`Invalidation`] carries an associated const, which makes it not
/// dyn-compatible, and [`crate::cx::LayoutCx`] is deliberately concrete
/// — it threads `&mut dyn TextMeasure` rather than a type parameter,
/// because a type parameter there would be viral through every widget
/// signature and would spend §8's single-type-axis budget. So the query
/// side is this: a plain borrowed view with no trait and no vtable,
/// which a `LayoutCx` can hold and a widget can ask.
///
/// [`Changed::ALL`] is the conservative value and the default, so a
/// `LayoutCx` built the way every existing caller builds one behaves
/// exactly as it did before T16.7.
#[derive(Clone, Copy, Debug)]
pub struct Changed<'a> {
    ranges: &'a [(u32, u32)],
    all: bool,
}

impl Changed<'_> {
    /// Everything is dirty — what a caller that tracks nothing supplies,
    /// and what a set that has overflowed collapses to.
    pub const ALL: Changed<'static> = Changed { ranges: &[], all: true };

    /// Nothing is dirty. Only correct for a frame in which genuinely
    /// nothing was marked; `ALL` is the safe default.
    pub const NONE: Changed<'static> = Changed { ranges: &[], all: false };

    /// Is the subtree occupying `r` untouched this frame?
    ///
    /// `false` when unsure. The question is *intersection*, not
    /// containment: a mark on an ancestor dirties its descendants, and a
    /// mark on a descendant dirties every ancestor whose size may depend
    /// on it.
    ///
    /// **A binary search, not a scan, past a few ranges** — M92/T92.61
    /// (R-g-frame-2). The ranges are disjoint and kept sorted by start, so
    /// their ends are sorted too: the first range ending after `r.start`
    /// is the only one that can meet `r`. Every clean container asks this once a layout,
    /// and the scan it replaces made a frame with many marks cost each of
    /// them one compare per mark: 128 marks laid Ten10 out slower than the
    /// whole walk (`benches --bin invalidation`, `docs/results-frame-cost.md`,
    /// "Many marks").
    #[inline]
    pub fn is_clean(&self, r: Range<usize>) -> bool {
        if self.all || r.start >= r.end {
            return false;
        }
        let (s, e) = (r.start as u32, r.end as u32);
        // A few ranges are scanned: the frame arm's one-change frame read
        // the search 2.5 µs slower than the scan it replaced, whose loop
        // over one or two ranges is cheaper than halving them.
        if self.ranges.len() <= LINEAR_RANGES {
            return !self.ranges.iter().any(|&(rs, re)| rs < e && s < re);
        }
        let k = self.ranges.partition_point(|&(_, re)| re <= s);
        !matches!(self.ranges.get(k), Some(&(rs, _)) if rs < e)
    }

    /// The view to hand content laid out in an **arena** owned by node
    /// `i` — M41/T41.3.
    ///
    /// An arena's indices start again at zero, and this view's ranges
    /// are the main table's, so asking it about an arena node answers a
    /// question about an unrelated main-table range. The honest answer
    /// for arena content is the owner's own: everything, when node `i`
    /// is marked; nothing, otherwise — which leaves a derived container
    /// inside the arena to its constraint check. A view that is already
    /// all-or-nothing (an arena nested in an arena) passes through the
    /// same rule unchanged.
    #[inline]
    pub fn arena_view(self, i: usize) -> Changed<'static> {
        if self.is_clean(i..i + 1) {
            Changed::NONE
        } else {
            Changed::ALL
        }
    }

    /// Whether this view can ever answer `true`. A caller can hoist the
    /// check out of a loop rather than asking per child.
    #[inline]
    pub fn can_skip(&self) -> bool {
        !self.all
    }

    /// The marked ranges, half-open in table index space, or `None` when
    /// everything is marked — M53/T53.2.
    ///
    /// For a walk that has work only **inside** what changed, which the
    /// intersection question [`Changed::is_clean`] cannot drive: a mark
    /// on a node's descendant leaves the node itself clean by that test
    /// (`i..i + 1` does not meet the descendant's range), and the arena
    /// cascade wants exactly the nodes a mark covers
    /// (`crate::style::cascade_arenas_marked`). A [`Boundaries`] set
    /// merges on overlap, so the ranges are disjoint and no index is
    /// yielded twice.
    #[inline]
    pub fn ranges(&self) -> Option<impl Iterator<Item = Range<usize>> + '_> {
        if self.all {
            return None;
        }
        Some(self.ranges.iter().map(|&(s, e)| s as usize..e as usize))
    }
}

/// A frame's dirty set, over subtree index ranges.
///
/// Implementors are cheap to default-construct and must be conservative
/// when in doubt: reporting a clean subtree dirty costs time, reporting
/// a dirty subtree clean costs correctness, and only one of those is
/// recoverable.
///
/// **Closed to other representations** (M92/T92.46, R-g-trait-12).
/// [`view`](Self::view) answers a [`Changed`], which is a borrowed list of
/// index ranges or "everything" and has no other constructor, so a
/// strategy that keeps its marks as anything else (a bit per node, a
/// generation counter) cannot hand them to a layout pass without first
/// writing them out as ranges. That is deliberate: `Changed` is the one
/// concrete view `LayoutCx` threads through every widget, and making it
/// open would put a vtable or a type parameter there. What the trait is
/// open to is **policy**: an implementor outside this crate embeds a
/// [`Boundaries`] and decides what to mark, when to give up and what to
/// count, and answers the embedded set's view
/// (`fixtures/renderer-seam/tests/invalidation.rs` is one, run as a
/// host's strategy against [`Everything`]).
pub trait Invalidation: Default {
    /// Whether this implementation can ever report anything clean.
    ///
    /// `false` for [`Everything`], which lets a consumer compile the
    /// check away entirely rather than branch on a constant.
    const CAN_SKIP: bool;

    /// Mark the half-open index range `r` as changed.
    fn mark(&mut self, r: Range<usize>);

    /// Give up on precision: every subtree is dirty this frame.
    ///
    /// The answer to a resize, a stylesheet change, a structural swap,
    /// or anything else whose blast radius is not known — and to running
    /// out of room, which is why it is not an error.
    fn mark_all(&mut self);

    /// Is the subtree occupying `r` untouched this frame?
    ///
    /// Must return `false` when unsure. Note the question is about
    /// *intersection*, not containment: a mark on an ancestor dirties
    /// its descendants, and a mark on a descendant dirties the ancestor
    /// whose size may depend on it.
    fn is_clean(&self, r: Range<usize>) -> bool;

    /// Start a new frame with nothing marked.
    fn clear(&mut self);

    /// The borrowed read side, for threading through
    /// [`crate::cx::LayoutCx`].
    fn view(&self) -> Changed<'_>;

    /// What this frame has marked, for a test or a probe to read —
    /// M29/T29.3. A mark that was narrowed and a mark that fell back to
    /// everything draw the same frame; only this can tell them apart.
    fn marks(&self) -> Marks;
}

/// A summary of what an [`Invalidation`] holds — M29/T29.3.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    /// Everything is marked.
    pub all: bool,
    /// How many ranges are held, when not `all`.
    pub ranges: usize,
}

/// Everything is dirty, always — today's whole-tree walk, and the
/// oracle every bounded walk is checked against.
///
/// A ZST with a `const CAN_SKIP: bool = false`, so a consumer's
/// `if I::CAN_SKIP && …` compiles to nothing and a `Host<A, R,
/// Everything>` is the code this crate shipped before T16.7.
#[derive(Default, Clone, Copy, Debug)]
pub struct Everything;

impl Invalidation for Everything {
    const CAN_SKIP: bool = false;

    #[inline]
    fn mark(&mut self, _r: Range<usize>) {}
    #[inline]
    fn mark_all(&mut self) {}
    /// Never clean. Not "nothing was marked, so nothing changed" —
    /// this type's whole contract is that it does not track, and
    /// answering `true` here would turn "I don't know" into "I know it
    /// is fine", which is the one direction that loses frames.
    #[inline]
    fn is_clean(&self, _r: Range<usize>) -> bool {
        false
    }
    #[inline]
    fn clear(&mut self) {}
    #[inline]
    fn view(&self) -> Changed<'_> {
        Changed::ALL
    }
    fn marks(&self) -> Marks {
        Marks { all: true, ranges: 0 }
    }
}

/// A bounded set of dirty subtree ranges.
///
/// `N` ranges, inline, no allocator — so this is available in the
/// `no_std` profile at both tiers. Overflowing `N` is not an error and
/// not a panic: the set collapses to "everything", which is slower and
/// still correct. That is the same refusal-rather-than-failure shape
/// [`crate::InputQueue`] uses when it fills.
///
/// Ranges are **merged on overlap** rather than accumulated, so a widget
/// marking itself and then its parent marking the same subtree costs one
/// slot, not two.
#[derive(Clone, Copy, Debug)]
pub struct Boundaries<const N: usize = 16> {
    /// `(start, end)` half-open, in table index space.
    ranges: [(u32, u32); N],
    /// **`usize`, not `u8`** — M26/T26.5. Nothing bounded `N`, so
    /// `Boundaries<300>` stored its 256th range and wrote a length that
    /// wrapped to zero: the set then reported *nothing* marked, every
    /// subtree answered clean, and the frame skipped the whole tree. One
    /// value per `Host`, not per node, so the width costs nothing the
    /// per-node budget cares about.
    len: usize,
    /// Set when a mark did not fit, or when a caller asked for it.
    all: bool,
}

impl<const N: usize> Default for Boundaries<N> {
    fn default() -> Self {
        Boundaries { ranges: [(0, 0); N], len: 0, all: true }
    }
}

impl<const N: usize> Boundaries<N> {
    /// How many ranges this can hold before collapsing to "everything".
    pub const CAP: usize = N;

    /// Ranges currently marked. `0` with [`Boundaries::is_all`] false
    /// means a genuinely still frame.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0 && !self.all
    }

    /// Whether the set has collapsed to "every subtree is dirty".
    ///
    /// Worth exposing: an application whose set collapses every frame is
    /// paying for the machinery and getting nothing, and the only way to
    /// find that out is to ask.
    pub fn is_all(&self) -> bool {
        self.all
    }
}

impl<const N: usize> Invalidation for Boundaries<N> {
    const CAN_SKIP: bool = true;

    /// Add `r` to the set: the stored ranges it overlaps are absorbed,
    /// and their union with `r` is stored in their place.
    ///
    /// **What the absorb loop guarantees**: afterwards every index that
    /// was dirty before, or is in `r`, is dirty, and nothing else is —
    /// the set is the exact union of everything marked since the last
    /// `clear`, until it overflows `N` and collapses to "everything".
    /// Both ends are widened (`min` of the starts, `max` of the ends),
    /// because a nested mark must not *shrink* the ancestor it lands
    /// in: marking 2..10 and then 3..4 leaves 2..10 dirty. Deleting the
    /// `max` passed the whole dev-shape suite until M41/T41.0 (R18-F6);
    /// `tests/invalidate_model.rs` checks it against a bitset now.
    ///
    /// **The stored ranges stay sorted by start** (M92/T92.61), which is
    /// what lets [`Changed::is_clean`] binary-search them. The ranges this
    /// one overlaps are a contiguous run of the sorted array, found by two
    /// searches; they are replaced by their union and the tail is moved
    /// to close the gap, or opened by one to insert a range that overlaps
    /// nothing.
    fn mark(&mut self, r: Range<usize>) {
        if self.all || r.start >= r.end {
            return;
        }
        let (mut s, mut e) = (r.start as u32, r.end as u32);
        // The run that overlaps `s..e`: from the first range ending after
        // `s` to the first starting at or after `e`. Two subtrees either
        // nest or are disjoint, so a merged range is still exactly a
        // subtree — but the arithmetic does not depend on that and stays
        // correct for any range a caller invents.
        let len = self.len;
        let lo = self.ranges[..len].partition_point(|&(_, re)| re <= s);
        let hi = lo + self.ranges[lo..len].partition_point(|&(rs, _)| rs < e);
        if hi > lo {
            s = s.min(self.ranges[lo].0);
            e = e.max(self.ranges[hi - 1].1);
        } else if len >= N {
            // Nothing to absorb and no room for one more.
            self.mark_all();
            return;
        }
        // One slot for the union where `hi - lo` were: the tail moves by
        // `1 - (hi - lo)`.
        let new_len = len + 1 - (hi - lo);
        self.ranges.copy_within(hi..len, lo + 1);
        self.ranges[lo] = (s, e);
        self.len = new_len;
    }

    fn mark_all(&mut self) {
        self.all = true;
        self.len = 0;
    }

    /// Asked of the view, so there is **one** implementation of the
    /// intersection test — M26/T26.5. This was a second copy of
    /// [`Changed::is_clean`], kept in step by a unit test rather than by
    /// construction. Off the frame path: the derive holds a `Changed` and
    /// asks that, so nothing per node pays for the extra borrow.
    fn is_clean(&self, r: Range<usize>) -> bool {
        self.view().is_clean(r)
    }

    fn clear(&mut self) {
        self.len = 0;
        self.all = false;
    }

    fn view(&self) -> Changed<'_> {
        Changed { ranges: &self.ranges[..self.len], all: self.all }
    }
    fn marks(&self) -> Marks {
        Marks { all: self.all, ranges: if self.all { 0 } else { self.len } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_never_clean_even_when_nothing_was_marked() {
        // The oracle's contract: it does not track, so it must not
        // claim to know. A `true` here would be "I don't know" read as
        // "it is fine", which is the direction that loses frames.
        let e = Everything;
        assert!(!e.is_clean(0..1));
        assert!(!e.is_clean(5..9));
        // A compile-time check, the way this crate states the others:
        // `CAN_SKIP` is a const, so `assert!` on it is a lint and a
        // `const _` is the assertion that actually cannot drift.
        const _: () = assert!(!Everything::CAN_SKIP);
    }

    #[test]
    fn a_fresh_set_is_all_dirty_until_a_frame_starts() {
        // Default is `all`, not empty: a set nobody has cleared has not
        // observed a frame, and the first frame must draw everything.
        let b: Boundaries<4> = Boundaries::default();
        assert!(b.is_all());
        assert!(!b.is_clean(0..1));
    }

    #[test]
    fn a_mark_dirties_itself_its_ancestors_and_its_descendants() {
        let mut b: Boundaries<4> = Boundaries::default();
        b.clear();
        // The subtree [4, 8) changed.
        b.mark(4..8);
        assert!(!b.is_clean(4..8), "itself");
        assert!(!b.is_clean(5..6), "a descendant");
        assert!(!b.is_clean(0..20), "an ancestor whose size may depend on it");
        assert!(b.is_clean(8..12), "a later sibling");
        assert!(b.is_clean(0..4), "an earlier sibling");
    }

    #[test]
    fn overlapping_marks_merge_instead_of_filling_the_set() {
        let mut b: Boundaries<2> = Boundaries::default();
        b.clear();
        b.mark(4..8);
        b.mark(6..10); // overlaps
        assert_eq!(b.len(), 1, "merged");
        assert!(!b.is_clean(4..10));
        assert!(b.is_clean(10..12));
    }

    #[test]
    fn overflowing_the_set_collapses_to_everything_rather_than_dropping_a_mark() {
        // Dropping a mark would be a wrong frame; collapsing is a slow
        // one. `InputQueue` refuses the same way when it fills.
        let mut b: Boundaries<2> = Boundaries::default();
        b.clear();
        b.mark(0..1);
        b.mark(4..5);
        assert_eq!(b.len(), 2);
        assert!(b.is_clean(8..9));
        b.mark(8..9);
        assert!(b.is_all(), "collapsed");
        assert!(!b.is_clean(100..101), "and nothing is clean any more");
    }

    #[test]
    fn clear_starts_a_still_frame() {
        let mut b: Boundaries<4> = Boundaries::default();
        b.clear();
        assert!(b.is_empty());
        assert!(b.is_clean(0..99), "nothing changed, so everything may be skipped");
        b.mark_all();
        assert!(!b.is_clean(0..99));
        b.clear();
        assert!(b.is_clean(0..99), "and clearing forgets it again");
    }

    /// M26/T26.5: a set larger than a `u8` counts its ranges correctly.
    ///
    /// `len` was a `u8` with nothing bounding `N`. At 256 marks it wrapped
    /// to zero, and a set that reports zero ranges and `all == false` is a
    /// still frame — so every subtree answered *clean* and a frame that
    /// had marked 256 subtrees skipped all of them. The failure is silent
    /// and total, which is why the fix is a wider counter rather than a
    /// cap that refuses to compile.
    #[test]
    fn a_set_wider_than_a_u8_does_not_wrap_its_length() {
        let mut b: Boundaries<300> = Boundaries::default();
        b.clear();
        // 300 disjoint ranges: (0,1), (2,3), … — none touches another, so
        // none is merged away and the count is exactly the marks made.
        for i in 0..300usize {
            b.mark(i * 2..i * 2 + 1);
        }
        assert_eq!(b.len(), 300, "the length wrapped: 300 marks reported as {}", b.len());
        assert!(!b.is_all(), "the set collapsed instead of holding its marks");
        assert!(!b.is_clean(512..513), "a marked subtree past 255 answered clean");
        assert!(b.is_clean(1..2), "an unmarked gap answered dirty");
    }

    #[test]
    fn the_view_answers_the_same_as_the_owner() {
        let mut b: Boundaries<4> = Boundaries::default();
        b.clear();
        b.mark(4..8);
        let v = b.view();
        for r in [0..4, 4..8, 5..6, 0..20, 8..12] {
            assert_eq!(v.is_clean(r.clone()), b.is_clean(r.clone()), "disagreed on {r:?}");
        }
        assert!(v.can_skip());
        assert!(!Everything.view().can_skip(), "the oracle can never skip");
    }

    #[test]
    fn an_empty_range_is_never_clean() {
        // A degenerate range is a caller mistake, not a licence to skip.
        let mut b: Boundaries<4> = Boundaries::default();
        b.clear();
        assert!(!b.is_clean(5..5));
        b.mark(5..5);
        assert!(b.is_empty(), "and marking one records nothing");
    }
}
