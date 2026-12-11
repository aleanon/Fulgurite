//! Node descriptors, per-node state, and the value types the passes use.
//!
//! **The table is no longer the traversal mechanism** (handoff §5,
//! superseded — see `docs/results-traversal.md`). Layout, paint and hit
//! testing recurse over the widget struct itself; the const table
//! survives for *index addressing*, which the agent surface, the change
//! journal and the ambient audit are all keyed on. That is why `kind`
//! and `offset` are gone: nothing dispatches through the table any more,
//! and nothing recovers a widget from a byte offset.

/// Where a node was declared (handoff §9: source provenance, dev-only).
#[cfg(feature = "observe")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrcLoc {
    pub file: &'static str,
    pub line: u32,
}

#[cfg(feature = "observe")]
impl SrcLoc {
    pub const UNKNOWN: SrcLoc = SrcLoc { file: "", line: 0 };
}

/// One node of the tree, in DFS pre-order (parent before children).
///
/// Structural, plus the two static selector inputs the cascade needs.
/// 48 bytes in a release build and with `a11y` alone, 72 with `observe`
/// (the `src` stamp): 16 of tree links and flags, 32 of `wid`/`classes`
/// fat pointers. Asserted under all three since M54/T54.1
/// (`crates/fulgurite-widgets/tests/desc_size.rs`). The "16 bytes"
/// this comment used to claim predates M1 and was never updated —
/// measured and corrected 2026-09-02.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeDesc {
    pub first_child: u32,
    pub parent: u32,
    pub next_sibling: u32,
    pub child_count: u16,
    pub flags: u8,
    #[cfg(feature = "observe")]
    pub src: SrcLoc,
    /// Author id (`#[widget_id("save")]`). Two jobs: the agent-facing
    /// stable address (table indices shift under source edits), and an
    /// `#id` selector for the cascade — which is why it is *not* gated
    /// behind `observe` any more.
    pub wid: &'static str,
    /// Style classes (`#[widget_class("row", "striped")]`), matched by
    /// the cascade. Static per node, like `wid`. **A dynamic class**
    /// (M64/T64.8, `dynamic("pos")`) is stored after the static ones with
    /// [`crate::style::DYN_PREFIX`] before its name, so no static match
    /// meets it; the `k`-th such entry is slot `k` of the node's
    /// [`crate::style::Classes`], and [`NodeDesc::DYN_CLASSES`] is set.
    pub classes: &'static [&'static str],
}

impl NodeDesc {
    pub const RIGID: u8 = 1 << 0;
    /// Has children (table children, or off-table content it places).
    pub const CONTAINER: u8 = 1 << 1;
    /// Can take keyboard focus.
    pub const FOCUSABLE: u8 = 1 << 2;
    /// **A press here leaves focus where it is.** A press normally moves
    /// focus to the deepest focusable node on its hit chain, or clears it
    /// — what clicking the background does. A popup list that belongs to
    /// a field is neither: a combobox's field keeps focus while its list
    /// is open, as a browser's input does when its suggestion list is
    /// clicked. Without this the press blurred the field, the field's
    /// "abandoned query" revert cleared the filter, and the release chose
    /// by position in the *unfiltered* list (a combobox filtered to
    /// Apple, apricot chose Banana).
    pub const KEEPS_FOCUS: u8 = 1 << 3;
    /// **Tell this node when it enters or leaves the view** — M85/T85.3.
    ///
    /// A host scans its table once, at construction, for nodes carrying
    /// this bit, and after every `place` decides whether each one is in
    /// view: not gone, and its rect meets the window and every ancestor
    /// that answers `Node::clips_children`. A change is delivered on the
    /// next pump as [`crate::event::Event::Visibility`], then to the
    /// node's handler asked with [`crate::event::NodeSel::visibility`].
    /// A table with no node carrying it costs one empty-slice check per
    /// frame (`docs/plan-layout-input.md`, Decisions).
    pub const WATCHES_VIEW: u8 = 1 << 4;
    /// **This node may ask to be painted in the overlay phase**
    /// ([`crate::display::Painter::defer`]) — M85/T85.6, `fix(T15.0)`.
    ///
    /// Every widget that calls `defer` sets it on its own entry (`Popup`
    /// and `Veil` do). An arena owner — `List`, `Repeat` — reads it over
    /// its item's table as a `const` (`crate::widget::table_has_flag`):
    /// only an item type that can defer is painted with
    /// [`crate::display::Painter::in_arena`] around it, and only its
    /// `Node::arena_node` (behind `alloc`) resolves a node. For any other
    /// item both compile away. That is not a nicety: resolving a node
    /// hands out `&dyn Node`, which instantiates a vtable for the item
    /// type, and in the frame arm a `List<Label>` whose labels gained one
    /// laid out **24.0 µs where it had laid out 19.1** (LTO stopped
    /// inlining the label's `layout` into the list's loop;
    /// `docs/results-layout-input.md`, "fix(T15.0)"). **A widget that
    /// defers without this bit** is painted with no arena origin, and
    /// inside an arena its deferral names a main-table node again — the
    /// defect this exists to fix.
    pub const DEFERS: u8 = 1 << 5;
    /// **This node's layout or paint reads a descendant's `hovered` bit**
    /// — M92/T92.62 (R-g-frame-3).
    ///
    /// The host marks a node whose hover bit moved only where something
    /// can show it: the node's own style dims or blends on hover, or the
    /// node is a container, or an ancestor carries this bit. Otherwise a
    /// hover is a frame that changes no pixel, and the idle skip takes it.
    /// `Tooltip` sets it on its own entry, because it opens from its
    /// content's bit. **A widget that reads the bit without it** keeps
    /// last frame's look under `Boundaries` while `Everything` shows the
    /// new one, which the shadow oracle reports.
    pub const READS_HOVER: u8 = 1 << 6;
    /// **Declares a dynamic class** — M64/T64.8 (`docs/plan-lss-parity.md`):
    /// some entry of [`NodeDesc::classes`] starts with
    /// [`crate::style::DYN_PREFIX`]. Set by [`NodeDesc::with_classes`], so
    /// the derive never names it; the cascade tests it once a node and looks
    /// for a dynamic class only where it is set.
    pub const DYN_CLASSES: u8 = 1 << 7;

