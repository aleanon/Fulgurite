//! M27/T27.10 — the data group: `Pagination`, `Tree`, `DataGrid`.
//! (`DataGrid` is in `grid.rs` since M92/T92.44, behind `alloc`; these
//! two allocate nothing and are in every tier.)
//!
//! # Where the data lives, and why the three differ
//!
//! A static tree makes this an explicit choice rather than a default,
//! and the three answer it differently *because their data differs*:
//!
//! * `Pagination` has none — a page count and a current page.
//! * `Tree` owns a fixed array of `(label, depth)`. A tree's shape is
//!   part of its state: collapsing a node hides its children, and that
//!   is arithmetic over the array rather than anything the application
//!   should have to re-derive.
//! * `DataGrid` owns **nothing**. Its rows are a `Repeat` the
//!   application binds, the way `Select`'s are, because a grid is a view
//!   of a table someone else holds and copying it in would be a second
//!   copy to keep in step. It is the one of the three where `Repeat` is
//!   the right answer, and `docs/plan-widget-parity.md` T27.9 records
//!   why the choosers are not.

use fulgurite::desc::{Constraints, NodeDesc, NodeState, Point, Size, NO_PARENT};
use fulgurite::display::{Color, Painter};
use fulgurite::event::{Event, EventCtx, Key};
use fulgurite::style::{Fields, Length, Seed, Style};
use fulgurite::text::TextStorage;
use fulgurite::widget::{Node, Widget};
use fulgurite::{Edges, LayoutCx};

// ---- Pagination ------------------------------------------------------

/// The most page buttons shown at once.
pub const MAX_PAGES: usize = 9;

/// A page number rendered into a stack buffer.
///
/// **Not a table of literals.** It was a thirty-three entry table
/// indexed with `.min(len - 1)`, which labelled every page past its end
/// "32" — silently, because the showcase seeds thirty pages and nothing
/// ever asked for a thirty-fourth (M27/T27.11's review, finding 15). A
/// pagination whose data outgrows its labels is the normal case, not
/// the exotic one.
///
/// **Every digit a `usize` can have**: ten on a 32-bit target, twenty
/// on a 64-bit one. It kept five, and its loop stopped when the buffer filled, so page
/// 123,456 was drawn "23456" while `observe` said 123456
/// (R-h-widgets-8); `Pagination::new` takes any `usize`, so the label
/// must hold any.
pub struct PageLabel([u8; PageLabel::DIGITS], usize);

impl PageLabel {
    /// The digits of `usize::MAX` on this target.
    const DIGITS: usize = usize::MAX.ilog10() as usize + 1;

    pub fn new(mut n: usize) -> PageLabel {
        let mut buf = [b'0'; Self::DIGITS];
        let mut i = buf.len();
        if n == 0 {
            i -= 1;
        }
        while n > 0 && i > 0 {
            i -= 1;
            buf[i] = b'0' + (n % 10) as u8;
            n /= 10;
        }
        PageLabel(buf, i)
    }

    pub fn as_str(&self) -> &str {
        // Every byte written is an ASCII digit and `i` never passes the
        // end, so this cannot fail; `unwrap_or` rather than `unwrap`
        // because the core carries no panic path it can avoid.
        core::str::from_utf8(&self.0[self.1..]).unwrap_or("?")
    }
}

/// Page numbers, with a previous and a next.
///
/// # The window — M57/B49
///
/// Up to [`MAX_PAGES`] pages are all shown. Past that the strip is nine
/// slots: **the first page, a gap, five pages, a gap, the last page** —
/// a gap is `…`, or the page it stands for when it hides only one. The
/// first and last are always one press away.
///
/// **A press never moves the numbers.** The strip was re-centred on
/// every change, so pressing "5" shifted the numbers and put another one
/// under the pointer — what this type's own rustdoc said it did not do.
/// Now only the keyboard and the ‹ › arrows slide the five middle pages,
/// and only when the page reaches their edge; a press on a number goes
/// there and leaves the strip still. A press on a gap jumps past it.
///
/// **A reader presses the arrows**: an assistive technology's `Increment`
/// and `Decrement` go to the next and the previous page, as ‹ and › do,
/// published only where they would move (M97/T97.7, R-k-close-11).
pub struct Pagination {
    pages: usize,
    page: usize,
    /// The first of the five middle pages, when windowed.
    start: usize,
    /// The slot under the pointer, for the hover tint.
    hot: Option<usize>,
    /// Laid-out width, so `on_event` can turn `local.x` into a button.
    width: f32,
    /// Each visible number's measured width, so `paint` can centre it.
    ///
    /// **Measured at layout, centred at paint** — `Strip` does the same,
    /// and for the same reason: `Painter` cannot measure. Before this
    /// the digit was drawn left-aligned in the *slot* while its
    /// selection pill was centred in it, so the glyph landed 3 px
    /// outside the pill and was painted in the pill's contrast colour on
    /// the control's own background: **the current page read as an empty
    /// lozenge** (M27/T27.11's review, finding 1).
    widths: [f32; MAX_PAGES],
    /// What `widths` were measured under — M92/T92.69 (R-g-widgets-1):
    /// the page count, the current page (drawn bold) and the window's
    /// first page, which between them decide every slot's label.
    measured: fulgurite::text::FoldedKey,
    /// What a screen reader announces the page strip as — M98/T98.19
    /// (R-m-widgets-other-4, Q8): a list box with no name is announced by its
    /// role alone. Written through [`set_label`](Self::set_label);
    /// zero-sized without the core's `a11y`.
    label: fulgurite::widget::SpokenName,
}

impl Default for Pagination {
    fn default() -> Self {
        Pagination { label: fulgurite::widget::SpokenName::NONE, pages: 1, page: 0, start: 2, hot: None, width: 0.0, widths: [0.0; MAX_PAGES], measured: fulgurite::text::FoldedKey::new() }
    }
}

/// What one slot of the page strip shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageSlot {
    Page(usize),
    /// `…`, standing for the pages between its neighbours.
    Gap,
}

/// The middle pages a windowed strip shows.
const MIDDLE: usize = 5;
/// A gap's label.
const GAP: &str = "…";

impl Pagination {
    /// Name the page strip for a screen reader (M98/T98.19, Q8). A no-op in a
    /// build without `a11y`, which carries no name.
    pub fn set_label(&mut self, label: &'static str) {
        self.label = fulgurite::widget::SpokenName::new(label);
    }

