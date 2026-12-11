//! `DataGrid` — M27/T27.10, moved out of `data.rs` by M92/T92.44
//! (R-g-widgets-5).
//!
//! The grid's rows are a `fulgurite::repeat::Repeat`, which the core gates
//! on `alloc`, so this module is behind it. `Pagination` and `Tree`, its
//! old neighbours, allocate nothing and are in every tier (`data.rs`,
//! whose note says why the three hold their data differently).

use fulgurite::desc::{Constraints, NodeDesc, NodeState, Point, Size, NO_PARENT};
use fulgurite::display::{Color, Painter};
use fulgurite::event::{Event, EventCtx, Key};
use fulgurite::style::{Fields, Length, Seed, Style};
use fulgurite::text::TextStorage;
use fulgurite::widget::{Node, Widget};
use fulgurite::LayoutCx;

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
    /// What the gutter and `header_w` were measured under — M92/T92.69
    /// (R-g-widgets-1): the row count, whether numbers show, and every
    /// heading with its alignment.
    measured: fulgurite::text::FoldedKey,
    /// The active cell's column; its row is `rows.current`.
    col: usize,
    /// The gutter's width from layout, and the body's height, which the
    /// keyboard scrolls against.
    gutter: f32,
    body_h: f32,
    /// The header's height as `layout` last resolved it (M92/T92.56).
    header: f32,
    /// Its own width from layout: `on_event` has no state array, and the
    /// column under a press is this width's arithmetic.
    width: f32,
    /// A thumb drag in flight: where in the thumb it was grabbed, from
    /// the thumb's top.
    drag: Option<f32>,
    /// What a screen reader announces the grid as — M98/T98.19
    /// (R-m-widgets-other-4, Q8): a grid with no name is announced by its
    /// role alone. Written through [`set_label`](Self::set_label);
    /// zero-sized without the core's `a11y`.
    label: fulgurite::widget::SpokenName,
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
    /// Name the grid for a screen reader (M98/T98.19, Q8). A no-op in a
    /// build without `a11y`, which carries no name.
    pub fn set_label(&mut self, label: &'static str) {
        self.label = fulgurite::widget::SpokenName::new(label);
    }

    /// The name [`set_label`](Self::set_label) wrote; empty when nothing
    /// did, and in a build without the core's `a11y`.
    pub fn label(&self) -> &'static str {
        self.label.get()
    }

    const ROWS: usize = 1;
    /// The header's height on a desktop: the base [`crate::row_extent`]
    /// scales (M92/T92.56); `header` holds what layout resolved.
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
            label: fulgurite::widget::SpokenName::NONE,
            columns: core::array::from_fn(|_| H::default()),
            column_count: 0,
            dropped: 0,
            rows,
            align: [fulgurite::style::Align::Start; C],
            row_numbers: true,
            header_w: [0.0; C],
            measured: fulgurite::text::FoldedKey::new(),
            col: 0,
            gutter: 0.0,
            body_h: 0.0,
            header: Self::HEADER,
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
                // No `PADDING` (M94/T94.12, R-h-close-20, measured by
                // `tests/style_reads.rs`): the header and the rows span the
                // grid's own box and nothing reads an inset, so `W1010`
                // reports a padding rule. Read and declared: the header and
                // the gutter answer as the grid's own hit (its cursor shows,
                // and the dims shade it), it is a Tab stop (the host's
                // ring), and the headings are drawn at its weight.
                Fields::BACKGROUND,
                Fields::BORDER,
                Fields::BACKGROUND_FILL,
                Fields::COLOR,
                Fields::FONT_SIZE,
                Fields::RADIUS,
                Fields::VISIBLE,
                Fields::CURSOR,
                Fields::FOCUS_RING,
                Fields::FONT_WEIGHT,
                Fields::PRESSED_DIM,
                Fields::HOVER_DIM,
                Fields::TRANSITION,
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

// stack series: the `alloc` tier, which `fwq` (the leaf tier) cannot build; its rows are a `Repeat`'s arena, priced as `Repeat`'s.
impl<R: Widget + Default + 'static, D: 'static, const C: usize, H: TextStorage> Widget for DataGrid<R, D, C, H> {
    /// Every spliced child's, so a row template's names reach
    /// `include_lss!` through this widget (M91/T91.42).
    const ARENA_NAMES: fulgurite::widget::ArenaNames =
        fulgurite::widget::ArenaNames::union(&[<fulgurite::repeat::Repeat<R, D> as Widget>::ARENA_NAMES]);
    const NODE_COUNT: usize = 2;
    const DEPTH: usize = 1 + <fulgurite::repeat::Repeat<R, D> as Widget>::DEPTH;
    const STACK: usize = ::fulgurite::desc::WRAPPER_STACK_BYTES + <fulgurite::repeat::Repeat<R, D> as Widget>::STACK;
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

