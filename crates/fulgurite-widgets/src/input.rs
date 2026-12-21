//! A single-line text field — plan M9, Cluster B of
//! `docs/text-and-scrolling-decisions.md`.
//!
//! # What is here, and what is deliberately not
//!
//! - **The widget owns the buffer** (B1). A `Label`'s text originates in
//!   application state and the widget holds a copy; a field's text
//!   originates *at the widget*, because the user typed it there. Same
//!   rule — whoever can invalidate the shaped cache owns the storage —
//!   pointing the other way.
//! - **Edits go through methods** (B3), never a `&mut String`. Undo, IME
//!   preedit and change notification all need a seam where an edit is
//!   observed; a method boundary costs nothing today and keeps them
//!   possible.
//! - **The caret is a `Cmd::Rect`** (B4). No display-list command was
//!   added for it.
//! - **Caret-into-view happens in `layout`** (B5), after shaping, which
//!   is the first moment the caret's x is known.
//! - **No IME** (B6) and **no multi-line** (B7) in the M9 cut, and no
//!   field was reserved for either — an unused field is a claim a type
//!   does not yet earn. Both came later as their own work: composition
//!   (preedit) is this widget's since M14/T14.8 (`TextInput::compose`),
//!   and multi-line is a separate widget, `TextArea`. This field stays
//!   single-line.
//! - **The application reads the value directly**, `field.as_str()`
//!   (B8).
//!
//! # Selection — M14/T14.4
//!
//! This note used to say selection was blocked on two things the
//! framework did not have: modifier state on `Event::Key`, and pointer
//! drag, "`PointerMove` is deliberately not routed". **The second half
//! was already false when it was written.** M11/T11.2 added pointer
//! capture, and `pass::dispatch` routes `PointerMove` *directly* to a
//! captured node — which is how `Slider` has worked since. A comment
//! describing machinery in another file, which `AGENT.md` names as the
//! fragile kind, and it outlived the fact by a milestone.
//!
//! Both halves exist now. `anchor` is the other end of the selection:
//! `None` when there is none, `Some(byte)` when the caret is dragging
//! away from a fixed point. Shift+Arrow sets it from the modifiers
//! (T14.1); a drag sets it from the press and moves the caret with
//! capture. The selection is painted as a `Cmd::Rect` behind the run —
//! B4 decided the rectangle before there was anything to put in it.
//!
//! # Keys and clicks
//!
//! | input | effect |
//! |---|---|
//! | Left, Right | one grapheme (M45/T45.5) |
//! | word modifier + Left, Right | to the start of the word, to the end of the next (M45/T45.6) |
//! | Home, End | to the ends of the value; consumed even where the caret is (M95/T95.4) |
//! | PageUp, PageDown | nothing, and consumed: not the enclosing scroller's (M95/T95.4) |
//! | Shift + any of the above | extends the selection |
//! | Ctrl+A, Cmd+A | selects everything |
//! | Escape | drops the selection |
//! | a press, a drag | puts the caret, selects to the pointer |
//! | a double click | selects the word under it (M45/T45.6) |
//! | a triple click | selects everything — a single line is its own line |
//!
//! The word modifier is Ctrl, and Alt on macOS. A word is a Unicode word
//! segment holding a letter, a digit or `_` (`crate::edit`). The arrows
//! stay in the field beside a focusable sibling ([`Node::owns_arrows`],
//! M44/T44.1), with a modifier or without.
//!
//! **Most of the table is the `editing` feature's** (M92/T92.44,
//! R-g-emb-7), which `alloc` and `std` imply. Without it, the leaf tier,
//! a field keeps typing, Backspace, Delete, Left and Right (by `char`),
//! Enter, Escape, and a press and a drag; the word modifier is ignored,
//! Shift extends nothing, Home, End, PageUp, PageDown and Ctrl+A are not
//! consumed, a double or triple click is a press, and the field takes no paste and offers no
//! selection to copy. A device with a keypad pays for none of the rest
//! (`docs/results-embedded.md`, "What a small tree pays for").

// `alloc`, not the std prelude: this crate is `no_std` when the
// `std` feature is off (M13/T13.1), and absent entirely without the
// `alloc` feature (T13.4).
// Only the accesskit `extra` arg needs it, and that is observe-gated.

use fulgurite::cx::LayoutCx;
use fulgurite::desc::{NodeDesc, NodeState, NO_PARENT};
use fulgurite::display::{Color, Painter};
use fulgurite::event::{Event, EventCtx, Key};
#[cfg(feature = "editing")]
use fulgurite::event::Mods;
use fulgurite::hit::Hit;
use fulgurite::ops::{rect_of, resolve_self};
use fulgurite::style::{Seed, Style};
use fulgurite::text::{ClusterBuf, TextBuffer};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, Point, Size};

/// **The kind a [`TextInput`] answers**, a type so it costs no byte —
/// M92/T92.96 (R-g-close-49). A composite that embeds a field and must
/// keep a `textinput` rule from styling it names a kind of its own
/// (`SearchField`'s `searchinput`, M57/C5); the field's seed and its
/// instance's `kind_name` then answer the same, because both are read from
/// here. Before, the composite renamed the seed alone, and the instance
/// still answered `textinput`.
pub trait InputKind {
    /// The kind: `Widget::KIND`, the seed's, and `Node::kind_name`.
    const KIND: &'static str;
}

/// A plain text field's kind, `textinput`: what a [`TextInput`] is unless
/// it says otherwise.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlainInput;

impl InputKind for PlainInput {
    const KIND: &'static str = "textinput";
}