    /// The name [`set_label`](Self::set_label) wrote; empty when nothing
    /// did, and in a build without the core's `a11y`.
    pub fn label(&self) -> &'static str {
        self.label.get()
    }

    pub fn new(pages: usize) -> Self {
        Pagination { label: fulgurite::widget::SpokenName::NONE, pages: pages.max(1), page: 0, start: 2, hot: None, width: 0.0, widths: [0.0; MAX_PAGES], measured: fulgurite::text::FoldedKey::new() }
    }

    pub fn pages(&self) -> usize {
        self.pages
    }

    pub fn page(&self) -> usize {
        self.page
    }

    /// Go to `p`, clamped, and slide the middle pages if `p` is at or
    /// past their edge — the keyboard's and the arrows' move. Returns
    /// whether the page changed.
    pub fn go(&mut self, p: usize) -> bool {
        let moved = self.set_page(p);
        self.reveal();
        moved
    }

    /// Go to `p` and leave the strip where it is — a press on a number.
    fn set_page(&mut self, p: usize) -> bool {
        let p = p.min(self.pages - 1);
        let moved = p != self.page;
        self.page = p;
        moved
    }

    fn windowed(&self) -> bool {
        self.pages > MAX_PAGES
    }

    /// The largest `start`: the five end at the second-to-last page.
    fn max_start(&self) -> usize {
        self.pages.saturating_sub(2 + MIDDLE)
    }

    /// Slide the middle pages so the page is inside them and off their
    /// edge, if it is not already.
    fn reveal(&mut self) {
        if !self.windowed() {
            return;
        }
        let (s, e) = (self.start, self.start + MIDDLE - 1);
        let p = self.page;
        if p <= s || p >= e {
            self.start = p.saturating_sub(MIDDLE / 2).clamp(2, self.max_start());
        }
    }

    pub fn next_page(&mut self) -> bool {
        self.go(self.page + 1)
    }

    pub fn prev_page(&mut self) -> bool {
        self.go(self.page.saturating_sub(1))
    }

    /// How many number slots the strip has.
    pub fn count(&self) -> usize {
        self.pages.min(MAX_PAGES)
    }

    /// What slot `k` (0-based, arrows excluded) shows.
    pub fn slot(&self, k: usize) -> PageSlot {
        if !self.windowed() {
            return PageSlot::Page(k);
        }
        let s = self.start;
        match k {
            0 => PageSlot::Page(0),
            1 if s == 2 => PageSlot::Page(1),
            1 => PageSlot::Gap,
            7 if s + MIDDLE == self.pages - 2 => PageSlot::Page(self.pages - 2),
            7 => PageSlot::Gap,
            8 => PageSlot::Page(self.pages - 1),
            _ => PageSlot::Page(s + k - 2),
        }
    }

    /// Slots across the control: `<`, the numbers, `>`.
    fn slots(&self) -> usize {
        self.count() + 2
    }

    fn slot_at(&self, x: f32) -> Option<usize> {
        if self.width <= 0.0 {
            return None;
        }
        let each = self.width / self.slots() as f32;
        if each <= 0.0 || x < 0.0 {
            return None;
        }
        Some(((x / each) as usize).min(self.slots() - 1))
    }
}

impl Widget for Pagination {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] =
        &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::FOCUSABLE)];
    const KIND: &'static str = "pagination";
    const SEEDS: &'static [Seed] =
        &[Seed::new(<Pagination as Widget>::KIND, <Pagination as Widget>::type_defaults, Fields::of(&[
                Fields::WIDTH,
                Fields::HEIGHT,
                Fields::BACKGROUND,
                Fields::BORDER,
                Fields::BACKGROUND_FILL,
                Fields::COLOR,
                Fields::FONT_SIZE,
                Fields::RADIUS,
                Fields::FOCUS_RING,
                Fields::CURSOR,
                Fields::VISIBLE,
                // Measured (M94/T94.12, R-h-close-18, `tests/style_reads.rs`):
                // the page numbers are drawn at its weight, and a pill is
                // its own hit, so `record_painted` shades it by the dims.
                Fields::FONT_WEIGHT,
                Fields::PRESSED_DIM,
                Fields::HOVER_DIM,
                Fields::TRANSITION,
            ]),).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Accent).background(fulgurite::style::Role::Raised))];

    fn type_defaults() -> Style {
        Style {
            width: Length::Fixed(320.0),
            height: Length::Fixed(36.0),
            background: Color(0xf3, 0xf5, 0xf9, 0xff),
            // `Palette::LIGHT`'s accent since M54/T54.6: `#2f6bff` digits
            // on the pale ground read 4.12:1 (`docs/results-a11y-platform.md`).
            color: Color(0x31, 0x5c, 0xde, 0xff),
            font_size: 14.0,
            radius: 8.0,
            cursor: fulgurite::style::Cursor::Pointer,
            ..Style::default()
        }
    }
}

