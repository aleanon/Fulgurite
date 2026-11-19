//! M27/T27.10 — the data group: `Pagination`, `Tree`, `DataGrid`.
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
/// Five digits: 65 535 pages is `u16::MAX`, and a paginator with more
/// than that has a different problem.
pub struct PageLabel([u8; 5], usize);

impl PageLabel {
    pub fn new(mut n: usize) -> PageLabel {
        let mut buf = [b'0'; 5];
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
}

impl Default for Pagination {
    fn default() -> Self {
        Pagination { pages: 1, page: 0, start: 2, hot: None, width: 0.0, widths: [0.0; MAX_PAGES] }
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
    pub fn new(pages: usize) -> Self {
        Pagination { pages: pages.max(1), page: 0, start: 2, hot: None, width: 0.0, widths: [0.0; MAX_PAGES] }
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
        let kept = (self.width, self.widths);
        let size = self.layout(cx, limits, style, st, i);
        (self.width, self.widths) = kept;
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
        let dim = Color(s.fg.0, s.fg.1, s.fg.2, 0x60);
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
            Event::Key { key: Key::Home, down: true } => self.go(0),
            Event::Key { key: Key::End, down: true } => self.go(usize::MAX),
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
        node.set_size_of_set(self.pages);
        node.set_position_in_set(self.page + 1);
        node.set_value(fulgurite::observe::alloc::format!("{} of {}", self.page + 1, self.pages));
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
/// between this and [`DataGrid`], whose rows it does not own at all.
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
}

/// A tree row's height.
const TREE_ROW_H: f32 = 26.0;
/// How far each level is indented.
const INDENT: f32 = 18.0;

impl<const N: usize, S: TextStorage> Default for Tree<N, S> {
    fn default() -> Self {
        Tree {
            rows: core::array::from_fn(|_| Branch::default()),
            count: 0,
            dropped: 0,
            open: [true; N],
            hot: None,
            selected: None,
            chosen: false,
            height: 0.0,
            pad: Edges::all(8.0),
        }
    }
}

impl<const N: usize, S: TextStorage> Tree<N, S> {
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
            if self.rows[k].depth < depth {
                if !self.open[k] {
                    return false;
                }
                depth = self.rows[k].depth;
            }
        }
        true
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
        (0..self.count).filter(|&i| self.is_visible(i)).count()
    }

    /// The row the pointer is over, if any — published so a test can
    /// assert the highlight rather than the pixels under it.
    pub fn hot(&self) -> Option<usize> {
        self.hot
    }

    fn row_at(&self, y: f32) -> Option<usize> {
        if self.height <= 0.0 || y < 0.0 {
            return None;
        }
        let k = (y / TREE_ROW_H) as usize;
        (0..self.count).filter(|&i| self.is_visible(i)).nth(k)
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
    /// Answers whether anything moved.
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
        match self.hot {
            Some(h) if h < self.count && self.selected != Some(h) => {
                self.selected = Some(h);
                true
            }
            _ => moved,
        }
    }