/// A single-line editable text field.
pub struct TextInput<S: TextBuffer = fulgurite::text::DefaultTextStorage, K: InputKind = PlainInput> {
    text: S,
    /// Caret position as a byte offset into `text`. Always on a grapheme
    /// boundary where there is an allocator, and on a `char` boundary
    /// always — every path that moves it steps through `crate::edit`.
    pub(crate) caret: usize,
    /// The provisional text an input method is composing, as a byte
    /// range into `text` (M14/T14.8).
    ///
    /// The text *is* in the buffer, so it measures, positions and
    /// scrolls like any other; what makes it provisional is that the
    /// next `Preedit` replaces exactly this range.
    preedit: Option<core::ops::Range<usize>>,
    /// The fixed end of a selection, if there is one (T14.4).
    ///
    /// `None` means no selection: the caret is a point. B6/B7 refused
    /// to *reserve* this field while nothing could move it; T14.1's
    /// modifiers and T11.2's capture are what can.
    anchor: Option<usize>,
    /// Horizontal offset so the caret stays visible in a field narrower
    /// than its content (B5). Written by `layout`.
    scroll: f32,
    /// The last shaped run's cluster boundaries (B2's separate cache:
    /// `Measured` stays one `Cell` per label, and only fields that need
    /// caret geometry pay for an array).
    clusters: S::Clusters,
    /// What `clusters` was shaped from, so an unchanged frame reshapes
    /// nothing: the text's length beside the [`MeasureKey`] every text
    /// memo builds (M45/T45.2) — the size, weight, display scale and
    /// measurer — and the text's *content* is covered because every edit
    /// goes through a method here.
    ///
    /// **No width.** A single line shapes the same run at any width, so
    /// the limit only made the agent's 1e6 px probe miss; the key's
    /// limits are [`SINGLE_LINE`]. And a scale change reshapes, which the
    /// hand-written tuple this replaced could not (R2-F6,
    /// `crates/fulgurite-widgets/tests/measure_scale_widgets.rs`).
    ///
    /// [`MeasureKey`]: fulgurite::text::MeasureKey
    shaped_key: Option<(fulgurite::text::MeasureKey, u32)>,
    /// What that shaping *returned*: the run's width and the line
    /// height, cached with the key that produced them (M26/T26.7).
    ///
    /// **`shape` already answers this.** It returns a `Size`, and this
    /// file threw it away and called `measure_weighted` on the same run
    /// on the very next line — unconditionally, every layout, including
    /// the frames the shape cache hit. Eight bytes to stop re-measuring
    /// text that has not changed.
    shaped_size: (f32, f32),
    /// The resolved left padding from the last layout.
    ///
    /// `on_event` has no `&[Style]` and no `&[NodeState]` — it gets the
    /// node's own `local` point and nothing else — so the offset from
    /// the node's edge to the first glyph has to be remembered here.
    /// The same reason the scroller keeps its measured overflow.
    pad_left: f32,
    /// The caret's colour; the text colour when `None` — M25/T25.10.
    pub caret_color: Option<Color>,
    /// The selection highlight's colour — M25/T25.10; the palette's
    /// `selection` role when `None` (M64/T64.12; it was [`selection_tint`]
    /// of the text colour).
    pub selection_color: Option<Color>,
    /// The palette's selection role, as the last layout read it
    /// (M64/T64.12): what the highlight is when `selection_color` is
    /// `None`. Read at layout because paint has no palette; a palette swap
    /// re-lays the whole tree (`Host::set_palette`), so it follows.
    /// **Under `std` only**: a firmware's `Ui` holds a field, and 4 B on
    /// every field there for a role no firmware swaps is what plan §2.1
    /// keeps off a firmware; it keeps [`selection_tint`] of the text.
    #[cfg(feature = "std")]
    theme_selection: Color,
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
    /// Shows its text and takes focus, but **edits nothing** — M57/B20.
    ///
    /// For a control that displays a value it owns elsewhere: a pick list's
    /// trigger was an editable field, so typing into one appended to the
    /// shown option ("Applexy") while the selection did not move
    /// (`docs/widget-audit.md`, PickList). Read-only, it declines text,
    /// deletion, a paste and an input method's composition (the last two
    /// since M80/T80.5), draws no caret and reports none
    /// (`Node::caret_rect`), and publishes AccessKit's read-only state
    /// (the agent's `readOnly`). `:readonly` in a stylesheet (M64/T64.6),
    /// through `Node::style_state`.
    pub read_only: bool,
    /// Shown, dimmed, while the field is empty — M57/B15. The text colour
    /// at [`PLACEHOLDER_ALPHA`], so it follows the palette and stays above
    /// 4.5:1 on the field's ground in both (`tests/text_input_b15.rs`
    /// prints the ratios).
    ///
    /// The `'static` one; a placeholder built at run time is kept in
    /// `side` (M104/T104.10) and [`TextInput::placeholder`] answers it first.
    ///
    /// **Private, behind [`TextInput::set_placeholder`]** since M94/T94.3
    /// (R-h-text-6): its width is measured with the text, on a miss of
    /// the shape memo, and a public field written after the first layout
    /// stayed unmeasured — a `Shrink` field kept an empty one's width and
    /// clipped it, across a full invalidate. The setter clears the memo.
    /// Keying the memo on the placeholder instead cost 8 B a field on the
    /// target (`Ui`'s budget, `fixtures/embedded`); the setter costs none.
    placeholder: &'static str,
    /// Set by Enter, taken by the application — M57/B15. The field has no
    /// application-state parameter to carry a handler, so a submission is
    /// a flag, the shape `PullToRefresh::take_triggered` and
    /// `Menu::take_chosen` already have.
    submitted: bool,
    /// Presses taken, wrapping. A counter, not a flag, so an owner that
    /// reads it once a frame sees a press whose release landed in the same
    /// frame — which a `pressed` bit does not survive (`Chooser` reopens on
    /// a press of its field).
    presses: u32,
    /// The placeholder's width, measured with the run while the text is
    /// empty: an empty field's content is otherwise zero wide, and a
    /// shrink field then had no room to show it in.
    placeholder_w: f32,
    /// The kind, as a type ([`InputKind`]): no byte.
    kind: core::marker::PhantomData<fn() -> K>,
    /// **Whether, and where, the value is drawn as bullets** — M104/T104.8
    /// (#12): [`TextInput::set_masked`], [`TextInput::set_mask_part`]; and
    /// a placeholder built at run time (T104.10, #17,
    /// [`TextInput::set_placeholder_str`]). Boxed, and `None` until a
    /// field is first masked or given one, so a field that uses neither
    /// pays one pointer (4 B on the target's `alloc` tier,
    /// where the unboxed fields cost 32 B on every field;
    /// `fixtures/embedded`'s `Ui` assert). `alloc` only, as the run it
    /// draws is.
    #[cfg(feature = "alloc")]
    side: Option<alloc::boxed::Box<OutOfLine>>,
}

/// The character a masked [`TextInput`] draws for each grapheme it hides
/// (M104/T104.8): U+2022, as every platform's password field.
pub const BULLET: char = '\u{2022}';

/// [`BULLET`]'s length in UTF-8.
#[cfg(feature = "alloc")]
const BULLET_LEN: usize = BULLET.len_utf8();

/// **What a field keeps out of line** (M104/T104.8, T104.10): a masked
/// field's choice and its shown run, and a placeholder built at run time.
/// Boxed and allocated only when one of them is first used, so a field that
/// uses neither pays one pointer.
#[cfg(feature = "alloc")]
#[derive(Default)]
struct OutOfLine {
    /// A placeholder set with [`TextInput::set_placeholder_str`] (T104.10,
    /// #17), which [`TextInput::placeholder`] answers in place of the
    /// `'static` one while it is `Some`.
    placeholder: Option<alloc::string::String>,
    /// Masked now; kept with `part` across a reveal.
    on: bool,
    part: Option<fn(&str) -> core::ops::Range<usize>>,
    /// What a masked field shows: its value with one [`BULLET`] for each
    /// grapheme of the masked part, built where the run is shaped, so the
    /// clusters, the paint, the published value and the probe all read
    /// one string.
    shown: alloc::string::String,
    /// The part of the value `shown` replaced with bullets at the last
    /// shaping, and how many graphemes it held: what maps an offset in the
    /// value to one in `shown` and back ([`TextInput::shown_at`]).
    at: core::ops::Range<usize>,
    n: usize,
}

/// Whether Shift extends the selection: the `editing` feature's, so
/// without it a key or a press moves the caret and collapses it. A
/// `TextArea` asks the same (M92/T92.45, R-g-close-50).
#[inline]
pub(crate) fn extends(cx: &EventCtx) -> bool {
    #[cfg(feature = "editing")]
    {
        cx.mods.has(Mods::SHIFT)
    }
    #[cfg(not(feature = "editing"))]
    {
        let _ = cx;
        false
    }
}

/// A placeholder's alpha over the text colour, out of 255: 68%. 62% read
/// 4.55:1 on white — over the bound by a hair a slightly lighter text
/// colour would take away.
pub const PLACEHOLDER_ALPHA: u16 = 0xad;

impl<S: TextBuffer, K: InputKind> Default for TextInput<S, K> {
    fn default() -> Self {
        TextInput {
            text: S::default(),
            caret: 0,
            anchor: None,
            preedit: None,
            scroll: 0.0,
            clusters: S::Clusters::default(),
            shaped_key: None,
            shaped_size: (0.0, 0.0),
            pad_left: 0.0,
            caret_color: None,
            selection_color: None,
            #[cfg(feature = "std")]
            theme_selection: fulgurite::style::Palette::LIGHT.selection,
            label: fulgurite::widget::SpokenName::NONE,
            read_only: false,
            placeholder: "",
            submitted: false,
            presses: 0,
            placeholder_w: 0.0,
            kind: core::marker::PhantomData,
            #[cfg(feature = "alloc")]
            side: None,
        }
    }
}

impl<S: TextBuffer, K: InputKind> TextInput<S, K> {

    pub fn new(text: &str) -> Self {
        let mut f = TextInput::default();
        f.set_str(text);
        f
    }

    /// The current value (B8: the application reads it directly).
    pub fn as_str(&self) -> &str {
        self.text.as_ref()
    }

    /// **What the field shows**: the value, or while it is masked the value
    /// with one [`BULLET`] for each grapheme of its masked part — M104/T104.8.
    /// A composite that publishes its field's text (`Combobox`,
    /// `SearchField`) publishes this, so a masked field inside one tells a
    /// reader what it tells the eye. As shaped by the last layout: empty for
    /// a masked field never laid out.
    pub fn shown(&self) -> &str {
        #[cfg(feature = "alloc")]
        if let Some(m) = self.live_mask() {
            return &m.shown;
        }
        self.text.as_ref()
    }

    /// Caret byte offset.
    pub fn caret(&self) -> usize {
        self.caret
    }

    /// Replace the whole value and put the caret at the end.
    ///
    /// **Drops the selection and any composition in progress**: both are
    /// byte ranges into the old value. A kept composition range made the
    /// next `Preedit` remove bytes past the new value's end and panic
    /// (R-widgets-text-1, `docs/results-review-26ff183.md`).
    ///
    /// **Keeps no line break** (M98/R-m-close-4), as typing and paste do, so
    /// the field's line helpers and every measurer read the same lines;
    /// any other character is kept as given.
    pub fn set_str(&mut self, s: &str) -> bool {
        // The line breaks the field keeps (M98/R-m-close-4).
        let kept = crate::edit::line_breaks(s, false);
        let s: &str = &kept;
        let changed = self.text.as_ref() != s;
        self.text.set_from_str(s);
        self.caret = self.text.as_ref().len();
        self.anchor = None;
        self.preedit = None;
        self.invalidate();
        changed
    }