impl Node for Pagination {
    /// Arrows move the page, so they never leave this control
    /// (M44/T44.1; [`Node::owns_arrows`]).
    fn owns_arrows(&self) -> bool {
        true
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
            return fulgurite::ops::hide_subtree(st, i, limits, 1);
        }
        let s = fulgurite::ops::resolve_self(
            limits,
            &me,
            Size { w: limits.max_w, h: 36.0 },
        );
        self.width = s.w;
        let fold = fulgurite::text::Fold::new().word(self.pages as u64).word(self.page as u64).word(self.start as u64);
        let key = fulgurite::text::MeasureKey::new(cx, limits.max_w, limits.max_h, &me);
        if !self.measured.stale(key, fold.finish()) {
            return fulgurite::ops::record_painted(st, i, limits, s, &me);
        }
        for k in 0..self.count() {
            let (text, current) = match self.slot(k) {
                PageSlot::Page(p) => (PageLabel::new(p + 1), p == self.page),
                PageSlot::Gap => (PageLabel::new(0), false),
            };
            let t = if self.slot(k) == PageSlot::Gap { GAP } else { text.as_str() };
            self.widths[k] = cx
                .text
                .measure_weighted(t, me.font_size, if current { 600.0 } else { me.font_weight }, limits.max_w)
                .w;
        }
        fulgurite::ops::record_painted(st, i, limits, s, &me)
    }

    fulgurite::observe_items! {
    /// `layout` with nothing kept — M41/T41.7. `layout` caches the width
    /// `on_event` divides into slots and each number's measured width,
    /// which `paint` centres by; a probe measures at the audit's 1e6 px
    /// and with whatever measurer the audit holds (the block stand-in, in
    /// a window that installs none). Kept, the next frame under
    /// `Boundaries` — which does not lay an unmarked pagination out —
    /// painted the probe's centres: the live oracle's first divergence
    /// in the showcase (`docs/plan-boundaries-repair.md` §6).
    fn probe(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let kept = (self.width, self.widths, self.measured);
        let size = self.layout(cx, limits, style, st, i);
        (self.width, self.widths, self.measured) = kept;
        size
    }
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = fulgurite::ops::rect_of(s);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        fulgurite::ops::fill(st, i, out);
        out.rounded_rect(r, s.bg, s.radius);
        fulgurite::ops::border(st, i, out);
        let each = w / self.slots() as f32;
        // `<`, the numbers, `>`. Arrows are two lines each, so no glyph
        // and no font — `Icon`'s argument, one widget over.
        let arrow = |out: &mut dyn Painter, cx0: f32, back: bool, col: Color| {
            let (mid, k) = (r[1] + h / 2.0, 4.0);
            let tip = if back { cx0 - k / 2.0 } else { cx0 + k / 2.0 };
            let tail = if back { cx0 + k / 2.0 } else { cx0 - k / 2.0 };
            out.line(Point { x: tail, y: mid - k }, Point { x: tip, y: mid }, 2.0, col);
            out.line(Point { x: tip, y: mid }, Point { x: tail, y: mid + k }, 2.0, col);
        };
        // Faded with a disabled pagination (M97/T97.6, R-k-close-9).
        let dim = fulgurite::ops::shown(s, Color(s.fg.0, s.fg.1, s.fg.2, 0x60));
        arrow(out, r[0] + each / 2.0, true, if self.page == 0 { dim } else { s.fg });
        arrow(
            out,
            r[2] - each / 2.0,
            false,
            if self.page + 1 >= self.pages { dim } else { s.fg },
        );
        // Hover (M57/B49): a tint on the slot under the pointer, arrows
        // included, unless it is the current page's pill.
        if let Some(k) = self.hot {
            let current = k >= 1 && k <= self.count() && self.slot(k - 1) == PageSlot::Page(self.page);
            if !current {
                let x = r[0] + each * k as f32;
                out.rounded_rect([x + 3.0, r[1] + 4.0, x + each - 3.0, r[3] - 4.0], Color(s.fg.0, s.fg.1, s.fg.2, 0x1c), 6.0);
            }
        }
        for k in 0..self.count() {
            let x = r[0] + each * (k as f32 + 1.0);
            let (label, current) = match self.slot(k) {
                PageSlot::Page(p) => (PageLabel::new(p + 1), p == self.page),
                PageSlot::Gap => (PageLabel::new(0), false),
            };
            if current {
                out.rounded_rect([x + 3.0, r[1] + 4.0, x + each - 3.0, r[3] - 4.0], s.fg, 6.0);
            }
            let col = if current { s.bg } else { s.fg };
            // Page numbers are 1-based on screen and 0-based in the
            // field: every user-facing pagination counts from one, and
            // every array does not.
            let text = if self.slot(k) == PageSlot::Gap { GAP } else { label.as_str() };
            // Centred in the slot, from the width `layout` measured —
            // the same centre the pill above uses, so the two agree by
            // construction rather than by coincidence.
            let tw = self.widths[k].min(each);
            let tx = x + (each - tw) / 2.0;
            out.text_weighted(
                [tx, r[1] + h / 2.0 - s.font_size * 0.6, tx + tw, r[3]],
                text,
                s.font_size,
                if current { 600.0 } else { s.font_weight },
                col,
            );
        }
    }

    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        match ev {
            Event::PointerDown { .. } => match self.slot_at(cx.local.x) {
                Some(0) => {
                    self.prev_page();
                    true
                }
                Some(k) if k == self.slots() - 1 => {
                    self.next_page();
                    true
                }
                // A number: go there and leave the strip still. A gap: jump
                // past it, and let the middle follow.
                Some(k) => {
                    match self.slot(k - 1) {
                        PageSlot::Page(p) => {
                            self.set_page(p);
                        }
                        PageSlot::Gap if k - 1 == 1 => {
                            self.go(self.start - 1);
                        }
                        PageSlot::Gap => {
                            self.go(self.start + MIDDLE);
                        }
                    }
                    true
                }
                None => false,
            },
            Event::Hover { .. } => {
                let k = self.slot_at(cx.local.x);
                core::mem::replace(&mut self.hot, k) != k
            }
            Event::Leave => self.hot.take().is_some(),
            Event::Key { key: Key::Right, down: true } => self.next_page(),
            Event::Key { key: Key::Left, down: true } => self.prev_page(),
            // **The ends are consumed at an end too** (M96/T96.3,
            // R-j-widgets-2): Home on the first page moved nothing and
            // bubbled to an enclosing `ScrollView`, which scrolled the page
            // to its top. Held for the whole family by
            // `tests/boundary_keys.rs`.
            Event::Key { key: Key::Home, down: true } => {
                self.go(0);
                true
            }
            Event::Key { key: Key::End, down: true } => {
                self.go(usize::MAX);
                true
            }
            // **The ‹ and › a reader can press** — M97/T97.7
            // (R-k-close-11): what a press on either arrow does, declined
            // at an end; `observe` publishes each only where it would move.
            Event::Action { action: fulgurite::Action::Increment, .. } => self.next_page(),
            Event::Action { action: fulgurite::Action::Decrement, .. } => self.prev_page(),
            _ => false,
        }
    }

    fulgurite::leaf_common!(Pagination, 0);

    fulgurite::a11y_items! {
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_role(fulgurite::observe::accesskit::Role::ListBox);
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        node.set_size_of_set(self.pages);
        node.set_position_in_set(self.page + 1);
        node.set_value(fulgurite::observe::alloc::format!("{} of {}", self.page + 1, self.pages));
        // The arrows' twins (M97/T97.7, R-k-close-11), exactly the ones
        // that would move, handled as `Event::Action` in `on_event`.
        if self.page + 1 < self.pages {
            node.add_action(fulgurite::observe::accesskit::Action::Increment);
        }
        if self.page > 0 {
            node.add_action(fulgurite::observe::accesskit::Action::Decrement);
        }
    }
    }
}

impl<S> fulgurite::event::Handlers<S> for Pagination {
    fn handler(
        &self,
        _sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &EventCtx)> {
        None
    }
}

// ---- Tree ------------------------------------------------------------

/// One row of a tree, as the author writes it. `S` is the label's
/// storage, as [`Tree`]'s is.
#[derive(Clone, Copy, Default)]
pub struct Branch<S: TextStorage = &'static str> {
    pub label: S,
    /// Nesting level; 0 is a root.
    pub depth: u8,
}

impl<S: TextStorage> Branch<S> {
    pub const fn new(label: S, depth: u8) -> Self {
        Branch { label, depth }
    }
}

