//! M27/T27.9 — the choice group: `OptionList`, `PickList`, `Combobox`,
//! `Menu`.
//!
//! # Why these do not use `Repeat`
//!
//! `Select` — the core's dropdown, which the showcase's own picker is —
//! puts its rows in a `Repeat`, and its rows are bound by a plain `fn`
//! the *application* supplies. That is right for a dropdown over
//! someone else's data, and it is exactly what stops a widget owning its
//! own option list: `Repeat::bind` is a `fn` pointer and cannot capture
//! the widget that holds the options. (Since M92/T92.90 it is lent the
//! application's state, which is still not the widget.)
//!
//! So a `PickList` that owns its options draws them itself, the way
//! [`crate::Strip`] draws its items: one node, a fixed array, rows
//! hit-tested by arithmetic. The array's length is the application's
//! (`PickList<6>`), its entries are any `TextStorage` (`PickList<32,
//! String>` for options read at run time), and options beyond it are
//! counted, not lost in silence (M92/T92.92). That also keeps a four-option picker at
//! four nodes instead of an arena, and sidesteps the per-row addressing
//! debt (`docs/plan-select.md` T24.4) rather than inheriting it.
//!
//! **`Select` stays the primitive** — a dropdown over data the
//! application binds. These are the ones that own what they show.

use fulgurite::desc::{Constraints, NodeDesc, NodeState, Point, Size, NO_PARENT};
use fulgurite::display::{Color, Painter};
use fulgurite::event::{Event, EventCtx, Key};
use crate::popup::{Anchor, Popup};
use fulgurite::style::{Fields, Length, Seed, Style};
use fulgurite::text::TextStorage;
use fulgurite::widget::{Node, Widget};
use fulgurite::{Edges, LayoutCx};

/// A row's height.
const ROW_H: f32 = 30.0;

// ---- OptionList ------------------------------------------------------

/// The rows of a chooser: one node that draws and hits all of them.
///
/// Its whole interface to the widget above it is `take_picked` — a take
/// rather than a read, so one press cannot be served twice. `Veil` and
/// `PullToRefresh` hand their events over the same way, and for the same
/// reason.
///
/// # Capacity and storage — M92/T92.92
///
/// **`N` is how many options it holds**, a const parameter with no
/// default: the application's number, under T92.36's rule, where a
/// module constant of sixteen stood. Options beyond `N` are **cut and
/// counted**: [`dropped`](Self::dropped) answers how many, and `ui.lint`
/// reports it as `W1013`. A picker is a view of someone else's list, so
/// drawing the first `N` beats refusing to draw; cutting them with
/// nothing said was the defect.
///
/// **`S` is the options' storage**, `&'static str` unless named — the
/// `TextStorage` a `Label` takes. With `String`, the options are data:
/// names read from a directory, a query's results.
pub struct OptionList<const N: usize, S: TextStorage = &'static str> {
    options: [S; N],
    count: usize,
    /// Options handed over that did not fit in `N`.
    dropped: u32,
    /// Which rows pass the current filter. All of them when there is
    /// none.
    shown: [bool; N],
    shown_count: usize,
    /// The row the pointer is over, for the hover affordance.
    hot: Option<usize>,
    picked: Option<usize>,
    /// Laid-out height, so `on_event` can turn `local.y` into a row.
    height: f32,
    /// The keyboard's row, by option index — M57/B20. Drawn as a hovered
    /// row is, and chosen by Enter; the list had no keyboard at all.
    highlight: Option<usize>,
    /// The chosen option, marked when the list opens again — M57/B20.
    current: Option<usize>,
    /// How far the rows are scrolled — M57/A18. A list taller than the
    /// window is given the window (`Popup` caps it), and scrolls by wheel
    /// inside it rather than running off the bottom of the screen.
    scroll: f32,
    /// The rows' full height, padding included, for the scroll clamp.
    content_h: f32,
    /// A row's extent as `layout` last resolved it ([`crate::row_extent`]
    /// of [`ROW_H`]), so the hit test agrees with the paint (M92/T92.56).
    row_h: f32,
    /// The resolved top padding, kept from `layout`: `paint` offsets the
    /// rows by it, so `on_event` has to turn a y into a row by it too. A
    /// literal 6 px stood here until M91 (R-widgets-other-2), and with
    /// `padding-top: 12px` a release near a row's foot chose the next.
    pad_top: f32,
    /// A [`set_highlight`](Self::set_highlight) whose reveal waits for a
    /// layout — M95/T95.9 (R-i-widgets-4). A list opened by focus is
    /// handed its row before it has been laid out open, when there is no
    /// box to scroll inside; `layout` reveals it once the box is known.
    reveal_owed: bool,
    /// What a screen reader announces the list as (M94/T94.20,
    /// R-h-close-34): a `Menu`'s list takes focus, so it is the node a
    /// reader lands on. Written by the chooser's `set_label`; zero-sized
    /// without the core's `a11y`.
    name: fulgurite::widget::SpokenName,
    /// What a screen reader announces the list box as — M98/T98.19
    /// (R-m-widgets-other-4, Q8): a list box with no name is announced by its
    /// role alone. Written through [`set_label`](Self::set_label);
    /// zero-sized without the core's `a11y`.
    label: fulgurite::widget::SpokenName,
}

impl<const N: usize, S: TextStorage> Default for OptionList<N, S> {
    fn default() -> Self {
        OptionList {
            label: fulgurite::widget::SpokenName::NONE,
            options: core::array::from_fn(|_| S::default()),
            count: 0,
            dropped: 0,
            shown: [true; N],
            shown_count: 0,
            hot: None,
            picked: None,
            height: 0.0,
            highlight: None,
            current: None,
            scroll: 0.0,
            content_h: 0.0,
            pad_top: 0.0,
            row_h: ROW_H,
            reveal_owed: false,
            name: fulgurite::widget::SpokenName::NONE,
        }
    }
}

impl<const N: usize, S: TextStorage> OptionList<N, S> {
    /// Name the list box for a screen reader (M98/T98.19, Q8). A no-op in a
    /// build without `a11y`, which carries no name.
    pub fn set_label(&mut self, label: impl Into<fulgurite::widget::SpokenName>) {
        self.label = label.into();
    }

    /// The name [`set_label`](Self::set_label) wrote; empty when nothing
    /// did, and in a build without the core's `a11y`.
    pub fn label(&self) -> &str {
        self.label.get()
    }