    /// Placeholder for const table construction; every slot is overwritten.
    pub const EMPTY: NodeDesc = NodeDesc::new(0, NO_PARENT, 0, 0, 0);

    pub const fn new(
        first_child: u32,
        parent: u32,
        next_sibling: u32,
        child_count: u16,
        flags: u8,
    ) -> NodeDesc {
        NodeDesc {
            first_child,
            parent,
            next_sibling,
            child_count,
            flags,
            #[cfg(feature = "observe")]
            src: SrcLoc::UNKNOWN,
            wid: "",
            classes: &[],
        }
    }

    /// Stamp source provenance. A no-op unless `feature = "observe"`, so
    /// derive-emitted code calls it unconditionally at zero release cost.
    #[allow(unused_mut, unused_variables)]
    pub const fn with_src(mut self, file: &'static str, line: u32) -> Self {
        #[cfg(feature = "observe")]
        {
            self.src = SrcLoc { file, line };
        }
        self
    }

    /// Stamp an author id.
    pub const fn with_id(mut self, id: &'static str) -> Self {
        self.wid = id;
        self
    }

    /// Stamp style classes, and [`NodeDesc::DYN_CLASSES`] when one of them
    /// is dynamic (M64/T64.8).
    ///
    /// **At most [`Classes::MAX`](crate::style::Classes::MAX) dynamic ones**
    /// (M96/T96.18, R-j-style-5): a dynamic class is one of the four bits
    /// of [`StateSet::DYNAMIC`](crate::style::StateSet::DYNAMIC), and a
    /// fifth shifted past bit 15. The derive refuses a fifth on a field;
    /// this refuses it for a hand-written node, at compile time where the
    /// node is a `const`, which is every table.
    pub const fn with_classes(mut self, classes: &'static [&'static str]) -> Self {
        self.classes = classes;
        self.flags &= !Self::DYN_CLASSES;
        let (mut k, mut dynamic) = (0, 0);
        while k < classes.len() {
            let b = classes[k].as_bytes();
            if !b.is_empty() && b[0] == crate::style::DYN_PREFIX {
                self.flags |= Self::DYN_CLASSES;
                dynamic += 1;
            }
            k += 1;
        }
        assert!(
            dynamic <= crate::style::Classes::MAX,
            "a node declares at most Classes::MAX (4) dynamic classes"
        );
        self
    }

    #[inline]
    pub const fn is_rigid(&self) -> bool {
        self.flags & Self::RIGID != 0
    }

    #[inline]
    pub const fn is_container(&self) -> bool {
        self.flags & Self::CONTAINER != 0
    }

    #[inline]
    pub const fn is_focusable(&self) -> bool {
        self.flags & Self::FOCUSABLE != 0
    }

    /// Whether a press on this node leaves focus alone —
    /// [`NodeDesc::KEEPS_FOCUS`].
    pub const fn keeps_focus(&self) -> bool {
        self.flags & Self::KEEPS_FOCUS != 0
    }
}

