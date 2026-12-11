//! A multi-line text area — plan M11/T11.3.
//!
//! # Why a separate type, and what that revises
//!
//! `docs/text-and-scrolling-decisions.md` B7 decided "no multi-line in
//! the first cut" and said the mechanism would be **one widget type
//! with a `wrap` field reserved**. M9 shipped [`TextInput`](crate::input::TextInput) with no such
//! field — an unused field is a claim the code has not earned — and this
//! is the other half of that: multi-line is a **separate widget**.
//!
//! The reason is not taste. Look at what actually differs:
//! [`TextInput`](crate::input::TextInput) shapes against an *unbounded* width because it must not
//! wrap, scrolls **horizontally** to keep the caret visible, and moves
//! the caret by byte boundaries. This shapes against the box, scrolls
//! **vertically**, and moves the caret up and down *geometrically* —
//! "the cluster on the previous line nearest my x" is not a byte step at
//! all. A `wrap: bool` would branch `layout`, `paint` and every caret
//! method, and the two caret models would live in one type pretending to
//! be one thing.
//!
//! What *is* shared is shared properly: the storage and every edit go
//! through [`TextBuffer`], so `insert_str` and `remove_range` are
//! written once.
//!
//! # The size it is built for
//!
//! A note, a message, a form's comment box — not a document editor.
//! Every edit reshapes the whole value, which is linear in its length:
//! about 0.06 ms at 1 KB, 5 ms at 100 KB and 82 ms at 1 MB with the
//! system face (`docs/results-text.md` T45.10, `--bin textarea`). Until
//! M45/T45.10 it was quadratic, 35 ms at 100 KB. Past a few hundred KB a
//! keystroke misses a frame; a paragraph cache is what would change that,
//! and nothing here has one.
//!
//! # Bidirectional text
//!
//! Each paragraph runs the way its first strong character does, and every
//! wrapped line of it is laid out at that level: the carets, the
//! selection and a click from the document's clusters, and paint because
//! each painted line carries its paragraph's direction in
//! [`fulgurite::style::TextLook::base`] (M100/T100.1, R-o-widgets-text-1).
//! A neutral at a line's edge, or an isolate left open across a break, is
//! resolved by paint against the line alone, a recorded limit
//! (`docs/results-text.md`, M100/T100.1).
//!
//! # Keys and clicks
//!
//! Selection (M14/T14.4) and composition (M14/T14.8) work as in the
//! single-line field; this header said neither existed until M45/T45.6.
//!
//! | input | effect |
//! |---|---|
//! | Left, Right | one grapheme (M45/T45.5) |
//! | word modifier + Left, Right | to the start of the word, to the end of the next (M45/T45.6) |
//! | Up, Down | the nearest cluster on the line above or below |
//! | Home, End | to the ends of the visual line (M45/T45.6) |
//! | jump modifier + Home, End | to the ends of the text (M45/T45.6) |
//! | PageUp, PageDown | up or down by the lines the box shows (M95/T95.4) |
//! | Shift + any of the above | extends the selection |
//! | Enter | a line break |
//! | Ctrl+A, Cmd+A | selects everything |
//! | a double click | selects the word under it (M45/T45.6) |
//! | a triple click | selects the `\n`-delimited line, without its break |
//! | the wheel | scrolls the view; the next edit or caret move brings the caret back (M94/T94.20, R-h-text-5) |
//!
//! Home, End, PageUp and PageDown are consumed even where they move
//! nothing, so none of them scrolls an enclosing `ScrollView`
//! (M95/T95.4, R-i-critic-1).
//!
//! The word modifier is Ctrl and the jump modifier Ctrl too, except on
//! macOS, where they are Alt and Cmd. A triple click takes the logical
//! line and Home and End the visual one, which is what desktop editors do.
//!
//! **Most of the table is the `editing` feature's**, as `TextInput`'s is
//! (M92/T92.45, R-g-close-50; T92.44 did the field), and `alloc` and
//! `std` imply it. Without it, the leaf tier, a text area keeps typing,
//! Enter, Backspace, Delete, Left and Right by grapheme, Up and Down,
//! Escape, the wheel, and a press and a drag; the word modifier is ignored, Shift
//! extends nothing, Home, End, PageUp, PageDown and Ctrl+A are not
//! consumed, a double or triple click is a press, and it takes no paste and offers no selection
//! to copy. A leaf tree with one links none of the word functions
//! (`docs/results-embedded.md`, "What a small tree pays for").

// `alloc`, not the std prelude: this crate is `no_std` when the
// `std` feature is off (M13/T13.1), and absent entirely without the
// `alloc` feature (T13.4).
// Only the accesskit `extra` arg needs it, and that is observe-gated.

use fulgurite::cx::{Cluster, LayoutCx};
use fulgurite::desc::{NodeDesc, NodeState, NO_PARENT};
use fulgurite::display::Painter;
use fulgurite::event::{Event, EventCtx, Key};
use crate::input::extends;
use fulgurite::hit::Hit;
use fulgurite::ops::{rect_of, resolve_self};
use fulgurite::style::{Seed, Style};
use fulgurite::text::{ClusterBuf, TextBuffer};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, Point, Size};

/// A wrapping, editable, multi-line text box.
pub struct TextArea<S: TextBuffer = fulgurite::text::DefaultTextStorage> {
    text: S,
    pub(crate) caret: usize,
    /// The provisional text an input method is composing, as a byte
    /// range into `text` (M14/T14.8).
    ///
    /// The text *is* in the buffer, so it measures, positions and
    /// scrolls like any other; what makes it provisional is that the
    /// next `Preedit` replaces exactly this range.
    preedit: Option<core::ops::Range<usize>>,
    /// The fixed end of a selection, if there is one (M14/T14.4).
    /// Same model as `TextInput`'s, so the two widgets cannot drift.
    anchor: Option<usize>,
    /// Vertical offset in logical px so the caret stays visible (B5,
    /// one dimension over from `TextInput`'s horizontal one), or where
    /// the wheel put it.
    scroll: f32,
    /// **The wheel moved the view off the caret** (R-h-text-5). `layout`
    /// brings the caret into view on every pass, which would undo any
    /// wheel on the next frame; while this is set it only clamps, and the
    /// next edit, caret move or composition clears it, so typing brings
    /// the caret back as it always did.
    wheeled: bool,
    /// The inner height `layout` resolved, which the wheel clamps
    /// against: `on_event` sees no limits.
    view_h: f32,
    /// What a screen reader announces this field as — M54/T54.3's
    /// `label`, which every single-line field had and this one did not
    /// (R-h-text-7): every multi-line field, the editor's input among
    /// them, was an unnamed `MultilineTextInput`. Empty by default, and
    /// an empty one is not published.
    ///
    /// **Only with `a11y`**: zero bytes in a build nobody can read aloud.
    /// Write it through `set_label`, which every build has.
    label: fulgurite::widget::SpokenName,
    clusters: S::Clusters,
    /// Where `layout` rebuilds `clusters` line by line, when the measurer
    /// says the document and its lines may lay out differently
    /// (M91/T91.28, [`TextMeasure::lines_differ`]). **Empty between
    /// layouts** since M92/T92.70 (R-g-text-9, R-g-widgets-10): it was the
    /// storage's own cluster type, swapped in and kept warm, so a mixed
    /// document under `Shaping::Complex` held two buffers of clusters and
    /// an inline text area carried a second array the default measurer
    /// never fills. It is [`TextBuffer::Scratch`] now, copied into
    /// `clusters` and freed, and zero bytes on the inline tier
    /// (`docs/results-text.md`, "a large document's bookkeeping").
    ///
    /// [`TextMeasure::lines_differ`]: fulgurite::TextMeasure::lines_differ
    /// [`TextBuffer::Scratch`]: fulgurite::text::TextBuffer::Scratch
    relined: S::Scratch,
    /// **Where each line's last character ends** — M96/T96.15
    /// (R-j-text-2): one entry per line, `caret::spans`' `ends`. A
    /// cluster carries only its leading edge, and the last one on a
    /// soft-wrapped line has its successor on the next line, so without
    /// this the last letter of every wrapped line was never tinted nor
    /// underlined while composing. `Selectable::line_ends`' twin, built
    /// the same way when the text is shaped.
    #[cfg(feature = "alloc")]
    line_ends: alloc::vec::Vec<f32>,
    /// **The right-to-left paragraphs, by the byte that ends each** (its
    /// `'\n'`, or the text's length) — M100/T100.1
    /// (`docs/plan-review-fixes-fc924cb5.md`, R-o-widgets-text-1, Q8 (a)),
    /// rising. Read from the document's own clusters before `reline`
    /// replaces any line's: a paragraph's separator, and the text's end,
    /// sit at the paragraph's level (UAX #9 L1), so their `rtl` is the
    /// paragraph's direction. `paint_lines` hands each line's paragraph
    /// direction to paint in [`fulgurite::style::TextLook::base`], so a
    /// renderer shaping the line alone reorders it as the clusters were;
    /// it took the line's own first strong character, and an English
    /// paragraph wrapping onto a Hebrew word painted that line right to
    /// left under carets laid out left to right. Empty, and never
    /// allocated, when no paragraph runs right to left. **Without an
    /// allocator** paint is told nothing and a line keeps its own
    /// direction: no measurer that shapes bidi text exists below `std`.
    #[cfg(feature = "alloc")]
    rtl_paras: alloc::vec::Vec<u32>,
    /// The measurer's layout buffers for this text, **held only while the
    /// area is focused** — M100/T100.28, T98.30's option C
    /// (`docs/results-costs-m98c.md`; `docs/plan-review-fixes-fc924cb5.md`
    /// Q10 (a)). A measurer keeps no layout past its own bound (the
    /// shell's `ShapeScratch::KEEP_GLYPHS`), so a large document laid out
    /// again on every keystroke grew a fresh one each time: 25
    /// allocations a keystroke for 62 KB, the largest 4 MiB
    /// (`tests/textarea_lent.rs`). Lent here
    /// ([`TextMeasure::shape_lent`]), the buffers grow once and are reused;
    /// they are released when focus leaves (`Event::Focus`, which every
    /// focus path delivers since M94), so one area at a time holds them,
    /// and an unfocused area keeps one buffer of clusters
    /// (`tests/font_heap.rs`).
    ///
    /// [`TextMeasure::shape_lent`]: fulgurite::TextMeasure::shape_lent
    #[cfg(feature = "alloc")]
    lent: fulgurite::cx::LentLayout,
    /// **Where the last character a full cluster store kept ends**, and
    /// its line — M96/T96.15 (R-j-text-2), on the tier with no
    /// allocator: a full `InlineClusters<N>` refused the end cluster, so
    /// the text's last character had no trailing edge (M91's R-l-4, which
    /// `TextInput` answers with its run's width). `None` when the store
    /// was not cut short. **A soft-wrapped line's end is not kept on this
    /// tier**: there is no allocator to hold one per line, so its last
    /// letter stays untinted there; with `alloc`, `line_ends` holds them.
    #[cfg(not(feature = "alloc"))]
    cut_end: Option<(fulgurite::cx::LineIx, f32)>,
    /// What `clusters` was shaped from: the text's length beside the
    /// [`MeasureKey`](fulgurite::text::MeasureKey) every text memo
    /// builds (M45/T45.2), with the *inner* width as its limit — a text
    /// area wraps, so unlike `TextInput`'s the width stays in. The inner
    /// width and not the node's: padding is not in the key, and the
    /// paragraph wraps at what is left inside it.
    shaped_key: Option<(fulgurite::text::MeasureKey, u32)>,
    /// The height that shaping returned, cached with the key that
    /// produced it (M26/T26.7). `TextInput` keeps the width; a text
    /// area wraps, so what it needs back is the height.
    shaped_h: f32,
    /// One line's height: the measurer's spacing, or the pitch when
    /// `Style::line_height` is set (M80/T80.2). Every row this widget
    /// places — a painted line, the caret, the selection, a click — is
    /// at its index times this.
    line_h: f32,
    /// The font size the last layout shaped at — M96/T96.15 (R-j-text-3):
    /// with no clusters (the `BlockMetrics` stand-in), a press and a
    /// selection find a character at half of it a column, which is where
    /// the block canvas draws it. Paint has its own font size; a press
    /// does not.
    px: f32,
    pad: (f32, f32),
    /// The caret's colour; the text colour when `None` — M25/T25.10.
    pub caret_color: Option<fulgurite::display::Color>,
    /// The selection highlight's colour — M25/T25.10; the palette's
    /// `selection` role when `None` (M64/T64.12; it was
    /// `input::selection_tint` of the text colour).
    pub selection_color: Option<fulgurite::display::Color>,
    /// The palette's selection role, as the last layout read it
    /// (M64/T64.12): what the highlight is when `selection_color` is
    /// `None`. Read at layout because paint has no palette; a palette swap
    /// re-lays the whole tree (`Host::set_palette`), so it follows.
    theme_selection: fulgurite::display::Color,
}