    /// The selected byte range, or `None` when nothing is selected.
    ///
    /// Always ordered: a selection dragged leftwards reports the same
    /// range as one dragged rightwards, because a caller wants to slice
    /// with it.
    pub fn selection(&self) -> Option<core::ops::Range<usize>> {
        let a = self.anchor?;
        let (lo, hi) = if a <= self.caret { (a, self.caret) } else { (self.caret, a) };
        (lo < hi).then_some(lo..hi)
    }

    /// The selected text, or `None`.
    pub fn selected_str(&self) -> Option<&str> {
        let r = self.selection()?;
        self.text.as_ref().get(r)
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

    /// Drop the selection, keeping the caret where it is.
    pub fn clear_selection(&mut self) -> bool {
        self.anchor.take().is_some()
    }

    /// Delete the selection if there is one. Returns whether it deleted.
    ///
    /// Every edit calls this first: typing over a selection replaces it,
    /// which is the behaviour a user expects and the one a field without
    /// it gets subtly wrong.
    pub fn delete_selection(&mut self) -> bool {
        self.commit_preedit();
        let Some(r) = self.selection() else {
            self.anchor = None;
            return false;
        };
        self.text.remove_range(r.clone());
        self.caret = r.start;
        self.anchor = None;
        self.invalidate();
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

    /// Apply one composition step (M14/T14.8).
    ///
    /// Returns whether anything changed. A bounded storage may
    /// **refuse** the provisional text, which is the T13.5 bug in a new
    /// place: the range is recorded from what the buffer actually took,
    /// not from what was offered, so a refused preedit leaves no range
    /// pointing past the end.
    pub fn compose(&mut self, c: fulgurite::event::Composition<'_>) -> bool {
        // **Read-only edits nothing, composed text included** (M57/B20's
        // rule, which this did not follow): a pick list's trigger took an
        // input method's preedit into its shown option, and answered no
        // caret for it. Found by `tests/caret_rect.rs` (M80/T80.5).
        if self.read_only {
            return false;
        }
        // Whatever was provisional goes first, in every arm: a preedit
        // replaces it, a commit supersedes it, a cancel drops it.
        let had = self.preedit.take();
        if let Some(r) = had.clone() {
            self.text.remove_range(r.clone());
            self.caret = r.start;
            // **And the anchor** (M94/T94.2, R-h-text-1): one set while
            // the range was live may point into what was just removed,
            // past the end, and the insert below would delete that
            // selection. Every move and press commits first, so this is
            // the backstop for a caller that moved the caret without.
            self.anchor = None;
            self.invalidate();
        }
        let (text, cursor) = match c {
            fulgurite::event::Composition::Cancel => return had.is_some(),
            fulgurite::event::Composition::Preedit(t, cursor) => (t, cursor),
            fulgurite::event::Composition::Commit(t) => (t, None),
        };
        // **The single-line filter a paste applies** — M97/T97.3,
        // R-k-widgets-text-1: an input method's commit (or preedit) of
        // "line one\nline two\t!" kept both control characters in a
        // field typing and paste keep them out of. Paste's filter is the
        // `editing` feature's, which no leaf firmware links
        // (`scripts/check_text.sh`, M92/T92.44); there, where no input
        // method runs, a composition carrying a control character is
        // refused whole, at the cost of a loop.
        #[cfg(feature = "editing")]
        let kept = crate::edit::printable(text, false);
        #[cfg(feature = "editing")]
        let text: &str = &kept;
        #[cfg(not(feature = "editing"))]
        if text.chars().any(|c| c.is_control() || fulgurite::text::ends_line(c)) {
            return had.is_some();
        }
        if text.is_empty() {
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
            // T100.31, R-o-platform-2), inside what the buffer took and on
            // a grapheme boundary; no cursor leaves it at the end.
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

    /// Whether the storage takes `s` once the selection it would replace
    /// is gone — M95/T95.5 (R-i-close-4). Asked **before** the selection
    /// is deleted, so a refused edit changes nothing.
    fn fits(&self, s: &str) -> bool {
        let freed = self.selection().map_or(0, |r| r.len());
        s.len() <= self.text.room().saturating_add(freed)
    }

    /// Paste `text` as one edit — M45/T45.7. A single line keeps no line
    /// break: `\r\n`, `\r` and `\n` are dropped, as is every other
    /// control character, and the rest goes through [`TextInput::insert`],
    /// the path typing takes, so it replaces a selection and moves the
    /// caret exactly as typing would. Returns the characters kept: 0 when
    /// the storage refused, since a bounded storage takes all or nothing.
    pub fn paste(&mut self, text: &str) -> usize {
        // Read-only keeps nothing, for `compose`'s reason (M80/T80.5).
        if self.read_only {
            return 0;
        }
        let kept = crate::edit::printable(text, false);
        let n = kept.chars().count();
        if n > 0 && self.insert(&kept) {
            n
        } else {
            0
        }
    }

    /// Move the caret, extending the selection or collapsing it.
    ///
    /// `extend` is "Shift is held". This is the one place the anchor is
    /// created and destroyed, so the rule is stated once: extending from
    /// no selection anchors where the caret *was*; not extending drops
    /// the anchor.
    ///
    /// Returns whether a selection was dropped, which is a change even
    /// when the caret did not move: End at the end of a selected value
    /// collapses it, and an arm answering "unchanged" then would leave
    /// the highlight painted and let the key reach an ancestor
    /// (M45/T45.6).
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

    /// Insert at the caret and advance it (B3).
    ///
    /// Keeps no line break, as [`Self::set_str`] does.
    pub fn insert(&mut self, s: &str) -> bool {
        self.inserted(s).is_some()
    }

    /// [`Self::insert`], answering where the inserted text ends (`None`
    /// when nothing was inserted) — M100/T100.6. The caret may be past it:
    /// it is on the first grapheme boundary at or after it.
    fn inserted(&mut self, s: &str) -> Option<usize> {
        // The line breaks the field keeps (M98/R-m-close-4).
        let kept = crate::edit::line_breaks(s, false);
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
        // Typing over a selection replaces it.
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
        self.invalidate();
        Some(end)
    }

    /// Delete the character before the caret. Returns whether anything
    /// was removed.
    pub fn backspace(&mut self) -> bool {
        self.commit_preedit();
        if self.delete_selection() {
            return true;
        }
        let Some(prev) = self.prev_boundary(self.caret) else { return false };
        self.text.remove_range(prev..self.caret);
        self.caret = prev;
        self.invalidate();
        true
    }

    /// Delete the character after the caret.
    pub fn delete(&mut self) -> bool {
        self.commit_preedit();
        if self.delete_selection() {
            return true;
        }
        let Some(next) = self.next_boundary(self.caret) else { return false };
        self.text.remove_range(self.caret..next);
        self.invalidate();
        true
    }

    /// What is shown, dimmed, while the field is empty: the text
    /// [`TextInput::set_placeholder_str`] set, if any, else the `'static`
    /// one [`TextInput::set_placeholder`] set.
    pub fn placeholder(&self) -> &str {
        #[cfg(feature = "alloc")]
        if let Some(p) = self.side.as_deref().and_then(|s| s.placeholder.as_deref()) {
            return p;
        }
        self.placeholder
    }

    /// Set the placeholder, and measure it at the next layout — M94/T94.3,
    /// R-h-text-6. Returns whether what is shown changed. Drops a placeholder
    /// [`TextInput::set_placeholder_str`] set.
    pub fn set_placeholder(&mut self, p: &'static str) -> bool {
        let changed = self.placeholder() != p;
        #[cfg(feature = "alloc")]
        if let Some(side) = self.side.as_deref_mut() {
            side.placeholder = None;
        }
        self.placeholder = p;
        if changed {
            self.invalidate();
        }
        changed
    }

    /// **Set a placeholder built at run time** — M104/T104.10 (#17), such
    /// as "2 (the latest)" from data. Copied into the field's out-of-line
    /// slot, reusing its buffer, so a `String` need not be leaked to get a
    /// `'static` one. Compared by content: returns whether what is shown
    /// changed, and only then is it measured again. `alloc` only; a field
    /// that is never given one stores nothing more.
    #[cfg(feature = "alloc")]
    pub fn set_placeholder_str(&mut self, p: &str) -> bool {
        if self.placeholder() == p {
            return false;
        }
        let side = self.side.get_or_insert_with(Default::default);
        let mut buf = side.placeholder.take().unwrap_or_default();
        buf.clear();
        buf.push_str(p);
        side.placeholder = Some(buf);
        self.invalidate();
        true
    }

    /// How many presses this field has taken, wrapping: compare with the
    /// last count seen to learn that a press happened since.
    pub fn presses(&self) -> u32 {
        self.presses
    }

    /// Whether Enter was pressed since the last call — and clears it.
    pub fn take_submitted(&mut self) -> bool {
        core::mem::take(&mut self.submitted)
    }

    /// Move the caret one character left; returns whether it moved.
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

    /// Move the caret to the start of the word it is in, or of the one
    /// before it (M45/T45.6); returns whether it moved.
    ///
    /// On the run the field shows (M104/T104.8): a masked part is crossed
    /// whole, its words untold.
    pub fn move_word_left(&mut self) -> bool {
        match crate::edit::prev_word(self.shown(), self.shown_at(self.caret)).map(|v| self.value_at(v)) {
            Some(p) => core::mem::replace(&mut self.caret, p) != p,
            None => false,
        }
    }

    /// Move the caret to the end of the next word (M45/T45.6).
    pub fn move_word_right(&mut self) -> bool {
        match crate::edit::next_word(self.shown(), self.shown_at(self.caret)).map(|v| self.value_at(v)) {
            Some(n) => core::mem::replace(&mut self.caret, n) != n,
            None => false,
        }
    }

    pub fn move_home(&mut self) -> bool {
        core::mem::replace(&mut self.caret, 0) != 0
    }

    pub fn move_end(&mut self) -> bool {
        let end = self.text.as_ref().len();
        core::mem::replace(&mut self.caret, end) != end
    }

    /// The grapheme boundary before `at`, if any — `crate::edit`
    /// (M45/T45.5): a combining accent, a ZWJ sequence and a flag are each
    /// crossed whole, and a multi-byte character is never split, or the
    /// next slice panics. This is the operation the shaping seam's byte
    /// offsets are mapped back to the caller's string for (T7.2b).
    fn prev_boundary(&self, at: usize) -> Option<usize> {
        crate::edit::prev_boundary(self.text.as_ref(), at)
    }

    fn next_boundary(&self, at: usize) -> Option<usize> {
        crate::edit::next_boundary(self.text.as_ref(), at)
    }

    fn invalidate(&mut self) {
        self.shaped_key = None;
    }

    /// The text line's box inside the field, in logical px: across, the
    /// padded box; down, one line.
    ///
    /// **The line, centred; the padding is horizontal room, not a
    /// vertical clip.** The text used to start at the top padding and be
    /// clipped to the padded box, so a field squeezed shorter than
    /// padding + line cut its own text: a `SearchField`'s pill gives its
    /// field 22 px, the field kept 6 + 6 of it, and a 20 px line showed a
    /// 10 px slice of its tops with the field's own fill below. The line
    /// sits in the middle of the padded box when it fits there, and of
    /// the whole box when it does not. `paint` draws the run and the
    /// caret in it, and `caret_rect` reports the caret from it
    /// (M80/T80.5).
    #[inline]
    fn line_box(&self, s: &NodeState) -> [f32; 4] {
        let r = rect_of(s);
        let (pl, pt, pr, pb) = s.pad;
        let line = if self.shaped_size.1 > 0.0 { self.shaped_size.1 } else { (r[3] - r[1] - pt - pb).max(0.0) };
        let (bh, ih) = (r[3] - r[1], r[3] - r[1] - pt - pb);
        let top = if ih >= line { r[1] + pt + (ih - line) / 2.0 } else { r[1] + (bh - line) / 2.0 };
        [r[0] + pl, top, r[2] - pr, top + line]
    }

    /// X of the caret within the run, from the shaped clusters.
    ///
    /// With no clusters — `BlockMetrics` reports none, deliberately
    /// (T7.2b) — the caret is at its character column, as `x_of` says.
    fn caret_x(&self) -> f32 {
        self.x_of(self.caret)
    }

    /// The x of a byte offset within the run — `caret_x` generalised,
    /// so the selection rect and the caret cannot disagree about where a
    /// boundary is.
    ///
    /// **The byte is looked up exactly** — M81/T81.5. It was the first
    /// cluster with `byte >= at`, which is the same thing while every
    /// offset has one place; at a direction change an offset has two (the
    /// ending run's trailing edge, then what follows), and the caret is
    /// the second, as [`crate::caret::at`] says for all three text
    /// widgets. So the end of the text is the trailing insertion point,
    /// at the paragraph direction's end: the run's right end for a
    /// left-to-right paragraph (M57/B15: the last cluster's *start* put
    /// the caret before the last glyph), its left end for a right-to-left
    /// one. With no clusters at all (the `BlockMetrics` stand-in) every
    /// offset, the end included, is its character column at the run's
    /// advance a byte (M95/T95.19, R-i-close-10: it was the run's end for
    /// every offset but 0, so a caret moved left from the end stayed drawn
    /// there; M98/T98.31, R-m-widgets-text-5: the end was still the run's
    /// width, so `"é"`'s end caret sat a column past its glyph). The
    /// stand-in measures a *byte* at half the font size, which is its
    /// documented model and stays the field's width, and the block canvas
    /// draws a *character* at that advance, so the column counts
    /// characters and a multi-byte run is wider than its drawn text.
    ///
    /// **On the run the field shows** (M104/T104.8): a masked field's
    /// offset is mapped to its bullets first ([`TextInput::shown`]).
    fn x_of(&self, at: usize) -> f32 {
        let at = self.shown_at(at);
        let run_w = self.shaped_size.0;
        let cl = self.clusters.as_slice();
        if cl.is_empty() {
            let text = self.shown();
            if at == 0 || text.is_empty() {
                return 0.0;
            }
            let advance = run_w / text.len() as f32;
            // Characters before `at`: the bytes that start one (not a
            // UTF-8 continuation byte), which costs the firmware less
            // than a `chars()` walk. The end is a column too (M98/T98.31,
            // R-m-widgets-text-5): it was the run's width, a byte measure,
            // so after a multi-byte character the end caret sat right of
            // the last character drawn.
            let col = text.as_bytes()[..at.min(text.len())].iter().filter(|&&b| (b as i8) >= -0x40).count();
            return col as f32 * advance;
        }
        crate::caret::at(cl, at).map_or(run_w, |c| c.x)
    }

    /// Byte offset nearest an x within the run — a click's landing spot:
    /// **the nearest leading edge** (M81/T81.5), a direction change's
    /// trailing edge and the text's end included, each a cluster — and
    /// each on a grapheme boundary (M91/T91.25), as the field's caret
    /// always is.
    ///
    /// **The text's end wins a tie** (M81/T81.6). In a right-to-left
    /// paragraph whose last run is left to right (`שלום world 123`) the
    /// end sits at x 0, where the first Latin letter's leading edge is
    /// too: one place, two offsets. A click there — or in the padding
    /// beyond it — is a click past the line's end, as it is past a
    /// left-to-right line's right end, so it lands at the end.
    ///
    /// **With no clusters (the stand-in), the nearest column** (M96/T96.15,
    /// R-j-text-3): `x_of`'s inverse, so a press lands on the character
    /// the block canvas drew there. It answered the text's end for every
    /// press, so a click, a Shift+click and a drag all put the caret last.
    ///
    /// **On the run the field shows** (M104/T104.8): found among a masked
    /// field's bullets, one a grapheme, and mapped back to the value.
    fn offset_at(&self, x: f32) -> usize {
        self.value_at(self.shown_offset_at(x))
    }

    /// [`TextInput::offset_at`] in [`TextInput::shown`]'s offsets.
    fn shown_offset_at(&self, x: f32) -> usize {
        let cl = self.clusters.as_slice();
        let len = self.shown().len();
        if cl.is_empty() {
            let text = self.shown();
            let mut best = (f32::INFINITY, len);
            // `x_of`'s columns, counted as the walk goes rather than
            // asked of `x_of` per character, which counts from the start.
            let advance = if len == 0 { 0.0 } else { self.shaped_size.0 / len as f32 };
            for (col, (b, _)) in text.char_indices().chain(core::iter::once((len, ' '))).enumerate() {
                // The end at its column too, as `x_of` answers it
                // (M98/T98.31): the run's width put a press just past a
                // multi-byte run's last character on the one before it.
                let at = col as f32 * advance;
                let d = (at - x).abs();
                if d < best.0 && crate::edit::is_boundary(text, b) {
                    best = (d, b);
                }
            }
            return best.1;
        }
        // The end of the text is a place a click can land too: only
        // cluster *starts* were candidates, so a click past the last
        // character put the caret before it (M57/B15). A measurer reports
        // that end as a cluster, at the paragraph direction's end; the
        // run's right end stands in only where none does — as the
        // candidate it was, a click at a right-to-left run's right end
        // tied its first letter and won (M81/T81.5).
        let mut best = match cl.last() {
            Some(c) if c.byte as usize == len => (f32::INFINITY, len),
            _ => ((self.shaped_size.0 - x).abs(), len),
        };
        // **Only a grapheme boundary is a candidate** (M91/T91.25,
        // R-widgets-text-4): a cluster per character put a press in the
        // middle of a flag or between a letter and its accent. Asked only
        // of a cluster that would win, so a drag over a long value pays
        // for the few that do.
        let text = self.shown();
        for c in cl {
            let d = (c.x - x).abs();
            if (d < best.0 || (d == best.0 && c.byte as usize == len)) && crate::edit::is_boundary(text, c.byte as usize) {
                best = (d, c.byte as usize);
            }
        }
        best.1
    }

    /// The x spans `range` covers in the run, through
    /// [`crate::caret::spans`]: each selected cluster from its leading to
    /// its trailing edge, contiguous ones joined. With no clusters (the
    /// stand-in), the one span between the range's ends.
    ///
    /// **The run's width is the line's end** (M91, R-l-4): a full
    /// `InlineText<N>` shapes into `InlineClusters<N>`, which holds every
    /// character's leading edge but not the end the measurer reports
    /// after them, so the last character had no trailing edge and its
    /// tint was zero wide. `ends` answers for a cluster with nothing
    /// after it, which only a cut-short buffer has.
    fn spans(&self, range: core::ops::Range<usize>, mut f: impl FnMut(f32, f32)) {
        let cl = self.clusters.as_slice();
        if cl.is_empty() {
            return f(self.x_of(range.start), self.x_of(range.end));
        }
        // In the shown run's offsets (M104/T104.8), as the clusters are.
        let range = self.shown_at(range.start)..self.shown_at(range.end);
        crate::caret::spans(cl, range, &[self.shaped_size.0], 0, &mut |a, b, _| f(a, b));
    }
}

/// The limits a single-line field's shaped key is built with: none. Its
/// run is shaped unbounded (B7), so no width it is offered changes it.
const SINGLE_LINE: Constraints =
    Constraints { min_w: 0.0, max_w: f32::INFINITY, min_h: 0.0, max_h: f32::INFINITY };

/// The caret's width in logical px: `paint` draws it and lets its clip
/// run this far into the right padding, `caret_rect` reports it, and
/// `place` reserves what the padding cannot hold (M80/T80.5).
pub(crate) const CARET_W: f32 = 1.0;

/// **A caret's left edge held inside its node's box** — M97/T97.3
/// (R-k-widgets-text-4, the owner's Q11): `x` clamped to
/// `left..=left + width - CARET_W`, so the reported caret never passes the
/// box's right edge and never leaves it to the left; a box narrower than
/// the caret answers its own left edge. What `caret_rect` reports for
/// [`TextInput`] and [`TextArea`](crate::TextArea), where an input
/// method opens its candidate window.
pub(crate) fn caret_x_in(x: f32, left: f32, width: f32) -> f32 {
    x.min(left + width - CARET_W).max(left)
}

/// A selection highlight derived from the foreground colour at low alpha
/// — **the default until M64/T64.12**, when the palette's `selection` role
/// replaced it (a theme can now set it, `@theme { selection: … }`); kept
/// for an application that sets `selection_color` to it.
///
/// **A default, not the only answer**, since M25/T25.10: a field that
/// wants a different highlight sets its `selection_color`. It is not a
/// `Style` field because paint only has `NodeState`, whose size
/// `fixtures/embedded` asserts (96 B since M63/T63.6; 76 when this was
/// decided) — four bytes times every node of every tree for a colour one
/// widget uses. A field on the widget
/// costs bytes only where a text field is.
///
/// The derivation works in both light and dark themes because it tints
/// with the *text* colour, which is by construction the one that
/// contrasts with the field. The canvas blends alpha, so the glyphs —
/// painted after this rect — stay readable through it.
pub fn selection_tint(fg: Color) -> Color {
    Color(fg.0, fg.1, fg.2, 64)
}

impl<S: TextBuffer, K: InputKind> Widget for TextInput<S, K> {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] =
        &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::FOCUSABLE)];

    const KIND: &'static str = K::KIND;

    fn type_defaults() -> Style {
        Style {
            padding: fulgurite::style::Edges { left: 8.0, right: 8.0, top: 6.0, bottom: 6.0 },
            // An I-beam over editable text, without the application
            // having to write a rule for it (T14.6).
            cursor: fulgurite::style::Cursor::Text,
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
        ])).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Text))];
}