/// A hierarchy, flattened.
///
/// **The shape is the widget's, not the application's.** Collapsing a
/// node hides everything under it, and "under it" is a run of rows with
/// a deeper `depth` — arithmetic over the array, which an application
/// should not have to re-derive every frame. That is the difference
/// between this and `DataGrid` (`crate::grid`), whose rows it does not own at all.
///
/// **A reader walks it.** An assistive technology's `Increment` and
/// `Decrement` step the selection through the shown rows as Down and Up
/// do, its click chooses the selected row as Enter does, and `Expand` and
/// `Collapse` fold it; each is published only where it would act
/// (M97/T97.7, R-k-close-11).
///
/// # Capacity and storage — M92/T92.92
///
/// **`N` is how many rows it holds**, a const parameter with no default
/// (T92.36's rule), where a module constant of thirty-two stood. Rows
/// beyond `N` are **cut and counted**: [`dropped`](Self::dropped) answers
/// how many, and `ui.lint` reports it as `W1013`.
///
/// **`S` is the labels' storage**, `&'static str` unless named: with
/// `String`, a tree lists a directory read at run time
/// ([`set_rows`](Self::set_rows)).
pub struct Tree<const N: usize, S: TextStorage = &'static str> {
    rows: [Branch<S>; N],
    pub(crate) count: usize,
    /// Rows handed over that did not fit in `N`.
    dropped: u32,
    /// Whether each row is expanded. A row with no children is a leaf
    /// and this is ignored for it.
    pub(crate) open: [bool; N],
    /// The row the pointer is over: a subtle tint.
    hot: Option<usize>,
    /// The selected row: the strong fill, and where the keyboard is —
    /// M57/B50. **Controlled** like `Toggle::on`: a press or an arrow
    /// moves it here, and an application that owns the selection writes
    /// it back; [`Tree::take_chosen`] reports a press or Enter once.
    pub selected: Option<usize>,
    chosen: bool,
    height: f32,
    /// The padding `layout` last resolved, so a hit test agrees with
    /// what `paint` drew whatever a stylesheet set.
    pad: Edges,
    /// A row's extent as `layout` last resolved it ([`crate::row_extent`]:
    /// [`TREE_ROW_H`] at the host's density, a line of the face at least),
    /// so the hit test agrees with what `paint` drew (M92/T92.56).
    row_h: f32,
    /// How far the rows are scrolled — M95/T95.9 (R-i-widgets-2). A tree
    /// with a height of its own clips its rows (M27/T27.11), so the
    /// selection had to be able to scroll into the box, and the rows past
    /// it to be reached at all. Clamped in `layout`, as `OptionList`'s is.
    scroll: f32,
    /// The rows' height with the padding, from the last layout.
    content_h: f32,
    /// What a screen reader announces the tree as — M98/T98.19
    /// (R-m-widgets-other-4, Q8): a tree with no name is announced by its
    /// role alone. Written through [`set_label`](Self::set_label);
    /// zero-sized without the core's `a11y`.
    label: fulgurite::widget::SpokenName,
}

/// A tree row's height on a desktop: the base [`crate::row_extent`] scales.
const TREE_ROW_H: f32 = 26.0;
/// How far each level is indented.
const INDENT: f32 = 18.0;

impl<const N: usize, S: TextStorage> Default for Tree<N, S> {
    fn default() -> Self {
        Tree {
            label: fulgurite::widget::SpokenName::NONE,
            rows: core::array::from_fn(|_| Branch::default()),
            count: 0,
            dropped: 0,
            open: [true; N],
            hot: None,
            selected: None,
            chosen: false,
            height: 0.0,
            pad: Edges::all(8.0),
            row_h: TREE_ROW_H,
            scroll: 0.0,
            content_h: 0.0,
        }
    }
}

impl<const N: usize, S: TextStorage> Tree<N, S> {
    /// Name the tree for a screen reader (M98/T98.19, Q8). A no-op in a
    /// build without `a11y`, which carries no name.
    pub fn set_label(&mut self, label: &'static str) {
        self.label = fulgurite::widget::SpokenName::new(label);
    }

