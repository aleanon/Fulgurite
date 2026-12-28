//! M27/T27.11 — the four pickers: colour, date, time, file.
//!
//! # One shape, four contents
//!
//! All four are a **trigger and a popup of cells**, and that is not a
//! convenience — it is what they are. A colour picker is a grid of
//! swatches; a month is a grid of seven columns; a clock is a grid of
//! hours over a grid of minutes; a file list is a grid one column wide.
//! So `Picker<KIND, N, S>` owns the trigger, the popup and the hit
//! arithmetic, and the only thing a kind decides is how many columns
//! there are, what cell `k` says, and what picking it means.
//!
//! The alternative — four types with four tables — was measured in
//! lines and rejected: `docs/plan-widget-parity.md` T27.11 records it,
//! with `Strip<KIND>` (T27.6) and `Veil<W, KIND>` (T27.7) as the two
//! precedents where the same choice was made and one where it was not
//! (T27.9's `Chooser` does not use `Repeat`, and says why).
//!
//! **The cells are painted, not spliced.** Forty-two day cells as forty-two
//! table nodes would put a month grid's *data* in the type — the thing
//! this architecture exists to keep out. A pad is one node that paints
//! its cells and hit-tests them by arithmetic, which is how `Pagination`
//! draws page numbers and `Strip` draws its items.

use alloc::string::String;
use core::fmt::Write as _;

/// The longest trigger text a colour, date or time formats to, in bytes:
/// a hash and six hex digits, a date of a five-digit year, hours and minutes.
const TRIGGER: usize = 24;

use fulgurite::desc::{Constraints, NodeDesc, NodeState, Point, Size, NO_PARENT};
use fulgurite::display::{Color, Painter};
use fulgurite::event::{Event, EventCtx, Key};
use crate::popup::Popup;
use fulgurite::style::{Fields, Length, Seed, Style};
use fulgurite::text::TextStorage;
use fulgurite::widget::{Node, Widget};
use fulgurite::{Edges, LayoutCx};

/// A grid of swatches.
pub const COLOR: u8 = 0;
/// A month.
pub const DATE: u8 = 1;
/// Hours over minutes.
pub const TIME: u8 = 2;
/// A list of names the application supplies.
pub const FILE: u8 = 3;

/// The swatches a `ColorPicker` offers: six hues, four lightnesses
/// each, one hue per row.
///
/// **A fixed palette, not a colour wheel.** A wheel needs a continuous
/// hit test, a saturation/value square and a hue strip — three more
/// geometries for a widget whose job in nine cases out of ten is "pick
/// one of the ones we use". The wheel is the extension, not the widget.
pub const SWATCHES: [Color; 24] = [
    Color(0x1f, 0x29, 0x37, 0xff), Color(0x4b, 0x55, 0x63, 0xff),
    Color(0x9c, 0xa3, 0xaf, 0xff), Color(0xe5, 0xe7, 0xeb, 0xff),
    Color(0x7f, 0x1d, 0x1d, 0xff), Color(0xdc, 0x26, 0x26, 0xff),
    Color(0xf8, 0x71, 0x71, 0xff), Color(0xfe, 0xca, 0xca, 0xff),
    Color(0x78, 0x35, 0x0f, 0xff), Color(0xea, 0x58, 0x0c, 0xff),
    Color(0xfb, 0x92, 0x3c, 0xff), Color(0xfe, 0xd7, 0xaa, 0xff),
    Color(0x14, 0x53, 0x2d, 0xff), Color(0x16, 0xa3, 0x4a, 0xff),
    Color(0x4a, 0xde, 0x80, 0xff), Color(0xbb, 0xf7, 0xd0, 0xff),
    Color(0x1e, 0x3a, 0x8a, 0xff), Color(0x25, 0x63, 0xeb, 0xff),
    Color(0x60, 0xa5, 0xfa, 0xff), Color(0xbf, 0xdb, 0xfe, 0xff),
    Color(0x4c, 0x1d, 0x95, 0xff), Color(0x7c, 0x3a, 0xed, 0xff),
    Color(0xa7, 0x8b, 0xfa, 0xff), Color(0xdd, 0xd6, 0xfe, 0xff),
];

/// A cell's height, every kind.
const CELL_H: f32 = 26.0;
/// The month header's height — `< Sep 2026 >`.
const HEAD_H: f32 = 28.0;
/// How far in from each end of the date header a press pages the month —
/// twice the arrow's drawn width, so it is a target and not a glyph
/// (M57/B17).
const ARROW_HIT: f32 = 28.0;
/// Rows a file list shows before it scrolls — M57/B19. A long list was a
/// popup taller than the window.
pub const FILE_ROWS: usize = 8;

/// The weekday strip under it.
///
/// **A calendar without weekday headings is a grid of numbers.** The
/// first render of this had none, and the only way to tell which column
/// was Monday was to count from a date you already knew.
const DOW_H: f32 = 20.0;
/// Monday first, which is what the weekday arithmetic answers and what
/// every calendar outside North America shows.
const DOW: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

/// Days in `month` of `year`, 1-based month.
pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// The proleptic Gregorian leap rule.
pub fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Weekday of `year-month-day`, 0 = Monday.
///
/// Sakamoto's method, which is the whole of the date arithmetic this
/// widget needs: a month grid is a lead-in of blanks and then the days.
/// Spelled out rather than pulled in, because `chrono` is `std` and this
/// crate runs on a microcontroller.
pub fn weekday_of(year: i32, month: u8, day: u8) -> u8 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let m = month.clamp(1, 12) as usize;
    let y = if m < 3 { year - 1 } else { year };
    let sunday_based =
        (y + y / 4 - y / 100 + y / 400 + T[m - 1] + day as i32).rem_euclid(7);
    // Sakamoto answers Sunday = 0; a month grid that starts on Monday is
    // what every calendar in Europe shows, so shift once here rather
    // than at every use.
    ((sunday_based + 6) % 7) as u8
}

// ---- the pad ---------------------------------------------------------