/// The width a `TextArea` shapes its paragraph at: its **own** resolved
/// width, less its padding — M91/T91.82 (R-close-4).
///
/// It was `limits.max_w`, the width it was *offered*. A `Fixed` width
/// below the offer then wrapped the paragraph at the offer while paint
/// drew it at the fixed width, cut at the box: a 200 px area in a 400 px
/// offer kept `LATIN` on one line and put the end caret at x 393
/// (`crates/fulgurite-shell/tests/ime_area.rs`,
/// `a_fixed_width_area_wraps_at_its_own_width`). Resolving with the offer
/// as the content width gives the same answer as before for `Shrink` and
/// `Fill` (the offer, clamped), and the fixed width for `Fixed`; an
/// unbounded offer stays unbounded, as it was.
fn own_inner_w(limits: Constraints, me: &Style) -> f32 {
    let own = resolve_self(limits, me, Size { w: limits.max_w, h: 0.0 }).w;
    (own - me.padding.horizontal()).max(0.0)
}

impl<S: TextBuffer> Default for TextArea<S> {
    fn default() -> Self {
        TextArea {
            text: S::default(),
            caret: 0,
            anchor: None,
            preedit: None,
            scroll: 0.0,
            wheeled: false,
            view_h: 0.0,
            label: fulgurite::widget::SpokenName::NONE,
            clusters: S::Clusters::default(),
            relined: S::Scratch::default(),
            #[cfg(feature = "alloc")]
            line_ends: alloc::vec::Vec::new(),
            #[cfg(feature = "alloc")]
            rtl_paras: alloc::vec::Vec::new(),
            #[cfg(feature = "alloc")]
            lent: fulgurite::cx::LentLayout::new(),
            #[cfg(not(feature = "alloc"))]
            cut_end: None,
            shaped_key: None,
            shaped_h: 0.0,
            line_h: 0.0,
            px: 0.0,
            pad: (0.0, 0.0),
            caret_color: None,
            selection_color: None,
            theme_selection: fulgurite::style::Palette::LIGHT.selection,
        }
    }
}

impl<S: TextBuffer> TextArea<S> {
    pub fn new(text: &str) -> Self {
        let mut t = TextArea::default();
        t.set_str(text);
        t
    }

    pub fn as_str(&self) -> &str {
        self.text.as_ref()
    }

    pub fn caret(&self) -> usize {
        self.caret
    }

    /// Which visual line the caret is on, from the last shaping.
    pub fn caret_line(&self) -> fulgurite::cx::LineIx {
        self.cluster_at(self.caret).map(|c| c.line).unwrap_or(0)
    }

    /// Replace the text, with the caret at its end.
    ///
    /// **Drops the selection's anchor and any composition in progress**,
    /// which are byte ranges into the old text (R-widgets-text-2 and
    /// R-widgets-text-1, `docs/results-review-26ff183.md`). Kept, either
    /// named a range past the new text's end, and the next keystroke or
    /// `Preedit` panicked removing it.
    ///
    /// **Keeps each line break as `'\n'`** (M98/R-m-close-4), as typing and paste do, so
    /// the field's line helpers and every measurer read the same lines;
    /// any other character is kept as given.
    pub fn set_str(&mut self, s: &str) -> bool {
        // The line breaks the field keeps (M98/R-m-close-4).
        let kept = crate::edit::line_breaks(s, true);
        let s: &str = &kept;
        let changed = self.text.as_ref() != s;
        self.text.set_from_str(s);
        self.caret = self.text.as_ref().len();
        self.anchor = None;
        self.preedit = None;
        self.shaped_key = None;
        self.wheeled = false;
        changed
    }

    /// Insert at the caret (B3: methods, never a raw `&mut`).
    ///
    /// Keeps each line break as `'\n'`, as [`Self::set_str`] does.
    pub fn insert(&mut self, s: &str) -> bool {
        self.inserted(s).is_some()
    }

    /// [`Self::insert`], answering where the inserted text ends (`None`
    /// when nothing was inserted) — M100/T100.6. The caret may be past it:
    /// it is on the first grapheme boundary at or after it.
    fn inserted(&mut self, s: &str) -> Option<usize> {
        // The line breaks the field keeps (M98/R-m-close-4).
        let kept = crate::edit::line_breaks(s, true);
        let s: &str = &kept;
        if s.is_empty() {
            return None;
        }
        self.commit_preedit();
        // **All or nothing** (M95/T95.5, R-i-close-4): a bounded storage
        // that would refuse `s` keeps the selection it would replace.
        if !self.fits(s) {
            return None;
        }
        self.delete_selection();
        // The caret advances only if the storage took the text. A
        // bounded storage can refuse, and advancing anyway would put
        // the caret past the end (M13/T13.5).
        if !self.text.insert_str(self.caret, s) {
            return None;
        }
        // **On a grapheme boundary** (M100/T100.6, R-o-widgets-text-4):
        // text that joins the cluster after it (an `e` before a lone
        // U+0301, 🇳 before 🇴) ends inside that cluster, and a caret left
        // there split it on the next keystroke. The caret steps to the
        // first boundary at or after the inserted text, as the field's
        // doc says every path does; the inserted range itself is
        // `inserted`'s answer, which a composition records.
        let end = self.caret + s.len();
        self.caret = crate::edit::ceil_boundary(self.as_str(), end);
        self.shaped_key = None;
        self.wheeled = false;
        Some(end)
    }

    /// Whether the storage takes `s` once the selection it would replace
    /// is gone — M95/T95.5 (R-i-close-4). Asked **before** the selection
    /// is deleted, so a refused edit changes nothing.
    fn fits(&self, s: &str) -> bool {
        let freed = self.selection().map_or(0, |r| r.len());
        s.len() <= self.text.room().saturating_add(freed)
    }

    /// Paste `text` as one edit — M45/T45.7. Line endings are normalised
    /// (`\r\n` and a lone `\r` become `\n`) and kept; every other
    /// control character is dropped; the rest goes through
    /// [`TextArea::insert`], the path typing takes. Returns the characters
    /// kept, a newline counting as one.
    pub fn paste(&mut self, text: &str) -> usize {
        let kept = crate::edit::printable(text, true);
        let n = kept.chars().count();
        if n > 0 && self.insert(&kept) {
            n
        } else {
            0
        }
    }