    /// **The arrows move the active cell, so they never leave the sheet**
    /// — M97/T97.4 (R-k-widgets-other-1; M44/T44.1's rule). An arrow at
    /// the sheet's edge (Up on the first row, Left in the first column,
    /// Right in the last) moves nothing and answers unhandled, and without
    /// this the pass then walked it through the grid's group: Up at row 0
    /// moved focus to the control above.
    fn owns_arrows(&self) -> bool {
        true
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
        self.header = crate::row_extent(Self::HEADER, cx, me.font_size);
        // The gutter fits the largest row number, in the header's face.
        let key = fulgurite::text::MeasureKey::new(cx, f32::INFINITY, 0.0, &me);
        let fold = self.columns[..self.column_count]
            .iter()
            .zip(&self.align)
            .fold(fulgurite::text::Fold::new(), |f, (c, a)| f.text(c.as_ref()).word(*a as u64))
            .word(self.rows.count as u64)
            .word(self.row_numbers as u64);
        let stale = self.measured.stale(key, fold.finish());
        self.gutter = if !stale {
            self.gutter
        } else if self.row_numbers {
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
        self.body_h = (s.h - self.header).max(0.0);
        let body = Constraints { min_w: inner, max_w: inner, min_h: 0.0, max_h: self.body_h };
        self.rows.layout(cx, body, style, st, i + Self::ROWS);
        for k in 0..if stale { self.column_count } else { 0 } {
            if self.align[k] == fulgurite::style::Align::End {
                self.header_w[k] = cx.text.measure_weighted(self.columns[k].as_ref(), me.font_size, me.font_weight, f32::INFINITY).w;
            }
        }
        fulgurite::ops::record_painted(st, i, limits, s, &me)
    }

    fn place(&mut self, origin: Point, style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = origin;
        self.rows.place(
            Point { x: origin.x + self.gutter, y: origin.y + self.header },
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
        // Faded with a disabled grid (M97/T97.6, R-k-close-9).
        let tint = |a: u8| fulgurite::ops::shown(s, Color(s.fg.0, s.fg.1, s.fg.2, a));
        let accent = |a: u8| fulgurite::ops::shown(s, Color(s.border_color.0, s.border_color.1, s.border_color.2, a));
        let rule = tint(0x33);
        let each = self.column_width(r[2] - r[0]);
        let (c0, body_top) = (r[0] + self.gutter, r[1] + self.header);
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
                [x, r[1] + self.header / 2.0 - s.font_size * 0.6,
                 x + each, r[1] + self.header],
                self.columns[k].as_ref(),
                s.font_size,
                s.font_weight,
                s.fg,
            );
        }
        out.pop_clip();

        fulgurite::ops::paint_child(&self.rows, st, i + Self::ROWS, out);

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
                    && cx.local.y >= self.header =>
            {
                let Some((at, len)) = self.thumb() else { return false };
                let y = cx.local.y - self.header;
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
                self.scroll_thumb_to(cx.local.y - self.header - grab)
            }
            // A cancel lets go of the thumb as a release does (M96/T96.4,
            // R-j-critic-2's sibling): the drag survived it, and the next
            // press on a cell, which gives the grid the pointer again,
            // scrolled the rows by the thumb's mapping.
            Event::PointerUp { .. } | Event::PointerCancel { .. } if self.drag.is_some() => {
                self.drag = None;
                true
            }
            // **The row from this node's own `local`, not `cx.row`**: the
            // row is the repeater's coordinate and does not survive the
            // climb out of it, so the grid reads its own — the body starts
            // under the header and is scrolled by the rows' offset.
            Event::PointerDown { .. } => {
                let Some(col) = self.column_at(cx.local.x, w) else { return false };
                if cx.local.y < self.header {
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
                let row = ((cx.local.y - self.header + offset) / ext) as usize;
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
                // **The sheet's jumps are its own at either end**
                // (M96/T96.3, R-j-widgets-2): Home in the first column and
                // PageUp on the first row moved nothing and bubbled to an
                // enclosing `ScrollView`, which scrolled the page instead.
                let jump = matches!(key, Key::Home | Key::End | Key::PageUp | Key::PageDown);
                self.go_to(row, col) || jump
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
        st: &[NodeState],
        i: usize,
        id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        use fulgurite::observe::accesskit::{Node as AkNode, NodeId, Rect as AkRect, Role};
        node.set_role(Role::Grid);
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        // **The active cell, which the arrows move** — M96/T96.16
        // (R-j-close-8, R-j-widgets-3's sibling): it was never published,
        // so a reader heard nothing as the keyboard walked the sheet. One
        // selected `GridCell` child at `instance_id(id, row * columns +
        // column, 0)`, with its row and column index and, while its row is
        // on screen, the bounds `paint` outlines; and the grid's active
        // descendant. Unlabelled: its text is the row's, which the rows
        // publish themselves, and a heading's name on it would make a
        // second node answer to the heading's text.
        if let (Some((row, col)), true) = (self.active(), st[i].size.w > 0.0 && st[i].size.h > 0.0) {
            let mut cell = AkNode::new(Role::GridCell);
            cell.set_selected(true);
            cell.set_row_index(row);
            cell.set_column_index(col);
            let r = fulgurite::ops::rect_of(&st[i]);
            let b = fulgurite::ops::rect_of(&st[i + Self::ROWS]);
            let each = self.column_width(r[2] - r[0]);
            let x = r[0] + self.gutter + each * col as f32;
            let y = b[1] + row as f32 * self.rows.item_extent - self.rows.scroll;
            if y + self.rows.item_extent > b[1] && y < b[3] {
                cell.set_bounds(AkRect { x0: x as f64, y0: y as f64, x1: (x + each) as f64, y1: (y + self.rows.item_extent) as f64 });
            }
            let cid = NodeId(fulgurite::observe::instance_id(id, (row * self.column_count.max(1) + col) as u64, 0));
            extra.push((cid, cell));
            node.push_child(cid);
            node.set_active_descendant(cid);
        }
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