/// `parent` value of a tree root.
pub const NO_PARENT: u32 = u32::MAX;

/// Deepest recursion the framework accepts. A tree deeper than this
/// fails to compile (the derive asserts `DEPTH <= MAX_DEPTH`) — with
/// `Dyn` (behind `alloc`) the documented exception, since type erasure
/// hides its content's depth from that arithmetic.
///
/// **This is a runaway-recursion backstop, not a stack budget**, and
/// the two were conflated until 2026-09-07. It exists so a runaway
/// recursion does not compile; it says nothing about how
/// much stack a *given* tree uses, because that depends on the tree's
/// own levels and not on this cap. At [`WRAPPER_STACK_BYTES`] a level a
/// 64-deep tree would want ~20 KB, which is nothing on a desktop and
/// more than twice `docs/results-embedded.md`'s whole 8 KB budget — so reading
/// this constant as the embedded budget would be wrong in both
/// directions.
///
/// The budget is enforced separately, by [`tree_stack_bytes`] over a
/// tree's own levels (M98/T98.24), and only where an application asks:
/// [`assert_stack_budget!`](crate::assert_stack_budget) names it, and
/// `fixtures/embedded` does it at compile time. A tree deeper than a
/// device's stack but under this cap compiles without that ask
/// (M94/T94.23, R-h-embedded-2).
pub const MAX_DEPTH: usize = 64;

/// **The stack model, per derived type** — M98/T98.24
/// (R-m-embedded-docs-goals-1 and -2; the owner's Q1).
///
/// Every [`Widget`](crate::Widget) carries [`Widget::STACK`](crate::Widget::STACK),
/// the stack its subtree's levels cost on a cold frame **beyond**
/// [`STACK_BASE_BYTES`], and a level's cost is **its own plus the largest
/// of its children's**, as `DEPTH` takes a maximum: a shallow path of
/// expensive levels can cost more than the deepest path of cheap ones.
///
/// Until M98 the model was one slope, `depth × 304`, fitted to one shape
/// (a column with a single child). A level's frame grows with its number
/// of children — the derive's layout keeps a size per child — so a column
/// whose nested child sits between two labels grows about 360 B a level,
/// and R7 measured a 12-deep tree of them at 4,424 B while the slope
/// admitted it under 4,096. Swept under qemu on the `size` profile over
/// columns and rows with 1 to 32 children, `stack`, `wrap`, `grid`, a
/// derived enum and every hand-written container
/// (`docs/results-embedded.md`, "The stack model per derived type"), a
/// derived row or column costs [`LEVEL_STACK_BYTES`] plus
/// [`LINE_CHILD_STACK_BYTES`] per child, every other derived level
/// [`LEVEL_STACK_BYTES`] plus [`CHILD_STACK_BYTES`] per child or variant,
/// a hand-written container [`WRAPPER_STACK_BYTES`], and a leaf
/// [`LEAF_STACK_BYTES`] unless it measured more and says so.
///
/// **A model to assert a budget against, not a measurement.** A widget
/// whose own frame grew is caught by `just stack`'s qemu run, which judges
/// every series it sweeps against this model and fails when one measures
/// over it, or grows faster than it; nothing at compile time can see a
/// frame.
pub const LEVEL_STACK_BYTES: usize = 288;

/// What each child adds to a derived **row or column**'s level —
/// [`LEVEL_STACK_BYTES`]' per-child term (M98/T98.24).
///
/// Swept from 1 to 32 children, a level grows 304, 336, 360, 376, 456,
/// 624 and 856 B; 288 + 24 per child meets the two- and three-child
/// levels exactly and bounds the rest (`docs/results-embedded.md`, "The
/// stack model per derived type").
pub const LINE_CHILD_STACK_BYTES: usize = 24;

/// What each child or variant adds to a derived `stack`, `wrap`, `grid` or
/// enum level (M98/T98.24): their layouts keep no per-child run, and from
/// 1 to 16 children they grow at most 304 B a level.
pub const CHILD_STACK_BYTES: usize = 2;