    pub fn new<I>(options: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<S>,
    {
        let mut l = OptionList::default();
        l.set_options(options);
        l
    }

    /// Replace the options: the first `N` are kept and the rest counted
    /// ([`dropped`](Self::dropped)). Every row is shown again, and the
    /// row marks that named an option by index — the hover, the
    /// keyboard's row, the chosen one, a pending pick — are cleared,
    /// since the indices now name other options.
    pub fn set_options<I>(&mut self, options: I)
    where
        I: IntoIterator,
        I::Item: Into<S>,
    {
        (self.count, self.dropped) = crate::fill_capped(&mut self.options, options);
        self.shown = [true; N];
        self.shown_count = self.count;
        (self.hot, self.highlight, self.current, self.picked) = (None, None, None, None);
    }

    pub fn count(&self) -> usize {
        self.count
    }

    /// How many options the last [`new`](Self::new) or
    /// [`set_options`](Self::set_options) was handed beyond the `N` this
    /// list holds. Lint `W1013` reports it when it is not zero.
    pub fn dropped(&self) -> u32 {
        self.dropped
    }

    /// Option `i`'s text, or `""` past the end.
    pub fn option(&self, i: usize) -> &str {
        self.options[..self.count].get(i).map_or("", |s| s.as_ref())
    }

    /// Keep only the options containing `needle`, case-insensitively.
    ///
    /// Returns whether the visible set changed, so a caller can skip a
    /// relayout. An **empty needle shows everything** — a filter that
    /// hid every row when the field was cleared would make a combobox
    /// unusable the moment someone deleted their query.
    pub fn filter(&mut self, needle: &str) -> bool {
        let before = self.shown_count;
        let n = needle.trim();
        self.shown_count = 0;
        for i in 0..self.count {
            let keep = n.is_empty() || contains_fold(self.options[i].as_ref(), n);
            self.shown[i] = keep;
            if keep {
                self.shown_count += 1;
            }
        }
        // A keyboard row the filter hid is no longer a row to choose.
        if self.highlight.is_some_and(|h| !self.shown[h]) {
            self.highlight = None;
        }
        self.shown_count != before
    }

    /// How many rows are currently visible.
    pub fn shown(&self) -> usize {
        self.shown_count
    }

    /// The option index at visible position `k`.
    pub fn nth_shown(&self, k: usize) -> Option<usize> {
        let mut seen = 0;
        for i in 0..self.count {
            if self.shown[i] {
                if seen == k {
                    return Some(i);
                }
                seen += 1;
            }
        }
        None
    }

    /// Take the pending choice, if there is one.
    pub fn take_picked(&mut self) -> Option<usize> {
        self.picked.take()
    }

    /// The keyboard's row (M57/B20).
    pub fn highlight(&self) -> Option<usize> {
        self.highlight
    }

    /// The row the pointer lights, if any — published so a test can
    /// assert the highlight rather than the pixels under it, as
    /// `Tree::hot` is.
    pub fn hot(&self) -> Option<usize> {
        self.hot
    }

    /// Put the keyboard's row on option `i`, if it is shown, and scroll
    /// to it — now, and again at the next layout, whose box may differ
    /// from the last one's (a list opening has none yet; M95/T95.9).
    pub fn set_highlight(&mut self, i: Option<usize>) {
        self.highlight = i.filter(|&k| k < self.count && self.shown[k]);
        self.reveal();
        self.reveal_owed = self.highlight.is_some();
    }

    /// Move the keyboard's row by `d` among the shown options, stopping at
    /// the ends; from nothing, down starts at the first and up at the last.
    pub fn move_highlight(&mut self, d: i32) -> bool {
        let Some(next) = crate::step_rows(self.count, self.highlight, d, |k| self.shown[k]) else {
            return false;
        };
        let was = self.highlight;
        self.highlight = Some(next);
        self.reveal();
        was != self.highlight
    }

    /// Scroll the keyboard's row into view — M91 (R-widgets-other-5).
    /// The highlight moved and the scroll did not, so Down walked it off
    /// the bottom of a list taller than its box and Enter chose a row
    /// nobody could see. From the last layout's box; a list never laid
    /// out has nothing to scroll.
    fn reveal(&mut self) {
        let Some(h) = self.highlight else { return };
        if self.height <= 0.0 {
            return;
        }
        let Some(k) = (0..self.shown_count).find(|&k| self.nth_shown(k) == Some(h)) else { return };
        // The padding the rows sit inside: what `content_h` holds beyond
        // the rows themselves.
        let rows_h = self.shown_count as f32 * self.row_h;
        let pad_bottom = (self.content_h - rows_h - self.pad_top).max(0.0);
        let (top, bottom) = (self.pad_top + k as f32 * self.row_h, self.pad_top + (k + 1) as f32 * self.row_h);
        // Clear of the padding at either end, as a scroll of zero is.
        let lo = bottom + pad_bottom - self.height;
        let hi = top - self.pad_top;
        let max = (self.content_h - self.height).max(0.0);
        self.scroll = self.scroll.max(lo).min(hi).clamp(0.0, max);
    }

    /// Choose the keyboard's row, as a press on it would.
    pub fn pick_highlight(&mut self) -> bool {
        match self.highlight {
            Some(k) => {
                self.picked = Some(k);
                true
            }
            None => false,
        }
    }

    /// Mark option `i` as the chosen one.
    pub fn set_current(&mut self, i: Option<usize>) {
        self.current = i;
    }

    /// The first shown option whose text starts with `ch`, after `from`,
    /// wrapping — type-ahead (M57/B20), under the filter's fold
    /// (`same_fold`).
    pub fn find_prefix(&self, ch: char, from: Option<usize>) -> Option<usize> {
        let n = self.count;
        let start = from.map_or(0, |f| f + 1);
        (0..n).map(|k| (start + k) % n).find(|&k| {
            self.shown[k] && self.options[k].as_ref().chars().next().is_some_and(|c| same_fold(c, ch))
        })
    }

    /// One key's step through the visible rows — M44/T44.10's entry
    /// point, on M57's keyboard highlight (the two programs built the same
    /// thing; the merge kept one row cursor). Up and Down move the
    /// highlight, Home and End go to the first and last shown row, and
    /// Enter or Space choose it, exactly as releasing over it does.
    /// Returns whether it did anything (Home and End count at an end too,
    /// M96/T96.3), so a key it has no use for still bubbles.
    pub fn key(&mut self, key: Key) -> bool {
        match key {
            Key::Enter | Key::Space => self.pick_highlight(),
            Key::Down => self.move_highlight(1),
            Key::Up => self.move_highlight(-1),
            Key::Home | Key::End => {
                let at = if key == Key::Home { 0 } else { self.shown_count.saturating_sub(1) };
                // **Consumed at the end too** (M96/T96.3, R-j-widgets-2):
                // Home on the first row bubbled to an enclosing
                // `ScrollView`; a list with no row shown still declines.
                match self.nth_shown(at) {
                    Some(i) if self.highlight != Some(i) => {
                        self.highlight = Some(i);
                        self.reveal();
                        true
                    }
                    Some(_) => true,
                    None => false,
                }
            }
            _ => false,
        }
    }

    fn row_at(&self, y: f32) -> Option<usize> {
        if self.shown_count == 0 || self.height <= 0.0 {
            return None;
        }
        // In the scrolled list's coordinates (M57/A18).
        let y = y + self.scroll;
        if y < 0.0 {
            return None;
        }
        // **Past the last row is no row** (R-h-widgets-5). Clamped to the
        // last one shown, a release in the bottom padding, or in the empty
        // part of a box taller than its rows, chose the last option;
        // `Tree::row_at` and `CommandList::row_at` refuse it.
        let k = (y / self.row_h) as usize;
        if k >= self.shown_count {
            return None;
        }
        self.nth_shown(k)
    }
}

/// **The one case fold every search here uses** — M98/T98.36
/// (R-m-widgets-other-3, Q13): two characters are the same when they are
/// equal or their `to_lowercase` sequences are. A character whose
/// lowercase is several (`İ`, U+0130) matches only a character with the
/// same sequence, never the plain `i` it begins with.
///
/// It replaced an ASCII-only fold that `contains_fold` recorded as "a
/// limit rather than an oversight", tied to `docs/plan-embedded.md`'s
/// tiering; but type-ahead (`find_prefix`) already called
/// `char::to_lowercase`, so the case tables were linked wherever a chooser
/// is, and no firmware links a chooser. The filter missed `"öl"` in
/// `"Ölberg"` that type-ahead found (`tests/choose.rs`).
pub(crate) fn same_fold(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

/// `needle` in `hay`, character by character under `same_fold`. No
/// length guard: folded lengths are not byte lengths (`"ẞ"` is three
/// bytes and matches `"ß"`'s two).
fn contains_fold(hay: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    hay.char_indices().any(|(i, _)| {
        let mut h = hay[i..].chars();
        needle.chars().all(|n| h.next().is_some_and(|c| same_fold(c, n)))
    })
}

impl<const N: usize, S: TextStorage> Widget for OptionList<N, S> {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, 0)];
    const KIND: &'static str = "optionlist";
    const SEEDS: &'static [Seed] =
        &[Seed::new(<Self as Widget>::KIND, <Self as Widget>::type_defaults, Fields::of(&[
                Fields::WIDTH,
                Fields::HEIGHT,
                Fields::PADDING,
                Fields::BACKGROUND,
                Fields::BORDER,
                Fields::BACKGROUND_FILL,
                Fields::COLOR,
                Fields::FONT_SIZE,
                Fields::RADIUS,
                Fields::SHADOW,
                Fields::VISIBLE,
                // Measured (M94/T94.12, R-h-close-7, `tests/style_reads.rs`):
                // a row is the list's own hit, so the host shows its
                // cursor; the rows are drawn at its weight; and
                // `record_painted` shades its background by the dims.
                Fields::CURSOR,
                Fields::FONT_WEIGHT,
                Fields::PRESSED_DIM,
                Fields::HOVER_DIM,
                Fields::TRANSITION,
            ]),).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Text).background(fulgurite::style::Role::Raised))];

    fn type_defaults() -> Style {
        Style {
            width: Length::Fixed(220.0),
            height: Length::Shrink,
            padding: Edges { left: 12.0, right: 12.0, top: 6.0, bottom: 6.0 },
            background: Color(0xff, 0xff, 0xff, 0xff),
            color: Color(0x30, 0x3a, 0x4c, 0xff),
            font_size: 14.0,
            radius: 10.0,
            shadow: 12.0,
            ..Style::default()
        }
    }
}