impl<S: TextBuffer, K: InputKind> Node for TextInput<S, K> {
    fulgurite::node_count!();
    /// Arrows move a caret, so they never leave this control
    /// (M44/T44.1; [`Node::owns_arrows`]).
    fn owns_arrows(&self) -> bool {
        true
    }

    fn kind_name(&self) -> &'static str {
        K::KIND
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
        #[cfg(feature = "std")]
        {
            self.theme_selection = cx.palette.selection;
        }
        if !me.visible {
            return fulgurite::ops::hide_subtree(st, i, limits, 1);
        }
        let px = me.font_size;
        let key = (fulgurite::text::MeasureKey::new(cx, SINGLE_LINE.max_w, SINGLE_LINE.max_h, &me), self.text.as_ref().len() as u32);
        // A single line: shaped against no width limit, because wrapping
        // is what a field does not do (B7) and clamping the shape to the
        // box would move the clusters every time the field scrolled.
        if self.shaped_key != Some(key) {
            self.clusters.clear();
            // A masked field shapes the bullets it shows (M104/T104.8).
            #[cfg(feature = "alloc")]
            self.reshape_mask();
            #[cfg(feature = "alloc")]
            // The field, not `live_mask`: a disjoint borrow beside the
            // clusters the shaper writes.
            let shown: &str = match self.side.as_deref() {
                Some(m) if m.on => &m.shown,
                _ => self.text.as_ref(),
            };
            #[cfg(not(feature = "alloc"))]
            let shown: &str = self.text.as_ref();
            let run = cx.text.shape(
                shown,
                px,
                me.font_weight,
                f32::INFINITY,
                &mut self.clusters,
            );
            self.shaped_size = (run.w, cx.text.line_height(px));
            self.placeholder_w = if self.text.as_ref().is_empty() && !self.placeholder().is_empty() {
                cx.text.measure_weighted(self.placeholder(), px, me.font_weight, f32::INFINITY).w
            } else {
                0.0
            };
            self.shaped_key = Some(key);
        }
        let (run_w, line) = self.shaped_size;