/// A hand-written container's own level — `Card`, `ScrollView`, `Popup`,
/// `Repeat` and the rest (M98/T98.24): the largest measured is
/// 296 B (`ScrollView`, `Labelled`), and it is the old single slope's
/// figure, so every level that model admitted it still admits. `Option`
/// and `Either` are priced by their own terms ([`OPTION_STACK_BYTES`],
/// [`EITHER_STACK_BYTES`]).
pub const WRAPPER_STACK_BYTES: usize = 304;

/// What an `Option<W>` adds over `W` — M100/T100.18
/// (R-o-embedded-docs-goals-1). It adds no node and no depth, and was
/// priced at 0 B: a column holding its child as `Some` between two labels
/// grew 400 B a level on `size` against the column's 360 (376 on
/// `release`), so the sweep ran over the model from depth 9. 48 B is the
/// largest step over the column's measured on either profile, 40 B, plus
/// 8 (`docs/results-embedded.md`, "`Option` and `Either`, priced by what
/// they cost").
pub const OPTION_STACK_BYTES: usize = 48;

/// An `Either`'s own level — M100/T100.18 (R-o-embedded-docs-goals-1).
/// It was priced as a wrapper, 304 B, and an `Either` nest grows 54 B a
/// level on `size` (largest step 56) and 82 B on `release` (largest step
/// 128): 128 B is that step, and every depth of both profiles sits under
/// the model (`docs/results-embedded.md`, "`Option` and `Either`, priced
/// by what they cost").
pub const EITHER_STACK_BYTES: usize = 128;

/// A leaf's frame, beyond [`STACK_BASE_BYTES`] (M98/T98.24): the largest
/// any leaf of the leaf tier measured as a tree of its own, in either
/// tier (`TextArea`, 224 B over the base with `alloc`), plus 16 B. A leaf
/// that measured more (`Selectable`, `NumberInput`) declares its own
/// figure beside its impl.
pub const LEAF_STACK_BYTES: usize = 240;

/// A derived level's own cost: `per_child` × `children` over
/// [`LEVEL_STACK_BYTES`]. The derive passes [`LINE_CHILD_STACK_BYTES`]
/// for a row or column and [`CHILD_STACK_BYTES`] otherwise.
pub const fn level_stack_bytes(per_child: usize, children: usize) -> usize {
    LEVEL_STACK_BYTES + per_child * children
}

/// The larger of two subtree costs — what a container with two children
/// adds to its own level. `const`, for hand-written impls.
pub const fn max_stack(a: usize, b: usize) -> usize {
    if a > b {
        a
    } else {
        b
    }
}

/// Stack a frame costs before any level of the tree — the model's
/// **intercept**, M52/T52.6 (R11-F3).
///
/// The model was a slope per level alone, and the real
/// stack exceeded it at every depth: a frame also pays for the layout
/// and paint entry points, the measurer and the painter's own calls,
/// none of which is a level. `just stack` fails if a frame on the `size`
/// profile stops fitting under the model (Cargo's `release` profile is
/// not held to it, [`tree_stack_bytes`]).
///
/// **416 B since M97/T97.16**, kept by M98/T98.24's per-type model: the
/// levels and leaves are what changed, and every swept tree measures at
/// or under the base plus its levels on `size` (`docs/results-embedded.md`,
/// "The stack model per derived type"). Until M100/T100.18 the sweep held
/// no `Option` and no `Either`, and an `Option` nest measured over it from
/// depth 9; the sweep's series are held to the source's containers since
/// (`tools/source-index/tests/stack_series.rs`).
pub const STACK_BASE_BYTES: usize = 416;