    /// The selected byte range, ordered, or `None`.
    pub fn selection(&self) -> Option<core::ops::Range<usize>> {
        let a = self.anchor?;
        let (lo, hi) = if a <= self.caret { (a, self.caret) } else { (self.caret, a) };
        (lo < hi).then_some(lo..hi)
    }

    /// The selected text, or `None`.
    pub fn selected_str(&self) -> Option<&str> {
        self.text.as_ref().get(self.selection()?)
    }

    /// Select everything. Returns whether there was anything to select.
    ///
    /// **Commits a composition in progress first** (M94/T94.2,
    /// R-h-text-1), as every caret move does ([`Self::commit_preedit`]).
    pub fn select_all(&mut self) -> bool {
        self.commit_preedit();
        let end = self.text.as_ref().len();
        if end == 0 {
            return false;
        }
        self.anchor = Some(0);
        self.caret = end;
        true
    }

    /// Drop the selection, keeping the caret.
    pub fn clear_selection(&mut self) -> bool {
        self.anchor.take().is_some()
    }

    /// Delete the selection if there is one; returns whether it did.
    pub fn delete_selection(&mut self) -> bool {
        self.commit_preedit();
        let Some(r) = self.selection() else {
            self.anchor = None;
            return false;
        };
        self.text.remove_range(r.clone());
        self.caret = r.start;
        self.anchor = None;
        self.shaped_key = None;
        true
    }

    /// The provisional range, if a composition is in progress.
    pub fn preedit(&self) -> Option<core::ops::Range<usize>> {
        self.preedit.clone()
    }

    /// **Commit a composition in progress**: keep its provisional text as
    /// typed text and drop the range. Returns whether one was live.
    ///
    /// Every keyboard edit -- [`Self::insert`], [`Self::backspace`],
    /// [`Self::delete`], [`Self::delete_selection`] -- calls this first
    /// (M91/T91.9, `docs/plan-review-fixes-26ff183.md` D1: the user saw the
    /// text). Without it an edit moved the text under a live range:
    /// Backspace three times after `Preedit("abc")` left 11..14 in an
    /// 11-byte text, and the next composition step panicked removing it.
    /// Focus loss commits the same way (T91.27), and so do every caret
    /// move, [`Self::select_all`] and a press (M94/T94.2, R-h-text-1).
    pub fn commit_preedit(&mut self) -> bool {
        self.preedit.take().is_some()
    }

    /// Apply one composition step (T14.8).
    ///
    /// Returns whether anything changed. A bounded storage may
    /// **refuse** the provisional text, which is the T13.5 bug in a new
    /// place: the range is recorded from what the buffer actually took,
    /// not from what was offered, so a refused preedit leaves no range
    /// pointing past the end.
    pub fn compose(&mut self, c: fulgurite::event::Composition<'_>) -> bool {
        // Whatever was provisional goes first, in every arm: a preedit
        // replaces it, a commit supersedes it, a cancel drops it.
        let had = self.preedit.take();
        if let Some(r) = had.clone() {
            self.text.remove_range(r.clone());
            self.caret = r.start;
            // And the anchor: `TextInput::compose`'s rule (M94/T94.2,
            // R-h-text-1).
            self.anchor = None;
        }
        let (text, cursor) = match c {
            fulgurite::event::Composition::Cancel => {
                if had.is_some() {
                    self.shaped_key = None;
                }
                return had.is_some();
            }
            fulgurite::event::Composition::Preedit(t, cursor) => (t, cursor),
            fulgurite::event::Composition::Commit(t) => (t, None),
        };
        // **The filter a paste applies** — M97/T97.3, R-k-close-2:
        // printable characters and line breaks. An input method's tab
        // reached the value, which typing and paste keep out.
        let kept = crate::edit::printable(text, true);
        let text: &str = &kept;
        if text.is_empty() {
            if had.is_some() {
                self.shaped_key = None;
            }
            return had.is_some();
        }
        // **The range starts where the selection did** (M95/T95.0,
        // R-i-text-1): `insert` deletes a selection before it writes, and
        // that moves the caret to the selection's start. Read before the
        // delete, a caret at the selection's end -- Ctrl+A, Shift+Right --
        // recorded 11..1 over select-all of "hello world", and the next
        // step panicked removing it. So the delete goes first, here --
        // and only once the text is known to fit (R-i-close-4), or a
        // refused composition would have deleted the selection.
        if !self.fits(text) {
            return had.is_some();
        }
        self.delete_selection();
        let at = self.caret;
        let Some(end) = self.inserted(text) else {
            // The storage refused. No range is recorded, so nothing
            // points past the end.
            return had.is_some();
        };
        if matches!(c, fulgurite::event::Composition::Preedit(..)) {
            // **Exactly the bytes the buffer took** (M100/T100.6): the
            // next composition removes this range, so a range snapped to
            // the caret's boundary would delete the 🇴 a composed 🇳
            // merged with. Only the caret snaps.
            self.preedit = Some(at..end);
            // **The caret sits at the input method's cursor** (M100/
            // T100.31): `TextInput::compose`'s rule.
            if cursor.is_some() {
                let s = self.as_str();
                let off = fulgurite::event::Composition::preedit_caret(cursor, end - at, |b| {
                    crate::edit::is_boundary(s, at + b)
                });
                self.caret = at + off;
            }
        }
        true
    }

    /// Extend or collapse after a caret move. See `TextInput::moved`.
    /// Returns whether a selection was dropped (M45/T45.6).
    ///
    /// **A move commits a composition in progress** (M94/T94.2,
    /// R-h-text-1), as an edit does: the caret it moved is where the next
    /// step lands, and a live range left behind it was removed by that
    /// step with an anchor past the shortened text.
    fn moved(&mut self, extend: bool, from: usize) -> bool {
        self.commit_preedit();
        if extend {
            self.anchor.get_or_insert(from);
            false
        } else {
            self.selection().is_some() & self.anchor.take().is_some()
        }
    }

    pub fn backspace(&mut self) -> bool {
        self.commit_preedit();
        if self.delete_selection() {
            return true;
        }
        let Some(prev) = self.prev_boundary(self.caret) else { return false };
        self.text.remove_range(prev..self.caret);
        self.caret = prev;
        self.shaped_key = None;
        true
    }

    pub fn delete(&mut self) -> bool {
        self.commit_preedit();
        if self.delete_selection() {
            return true;
        }
        let Some(next) = self.next_boundary(self.caret) else { return false };
        self.text.remove_range(self.caret..next);
        self.shaped_key = None;
        true
    }

    /// The grapheme boundary before `at` — `crate::edit`, which
    /// `TextInput` steps by too (M45/T45.5).
    fn prev_boundary(&self, at: usize) -> Option<usize> {
        crate::edit::prev_boundary(self.text.as_ref(), at)
    }

    fn next_boundary(&self, at: usize) -> Option<usize> {
        crate::edit::next_boundary(self.text.as_ref(), at)
    }

    /// The cluster that places offset `byte` — **looked up exactly**
    /// (M81/T81.5, [`crate::caret::at`]): the last cluster with that byte,
    /// so a direction change's offset is placed at what follows it and the
    /// text's end at the paragraph direction's end. It was the first with
    /// `byte >= at`, which assumed one place per offset. `caret_at`, the
    /// IME area and Up/Down all read this.
    fn cluster_at(&self, byte: usize) -> Option<Cluster> {
        let cl = self.clusters.as_slice();
        crate::caret::at(cl, byte).copied().or_else(|| cl.last().copied())
    }