impl<const N: usize, S: TextStorage> Node for OptionList<N, S> {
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
        self.row_h = crate::row_extent(ROW_H, cx, me.font_size);
        // One row for "No matches" when a filter hid every option (B22).
        let rows = if self.shown_count == 0 && self.count > 0 { 1 } else { self.shown_count };
        let content = Size {
            w: limits.max_w,
            h: rows as f32 * self.row_h + me.padding.vertical(),
        };
        let s = fulgurite::ops::resolve_self(limits, &me, content);
        self.height = s.h;
        self.content_h = content.h;
        self.pad_top = me.padding.top;
        self.scroll = self.scroll.clamp(0.0, (self.content_h - self.height).max(0.0));
        if core::mem::take(&mut self.reveal_owed) {
            self.reveal();
        }
        fulgurite::ops::record_painted(st, i, limits, s, &me)
    }

    fulgurite::observe_items! {
    /// `layout` with the scroll kept — M91 (R-widgets-other-1),
    /// `Repeat`'s shape (T27.10). `layout` clamps `scroll` against the
    /// box it is handed, and the audit probes at 1e6 px, where every row
    /// fits: the clamp pinned the scroll to zero after every agent frame,
    /// so in an agent build a long list never scrolled past one notch.
    /// The audit's re-layout under the real limits (M57/A3) restores the
    /// box, but not a scroll the probe already clamped, so the clamp is
    /// what this keeps; `height` and `content_h` go with it, since the
    /// wheel's clamp reads them.
    fn probe(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let kept = (self.scroll, self.height, self.content_h, self.reveal_owed);
        let size = self.layout(cx, limits, style, st, i);
        (self.scroll, self.height, self.content_h, self.reveal_owed) = kept;
        size
    }
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = fulgurite::ops::rect_of(s);
        if r[2] <= r[0] || r[3] <= r[1] {
            return;
        }
        fulgurite::ops::shadow(st, i, out);
        fulgurite::ops::fill(st, i, out);
        out.rounded_rect(r, s.bg, s.radius);
        fulgurite::ops::border(st, i, out);
        let p = s.pad;
        // Clipped to the panel, so a scrolled row does not paint past it.
        out.push_clip(r);
        let mut k = 0usize;
        for idx in 0..self.count {
            if !self.shown[idx] {
                continue;
            }
            let y = r[1] + p.1 + self.row_h * k as f32 - self.scroll;
            if y + self.row_h < r[1] || y > r[3] {
                k += 1;
                continue;
            }
            let lit = Some(idx) == self.hot || Some(idx) == self.highlight;
            if lit {
                out.rounded_rect([r[0] + 4.0, y, r[2] - 4.0, y + self.row_h], s.fg, 6.0);
            } else if Some(idx) == self.current {
                // The chosen option, when the list opens again (M57/B20).
                out.rounded_rect(
                    [r[0] + 4.0, y, r[2] - 4.0, y + self.row_h],
                    fulgurite::display::Color(s.fg.0, s.fg.1, s.fg.2, 0x1f),
                    6.0,
                );
            }
            let col = if lit { s.bg } else { s.fg };
            if Some(idx) == self.current {
                // A tick at the row's right, in the text's colour.
                let (tx, ty) = (r[2] - p.2 - 12.0, y + self.row_h / 2.0);
                out.line(fulgurite::desc::Point { x: tx, y: ty }, fulgurite::desc::Point { x: tx + 3.5, y: ty + 3.5 }, 2.0, col);
                out.line(fulgurite::desc::Point { x: tx + 3.5, y: ty + 3.5 }, fulgurite::desc::Point { x: tx + 10.0, y: ty - 4.0 }, 2.0, col);
            }
            out.text_weighted(
                [r[0] + p.0, y + self.row_h / 2.0 - s.font_size * 0.6, r[2] - p.2, y + self.row_h],
                self.options[idx].as_ref(),
                s.font_size,
                s.font_weight,
                col,
            );
            k += 1;
        }
        // **Nothing matched** (M57/B22): the panel was an empty 12 px
        // sliver with a shadow; it says so instead.
        if self.shown_count == 0 && self.count > 0 {
            let y = r[1] + p.1;
            out.text_weighted(
                [r[0] + p.0, y + self.row_h / 2.0 - s.font_size * 0.6, r[2] - p.2, y + self.row_h],
                "No matches",
                s.font_size,
                s.font_weight,
                fulgurite::display::Color(s.fg.0, s.fg.1, s.fg.2, 0xa0),
            );
        }
        out.pop_clip();
    }

    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        match ev {
            // A wheel scrolls a list that does not fit (M57/A18); one that
            // does declines it, so it reaches whatever is behind.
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
                    self.hot = self.row_at(cx.local.y - self.pad_top);
                }
                true
            }
            // `Hover`, not `PointerMove` — see `Event::Hover`. A move
            // reaches a widget only under capture, so this arm never ran
            // and an option list never highlighted the row under the
            // pointer (M27/T27.11, finding 3).
            // The pointer left: no row is hot (M57/B50).
            Event::Leave => self.hot.take().is_some(),
            Event::Hover { .. } => {
                let was = self.hot;
                self.hot = self.row_at(cx.local.y - self.pad_top);
                was != self.hot
            }
            // **On the *up*, not the down.** A press-and-drag that
            // leaves the list must not choose — every menu in every
            // toolkit commits on release, and choosing on the press also
            // closes the list under the finger that is still down.
            // pointer-cancel: the release chooses and the press holds
            // nothing, so a cancel (which never reaches here as a release)
            // has nothing to undo (M96/T96.4).
            Event::PointerUp { .. } => match self.row_at(cx.local.y - self.pad_top) {
                Some(idx) => {
                    self.picked = Some(idx);
                    true
                }
                None => false,
            },
            // Focused itself — a `Menu`'s list is (M44/T44.10).
            Event::Key { key, down: true } => self.key(*key),
            _ => false,
        }
    }

    /// Arrows move the highlighted row (M44/T44.1, T44.10). The list is
    /// focusable only in a `Menu`, which has no trigger to hold focus.
    fn owns_arrows(&self) -> bool {
        true
    }

    fulgurite::leaf_common!(OptionList<N, S>, 0);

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
        st: &[NodeState],
        i: usize,
        id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_role(fulgurite::observe::accesskit::Role::ListBox);
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        node.set_size_of_set(self.shown_count);
        if !self.name.get().is_empty() {
            node.set_label(self.name.get());
        }
        // The visible options, so a drive can assert a filter worked
        // without reading pixels.
        let mut v = fulgurite::observe::alloc::string::String::new();
        for i in 0..self.count {
            if self.shown[i] {
                if !v.is_empty() {
                    v.push(',');
                }
                v.push_str(self.options[i].as_ref());
            }
        }
        node.set_value(v);
        // **Each shown row is a `ListBoxOption`, and the keyboard's row is
        // the selected one and the list's active descendant** — M100/T100.3
        // (`docs/plan-review-fixes-fc924cb5.md`, R-o-widgets-other-1). Down
        // moved the highlight paint draws and published nothing, so a
        // reader heard nothing while a sighted user saw the row move.
        // `Tree`'s shape: a child per row at `instance_id(id, row, 0)`,
        // bounds where `paint` draws it. None on a list with no area.
        let s = &st[i];
        if s.size.w <= 0.0 || s.size.h <= 0.0 {
            return;
        }
        use fulgurite::observe::accesskit::{Node as AkNode, NodeId, Rect as AkRect, Role};
        let r = fulgurite::ops::rect_of(s);
        let mut k = 0usize;
        for idx in 0..self.count {
            if !self.shown[idx] {
                continue;
            }
            let y = r[1] + s.pad.1 + self.row_h * k as f32 - self.scroll;
            k += 1;
            let mut c = AkNode::new(Role::ListBoxOption);
            c.set_label(self.options[idx].as_ref());
            c.set_bounds(AkRect { x0: r[0] as f64, y0: y as f64, x1: r[2] as f64, y1: (y + self.row_h) as f64 });
            c.set_selected(Some(idx) == self.highlight);
            let cid = NodeId(fulgurite::observe::instance_id(id, idx as u64, 0));
            if Some(idx) == self.highlight {
                node.set_active_descendant(cid);
            }
            extra.push((cid, c));
            node.push_child(cid);
        }
    }
    }
}