/// Stack a cold frame of `W` costs, in bytes, by the model:
/// [`STACK_BASE_BYTES`] plus [`Widget::STACK`](crate::Widget::STACK)
/// (M98/T98.24) — **on the `size` profile**, the root manifest's
/// `[profile.size]`, D15's shipping profile, which `just stack` gates.
///
/// **Not on Cargo's `release` profile** (M96/T96.18, R-j-embedded-1; the
/// owner's Q1): there the frames are measured and recorded, and they run
/// over this model; the dev profile's are several times larger.
/// `docs/results-embedded.md`, "The stack, under each", has all three. A
/// firmware that holds this model to its stack ships the `size` profile,
/// or measures its own.
///
/// `const`, so an application can assert its own budget at compile time
/// rather than discovering an overflow on a device:
///
/// ```
/// use fulgurite::desc::tree_stack_bytes;
/// # use fulgurite::StaticTree;
/// # use fulgurite_widgets::ops::Label;
/// #[derive(StaticTree, Default)]
/// #[widget(column)]
/// struct Ui { title: Label, body: Label }
/// // 416 + (288 + 2 × 24) + 240 = 992 B by the model; 4 KB is the budget.
/// assert_eq!(tree_stack_bytes::<Ui>(), 992);
/// const _: () = assert!(tree_stack_bytes::<Ui>() <= 4096);
/// ```
///
/// **An estimate checked by measurement, not a measurement.** It cannot
/// see a widget whose own frame grew, because the consts do not change;
/// that is what `just stack`'s qemu run is for.
///
/// **A cold frame, painted whole** (M95/T95.16, R-i-embedded-2; the
/// owner's Q2): layout and paint into a painter that draws nowhere. A
/// panel without a framebuffer runs a partial update — `Recording` over
/// `Streaming` into a band — whose fixed cost is larger; that path has a
/// model of its own, [`partial_tree_stack_bytes`].
pub const fn tree_stack_bytes<W: crate::Widget>() -> usize {
    STACK_BASE_BYTES + W::STACK
}

/// Stack a partial update costs before any level of the tree — the
/// partial path's model's **intercept**, M95/T95.16 (R-i-embedded-2; the
/// owner's Q2: a second model, not the first one scaled).
///
/// The partial path lays out what changed, walks the tree once into a
/// `Recording` over `Streaming` to learn the damage, and walks it again
/// per band of each damaged region: the retention and the band machinery
/// are frames a cold frame does not have, at any depth. Its levels cost
/// what a cold frame's do — swept on the same shapes, a level adds the
/// same bytes on both paths (`docs/results-embedded.md`, "The stack model
/// per derived type") — so the path shares [`Widget::STACK`](crate::Widget::STACK)
/// and differs by this intercept.
///
/// **1,344 B since M98/T98.24**, refitted to keep the device tree's
/// partial update at the 2,424 B T95.16 judged (2,384 B measured, 40 B
/// of headroom): left at M97's 1,512 over the new levels it would have
/// given that update 168 B more room than it uses.
pub const PARTIAL_STACK_BASE_BYTES: usize = 1_344;

/// Stack one **partial update** of `W` costs, in bytes, by the model:
/// [`PARTIAL_STACK_BASE_BYTES`] plus [`Widget::STACK`](crate::Widget::STACK).
/// `just stack` judges the fixture's two partial updates and its sweep of
/// the path against it, **on the `size` profile**, as [`tree_stack_bytes`]
/// is.
///
/// ```
/// use fulgurite::desc::partial_tree_stack_bytes;
/// # use fulgurite::StaticTree;
/// # use fulgurite_widgets::ops::Label;
/// #[derive(StaticTree, Default)]
/// #[widget(column)]
/// struct Ui { title: Label }
/// // A one-label tree, updated in bands: 1,344 + 312 + 240 by the model.
/// assert_eq!(partial_tree_stack_bytes::<Ui>(), 1_896);
/// const _: () = assert!(partial_tree_stack_bytes::<Ui>() <= 4096);
/// ```
pub const fn partial_tree_stack_bytes<W: crate::Widget>() -> usize {
    PARTIAL_STACK_BASE_BYTES + W::STACK
}