    /// The name [`set_label`](Self::set_label) wrote; empty when nothing
    /// did, and in a build without the core's `a11y`.
    pub fn name(&self) -> &'static str {
        self.label.get()
    }

    /// Build from rows, keeping the first `N` and counting the rest
    /// ([`dropped`](Self::dropped)).
    pub fn new<I>(rows: I) -> Self
    where
        I: IntoIterator<Item = Branch<S>>,
    {
        let mut t = Tree::default();
        t.set_rows(rows);
        t
    }

    /// Replace the rows: the first `N` are kept and the rest counted.
    /// Every row is expanded again and nothing is selected, since the
    /// indices now name other rows.
    pub fn set_rows<I>(&mut self, rows: I)
    where
        I: IntoIterator<Item = Branch<S>>,
    {
        (self.count, self.dropped) = crate::fill_capped(&mut self.rows, rows);
        self.open = [true; N];
        (self.hot, self.selected, self.chosen) = (None, None, false);
        self.scroll = 0.0;
    }

    pub fn count(&self) -> usize {
        self.count
    }

    /// How many rows the last [`new`](Self::new) or
    /// [`set_rows`](Self::set_rows) was handed beyond the `N` this tree
    /// holds. Lint `W1013` reports it when it is not zero.
    pub fn dropped(&self) -> u32 {
        self.dropped
    }

    /// Row `i`'s label, or `""` past the end.
    pub fn label(&self, i: usize) -> &str {
        self.rows[..self.count].get(i).map_or("", |b| b.label.as_ref())
    }

    /// Whether row `i` is expanded; a row past the end is not.
    pub fn is_open(&self, i: usize) -> bool {
        i < self.count && self.open[i]
    }

    /// Whether row `i` has anything under it — the next row is deeper.
    pub fn has_children(&self, i: usize) -> bool {
        i + 1 < self.count && self.rows[i + 1].depth > self.rows[i].depth
    }

    /// Expand or collapse row `i`. A leaf cannot be toggled, and saying
    /// so is the difference between a chevron that does nothing and one
    /// that is not drawn.
    pub fn toggle(&mut self, i: usize) -> bool {
        if i >= self.count || !self.has_children(i) {
            return false;
        }
        self.open[i] = !self.open[i];
        true
    }

    /// Whether row `i` is visible: every ancestor is expanded.
    ///
    /// Walks *backwards* to the nearest shallower row, which is the
    /// parent — the flattening means a parent is the last row above with
    /// a smaller depth, and no separate index is needed.
    pub fn is_visible(&self, i: usize) -> bool {
        if i >= self.count {
            return false;
        }
        let mut depth = self.rows[i].depth;
        let mut k = i;
        while k > 0 && depth > 0 {
            k -= 1;
            walk_step();
            if self.rows[k].depth < depth {
                if !self.open[k] {
                    return false;
                }
                depth = self.rows[k].depth;
            }
        }
        true
    }

    /// **The visible rows, in order, in one forward pass** — M95/T95.22
    /// (R-i-widgets-3). A closed row's descendants are the run of deeper
    /// rows after it, so the walk steps over that run instead of asking
    /// [`is_visible`](Self::is_visible) about each row, which walked back
    /// to the parent and made every whole-tree walk O(n²) for a folder of
    /// n rows. Each row is examined once; nothing is stored per row.
    fn shown(&self) -> Shown<'_, N, S> {
        Shown { tree: self, at: 0 }
    }

    /// The row a press or Enter chose since the last call — and clears it.
    pub fn take_chosen(&mut self) -> Option<usize> {
        if core::mem::take(&mut self.chosen) { self.selected } else { None }
    }

    /// The parent of row `i`: the last row above it with a smaller depth.
    pub fn parent(&self, i: usize) -> Option<usize> {
        let d = self.rows.get(i)?.depth;
        (0..i).rev().find(|&k| self.rows[k].depth < d)
    }

    /// Select `i`. Answers whether the selection moved.
    fn select(&mut self, i: usize) -> bool {
        self.selected.replace(i) != Some(i)
    }

    /// How many rows are currently on screen.
    pub fn visible(&self) -> usize {
        self.shown().count()
    }

    /// The row the pointer is over, if any — published so a test can
    /// assert the highlight rather than the pixels under it.
    pub fn hot(&self) -> Option<usize> {
        self.hot
    }

    /// How far the rows are scrolled, in px — M95/T95.9 (R-i-widgets-2).
    pub fn scroll(&self) -> f32 {
        self.scroll
    }

    /// Scroll the selection into the box — M95/T95.9 (R-i-widgets-2),
    /// `OptionList::reveal`'s rule: clear of the padding at either end,
    /// as a scroll of zero is. From the last layout's box; a tree never
    /// laid out, or one whose rows fit, has nothing to scroll.
    fn reveal(&mut self) {
        let Some(sel) = self.selected.filter(|&s| s < self.count && self.is_visible(s)) else { return };
        if self.height <= 0.0 {
            return;
        }
        let k = self.shown().take_while(|&i| i < sel).count();
        let top = self.pad.top + k as f32 * self.row_h;
        let lo = top + self.row_h + self.pad.bottom - self.height;
        let hi = top - self.pad.top;
        let max = (self.content_h - self.height).max(0.0);
        self.scroll = self.scroll.max(lo).min(hi).clamp(0.0, max);
    }

    fn row_at(&self, y: f32) -> Option<usize> {
        if self.height <= 0.0 || y < 0.0 {
            return None;
        }
        // In the scrolled rows' coordinates (M95/T95.9).
        let k = ((y + self.scroll) / self.row_h) as usize;
        self.shown().nth(k)
    }

    /// The row a row `i` sits under, if any: the last row above it with a
    /// smaller depth.
    fn parent_of(&self, i: usize) -> Option<usize> {
        let d = self.rows[i].depth;
        (0..i).rev().find(|&k| self.rows[k].depth < d)
    }

    /// **The keyboard's walk through the tree** — M44/T44.10, the
    /// platform's tree-view keys.
    ///
    /// Up and Down move the lit row (the same `hot` the pointer lights)
    /// through the *visible* rows, Home and End to the ends. Right opens
    /// a closed parent, or on an open one steps to its first child; Left
    /// closes an open parent, or steps to the row's parent. Enter and
    /// Space fold or unfold the lit row, as a press on it does. Returns
    /// whether it did anything.
    /// One key on the tree — M44/T44.10's walk, whose row is **also the
    /// selection** (M57/B50): what the arrows land on is selected and
    /// drawn as the strong fill, while the pointer's hover stays a tint.
    /// Answers whether anything moved, or the key was Home or End, which
    /// are the tree's at either end (M96/T96.3).
    ///
    /// **The walk starts from the selection**, not from wherever the
    /// pointer rests: hover lights `hot` too, and with the mouse on a leaf
    /// Right tried to open the leaf and moved the selection there (the
    /// M56 merge's live drive, `tests/keyboard_rows.rs`). A selection
    /// folded out of sight falls back to `hot`, as before.
    pub fn key(&mut self, key: Key) -> bool {
        if let Some(s) = self.selected.filter(|&s| s < self.count && self.is_visible(s)) {
            self.hot = Some(s);
        }
        let moved = self.key_walk(key);
        let moved = match self.hot {
            Some(h) if h < self.count && self.selected != Some(h) => {
                self.selected = Some(h);
                true
            }
            _ => moved,
        };
        // The selection the key moved is drawn (M95/T95.9).
        if moved {
            self.reveal();
        }
        // **Home and End are the tree's at either end** (M96/T96.3,
        // R-j-widgets-2): on the first row Home moved nothing and bubbled
        // to an enclosing `ScrollView`, which scrolled the page to its top.
        moved || (matches!(key, Key::Home | Key::End) && self.count > 0)
    }

    fn key_walk(&mut self, key: Key) -> bool {
        let shown: [Option<usize>; N] = {
            let mut a = [None; N];
            for (slot, i) in a.iter_mut().zip(self.shown()) {
                *slot = Some(i);
            }
            a
        };
        let n = shown.iter().flatten().count();
        if n == 0 {
            return false;
        }
        let at = self.hot.and_then(|h| shown[..n].iter().position(|&x| x == Some(h)));
        let lit = |k: usize| shown[k];
        let next = match key {
            Key::Down => lit(at.map_or(0, |k| (k + 1).min(n - 1))),
            Key::Up => lit(at.map_or(0, |k| k.saturating_sub(1))),
            Key::Home => lit(0),
            Key::End => lit(n - 1),
            Key::Right | Key::Left | Key::Enter | Key::Space => {
                let Some(h) = self.hot.filter(|&h| h < self.count) else {
                    return false;
                };
                return match key {
                    Key::Right if self.has_children(h) && !self.open[h] => self.toggle(h),
                    Key::Right if self.has_children(h) => {
                        self.hot = Some(h + 1);
                        true
                    }
                    Key::Left if self.has_children(h) && self.open[h] => self.toggle(h),
                    Key::Left => match self.parent_of(h) {
                        Some(p) => {
                            self.hot = Some(p);
                            true
                        }
                        None => false,
                    },
                    // **Enter chooses the row, Space folds it** — the merge
                    // of M44/T44.10 (both fold) and M57/B50 (Enter chooses,
                    // as a file tree opens a file): each key keeps one job.
                    Key::Enter => {
                        self.selected = Some(h);
                        self.chosen = true;
                        true
                    }
                    Key::Space => self.toggle(h),
                    _ => false,
                };
            }
            _ => return false,
        };
        let moved = next != self.hot;
        self.hot = next;
        moved
    }
}