    fn key_walk(&mut self, key: Key) -> bool {
        let shown: [Option<usize>; N] = {
            let mut a = [None; N];
            let mut n = 0;
            for i in 0..self.count {
                if self.is_visible(i) {
                    a[n] = Some(i);
                    n += 1;
                }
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
        _cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let me = style[i];
        if !me.visible {
            return fulgurite::ops::hide_subtree(st, i, limits, 1);
        }
        let content = Size {
            w: limits.max_w,
            h: self.visible() as f32 * TREE_ROW_H + me.padding.vertical(),
        };
        let s = fulgurite::ops::resolve_self(limits, &me, content);
        self.height = s.h;
        self.pad = me.padding;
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
        let mut k = 0usize;
        for idx in 0..self.count {
            if !self.is_visible(idx) {
                continue;
            }
            let y = r[1] + p.1 + TREE_ROW_H * k as f32;
            let x = r[0] + p.0 + INDENT * self.rows[idx].depth as f32;
            // **Selection is the strong fill, hover a tint** — M57/B50:
            // the hover *was* the strong fill, and there was no selection.
            let selected = Some(idx) == self.selected;
            if selected {
                out.rounded_rect([r[0] + 4.0, y, r[2] - 4.0, y + TREE_ROW_H], s.fg, 5.0);
            } else if Some(idx) == self.hot {
                out.rounded_rect([r[0] + 4.0, y, r[2] - 4.0, y + TREE_ROW_H], Color(s.fg.0, s.fg.1, s.fg.2, 0x1c), 5.0);
            }
            let col = if selected { s.bg } else { s.fg };
            // A chevron only where there is something to expand.
            if self.has_children(idx) {
                let (cx0, mid, t) = (x + 5.0, y + TREE_ROW_H / 2.0, 3.5);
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
                [x + 16.0, y + TREE_ROW_H / 2.0 - s.font_size * 0.6, r[2] - p.2, y + TREE_ROW_H],
                self.rows[idx].label.as_ref(),
                s.font_size,
                s.font_weight,
                col,
            );
            k += 1;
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
            _ => false,
        }
    }

    /// Arrows walk and fold the tree (M44/T44.10).
    fn owns_arrows(&self) -> bool {
        true
    }

    fulgurite::leaf_common!(Tree<N, S>, 0);

    fulgurite::observe_items! {
    /// What it could not hold, for `W1013` (M92/T92.92).
    fn stats(&self, out: &mut fulgurite::desc::NodeStats) {
        out.dropped = Some(self.dropped);
        out.capacity = Some(N as u32);
    }
    }

    fulgurite::a11y_items! {
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_role(fulgurite::observe::accesskit::Role::Tree);
        node.set_size_of_set(self.count);
        // The visible labels, so a drive can assert a collapse without
        // reading pixels.
        let mut v = fulgurite::observe::alloc::string::String::new();
        for i in 0..self.count {
            if self.is_visible(i) {
                if !v.is_empty() {
                    v.push(',');
                }
                v.push_str(self.rows[i].label.as_ref());
            }
        }
        node.set_value(v);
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

// ---- DataGrid --------------------------------------------------------

/// Part ids — unique within the grid, which is all they have to be since
/// M27/T27.0's descendant step.
pub const PART_ROWS: &str = "grid-rows";

/// A spreadsheet grid over rows the application binds.
///
/// **It owns no data.** Its rows are a [`fulgurite::repeat::Repeat`]
/// of the application's own row type, bound by the `fn` `Repeat` takes —
/// because a grid is a *view* of a table someone else holds, and copying
/// it in would be a second copy to keep in step. That is the opposite
/// call from `Chooser`, which owns its options, and the reason is the
/// same in both: who the data belongs to.
///
/// # A sheet, not a list
///
/// It read as a list — a header over rows with hairlines between them —
/// and was reported as one. It draws what a spreadsheet draws:
///
/// * **cells** — a rule at every column boundary, through the header
///   and the body, and one between rows;
/// * a **header band** and a **row-number gutter** ([`DataGrid::row_numbers`]),
///   tinted, meeting in a corner cell; the gutter follows the scroll;
/// * an **active cell**, outlined in the grid's `border_color` (the
///   palette's accent role), with its row number and column heading
///   tinted to match. A press on a cell makes it active; so do the
///   arrows, Home/End (first and last column), Ctrl+Home/End (first
///   and last row) and PageUp/PageDown, each scrolling the cell into
///   view. The grid is focusable for exactly this: D3 found its rows
///   unreachable from the keyboard (M57).
///
/// * a **scrollbar** in its own strip right of the columns
///   ([`DataGrid::SCROLLBAR_W`]): the thumb drags, and a press on the
///   track moves the thumb there and keeps dragging. It was drawn and took
///   no press at all.
///
/// A row selected either way is reported once by
/// [`DataGrid::take_selected`], and [`DataGrid::active`] is the cell.
///
/// # Cells line up by construction
///
/// The body is handed a box exactly as wide as its columns and already
/// past the gutter, so a row whose `k`-th child is `FILL` gives it exactly
/// column `k` — [`DataGrid::column_width`]. The rules are drawn at those
/// boundaries, so **a cell pads its own text** by [`DataGrid::CELL_INSET`]:
/// the grid cannot inset a label inside the application's row, and a
/// grid that inset the whole body would draw its rules through the text.
///
/// # Columns — M92/T92.92
///
/// **`C` is how many columns it holds**, a const parameter with no
/// default (T92.36's rule), where a module constant of eight stood;
/// headings beyond it are **cut and counted** ([`DataGrid::dropped`],
/// lint `W1013`). **`H` is the headings' storage**, `&'static str` unless
/// named, so a sheet over a file read at run time can name its columns.
pub struct DataGrid<R: Widget + Default + 'static, D: 'static, const C: usize, H: TextStorage = &'static str> {
    columns: [H; C],
    column_count: usize,
    /// Headings handed over that did not fit in `C`.
    dropped: u32,
    pub rows: fulgurite::repeat::Repeat<R, D>,
    /// Each column header's alignment: `Start` or `End`.
    pub align: [fulgurite::style::Align; C],
    /// Draw the row-number gutter. On by default: it is most of what makes
    /// a grid read as a sheet.
    pub row_numbers: bool,
    /// Each header's measured width, for an `End` header.
    header_w: [f32; C],
    /// The active cell's column; its row is `rows.current`.
    col: usize,
    /// The gutter's width from layout, and the body's height, which the
    /// keyboard scrolls against.
    gutter: f32,
    body_h: f32,
    /// Its own width from layout: `on_event` has no state array, and the
    /// column under a press is this width's arithmetic.
    width: f32,
    /// A thumb drag in flight: where in the thumb it was grabbed, from
    /// the thumb's top.
    drag: Option<f32>,
}

impl<R: Widget + Default + 'static, D: 'static, const C: usize, H: TextStorage> Default for DataGrid<R, D, C, H> {
    fn default() -> Self {
        DataGrid::new(core::iter::empty::<H>(), 0, 24.0, |_, _, _| {})
    }
}

/// `n` in decimal, into `buf`: a row number, painted without allocating
/// (a paint is steady-state code — T29.5).
fn decimal(mut n: usize, buf: &mut [u8; 20]) -> &str {
    let mut at = buf.len();
    loop {
        at -= 1;
        buf[at] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    core::str::from_utf8(&buf[at..]).unwrap_or("")
}

impl<R: Widget + Default + 'static, D: 'static, const C: usize, H: TextStorage> DataGrid<R, D, C, H> {
    const ROWS: usize = 1;
    /// The header's height.
    const HEADER: f32 = 28.0;
    /// How far a cell's text sits from its column's rule — the header's,
    /// and what a row's cell should use for its own (see the type's docs).
    /// Also the strip at the right of the body where the scroll thumb runs.
    pub const CELL_INSET: f32 = 8.0;
    /// The narrowest row-number gutter.
    const MIN_GUTTER: f32 = 36.0;
    /// The scrollbar's strip, right of the columns: wide enough to grab.
    /// It was the 8 px cell inset with a 4 px thumb drawn in it, and
    /// nothing took a press there at all.
    pub const SCROLLBAR_W: f32 = 12.0;
    /// The thumb's width inside the strip, and its shortest length.
    const THUMB_W: f32 = 6.0;
    const MIN_THUMB: f32 = 24.0;

    pub fn new<I>(
        columns: I,
        count: usize,
        row_extent: f32,
        bind: fn(&mut R, usize, &D),
    ) -> Self
    where
        I: IntoIterator,
        I::Item: Into<H>,
    {
        let mut rows = fulgurite::repeat::Repeat::new(count, row_extent, bind);
        rows.hover_rows = true;
        rows.select_rows = true;
        let mut g = DataGrid {
            columns: core::array::from_fn(|_| H::default()),
            column_count: 0,
            dropped: 0,
            rows,
            align: [fulgurite::style::Align::Start; C],
            row_numbers: true,
            header_w: [0.0; C],
            col: 0,
            gutter: 0.0,
            body_h: 0.0,
            width: 0.0,
            drag: None,
        };
        g.set_columns(columns);
        g
    }

    /// Replace the headings: the first `C` are kept and the rest counted
    /// ([`dropped`](Self::dropped)). The active column is clamped to what
    /// is left.
    pub fn set_columns<I>(&mut self, columns: I)
    where
        I: IntoIterator,
        I::Item: Into<H>,
    {
        (self.column_count, self.dropped) = crate::fill_capped(&mut self.columns, columns);
        self.col = self.col.min(self.column_count.saturating_sub(1));
    }

    /// How many headings the last [`new`](Self::new) or
    /// [`set_columns`](Self::set_columns) was handed beyond the `C` this
    /// grid holds. Lint `W1013` reports it when it is not zero.
    pub fn dropped(&self) -> u32 {
        self.dropped
    }

    /// How wide one column is, given the grid's own width: what is left
    /// after the gutter and the thumb's strip, divided evenly.
    ///
    /// **Published, because a row cannot line up with a number it
    /// cannot see.** The rows are the application's widget, bound by a
    /// plain `fn`; the review measured the `Size` column's values 72 px
    /// left of the `Size` header on a demo whose header and rows were
    /// each correct (M27/T27.11, finding 4). The body's box is exactly
    /// these columns, so `FILL` cells agree with it by construction, and
    /// `the_header_sits_over_a_row_that_follows_the_column_rule` pins it.
    pub fn column_width(&self, grid_w: f32) -> f32 {
        (grid_w - self.gutter - Self::SCROLLBAR_W).max(0.0) / self.column_count.max(1) as f32
    }

    /// The thumb as `(top, length)` from the body's top, while the rows
    /// overflow — **the one geometry** `paint` draws and `on_event` grabs,
    /// so the thumb a person sees is the thumb a press finds.
    fn thumb(&self) -> Option<(f32, f32)> {
        let (view, content) = (self.body_h, self.rows.count as f32 * self.rows.item_extent);
        if view <= 0.0 || content <= view + 0.5 {
            return None;
        }
        let len = (view * view / content).max(Self::MIN_THUMB).min(view);
        let at = (view - len) * (self.rows.scroll / (content - view)).clamp(0.0, 1.0);
        Some((at, len))
    }

    /// Scroll so the thumb's top sits at `top` from the body's top.
    fn scroll_thumb_to(&mut self, top: f32) -> bool {
        let Some((_, len)) = self.thumb() else { return false };
        let (view, content) = (self.body_h, self.rows.count as f32 * self.rows.item_extent);
        let track = (view - len).max(0.0);
        let frac = if track > 0.0 { (top / track).clamp(0.0, 1.0) } else { 0.0 };
        let want = frac * (content - view);
        core::mem::replace(&mut self.rows.scroll, want) != want
    }

    pub fn columns(&self) -> usize {
        self.column_count
    }

    /// The row a press or a key selected since the last call — and
    /// clears it.
    pub fn take_selected(&mut self) -> Option<usize> {
        self.rows.take_selected()
    }

    /// The selected row, drawn with the current-row tint.
    pub fn selected(&self) -> Option<usize> {
        self.rows.current
    }

    /// The active cell as `(row, column)`, once a row has been selected.
    pub fn active(&self) -> Option<(usize, usize)> {
        self.rows.current.map(|r| (r, self.col))
    }

    /// Column `i`'s heading, or `""` past the end.
    pub fn column(&self, i: usize) -> &str {
        self.columns[..self.column_count].get(i).map_or("", |h| h.as_ref())
    }

    /// Make `(row, col)` the active cell, clamped to the sheet, and scroll
    /// it into view. Answers whether anything moved.
    fn go_to(&mut self, row: usize, col: usize) -> bool {
        if self.rows.count == 0 || self.column_count == 0 {
            return false;
        }
        let row = row.min(self.rows.count - 1);
        let col = col.min(self.column_count - 1);
        let moved = self.rows.current != Some(row) || self.col != col;
        self.col = col;
        self.rows.select(row);
        let scrolled = self.rows.scroll_into_view(row, self.body_h);
        moved || scrolled
    }

    /// The column under `x`, from the grid's own left edge.
    fn column_at(&self, x: f32, grid_w: f32) -> Option<usize> {
        let each = self.column_width(grid_w);
        let along = x - self.gutter;
        if each <= 0.0 || along < 0.0 {
            return None;
        }
        let k = (along / each) as usize;
        (k < self.column_count).then_some(k)
    }
}

pub struct GridTable<R>(core::marker::PhantomData<R>);

impl<R: Widget + Default + 'static> GridTable<R> {
    const N: usize = 1 + <fulgurite::repeat::Repeat<R, ()> as Widget>::NODE_COUNT;
    const ARRAY: [NodeDesc; 2] = {
        // A `Repeat` is one table node whatever its rows, so a grid is
        // exactly two — the header, gutter and rules are this node's own
        // paint. Focusable, because the active cell moves by key.
        assert!(Self::N == 2, "a Repeat is one table node");
        let mut t = [NodeDesc::EMPTY; 2];
        // **The grid is the Tab stop**, not its rows: the active *cell*
        // moves by key (the sheet), which is the grid's arithmetic. M44/
        // T44.10 had made the rows the stop, with an active row; the sheet
        // supersedes it, and one stop is what a keyboard user expects.
        t[0] = NodeDesc::new(1, NO_PARENT, 0, 1, NodeDesc::CONTAINER | NodeDesc::FOCUSABLE);
        t[1] = NodeDesc::new(0, 0, 0, 0, 0).with_id(PART_ROWS);
        t
    };
    pub const SLICE: &'static [NodeDesc] = &Self::ARRAY;

    const SEED_ARRAY: [Seed; 2] = {
        let mut s = [Seed::WIDGET; 2];
        s[0] = Seed::new(<DataGrid<R, (), 0> as Widget>::KIND, <DataGrid<R, (), 0> as Widget>::type_defaults, Fields::of(&[
                Fields::WIDTH,
                Fields::HEIGHT,
                Fields::PADDING,
                Fields::BACKGROUND,
                Fields::BORDER,
                Fields::BACKGROUND_FILL,
                Fields::COLOR,
                Fields::FONT_SIZE,
                Fields::RADIUS,
                Fields::VISIBLE,
            ])).with_roles(fulgurite::style::SeedRoles::NONE
                .color(fulgurite::style::Role::Muted)
                .background(fulgurite::style::Role::Raised)
                // The active cell's outline — not a frame: the grid draws
                // its own frame in the rule colour, and `border_width` is
                // zero by default.
                .border(fulgurite::style::Role::Accent));
        s[1] = <fulgurite::repeat::Repeat<R, ()> as Widget>::SEEDS[0];
        s
    };
    pub const SEED_SLICE: &'static [Seed] = &Self::SEED_ARRAY;
}

impl<R: Widget + Default + 'static, D: 'static, const C: usize, H: TextStorage> Widget for DataGrid<R, D, C, H> {
    /// Every spliced child's, so a row template's names reach
    /// `include_lss!` through this widget (M91/T91.42).
    const ARENA_NAMES: fulgurite::widget::ArenaNames =
        fulgurite::widget::ArenaNames::union(&[<fulgurite::repeat::Repeat<R, D> as Widget>::ARENA_NAMES]);
    const NODE_COUNT: usize = 2;
    const DEPTH: usize = 1 + <fulgurite::repeat::Repeat<R, D> as Widget>::DEPTH;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] = GridTable::<R>::SLICE;
    const KIND: &'static str = "datagrid";
    const SEEDS: &'static [Seed] = GridTable::<R>::SEED_SLICE;

    fn type_defaults() -> Style {
        Style {
            width: Length::FILL,
            height: Length::Fixed(200.0),
            background: Color(0xff, 0xff, 0xff, 0xff),
            color: Color(0x5b, 0x66, 0x7a, 0xff),
            border_color: Color(0x25, 0x63, 0xeb, 0xff),
            font_size: 13.0,
            font_weight: 600.0,
            radius: 8.0,
            ..Style::default()
        }
    }
}

impl<R: Widget + Default + Node + 'static, D: 'static, const C: usize, H: TextStorage> Node for DataGrid<R, D, C, H> {
    fulgurite::node_count!();

    fulgurite::observe_items! {
    /// The headings it could not hold, for `W1013` (M92/T92.92). The
    /// rows' own counts are the repeater's, at its own node.
    fn stats(&self, out: &mut fulgurite::desc::NodeStats) {
        out.dropped = Some(self.dropped);
        out.capacity = Some(C as u32);
    }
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
        let s = fulgurite::ops::resolve_self(
            limits,
            &me,
            Size { w: limits.max_w, h: limits.max_h },
        );
        // The gutter fits the largest row number, in the header's face.
        self.gutter = if self.row_numbers {
            let mut buf = [0u8; 20];
            let widest = cx.text.measure_weighted(decimal(self.rows.count.max(1), &mut buf), me.font_size, me.font_weight, f32::INFINITY).w;
            // Whole pixels: the rows are placed at a snapped x (M57/A15),
            // and the rules are drawn at the gutter's edge.
            fulgurite::num::ceil(widest + 2.0 * Self::CELL_INSET).max(Self::MIN_GUTTER)
        } else {
            0.0
        };
        // The rows get what is left under the header — **its resolved
        // height, not the limits it was offered**, which is the
        // asymmetry M27/T27.4 fixed inside `Repeat` and which a caller
        // has to respect too or the repeater cannot scroll.
        let inner = (s.w - self.gutter - Self::SCROLLBAR_W).max(0.0);
        self.width = s.w;
        self.body_h = (s.h - Self::HEADER).max(0.0);
        let body = Constraints { min_w: inner, max_w: inner, min_h: 0.0, max_h: self.body_h };
        self.rows.layout(cx, body, style, st, i + Self::ROWS);
        for k in 0..self.column_count {
            if self.align[k] == fulgurite::style::Align::End {
                self.header_w[k] = cx.text.measure_weighted(self.columns[k].as_ref(), me.font_size, me.font_weight, f32::INFINITY).w;
            }
        }
        fulgurite::ops::record_painted(st, i, limits, s, &me)
    }

    fn place(&mut self, origin: Point, style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = origin;
        self.rows.place(
            Point { x: origin.x + self.gutter, y: origin.y + Self::HEADER },
            style,
            st,
            i + Self::ROWS,
        );
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = fulgurite::ops::rect_of(s);
        if r[2] <= r[0] || r[3] <= r[1] {
            return;
        }
        let tint = |a: u8| Color(s.fg.0, s.fg.1, s.fg.2, a);
        let accent = |a: u8| Color(s.border_color.0, s.border_color.1, s.border_color.2, a);
        let rule = tint(0x33);
        let each = self.column_width(r[2] - r[0]);
        let (c0, body_top) = (r[0] + self.gutter, r[1] + Self::HEADER);
        // A column boundary, snapped as the cells' own positions are.
        let edge = |k: usize| fulgurite::num::round(c0 + each * k as f32);
        let right = edge(self.column_count);
        let b = fulgurite::ops::rect_of(&st[i + Self::ROWS]);
        let ext = self.rows.item_extent;
        // Which row is active, and where it is drawn, if it is on screen.
        let active = self.rows.current.filter(|&row| row < self.rows.count);
        let row_y = |row: usize| b[1] + row as f32 * ext - self.rows.scroll;

        fulgurite::ops::fill(st, i, out);
        out.rounded_rect(r, s.bg, s.radius);
        out.push_clip(r);
        // The header band and the gutter, one tint, meeting in the corner.
        out.rect([r[0], r[1], r[2], body_top], tint(0x10));
        if self.gutter > 0.0 {
            out.rect([r[0], body_top, c0, r[3]], tint(0x10));
        }
        // The active cell's heading and row number, tinted to match it.
        if let Some(row) = active {
            out.rect([edge(self.col), r[1], edge(self.col + 1), body_top], accent(0x26));
            if self.gutter > 0.0 {
                let y = row_y(row);
                out.push_clip([r[0], body_top, c0, r[3]]);
                out.rect([r[0], y, c0, y + ext], accent(0x26));
                out.pop_clip();
            }
        }
        for k in 0..self.column_count {
            let mut x = c0 + each * k as f32 + Self::CELL_INSET;
            if self.align[k] == fulgurite::style::Align::End {
                x = c0 + each * (k + 1) as f32 - Self::CELL_INSET - self.header_w[k];
            }
            out.text_weighted(
                [x, r[1] + Self::HEADER / 2.0 - s.font_size * 0.6,
                 x + each, r[1] + Self::HEADER],
                self.columns[k].as_ref(),
                s.font_size,
                s.font_weight,
                s.fg,
            );
        }
        out.pop_clip();

        self.rows.paint(st, i + Self::ROWS, out);

        // The row numbers and the rules, clipped below the header so a
        // scrolled row never draws over it.
        let below = [r[0], body_top, r[2], r[3]];
        out.push_clip(below);
        if ext > 0.0 && b[3] > b[1] {
            let first = (self.rows.scroll / ext) as usize;
            let mut k = first;
            while k < self.rows.count {
                let y = row_y(k);
                if y > r[3] {
                    break;
                }
                if self.gutter > 0.0 {
                    let mut buf = [0u8; 20];
                    let strong = active == Some(k);
                    out.text_weighted(
                        [r[0] + Self::CELL_INSET, y + ext / 2.0 - s.font_size * 0.6, c0, y + ext],
                        decimal(k + 1, &mut buf),
                        s.font_size,
                        if strong { 700.0 } else { 400.0 },
                        s.fg,
                    );
                }
                // The rule under row k, across the gutter and the cells —
                // one whole pixel, as every rule here is (X10: a 1 px line
                // on a half-pixel edge renders 2 px wide and pale).
                let yb = fulgurite::num::round(y + ext);
                out.rect([r[0], yb - 1.0, right, yb], tint(0x22));
                k += 1;
            }
        }
        out.pop_clip();
        // The column rules, through the header and the body; the first is
        // the gutter's edge, the last the sheet's. Each in the pixel just
        // inside its boundary's left, so the last one closes the sheet.
        for k in 0..=self.column_count {
            if k == 0 && self.gutter <= 0.0 {
                continue;
            }
            let x = edge(k);
            out.rect([x - 1.0, r[1], x, r[3]], rule);
        }
        // The rule under the header, so it reads as a header rather than as
        // a first row.
        out.rect([r[0], body_top - 1.0, right, body_top], rule);

        // The active cell, over its row's tint and inside the body.
        if let Some(row) = active {
            let y = row_y(row);
            out.push_clip(below);
            let (y0, y1) = (fulgurite::num::round(y), fulgurite::num::round(y + ext));
            out.stroked_rect([edge(self.col) - 1.0, y0 - 1.0, edge(self.col + 1), y1], accent(0xff), 0.0, 2.0);
            out.pop_clip();
        }

        // The scrollbar, in the strip right of the cells, while the rows
        // overflow: a faint track, and a thumb whose length is the
        // viewport's share of the content and whose position is the
        // scroll's — darker while it is being dragged.
        if let Some((at, len)) = self.thumb() {
            let x = right + (Self::SCROLLBAR_W - Self::THUMB_W) / 2.0;
            let y = body_top + at;
            out.rounded_rect([x, body_top + 2.0, x + Self::THUMB_W, r[3] - 2.0], tint(0x14), Self::THUMB_W / 2.0);
            let a = if self.drag.is_some() { 0xa0 } else { 0x70 };
            out.rounded_rect([x, y + 2.0, x + Self::THUMB_W, y + len - 2.0], tint(a), Self::THUMB_W / 2.0);
        }
        // The frame, in the rules' colour, and an author's border over it.
        out.stroked_rect(r, rule, s.radius, 1.0);
        fulgurite::ops::border(st, i, out);
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<fulgurite::Hit> {
        if !fulgurite::hit::contains(&st[i], x, y) {
            return None;
        }
        // The rows first. The header and gutter answer as the grid itself,
        // so a wheel over them reaches `on_event` and scrolls the rows
        // (M57/B51), and a press on a heading picks its column.
        self.rows.hit(st, i + Self::ROWS, x, y).or(Some(fulgurite::Hit {
            node: i as u32,
            inner: None,
            local: Point { x: x - st[i].pos.x, y: y - st[i].pos.y },
        }))
    }

    /// The wheel over the header, a press on a cell or a heading, and the
    /// keys that move the active cell.
    ///
    /// A press on a cell reaches here **bubbled** from the rows, which
    /// record the row and decline it (a control inside a row still gets
    /// its press first); the pass hands every node it climbs to its own
    /// `local`, so the column is this node's arithmetic.
    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        let w = self.width;
        match ev {
            Event::Scroll { .. } if cx.target == cx.node => self.rows.on_event(ev, cx),
            // **The scrollbar** — a press on the thumb grabs it where it
            // landed; a press on the track jumps the thumb to centre there
            // and grabs it too. Consumed, so the grid holds the capture and
            // the drag follows the pointer off the strip.
            Event::PointerDown { .. }
                if cx.local.x >= self.gutter + self.column_width(w) * self.column_count as f32
                    && cx.local.y >= Self::HEADER =>
            {
                let Some((at, len)) = self.thumb() else { return false };
                let y = cx.local.y - Self::HEADER;
                if y >= at && y <= at + len {
                    self.drag = Some(y - at);
                } else {
                    self.drag = Some(len / 2.0);
                    self.scroll_thumb_to(y - len / 2.0);
                }
                true
            }
            Event::PointerMove { .. } if self.drag.is_some() => {
                let grab = self.drag.unwrap_or(0.0);
                self.scroll_thumb_to(cx.local.y - Self::HEADER - grab)
            }
            Event::PointerUp { .. } if self.drag.is_some() => {
                self.drag = None;
                true
            }
            // **The row from this node's own `local`, not `cx.row`**: the
            // row is the repeater's coordinate and does not survive the
            // climb out of it, so the grid reads its own — the body starts
            // under the header and is scrolled by the rows' offset.
            Event::PointerDown { .. } => {
                let Some(col) = self.column_at(cx.local.x, w) else { return false };
                if cx.local.y < Self::HEADER {
                    // A heading: that column, in the active row (or the first).
                    let row = self.rows.current.unwrap_or(0);
                    return self.go_to(row, col);
                }
                let ext = self.rows.item_extent;
                if ext <= 0.0 {
                    return false;
                }
                // The offset the rows were drawn at, clamped to the body,
                // and the rows they can reach — M91, R-core-data-4: the raw
                // `scroll` outlives a grid that grew, and chose a row ten
                // below the pointer after the body gained ten rows.
                let (rows, body) = (&self.rows, self.rows.viewport());
                let offset = fulgurite::num::clamp(rows.scroll, 0.0, rows.max_scroll(body));
                let row = ((cx.local.y - Self::HEADER + offset) / ext) as usize;
                if row >= rows.reachable_rows() {
                    return false;
                }
                // The rows recorded this row on the way up; the column is
                // what only the grid can know.
                let moved = self.col != col || self.rows.current != Some(row);
                self.col = col;
                moved
            }
            Event::Key { key, down: true } => {
                if self.rows.count == 0 || self.column_count == 0 {
                    return false;
                }
                let ctrl = cx.mods.has(fulgurite::event::Mods::CTRL);
                // From nothing, the first cell: an arrow lands on it, and a
                // jump (Ctrl+End, PageDown) goes from it, as in a sheet.
                let fresh = self.rows.current.is_none();
                let (row, col) = (self.rows.current.unwrap_or(0), if fresh { 0 } else { self.col });
                let page = if self.rows.item_extent > 0.0 { ((self.body_h / self.rows.item_extent) as usize).max(1) } else { 1 };
                let last_row = self.rows.count - 1;
                let (row, col) = match key {
                    Key::Up | Key::Down | Key::Left | Key::Right if fresh => (0, 0),
                    Key::Up => (row.saturating_sub(1), col),
                    Key::Down => ((row + 1).min(last_row), col),
                    Key::Left => (row, col.saturating_sub(1)),
                    Key::Right => (row, col + 1),
                    Key::Home if ctrl => (0, col),
                    Key::End if ctrl => (last_row, col),
                    Key::Home => (row, 0),
                    Key::End => (row, self.column_count - 1),
                    Key::PageUp => (row.saturating_sub(page), col),
                    Key::PageDown => ((row + page).min(last_row), col),
                    _ => return false,
                };
                self.go_to(row, col)
            }
            _ => false,
        }
    }

    /// **Enter runs the active row's handler** — M44/T44.10's grid
    /// keyboard, kept by the sheet: the active cell's row is named to the
    /// pass, which runs that row's handler as a click on it would (the
    /// same redirect `Select` uses for its highlighted row).
    fn activation_redirect(&self, i: usize) -> Option<(u32, u64, u32)> {
        let row = self.rows.current.filter(|&r| r < self.rows.count)?;
        Some(((i + Self::ROWS) as u32, row as u64, 0))
    }

    fn node(&self, k: usize) -> &dyn Node {
        if k == 0 {
            self
        } else {
            &self.rows
        }
    }

    fn node_mut(&mut self, k: usize) -> &mut dyn Node {
        if k == 0 {
            self
        } else {
            &mut self.rows
        }
    }

    fn arena_count(&self) -> usize {
        self.rows.arena_count()
    }

    fn arena_mut(&mut self, a: usize) -> Option<fulgurite::arena::ArenaMut<'_>> {
        self.rows.arena_mut(a)
    }

    fulgurite::a11y_items! {
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_role(fulgurite::observe::accesskit::Role::Grid);
        let mut v = fulgurite::observe::alloc::string::String::new();
        for k in 0..self.column_count {
            if !v.is_empty() {
                v.push(',');
            }
            v.push_str(self.columns[k].as_ref());
        }
        node.set_value(v);
        node.set_row_count(self.rows.count);
        node.set_column_count(self.column_count);
    }
    }
}

/// Rows route through the repeater, which is where `EventCtx::row` comes
/// from.
impl<R, D: 'static, const C: usize, H: TextStorage, S> fulgurite::event::Handlers<S> for DataGrid<R, D, C, H>
where
    R: Widget + Default + 'static + fulgurite::event::Handlers<S>,
{
    fn handler(
        &self,
        sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &EventCtx)> {
        if sel.i == 0 {
            return None;
        }
        self.rows
            .handler(fulgurite::event::NodeSel { i: sel.i - Self::ROWS, inner: sel.inner })
    }
}