    /// Move the caret to the line `delta` away, keeping its x.
    ///
    /// **This is why multi-line is a different widget.** Up and down are
    /// not byte steps: the answer is "the cluster on that line whose x
    /// is nearest mine", which only exists because the shaping seam
    /// reports [`Cluster::line`] (T7.2b).
    ///
    /// **Only from clusters of the text as it is** (M94/T94.2,
    /// R-h-text-2): they are refreshed by layout, and an edit earlier in
    /// the same pump leaves the old ones in place (`shaped_key` is `None`
    /// until the next layout). Input is drained a frame at a time, so
    /// 'z', Down, 'q' in one frame took Down's offset from the text
    /// before the 'z' and put the caret inside a character. Until the
    /// text is reshaped, the move is by `\n`-delimited line and
    /// character column (`move_line_logical`).
    ///
    /// **And when a layout reported no clusters at all** (M95/T95.5,
    /// R-i-close-5): the block stand-in shapes none, but its layout still
    /// sets `shaped_key`, so a window without fonts read clusters that were
    /// not there and Up and Down moved nothing.
    pub fn move_line(&mut self, delta: i32) -> bool {
        let here = if self.shaped_key.is_some() { self.cluster_at(self.caret) } else { None };
        let Some(here) = here else { return self.move_line_logical(delta) };
        let want = here.line as i32 + delta;
        if want < 0 {
            return false;
        }
        let want = fulgurite::cx::line_ix(want as usize);
        let mut best: Option<(f32, u32)> = None;
        let text = self.text.as_ref();
        for c in self.clusters.as_slice() {
            // **Only a grapheme boundary** (M94/T94.2, R-h-text-3), as a
            // press (M91/T91.25): a shaper reports a cluster per
            // character, and the nearest one can sit between a letter and
            // its combining accent, where Backspace orphans the accent.
            if c.line != want || !crate::edit::is_boundary(text, c.byte as usize) {
                continue;
            }
            let d = (c.x - here.x).abs();
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, c.byte));
            }
        }
        match best {
            Some((_, byte)) if byte as usize != self.caret => {
                self.caret = byte as usize;
                true
            }
            _ => false,
        }
    }

    /// Up or down (`dir` is -1 or 1) by a page — as many whole lines as
    /// the box shows, at least one — stopping at the first or last line
    /// (M95/T95.4). Whether the caret moved.
    #[cfg(feature = "editing")]
    fn move_page(&mut self, dir: i32) -> bool {
        let lines = if self.line_h > 0.0 { (self.view_h / self.line_h) as usize } else { 1 };
        let mut moved = false;
        for _ in 0..lines.max(1) {
            if !self.move_line(dir) {
                break;
            }
            moved = true;
        }
        moved
    }

    /// Up or Down with no fresh clusters to read (M94/T94.2,
    /// R-h-text-2): to the `\n`-delimited line `delta` away, at the
    /// caret's column counted in characters, or that line's end if it is
    /// shorter, snapped down to a grapheme boundary. The text's own
    /// lines, not the wrap's, since a wrap is what the clusters would
    /// have said. Never slices: every offset comes from `get`, which the
    /// leaf tier needs (`crate::edit`'s module note).
    fn move_line_logical(&mut self, delta: i32) -> bool {
        // line-break: a `TextArea`'s value holds only `'\n'` as a line break:
        // typing, paste and composition keep each `ends_line` character as
        // one (`edit::printable`), and an application's `set_str` and
        // `insert` too (`edit::line_breaks`, R-m-close-4)
        let t = self.text.as_ref();
        let caret = self.caret.min(t.len());
        let before = t.get(..caret).unwrap_or("");
        let mut start = before.rfind('\n').map_or(0, |k| k + 1);
        let col = t.get(start..caret).map_or(0, |l| l.chars().count());
        for _ in 0..delta.unsigned_abs() {
            start = if delta < 0 {
                if start == 0 {
                    return false;
                }
                t.get(..start - 1).unwrap_or("").rfind('\n').map_or(0, |k| k + 1)
            } else {
                match t.get(start..).and_then(|r| r.find('\n')) {
                    Some(k) => start + k + 1,
                    None => return false,
                }
            };
        }
        let line = t.get(start..).map_or("", |r| r.split('\n').next().unwrap_or(""));
        let at = start + line.char_indices().nth(col).map_or(line.len(), |(b, _)| b);
        let at = crate::edit::floor_boundary(t, at);
        self.move_to(at)
    }

    /// To the start of the caret's line — M57/B8. Home and End were
    /// unhandled, so End did nothing in the editor the audit drove
    /// (`docs/widget-audit.md`, RichTextEditor). The line is the text's
    /// own, between newlines, not the visual line a wrap made: that is
    /// the line a user typed and the one a `\n` ends.
    pub fn move_home(&mut self) -> bool {
        // line-break: a `TextArea`'s value holds only `'\n'` as a line break:
        // typing, paste and composition keep each `ends_line` character as
        // one (`edit::printable`), and an application's `set_str` and
        // `insert` too (`edit::line_breaks`, R-m-close-4)
        let t = self.text.as_ref();
        let at = t[..self.caret].rfind('\n').map_or(0, |k| k + 1);
        core::mem::replace(&mut self.caret, at) != at
    }

    /// To the end of the caret's line, before its newline.
    pub fn move_end(&mut self) -> bool {
        // line-break: a `TextArea`'s value holds only `'\n'` as a line break:
        // typing, paste and composition keep each `ends_line` character as
        // one (`edit::printable`), and an application's `set_str` and
        // `insert` too (`edit::line_breaks`, R-m-close-4)
        let t = self.text.as_ref();
        let at = t[self.caret..].find('\n').map_or(t.len(), |k| self.caret + k);
        core::mem::replace(&mut self.caret, at) != at
    }

    pub fn move_left(&mut self) -> bool {
        match self.prev_boundary(self.caret) {
            Some(p) => {
                self.caret = p;
                true
            }
            None => false,
        }
    }

    pub fn move_right(&mut self) -> bool {
        match self.next_boundary(self.caret) {
            Some(n) => {
                self.caret = n;
                true
            }
            None => false,
        }
    }

    /// Put the caret at `to`; returns whether it moved.
    fn move_to(&mut self, to: usize) -> bool {
        core::mem::replace(&mut self.caret, to) != to
    }

    /// Move the caret to the start of the word it is in, or of the one
    /// before it (M45/T45.6).
    pub fn move_word_left(&mut self) -> bool {
        match crate::edit::prev_word(self.text.as_ref(), self.caret) {
            Some(p) => self.move_to(p),
            None => false,
        }
    }

    /// Move the caret to the end of the next word (M45/T45.6).
    pub fn move_word_right(&mut self) -> bool {
        match crate::edit::next_word(self.text.as_ref(), self.caret) {
            Some(n) => self.move_to(n),
            None => false,
        }
    }

    /// The bounds Home and End go to from `at`: the **visual** line, when
    /// the paragraph wraps and the clusters are fresh, and the
    /// `\n`-delimited line otherwise (M45/T45.6).
    ///
    /// A shaper need not report a cluster for the `\n` itself, so the
    /// visual line is looked for only among the clusters inside the
    /// logical line. A wrapped line's End is its last cluster, not the
    /// next line's first: the two are the same byte offset, and a caret
    /// there is drawn on the next line.
    #[cfg(feature = "editing")]
    fn line_bounds(&self, at: usize) -> core::ops::Range<usize> {
        let s = self.text.as_ref();
        let logical = crate::edit::line_at(s, at);
        if self.shaped_key.is_none() {
            return logical;
        }
        let inside = |c: &&Cluster| (logical.start..=logical.end).contains(&(c.byte as usize));
        let cl = self.clusters.as_slice();
        let Some(line) = cl.iter().filter(inside).rfind(|c| c.byte as usize <= at).map(|c| c.line) else {
            return logical;
        };
        let (mut first, mut last, mut next) = (None, None, None);
        for c in cl.iter().filter(inside) {
            let b = c.byte as usize;
            if c.line == line {
                first.get_or_insert(b);
                last = Some(b);
            } else if c.line > line {
                next = Some(b);
                break;
            }
        }
        let lo = first.unwrap_or(logical.start);
        let hi = match (next, last) {
            (Some(_), Some(l)) => l,
            _ => logical.end,
        };
        // **On grapheme boundaries** (M94/T94.2, R-h-text-3's sibling): a
        // wrap that falls inside a cluster of characters puts a line's
        // first or last cluster between a letter and its accent. The end
        // goes down to where that character starts, the start up past it.
        let hi = if crate::edit::is_boundary(s, hi) { hi } else { crate::edit::floor_boundary(s, hi) };
        let lo = if crate::edit::is_boundary(s, lo) { lo } else { crate::edit::next_boundary(s, lo).unwrap_or(lo) };
        if s.is_char_boundary(lo) && s.is_char_boundary(hi) && lo <= hi {
            lo..hi
        } else {
            logical
        }
    }

    /// Caret position within the run, in logical px: `cluster_at`'s x,
    /// so over a right-to-left line the caret after a letter is at the
    /// letter's left (M81/T81.5).
    ///
    /// **With no clusters, the text's own lines** (M95/T95.19,
    /// R-i-close-9): the block stand-in shapes nothing, and this answered
    /// `(0, 0)` on every line. It is the logical line the caret is on, at
    /// `line_h` a line, and the stand-in's advance (`BlockMetrics`: half
    /// of `size` a character) along it, which is where [`paint_lines`]
    /// puts each line's blocks.
    ///
    /// [`paint_lines`]: TextArea::paint_lines
    fn caret_at(&self, size: f32) -> (f32, f32) {
        // line-break: a `TextArea`'s value holds only `'\n'` as a line break:
        // typing, paste and composition keep each `ends_line` character as
        // one (`edit::printable`), and an application's `set_str` and
        // `insert` too (`edit::line_breaks`, R-m-close-4)
        if self.clusters.as_slice().is_empty() {
            let head = &self.text.as_ref()[..self.caret.min(self.text.as_ref().len())];
            let line = head.matches('\n').count();
            let col = head.rsplit('\n').next().map_or(0, |l| l.chars().count());
            return (col as f32 * size * 0.5, line as f32 * self.line_h);
        }
        match self.cluster_at(self.caret) {
            Some(c) => (c.x, c.line as f32 * self.line_h),
            None => (0.0, 0.0),
        }
    }

    /// **One text command per visible line** — M45/T45.11, R8-F3.
    ///
    /// This painted the whole value as one run. A backend culls per run
    /// and shapes and rasterises every glyph of a run before clipping, so
    /// a caret move in a long document rasterised the document: 53,595
    /// glyphs for one Left in 64 KB (`docs/results-text.md` T45.0 item
    /// 14). The line starts are already here, in the shaped clusters, and
    /// so is the scroll offset, so the lines that meet the box are cheap
    /// to find and only they are emitted.
    ///
    /// Each line is placed at its index times `line_h` — the spacing the
    /// caret, the selection and a click already use, and the pitch when
    /// `Style::line_height` is set (M80/T80.2) — and laid out in the
    /// inner width, where it fits by construction: the shaper broke the
    /// paragraph there. A line's trailing newline is left out.
    ///
    /// With no clusters (the `BlockMetrics` stand-in reports none) there
    /// are no line starts to use, so each of the text's own lines is one
    /// run at its index times `line_h` (M95/T95.19, R-i-close-9: it was
    /// the whole value as one run, which the block canvas drew as one row
    /// with a block for each newline, while [`TextArea::caret_at`] put the
    /// caret at the box's origin). With no line height either, the value
    /// is one run as before.
    fn paint_lines(&self, inner: [f32; 4], s: &NodeState, out: &mut dyn Painter) {
        // line-break: a `TextArea`'s value holds only `'\n'` as a line break:
        // typing, paste and composition keep each `ends_line` character as
        // one (`edit::printable`), and an application's `set_str` and
        // `insert` too (`edit::line_breaks`, R-m-close-4)
        let text = self.text.as_ref();
        let cl = self.clusters.as_slice();
        let lh = self.line_h;
        if cl.is_empty() && lh > 0.0 {
            for (k, line) in text.split('\n').enumerate() {
                let y = inner[1] + k as f32 * lh - self.scroll;
                if y >= inner[3] {
                    break;
                }
                if y + lh <= inner[1] || line.is_empty() {
                    continue;
                }
                out.text_run(
                    [inner[0], y, inner[2], y + lh],
                    line,
                    s.font_size,
                    s.font_weight,
                    s.line_height,
                    fulgurite::style::TextLook::START,
                    s.fg,
                );
            }
            return;
        }
        if cl.is_empty() || lh <= 0.0 {
            let y = inner[1] - self.scroll;
            out.text_run(
                [inner[0], y, inner[2], y + (inner[3] - inner[1]) + self.scroll],
                text,
                s.font_size,
                s.font_weight,
                s.line_height,
                fulgurite::style::TextLook::START,
                s.fg,
            );
            return;
        }
        let first = fulgurite::num::floor(self.scroll / lh).max(0.0) as u32;
        let last = fulgurite::num::ceil((self.scroll + (inner[3] - inner[1])) / lh).max(0.0) as u32;
        // Clusters are in byte order, and so in line order: the first of
        // a line is found by bisection, not by a walk from the top.
        let mut k = cl.partition_point(|c| fulgurite::cx::line_u32(c.line) < first);
        while k < cl.len() && fulgurite::cx::line_u32(cl[k].line) <= last {
            let line = cl[k].line;
            let start = cl[k].byte as usize;
            let next = k + cl[k..].partition_point(|c| c.line == line);
            let end = cl.get(next).map_or(text.len(), |c| c.byte as usize);
            let run = text.get(start..end.max(start)).unwrap_or("").trim_end_matches(fulgurite::text::ends_line);
            if !run.is_empty() {
                let top = inner[1] + line as f32 * lh - self.scroll;
                // The byte goes with each line (M80/T80.2): a one-line run
                // at a pitch sits at half-leading inside its `lh`-tall
                // rect, which is where the caret and the selection are.
                out.text_run(
                    [inner[0], top, inner[2], top + lh],
                    run,
                    s.font_size,
                    s.font_weight,
                    s.line_height,
                    self.line_look(start),
                    s.fg,
                );
            }
            k = next;
        }
    }

    /// Rebuild `clusters` from each painted line shaped alone — the
    /// string, the width and the measurer `paint_lines` hands paint, so a
    /// line's carets are where its glyphs are drawn (M91/T91.28). A line
    /// the measurer would itself lay out by the document's rule
    /// (`fulgurite::TextMeasure::lines_differ` says yes of it too) keeps the
    /// document's clusters, so only the lines whose rule differs are
    /// shaped again — under `Complex`, the Latin lines, by fontdue. Returns
    /// how many lines the document gained: a line that fit the width as
    /// part of the document may wrap alone, and is then painted as the
    /// lines it wrapped into.
    ///
    /// A soft-wrapped line's own end is left out, as the document's shape
    /// leaves it: that offset is the next line's first.
    fn reline(&mut self, cx: &mut LayoutCx, px: f32, weight: f32, inner_w: f32) -> u32 {
        struct Shifted<'a, B> {
            out: &'a mut B,
            byte: u32,
            line: fulgurite::cx::LineIx,
            /// A soft wrap's own end, dropped.
            skip_end: Option<u32>,
            last: Option<Cluster>,
            lines: fulgurite::cx::LineIx,
        }
        impl<B: fulgurite::cx::GlyphSink> fulgurite::cx::GlyphSink for Shifted<'_, B> {
            fn cluster(&mut self, c: Cluster) {
                self.lines = self.lines.max(c.line.saturating_add(1));
                if self.skip_end == Some(c.byte) {
                    return;
                }
                let c = Cluster { byte: c.byte + self.byte, line: c.line.saturating_add(self.line), ..c };
                self.last = Some(c);
                self.out.cluster(c);
            }
            fn is_full(&self) -> bool {
                self.out.is_full()
            }
        }
        // A storage with no scratch keeps the document's clusters.
        if fulgurite::cx::GlyphSink::is_full(&self.relined) {
            return 0;
        }
        let text = self.text.as_ref();
        let cl = self.clusters.as_slice();
        self.relined.clear();
        let mut extra = 0u32;
        let mut k = 0;
        while k < cl.len() {
            let line = cl[k].line;
            let start = cl[k].byte as usize;
            let next = k + cl[k..].partition_point(|c| c.line == line);
            let end = cl.get(next).map_or(text.len(), |c| c.byte as usize);
            let whole = text.get(start..end.max(start)).unwrap_or("");
            let run = whole.trim_end_matches(fulgurite::text::ends_line);
            // A line paint lays out by the document's own rule keeps the
            // document's clusters: the decision is the same, and shaping
            // it again would double the shaper's cost on a mixed document
            // for nothing (K81a, `docs/results-text.md` M91/T91.28).
            if cx.text.lines_differ(run) {
                for c in &cl[k..next] {
                    fulgurite::cx::GlyphSink::cluster(&mut self.relined, Cluster { line: fulgurite::cx::line_ix(c.line as usize + extra as usize), ..*c });
                }
                k = next;
                continue;
            }
            let soft = next < cl.len() && run.len() == whole.len();
            let mut sink = Shifted {
                out: &mut self.relined,
                byte: start as u32,
                line: fulgurite::cx::line_ix(line as usize + extra as usize),
                skip_end: soft.then_some(run.len() as u32),
                last: None,
                lines: 0,
            };
            cx.text.shape(run, px, weight, inner_w, &mut sink);
            // A `\r\n`'s second byte is a caret offset too; it sits
            // where the line ends, as the first does.
            if let Some(last) = sink.last {
                for (j, _) in whole[run.len()..].char_indices().skip(1) {
                    fulgurite::cx::GlyphSink::cluster(sink.out, Cluster { byte: (start + run.len() + j) as u32, ..last });
                }
            }
            extra += (sink.lines.max(1) - 1) as u32;
            k = next;
        }
        // Copied in and freed: the scratch holds nothing between layouts.
        self.clusters.clear();
        for c in self.relined.as_slice() {
            fulgurite::cx::GlyphSink::cluster(&mut self.clusters, *c);
        }
        self.relined = S::Scratch::default();
        extra
    }

    /// The selection as rects, `f(x0, x1, line)`.
    ///
    /// A multi-line selection is not one rectangle: it is a partial
    /// first line, whole middle lines, and a partial last one — and
    /// since M81/T81.5 a line that changes direction inside the
    /// selection is one rect per visually contiguous span
    /// ([`crate::caret::spans`]). It was each line's lowest to highest
    /// selected x, which over `abc שלום` tinted the unselected letters
    /// between the two parts. **A line's last character ends at its
    /// `line_ends` entry** (M96/T96.15, R-j-text-2): it ended where it
    /// started, so a soft-wrapped line's last letter and a full inline
    /// store's last character were never tinted.
    ///
    /// **With no clusters, the text's own lines at the stand-in's advance**
    /// (M96/T96.15, R-j-text-3): one rect a line from the selection's
    /// first column on it to its last, where [`paint_lines`] puts each
    /// line's blocks. It walked the empty cluster list and painted
    /// nothing, the selection and a composition's underline alike.
    ///
    /// [`paint_lines`]: TextArea::paint_lines
    fn selection_runs(&self, sel: &core::ops::Range<usize>, mut f: impl FnMut(f32, f32, fulgurite::cx::LineIx)) {
        // line-break: a `TextArea`'s value holds only `'\n'` as a line break:
        // typing, paste and composition keep each `ends_line` character as
        // one (`edit::printable`), and an application's `set_str` and
        // `insert` too (`edit::line_breaks`, R-m-close-4)
        let cl = self.clusters.as_slice();
        // **Only the lines in view** (M97/T97.27, R-k-widgets-text-3): the
        // window `paint_lines` paints, from the scroll and the box height
        // layout recorded. Every selected line was a rect, on screen or
        // not: 1,000 rects for select-all in 62 KB, where 21 lines show
        // (`docs/results-costs-m97d.md`). Without a line height every line
        // is line 0, and the window is everything.
        let (first, last) = if self.line_h > 0.0 {
            (
                fulgurite::num::floor(self.scroll / self.line_h).max(0.0) as u32,
                fulgurite::num::ceil((self.scroll + self.view_h) / self.line_h).max(0.0) as u32,
            )
        } else {
            (0, u32::MAX)
        };
        if cl.is_empty() {
            let (t, adv) = (self.text.as_ref(), self.px * 0.5);
            let mut start = 0;
            for (k, line) in t.split('\n').enumerate() {
                if start > sel.end || k as u64 > last as u64 {
                    break;
                }
                let end = start + line.len();
                let (a, b) = (sel.start.max(start), sel.end.min(end));
                if a < b && k as u64 >= first as u64 {
                    let ca = t.get(start..a).map_or(0, |l| l.chars().count());
                    let cb = ca + t.get(a..b).map_or(0, |l| l.chars().count());
                    f(ca as f32 * adv, cb as f32 * adv, fulgurite::cx::line_ix(k));
                }
                start = end + 1;
            }
            return;
        }
        // The clusters of lines `first..=last`, by bisection as
        // `paint_lines` finds them, and one more -- the next line's first --
        // so the last shown cluster's trailing edge is read from the
        // line's end exactly as before, with the selection cut at that
        // cluster so it is not tinted itself.
        let a = cl.partition_point(|c| fulgurite::cx::line_u32(c.line) < first);
        let b = a + cl[a..].partition_point(|c| fulgurite::cx::line_u32(c.line) <= last);
        let cut = cl.get(b).map_or(sel.end, |c| sel.end.min(c.byte as usize));
        let (cl, sel) = (&cl[a..(b + 1).min(cl.len())], sel.start..cut);
        #[cfg(feature = "alloc")]
        crate::caret::spans(cl, sel, &self.line_ends, 0, &mut f);
        #[cfg(not(feature = "alloc"))]
        {
            let one = self.cut_end.map(|(_, x)| [x]);
            let ends: &[f32] = one.as_ref().map_or(&[], |a| a);
            crate::caret::spans(cl, sel, ends, self.cut_end.map_or(0, |(l, _)| l), &mut f);
        }
    }

    /// Fill `rtl_paras` from the document's clusters, before `reline`
    /// replaces a line's (M100/T100.1): each paragraph's end — a `'\n'`,
    /// or the text's length — whose last cluster runs right to left.
    #[cfg(feature = "alloc")]
    fn read_rtl_paras(&mut self) {
        // line-break: a `TextArea`'s value holds only `'\n'` as a line break
        // (`paint_lines` says why), and the shaper ends a paragraph there
        let text = self.text.as_ref().as_bytes();
        let cl = self.clusters.as_slice();
        self.rtl_paras.clear();
        for (k, c) in cl.iter().enumerate() {
            let b = c.byte as usize;
            let ends = b == text.len() || text[b] == b'\n';
            // The last cluster with the byte, which is the one a reader
            // takes (`fulgurite::cx::Cluster`).
            if ends && c.rtl && cl.get(k + 1).is_none_or(|n| n.byte != c.byte) {
                self.rtl_paras.push(c.byte);
            }
        }
    }

    /// The base direction paint lays the line starting at `start` out in:
    /// its paragraph's (M100/T100.1, `rtl_paras`).
    fn line_look(&self, start: usize) -> fulgurite::style::TextLook {
        // line-break: a `TextArea`'s value holds only `'\n'` as a line break
        // (`paint_lines` says why), so the paragraph ends at the next one
        #[cfg(feature = "alloc")]
        {
            use fulgurite::i18n::Direction;
            let rtl = !self.rtl_paras.is_empty() && {
                let text = self.text.as_ref();
                let end = text.get(start..).and_then(|t| t.find('\n')).map_or(text.len(), |n| start + n);
                self.rtl_paras.binary_search(&(end as u32)).is_ok()
            };
            let d = if rtl { Direction::RightToLeft } else { Direction::LeftToRight };
            fulgurite::style::TextLook::START.with_base(Some(d))
        }
        #[cfg(not(feature = "alloc"))]
        {
            let _ = start;
            fulgurite::style::TextLook::START
        }
    }

    /// Fill `line_ends` (or `cut_end`) from the clusters just shaped —
    /// M96/T96.15 (R-j-text-2). A line's end is its last cluster's
    /// leading edge plus that character's width, to the left when it
    /// runs right to left, as `Selectable` measures it. Only a line whose
    /// last cluster is a character costs a measurement: one ended by a
    /// `'\n'`, or by the text's end, ends where that cluster is.
    fn measure_line_ends(&mut self, cx: &mut LayoutCx, px: f32, weight: f32) {
        let text = self.text.as_ref();
        let cl = self.clusters.as_slice();
        let end_of = |cx: &mut LayoutCx, k: usize| {
            let c = cl[k];
            let to = cl.get(k + 1).map_or(text.len(), |n| n.byte as usize);
            let ch = text.get(c.byte as usize..to).unwrap_or("").trim_end_matches(fulgurite::text::ends_line);
            let w = if ch.is_empty() { 0.0 } else { cx.text.measure_weighted(ch, px, weight, f32::INFINITY).w };
            if c.rtl { c.x - w } else { c.x + w }
        };
        #[cfg(feature = "alloc")]
        {
            self.line_ends.clear();
            for k in 0..cl.len() {
                let c = cl[k];
                if cl.get(k + 1).is_some_and(|n| n.line == c.line) {
                    continue;
                }
                while self.line_ends.len() < c.line as usize {
                    self.line_ends.push(c.x);
                }
                let e = end_of(cx, k);
                self.line_ends.push(e);
            }
        }
        #[cfg(not(feature = "alloc"))]
        {
            // Cut short: the store is full and its last cluster is not the
            // text's end, which a measurer always reports.
            self.cut_end = match cl.last() {
                Some(c) if fulgurite::cx::GlyphSink::is_full(&self.clusters) && (c.byte as usize) < text.len() => {
                    Some((c.line, end_of(cx, cl.len() - 1)))
                }
                _ => None,
            };
        }
    }

    /// Where a pointer event landed, in byte offsets.
    fn at_pointer(&self, cx: &EventCtx) -> usize {
        self.offset_at(cx.local.x - self.pad.0, cx.local.y - self.pad.1 + self.scroll)
    }

    /// Run a caret move and update the anchor from Shift — the shape
    /// `TextInput` spells out per arm, factored here because this widget
    /// has four movers rather than four one-liners.
    fn moving(&mut self, cx: &EventCtx, f: impl FnOnce(&mut Self) -> bool) -> bool {
        let from = self.caret;
        let moved = f(self);
        self.moved(extends(cx), from) | moved
    }

    /// The byte nearest a point: on the line `y` falls in, **the nearest
    /// leading edge** (M81/T81.5) — a cluster's own x, a direction
    /// change's trailing edge and the text's end each being one. So a
    /// click at the visual left end of a right-to-left line lands at its
    /// logical end: a line a `\n` ends has that separator there (no
    /// width, at the paragraph's level), the last line has the text's
    /// end. A soft-wrapped line has no insertion point at its far end,
    /// and lands on its last letter. **The text's end wins a tie**
    /// (M81/T81.6), as in `TextInput`: on a right-to-left last line that
    /// ends in a left-to-right run, the end and that run's first leading
    /// edge are both at x 0. Only a grapheme boundary is a candidate
    /// (M91/T91.25): a press never lands inside a flag or before an
    /// accent.
    ///
    /// **With no clusters (the stand-in), the text's own line `y` falls
    /// in, at the nearest column** (M96/T96.15, R-j-text-3): `caret_at`'s
    /// inverse. It answered the text's end for every press.
    fn offset_at(&self, x: f32, y: f32) -> usize {
        // line-break: a `TextArea`'s value holds only `'\n'` as a line break:
        // typing, paste and composition keep each `ends_line` character as
        // one (`edit::printable`), and an application's `set_str` and
        // `insert` too (`edit::line_breaks`, R-m-close-4)
        let line = if self.line_h > 0.0 { fulgurite::cx::line_ix((y / self.line_h).max(0.0) as usize) } else { 0 };
        let cl = self.clusters.as_slice();
        let len = self.text.as_ref().len();
        if cl.is_empty() {
            let t = self.text.as_ref();
            // The line `y` is on, or the last one below the text.
            let (mut start, mut found) = (0, (0, ""));
            for (k, l) in t.split('\n').enumerate() {
                found = (start, l);
                if k == line as usize {
                    break;
                }
                start += l.len() + 1;
            }
            let (ls, l) = found;
            let adv = self.px * 0.5;
            let mut best = (f32::INFINITY, ls + l.len());
            for (col, (b, _)) in l.char_indices().chain(core::iter::once((l.len(), ' '))).enumerate() {
                let d = (col as f32 * adv - x).abs();
                if d < best.0 && crate::edit::is_boundary(t, ls + b) {
                    best = (d, ls + b);
                }
            }
            return best.1;
        }
        let mut best = (f32::INFINITY, len);
        let text = self.text.as_ref();
        for c in cl {
            // Prefer the right line; fall back to any if it is empty.
            let dl = (c.line as i32 - line as i32).abs() as f32 * 1e4;
            let d = dl + (c.x - x).abs();
            // Only a grapheme boundary (M91/T91.25), asked of a winner.
            if (d < best.0 || (d == best.0 && c.byte as usize == len)) && crate::edit::is_boundary(text, c.byte as usize) {
                best = (d, c.byte as usize);
            }
        }
        best.1
    }
}