impl<const N: usize, S: TextStorage> Widget for Tree<N, S> {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    /// **A Tab stop** (M44/T44.10): a tree is walked with its own keys,
    /// so a keyboard has to be able to reach it.
    const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::FOCUSABLE)];
    const KIND: &'static str = "tree";
    const SEEDS: &'static [Seed] =
        &[Seed::new(<Self as Widget>::KIND, <Self as Widget>::type_defaults, Fields::of(
            &[
                Fields::WIDTH,
                Fields::HEIGHT,
                Fields::PADDING,
                Fields::BACKGROUND,
                Fields::BACKGROUND_FILL,
                Fields::COLOR,
                Fields::FONT_SIZE,
                Fields::RADIUS,
                Fields::VISIBLE,
                // Measured (M94/T94.12, R-h-close-19, `tests/style_reads.rs`):
                // a row is the tree's own hit, so its cursor shows and the
                // dims shade it; it is a Tab stop, so the host's ring takes
                // `focus_ring`; its rows are drawn at its weight; and its
                // paint borders the box.
                Fields::CURSOR,
                Fields::FOCUS_RING,
                Fields::FONT_WEIGHT,
                Fields::BORDER,
                Fields::PRESSED_DIM,
                Fields::HOVER_DIM,
                Fields::TRANSITION,
            ],
        )).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Text).background(fulgurite::style::Role::Raised))];

    fn type_defaults() -> Style {
        Style {
            width: Length::Fixed(260.0),
            height: Length::Shrink,
            padding: Edges::all(8.0),
            background: Color(0xff, 0xff, 0xff, 0xff),
            color: Color(0x30, 0x3a, 0x4c, 0xff),
            font_size: 14.0,
            radius: 8.0,
            ..Style::default()
        }
    }
}