impl<const N: usize, T: TextStorage, S> fulgurite::event::Handlers<S> for OptionList<N, T> {
    fn handler(
        &self,
        _sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &EventCtx)> {
        None
    }
}

// ---- the three choosers ----------------------------------------------

/// A `PickList`: a button showing the selection, and a list under it.
pub const PICKLIST: u8 = 0;
/// A `Combobox`: the same, with the trigger editable and filtering.
pub const COMBOBOX: u8 = 1;
/// A `Menu`: a list with no trigger, opened by the application.
pub const MENU: u8 = 2;

/// Upper bound on a chooser's node count.
pub const MAX_CHOOSER_NODES: usize = 8;

/// Part ids. Same caveat as every other composite in this crate: two in
/// one tree collide, and `W1011` says so.
pub const PART_TRIGGER: &str = "chooser-trigger";
pub const PART_POPUP: &str = "chooser-popup";
pub const PART_LIST: &str = "chooser-list";

/// One of `PickList`, `Combobox` or `Menu`.
///
/// They differ in exactly two things — whether there is a trigger, and
/// whether typing in it filters — so they are one type with a `const`
/// parameter, as `Strip` and `Veil` are.
/// **No `S` parameter.** A chooser carries no `on_click`: its rows are
/// its own, and what a choice *means* reaches the application through
/// `selected()` in `after_update`, the same handoff `PullToRefresh` and
/// `Veil` make. `Select` is generic because its rows are `Button<S, _>`
/// the application binds; these are not.
///
/// **`N` and `S` are the list's** — how many options it holds, and what
/// holds their text ([`OptionList`], M92/T92.92). `PickList<6>` is six
/// `&'static str`; `Combobox<64, String>` takes options at run time,
/// through `set_options`. Neither has a default capacity.
pub struct Chooser<const KIND: u8, const N: usize, S: TextStorage = &'static str> {
    /// The closed control. A `Menu` has one too, laid out at zero size:
    /// a type per shape would be three tables to keep in step.
    pub trigger: crate::input::TextInput<alloc::string::String>,
    pub list: Popup<OptionList<N, S>>,
    selected: Option<usize>,
    /// Whether the trigger holds a **typed query** rather than the
    /// committed selection.
    ///
    /// **A combobox must not filter on its own selection.** Choosing
    /// "Apple" puts "Apple" in the trigger; filtering on that leaves one
    /// row, so re-opening the list shows only what is already chosen and
    /// the other options are unreachable. Found by `just widget-drive`,
    /// which opened a combobox and counted one row where six were
    /// seeded — and the headless test could not see it, because it set
    /// the trigger's text directly and so was always in the "typed"
    /// state.
    typed: bool,
    /// The trigger's rect, kept from `place` — `on_event` gets neither
    /// style nor state array. `Select::trigger_rect` says why.
    trigger_rect: (Point, Size),
    /// What a screen reader announces this control as — M54/T54.3
    /// (R15-F3). Empty by default, and an empty one is not published: a
    /// control with no visible text of its own needs its application to
    /// say what it is for. A field rather than a relation to a sibling
    /// `Label`, so it works inside a `Repeat` row.
    ///
    /// **Only with `a11y`**: a build nobody can read aloud — the firmware
    /// — does not carry it (its `Ui` is a const-asserted size). Write it
    /// through `set_label`, which every build has.
    label: fulgurite::widget::SpokenName,
    /// A menu's chosen command, until the application takes it — M57/B23.
    chosen: Option<usize>,
    /// The trigger's press count and its text's hash as the last layout
    /// saw them, so a press and a query changing are **edges**. See the
    /// layout arm that reads them.
    seen_presses: u32,
    last_text: u64,
}