impl<S: TextBuffer> Widget for TextArea<S> {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] =
        &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::FOCUSABLE)];

    const KIND: &'static str = "textarea";

    fn type_defaults() -> Style {
        Style {
            padding: fulgurite::style::Edges { left: 8.0, right: 8.0, top: 6.0, bottom: 6.0 },
            height: fulgurite::style::Length::Fixed(96.0),
            // An I-beam over editable text (T14.6).
            cursor: fulgurite::style::Cursor::Text,
            // **A field looks like a field** — M57/B8: an edge and a
            // ground, through the palette's roles below. It had neither,
            // so the editor's text area was text on the page with nothing
            // to say where typing would go.
            border_width: 1,
            radius: 8.0,
            background: fulgurite::display::Color(0xff, 0xff, 0xff, 0xff),
            border_color: fulgurite::display::Color(0x83, 0x8d, 0x9f, 0xff),
            ..Style::default()
        }
    }

    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, fulgurite::style::Fields::of(&[
            fulgurite::style::Fields::WIDTH,
            fulgurite::style::Fields::HEIGHT,
            fulgurite::style::Fields::PADDING,
            fulgurite::style::Fields::CURSOR,
            fulgurite::style::Fields::FOCUS_RING,
            fulgurite::style::Fields::VISIBLE,
            fulgurite::style::Fields::COLOR,
            fulgurite::style::Fields::BACKGROUND,
            fulgurite::style::Fields::BORDER,
            fulgurite::style::Fields::BACKGROUND_FILL,
            fulgurite::style::Fields::RADIUS,
            fulgurite::style::Fields::FONT_SIZE,
            fulgurite::style::Fields::FONT_WEIGHT,
            fulgurite::style::Fields::PRESSED_DIM,
            fulgurite::style::Fields::HOVER_DIM,
            fulgurite::style::Fields::TRANSITION,
            fulgurite::style::Fields::LINE_HEIGHT,
        ])).with_roles(
            fulgurite::style::SeedRoles::NONE
                .color(fulgurite::style::Role::Text)
                .background(fulgurite::style::Role::Raised)
                .border(fulgurite::style::Role::Border),
        )];
}