        let content = Size { w: run_w.max(self.placeholder_w), h: line };
        let padded =
            Size { w: content.w + me.padding.horizontal(), h: content.h + me.padding.vertical() };
        let size = resolve_self(limits, &me, padded);

        self.pad_left = me.padding.left;

        fulgurite::ops::record_painted(st, i, limits, size, &me)
    }

    fulgurite::observe_items! {
    /// Measure without touching what paint reads — M41/T41.4, R1-F5.
    ///
    /// The provided probe is `layout`, and `layout` writes the scroll
    /// offset (and the padding it is drawn against, and the shaped
    /// clusters) from the limits it is handed. The agent's audit probes
    /// every leaf at 1e6 and 2e6 px, so after `frame_done` a scrolled
    /// field held a scroll of zero; under `Everything` the next layout put
    /// it back, and under `Boundaries` an unrelated hover left the field
    /// unmarked and paint drew the probe's scroll
    /// (`crates/fulgurite-agent/tests/audit_is_inert.rs`).
    ///
    /// The run is shaped against no width limit, so its width does not
    /// depend on the probe's box: the memo answers when it is warm — its
    /// key has no width since M45/T45.2, so the probe asks it the same
    /// question `layout` does — and a cold one is measured into a local
    /// and not kept.
    ///
    /// **The placeholder too** (M94, R-h-close-1): `layout` sizes the
    /// content as the wider of the run and an empty field's placeholder,
    /// and this took the run alone, so the audit measured an empty field
    /// with a placeholder at its padding's width. Warm, the memo's
    /// `placeholder_w` is current (`set_placeholder` clears the memo);
    /// cold, it is measured into a local as the run is.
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
        let key = (fulgurite::text::MeasureKey::new(cx, SINGLE_LINE.max_w, SINGLE_LINE.max_h, &me), self.text.as_ref().len() as u32);
        let warm = self.shaped_key == Some(key);
        let content = if warm {
            Size { w: self.shaped_size.0.max(self.placeholder_w), h: self.shaped_size.1 }
        } else {
            // What `layout` would shape: a masked field's bullets
            // (M104/T104.8), built into a local, as the run is not kept.
            #[cfg(feature = "alloc")]
            let local;
            #[cfg(feature = "alloc")]
            let shown: &str = match self.mask_region() {
                Some(m) => {
                    let mut out = alloc::string::String::new();
                    shown_into(self.text.as_ref(), &m, &mut out);
                    local = out;
                    &local
                }
                None => self.text.as_ref(),
            };
            #[cfg(not(feature = "alloc"))]
            let shown: &str = self.text.as_ref();
            let run = cx.text.measure_weighted(shown, px, me.font_weight, f32::INFINITY);
            let hint = if self.text.as_ref().is_empty() && !self.placeholder().is_empty() {
                cx.text.measure_weighted(self.placeholder(), px, me.font_weight, f32::INFINITY).w
            } else {
                0.0
            };
            Size { w: run.w.max(hint), h: cx.text.line_height(px) }
        };
        let padded =
            Size { w: content.w + me.padding.horizontal(), h: content.h + me.padding.vertical() };
        fulgurite::ops::settle(st, i, limits, padded, &me)
    }
    }

    /// **The scroll is decided here, against the final box — never in
    /// `layout`.** B5 brought the caret into view in `layout`, which runs
    /// for every *measure* as well as for the frame: a parent that sizes
    /// its children loosely before placing them, and the agent's audit
    /// under a million-pixel box, each laid the field out wider than it
    /// is, so the run "fitted", the scroll clamped to 0, and the frame's
    /// own layout could only put the caret at the right edge again. The
    /// view jumped on every click of a full field (reported from the live
    /// window) — the `Repeat` defect of M27/T27.10 in a text field, with
    /// the same answer: layout derives, `place` decides.
    ///
    /// **The caret's own width is shown** — M80/T80.5. The view kept the
    /// caret's *left edge* in the padded box and the clip ended there, so
    /// a caret at the end of a full field was drawn one pixel wide wholly
    /// outside the clip: a full field showed no caret at all. Found by
    /// `shell/tests/ime_area.rs`, whose reference is the painted caret
    /// column. `paint` now lets the clip run `CARET_W` into the right
    /// padding, and only what that padding cannot hold (`spill`, zero for
    /// any padding of a pixel or more) is reserved here, so a field sized
    /// to its text does not scroll when its caret reaches the end.
    fn place(&mut self, at: Point, _style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = at;
        let (pl, _, pr, _) = st[i].pad;
        let inner_w = (st[i].size.w - pl - pr).max(0.0);
        let spill = (CARET_W - pr).max(0.0);
        let room = (inner_w - spill).max(0.0);
        let cx_pos = self.caret_x();
        if cx_pos - self.scroll > room {
            self.scroll = cx_pos - room;
        }
        if cx_pos < self.scroll {
            self.scroll = cx_pos;
        }
        // The run's end is the further of its measured width and the
        // caret's x: a shaper's last cluster boundary is the unrounded pen
        // (580.14 against a 580 width for the gate's long run), and a
        // clamp at the width alone cut that fraction of the caret off.
        let end = self.shaped_size.0.max(cx_pos);
        self.scroll = fulgurite::num::clamp(self.scroll, 0.0, (end + spill - inner_w).max(0.0));
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = rect_of(s);
        fulgurite::ops::fill(st, i, out);
        out.rounded_rect(r, s.bg, s.radius);
        fulgurite::ops::border(st, i, out);

        let inner = self.line_box(s);
        // The text may be wider than the field; the clip is what keeps
        // it inside, exactly as a scroller's content is kept inside
        // (A1's scoped containment, one widget down). Across, the
        // padding, plus the caret's width into the right padding so a
        // caret at the end of a full field shows (M80/T80.5, `place`);
        // down, the box — a glyph is never cut by padding.
        out.push_clip([inner[0], r[1], (inner[2] + CARET_W).min(r[2]), r[3]]);
        let x = inner[0] - self.scroll;
        // B4 decided the selection is an ordinary rect, and it is
        // painted *before* the run so the text sits on top of it —
        // a selection drawn after would hide the glyphs it highlights.
        // One rect per visually contiguous span (M81/T81.5,
        // `caret::spans`): a selection across a direction change is two.
        if let Some(sel) = self.selection() {
            #[cfg(feature = "std")]
            let tint = self.selection_color.unwrap_or(self.theme_selection);
            #[cfg(not(feature = "std"))]
            let tint = self.selection_color.unwrap_or_else(|| selection_tint(s.fg));
            self.spans(sel, |a, b| out.rect([x + a, inner[1], x + b, inner[3]], tint));
        }
        // **The run's rect holds the whole run, never just the visible part
        // of it.** A text rect's width is the width the glyphs are laid
        // out in, and a run wider than it *wraps*. The field passed the
        // visible width, from the scrolled start to the right padding, which
        // with the caret at the end *is* the run's width, to the float: a
        // 235 px word in a 234.84 px rect went to a second line, under the
        // clip, and a full field went blank on every other keystroke
        // (reported from the live window). M45/T45.1 had widened it to
        // `max(run, visible)`, which is the same number in that case. A field
        // never wraps (B7), so the
        // rect is the shaped run rounded up with a pixel to spare, and the
        // clip alone decides what shows.
        let whole = |w: f32| x + fulgurite::num::ceil(w) + 1.0;
        if self.text.as_ref().is_empty() && !self.placeholder().is_empty() {
            let dim = Color(s.fg.0, s.fg.1, s.fg.2, (s.fg.3 as u16 * PLACEHOLDER_ALPHA / 0xff) as u8);
            out.text_weighted([x, inner[1], whole(self.placeholder_w).max(inner[2]), inner[3]], self.placeholder(), s.font_size, s.font_weight, dim);
        } else {
            // What the field shows: a masked field's bullets (M104/T104.8).
            out.text_weighted(
                [x, inner[1], whole(self.shaped_size.0).max(inner[2]), inner[3]],
                self.shown(),
                s.font_size,
                s.font_weight,
                s.fg,
            );
        }
        // B4: the caret is an ordinary rect. Only in the focused field —
        // a caret in every field at once is the tell that focus is not
        // actually being tracked.
        // The composing run is underlined, which is how every platform
        // shows "this is not committed yet" (T14.8).
        if let Some(pre) = self.preedit.clone() {
            self.spans(pre, |a, b| out.rect([x + a, inner[3] - 2.0, x + b, inner[3] - 1.0], s.fg));
        }
        if s.focused && !self.read_only {
            let cx_pos = inner[0] - self.scroll + self.caret_x();
            out.rect([cx_pos, inner[1], cx_pos + CARET_W, inner[3]], self.caret_color.unwrap_or(s.fg));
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

    /// C3: the field edits itself.
    ///
    /// Returns `true` only when something actually changed, so an
    /// unhandled key still reaches an ancestor — the same contract the
    /// scroller's chaining relies on (C4).
    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        let changed = match ev {
            // **Focus leaving commits a composition** — M91/T91.27, D1
            // (`docs/plan-review-fixes-26ff183.md`): the user saw the
            // text, as Windows and GTK keep it on blur. It stayed
            // provisional, underlined in a field nobody was typing in, and
            // the next composition anywhere replaced it. The text is
            // already in the value, so no byte changes and nothing is
            // reported; **not consumed**, so a composite whose part this
            // is (a combobox closing its list) still hears the blur. The
            // host marks the node focus left, so the underline goes.
            Event::Focus { gained: false } if cx.target == cx.node => {
                self.commit_preedit();
                false
            }
            Event::Text { .. } | Event::Key { key: Key::Backspace | Key::Delete, down: true } if self.read_only => false,
            // A single line keeps no line ending (M98/T98.6,
            // R-m-widgets-text-1): U+2028 and U+2029 are not control
            // characters, and every measurer breaks at them.
            Event::Text { ch } if !ch.is_control() && !fulgurite::text::ends_line(*ch) => {
                let mut buf = [0u8; 4];
                self.insert(ch.encode_utf8(&mut buf));
                true
            }
            Event::Key { key: Key::Backspace, down: true } => self.backspace(),
            Event::Key { key: Key::Delete, down: true } => self.delete(),
            // Shift extends the selection, anything else collapses it.
            // `moved` is called with where the caret *was*, because that
            // is the anchor a fresh selection starts from (T14.4).
            // Enter submits (M57/B15), and **is not consumed**: a
            // composite whose part is a field — a combobox choosing its
            // highlighted row — acts on the Enter its field declines.
            // (Word movement is the plain arrows' `edit::WORD` arm below,
            // M45/T45.6.)
            Event::Key { key: Key::Enter, down: true } => {
                self.submitted = true;
                false
            }
            Event::Key { key: Key::Left, down: true } => {
                let from = self.caret;
                #[cfg(feature = "editing")]
                let moved = if cx.mods.has(crate::edit::WORD) { self.move_word_left() } else { self.move_left() };
                #[cfg(not(feature = "editing"))]
                let moved = self.move_left();
                self.moved(extends(cx), from) | moved
            }
            Event::Key { key: Key::Right, down: true } => {
                let from = self.caret;
                #[cfg(feature = "editing")]
                let moved = if cx.mods.has(crate::edit::WORD) { self.move_word_right() } else { self.move_right() };
                #[cfg(not(feature = "editing"))]
                let moved = self.move_right();
                self.moved(extends(cx), from) | moved
            }
            // The rest of the keys and the multiple clicks are the
            // `editing` feature's (the module note's table).
            //
            // **Consumed whether or not the caret moved** (M95/T95.4,
            // R-i-critic-1): they are the field's keys, and one that moved
            // nothing bubbled to an enclosing `ScrollView`, which scrolled
            // the page to its top or bottom and the field out of view.
            #[cfg(feature = "editing")]
            Event::Key { key: Key::Home, down: true } => {
                let from = self.caret;
                self.move_home();
                self.moved(cx.mods.has(Mods::SHIFT), from);
                true
            }
            #[cfg(feature = "editing")]
            Event::Key { key: Key::End, down: true } => {
                let from = self.caret;
                self.move_end();
                self.moved(cx.mods.has(Mods::SHIFT), from);
                true
            }
            // A single line has no page to move by, and the page behind
            // the field is not this key's (M95/T95.4): consumed, as no
            // browser or toolkit lets a focused field's PageDown scroll it.
            #[cfg(feature = "editing")]
            Event::Key { key: Key::PageUp | Key::PageDown, down: true } => true,
            // Ctrl+A / Cmd+A. Both, because which one is "the" shortcut
            // modifier is the platform's business and `Mods` reports
            // both truthfully (T14.1).
            #[cfg(feature = "editing")]
            Event::Key { key: Key::Char('a'), down: true }
                if cx.mods.has(Mods::CTRL) || cx.mods.has(Mods::META) =>
            {
                self.select_all()
            }
            Event::Key { key: Key::Escape, down: true } => self.clear_selection(),
            // A click puts the caret where it landed. `local` is
            // relative to the node's origin, and the run starts one
            // padding in — read from the resolved attributes rather than
            // guessed, because a stylesheet may have changed it.
            //
            // A double click selects the word under it and a triple click
            // the whole value (M45/T45.6): a single line is its own line.
            #[cfg(feature = "editing")]
            Event::PointerDown { .. } if cx.clicks >= 2 => {
                self.presses = self.presses.wrapping_add(1);
                // A press commits a composition, as a key move does
                // (M94/T94.2, R-h-text-1).
                self.commit_preedit();
                if cx.clicks == 2 {
                    // On the run the field shows (M104/T104.8): a double
                    // click on a masked part's bullets selects all of it,
                    // and does not tell where its words end.
                    let v = self.shown_offset_at(cx.local.x - self.pad_left + self.scroll);
                    let w = self.masked_under(v).unwrap_or_else(|| {
                        let w = crate::edit::word_at(self.shown(), v);
                        self.value_at(w.start)..self.value_at(w.end)
                    });
                    self.anchor = Some(w.start);
                    self.caret = w.end;
                    true
                } else {
                    self.select_all()
                }
            }
            Event::PointerDown { .. } => {
                self.presses = self.presses.wrapping_add(1);
                self.commit_preedit();
                let at = self.offset_at(cx.local.x - self.pad_left + self.scroll);
                let from = self.caret;
                self.caret = at;
                // Shift+click extends from the caret, as every toolkit
                // does; a plain press starts a drag whose anchor is
                // where it landed.
                if extends(cx) {
                    self.anchor.get_or_insert(from);
                } else {
                    self.anchor = Some(at);
                }
                true
            }
            // A drag. This reaches here only while this node holds the
            // pointer capture T11.2 added — the mechanism the old note
            // in this file said did not exist.
            Event::PointerMove { .. } => {
                let at = self.offset_at(cx.local.x - self.pad_left + self.scroll);
                core::mem::replace(&mut self.caret, at) != at
            }
            // A press that never moved is a caret, not an empty
            // selection: `selection()` already reports `None` for a
            // zero-width range, and dropping the anchor here keeps
            // `anchor.is_some()` meaning "there is a selection".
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
        changed
    }

    /// The selection a host copies: the `editing` feature's, with the
    /// clipboard.
    ///
    /// **None that touches a masked part** (M104/T104.8): copy and cut read
    /// this, and a password field gives neither. Judged on the value as it
    /// is now, not as it was shaped.
    #[cfg(feature = "editing")]
    fn selection(&self) -> Option<&str> {
        let sel = TextInput::selection(self)?;
        #[cfg(feature = "alloc")]
        if let Some(m) = self.mask_region() {
            if sel.start < m.end && m.start < sel.end {
                return None;
            }
        }
        self.text.as_ref().get(sel)
    }

    fn compose(&mut self, c: fulgurite::event::Composition<'_>) -> bool {
        TextInput::compose(self, c)
    }

    /// A paste: the `editing` feature's. Without it the trait's answer,
    /// that this node takes none.
    #[cfg(feature = "editing")]
    fn paste(&mut self, text: &str) -> Option<usize> {
        Some(TextInput::paste(self, text))
    }

    /// The caret `paint` draws, **less the scroll**: a full field shows
    /// the end of its run, and the candidate window goes where the caret
    /// is on screen (M80/T80.5). `None` when read-only, which paints no
    /// caret.
    fn caret_rect(&self, st: &[NodeState], i: usize) -> Option<fulgurite::display::Rect> {
        if self.read_only {
            return None;
        }
        let s = st.get(i)?;
        let inner = self.line_box(s);
        // Inside the box (M97/T97.3, R-k-widgets-text-4, Q11): a field
        // squeezed below its padding answered a caret right of its box,
        // and the candidate window opened there.
        let x = caret_x_in(inner[0] - self.scroll + self.caret_x(), s.pos.x, s.size.w);
        Some([x, inner[1], x + CARET_W, inner[3]])
    }

    /// `:readonly` while [`TextInput::read_only`] is set (M64/T64.6) —
    /// what `observe` publishes as the agent's `readOnly`, from this same
    /// answer, so a stylesheet and a screen reader cannot disagree. Only
    /// with `alloc`: below it the cascade keeps no widget-state snapshot
    /// and nothing asks, and the override cost the leaf firmware 12 B of
    /// `.text` (`docs/results-lss-parity.md` §11).
    #[cfg(feature = "alloc")]
    fn style_state(&self) -> fulgurite::style::StateSet {
        if self.read_only {
            fulgurite::style::StateSet::READONLY
        } else {
            fulgurite::style::StateSet::NONE
        }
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
        // A wholly masked field is a password field, and every masked one
        // publishes what it shows (M104/T104.8): bullets, never the value.
        #[cfg(feature = "alloc")]
        let password = self.live_mask().is_some_and(|m| m.part.is_none());
        #[cfg(not(feature = "alloc"))]
        let password = false;
        node.set_role(if password {
            fulgurite::observe::accesskit::Role::PasswordInput
        } else {
            fulgurite::observe::accesskit::Role::TextInput
        });
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        node.set_value(self.shown());
        // Published, so a reader (and the drive's IME check) knows this
        // field opens no candidate window: `caret_rect` is `None` here.
        // From `style_state`, which a `:readonly` rule reads (M64/T64.6).
        fulgurite::observe::publish_style_state(node, self.style_state());
    }
    }
}