/// A picker over its own options.
pub type PickList<const N: usize, S = &'static str> = Chooser<PICKLIST, N, S>;
/// A picker whose trigger filters as you type.
pub type Combobox<const N: usize, S = &'static str> = Chooser<COMBOBOX, N, S>;
/// A command list, opened by the application.
pub type Menu<const N: usize, S = &'static str> = Chooser<MENU, N, S>;

impl<const KIND: u8, const N: usize, S: TextStorage> Default for Chooser<KIND, N, S> {
    fn default() -> Self {
        let mut list = Popup::<OptionList<N, S>>::default();
        list.anchor = Anchor::Below;
        Chooser::<KIND, N, S> {
            trigger: { let mut t = crate::input::TextInput::default(); t.read_only = KIND == PICKLIST; t },
            list,
            selected: None,
            typed: false,
            trigger_rect: (Point { x: 0.0, y: 0.0 }, Size::default()),
            label: fulgurite::widget::SpokenName::NONE,
            chosen: None,
            seen_presses: 0,
            last_text: 0,
        }
    }
}

impl<const KIND: u8, const N: usize, S: TextStorage> Chooser<KIND, N, S> {
    const TRIGGER: usize = 1;
    const POPUP: usize = 2;

    pub fn new<I>(options: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<S>,
    {
        let mut c = Chooser::<KIND, N, S>::default();
        // A pick list shows its choice; it does not take typing (M57/B20).
        c.trigger.read_only = KIND == PICKLIST;
        c.set_options(options);
        c
    }

    /// Replace the options — the road for options that are data
    /// (M92/T92.92): an application with `String` storage calls this from
    /// `after_update` when its list changed. The first `N` are kept and
    /// the rest counted ([`dropped`](Self::dropped), lint `W1013`).
    ///
    /// **The selection is kept by position, not by text**: a selection
    /// past the new end moves to the first option, and a pick list or a
    /// combobox with options always has one chosen, as a new one does.
    /// A typed query is dropped with the list it was filtering.
    pub fn set_options<I>(&mut self, options: I)
    where
        I: IntoIterator,
        I::Item: Into<S>,
    {
        self.list.content.set_options(options);
        self.chosen = None;
        let count = self.list.content.count();
        if KIND == MENU {
            return;
        }
        match self.selected {
            _ if count == 0 => {
                self.selected = None;
                self.typed = false;
                self.trigger.set_str("");
            }
            Some(k) if k < count => {
                self.select(k);
            }
            _ => {
                self.select(0);
            }
        }
    }

    /// How many options the last [`new`](Self::new) or
    /// [`set_options`](Self::set_options) was handed beyond `N`.
    pub fn dropped(&self) -> u32 {
        self.list.content.dropped()
    }

    /// Whether the list is showing.
    pub fn is_open(&self) -> bool {
        self.list.open
    }

    pub fn open(&mut self) -> bool {
        let was = self.list.open;
        self.list.open = true;
        !was
    }

    pub fn close(&mut self) -> bool {
        let was = self.list.open;
        self.list.open = false;
        was
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Choose option `i`, and put its text in the trigger.
    pub fn select(&mut self, i: usize) -> bool {
        if i >= self.list.content.count() {
            return false;
        }
        let moved = self.selected != Some(i);
        self.selected = Some(i);
        self.trigger.set_str(self.list.content.option(i));
        // A committed choice is not a query: the trigger now shows the
        // selection, and the list must go back to showing everything.
        self.typed = false;
        self.list.content.filter("");
        moved
    }

    /// **A menu's command, taken once** — M57/B23. A menu runs a command;
    /// it does not hold a value. It stored the choice as a selection, so
    /// "Copy" became the menu's value and no action ran
    /// (`docs/widget-audit.md`, Menu). The application takes the command
    /// here and does it; `selected` stays `None` for a menu.
    pub fn take_chosen(&mut self) -> Option<usize> {
        self.chosen.take()
    }

    /// What the trigger currently reads. `as_str`, as every widget that
    /// holds text names it (M92/T92.99; it was `text`).
    pub fn as_str(&self) -> &str {
        self.trigger.as_str()
    }

    /// Whether the trigger holds a typed query rather than the
    /// selection.
    pub fn is_query(&self) -> bool {
        self.typed
    }
}

/// A chooser's tables. **Not generic over the capacity or the storage**:
/// neither reaches a table (the list is one node whatever it holds), so
/// every `Chooser<KIND, N, S>` publishes the one table its kind has, read
/// off the empty instantiation, instead of a copy per `N`.
pub struct ChooserTable<const KIND: u8>;

/// The instantiation the tables are read off.
type List0 = OptionList<0, &'static str>;

/// The tables as this wrapper builds them, padded; [`fulgurite::widget::Fitted`]
/// is what it publishes (M92/T92.91).
impl<const KIND: u8> fulgurite::widget::Padded for ChooserTable<KIND> {
    const NODES: &'static [NodeDesc] = Self::ARRAY.split_at(Self::N).0;
    const SEEDS: &'static [Seed] = Self::SEED_ARRAY.split_at(Self::N).0;
}

impl<const KIND: u8> ChooserTable<KIND> {
    const N: usize = 1 + 1 + <Popup<List0> as Widget>::NODE_COUNT;

    const ARRAY: [NodeDesc; MAX_CHOOSER_NODES] = {
        assert!(Self::N <= MAX_CHOOSER_NODES, "Chooser exceeds MAX_CHOOSER_NODES");
        let mut t = [NodeDesc::EMPTY; MAX_CHOOSER_NODES];
        t[0] = NodeDesc::new(1, NO_PARENT, 0, 2, NodeDesc::CONTAINER);
        t[1] = NodeDesc::new(0, 0, 2, 0, NodeDesc::FOCUSABLE).with_id(PART_TRIGGER);
        fulgurite::widget::splice_child(
            &mut t,
            2,
            <Popup<List0> as Widget>::SUB_TABLE,
            0,
        );
        t[2] = t[2].with_id(PART_POPUP);
        t[3] = t[3].with_id(PART_LIST);
        // A menu's list takes focus (M57/B23): it has no trigger, so an open
        // menu is where the keyboard must be for its rows to be chosen —
        // focus moves into it when it opens (A12). Not for a pick list or
        // a combobox, whose field keeps focus while their list is open.
        if KIND == MENU {
            t[3].flags |= NodeDesc::FOCUSABLE;
        } else {
            // And a press on that list leaves the field focused, so a
            // combobox's query survives until the release chooses from
            // it — see `NodeDesc::KEEPS_FOCUS`.
            t[3].flags |= NodeDesc::KEEPS_FOCUS;
        }
        t
    };
    pub const SLICE: &'static [NodeDesc] = fulgurite::widget::Fitted::<Self>::NODES;

    const SEED_ARRAY: [Seed; MAX_CHOOSER_NODES] = {
        let mut s = [Seed::WIDGET; MAX_CHOOSER_NODES];
        s[0] = Seed::new(
            <Chooser<KIND, 0, &'static str> as Widget>::KIND,
            <Chooser<KIND, 0, &'static str> as Widget>::type_defaults, Fields::of(&[Fields::WIDTH, Fields::HEIGHT, Fields::VISIBLE]));
        s[1] = <crate::input::TextInput<alloc::string::String> as Widget>::SEEDS[0];
        fulgurite::widget::splice_seeds(&mut s, 2, <Popup<List0> as Widget>::SEEDS);
        s
    };
    pub const SEED_SLICE: &'static [Seed] = fulgurite::widget::Fitted::<Self>::SEEDS;
}

// stack series: the `alloc` tier, which `fwq` (the leaf tier) cannot build; and what it holds is a fixed `Popup<List0>`, so no nest of it exists.
impl<const KIND: u8, const N: usize, S: TextStorage> Widget for Chooser<KIND, N, S> {
    /// Every spliced child's, so a row template's names reach
    /// `include_lss!` through this widget (M91/T91.42).
    const ARENA_NAMES: fulgurite::widget::ArenaNames =
        fulgurite::widget::ArenaNames::union(&[<Popup<List0> as Widget>::ARENA_NAMES]);
    const NODE_COUNT: usize = ChooserTable::<KIND>::N;
    const DEPTH: usize = 1 + <Popup<List0> as Widget>::DEPTH;
    const STACK: usize = ::fulgurite::desc::WRAPPER_STACK_BYTES + <Popup<List0> as Widget>::STACK;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] = ChooserTable::<KIND>::SLICE;
    const KIND: &'static str = match KIND {
        PICKLIST => "picklist",
        COMBOBOX => "combobox",
        _ => "menu",
    };
    const SEEDS: &'static [Seed] = ChooserTable::<KIND>::SEED_SLICE;

    fn type_defaults() -> Style {
        Style { width: Length::Fixed(220.0), height: Length::Shrink, ..Style::default() }
    }
}

impl<const KIND: u8, const N: usize, S: TextStorage> Node for Chooser<KIND, N, S> {
    fulgurite::node_count!();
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
        // **The list's choice is taken here**, where `&mut self` and the
        // state array are both in hand. `on_event` reaches only the node
        // that was hit, and the node hit inside an open list is the
        // *list*, not this — the same reason `Tooltip` reads hover here
        // and `Glass` reads its press here.
        if let Some(idx) = self.list.content.take_picked() {
            if KIND == MENU {
                self.chosen = Some(idx);
            } else {
                self.select(idx);
            }
            self.list.open = false;
        }
        // **A query is what the trigger holds when it is no longer
        // showing the selection** — derived, not tracked.
        //
        // The flag was set from `on_event` first, and it never fired: a
        // `Text` event goes to the *focused* node, which is the trigger
        // itself, and the trigger consumes it — so the wrapper's arm was
        // only ever reached for events the field had declined. Deriving
        // it needs no plumbing and cannot go stale.
        if KIND == COMBOBOX {
            self.typed = match self.selected {
                Some(k) => self.trigger.as_str() != self.list.content.option(k),
                None => !self.trigger.as_str().is_empty(),
            };
        }
        // A combobox filters on what the trigger reads — but only once
        // it has been *typed in*. See `typed`.
        if KIND == COMBOBOX && self.typed {
            self.list.content.filter(self.trigger.as_str());
        }
        // **It reopens on the two things a person does next** — a press on
        // its field, and typing a new query. Opening is otherwise the
        // focus *transition* (A7), and since a press on the list keeps the
        // field focused (`NodeDesc::KEEPS_FOCUS`), after a choice there is
        // no transition left: the field was focused, a press on it opened
        // nothing, and a query filtered a list nobody could see. Both are
        // edges — the press starting, the text changing — never the level
        // X5 was, so a choice or an Escape still closes it for good.
        // The field consumes its own press, so this is where the chooser
        // can see one — **by the field's press count, not its `pressed`
        // bit**: a click whose press and release land in one frame (an
        // agent's, or a quick hand's) sets and clears the bit before any
        // layout reads it, and the first version reopened only for slow
        // clicks. Found by the live drive, which clicks in one frame.
        let presses = self.trigger.presses();
        let text = {
            let mut h: u64 = 0xcbf2_9ce4_8422_2325;
            for b in self.trigger.as_str().bytes() {
                h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
            }
            h
        };
        if KIND != MENU && !self.list.open {
            let pressed_now = presses != self.seen_presses;
            let queried = KIND == COMBOBOX && self.typed && text != self.last_text;
            if pressed_now || queried {
                self.list.open = true;
                self.list.content.set_highlight(self.selected);
            }
        }
        self.seen_presses = presses;
        self.last_text = text;
        // The chosen option is marked when the list opens again (M57/B20).
        self.list.content.set_current(if KIND == MENU { None } else { self.selected });
        let t = if KIND == MENU {
            // A menu has no trigger to show. Zeroed rather than absent,
            // so the table's shape does not depend on the kind.
            fulgurite::ops::hide_subtree(st, i + Self::TRIGGER, limits, 1)
        } else {
            // **Inside its own box** — M97/T97.5, R-k-close-6, M57/B26's
            // rule: the field was offered `limits`, so a `Fixed(45)`
            // chooser in a 90 px column held a field wider than itself.
            self.trigger.layout(cx, fulgurite::ops::within_own_size(limits, &me), style, st, i + Self::TRIGGER)
        };
        // Flipping above clears the trigger (M57/A18).
        self.list.above_by = t.h;
        self.list.layout(cx, limits, style, st, i + Self::POPUP);
        let s = fulgurite::ops::resolve_self(limits, &me, t);
        self.trigger_rect = (Point { x: 0.0, y: 0.0 }, t);
        fulgurite::ops::record_painted(st, i, limits, s, &me)
    }

