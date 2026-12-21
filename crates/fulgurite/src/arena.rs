//! Off-table state, owned in one shape.
//!
//! Five constructs keep node state outside the parallel arrays that the
//! table indexes: [`Repeat`](crate::repeat::Repeat) (a virtualized
//! window), [`List`](crate::hatch::List) (every item),
//! [`Dyn`](crate::hatch::Dyn) (a type-erased island), the enum derive,
//! and [`Assembled`](crate::assemble::Assembled).
//!
//! It was six until 2026-09-04: `Either` kept one arena per branch until
//! T8.0 put both branches on the merged table and deleted them
//! (`docs/either-reopened.md`).
//! Each had hand-rolled the same three things — a `Vec<NodeState>`, a
//! `Vec<Style>` seeded from `defaults()`, and a `slice(k)` accessor —
//! with five separately-written `ensure` bodies between them.
//!
//! This is the storage half, and only the storage half. Placement is
//! genuinely different for each: a repeater positions a scrolled window,
//! a list stacks with spacing, `Dyn` has exactly one child, and
//! `Assembled` rebases into a real table index. Nothing here tries to unify that.
//!
//! `docs/plan-review-fixes.md` F4.1.

// `alloc`, not the std prelude: this crate is `no_std` when the
// `std` feature is off (M13/T13.1), and absent entirely without the
// `alloc` feature (T13.4).
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

use crate::desc::NodeState;
use crate::display::Color;
use crate::style::{Seed, Style};

/// State and style for `items` instances of a template with
/// `node_count` nodes each, laid end to end.
///
/// Keyed on a **runtime** node count rather than a type parameter, so
/// [`Dyn`](crate::hatch::Dyn) — whose content is erased — can hold one
/// too.
///
/// **Requires the `alloc` feature** (default-on). One of the escape
/// hatches M13/T13.4 moved behind it, so that "what does dynamism cost
/// me" is answerable in the type system rather than in prose.
#[derive(Default, Debug, Clone)]
pub struct Arena {
    node_count: usize,
    states: Vec<NodeState>,
    style: Vec<Style>,
    /// The template's row looks, beside its style row (M64/T64.15):
    /// per template, like the style, and written by the arena cascade.
    looks: RowLooks,
    /// **The template's style under each set of its root's dynamic
    /// classes** — M104/T104.6 (#8). A row template whose root declares
    /// dynamic classes (`#[widget_class(dynamic(..))]` on a derived row
    /// that keeps its bits, `#[widget(classes = field)]`) is cascaded once
    /// per combination of them but none, `2^d - 1` style rows of
    /// `node_count` laid end to end, combination `b` at `(b - 1) *
    /// node_count`. A row's bits, which its own bind writes from its data,
    /// pick the style row it is laid out and placed with
    /// ([`Arena::style_for`]); `0` is [`Arena::style`]. So a class on a
    /// row reaches every node of that row, not only its root's colours,
    /// and still **no row instance carries a style**. Empty for a template
    /// that declares none, and for an owner that does not lend it
    /// ([`ArenaMut::classed`]: only `Repeat` does). Host-only
    /// (`rich-style`, as the main table's dynamic classes are).
    #[cfg(feature = "rich-style")]
    classed: Vec<Style>,
}

/// **What a row looks like in one row state** — M64/T64.15
/// (`docs/lss-selectors-decision.md` §7): the template root's three
/// colours as the sheet resolves them with the state held on the root.
/// Only a [`RowLooks`] entry that is present is a look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowLook {
    /// Whether some rule naming a row state matched the root in this
    /// state. A sheet that restates the rest colour in a row rule still
    /// replaces the widget's own tint.
    pub present: bool,
    /// The root's `background`, in this state.
    pub bg: Color,
    /// The root's `color`.
    pub fg: Color,
    /// The root's `border-color`.
    pub border: Color,
}

/// **A template's row looks** — M64/T64.15 (`docs/lss-selectors-decision.md`
/// §7): `:hovered`, `:selected` and both, as rules on a row template's
/// root resolve them. Per arena, which is per template, so **no row
/// instance and no node carries any of it**: the widget that owns the
/// rows ([`Repeat`](crate::repeat::Repeat)) writes the look of a row's
/// state into that row's own [`NodeState`] after the row's layout, in
/// place of the tint it paints with no look.
///
/// Resolved when the arena is cascaded (`style::cascade_deep_with`, and
/// `cascade_arenas_marked` for a new arena), so a sheet, a palette, a
/// `@media` composition or an `@sheet` choice reaches it with the
/// template's style, and the whole-tree mark that follows each of those
/// lays the rows out again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowLooks {
    /// Hovered, selected, both.
    looks: [RowLook; 3],
}