impl<S: TextBuffer, K: InputKind, A> fulgurite::event::Handlers<A> for TextInput<S, K> {
    fn handler(&self, _sel: fulgurite::event::NodeSel) -> Option<fn(&mut A, &EventCtx)> {
        None
    }
}

impl<S: TextBuffer, K: InputKind> TextInput<S, K> {
    /// Name this control for a screen reader (M54/T54.3). A no-op in a build without `a11y`, which
    /// carries no name.
    pub fn set_label(&mut self, label: &'static str) {
        self.label = fulgurite::widget::SpokenName::new(label);
    }

    /// The name [`set_label`](Self::set_label) wrote. Empty when
    /// nothing did, and in a build without the core's `a11y`, which
    /// stores none (M92/T92.23, R-g-widgets-8).
    pub fn label(&self) -> &'static str {
        self.label.get()
    }
}

/// **A masked field** — M104/T104.8 (#12, `docs/plan-issues-m104.md`).
///
/// While masked, a field draws one [`BULLET`] for each grapheme of its
/// value (or of the part [`TextInput::set_mask_part`] names) in place of
/// the text, and the value leaves it through no other path:
///
/// - the run is shaped and painted from [`TextInput::shown`], so the caret,
///   the selection and a press are placed on the bullets, one stop a
///   grapheme, and a caret never lands inside a grapheme a bullet stands for;
/// - [`Node::selection`] answers `None` for a selection that touches the
///   masked part, so copy, cut (decided by the copy) and the window's
///   `app.copy` carry nothing, as platform password fields refuse them;
/// - `observe` publishes what it shows, and a wholly masked field as a
///   password field (`Role::PasswordInput`), so the agent, its journal and
///   a screen reader read bullets;
/// - the audit's probe measures the run it shows.
///
/// Word moves and a double click treat the masked part as one opaque run:
/// a double click on a bullet selects the whole masked part, which is what
/// a password field does, and does not tell where its words end.
///
/// **The reveal is the application's**: `set_masked(false)` shows the text,
/// `set_masked(true)` hides it again. Only where there is an allocator,
/// since the shown run is a string the field owns.
#[cfg(feature = "alloc")]
impl<S: TextBuffer, K: InputKind> TextInput<S, K> {
    /// Draw the value as bullets, or (`false`) as text: the reveal toggle.
    /// Returns whether it changed. Re-shapes on the next layout.
    pub fn set_masked(&mut self, on: bool) -> bool {
        let changed = self.masked() != on;
        if on || self.side.is_some() {
            self.side.get_or_insert_with(Default::default).on = on;
        }
        if changed {
            self.invalidate();
        }
        changed
    }