/// The popup's contents: a grid of cells, one node.
///
/// **`N` and `S` are the file list's** (M92/T92.92): how many names a
/// `FILE` pad holds, and what holds their text. The other three kinds
/// hold no names and are written with `N = 0`, as their aliases are, so a
/// colour picker no longer carries sixty-four empty names. Names beyond
/// `N` are cut and counted ([`Pad::dropped`], lint `W1013`).
pub struct Pad<const KIND: u8, const N: usize, S: TextStorage = &'static str> {
    /// `COLOR`: which swatch.
    pub color: usize,
    /// `DATE`: the **chosen** date.
    pub year: i32,
    pub month: u8,
    pub day: u8,
    /// `DATE`: the month **on show**, when it is not the chosen one —
    /// M57/B17 (`docs/plan-widget-fixes.md`). Paging moved `year`/`month`,
    /// which the trigger reads: one press on `›` changed the chosen date
    /// from 2026-09-19 to 2026-10-19, and clamped a 31st to a 28th, without
    /// a day being picked (`docs/widget-audit.md`, DatePicker). The view is
    /// separate now, and only a day press commits.
    pub view: Option<(i32, u8)>,
    /// `TIME`.
    pub hour: u8,
    pub minute: u8,
    /// `FILE`: the names, and which one.
    files: [S; N],
    file_count: usize,
    /// Names handed over that did not fit in `N`.
    dropped: u32,
    pub file: usize,
    /// `FILE`: the first file on show, moved by the wheel (M57/B19).
    first: usize,
    /// The cell under the pointer, for the hover shade.
    hot: Option<usize>,
    /// Set when a cell was chosen; the `Picker` takes it in `layout`,
    /// the way `Chooser` takes `OptionList::picked` (T27.9).
    picked: bool,
    /// Laid-out size and padding, so `on_event` can turn a local point
    /// into a cell. **Read from the style at layout, not assumed**: a
    /// sheet can set the padding, and a hit test that used a literal
    /// would pick the wrong cell for every styled pad.
    size: Size,
    pad: Edges,
    /// Widths of a one- and a two-digit label, measured at layout, so the
    /// grid can centre numbers in their cells (M57/B17: they sat 4 px in
    /// from the left, a ragged column under each weekday heading).
    digit_w: (f32, f32),
    /// What `digit_w` was measured under — M92/T92.69 (R-g-widgets-1).
    digits_key: fulgurite::text::FoldedKey,
    /// The host's row density and the cell's height, as `layout` last
    /// resolved them (M92/T92.56): a cell is [`CELL_H`] by its kind's width
    /// at density 1.0, both scaled on a touch screen, so the hit test in
    /// `on_event` agrees with the paint.
    density: f32,
    cell_h: f32,
    /// What a screen reader announces the cell grid as — M98/T98.19
    /// (R-m-widgets-other-4, Q8): a grid with no name is announced by its
    /// role alone. Written through [`set_label`](Self::set_label);
    /// zero-sized without the core's `a11y`.
    label: fulgurite::widget::SpokenName,
}

impl<const KIND: u8, const N: usize, S: TextStorage> Default for Pad<KIND, N, S> {
    fn default() -> Self {
        Pad {
            label: fulgurite::widget::SpokenName::NONE,
            color: 0,
            year: 2026,
            month: 9,
            day: 19,
            view: None,
            hour: 9,
            minute: 0,
            files: core::array::from_fn(|_| S::default()),
            file_count: 0,
            dropped: 0,
            file: 0,
            first: 0,
            hot: None,
            picked: false,
            digit_w: (0.0, 0.0),
            digits_key: fulgurite::text::FoldedKey::new(),
            size: Size { w: 0.0, h: 0.0 },
            pad: Edges::all(8.0),
            density: 1.0,
            cell_h: CELL_H,
        }
    }
}

impl<const KIND: u8, const N: usize, S: TextStorage> Pad<KIND, N, S> {
    /// Name the cell grid for a screen reader (M98/T98.19, Q8). A no-op in a
    /// build without `a11y`, which carries no name.
    pub fn set_label(&mut self, label: impl Into<fulgurite::widget::SpokenName>) {
        self.label = label.into();
    }

    /// The name [`set_label`](Self::set_label) wrote; empty when nothing
    /// did, and in a build without the core's `a11y`.
    pub fn label(&self) -> &str {
        self.label.get()
    }

    /// Columns in the grid. One number decides the whole geometry.
    pub fn cols(&self) -> usize {
        match KIND {
            // **Four, because the palette is four lightnesses of a
            // hue.** Six columns cut across the families: the first row
            // read grey, grey, grey, grey, red, red, which is a grid of
            // twenty-four colours and not a palette.
            COLOR => 4,
            DATE => 7,
            TIME => 6,
            _ => 1,
        }
    }

    /// Cells in the grid, blanks included: a month is always six weeks
    /// so the popup does not change height as you page through it.
    pub fn cells(&self) -> usize {
        match KIND {
            COLOR => SWATCHES.len(),
            DATE => 42,
            // Twenty-four hours, then twelve five-minute marks.
            TIME => 36,
            // A window of the list: visible cell `k` is file `k + first`.
            _ => self.file_count.min(FILE_ROWS),
        }
    }

    pub fn rows(&self) -> usize {
        self.cells().div_ceil(self.cols().max(1))
    }

    /// A cell's width. Not a constant: a file name needs more room than
    /// a swatch, and a popup as wide as its widest kind would make the
    /// colour grid four times too wide.
    pub fn cell_w(&self) -> f32 {
        let w = match KIND {
            COLOR => 32.0,
            DATE => 30.0,
            TIME => 34.0,
            _ => 168.0,
        };
        w * self.density
    }

    /// A cell's height: 26 px at the host's density, a line of the
    /// face at least (M92/T92.56).
    pub fn cell_h(&self) -> f32 {
        self.cell_h
    }

    /// The month header's height, and how far in from each end a press
    /// pages the month, at the host's density.
    fn head(&self) -> f32 {
        HEAD_H * self.density
    }
    fn arrow_hit(&self) -> f32 {
        ARROW_HIT * self.density
    }

    /// The header above the grid — a month's `‹ name year ›`, and
    /// nothing for the other three.
    pub fn head_h(&self) -> f32 {
        if KIND == DATE {
            self.head() + DOW_H
        } else {
            0.0
        }
    }

    /// The day in cell `k`, or `None` for a lead-in or trailing blank.
    pub fn day_at(&self, k: usize) -> Option<u8> {
        let (year, month) = self.shown_month();
        let lead = weekday_of(year, month, 1) as usize;
        let dim = days_in_month(year, month) as usize;
        if k < lead || k >= lead + dim {
            return None;
        }
        Some((k - lead + 1) as u8)
    }

    /// How many names a `FilePicker` holds — not how many it shows, which
    /// is [`Pad::cells`], at most [`FILE_ROWS`] (M57/B19).
    pub fn file_count(&self) -> usize {
        self.file_count
    }

    /// The name in cell `k`.
    pub fn file_at(&self, k: usize) -> &str {
        self.files[..self.file_count].get(k).map_or("", |s| s.as_ref())
    }

    /// How many names the last [`set_files`](Self::set_files) was handed
    /// beyond the `N` this pad holds. Lint `W1013` reports it when it is
    /// not zero.
    pub fn dropped(&self) -> u32 {
        self.dropped
    }

    /// Whether cell `k` is the current selection.
    pub fn is_selected(&self, k: usize) -> bool {
        match KIND {
            COLOR => k == self.color,
            DATE => self.shown_month() == (self.year, self.month) && self.day_at(k) == Some(self.day),
            TIME if k < 24 => k as u8 == self.hour,
            TIME => (k - 24) as u8 * 5 == self.minute,
            _ => k + self.first == self.file,
        }
    }

    /// Take the choice, if one was made. Cleared by the read, so a
    /// second frame does not re-apply it.
    pub fn take_picked(&mut self) -> bool {
        core::mem::replace(&mut self.picked, false)
    }

    /// Set the names a `FilePicker` lists: the first `N` are kept and the
    /// rest **counted** ([`dropped`](Self::dropped)), rather than refused.
    /// A picker that showed nothing because the directory was large is
    /// worse than one that shows the first `N` and says how many it left
    /// out. The chosen file and the window on show are clamped to the
    /// new list.
    pub fn set_files<I>(&mut self, names: I)
    where
        I: IntoIterator,
        I::Item: Into<S>,
    {
        (self.file_count, self.dropped) = crate::fill_capped(&mut self.files, names);
        self.file = self.file.min(self.file_count.saturating_sub(1));
        self.first = self.first.min(self.file_count.saturating_sub(FILE_ROWS));
        self.hot = None;
    }