impl RowLooks {
    /// No look: what every arena has until a sheet names a row state.
    pub const NONE: RowLooks = RowLooks { looks: [RowLook { present: false, bg: Color(0, 0, 0, 0), fg: Color(0, 0, 0, 0), border: Color(0, 0, 0, 0) }; 3] };

    /// The look of a row that is `hovered`, `selected`, or both; `None`
    /// for a row in neither, and for a state no rule gives a look.
    #[inline]
    pub fn get(&self, hovered: bool, selected: bool) -> Option<&RowLook> {
        let k = (hovered as usize) | (selected as usize) << 1;
        if k == 0 {
            return None;
        }
        let l = &self.looks[k - 1];
        l.present.then_some(l)
    }

    /// Whether a hovered row has a look, alone or selected too: what
    /// makes a repeater follow the pointer over its rows.
    #[inline]
    pub fn hovers(&self) -> bool {
        self.looks[0].present || self.looks[2].present
    }

    /// Set the look of `hovered` and `selected` (not both false).
    pub fn set(&mut self, hovered: bool, selected: bool, look: RowLook) {
        let k = (hovered as usize) | (selected as usize) << 1;
        if k > 0 {
            self.looks[k - 1] = look;
        }
    }
}

impl Arena {
    pub fn new(node_count: usize) -> Self {
        Arena {
            node_count,
            states: Vec::new(),
            style: Vec::new(),
            looks: RowLooks::NONE,
            #[cfg(feature = "rich-style")]
            classed: Vec::new(),
        }
    }

    /// Nodes per instance.
    #[inline]
    pub fn node_count(&self) -> usize {
        self.node_count
    }