    fn place(&mut self, origin: Point, style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = origin;
        self.trigger.place(origin, style, st, i + Self::TRIGGER);
        self.trigger_rect = (origin, st[i + Self::TRIGGER].size);
        // Below the trigger — `Anchor::Below` places the content *at*
        // the point it is given, as `Select` does with its trigger's
        // bottom edge.
        self.list.place(
            Point { x: origin.x, y: origin.y + st[i + Self::TRIGGER].size.h },
            style,
            st,
            i + Self::POPUP,
        );
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        if KIND != MENU {
            fulgurite::ops::paint_child(&self.trigger, st, i + Self::TRIGGER, out);
        }
        // **A chevron says "this opens"** (M57/B20); a pick list had none
        // and read as a text field.
        if KIND == PICKLIST {
            let t = &st[i + Self::TRIGGER];
            let (cx, cy) = (t.pos.x + t.size.w - 16.0, t.pos.y + t.size.h / 2.0);
            if t.size.w > 32.0 {
                let a = fulgurite::desc::Point { x: cx - 4.0, y: cy - 2.0 };
                let m = fulgurite::desc::Point { x: cx, y: cy + 2.0 };
                let b = fulgurite::desc::Point { x: cx + 4.0, y: cy - 2.0 };
                out.line(a, m, 1.75, t.fg);
                out.line(m, b, 1.75, t.fg);
            }
        }
        fulgurite::ops::paint_child(&self.list, st, i + Self::POPUP, out);
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<fulgurite::Hit> {
        // The open list first: it is an overlay and is above the trigger.
        if let Some(h) = self.list.hit(st, i + Self::POPUP, x, y) {
            return Some(h);
        }
        if KIND != MENU {
            if let Some(h) = self.trigger.hit(st, i + Self::TRIGGER, x, y) {
                return Some(h);
            }
        }
        None
    }

    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        match ev {
            // **The keyboard** — M57/B20, B22. Down and Up open the list and
            // move a highlighted row; Enter chooses it (a combobox with no
            // row highlighted takes the first match). There was no keyboard
            // at all: Down, Up and Enter answered `handled: false`.
            Event::Key { key: k @ (Key::Down | Key::Up), down: true } => {
                let d = if *k == Key::Down { 1 } else { -1 };
                if !self.list.open {
                    self.list.open = true;
                    self.list.content.set_highlight(self.selected);
                    if self.list.content.highlight().is_none() {
                        self.list.content.move_highlight(d);
                    }
                    return true;
                }
                self.list.content.move_highlight(d);
                true
            }
            Event::Key { key: Key::Enter, down: true } if self.list.open => {
                if self.list.content.highlight().is_none() && KIND == COMBOBOX {
                    self.list.content.move_highlight(1);
                }
                self.list.content.pick_highlight()
            }
            // **Type-ahead** on a pick list (M57/B20): its trigger is read
            // only and declines the character, which lands here.
            Event::Text { ch } if KIND == PICKLIST && !ch.is_control() => {
                let from = if self.list.open { self.list.content.highlight() } else { self.selected };
                match self.list.content.find_prefix(*ch, from) {
                    Some(k) if self.list.open => {
                        self.list.content.set_highlight(Some(k));
                        true
                    }
                    Some(k) => self.select(k),
                    None => false,
                }
            }
            // **A query abandoned reverts** (M57/B22): focus leaving a
            // combobox that holds typed text which chose nothing restores
            // the selection's text, so the field and the selection agree.
            Event::Focus { gained: false } if KIND == COMBOBOX && cx.target == cx.node + Self::TRIGGER as u32 => {
                if self.typed {
                    if let Some(k) = self.selected {
                        self.select(k);
                        return true;
                    }
                }
                false
            }
            // **It opens when focus arrives at its field** — the
            // transition, delivered once by `dispatch` (M57/A7). The
            // trigger consumes the `PointerDown` itself, so a press arm
            // here never ran; focus is the signal that survives, and a
            // chooser reached by Tab opens too, which a keyboard user
            // needs. This used to be `if focused { open }` in `layout`,
            // a *level*: a choice or an Escape closed the list and the
            // same pass, still reading the field as focused, reopened it
            // (`docs/widget-audit.md` X5).
            //
            // **On its current option, as the press edge opens it** —
            // M95/T95.9 (R-i-widgets-4). This arm set `open` alone, so a
            // first click or Tab opened a long list at the top with no
            // keyboard row and the choice off-screen, while a press on
            // the already focused field (the edge in `layout`) revealed
            // it: one gesture, two results, by focus history.
            Event::Focus { gained: true } if KIND != MENU && cx.target == cx.node + Self::TRIGGER as u32 => {
                self.list.open = true;
                self.list.content.set_highlight(self.selected);
                true
            }
            Event::Key { key: Key::Escape, down: true } if self.list.open => {
                self.list.open = false;
                true
            }
            // A screen reader's open and close (M54/T54.4).
            Event::Action { action: fulgurite::Action::Expand, .. } => self.open(),
            Event::Action { action: fulgurite::Action::Collapse, .. } => self.close(),
            // Anything else addressed to the combobox itself is the
            // field's. **Only addressed to it** — not whatever bubbles up:
            // a press on the open list bubbled here, went to the field as
            // a click at the list's x, was consumed, and so gave this node
            // the pointer capture; every move after the choice then dragged
            // the field's caret (reported from the live window).
            _ if KIND == COMBOBOX && cx.target == cx.node => self.trigger.on_event(ev, cx),
            _ => false,
        }
    }