    /// The month the grid shows: the view, or the chosen month.
    pub fn shown_month(&self) -> (i32, u8) {
        self.view.unwrap_or((self.year, self.month))
    }

    /// Page the **shown** month by `d` — M57/B17. The chosen date does not
    /// move; only a day press commits one.
    pub fn shift_month(&mut self, d: i32) {
        let (y, m) = self.shown_month();
        let total = y * 12 + (m as i32 - 1) + d;
        self.view = Some((total.div_euclid(12), (total.rem_euclid(12) + 1) as u8));
    }

    /// The cell the keyboard or the pointer has lit, if any.
    pub fn hot(&self) -> Option<usize> {
        self.hot
    }

    /// The keyboard's step through the grid — M44/T44.10.
    ///
    /// Left and Right move one cell, Up and Down one row, Home and End to
    /// the ends; the first key starts from the current selection. Enter
    /// and Space choose the lit cell, exactly as releasing over it does.
    /// Returns whether it did anything; Home and End are consumed at an
    /// end too, so they never bubble to a scroller (M96/T96.3).
    ///
    /// A month also pages from the keyboard — M91 (R-widgets-other-4):
    /// PageUp and PageDown show the month before and after, and an arrow
    /// that would leave the lit day's month crosses into the next one.
    /// `shift_month` was reached only by the header's arrows, so a week
    /// past the 26th lit a blank cell and Enter on it chose nothing.
    pub fn key(&mut self, key: Key) -> bool {
        let n = self.cells();
        if n == 0 {
            return false;
        }
        if matches!(key, Key::Enter | Key::Space) {
            return self.hot.is_some_and(|k| self.choose(k));
        }
        if KIND == DATE {
            if let Some(done) = self.date_key(key) {
                return done;
            }
        }
        if KIND == FILE {
            return self.file_key(key);
        }
        let cols = self.cols().max(1);
        let from = self.hot.unwrap_or_else(|| (0..n).find(|&k| self.is_selected(k)).unwrap_or(0));
        let to = match key {
            Key::Right => (from + 1).min(n - 1),
            Key::Left => from.saturating_sub(1),
            Key::Down if from + cols < n => from + cols,
            Key::Down => from,
            Key::Up => from.checked_sub(cols).unwrap_or(from),
            Key::Home => 0,
            Key::End => n - 1,
            _ => return false,
        };
        // The first key lights the selection itself, so the user sees
        // where they are before anything moves.
        let to = if self.hot.is_none() { from } else { to };
        let moved = self.hot != Some(to);
        self.hot = Some(to);
        // **Home and End are the grid's at either end** (M96/T96.3,
        // R-j-widgets-2): on the first cell Home moved nothing and bubbled
        // to an enclosing `ScrollView`, which scrolled the page.
        moved || matches!(key, Key::Home | Key::End)
    }

    /// A month grid's keys that leave the month on show, or `None` for
    /// one the grid's own step answers. PageUp and PageDown keep the lit
    /// day's number, clamped to the new month's length; an arrow moves
    /// by days from the lit day and lands on the same date in the
    /// neighbouring month.
    fn date_key(&mut self, key: Key) -> Option<bool> {
        let lit = self.hot.and_then(|k| self.day_at(k));
        let page = match key {
            Key::PageUp => -1,
            Key::PageDown => 1,
            _ => 0,
        };
        if page != 0 {
            // Nothing lit yet: the chosen day's number, as the first
            // arrow lights the selection.
            let day = lit.unwrap_or(self.day);
            self.shift_month(page);
            let (y, m) = self.shown_month();
            self.hot = Some(self.cell_of(day.min(days_in_month(y, m))));
            return Some(true);
        }
        let step = match key {
            Key::Left => -1,
            Key::Right => 1,
            Key::Up => -7,
            Key::Down => 7,
            _ => return None,
        };
        // Only from a lit day: the first key, and a blank lit by Home or
        // End, take the grid's own step.
        let day = lit? as i32 + step;
        let (y, m) = self.shown_month();
        let dim = days_in_month(y, m) as i32;
        if (1..=dim).contains(&day) {
            return None;
        }
        let day = if day < 1 {
            self.shift_month(-1);
            let (y, m) = self.shown_month();
            days_in_month(y, m) as i32 + day
        } else {
            self.shift_month(1);
            day - dim
        };
        self.hot = Some(self.cell_of(day as u8));
        Some(true)
    }

    /// A file list's step, through the whole list rather than the
    /// window on show — M91 (R-widgets-other-5). `cells()` is the
    /// window, and `first` moved only with the wheel, so Down stopped at
    /// the eighth file and the rest could not be reached without a
    /// pointer. The window follows the lit file; Home and End are the
    /// list's ends.
    fn file_key(&mut self, key: Key) -> bool {
        let n = self.cells();
        let last = self.file_count.saturating_sub(1);
        let from = self.hot.map_or(self.file, |k| k + self.first).min(last);
        let to = match key {
            Key::Down | Key::Right => (from + 1).min(last),
            Key::Up | Key::Left => from.saturating_sub(1),
            Key::Home => 0,
            Key::End => last,
            _ => return false,
        };
        // The first key lights the selection itself, as in a grid.
        let to = if self.hot.is_none() { from } else { to };
        let was = (self.hot, self.first);
        if to < self.first {
            self.first = to;
        } else if to >= self.first + n {
            self.first = to + 1 - n;
        }
        self.hot = Some(to - self.first);
        // Home and End consumed at either end, as in a grid (M96/T96.3).
        (self.hot, self.first) != was || matches!(key, Key::Home | Key::End)
    }

    /// The cell holding `day` of the month on show.
    fn cell_of(&self, day: u8) -> usize {
        let (y, m) = self.shown_month();
        weekday_of(y, m, 1) as usize + day as usize - 1
    }

    /// Which cell a local point is in, or `None` outside the grid.
    ///
    /// Returns `None` for the header too: a press on `‹` is *not* a
    /// cell, and an arithmetic that folded it into row 0 would pick a
    /// day when you paged the month.
    fn cell_at(&self, x: f32, y: f32, pad: Edges) -> Option<usize> {
        let (gx, gy) = (x - pad.left, y - pad.top - self.head_h());
        if gx < 0.0 || gy < 0.0 {
            return None;
        }
        let (c, r) = ((gx / self.cell_w()) as usize, (gy / self.cell_h) as usize);
        if c >= self.cols() || r >= self.rows() {
            return None;
        }
        let k = r * self.cols() + c;
        (k < self.cells()).then_some(k)
    }

    /// Take cell `k` as the selection. Answers whether the press was
    /// **taken**, not whether the value changed: re-picking the colour
    /// you already had still closes the popup, and a widget that
    /// declined it would let the press fall through to whatever is
    /// behind the overlay. A blank in a month grid is the one cell that
    /// takes nothing.
    fn choose(&mut self, k: usize) -> bool {
        match KIND {
            COLOR => {
                self.color = k;
                self.picked = true;
                true
            }
            DATE => match self.day_at(k) {
                Some(d) => {
                    // The day, *in the month on show*: this is the commit.
                    (self.year, self.month) = self.shown_month();
                    self.day = d;
                    self.view = None;
                    self.picked = true;
                    true
                }
                None => false,
            },
            // **An hour does not close the clock** — M57/B18. Picking the
            // hour closed the popup, so a time was always HH:00 unless the
            // user opened it twice. The hour is set and the popup stays;
            // the minute is the commit.
            TIME => {
                if k < 24 {
                    self.hour = k as u8;
                } else {
                    self.minute = (k - 24) as u8 * 5;
                    self.picked = true;
                }
                true
            }
            _ => {
                let f = k + self.first;
                if f >= self.file_count {
                    return false;
                }
                self.file = f;
                self.picked = true;
                true
            }
        }
    }
}