/// **A stack budget a firmware opts into**, by name — M94/T94.23
/// (R-h-embedded-2, D4): `assert_stack_budget!(Ui, 8 * 1024)` fails the
/// build when [`tree_stack_bytes`] of `Ui` is over the budget — the base
/// plus `Ui`'s levels, each by its own shape and child count since
/// M98/T98.24 (R-m-embedded-docs-goals-1: one slope per level admitted a
/// 12-deep tree of three-child rows under 4,096 B, and it used 4,424).
///
/// The derive asserts only `DEPTH <= MAX_DEPTH`, a runaway-recursion
/// backstop worth ~20 KB of model stack, so a tree deeper than a device's
/// stack compiles unless the application asks: a 40-deep tree, ~14 KB by
/// the model, builds for thumb. This is the asking. It shares
/// [`tree_stack_bytes`]' limit — a model, blind to a widget whose own
/// frame grew — so `just stack`'s qemu run stays the measurement; and its
/// profile: the model holds on the `size` profile, not on Cargo's
/// `release` (M96/T96.18, R-j-embedded-1).
///
/// **It promises a cold frame, painted whole** (M95/T95.16,
/// R-i-embedded-2; the owner's Q2), and no more. A firmware that updates
/// its panel in bands uses more: the fixture's device tree passes
/// `assert_stack_budget!(DeviceUi, 2048)` (1,496 B by the model) and its
/// caret update uses 2,384 B under qemu. Such a firmware holds
/// [`partial_tree_stack_bytes`] to its budget too, with a `const` assert.
///
/// ```
/// # use fulgurite::{StaticTree, Widget};
/// # use fulgurite_widgets::ops::Label;
/// #[derive(StaticTree, Default)]
/// #[widget(column)]
/// struct Ui { title: Label }
/// fulgurite::assert_stack_budget!(Ui, 8 * 1024);
/// ```
///
/// Refused, the build names the tree and the budget
/// (`crates/fulgurite-macros/tests/ui/fail_stack_budget_40_deep.rs`
/// pins the message).
#[macro_export]
macro_rules! assert_stack_budget {
    ($tree:ty, $budget:expr $(,)?) => {
        const _: () = ::core::assert!(
            $crate::desc::tree_stack_bytes::<$tree>() <= $budget,
            ::core::concat!(
                "`",
                ::core::stringify!($tree),
                "` is deeper than its stack budget `",
                ::core::stringify!($budget),
                "` allows by the model (`fulgurite::tree_stack_bytes`; `just stack` measures)"
            )
        );
    };
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Constraints {
    pub min_w: f32,
    pub max_w: f32,
    pub min_h: f32,
    pub max_h: f32,
}

impl Constraints {
    pub const fn tight(w: f32, h: f32) -> Self {
        Constraints { min_w: w, max_w: w, min_h: h, max_h: h }
    }

    pub const fn loose(w: f32, h: f32) -> Self {
        Constraints { min_w: 0.0, max_w: w, min_h: 0.0, max_h: h }
    }

    #[inline]
    pub fn clamp(&self, s: Size) -> Size {
        Size {
            w: crate::num::clamp(s.w, self.min_w, self.max_w),
            h: crate::num::clamp(s.h, self.min_h, self.max_h),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

/// Per-node layout output, one slot per table entry — the
/// `[NodeState; NODE_COUNT]` from handoff §3.
#[derive(Clone, Copy, Debug, Default)]
pub struct NodeState {
    pub constraints: Constraints,
    pub size: Size,
    pub pos: Point,
    /// Resolved paint attributes, stamped from `Style` during layout.
    ///
    /// `paint` and `hit` do not take `&[Style]` — only `layout` and
    /// `place` do — so a widget cannot read its own colour at paint time.
    /// Rather than thread a fourth parameter through every `Node` method
    /// and every hatch (the change A2 of
    /// `docs/text-and-scrolling-decisions.md` first proposed and then
    /// rejected), the cascade's answer is copied into the state array
    /// the paint pass already carries.
    pub fg: crate::display::Color,
    pub bg: crate::display::Color,
    pub radius: f32,
    pub font_size: f32,
    pub font_weight: f32,
    pub shadow: f32,
    /// `Style::shadow_color` and `Style::shadow_offset`, resolved —
    /// M63/T63.6, for the reason `fg` is here: `paint` has no `&[Style]`,
    /// and a shadow's look is handed to [`crate::Painter::shadow`] by
    /// [`crate::ops::shadow`]. Six bytes: `NodeState` grew 88 → 96 B
    /// (`tests/cursor.rs`), with two left.
    pub shadow_color: crate::display::Color,
    /// See [`NodeState::shadow_color`].
    pub shadow_offset: crate::style::ShadowOffset,
    /// Resolved padding as (left, top, right, bottom), so `paint` can
    /// inset content without `&[Style]`.
    pub pad: (f32, f32, f32, f32),
    /// The pointer is down on this node (C6).
    ///
    /// Set by `dispatch`, read by `record_painted` when it resolves the
    /// paint attributes, so a pressed control looks different without a
    /// second style array or a per-frame cascade. It lives in the state
    /// array rather than in `Style` because it is per *node* and per
    /// frame, where a style row is shared by every instance of a
    /// template.
    pub pressed: bool,
    /// The pointer is over this node (C6).
    pub hovered: bool,
    /// This node holds keyboard focus.
    ///
    /// Set by `dispatch` beside `pressed`/`hovered`, for the same
    /// reason: `paint` has no access to the host's focus, and a text
    /// field that cannot tell whether it is focused cannot decide
    /// whether to draw a caret.
    pub focused: bool,
    /// Ring width when focused, resolved from `Style::focus_ring`
    /// (T15.6).
    ///
    /// Here as well as in `Style` because `paint` has no `&[Style]` —
    /// the same reason `fg`, `bg` and `radius` are resolved here (C6).
    /// A `u8`, so it landed in the padding beside the three flags and
    /// `NodeState` stayed 76 bytes at T15.6. `fixtures/embedded` asserts
    /// the struct's size against the RAM budget in
    /// `docs/results-embedded.md`; it has grown since (the fixture's
    /// comment says by what), and is 96 B since M63/T63.6.
    pub focus_ring: u8,
    /// The resolved border, carried here for the same reason `bg` and
    /// `radius` are: `paint` has no `&[Style]` and must not re-cascade
    /// (M27/T27.1).
    ///
    /// **This is the second eight bytes the border costs**, and it was
    /// not free either: the tail above — three `bool`s and `focus_ring`
    /// — fills one 4-byte slot exactly, so `border_width` cost four and
    /// `border_color` four more. `docs/results-embedded.md` has the
    /// measurement; packing the three `bool`s into a flags byte would
    /// give half of it back and is a named follow-up rather than
    /// something to do quietly inside a widget milestone.
    pub border_color: crate::display::Color,
    pub border_width: u8,
    /// `Style::disabled`, resolved — M57/A16. The pass reads it (with
    /// every ancestor's) to refuse hits, focus and activation. In the
    /// struct's tail padding, so `NodeState` stayed 84 bytes (88 since
    /// M86/T86.1's `paint_mix`).
    pub disabled: bool,
    /// `Style::line_height`, resolved — M80/T80.2: sixteenths of
    /// `font_size`, 0 for the measurer's own spacing. Here for the reason
    /// `font_size` is: `paint` has no `&[Style]`, and a `Label` hands this
    /// byte to `Painter::text_run`. One of the two spare tail bytes, so
    /// `NodeState` stayed 84 (`tests/cursor.rs`); one was left.
    pub line_height: u8,
    /// `Style::text_flow`'s alignment, resolved — M63/T63.3: where each
    /// line of a `Label`'s run sits across its box, handed to the painter
    /// for the reason `line_height` is here.
    /// Copied by `ops::record_painted` where the build honours an alignment
    /// (`ops::HONOURS_TEXT_ALIGN`), a byte for a byte: decoding it out of a
    /// packed one there was ten instructions a node, and at paint +0.9% of
    /// `grid`'s (`docs/plan-style-capabilities.md` T63.3). One of the two
    /// bytes T63.6 left: `NodeState` stayed 96 B (95 used, `tests/cursor.rs`).
    ///
    /// **Its decoration too, since M64/T64.12** ([`crate::style::TextLook`]:
    /// the alignment in bits 0–1, the decoration in bits 2–3), renamed from
    /// `text_align`: still copied raw, and handed to
    /// [`crate::Painter::text_run`] unread, so a `Label` decodes nothing.
    pub text_look: crate::style::TextLook,
    /// `Style::background_fill`, resolved — M82/T82.3: `0` for none, `n`
    /// for entry `n - 1` of the fill table the painter answers
    /// ([`crate::Painter::fills`]). Stamped by
    /// [`crate::ops::record_painted`] and read by [`crate::ops::fill`],
    /// for the reason `bg` is here: `paint` has no `&[Style]`. An index
    /// and not the stops, so what reaches retention and the journal is
    /// the resolved content `ops::fill` paints, never this byte. The last
    /// spare tail byte: `NodeState` stayed 84 (`tests/cursor.rs`), 84 of
    /// 84 used.
    pub fill: u8,
    /// **How far a hover or press shade has moved, and how faded the node
    /// is** — two things a paint reads and a style cannot carry, in one
    /// word. Named `pointer_mix` until M63/T63.4 gave it its second half.
    ///
    /// - **Bits 0–15, the pointer levels** — M86/T86.1
    ///   (`docs/plan-transitions.md`). `0` means settled:
    ///   [`crate::ops::shaded`] takes the bit path on `pressed` and
    ///   `hovered`, so a zeroed state, and every tree whose
    ///   [`crate::Style::transition`] is 0, draws today's frame byte for
    ///   byte. Otherwise bit 15 is set and bits 7–13 hold the hover level,
    ///   bits 0–6 the press level, each out of [`crate::ops::MIX_LEVELS`]
    ///   ([`crate::ops::encode_mix`] packs them). `shaded` blends between
    ///   the rest colour and the two dimmed ones by those levels, under the
    ///   core `transitions` feature; without it they are ignored. Written by
    ///   the host's transition table and by nothing else.
    /// - **Bits 16–23, the node's fade** — M63/T63.4: [`crate::Style::opacity`]
    ///   as 255 minus its alpha, so a zeroed state is opaque. Stamped by
    ///   [`crate::ops::record_painted`], which keeps the low half, where the
    ///   build honours an opacity ([`crate::ops::HONOURS_OPACITY`]), and read
    ///   by [`crate::ops::paint_child`] at the parent's call
    ///   ([`crate::ops::fade_of`]). **Here and not in a byte of its own**
    ///   because filling `NodeState`'s last spare tail byte, with no code
    ///   reading it, cost `crossover` 1.5–1.7% of its instructions
    ///   (`docs/plan-style-capabilities.md` T63.4's design record).
    /// - **Bit 24, the clip** — M64/T64.11: set when a derived container
    ///   clips its children ([`crate::style::Overflow::Clip`]). Stamped by
    ///   [`crate::ops::stamp_clip`] at the tail of the derive's `layout`,
    ///   where the build honours an overflow ([`crate::ops::HONOURS_OVERFLOW`]),
    ///   and read by [`crate::ops::clips`]: the derive's `paint` pushes a clip
    ///   by it and [`crate::ops::clips_at`] answers it. Here for `paint`'s
    ///   reason, and in this word rather than `NodeState`'s last spare byte
    ///   for the fade's (`docs/plan-lss-parity.md` §2.2).
    /// - Bits 25–31 are always 0.
    ///
    /// **Here because paint has no `&[Style]` and no host**, the reason
    /// `bg` is here.
    ///
    /// **This field grew `NodeState` 84 → 88** (`tests/cursor.rs`): M82
    /// took the last spare tail byte. `docs/plan-iced-roadmap.md` §2.1
    /// budgets it, and `docs/results-embedded.md` has the RAM row.
    ///
    /// **A `u32`**, and not the `u16` the transitions plan named: either
    /// way the struct was 88 B then, but a `u16` left two bytes of padding in it,
    /// and the firmware's `[NodeState::default(); N]` then compiled to a
    /// clear per element and a store per field instead of one clear of the
    /// array — +142 B of `.text` in `_start` alone, which fired K86a
    /// (`docs/results-transitions.md` T86.1).
    pub paint_mix: u32,
}

/// Scalar facts a kind knows about itself that geometry cannot show —
/// the collection vocabulary, mirroring AccessKit's `size_of_set`.
#[cfg(feature = "observe")]
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct NodeStats {
    /// Logical item count for collection-like widgets (a repeater's rows).
    pub items: Option<u64>,
    /// Materialized instances, for virtualized widgets.
    pub materialized: Option<u32>,
    /// Px per item, for virtualized widgets that place by extent.
    ///
    /// Reported because the offset arithmetic that selects a row is
    /// `f32`, and whether every row is *reachable* depends on this
    /// against the row count (`Repeat::MAX_ADDRESSABLE_EXTENT`, lint
    /// `W1009`). Geometry alone cannot answer it.
    pub item_extent: Option<f32>,
    /// Entries a fixed-capacity widget was handed and could not hold —
    /// M92/T92.92, under T92.36's rule that a truncation is counted.
    /// `None` from a widget with no capacity; lint `W1013` when it is
    /// more than zero. Geometry cannot answer it: a strip of eight items
    /// that was given twelve lays out exactly as one given eight.
    pub dropped: Option<u32>,
    /// The capacity `dropped` was counted against, for the finding's
    /// text: the widget's const parameter.
    pub capacity: Option<u32>,
    /// The handler field that is still `None` on a control that cannot
    /// do its job without one — M92/T92.99 (R-g-api-11): `"on_click"` on
    /// a button nobody wired. `None` from a wired control, and from a
    /// widget whose handler is optional (a chip that is only a tag).
    /// Lint `W1014`. Geometry cannot answer it: an unwired button lays
    /// out and paints exactly as a wired one.
    pub unwired: Option<&'static str>,
}