impl<const N: usize, S: TextStorage> Node for Tree<N, S> {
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
            return fulgurite::ops::hide_subtree(st, i, limits, 1);
        }
        self.row_h = crate::row_extent(TREE_ROW_H, cx, me.font_size);
        let content = Size {
            w: limits.max_w,
            h: self.visible() as f32 * self.row_h + me.padding.vertical(),
        };
        let s = fulgurite::ops::resolve_self(limits, &me, content);
        self.height = s.h;
        self.pad = me.padding;
        self.content_h = content.h;
        self.scroll = self.scroll.clamp(0.0, (self.content_h - self.height).max(0.0));
        fulgurite::ops::record_painted(st, i, limits, s, &me)
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = fulgurite::ops::rect_of(s);
        if r[2] <= r[0] || r[3] <= r[1] {
            return;
        }
        // No ring here: a focusable tree (M44/T44.10) gets the host's,
        // drawn once per frame over the tree (M57/A6).
        fulgurite::ops::fill(st, i, out);
        out.rounded_rect(r, s.bg, s.radius);
        fulgurite::ops::border(st, i, out);
        // **Clipped to its own box** — a tree in a pane is the normal
        // case (a sidebar has a size), and a tree with more rows than
        // the pane is taller than the pane by definition: `layout`
        // resolves against the limits and the *rows* do not shrink. The
        // review measured 116 px of rows painted over the note below the
        // widget, on a fixture that happened to fit by 2 px
        // (M27/T27.11, finding 2). `Repeat` clips for the same reason
        // and by the same two calls.
        out.push_clip(r);
        let p = s.pad;
        let rh = self.row_h;
        for (k, idx) in self.shown().enumerate() {
            let y = r[1] + p.1 + rh * k as f32 - self.scroll;
            let x = r[0] + p.0 + INDENT * self.rows[idx].depth as f32;
            // **Selection is the strong fill, hover a tint** — M57/B50:
            // the hover *was* the strong fill, and there was no selection.
            let selected = Some(idx) == self.selected;
            if selected {
                out.rounded_rect([r[0] + 4.0, y, r[2] - 4.0, y + rh], s.fg, 5.0);
            } else if Some(idx) == self.hot {
                out.rounded_rect([r[0] + 4.0, y, r[2] - 4.0, y + rh], Color(s.fg.0, s.fg.1, s.fg.2, 0x1c), 5.0);
            }
            let col = if selected { s.bg } else { s.fg };
            // A chevron only where there is something to expand.
            if self.has_children(idx) {
                let (cx0, mid, t) = (x + 5.0, y + rh / 2.0, 3.5);
                if self.open[idx] {
                    out.line(Point { x: cx0 - t, y: mid - t / 2.0 },
                             Point { x: cx0, y: mid + t / 2.0 }, 2.0, col);
                    out.line(Point { x: cx0, y: mid + t / 2.0 },
                             Point { x: cx0 + t, y: mid - t / 2.0 }, 2.0, col);
                } else {
                    out.line(Point { x: cx0 - t / 2.0, y: mid - t },
                             Point { x: cx0 + t / 2.0, y: mid }, 2.0, col);
                    out.line(Point { x: cx0 + t / 2.0, y: mid },
                             Point { x: cx0 - t / 2.0, y: mid + t }, 2.0, col);
                }
            }
            out.text_weighted(
                [x + 16.0, y + rh / 2.0 - s.font_size * 0.6, r[2] - p.2, y + rh],
                self.rows[idx].label.as_ref(),
                s.font_size,
                s.font_weight,
                col,
            );
        }
        out.pop_clip();
    }

    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        match ev {
            // **The padding is read, not assumed.** `Tree::SEEDS`
            // declares it reads `PADDING`, so a sheet can set it — and a
            // hit test with `- 8.0` written into it would then pick a
            // different row from the one `paint` drew (M27/T27.11,
            // finding 14).
            // **`Hover`, not `PointerMove`.** A move is delivered only
            // under pointer capture, and capture follows a press — so
            // this arm, written as a move, could fire only while the
            // button was still held after a fold. Two widgets shipped
            // that way (M27/T27.11, finding 3).
            // The pointer left: no row is hot (M57/B50).
            Event::Leave => self.hot.take().is_some(),
            // A wheel scrolls a tree whose rows do not fit its box
            // (M95/T95.9, `OptionList`'s M57/A18); one that fits, or one
            // at an end, declines it to what is behind.
            Event::Scroll { dy, .. } => {
                let max = (self.content_h - self.height).max(0.0);
                let want = (self.scroll - dy).clamp(0.0, max);
                if want == self.scroll {
                    return false;
                }
                self.scroll = want;
                // The lit row is the one now under the pointer, which did
                // not move (M95/T95.10, R-i-close-14); it was the index
                // lit before, scrolled away with its data.
                if self.hot.is_some() {
                    self.hot = self.row_at(cx.local.y - self.pad.top);
                }
                true
            }
            Event::Hover { .. } => {
                let was = self.hot;
                self.hot = self.row_at(cx.local.y - self.pad.top);
                was != self.hot
            }
            // A press selects the row, and folds or unfolds it if it has
            // children — a file explorer's click.
            Event::PointerDown { .. } => match self.row_at(cx.local.y - self.pad.top) {
                Some(idx) => {
                    self.select(idx);
                    self.chosen = true;
                    self.toggle(idx);
                    true
                }
                None => false,
            },
            // Focused: the tree-view keys (M44/T44.10).
            Event::Key { key, down: true } => self.key(*key),
            // The selected branch's Expand or Collapse, as `observe`
            // publishes it (M96/T96.16, R-j-widgets-3).
            Event::Action { action: fulgurite::Action::Expand, .. } => {
                self.selected.filter(|&x| x < self.count && self.has_children(x) && !self.open[x]).is_some_and(|x| self.toggle(x))
            }
            Event::Action { action: fulgurite::Action::Collapse, .. } => {
                self.selected.filter(|&x| x < self.count && self.has_children(x) && self.open[x]).is_some_and(|x| self.toggle(x))
            }
            // **What a press does, for an assistive technology** —
            // M97/T97.7 (R-k-close-11). A press selects a row; the tree is
            // one node, so a reader steps the selection through the shown
            // rows as Down and Up do, and chooses it as Enter does.
            Event::Action { action: fulgurite::Action::Increment, .. } => self.key(Key::Down),
            Event::Action { action: fulgurite::Action::Decrement, .. } => self.key(Key::Up),
            Event::Action { action: fulgurite::Action::Default, .. } => match self.selected.filter(|&x| x < self.count) {
                Some(_) => {
                    self.chosen = true;
                    true
                }
                None => false,
            },
            _ => false,
        }
    }

    /// Arrows walk and fold the tree (M44/T44.10).
    fn owns_arrows(&self) -> bool {
        true
    }

    /// **The selected row, for the scroller around the tree** — M95/T95.8
    /// (R-i-widgets-2, `docs/reveal-decision.md`). A tree with no height
    /// of its own grows to its rows, so its own scroll has nothing to do
    /// and a `ScrollView` round it must bring the row into view; a tree
    /// with a height has already scrolled the row into its box
    /// (`Tree::reveal`), and the rect is where it is drawn. From the
    /// last layout's box, at the current scroll; clamped to the box, so a
    /// row folded half out of it asks for no more than the tree shows.
    /// No selection, or one folded out of sight, answers `None`: the
    /// tree's box with its ring.
    fn reveal_rect(&self, st: &[NodeState], i: usize) -> Option<fulgurite::display::Rect> {
        let sel = self.selected.filter(|&s| s < self.count && self.is_visible(s))?;
        let s = st.get(i)?;
        let r = fulgurite::ops::rect_of(s);
        let k = self.shown().take_while(|&x| x < sel).count();
        let top = r[1] + s.pad.1 + self.row_h * k as f32 - self.scroll;
        let y0 = top.clamp(r[1], r[3]);
        Some([r[0], y0, r[2], (top + self.row_h).clamp(y0, r[3])])
    }

    fulgurite::leaf_common!(Tree<N, S>, 0);

    fulgurite::observe_items! {
    /// What it could not hold, for `W1013` (M92/T92.92).
    fn stats(&self, out: &mut fulgurite::desc::NodeStats) {
        out.dropped = Some(self.dropped);
        out.capacity = Some(N as u32);
    }

    /// `layout` with the scroll kept — `OptionList::probe`'s reason
    /// (M91, R-widgets-other-1): the audit probes at 1e6 px, where every
    /// row fits, and the clamp would pin the scroll to zero after every
    /// agent frame (M95/T95.9).
    fn probe(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let kept = (self.scroll, self.height, self.content_h);
        let size = self.layout(cx, limits, style, st, i);
        (self.scroll, self.height, self.content_h) = kept;
        size
    }
    }

    fulgurite::a11y_items! {
    fn observe(
        &self,
        st: &[NodeState],
        i: usize,
        id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        use fulgurite::observe::accesskit::{Action as Ak, Node as AkNode, NodeId, Rect as AkRect, Role};
        node.set_role(Role::Tree);
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        node.set_size_of_set(self.count);
        // The visible labels, so a drive can assert a collapse without
        // reading pixels.
        let mut v = fulgurite::observe::alloc::string::String::new();
        for i in self.shown() {
            if !v.is_empty() {
                v.push(',');
            }
            v.push_str(self.rows[i].label.as_ref());
        }
        node.set_value(v);
        // **Each shown row is a `TreeItem`, saying whether it is selected
        // and, on a branch, whether it is open** — M96/T96.16
        // (R-j-widgets-3). The tree is focusable and keyboard-driven, and
        // published none of it, so after Down a screen reader announced
        // nothing new. MenuBar's shape: a child per row at
        // `instance_id(id, row, 0)`, bounds where `paint` draws it, the
        // selected one named as the tree's active descendant. None on a
        // tree with no area, as `MenuBar`'s.
        let s = &st[i];
        if s.size.w <= 0.0 || s.size.h <= 0.0 {
            return;
        }
        let r = fulgurite::ops::rect_of(s);
        for (k, idx) in self.shown().enumerate() {
            let y = r[1] + s.pad.1 + self.row_h * k as f32 - self.scroll;
            let mut c = AkNode::new(Role::TreeItem);
            c.set_label(self.rows[idx].label.as_ref());
            c.set_level(self.rows[idx].depth as usize + 1);
            c.set_bounds(AkRect { x0: r[0] as f64, y0: y as f64, x1: r[2] as f64, y1: (y + self.row_h) as f64 });
            c.set_selected(Some(idx) == self.selected);
            if self.has_children(idx) {
                c.set_expanded(self.open[idx]);
            }
            let cid = NodeId(fulgurite::observe::instance_id(id, idx as u64, 0));
            if Some(idx) == self.selected {
                node.set_active_descendant(cid);
            }
            extra.push((cid, c));
            node.push_child(cid);
        }
        // What can be done to the selection: fold or unfold it, exactly
        // the one that would change something (M54/T54.4), handled as
        // `Event::Action` in `on_event`.
        if let Some(sel) = self.selected.filter(|&x| x < self.count && self.has_children(x)) {
            node.add_action(if self.open[sel] { Ak::Collapse } else { Ak::Expand });
        }
        // The press's twins (M97/T97.7, R-k-close-11): a step to the next
        // or the previous shown row, exactly the ones that would move (with
        // no selection either selects the first), and a click choosing the
        // selected row.
        let shown = self.shown().count();
        let at = self.selected.and_then(|x| self.shown().position(|r| r == x));
        if shown > 0 && at.is_none_or(|k| k + 1 < shown) {
            node.add_action(Ak::Increment);
        }
        if shown > 0 && at.is_none_or(|k| k > 0) {
            node.add_action(Ak::Decrement);
        }
        if self.selected.is_some_and(|x| x < self.count) {
            node.add_action(Ak::Click);
        }
    }
    }
}

impl<const N: usize, T: TextStorage, S> fulgurite::event::Handlers<S> for Tree<N, T> {
    fn handler(
        &self,
        _sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &EventCtx)> {
        None
    }
}