/// Month names, for the header. ASCII and short: the system font has no
/// chevron (`examples/glasswall` paid for that lesson) and a header that
/// wrapped would change the popup's height as you paged it.
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

impl<const KIND: u8, const N: usize, S: TextStorage> Widget for Pad<KIND, N, S> {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    // **Not focusable**: the trigger keeps focus and walks the pad with
    // the arrows (M44/T44.10). M57/A12 had made the pad focusable so focus
    // could move into it, but gave it no keys of its own — and with
    // M44/T44.9's "an overlay that opens takes focus" the first arrow
    // then landed on a pad that declined it and moved focus elsewhere.
    const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, 0)];
    const KIND: &'static str = match KIND {
        COLOR => "colorpad",
        DATE => "datepad",
        TIME => "timepad",
        _ => "filepad",
    };
    const SEEDS: &'static [Seed] = &[Seed::new(<Pad<KIND, N, S> as Widget>::KIND, <Pad<KIND, N, S> as Widget>::type_defaults, Fields::of(&[
            Fields::WIDTH,
            Fields::HEIGHT,
            Fields::PADDING,
            Fields::BACKGROUND,
            Fields::BACKGROUND_FILL,
            Fields::COLOR,
            Fields::FONT_SIZE,
            Fields::RADIUS,
            Fields::VISIBLE,
            // Measured (M94/T94.12, R-h-close-11, `tests/style_reads.rs`):
            // a cell is the pad's own hit, so its cursor shows and the dims
            // shade the panel; the panel is drawn with its `shadow` (12 by
            // default) and its border; and the day, hour and file cells are
            // drawn at its weight. A colour pad's swatches carry no text.
            Fields::CURSOR,
            Fields::SHADOW,
            Fields::BORDER,
            if KIND == COLOR { Fields::NONE } else { Fields::FONT_WEIGHT },
            Fields::PRESSED_DIM,
            Fields::HOVER_DIM,
            Fields::TRANSITION,
        ])).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Text).background(fulgurite::style::Role::Raised))];

    fn type_defaults() -> Style {
        Style {
            width: Length::Shrink,
            height: Length::Shrink,
            padding: Edges::all(8.0),
            background: Color(0xff, 0xff, 0xff, 0xff),
            color: Color(0x1f, 0x29, 0x37, 0xff),
            font_size: 13.0,
            radius: 10.0,
            shadow: 12.0,
            ..Style::default()
        }
    }
}