    /// Whether the field is masked.
    pub fn masked(&self) -> bool {
        self.live_mask().is_some()
    }

    /// The mask, while the field is masked.
    fn live_mask(&self) -> Option<&OutOfLine> {
        self.side.as_deref().filter(|m| m.on)
    }

    /// **Mask only part of the value** while masked: the byte range `part`
    /// answers for the value, asked again each time the value changes, so a
    /// character typed at the end of a URL's password is hidden in the frame
    /// it appears — a range the application set after the edit would show it
    /// for one frame. `None` (the default) masks the whole value. The range is
    /// clamped to the value and widened to whole graphemes.
    ///
    /// A partly masked field keeps its text-input role and publishes what it
    /// shows; a wholly masked one is a password field.
    pub fn set_mask_part(&mut self, part: Option<fn(&str) -> core::ops::Range<usize>>) {
        if part.is_some() || self.side.is_some() {
            self.side.get_or_insert_with(Default::default).part = part;
        }
        self.invalidate();
    }

    /// The part of the value masked now, whole graphemes, or `None` when
    /// the field is not masked. Asked of the value as it is, not as it was
    /// shaped, so a copy between an edit and the next layout is judged by
    /// the edited value.
    fn mask_region(&self) -> Option<core::ops::Range<usize>> {
        let mask = self.live_mask()?;
        let t = self.text.as_ref();
        let r = mask.part.map_or(0..t.len(), |f| f(t));
        let end = r.end.min(t.len());
        let start = r.start.min(end);
        Some(crate::edit::floor_boundary(t, start)..crate::edit::ceil_boundary(t, end))
    }