    /// `:expanded` while its list is open, `:collapsed` while it is not,
    /// for all three kinds (M62/T62.7b) — what `observe` publishes as
    /// `expanded`.
    fn style_state(&self) -> fulgurite::style::StateSet {
        fulgurite::style::StateSet::expanded(self.list.open)
    }

    fn node(&self, k: usize) -> &dyn Node {
        match k {
            0 => self,
            1 => &self.trigger,
            _ => self.list.node(k - Self::POPUP),
        }
    }

    fn node_mut(&mut self, k: usize) -> &mut dyn Node {
        match k {
            0 => self,
            1 => &mut self.trigger,
            _ => self.list.node_mut(k - Self::POPUP),
        }
    }

    fulgurite::a11y_items! {
    fn observe(
        &self,
        st: &[NodeState],
        i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        if KIND == MENU {
            // A menu, not a combo box: it has no value (M57/B23).
            node.set_role(fulgurite::observe::accesskit::Role::Menu);
        } else {
            node.set_role(fulgurite::observe::accesskit::Role::ComboBox);
            // What the trigger shows (M104/T104.8): bullets, if an
            // application masked it.
            node.set_value(self.trigger.shown());
        }
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        // From `style_state` (M62/T62.7b): `expanded` and `:expanded` are
        // one answer.
        fulgurite::observe::publish_style_state(node, self.style_state());
        // Exactly the one that would change something (M54/T54.4) — and
        // none on a node with no area: dispatch refuses an action on a node
        // that is not on screen, and a `Menu`'s own node is laid out at
        // zero size (the application opens it). The role table found
        // that: "Menu: handled 0 / published 1".
        if st[i].size.w > 0.0 && st[i].size.h > 0.0 {
            node.add_action(if self.list.open { fulgurite::observe::accesskit::Action::Collapse } else { fulgurite::observe::accesskit::Action::Expand });
        }
    }
    }
}