/// [`Tree::shown`]'s walk: the next row at or after `at` that no closed
/// row hides.
struct Shown<'a, const N: usize, S: TextStorage> {
    tree: &'a Tree<N, S>,
    at: usize,
}

impl<const N: usize, S: TextStorage> Iterator for Shown<'_, N, S> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        let t = self.tree;
        if self.at >= t.count {
            return None;
        }
        let row = self.at;
        self.at += 1;
        walk_step();
        // A closed row hides the run of deeper rows after it; a leaf's
        // `open` flag hides nothing, since no deeper row follows it.
        if !t.open[row] {
            let d = t.rows[row].depth;
            while self.at < t.count && t.rows[self.at].depth > d {
                self.at += 1;
                walk_step();
            }
        }
        Some(row)
    }
}

#[cfg(all(test, feature = "std"))]
std::thread_local! {
    /// **Rows examined by a visibility walk** — M95/T95.22 (R-i-widgets-3),
    /// counted only in this crate's own tests, so the arm is a count of work
    /// and not a clock (`docs/results-costs-m95d.md`).
    ///
    /// **Per thread** (M97, R-k-close-12): the test harness runs this crate's
    /// unit tests on parallel threads, and a process-wide count took a sibling
    /// test's walks into a measurement, so the linearity bound failed when one
    /// landed inside it. A thread counts only its own walks.
    static WALK_STEPS: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

#[inline(always)]
fn walk_step() {
    #[cfg(all(test, feature = "std"))]
    WALK_STEPS.with(|c| c.set(c.get() + 1));
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;

    /// One `visible()`, a `row_at` at the last row, a `key(End)` (the
    /// walk and the reveal) and, with `alloc`, one paint: the rows a
    /// visibility walk examined for one root and `n - 1` open children.
    fn steps<const N: usize>(n: usize) -> usize {
        steps_beside::<N>(n, || ())
    }

    /// [`steps`], with `beside` run after the count is read and before the
    /// walks it counts: the place a concurrent test's walk would land.
    fn steps_beside<const N: usize>(n: usize, beside: impl FnOnce()) -> usize {
        let mut t: Tree<N> = Tree::new((0..n).map(|i| Branch::new("row", u8::from(i > 0))));
        t.height = 600.0;
        t.content_h = n as f32 * t.row_h;
        t.selected = Some(0);
        let before = WALK_STEPS.with(core::cell::Cell::get);
        beside();
        assert_eq!(t.visible(), n, "setup: every row is visible");
        assert_eq!(t.row_at((n - 1) as f32 * t.row_h + 1.0), Some(n - 1), "setup: row_at reached the last row");
        assert!(t.key(Key::End), "setup: End moved the selection");
        assert_eq!(t.selected, Some(n - 1));
        #[cfg(feature = "alloc")]
        {
            let mut st = [NodeState::default()];
            st[0].size = Size { w: 260.0, h: 600.0 };
            let mut out = fulgurite::display::DisplayList::new();
            t.paint(&st, 0, &mut out);
            assert!(out.cmds.len() > n, "setup: the paint drew every row ({} cmds)", out.cmds.len());
        }
        WALK_STEPS.with(core::cell::Cell::get) - before
    }

    /// **The walk is linear in the rows** — M95/T95.22 (R-i-widgets-3).
    /// At HEAD before the fix every one of the four calls walked back
    /// from each row to its parent, so a folder of n rows cost about
    /// n²/2 steps each, and 4x the rows cost about 16x.
    #[test]
    fn the_visibility_walk_is_linear_in_the_rows() {
        let a = steps::<1000>(1000);
        let b = steps::<4000>(4000);
        let ratio = b as f64 / a as f64;
        std::println!("walk steps: n=1000 {a}, n=4000 {b}, ratio {ratio:.2} (bound 5)");
        assert!(ratio <= 5.0, "the visibility walk is superlinear: {a} -> {b} steps, ratio {ratio:.2} > 5");
    }

    /// **Another thread's walk is not counted** — M97 (R-k-close-12).
    /// The count was one process-wide static, and the test harness runs
    /// this binary's tests on parallel threads, so a sibling test walking
    /// a tree while [`the_visibility_walk_is_linear_in_the_rows`] measured
    /// added its rows to the measurement, and the ratio failed when one
    /// landed in it (once in four runs, seen). Set up as an order, not a
    /// race: a thread walks a tree of 50 rows and is joined inside the
    /// measured span.
    #[test]
    fn a_walk_on_another_thread_is_not_counted() {
        let alone = steps::<200>(200);
        let mut other = 0;
        let beside = steps_beside::<200>(200, || {
            other = std::thread::spawn(|| {
                let t: Tree<64> = Tree::new((0..50).map(|i| Branch::new("other", u8::from(i > 0))));
                t.shown().count()
            })
            .join()
            .expect("the other thread's walk");
        });
        std::println!("walk steps for n=200: alone {alone}, with a 50-row walk on another thread {beside} (want equal; that walk showed {other} rows)");
        assert_eq!(other, 50, "setup: the other thread's walk did not run");
        assert_eq!(beside, alone, "another thread's walk was counted: {alone} -> {beside}");
    }

    /// **The forward walk shows exactly the rows `is_visible` does** —
    /// M95/T95.22. Generated trees, regular (a row at most one level
    /// deeper than the one above) and irregular (depths that jump), with
    /// closed rows at every level; a walk that skips one row too many or
    /// too few is red here, not only slow.
    #[test]
    fn the_forward_walk_agrees_with_is_visible() {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = |m: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % m
        };
        let (mut hidden, mut shown) = (0usize, 0usize);
        for case in 0..400 {
            let n = 1 + next(60) as usize;
            let irregular = case % 2 == 1;
            let mut depth = 0u8;
            let rows: std::vec::Vec<Branch> = (0..n)
                .map(|_| {
                    depth = if irregular { next(5) as u8 } else { (next(u64::from(depth) + 2) as u8).min(depth + 1) };
                    Branch::new("r", depth)
                })
                .collect();
            let mut t: Tree<64> = Tree::new(rows);
            for i in 0..n {
                t.open[i] = next(3) != 0;
            }
            let want: std::vec::Vec<usize> = (0..n).filter(|&i| t.is_visible(i)).collect();
            let got: std::vec::Vec<usize> = t.shown().collect();
            assert_eq!(got, want, "case {case}: depths {:?}, open {:?}",
                (0..n).map(|i| t.rows[i].depth).collect::<std::vec::Vec<_>>(), &t.open[..n]);
            shown += want.len();
            hidden += n - want.len();
        }
        // The setup: closed rows did hide rows, and rows were shown.
        assert!(hidden > 1000 && shown > 1000, "setup: {hidden} hidden, {shown} shown");
    }
}