    /// Build [`TextInput::shown`] from the value: at each shaping.
    fn reshape_mask(&mut self) {
        let Some(m) = self.mask_region() else {
            return;
        };
        let Some(mask) = self.side.as_deref_mut() else {
            return;
        };
        mask.n = shown_into(self.text.as_ref(), &m, &mut mask.shown);
        mask.at = m;
    }

    /// An offset in the value, as an offset in what the field shows.
    fn shown_at(&self, at: usize) -> usize {
        let Some(mask) = self.live_mask() else {
            return at;
        };
        let (m, n) = (&mask.at, mask.n);
        let t = self.text.as_ref();
        let v = if at <= m.start {
            at
        } else if at < m.end {
            m.start + BULLET_LEN * graphemes(t, m.start, at)
        } else {
            at - m.end + m.start + BULLET_LEN * n
        };
        v.min(mask.shown.len())
    }

    /// An offset in what the field shows, as an offset in the value: the
    /// `k`th bullet's start is the `k`th grapheme boundary of the masked
    /// part.
    fn value_at(&self, v: usize) -> usize {
        let Some(mask) = self.live_mask() else {
            return v;
        };
        let (m, n) = (&mask.at, mask.n);
        let t = self.text.as_ref();
        let span = BULLET_LEN * n;
        let at = if v <= m.start {
            v
        } else if v < m.start + span {
            nth_boundary(t, m.start, (v - m.start) / BULLET_LEN)
        } else {
            v - span + m.end
        };
        crate::edit::floor_boundary(t, at.min(t.len()))
    }

    /// The masked part of the value, if the shown offset `v` is on its
    /// bullets: what a double click there selects.
    #[cfg(feature = "editing")]
    fn masked_under(&self, v: usize) -> Option<core::ops::Range<usize>> {
        let mask = self.live_mask()?;
        let (m, n) = (&mask.at, mask.n);
        (n > 0 && v >= m.start && v <= m.start + BULLET_LEN * n).then(|| m.clone())
    }
}

/// Without an allocator nothing is masked: the shown run is the value.
#[cfg(not(feature = "alloc"))]
impl<S: TextBuffer, K: InputKind> TextInput<S, K> {
    #[inline(always)]
    fn shown_at(&self, at: usize) -> usize {
        at
    }

    #[inline(always)]
    fn value_at(&self, v: usize) -> usize {
        v
    }

    #[cfg(feature = "editing")]
    #[inline(always)]
    fn masked_under(&self, _v: usize) -> Option<core::ops::Range<usize>> {
        None
    }
}

/// `t` with the graphemes in `m` replaced by one [`BULLET`] each, into
/// `out`; answers how many there were.
#[cfg(feature = "alloc")]
fn shown_into(t: &str, m: &core::ops::Range<usize>, out: &mut alloc::string::String) -> usize {
    out.clear();
    out.push_str(t.get(..m.start).unwrap_or(""));
    let mut at = m.start;
    let mut n = 0;
    while at < m.end {
        at = crate::edit::next_boundary(t, at).unwrap_or(m.end);
        out.push(BULLET);
        n += 1;
    }
    out.push_str(t.get(m.end..).unwrap_or(""));
    n
}

/// Graphemes from `a` up to `b` in `t`.
#[cfg(feature = "alloc")]
fn graphemes(t: &str, a: usize, b: usize) -> usize {
    let (mut at, mut n) = (a, 0);
    while at < b {
        match crate::edit::next_boundary(t, at) {
            Some(x) => at = x,
            None => break,
        }
        n += 1;
    }
    n
}

/// The `k`th grapheme boundary after `a` in `t` (the end, past it).
#[cfg(feature = "alloc")]
fn nth_boundary(t: &str, a: usize, k: usize) -> usize {
    let mut at = a;
    for _ in 0..k {
        match crate::edit::next_boundary(t, at) {
            Some(x) => at = x,
            None => break,
        }
    }
    at
}