impl<const KIND: u8, const N: usize, S: TextStorage> Node for Pad<KIND, N, S> {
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
        self.density = cx.density();
        self.cell_h = crate::row_extent(CELL_H, cx, me.font_size);
        // The digits are constants, so the key alone decides — M92/T92.69.
        if (KIND == DATE || KIND == TIME)
            && self.digits_key.stale(fulgurite::text::MeasureKey::new(cx, f32::INFINITY, 0.0, &me), 0)
        {
            let mut m = |t: &str| cx.text.measure_weighted(t, me.font_size, me.font_weight, f32::INFINITY).w;
            self.digit_w = (m("8"), m("28"));
        }
        let content = Size {
            w: self.cols() as f32 * self.cell_w() + me.padding.horizontal(),
            h: self.head_h() + self.rows() as f32 * self.cell_h + me.padding.vertical(),
        };
        let s = fulgurite::ops::resolve_self(limits, &me, content);
        self.size = s;
        self.pad = me.padding;
        fulgurite::ops::record_painted(st, i, limits, s, &me)
    }

    fulgurite::a11y_items! {
    /// What a screen reader and the agent are told — M57/A17.
    fn observe(
        &self,
        st: &[NodeState],
        i: usize,
        id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        use fulgurite::observe::accesskit::{Node as AkNode, NodeId, Rect as AkRect, Role};
        // The pad is a grid of choices: swatches, days, times, files.
        node.set_role(Role::Grid);
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        // **The cell the keyboard lit, which Enter chooses** — M96/T96.16
        // (R-j-close-7, R-j-widgets-3's sibling): the trigger keeps focus
        // and its arrows walk these cells, and none was published, so a
        // reader heard nothing as they moved. One `GridCell` child, where
        // `paint` draws it, named by what it shows and saying whether it
        // is the chosen one, and the pad's active descendant. Only the lit
        // cell: a month is forty-two, and the rest say nothing a key did.
        let s = &st[i];
        let Some(k) = self.hot.filter(|&k| k < self.cells()) else { return };
        if s.size.w <= 0.0 || s.size.h <= 0.0 {
            return;
        }
        let mut num = crate::StackText::<8>::new();
        let label: &str = match KIND {
            COLOR => {
                let c = SWATCHES[k.min(SWATCHES.len() - 1)];
                let _ = write!(num, "#{:02x}{:02x}{:02x}", c.0, c.1, c.2);
                num.as_str()
            }
            DATE => match self.day_at(k) {
                Some(d) => {
                    let _ = write!(num, "{d}");
                    num.as_str()
                }
                None => "",
            },
            TIME if k < 24 => {
                let _ = write!(num, "{k}");
                num.as_str()
            }
            TIME => {
                let _ = write!(num, ":{:02}", (k - 24) * 5);
                num.as_str()
            }
            _ => self.file_at(k + self.first),
        };
        let r = fulgurite::ops::rect_of(s);
        let (c, row) = (k % self.cols(), k / self.cols());
        let x = r[0] + s.pad.0 + c as f32 * self.cell_w();
        let y = r[1] + s.pad.1 + self.head_h() + row as f32 * self.cell_h;
        let mut cell = AkNode::new(Role::GridCell);
        cell.set_label(label);
        cell.set_bounds(AkRect { x0: x as f64, y0: y as f64, x1: (x + self.cell_w()) as f64, y1: (y + self.cell_h) as f64 });
        cell.set_selected(self.is_selected(k));
        cell.set_row_index(row);
        cell.set_column_index(c);
        let cid = NodeId(fulgurite::observe::instance_id(id, k as u64, 0));
        extra.push((cid, cell));
        node.push_child(cid);
        node.set_active_descendant(cid);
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
        // **Inside its own box** — M97/T97.5, R-k-widgets-other-4. A cell
        // is a fixed width (32 px a swatch, 30 a day, 34 a time) and
        // `layout` clamps the box to the offer, so a pad offered less than
        // its grid drew its last columns past its right edge, where no
        // press could reach them (`hit` is the box). A cell that starts
        // outside the box is skipped, and the clip cuts the one it splits.
        out.push_clip(r);
        let (x0, y0) = (r[0] + s.pad.0, r[1] + s.pad.1);
        if KIND == DATE {
            let (year, month) = self.shown_month();
            let m = MONTHS[(month.clamp(1, 12) - 1) as usize];
            out.text_weighted(
                [x0, y0 + 4.0, x0 + 14.0, y0 + self.head()],
                "<",
                s.font_size,
                700.0,
                s.fg,
            );
            let mut title = crate::StackText::<24>::new();
            let _ = write!(title, "{m} {year}");
            out.text_weighted(
                [x0 + 20.0, y0 + 4.0, r[2] - s.pad.2 - 20.0, y0 + self.head()],
                title.as_str(),
                s.font_size,
                700.0,
                s.fg,
            );
            out.text_weighted(
                [r[2] - s.pad.2 - 14.0, y0 + 4.0, r[2] - s.pad.2, y0 + self.head()],
                ">",
                s.font_size,
                700.0,
                s.fg,
            );
            // The weekday strip, one label per column, dimmed: it is a
            // heading, not a row of cells, and nothing in it is
            // pressable. **Dimmed to 0xb8, not 0x99**: at 0x99 the strip
            // measured 4.04:1 on the pad's white (M54/T54.6,
            // `docs/results-a11y-platform.md`) and 4.30:1 on the showcase's
            // pad (M57/A8's demo contrast gate), both under AA. Both
            // programs raised it; this is the higher of the two.
            let dim = Color(s.fg.0, s.fg.1, s.fg.2, 0xb8);
            for (c, d) in DOW.iter().enumerate() {
                let x = x0 + c as f32 * self.cell_w();
                out.text_weighted(
                    [x + 6.0, y0 + self.head() + 2.0, x + self.cell_w(), y0 + self.head() + DOW_H],
                    d,
                    s.font_size - 2.0,
                    600.0,
                    dim,
                );
            }
        }
        let gy = y0 + self.head_h();
        // **The seam between the hours and the minutes.** Without it a
        // clock reads as one grid of thirty-six numbers, which is what
        // the first render looked like: `18 19 20 21 22 23` sitting
        // directly above `:00 :05 :10`, with nothing saying the two rows
        // mean different things.
        if KIND == TIME {
            let y = gy + 4.0 * self.cell_h;
            out.rect([x0, y - 1.0, x0 + self.cols() as f32 * self.cell_w(), y],
                     Color(s.fg.0, s.fg.1, s.fg.2, 0x33));
        }
        for k in 0..self.cells() {
            let (c, row) = (k % self.cols(), k / self.cols());
            let x = x0 + c as f32 * self.cell_w();
            let y = gy + row as f32 * self.cell_h;
            if x >= r[2] || y >= r[3] {
                continue;
            }
            let cell = [x, y, x + self.cell_w(), y + self.cell_h];
            let selected = self.is_selected(k);
            if KIND == COLOR {
                // **A ring, a gap, then the swatch** — M57/B16. The ring
                // was the text colour straight against the swatch, so on a
                // dark swatch the selection all but vanished. The gap in
                // the pad's own ground separates them whatever the swatch.
                let sw = [cell[0] + 5.0, cell[1] + 3.0, cell[2] - 5.0, cell[3] - 3.0];
                if selected {
                    out.rounded_rect([sw[0] - 3.0, sw[1] - 3.0, sw[2] + 3.0, sw[3] + 3.0], s.fg, 8.0);
                    out.rounded_rect([sw[0] - 1.5, sw[1] - 1.5, sw[2] + 1.5, sw[3] + 1.5], s.bg, 6.5);
                }
                // Faded with a disabled pad (M97/T97.6, R-k-close-9).
                out.rounded_rect(sw, fulgurite::ops::shown(s, SWATCHES[k.min(SWATCHES.len() - 1)]), 5.0);
                continue;
            }
            // On the stack, or the name itself: nothing here allocates
            // (M92/T92.72, R-g-widgets-6; `tests/alloc_gate.rs` counts it).
            let mut num = crate::StackText::<8>::new();
            let text: &str = match KIND {
                DATE => match self.day_at(k) {
                    Some(d) => {
                        let _ = write!(num, "{d}");
                        num.as_str()
                    }
                    None => continue,
                },
                TIME if k < 24 => {
                    let _ = write!(num, "{k}");
                    num.as_str()
                }
                TIME => {
                    let _ = write!(num, ":{:02}", (k - 24) * 5);
                    num.as_str()
                }
                _ => self.file_at(k + self.first),
            };
            if selected {
                out.rounded_rect(cell, s.fg, 6.0);
            } else if self.hot == Some(k) {
                out.rounded_rect(cell, Color(s.fg.0, s.fg.1, s.fg.2, 0x22), 6.0);
            }
            let col = if selected { s.bg } else { s.fg };
            // A number is centred in its cell; a file name or a minute
            // label stays left-aligned, where a list reads from.
            let tx = match (KIND, text.len()) {
                (DATE, 1) | (TIME, 1) => cell[0] + ((cell[2] - cell[0]) - self.digit_w.0) / 2.0,
                (DATE, 2) | (TIME, 2) => cell[0] + ((cell[2] - cell[0]) - self.digit_w.1) / 2.0,
                _ => cell[0] + 4.0,
            };
            out.text_weighted(
                [tx, y + self.cell_h / 2.0 - s.font_size * 0.6, cell[2] - 4.0, cell[3]],
                text,
                s.font_size,
                s.font_weight,
                col,
            );
        }
        out.pop_clip();
    }

    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        let pad = self.pad;
        match ev {
            // The pointer left: no cell is hot (M57/B50).
            Event::Leave => self.hot.take().is_some(),
            // A long file list scrolls by rows (M57/B19). Declined at an
            // end, so the wheel chains to what is behind, as a scroller's
            // does (C4).
            // **Only a wheel that moved down or up** (M92/T92.93): a
            // sideways pan arrives with `dy` 0, and the row count below
            // is at least one, so it scrolled the list up a row.
            Event::Scroll { dy, .. } if KIND == FILE && *dy != 0.0 => {
                let rows = (fulgurite::num::round(dy.abs() / self.cell_h) as usize).max(1);
                let last = self.file_count.saturating_sub(FILE_ROWS);
                let to = if *dy < 0.0 { (self.first + rows).min(last) } else { self.first.saturating_sub(rows) };
                core::mem::replace(&mut self.first, to) != to
            }
            // **`Hover`, not `PointerMove`** (R-h-widgets-2). A move
            // reaches a widget only under pointer capture, and a pad
            // takes no press, so a `PointerMove` arm never fired and no
            // cell ever lit; `Tree` and `OptionList` were moved for the
            // same reason (M27/T27.11, finding 3).
            Event::Hover { .. } => {
                let was = self.hot;
                self.hot = self.cell_at(cx.local.x, cx.local.y, pad);
                was != self.hot
            }
            // **On the release**, the way every menu commits — and for
            // the same reason `OptionList` does (T27.9): a press that
            // drags off the cell must not choose it.
            // pointer-cancel: the release chooses and the pad takes no
            // press, so a cancel has nothing to undo (M96/T96.4).
            Event::PointerUp { .. } => {
                if KIND == DATE && cx.local.y - pad.top < self.head() {
                    // **Only the arrows page** — M57/B17. Any press in the
                    // header paged, split at the middle, so the right half
                    // of "Oct 2026" went forward and the left half back.
                    // The arrows are drawn 14 px wide at each end; their
                    // targets are 28 px, and the title between does nothing.
                    let x = cx.local.x;
                    if x < pad.left + self.arrow_hit() {
                        self.shift_month(-1);
                    } else if x > self.size.w - pad.right - self.arrow_hit() {
                        self.shift_month(1);
                    }
                    return true;
                }
                match self.cell_at(cx.local.x, cx.local.y, pad) {
                    Some(k) => self.choose(k),
                    None => false,
                }
            }
            _ => false,
        }
    }

    fulgurite::leaf_common!(Pad<KIND, N, S>, 0);

    fulgurite::observe_items! {
    /// The names a file list could not hold, for `W1013` (M92/T92.92).
    /// The other kinds hold none and have no capacity to exceed.
    fn stats(&self, out: &mut fulgurite::desc::NodeStats) {
        if KIND == FILE {
            out.dropped = Some(self.dropped);
            out.capacity = Some(N as u32);
        }
    }
    }
}