impl<S: TextBuffer> Node for TextArea<S> {
    fulgurite::node_count!();
    /// Arrows move a caret, on two axes, so they never leave this control
    /// (M44/T44.1; [`Node::owns_arrows`]).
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
        self.theme_selection = cx.palette.selection;
        if !me.visible {
            return fulgurite::ops::hide_subtree(st, i, limits, 1);
        }
        let px = me.font_size;
        self.px = px;
        let inner_w = own_inner_w(limits, &me);
        let key = (
            fulgurite::text::MeasureKey::new(cx, inner_w, 0.0, &me),
            self.text.as_ref().len() as u32,
        );
        // Shaped against the *box*, unlike `TextInput` — wrapping is the
        // whole difference. The box's own width, not the offer's
        // (`own_inner_w`).
        if self.shaped_key != Some(key) {
            self.clusters.clear();
            // Into the area's own buffers while it is focused, where a
            // keystroke lays the whole text out again (T100.28).
            #[cfg(feature = "alloc")]
            let run = if st[i].focused {
                cx.text.shape_lent(self.text.as_ref(), px, me.font_weight, inner_w, &mut self.clusters, &mut self.lent)
            } else {
                cx.text.shape(self.text.as_ref(), px, me.font_weight, inner_w, &mut self.clusters)
            };
            #[cfg(not(feature = "alloc"))]
            let run =
                cx.text.shape(self.text.as_ref(), px, me.font_weight, inner_w, &mut self.clusters);
            self.line_h = cx.text.line_height(px);
            self.shaped_h = run.h;
            // **Measured as painted, line by line** — M91/T91.28,
            // R-shell-text-2 (D5). Paint emits one run per line
            // (`paint_lines`), and a measurer that decides per string may
            // lay a line out alone other than it laid the document out:
            // under `Shaping::Complex` a document with one Hebrew word went
            // through the shaper, and its Latin lines were painted by
            // fontdue, so the caret before "dog" sat 25 px left of the
            // glyph. When the measurer says so, each painted line is
            // shaped again alone, and its clusters are the line's.
            #[cfg(feature = "alloc")]
            self.read_rtl_paras();
            if cx.text.lines_differ(self.text.as_ref()) {
                let more = self.reline(cx, px, me.font_weight, inner_w);
                self.shaped_h += more as f32 * self.line_h;
            }
            // **At a line height, the pitch is the row** — M80/T80.2. The
            // caret, the selection, a click and `paint_lines` all place a
            // line at its index times `line_h`, so making `line_h` the
            // pitch moves all four together, and the shaped height becomes
            // `lines × pitch` (plus the deficit below the face's spacing,
            // as `Label` measures it).
            if me.line_height != 0 {
                let lines = self.clusters.as_slice().iter().map(|c| fulgurite::cx::line_u32(c.line) + 1).max().unwrap_or(0);
                if lines > 0 {
                    let k = cx.scale();
                    let nls = fulgurite::num::ceil(self.line_h * k) / k;
                    self.shaped_h = fulgurite::cx::pitched_height(lines, me.line_height, px, nls);
                }
                self.line_h = fulgurite::cx::pitch(me.line_height, px);
            }
            self.measure_line_ends(cx, px, me.font_weight);
            self.shaped_key = Some(key);
        }