    /// Instances currently held.
    #[inline]
    pub fn len(&self) -> usize {
        if self.node_count == 0 {
            0
        } else {
            self.states.len() / self.node_count
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Size for `items` instances and (re)build the style row from the
    /// template's `seeds`.
    ///
    /// The style row is per *template*, not per instance, which is sound
    /// only because [`crate::widget::Node::defaults`] is required to depend on the type
    /// alone. It was not, and the three hand-written versions of this
    /// each snapshotted one instance's state and never rebuilt — a
    /// `List<Option<Spacer>>` whose first item was `None` styled every
    /// item `Shrink` forever (`docs/plan-review-fixes.md` F3.2).
    /// **Takes the template's seeds, not a live probe** (M26/T26.10).
    /// A seed's `defaults` is the same `fn` the type's `type_defaults`
    /// is, so this asks the type directly — and the probe it replaces
    /// was the last live instance the style path read. `Repeat` built
    /// one `T::default()` per frame purely to hand it over.
    pub fn ensure(&mut self, items: usize, seeds: &'static [Seed]) {
        let want = items * self.node_count;
        if self.states.len() != want {
            self.states.resize(want, NodeState::default());
        }
        self.ensure_style(seeds);
    }

    /// Reserve room for exactly `items` instances, and no more.
    ///
    /// For an owner whose instance count has a stated ceiling
    /// ([`Repeat`](crate::repeat::Repeat)'s window cap, M93/T93.3):
    /// [`Arena::ensure`] grows by `Vec`'s amortized doubling, which can
    /// hold up to twice the instances asked for, and a heap bound stated
    /// per row would then be wrong by that factor. A [`List`](crate::hatch::List)
    /// does not call this: its count is its data's, and an exact
    /// reservation per pushed item would copy the arena on every push.
    pub fn reserve_exact(&mut self, items: usize) {
        let want = items * self.node_count;
        self.states.reserve_exact(want.saturating_sub(self.states.len()));
    }

    /// Drop every instance, keeping the allocation and the style row.
    pub fn clear_instances(&mut self) {
        self.states.clear();
    }

    /// Instance `k`'s states.
    #[inline]
    pub fn slice(&self, k: usize) -> &[NodeState] {
        &self.states[k * self.node_count..(k + 1) * self.node_count]
    }

    /// Instance `k`'s states, mutably.
    #[inline]
    pub fn slice_mut(&mut self, k: usize) -> &mut [NodeState] {
        &mut self.states[k * self.node_count..(k + 1) * self.node_count]
    }

    /// One node of one instance.
    #[inline]
    pub fn node_state(&self, k: usize, node: usize) -> NodeState {
        self.states[k * self.node_count + node]
    }

    /// The style row every instance shares.
    #[inline]
    pub fn style(&self) -> &[Style] {
        &self.style
    }

    /// Build the style row from the template's `seeds` if it is not
    /// already sized.
    ///
    /// The cascade runs *before* the first layout, so the row must exist
    /// by then; `ensure` sizes it alongside the instances, which is too
    /// late. Separated because the cascade has no instance count to give.
    ///
    /// Seeded under `Palette::LIGHT`, having no palette to hand: the arena
    /// cascade puts the host's in, and the pump runs it for an empty sheet
    /// too under any other palette (M94/T94.5, R-h-style-2).
    pub fn ensure_style(&mut self, seeds: &'static [Seed]) {
        if self.style.len() != self.node_count {
            self.style.clear();
            // Exactly: `extend` alone rounds a small row up to `Vec`'s
            // minimum capacity, four `Style`s, which put a one-node
            // repeater 252 B past its stated `heap_bound` (M93/T93.3).
            self.style.reserve_exact(self.node_count);
            self.style
                .extend((0..self.node_count).map(|j| seeds[j.min(seeds.len() - 1)].style(&crate::style::Palette::LIGHT)));
        }
    }

    /// **The style row for a row whose root's dynamic classes are
    /// `bits`** — M104/T104.6: [`Arena::style`] for none, and for a
    /// combination the cascade has not resolved (no rule names a class,
    /// or an owner that lends no variants), else that combination's row.
    #[inline]
    pub fn style_for(&self, bits: u8) -> &[Style] {
        #[cfg(feature = "rich-style")]
        {
            let n = self.node_count;
            let b = bits as usize;
            if b > 0 && b * n <= self.classed.len() {
                return &self.classed[(b - 1) * n..b * n];
            }
        }
        let _ = bits;
        &self.style
    }

    /// The template's row looks (M64/T64.15).
    #[inline]
    pub fn looks(&self) -> &RowLooks {
        &self.looks
    }

    /// The style row and the row looks, mutably — for the cascade, through
    /// [`ArenaMut`].
    #[inline]
    pub fn style_and_looks_mut(&mut self) -> (&mut [Style], &mut RowLooks) {
        (&mut self.style, &mut self.looks)
    }

    /// The style row, the row looks and the class variants, mutably — for
    /// the cascade, through [`ArenaMut`] (M104/T104.6).
    #[cfg(feature = "rich-style")]
    #[inline]
    pub fn style_looks_classed_mut(&mut self) -> (&mut [Style], &mut RowLooks, &mut Vec<Style>) {
        (&mut self.style, &mut self.looks, &mut self.classed)
    }

    /// The style row, mutably — for the cascade.
    #[inline]
    pub fn style_mut(&mut self) -> &mut [Style] {
        &mut self.style
    }

    /// Shared style row and exclusive states from one `&mut self`.
    ///
    /// The five owners each hand-wrote this destructuring so they could
    /// iterate instances while reading the style row; disjoint field
    /// borrows make it legal, and having it once means the pattern is
    /// stated once.
    #[inline]
    pub fn parts(&mut self) -> (&[Style], &mut [NodeState]) {
        (&self.style, &mut self.states)
    }

    /// The style rows, shared: what a reader that picks a row's style by
    /// its classes needs (M104: the agent's per-row audit, through the
    /// `observe`-only `Rows::styles`; not a link, since a build without
    /// `observe` has no `Rows`).
    #[inline]
    pub fn style_rows(&self) -> StyleRows<'_> {
        StyleRows {
            base: &self.style,
            #[cfg(feature = "rich-style")]
            classed: &self.classed,
            node_count: self.node_count,
        }
    }

    /// The style rows, shared, and the states, exclusive: what an owner
    /// that picks a style row per instance needs (M104/T104.6,
    /// [`StyleRows::for_bits`]).
    #[inline]
    pub fn styled_parts(&mut self) -> (StyleRows<'_>, &mut [NodeState]) {
        (
            StyleRows {
                base: &self.style,
                #[cfg(feature = "rich-style")]
                classed: &self.classed,
                node_count: self.node_count,
            },
            &mut self.states,
        )
    }
}

/// **An arena's style rows, borrowed** — M104/T104.6: the one every
/// instance shares and, for a template whose root declares dynamic
/// classes, one per combination of them ([`Arena::style_for`]).
#[derive(Clone, Copy)]
pub struct StyleRows<'a> {
    /// The row for no class on, [`Arena::style`].
    pub base: &'a [Style],
    #[cfg(feature = "rich-style")]
    classed: &'a [Style],
    node_count: usize,
}