// ---- the picker ------------------------------------------------------

pub const PART_TRIGGER: &str = "picker-trigger";
pub const PART_POPUP: &str = "picker-popup";
pub const PART_PAD: &str = "picker-pad";

/// Table slots, so `MAX_PICKER_NODES` is one number rather than a
/// const-eval expression repeated four times.
pub const MAX_PICKER_NODES: usize = 8;

/// A trigger that shows the value, and a popup of cells that changes it.
///
/// `N` and `S` are the file list's capacity and storage ([`Pad`]): a
/// [`FilePicker`] names them, and the other three aliases fix `N` at 0.
pub struct Picker<const KIND: u8, const N: usize, S: TextStorage = &'static str> {
    /// The cells. Public because the application seeds a file list and
    /// reads a date out of it.
    pub pad: Popup<Pad<KIND, N, S>>,
    /// The trigger's laid-out box, so a press can be told from a press
    /// somewhere else.
    trigger: Size,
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
    /// The trigger text's line height, from layout.
    line_h: f32,
}

impl<const KIND: u8, const N: usize, S: TextStorage> Default for Picker<KIND, N, S> {
    fn default() -> Self {
        Picker { pad: Popup::new(Pad::<KIND, N, S>::default()), trigger: Size { w: 0.0, h: 0.0 }, line_h: 0.0,
            label: fulgurite::widget::SpokenName::NONE,
        }
    }
}

impl<const KIND: u8, const N: usize, S: TextStorage> Picker<KIND, N, S> {
    const TRIGGER: usize = 1;
    const POPUP: usize = 2;
    /// The space between the trigger and its pad, on whichever side the
    /// pad opens. One constant for both paths, because the flip path
    /// once left it out and a pad opened above ended 4 px inside its own
    /// trigger (M57/D6).
    const GAP: f32 = 4.0;

    pub fn new() -> Self {
        Self::default()
    }

    /// The names a `FilePicker` lists.
    pub fn with_files<I>(mut self, names: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<S>,
    {
        self.pad.content.set_files(names);
        self
    }

    /// The cells, to seed or to read.
    ///
    /// The popup's content is `pub` on `Popup`; this is the shorter path
    /// and the one an application uses — `picker.pad.content` reads as
    /// two pieces of plumbing and one widget.
    pub fn cells(&self) -> &Pad<KIND, N, S> {
        &self.pad.content
    }

    pub fn cells_mut(&mut self) -> &mut Pad<KIND, N, S> {
        &mut self.pad.content
    }

    /// Show the pad, without a press.
    ///
    /// For a demo or a test that wants the open state on screen —
    /// `Chooser::open` exists for the same reason (T27.9). Not a
    /// toggle: "open it" and "flip it" are different requests and a
    /// caller that wanted the first and got the second closed the thing
    /// it meant to show.
    pub fn open(&mut self) {
        self.pad.open = true;
    }

    pub fn is_open(&self) -> bool {
        self.pad.open
    }

    /// What the trigger reads — and what `ui.resolve` answers with, so a
    /// drive can assert the *value* rather than a pixel.
    ///
    /// **Not `as_str`**, the name a widget that holds text reads it by
    /// (M92/T92.99): a picker holds a colour, a date, a time or an index,
    /// and this formats one, so it answers an owned `String`.
    pub fn text(&self) -> String {
        let mut t = crate::StackText::<TRIGGER>::new();
        String::from(self.trigger_text(&mut t))
    }

    /// What the trigger reads, formatted into `buf` — or, for a file
    /// picker, the chosen name itself. [`text`](Self::text) without the
    /// `String`: paint draws the trigger every frame, and built one each
    /// time (M92/T92.72, R-g-widgets-6).
    fn trigger_text<'a>(&'a self, buf: &'a mut crate::StackText<TRIGGER>) -> &'a str {
        let c = &self.pad.content;
        match KIND {
            COLOR => {
                let s = SWATCHES[c.color.min(SWATCHES.len() - 1)];
                let _ = write!(buf, "#{:02x}{:02x}{:02x}", s.0, s.1, s.2);
            }
            DATE => {
                let _ = write!(buf, "{}-{:02}-{:02}", c.year, c.month, c.day);
            }
            TIME => {
                let _ = write!(buf, "{:02}:{:02}", c.hour, c.minute);
            }
            _ => return c.file_at(c.file),
        }
        buf.as_str()
    }
}

/// A picker's tables. **Not generic over the file list's capacity or
/// storage**: neither reaches a table, so every `Picker<KIND, N, S>`
/// publishes the one its kind has, read off the empty instantiation.
pub struct PickerTable<const KIND: u8>;

/// The tables as this wrapper builds them, padded; [`fulgurite::widget::Fitted`]
/// is what it publishes (M92/T92.91).
impl<const KIND: u8> fulgurite::widget::Padded for PickerTable<KIND> {
    const NODES: &'static [NodeDesc] = Self::ARRAY.split_at(Self::N).0;
    const SEEDS: &'static [Seed] = Self::SEED_ARRAY.split_at(Self::N).0;
}

impl<const KIND: u8> PickerTable<KIND> {
    const N: usize = 1 + 1 + <Popup<Pad<KIND, 0, &'static str>> as Widget>::NODE_COUNT;

    const ARRAY: [NodeDesc; MAX_PICKER_NODES] = {
        assert!(Self::N <= MAX_PICKER_NODES, "Picker exceeds MAX_PICKER_NODES");
        let mut t = [NodeDesc::EMPTY; MAX_PICKER_NODES];
        t[0] = NodeDesc::new(1, NO_PARENT, 0, 2, NodeDesc::CONTAINER);
        t[1] = NodeDesc::new(0, 0, 2, 0, NodeDesc::FOCUSABLE).with_id(PART_TRIGGER);
        fulgurite::widget::splice_child(&mut t, 2, <Popup<Pad<KIND, 0, &'static str>> as Widget>::SUB_TABLE, 0);
        t[2] = t[2].with_id(PART_POPUP);
        t[3] = t[3].with_id(PART_PAD);
        t
    };
    pub const SLICE: &'static [NodeDesc] = fulgurite::widget::Fitted::<Self>::NODES;

    const SEED_ARRAY: [Seed; MAX_PICKER_NODES] = {
        let mut s = [Seed::WIDGET; MAX_PICKER_NODES];
        s[0] = Seed::new(<Picker<KIND, 0, &'static str> as Widget>::KIND, <Picker<KIND, 0, &'static str> as Widget>::type_defaults, Fields::of(&[Fields::WIDTH, Fields::HEIGHT, Fields::VISIBLE]));
        // The trigger is painted by this widget, not by a child type —
        // so it seeds from the same defaults and reads the fields a
        // stylesheet can set on it.
        s[1] = Seed::new("picker-trigger", Picker::<KIND, 0, &'static str>::trigger_defaults, Fields::of(&[
                Fields::WIDTH,
                Fields::HEIGHT,
                Fields::PADDING,
                Fields::BACKGROUND,
                Fields::COLOR,
                Fields::FONT_SIZE,
                Fields::RADIUS,
                Fields::BORDER,
                Fields::BACKGROUND_FILL,
                Fields::VISIBLE,
                Fields::CURSOR,
                Fields::HOVER_DIM,
                Fields::PRESSED_DIM,
                Fields::TRANSITION,
            ])).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Text).background(fulgurite::style::Role::Raised).border(fulgurite::style::Role::Border));
        fulgurite::widget::splice_seeds(&mut s, 2, <Popup<Pad<KIND, 0, &'static str>> as Widget>::SEEDS);
        s
    };
    pub const SEED_SLICE: &'static [Seed] = fulgurite::widget::Fitted::<Self>::SEEDS;
}