impl<const KIND: u8, const N: usize, S: TextStorage, A> fulgurite::event::Handlers<A> for Chooser<KIND, N, S> {
    fn handler(
        &self,
        _sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut A, &EventCtx)> {
        None
    }
}

impl<const KIND: u8, const N: usize, S: TextStorage> Chooser<KIND, N, S> {
    /// Name this control for a screen reader (M54/T54.3). A no-op in a build without `a11y`, which
    /// carries no name.
    ///
    /// **The trigger takes the name too** (R-h-text-7's sibling): focus
    /// goes to the trigger field, the node a reader announces, and it was
    /// left unnamed while the chooser's own node carried the name.
    ///
    /// **And the list** (M94/T94.20, R-h-close-34): a `Menu` has no
    /// trigger, and its list is what takes focus.
    pub fn set_label(&mut self, label: impl Into<fulgurite::widget::SpokenName>) {
        let label: fulgurite::widget::SpokenName = label.into();
        self.label = label.clone();
        self.trigger.set_label(label.clone());
        self.list.content.name = label.clone();
    }

    /// The name [`set_label`](Self::set_label) wrote. Empty when
    /// nothing did, and in a build without the core's `a11y`, which
    /// stores none (M92/T92.23, R-g-widgets-8).
    pub fn label(&self) -> &str {
        self.label.get()
    }
}