        let content = Size { w: inner_w, h: self.shaped_h.max(self.line_h) };
        let padded =
            Size { w: content.w + me.padding.horizontal(), h: content.h + me.padding.vertical() };
        let size = resolve_self(limits, &me, padded);

        // B5, vertically: the caret into view, after shaping, because
        // this is the first moment its line is known.
        // Not after a wheel (R-h-text-5): the view stays where the wheel
        // put it until the caret or the text next moves.
        let inner_h = (size.h - me.padding.vertical()).max(0.0);
        if !self.wheeled {
            let (_, cy) = self.caret_at(px);
            if cy + self.line_h - self.scroll > inner_h {
                self.scroll = cy + self.line_h - inner_h;
            }
            if cy < self.scroll {
                self.scroll = cy;
            }
        }
        self.scroll = fulgurite::num::clamp(self.scroll, 0.0, (content.h - inner_h).max(0.0));
        self.view_h = inner_h;
        self.pad = (me.padding.left, me.padding.top);

        fulgurite::ops::record_painted(st, i, limits, size, &me)
    }

    fulgurite::observe_items! {
    /// Measure without touching what paint reads — M41/T41.4, R1-F5.
    ///
    /// `layout` writes the vertical scroll, the padding and the shaped
    /// clusters from its limits, and the audit's 1e6 px probe unwraps the
    /// paragraph to one line, so the scroll clamp — computed from the
    /// wrapped height — pinned the scroll to zero on a frame nothing then
    /// laid out again (`audit_is_inert.rs`: the area painted at y = 41.2
    /// against 5.2). The height depends on the width here, unlike
    /// `TextInput`'s run, so the memo answers only for the width it was
    /// shaped at; any other width is measured into a local and not kept.
    fn probe(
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
        let px = me.font_size;
        self.px = px;
        let inner_w = own_inner_w(limits, &me);
        let key = (
            fulgurite::text::MeasureKey::new(cx, inner_w, 0.0, &me),
            self.text.as_ref().len() as u32,
        );
        let h = if self.shaped_key == Some(key) {
            self.shaped_h.max(self.line_h)
        } else {
            let scale = cx.scale();
            let run = fulgurite::cx::measure_spaced(
                &mut cx.text,
                scale,
                self.text.as_ref(),
                px,
                me.font_weight,
                me.line_height,
                inner_w,
            );
            let row = if me.line_height != 0 {
                fulgurite::cx::pitch(me.line_height, px)
            } else {
                cx.text.line_height(px)
            };
            run.h.max(row)
        };
        let content = Size { w: inner_w, h };
        let padded =
            Size { w: content.w + me.padding.horizontal(), h: content.h + me.padding.vertical() };
        fulgurite::ops::settle(st, i, limits, padded, &me)
    }
    }

    fn place(&mut self, at: Point, _style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = at;
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = rect_of(s);
        fulgurite::ops::fill(st, i, out);
        out.rounded_rect(r, s.bg, s.radius);
        fulgurite::ops::border(st, i, out);
        let (pl, pt, pr, pb) = s.pad;
        let inner = [r[0] + pl, r[1] + pt, r[2] - pr, r[3] - pb];
        // The run may be taller than the box; the clip is what keeps it
        // inside, as a scroller's content is (A1, one widget down).
        // **Across, it runs the caret's width into the right padding**
        // (M95/T95.5, R-i-text-5, `TextInput`'s M80/T80.5 twin): a line
        // that fills the wrap width puts the caret's x on the padded box's
        // edge, and a clip ending there hid the caret on the keystroke
        // that filled the line.
        let caret_w = crate::input::CARET_W;
        out.push_clip([inner[0], inner[1], (inner[2] + caret_w).min(r[2]), inner[3]]);
        // The selection, behind the run — same rule as `TextInput`: a
        // highlight painted after the glyphs would hide them. It was
        // painted after them until M95/T95.19 (R-i-close-11), under this
        // same comment, and an opaque `selection_color` hid the text.
        if let Some(sel) = self.selection() {
            let tint = self.selection_color.unwrap_or(self.theme_selection);
            self.selection_runs(&sel, |x0, x1, line| {
                let top = inner[1] + line as f32 * self.line_h - self.scroll;
                out.rect([inner[0] + x0, top, inner[0] + x1, top + self.line_h], tint);
            });
        }
        self.paint_lines(inner, s, out);
        if let Some(pre) = self.preedit.clone() {
            self.selection_runs(&pre, |x0, x1, line| {
                let top = inner[1] + (line as f32 + 1.0) * self.line_h - self.scroll;
                out.rect([inner[0] + x0, top - 2.0, inner[0] + x1, top - 1.0], s.fg);
            });
        }
        if s.focused {
            let (cx, cy) = self.caret_at(s.font_size);
            // With less right padding than the caret is wide, the end
            // caret is drawn against the box's edge rather than past it.
            let x = (inner[0] + cx).min(r[2] - caret_w).max(inner[0]);
            let top = inner[1] + cy - self.scroll;
            out.rect([x, top, x + caret_w, top + self.line_h], self.caret_color.unwrap_or(s.fg));
        }
        out.pop_clip();
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<Hit> {
        fulgurite::hit::contains(&st[i], x, y).then(|| Hit {
            node: i as u32,
            inner: None,
            local: Point { x: x - st[i].pos.x, y: y - st[i].pos.y },
        })
    }

    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        // **The wheel scrolls the view** (R-h-text-5): there was no arm,
        // so a document longer than its box was reachable only by moving
        // the caret, and the wheel went to an ancestor. Wheel-up scrolls
        // the text down, as `ScrollView`'s; at an end, or with a sideways
        // pan (`dy` 0, M92/T92.93), it declines, so the gesture chains to
        // what is behind. M27/T27.4 closed the same gap for `Repeat`.
        if let Event::Scroll { dy, .. } = *ev {
            let top = (self.shaped_h.max(self.line_h) - self.view_h).max(0.0);
            let to = fulgurite::num::clamp(self.scroll - dy, 0.0, top);
            if dy == 0.0 || to == self.scroll {
                return false;
            }
            self.scroll = to;
            self.wheeled = true;
            return true;
        }
        // Anything else this node takes moves the caret or the text, or
        // is a press on it, so the view follows the caret again.
        let took = match ev {
            // Focus leaving commits a composition, unconsumed — M91/T91.27,
            // `TextInput`'s rule and its reasons.
            Event::Focus { gained: false } if cx.target == cx.node => {
                self.commit_preedit();
                // Focus leaving gives the layout's buffers back (T100.28,
                // Q10 (a)): only a focused area holds them.
                #[cfg(feature = "alloc")]
                self.lent.release();
                false
            }
            // line-break: Enter and a typed separator write `'\n'`, the
            // one break this field keeps.
            // A newline is the one key a single-line field must refuse
            // and this one must accept. Typed, it arrives as Enter; pasted,
            // it arrives whole through `Node::paste` (M45/T45.7) — never as
            // an `Event::Text`, which refuses control characters here.
            Event::Key { key: Key::Enter, down: true } => {
                self.insert("\n");
                true
            }
            // **A separator typed is a newline** (M98/T98.6,
            // R-m-widgets-text-1): U+2028 and U+2029 are characters, not
            // control, and every measurer breaks at them, while this
            // field's line helpers read only `'\n'`. Kept raw, the caret's
            // line and the painted lines disagreed.
            Event::Text { ch } if fulgurite::text::ends_line(*ch) && !ch.is_control() => {
                self.insert("\n");
                true
            }
            Event::Text { ch } if !ch.is_control() => {
                let mut buf = [0u8; 4];
                self.insert(ch.encode_utf8(&mut buf));
                true
            }
            Event::Key { key: Key::Backspace, down: true } => self.backspace(),
            Event::Key { key: Key::Delete, down: true } => self.delete(),
            // With the word modifier (Ctrl, Alt on macOS) an arrow moves
            // by word; Home and End go to the visual line's bounds, and
            // with the jump modifier (Ctrl, Cmd on macOS) to the buffer's
            // (M45/T45.6). All of it is the `editing` feature's (the
            // module note's table): on the leaf tier the arrows move by
            // grapheme whatever the modifiers, and Home and End are not
            // consumed.
            #[cfg(feature = "editing")]
            Event::Key { key: Key::Left, down: true } if cx.mods.has(crate::edit::WORD) => {
                self.moving(cx, Self::move_word_left)
            }
            #[cfg(feature = "editing")]
            Event::Key { key: Key::Right, down: true } if cx.mods.has(crate::edit::WORD) => {
                self.moving(cx, Self::move_word_right)
            }
            Event::Key { key: Key::Left, down: true } => self.moving(cx, Self::move_left),
            Event::Key { key: Key::Right, down: true } => self.moving(cx, Self::move_right),
            //
            // **Home, End, PageUp and PageDown are consumed whether or not
            // the caret moved** (M95/T95.4, R-i-critic-1): a key the area
            // owns that moved nothing bubbled to an enclosing `ScrollView`
            // and scrolled the page, carrying the area out of view.
            #[cfg(feature = "editing")]
            Event::Key { key: Key::Home, down: true } if cx.mods.has(crate::edit::JUMP) => {
                self.moving(cx, |s| s.move_to(0));
                true
            }
            #[cfg(feature = "editing")]
            Event::Key { key: Key::End, down: true } if cx.mods.has(crate::edit::JUMP) => {
                self.moving(cx, |s| s.move_to(s.text.as_ref().len()));
                true
            }
            #[cfg(feature = "editing")]
            Event::Key { key: Key::Home, down: true } => {
                self.moving(cx, |s| s.move_to(s.line_bounds(s.caret).start));
                true
            }
            #[cfg(feature = "editing")]
            Event::Key { key: Key::End, down: true } => {
                self.moving(cx, |s| s.move_to(s.line_bounds(s.caret).end));
                true
            }
            // A page: as many lines as the box shows, at least one.
            #[cfg(feature = "editing")]
            Event::Key { key: k @ (Key::PageUp | Key::PageDown), down: true } => {
                let dir = if *k == Key::PageUp { -1 } else { 1 };
                self.moving(cx, |s| s.move_page(dir));
                true
            }
            Event::Key { key: Key::Up, down: true } => self.moving(cx, |s| s.move_line(-1)),
            Event::Key { key: Key::Down, down: true } => self.moving(cx, |s| s.move_line(1)),
            #[cfg(feature = "editing")]
            Event::Key { key: Key::Char('a'), down: true }
                if cx.mods.has(fulgurite::event::Mods::CTRL)
                    || cx.mods.has(fulgurite::event::Mods::META) =>
            {
                self.select_all()
            }
            Event::Key { key: Key::Escape, down: true } => self.clear_selection(),
            // A double click selects the word under it; a triple click the
            // `\n`-delimited line, without its break (M45/T45.6). The
            // `editing` feature's: on the leaf tier every press is one.
            #[cfg(feature = "editing")]
            Event::PointerDown { .. } if cx.clicks >= 2 => {
                // A press commits a composition, as a key move does
                // (M94/T94.2, R-h-text-1).
                self.commit_preedit();
                let at = self.at_pointer(cx);
                let s = self.text.as_ref();
                let r = if cx.clicks == 2 { crate::edit::word_at(s, at) } else { crate::edit::line_at(s, at) };
                self.anchor = Some(r.start);
                self.caret = r.end;
                true
            }
            Event::PointerDown { .. } => {
                self.commit_preedit();
                let at = self.at_pointer(cx);
                let from = self.caret;
                self.caret = at;
                if extends(cx) {
                    self.anchor.get_or_insert(from);
                } else {
                    self.anchor = Some(at);
                }
                true
            }
            // Only while this node holds the capture T11.2 added.
            Event::PointerMove { .. } => {
                let at = self.at_pointer(cx);
                core::mem::replace(&mut self.caret, at) != at
            }
            // pointer-cancel: what a drag selected stays selected, and the
            // release only drops an empty anchor, which equals the caret
            // and is reset by the next press (M96/T96.4).
            Event::PointerUp { .. } => {
                if self.selection().is_none() {
                    self.anchor = None;
                }
                false
            }
            _ => false,
        };
        if took {
            self.wheeled = false;
        }
        took
    }

    /// The selection a host copies: the `editing` feature's, with the
    /// clipboard.
    #[cfg(feature = "editing")]
    fn selection(&self) -> Option<&str> {
        self.selected_str()
    }

    fn compose(&mut self, c: fulgurite::event::Composition<'_>) -> bool {
        self.wheeled = false;
        TextArea::compose(self, c)
    }

    /// A paste: the `editing` feature's. Without it the trait's answer,
    /// that this node takes none.
    #[cfg(feature = "editing")]
    fn paste(&mut self, text: &str) -> Option<usize> {
        self.wheeled = false;
        Some(TextArea::paste(self, text))
    }

    /// The caret `paint` draws: its line's row at the pitch, **less the
    /// vertical scroll**, one line tall (M80/T80.5).
    fn caret_rect(&self, st: &[NodeState], i: usize) -> Option<fulgurite::display::Rect> {
        let s = st.get(i)?;
        let (pl, pt, _, _) = s.pad;
        let (cx, cy) = self.caret_at(s.font_size);
        // Where `paint` draws it, held against the box's right edge the
        // same way (M95/T95.5), and **inside the box** (M97/T97.3,
        // R-k-widgets-text-4, Q11): a box narrower than its left padding
        // put the caret back past the right edge by the final `max`.
        let w = crate::input::CARET_W;
        let x = crate::input::caret_x_in(s.pos.x + pl + cx, s.pos.x, s.size.w);
        let top = s.pos.y + pt + cy - self.scroll;
        Some([x, top, x + w, top + self.line_h])
    }

    fn node(&self, _i: usize) -> &dyn Node {
        self
    }

    fn node_mut(&mut self, _i: usize) -> &mut dyn Node {
        self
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
        node.set_role(fulgurite::observe::accesskit::Role::MultilineTextInput);
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        node.set_value(self.text.as_ref());
    }
    }
}

impl<S: TextBuffer> TextArea<S> {
    /// Name this field for a screen reader (M54/T54.3; R-h-text-7). A
    /// no-op in a build without `a11y`, which carries no name.
    pub fn set_label(&mut self, label: &'static str) {
        self.label = fulgurite::widget::SpokenName::new(label);
    }

    /// The name [`set_label`](Self::set_label) wrote. Empty when nothing
    /// did, and in a build without the core's `a11y`.
    pub fn label(&self) -> &'static str {
        self.label.get()
    }
}

impl<S: TextBuffer, A> fulgurite::event::Handlers<A> for TextArea<S> {
    fn handler(&self, _sel: fulgurite::event::NodeSel) -> Option<fn(&mut A, &EventCtx)> {
        None
    }
}