// stack series: the `alloc` tier, which `fwq` (the leaf tier) cannot build; and what it holds is a fixed `Popup<Pad<..>>`, so no nest of it exists.
impl<const KIND: u8, const N: usize, S: TextStorage> Widget for Picker<KIND, N, S> {
    /// Every spliced child's, so a row template's names reach
    /// `include_lss!` through this widget (M91/T91.42).
    const ARENA_NAMES: fulgurite::widget::ArenaNames =
        fulgurite::widget::ArenaNames::union(&[<Popup<Pad<KIND, 0, &'static str>> as Widget>::ARENA_NAMES]);
    const NODE_COUNT: usize = PickerTable::<KIND>::N;
    const DEPTH: usize = 1 + <Popup<Pad<KIND, 0, &'static str>> as Widget>::DEPTH;
    const STACK: usize = ::fulgurite::desc::WRAPPER_STACK_BYTES + <Popup<Pad<KIND, 0, &'static str>> as Widget>::STACK;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] = PickerTable::<KIND>::SLICE;
    const KIND: &'static str = match KIND {
        COLOR => "colorpicker",
        DATE => "datepicker",
        TIME => "timepicker",
        _ => "filepicker",
    };
    const SEEDS: &'static [Seed] = PickerTable::<KIND>::SEED_SLICE;

    fn type_defaults() -> Style {
        Style { width: Length::Shrink, height: Length::Shrink, ..Style::default() }
    }
}

impl<const KIND: u8, const N: usize, S: TextStorage> Picker<KIND, N, S> {
    /// The trigger's own defaults: a bordered field, which is what
    /// T27.1's stroked rect was built for and what makes these four
    /// read as *inputs* rather than as buttons.
    pub fn trigger_defaults() -> Style {
        Style {
            width: Length::Fixed(160.0),
            height: Length::Fixed(34.0),
            padding: Edges::all(8.0),
            background: Color(0xff, 0xff, 0xff, 0xff),
            color: Color(0x1f, 0x29, 0x37, 0xff),
            border_width: 1,
            border_color: Color(0xcb, 0xd2, 0xdb, 0xff),
            font_size: 14.0,
            radius: 8.0,
            // A control that opens something says so (M57/B16).
            cursor: fulgurite::style::Cursor::Pointer,
            hover_dim: 0.04,
            pressed_dim: 0.10,
            ..Style::default()
        }
    }
}

impl<const KIND: u8, const N: usize, S: TextStorage> Node for Picker<KIND, N, S> {
    fulgurite::node_count!();
    fn kind_name(&self) -> &'static str {
        <Self as Widget>::KIND
    }

    /// Arrows walk the grid (M44/T44.10), so they never move focus off
    /// the trigger — which is this node: `node(1)` answers `self`.
    fn owns_arrows(&self) -> bool {
        true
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
        // **The pad's choice is taken here**, where `&mut self` and the
        // state array are both in hand — `on_event` reaches only the
        // node that was hit, and the node hit inside an open popup is
        // the *pad*. `Chooser` takes `OptionList`'s the same way and for
        // the same reason (T27.9).
        if self.pad.content.take_picked() {
            self.pad.open = false;
        }
        // A closed pad forgets its lit cell, so the keyboard starts from
        // the selection when it opens again (M44/T44.10).
        if !self.pad.open {
            self.pad.content.hot = None;
        }
        // **Inside its own box** — M97/T97.5, R-k-close-7, M57/B26's rule:
        // the trigger (a filling field) was resolved against `limits`, so
        // a `Fixed(45)` picker in a 90 px column held a 90 px trigger.
        let own = fulgurite::ops::within_own_size(limits, &me);
        let t = fulgurite::ops::resolve_self(
            own,
            &style[i + Self::TRIGGER],
            Size { w: 0.0, h: 0.0 },
        );
        fulgurite::ops::record_painted(
            st,
            i + Self::TRIGGER,
            own,
            t,
            &style[i + Self::TRIGGER],
        );
        self.trigger = t;
        self.line_h = cx.text.line_height(style[i + Self::TRIGGER].font_size);
        // Flipping above clears the trigger (M57/A18).
        // The anchor is a gap under the trigger, so flipping crosses that
        // gap, the trigger, and a gap above it — as `Tooltip` does.
        self.pad.above_by = t.h + 2.0 * Self::GAP;
        self.pad.layout(cx, limits, style, st, i + Self::POPUP);
        let s = fulgurite::ops::resolve_self(limits, &me, t);
        fulgurite::ops::record_painted(st, i, limits, s, &me)
    }