impl<'a> StyleRows<'a> {
    /// The row for an instance whose root's dynamic classes are `bits`,
    /// as [`Arena::style_for`] answers it.
    #[inline]
    pub fn for_bits(&self, bits: u8) -> &'a [Style] {
        #[cfg(feature = "rich-style")]
        {
            let (n, b) = (self.node_count, bits as usize);
            if b > 0 && b * n <= self.classed.len() {
                return &self.classed[(b - 1) * n..b * n];
            }
        }
        let _ = (bits, self.node_count);
        self.base
    }
}

/// One off-table arena, exposed for the cross-cutting walks.
///
/// The cascade, the AccessKit emitter, the journal and the audit all
/// walk the table — and every construct that keeps children *off* it was
/// therefore invisible to all four. A stylesheet rule could not reach a
/// repeater's template row, an author id inside one was dead for both
/// styling and agent selectors, and the journal collapsed a whole window
/// into the repeater's single checksum
/// (`docs/plan-review-fixes.md` F4.4, F4.5).
///
/// This is the handle those walks need: the template's own sub-table to
/// walk, something to ask for defaults and kind names, and the shared
/// style row to write.
pub struct ArenaMut<'a> {
    /// The template's own table — what a walk recurses over.
    pub table: &'static [crate::desc::NodeDesc],
    /// This arena's style seeds, one per node of `table`: what the
    /// cascade starts each row from, and the kinds and declared fields
    /// the sheet lint reads. A [`crate::hatch::Dyn`] island has them too.
    ///
    /// **Not an `Option` since M26/T26.10.** It was `None` for a `Dyn`
    /// island, on the reasoning that type erasure put the boxed
    /// content's kinds out of reach of a const array, and the cascade
    /// then asked a live `template` instance for its defaults. It does
    /// not, and the `None` arm cost more than tidiness: the sheet lint
    /// used `Fields::ALL` for those nodes, so `SheetIssue::Unread` could
    /// not fire for anything inside an island. The `template` field went
    /// with it (M94/T94.23, R-h-style-3, removed the doc it left behind).
    pub seeds: &'static [crate::style::Seed],
    /// The style row every instance in this arena shares.
    pub style: &'a mut [Style],
    /// The template's row looks, for an owner whose rows have a hovered
    /// or selected state (M64/T64.15): `Repeat` lends them, and the arena
    /// cascade resolves them from the rules on the template's root. `None`
    /// for a [`List`](crate::hatch::List) and a [`Dyn`](crate::hatch::Dyn),
    /// whose rows have no such state.
    pub looks: Option<&'a mut RowLooks>,
    /// **The template's style under each set of its root's dynamic
    /// classes** (M104/T104.6, [`Arena::style_for`]): `Repeat` lends them,
    /// and the arena cascade sizes and resolves them for a template whose
    /// root declares dynamic classes some rule names. `None` for a
    /// [`List`](crate::hatch::List) and a [`Dyn`](crate::hatch::Dyn): their
    /// rows are styled as the template.
    #[cfg(feature = "rich-style")]
    pub classed: Option<&'a mut Vec<Style>>,
}

/// **An arena's materialized rows, read-only, for the agent's audit** —
/// M102/T102.3 (R-g-close-38, `docs/plan-cleanup-m102.md`).
///
/// The per-frame audit walked the main table only, so an unwired control
/// or a dropped entry inside a row template was never reported:
/// [`ArenaMut`] reaches the template's table and style but not the rows,
/// and [`Node::arena_node`](crate::widget::Node::arena_node) answers only
/// for a row type that can defer. This names the rows the owner holds —
/// data rows `first .. first + len`, each addressed as
/// [`Node::arena_row_stats`](crate::widget::Node::arena_row_stats) takes it
/// — with the template's table and its style rows: the one every
/// instance shares and, since M104, one per combination of the root's
/// dynamic classes, which [`Node::arena_row_classes`](crate::widget::Node::arena_row_classes)
/// picks per row.
#[cfg(feature = "observe")]
#[derive(Clone, Copy)]
pub struct Rows<'a> {
    /// The first materialized data row: a `Repeat`'s window start, `0`
    /// for a `List` and a `Dyn`.
    pub first: u64,
    /// How many rows are materialized.
    pub len: u64,
    /// The template's own table.
    pub table: &'static [crate::desc::NodeDesc],
    /// The style rows: [`StyleRows::for_bits`] with a row's
    /// [`Node::arena_row_classes`](crate::widget::Node::arena_row_classes)
    /// is the row that styles it. Shorter than `table` before the owner's
    /// first cascade, when every node counts as visible.
    pub styles: StyleRows<'a>,
}