    fn place(&mut self, origin: Point, style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = origin;
        st[i + Self::TRIGGER].pos = origin;
        self.pad.place(
            Point { x: origin.x, y: origin.y + st[i + Self::TRIGGER].size.h + Self::GAP },
            style,
            st,
            i + Self::POPUP,
        );
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i + Self::TRIGGER];
        let r = fulgurite::ops::rect_of(s);
        if r[2] > r[0] && r[3] > r[1] {
            fulgurite::ops::fill(st, i + Self::TRIGGER, out);
            out.rounded_rect(r, s.bg, s.radius);
            fulgurite::ops::border(st, i + Self::TRIGGER, out);
            let mut x = r[0] + s.pad.0;
            if KIND == COLOR {
                // The swatch *is* the value; the hex is the label.
                let c = fulgurite::ops::shown(s, SWATCHES[self.pad.content.color.min(SWATCHES.len() - 1)]);
                let mid = (r[1] + r[3]) / 2.0;
                out.rounded_rect([x, mid - 8.0, x + 16.0, mid + 8.0], c, 4.0);
                x += 24.0;
            }
            // Centred on the line box, as a button centres its label —
            // the renderer puts the capitals in its middle (M57/B19: it
            // was placed from a 0.6 em guess and sat high).
            let mut buf = crate::StackText::<TRIGGER>::new();
            let text = self.trigger_text(&mut buf);
            let y = (r[1] + r[3] - self.line_h) / 2.0;
            let chev = 16.0;
            out.text_weighted([x, y, r[2] - s.pad.2 - chev, y + self.line_h], text, s.font_size, s.font_weight, s.fg);
            // A chevron: this opens (M57/B16).
            let (cx, cy, d) = (r[2] - s.pad.2 - chev / 2.0, (r[1] + r[3]) / 2.0, 3.5);
            out.line(Point { x: cx - d, y: cy - d / 2.0 }, Point { x: cx, y: cy + d / 2.0 }, 1.5, s.fg);
            out.line(Point { x: cx, y: cy + d / 2.0 }, Point { x: cx + d, y: cy - d / 2.0 }, 1.5, s.fg);
        }
        fulgurite::ops::paint_child(&self.pad, st, i + Self::POPUP, out);
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<fulgurite::Hit> {
        // The open pad first: it is an overlay, and it is above the
        // trigger it hangs from.
        if let Some(h) = self.pad.hit(st, i + Self::POPUP, x, y) {
            return Some(h);
        }
        if fulgurite::hit::contains(&st[i + Self::TRIGGER], x, y) {
            let s = &st[i + Self::TRIGGER];
            return Some(fulgurite::Hit {
                node: (i + Self::TRIGGER) as u32,
                inner: None,
                local: Point { x: x - s.pos.x, y: y - s.pos.y },
            });
        }
        None
    }

    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        match ev {
            // A screen reader's open and close (M54/T54.4).
            Event::Action { action: fulgurite::Action::Expand, .. } => {
                let was = self.pad.open;
                self.pad.open = true;
                !was
            }
            Event::Action { action: fulgurite::Action::Collapse, .. } => {
                let was = self.pad.open;
                self.pad.open = false;
                was
            }
            Event::Key { key: Key::Escape, down: true } if self.pad.open => {
                self.pad.open = false;
                true
            }
            // **The keyboard walks the open grid** (M44/T44.10). The pad
            // is drawn, not focused; the trigger — this node — keeps
            // focus, so its keys go to the pad: arrows light a cell, and
            // Enter or Space chooses the lit one. With nothing lit, Enter
            // still opens and closes, as a click does.
            Event::Key {
                key: k @ (Key::Left | Key::Right | Key::Up | Key::Down | Key::Home | Key::End | Key::PageUp | Key::PageDown),
                down: true,
            } if self.pad.open => self.pad.content.key(*k),
            Event::Key { key: k @ (Key::Enter | Key::Space), down: true }
                if self.pad.open && self.pad.content.hot().is_some() =>
            {
                self.pad.content.key(*k)
            }
            // Down on a closed picker opens it, as every dropdown does.
            Event::Key { key: Key::Down, down: true } => {
                self.pad.open = true;
                true
            }
            // **Only the trigger toggles** — M57/B16. A press on the pad's
            // own padding or its weekday strip is declined by the pad and
            // bubbled here, and this flipped `open` for any release: the
            // popup closed under a press inside it. The trigger is this
            // node's own index (`node(1)` is `self`), so a release aimed
            // at it arrives with `node == target`; one bubbled up from the
            // pad does not.
            // pointer-cancel: the release toggles and the press holds
            // nothing, so a cancel has nothing to undo (M96/T96.4).
            Event::PointerUp { .. } | Event::Key { key: Key::Enter | Key::Space, down: true }
                if cx.target != cx.node =>
            {
                false
            }
            // **A press on the trigger opens it; a press anywhere else
            // does not reach here.** `dispatch_overlaid` consumes a
            // press that misses every open overlay — so this arm cannot
            // re-open what that press just closed, which is the
            // second-press-closes behaviour a dropdown needs and the one
            // `Chooser` had to reach for focus to get (T27.9).
            Event::PointerUp { .. } | Event::Key { key: Key::Enter | Key::Space, down: true } => {
                self.pad.open = !self.pad.open;
                true
            }
            _ => false,
        }
    }

    /// `:expanded` while its pad is open, `:collapsed` while it is not
    /// (M62/T62.7b) — what `observe` publishes as `expanded`. **Its trigger
    /// answers the same**: `node(1)` is the picker itself, which draws it.
    fn style_state(&self) -> fulgurite::style::StateSet {
        fulgurite::style::StateSet::expanded(self.pad.open)
    }

    fn node(&self, k: usize) -> &dyn Node {
        match k {
            0 | 1 => self,
            _ => self.pad.node(k - Self::POPUP),
        }
    }

    fn node_mut(&mut self, k: usize) -> &mut dyn Node {
        match k {
            0 | 1 => self,
            _ => self.pad.node_mut(k - Self::POPUP),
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
        node.set_role(fulgurite::observe::accesskit::Role::ComboBox);
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        node.set_value(self.text());
        // From `style_state` (M62/T62.7b).
        fulgurite::observe::publish_style_state(node, self.style_state());
        node.add_action(if self.pad.open { fulgurite::observe::accesskit::Action::Collapse } else { fulgurite::observe::accesskit::Action::Expand });
    }
    }
}

impl<const KIND: u8, const N: usize, S: TextStorage, A> fulgurite::event::Handlers<A> for Picker<KIND, N, S> {
    fn handler(&self, _sel: fulgurite::event::NodeSel) -> Option<fn(&mut A, &EventCtx)> {
        None
    }
}

/// A pad carries no handler of its own, like the picker around it. It had
/// no `Handlers` impl at all, so a `Pad` — which this crate exports —
/// could not be placed in an application's tree: found when the role
/// table's catalogue became one (M54/T54.4).
impl<const KIND: u8, const N: usize, S: TextStorage, A> fulgurite::event::Handlers<A> for Pad<KIND, N, S> {
    fn handler(&self, _sel: fulgurite::event::NodeSel) -> Option<fn(&mut A, &EventCtx)> {
        None
    }
}

/// A grid of swatches.
pub type ColorPicker = Picker<COLOR, 0>;
/// A month, with `<` and `>`.
pub type DatePicker = Picker<DATE, 0>;
/// Hours over five-minute marks.
///
/// **One grid, not two lists.** A clock is an hour list and a minute list;
/// putting both in one popup of cells — twenty-four hours, then twelve
/// five-minute marks — makes it one hit test instead of two. The seam
/// painted between them is what keeps it reading as two.
pub type TimePicker = Picker<TIME, 0>;
/// A list of names the application supplies.
///
/// **It reads no directory.** The names are handed to it
/// (`Picker::with_files`, `Pad::set_files`), because a file list belongs
/// to whatever read the directory.
///
/// **`N` is how many names it holds, and `S` what holds them**
/// (M92/T92.92): `FilePicker<8>` lists eight `&'static str`, and
/// `FilePicker<256, String>` lists names read at run time, which the
/// `&'static str` it used to demand could not without a leak. Neither
/// has a default capacity, and names beyond `N` are counted
/// (`Pad::dropped`, lint `W1013`).
pub type FilePicker<const N: usize, S = &'static str> = Picker<FILE, N, S>;

impl<const KIND: u8, const N: usize, S: TextStorage> Picker<KIND, N, S> {
    /// Name this control for a screen reader (M54/T54.3). A no-op in a build without `a11y`, which
    /// carries no name. Its pad of cells, a grid, takes the same name
    /// (M98/T98.19, Q8): a grid with no name is announced as "grid" alone.
    pub fn set_label(&mut self, label: impl Into<fulgurite::widget::SpokenName>) {
        let label: fulgurite::widget::SpokenName = label.into();
        self.label = label.clone();
        self.pad.content.set_label(label.clone());
    }

    /// The name [`set_label`](Self::set_label) wrote. Empty when
    /// nothing did, and in a build without the core's `a11y`, which
    /// stores none (M92/T92.23, R-g-widgets-8).
    pub fn label(&self) -> &str {
        self.label.get()
    }
}
