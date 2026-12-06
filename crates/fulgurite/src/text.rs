//! Text storage — plan M3 (`docs/layout-and-storage-decisions.md` §1).
//!
//! Text lives in a *widget field*, not in a sibling with a getter,
//! because shaping is the expensive part of a real frame and only owned
//! storage can know when to invalidate: mutation goes through the
//! widget, so the widget can set a dirty bit. A getter cannot observe
//! that application state changed and would re-measure every frame.
//!
//! Storage is generic so each profile can choose: `&'static str` or an
//! inline buffer for `no_std`, `Cow<'static, str>` for desktop (literals
//! cost nothing, computed values allocate only when they must), `String`
//! for simplicity.

// `alloc`, not the std prelude: this crate is `no_std` when the
// `std` feature is off (M13/T13.1), and absent entirely without the
// `alloc` feature (T13.4).
#[cfg(feature = "alloc")]
use alloc::borrow::Cow;
#[cfg(feature = "alloc")]
use alloc::borrow::ToOwned;
#[cfg(feature = "alloc")]
use alloc::string::String;
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

use crate::desc::Size;
use crate::style::Style;

/// **Whether `c` ends a line by itself** — M98/T98.6
/// (`docs/plan-review-fixes-f0cbf519.md`, R-m-widgets-text-1).
///
/// Unicode's mandatory breaks (UAX #14's BK, CR, LF and NL classes): line
/// feed, carriage return, vertical tab, form feed, next line, the line
/// separator U+2028 and the paragraph separator U+2029. **Every measurer
/// breaks a line at these and only these** — the two in this crate
/// ([`crate::font::BakedFace`], [`crate::cx::BlockMetrics`]), the shell's
/// fontdue stack and `fulgurite-text`'s shaper — and `\r\n` is one
/// break, at the `\n`. The text widgets' filters and cuts ask it too: a
/// single-line value keeps none of them, a multi-line one keeps each as
/// `'\n'`, and an ellipsis ends the visible line at the first.
/// `crates/fulgurite-shell/tests/line_ends.rs` shapes every scalar value
/// of the Basic Multilingual Plane through all four and holds each to
/// this set.
#[inline]
pub const fn ends_line(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// A value plus a dirty bit. Reads are transparent; every mutable access
/// marks the node for re-measurement — §3's original `Dirty<String>`.
#[derive(Debug, Default, Clone)]
pub struct Dirty<T> {
    value: T,
    dirty: bool,
}

impl<T> Dirty<T> {
    pub const fn new(value: T) -> Self {
        Dirty { value, dirty: true }
    }

    #[inline]
    pub fn get(&self) -> &T {
        &self.value
    }

    /// Mutable access; marks dirty because the caller may change it.
    #[inline]
    pub fn get_mut(&mut self) -> &mut T {
        self.dirty = true;
        &mut self.value
    }

    #[inline]
    pub fn set(&mut self, value: T) {
        self.value = value;
        self.dirty = true;
    }

    #[inline]
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    #[inline]
    pub fn clear_dirty(&mut self) {
        self.dirty = false;
    }
}

impl<T> core::ops::Deref for Dirty<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

/// Everything a text measurement depends on besides the text itself —
/// M26/T26.3.
///
/// **The only constructor takes the whole [`Style`]**, so a caller cannot
/// build a key that leaves a field out. That is the defect this type
/// exists to close: `Measured` used to key on the constraints alone, while
/// `Label::layout` read the font size and weight inside the closure it
/// handed the memo — so a restyle that changed only the size, under
/// unchanged limits, was served last frame's box.
///
/// The text is deliberately *not* in the key. `Label` knows when its text
/// changed from its [`Dirty`] bit, which costs nothing per frame; `Button`
/// has no dirty bit and folds its label beside this key instead.
///
/// # The display scale is in the key — M26/T26.17 Phase D #12
///
/// Added because the measurer's answer depends on it and nothing said
/// so. `FontMetrics` measures at `size * scale` and divides the answer
/// back down, because a hinted face's advances are **not** linear in
/// size; 16 px doubled is not 32 px.
///
/// A scale change on its own moves the logical viewport and therefore
/// the limits, which is why this looked unreachable. `winit`'s
/// `ScaleFactorChanged` delivers a new scale *and* a new physical size
/// together, and the ordinary case — a window dragged from a 1x monitor
/// to a 2x one — holds the **logical** size constant. Limits unchanged,
/// scale doubled, memo hit, stale box; the symptom is the one
/// `docs/results-frame-cost.md` records under another cause, text drifting
/// out of the box laid out for it.
///
/// `crates/fulgurite/tests/measure_scale.rs` is the gate for `Label`;
/// `crates/fulgurite-widgets/tests/measure_scale_widgets.rs` for
/// `TextInput` and `TextArea`, whose shaped memos are built on this key
/// since M45/T45.2.
///
/// # Bit patterns throughout — M45/T45.2, R2-F10
///
/// The limits were stored as `Constraints` and compared with `f32`'s
/// `PartialEq`, under which a NaN is unequal to itself: five layouts
/// under a NaN limit measured five times (`docs/results-text.md` T45.0).
/// Every field is a bit pattern now, so "is this the same input" has one
/// answer for every value.
///
/// # Which measurer answered — M45/T45.2
///
/// [`TextMeasure::generation`](crate::cx::TextMeasure::generation) is in
/// the key, so a box measured by one stack is not served to a frame
/// measured by another: a paste pumped with the `BlockMetrics` stand-in
/// once handed the real frame its box (R2-F1, fixed at the call site by
/// M41/T41.5; this is the key's half), and a font stack that loads a
/// fallback face changes what it measures without being replaced.
///
/// # How the text flows — M80/T80.2
///
/// `flow` holds [`Style::line_height`] in the low byte and
/// [`Style::text_flow`]'s overflow in the next (M80/T80.3), filled from the `Style`
/// this constructor already takes, so every text memo keys on both
/// without a call-site change. Without it a restyle that changed only the
/// line height served the box measured at the old pitch, and a `Wrap` →
/// `Ellipsis` restyle the stale multi-line box
/// (`crates/fulgurite/tests/measure_key.rs`, both cases).
/// Four bytes on every memo-holding widget, 32 → 36; the embedded `Ui`
/// re-budget attributes them (`docs/results-embedded.md` M80/T80.2).
///
/// # A wrap width, not four limits — M92/T92.60
///
/// The four limits became a wrap width and, where the style clips or
/// elides, a maximum height (see [`MeasureKey::new`]): 36 → 28 bytes on
/// every memo-holding widget. The minima were never read by any closure a
/// memo guards, and the maximum height only moved the key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeasureKey {
    wrap: u32,
    max_h: u32,
    px: u32,
    weight: u32,
    scale: u32,
    generation: u32,
    flow: u32,
}

impl MeasureKey {
    /// The key for text wrapped at `wrap_w` and measured under `style` by
    /// the measurer `cx` holds, at the scale `cx` holds — **the one
    /// constructor** every text memo builds its key from (M45/T45.2).
    ///
    /// **A wrap width, not the limits** — M92/T92.60 (R-g-frame-1). The
    /// key held all four limits, and a derived column offers each later
    /// child what the earlier ones left, so one label gaining a line moved
    /// every later sibling's maximum height and every one of them shaped
    /// its text again, though text wraps on its width and nothing else
    /// (`benches --bin growth`, `docs/results-frame-cost.md`, "A size
    /// change in a column"). `max_h` is in the key **only where the style
    /// clips or elides**, the one place a height could decide what is
    /// shown; under `Wrap` it is dropped. So `wrap_w` is the width the
    /// measurement wraps at, which is what the closure behind the memo must
    /// read: a widget that measures at `limits.max_w` passes that, one
    /// that measures in the room left beside a control passes the room.
    ///
    /// **Required, not defaulted.** The same reasoning that made this
    /// constructor take the whole [`Style`] rather than a size: a
    /// parameter a caller may omit is a field that will be omitted, and
    /// the omission is invisible until a display changes underneath a
    /// running window. Taking the context rather than its scale is the
    /// same move one step further: the next field a measurement depends
    /// on goes here, once, and not into every widget's tuple.
    ///
    /// Bit patterns, not values: see the type's docs.
    pub fn new(cx: &crate::LayoutCx, wrap_w: f32, max_h: f32, style: &Style) -> MeasureKey {
        MeasureKey::of(wrap_w, max_h, style, cx.scale(), cx.generation())
    }

    /// [`MeasureKey::new`] with the scale and the measurer's generation
    /// given explicitly — for a caller holding no [`LayoutCx`]: a test
    /// asking whether a memo is warm, a bench building a key.
    ///
    /// [`LayoutCx`]: crate::LayoutCx
    pub fn of(wrap_w: f32, max_h: f32, style: &Style, scale: f32, generation: u32) -> MeasureKey {
        let cut = style.text_flow.overflow() != crate::style::TextOverflow::Wrap;
        MeasureKey {
            wrap: wrap_w.to_bits(),
            max_h: if cut { max_h.to_bits() } else { 0 },
            px: style.font_size.to_bits(),
            weight: style.font_weight.to_bits(),
            scale: scale.to_bits(),
            generation,
            // The overflow's bits of `text_flow` and not its alignment's:
            // the box does not depend on where a line sits (M63/T63.3).
            flow: style.line_height as u32 | (style.text_flow.overflow() as u32) << 8,
        }
    }
}

/// A memoized measurement, valid for the [`MeasureKey`] it was taken
/// under.
///
/// Keyed on the limits because the same text measures differently in a
/// narrower box once shaping wraps it (M5), and on the font size and
/// weight because it measures differently at a different size or weight
/// (M26/T26.3) — plus the caller's dirty bit, for the text itself.
#[derive(Debug, Default, Clone)]
pub struct Measured {
    cache: Option<(MeasureKey, Size)>,
}

impl Measured {
    pub fn new() -> Self {
        Measured { cache: None }
    }

    /// Return the cached size, or compute and store one.
    #[inline]
    /// Takes `&mut self`.
    ///
    /// This was `Cell<Option<..>>` with a `&self` signature — interior
    /// mutability inherited from the flat-pass design, where ops were
    /// handed a shared base pointer. `layout` takes `&mut self`, and
    /// `get_or` has exactly one caller, inside it. The `Cell` bought
    /// nothing and cost `Sync`: every tree holding a `Label` was
    /// `!Sync`, which the repeater's own docs record removing for the
    /// same reason (`docs/plan-review-fixes.md` F6.3).
    pub fn get_or(&mut self, key: MeasureKey, dirty: bool, f: impl FnOnce() -> Size) -> Size {
        if !dirty {
            if let Some((k, s)) = self.cache {
                if k == key {
                    return s;
                }
            }
        }
        let s = f();
        self.cache = Some((key, s));
        s
    }

    /// Drop the memo (a reload restores values without going through
    /// `Dirty`, so the cache must be invalidated explicitly).
    pub fn invalidate(&mut self) {
        self.cache = None;
    }

    /// Whether a `get_or` under `key` would be served from the memo — for
    /// tests.
    pub fn is_warm(&self, key: MeasureKey) -> bool {
        matches!(self.cache, Some((k, _)) if k == key)
    }
}

/// A text memo for a widget whose text is a **plain public field**.
///
/// [`Measured`] pairs with a [`Dirty`] flag: the widget owns its text
/// and knows when it changed. `Button`, `Badge` and `Chip` do not —
/// their text is bound by the application, which writes it directly —
/// so the key carries a **hash of the bytes** in place of a dirty bit.
/// A few nanoseconds of hashing against a shaping call that allocates:
/// the `Badge` and `Chip` "layout, unchanged" arms of `--bin bindings`
/// price a hit (`docs/results-retention.md`, "What a text hash
/// guarantees", has them before and after M46/T46.1).
///
/// **What identity the key gives.** Two strings share a memo only if
/// [`crate::display::hash_bytes`] collides on them: never for strings of
/// different lengths by construction of the seed, never for the pairs the
/// old linear fold had (`"x"` and `"\0x"`, and solved same-length pairs,
/// which served a stale width — `fulgurite-widgets/tests/folded_text_identity.rs`),
/// and for text somebody chose only by a search, since the hash is
/// unkeyed. Comparing the bytes themselves would be exact, and would make
/// the memo own a copy of its text: a heap allocation per text change,
/// which M26/T26.8's budget exists to keep out of the frame.
///
/// **One helper, because it was a convention.** `Button` open-coded
/// exactly this and `Badge` and `Chip` had no memo at all — they
/// shaped on every layout, which `--bin bindings` measured at 409 ns
/// and 417 ns against a 4.97 ns hit (M26/T26.8). A memo that lives in
/// a type cannot be left out of the next widget by forgetting to
/// repeat it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FoldedText {
    cache: Option<(MeasureKey, u64, Size)>,
}

impl FoldedText {
    pub fn new() -> Self {
        FoldedText { cache: None }
    }

    /// The hash this memo keys on — [`crate::display::hash_bytes`] of
    /// the text. Public so a test can key on the same function rather
    /// than on a second copy of the arithmetic.
    #[inline]
    pub fn fold_of(text: &str) -> u64 {
        crate::display::hash_bytes(text.as_bytes())
    }

    /// The cached size for `text` under `key`, or compute and store one.
    #[inline]
    pub fn get_or(&mut self, key: MeasureKey, text: &str, f: impl FnOnce() -> Size) -> Size {
        let fold = Self::fold_of(text);
        if let Some((k, d, s)) = self.cache {
            if k == key && d == fold {
                return s;
            }
        }
        let s = f();
        self.cache = Some((key, fold, s));
        s
    }

    /// The size last measured, or zero. `paint` centres the *measured*
    /// line box, so it needs the same number `layout` used.
    pub fn size(&self) -> Size {
        self.cache.map_or(Size::default(), |(_, _, s)| s)
    }

    /// Drop the memo — a reload restores fields without going through
    /// any setter, exactly as for [`Measured::invalidate`].
    pub fn invalidate(&mut self) {
        self.cache = None;
    }

    /// Whether a `get_or` for this text under `key` would hit — for
    /// tests, and the reason the gate can name a widget.
    pub fn is_warm(&self, key: MeasureKey, text: &str) -> bool {
        self.cache == Some((key, Self::fold_of(text), self.cache.map_or(Size::default(), |c| c.2)))
    }
}

/// A memo for a widget that measures **several** texts in one layout and
/// keeps the answers itself — M92/T92.69 (R-g-widgets-1).
///
/// [`FoldedText`] holds one text's size. A strip, a pagination, a chart's
/// axes, a menu bar, a grid's gutter, a date pad: each measures a handful
/// of labels and keeps the widths in its own arrays, because `paint`
/// centres by them and cannot measure. Seven of them had no memo at all
/// and measured every label on every layout (`tests/text_memo.rs` in
/// the widgets crate counts it; `--bin bindings` prices it). So the memo
/// is the *question* — has anything the widths depend on changed — and
/// the widths stay where they were: the widget folds what its labels
/// depend on into a [`Fold`] and asks [`stale`](Self::stale) under the
/// [`MeasureKey`] it measures at.
///
/// The fold must cover everything a measured width depends on that the
/// key does not: the texts, which item is drawn bold, a padding the
/// widths are offset by. Leave one out and a still frame serves a stale
/// width, which is the failure `FoldedText`'s identity note describes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FoldedKey {
    cache: Option<(MeasureKey, u64)>,
}

impl FoldedKey {
    pub const fn new() -> Self {
        FoldedKey { cache: None }
    }

    /// Whether what was measured under `key` and `fold` must be measured
    /// again — and when it must, `key` and `fold` are recorded as what
    /// the widths about to be measured answer for.
    #[inline]
    pub fn stale(&mut self, key: MeasureKey, fold: u64) -> bool {
        if self.cache == Some((key, fold)) {
            return false;
        }
        self.cache = Some((key, fold));
        true
    }

    /// Drop the memo, as [`FoldedText::invalidate`] does.
    pub fn invalidate(&mut self) {
        self.cache = None;
    }
}

/// What a [`FoldedKey`] keys on: texts and words folded into one `u64`,
/// each text through [`crate::display::hash_bytes`] (the one text
/// identity) and each step through that hash's non-linear mix, so two
/// label lists that differ in one label differ in the fold.
#[derive(Clone, Copy, Debug)]
pub struct Fold(u64);

impl Default for Fold {
    fn default() -> Self {
        Fold::new()
    }
}

impl Fold {
    pub const fn new() -> Fold {
        Fold(0x9E37_79B9_7F4A_7C15)
    }

    /// Fold a text in.
    #[inline]
    pub fn text(self, t: &str) -> Fold {
        Fold(crate::display::mix(self.0, crate::display::hash_bytes(t.as_bytes())))
    }

    /// Fold a word in: an index, a count, a float's bits.
    #[inline]
    pub fn word(self, v: u64) -> Fold {
        Fold(crate::display::mix(self.0, v))
    }

    pub fn finish(self) -> u64 {
        self.0
    }
}

/// What `TextInput<S>` and `TextArea<S>` use when the parameter is
/// elided: `String` where there is an allocator, `InlineText<64>` where
/// there is not (M13/T13.4).
///
/// An alias rather than a `cfg` on the parameter default, because a
/// default type parameter cannot be *removed* by a `cfg` — the
/// definition still has to name some type. That is why T13.5 had to
/// land before T13.4 could finish.
#[cfg(feature = "alloc")]
pub type DefaultTextStorage = String;

/// See the `alloc` form above. 64 bytes is the same capacity the
/// `fixtures/embedded` field uses.
#[cfg(not(feature = "alloc"))]
pub type DefaultTextStorage = crate::inline::InlineText<64>;

/// What `Label<S>` accepts.
///
/// Nothing but "can be read as a string, and has an empty value" (B11).
/// Rebuilding from an owned `String` used to be here, which quietly
/// required every storage to depend on `alloc`: a fixed-capacity inline
/// buffer — the shape a `no_std` profile needs — had to pull in a heap
/// allocator solely to satisfy a method only the hot-reload path calls.
/// That method is `TextRestore` now, gated behind `reload`, so the
/// no-allocation profile stays reachable
/// (`docs/text-and-scrolling-decisions.md` B11).
///
/// The reference to `TextRestore` is deliberately not a doc link: it
/// exists only under `reload`, and the shipped-shape rustdoc build
/// (`just check`) has that feature off, where a link would be a broken
/// one.
pub trait TextStorage: AsRef<str> + Default {}

impl<T: AsRef<str> + Default> TextStorage for T {}

/// Where a shaped run's cluster positions are kept (B9).
///
/// An associated type of the *storage*, not a fixed `Vec`, so a
/// fixed-capacity inline buffer can pair with a fixed-capacity cluster
/// array and the no-allocation profile stays reachable. `String` pairs
/// with `Vec<Cluster>`.
pub trait ClusterBuf: crate::cx::GlyphSink + Default {
    fn clear(&mut self);
    fn as_slice(&self) -> &[crate::cx::Cluster];
}

#[cfg(feature = "alloc")]
impl ClusterBuf for Vec<crate::cx::Cluster> {
    fn clear(&mut self) {
        Vec::clear(self);
    }
    fn as_slice(&self) -> &[crate::cx::Cluster] {
        self
    }
}

/// A cluster store that holds nothing and refuses everything: the
/// inline tier's [`TextBuffer::Scratch`] — M92/T92.70. Zero bytes, so a
/// text area over inline storage carries one cluster array, not two.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoClusters;

impl crate::cx::GlyphSink for NoClusters {
    fn cluster(&mut self, _: crate::cx::Cluster) {}
    fn is_full(&self) -> bool {
        true
    }
}

impl ClusterBuf for NoClusters {
    fn clear(&mut self) {}
    fn as_slice(&self) -> &[crate::cx::Cluster] {
        &[]
    }
}

/// Storage that a hot reload can rebuild from saved bytes.
///
/// Behind `reload` because that is the only caller: restoring is a
/// dev-surface operation (§7), and requiring it of every storage is what
/// B11 objected to. `&'static str` satisfies it by leaking, which is
/// acceptable exactly once per reload and is why [`TextBuffer`] is a
/// separate trait for the repeated case.
#[cfg(feature = "reload")]
pub trait TextRestore: TextStorage {
    /// Rebuild from an owned string — the hot-reload restore path.
    fn from_string(s: String) -> Self;
}

/// Storage that can accept a new value *repeatedly* without leaking.
///
/// Split out of [`TextStorage`] deliberately. `&'static str` can satisfy
/// `from_string` only by leaking, which is acceptable exactly once per
/// hot reload (§7's dlopen-without-dlclose spirit) and catastrophic in a
/// binding, which runs every frame. Keeping the repeated-write method in
/// a separate trait turns that misuse into a **compile error** at the
/// binding site instead of an unbounded leak nobody sees:
///
/// ```compile_fail
/// # use fulgurite_widgets::ops::Label;
/// # use fulgurite::bind::format_into;
/// let mut l: Label = Label::new("start");      // default storage
/// format_into(&mut l, format_args!("{}", 1));  // no TextBuffer impl
/// ```
///
/// Measured before the split: 1000 bound updates to a default `Label`
/// leaked 9,906 bytes and never released them. `Label<String>` allocated
/// twice and then stayed flat.
pub trait TextBuffer: TextStorage {
    /// Where this storage's shaped cluster positions live (B9).
    type Clusters: ClusterBuf;

    /// Where a text area re-shapes its painted lines one by one before
    /// they replace [`Clusters`](Self::Clusters) — M92/T92.70
    /// (R-g-text-9, R-g-widgets-10). A heap buffer where there is a heap,
    /// filled only while a reline runs and freed after it, so a text area
    /// holds one buffer of clusters between layouts where it held two;
    /// [`NoClusters`] on the inline tier, which costs a text area nothing
    /// and refuses every cluster. A storage whose scratch refuses is not
    /// relined: its clusters are the document's, which is what every
    /// measurer that runs without an allocator answers anyway (only the
    /// shell's `Shaping::Complex` says a line lays out differently).
    type Scratch: ClusterBuf;

    /// Replace the contents from a borrowed string, reusing the existing
    /// allocation where the storage can.
    fn set_from_str(&mut self, s: &str);

    /// Insert `s` at byte offset `at` (B3: methods, never a raw
    /// `&mut String`), returning whether it was stored.
    ///
    /// `at` must be a `char` boundary — every caller here derives it
    /// from a caret, and a caret only ever sits on one.
    ///
    /// **The return value is what makes a bounded storage safe to use.**
    /// This returned `()` until M13/T13.5, which was sound only while
    /// every implementation was unbounded: a caller advances its caret
    /// by `s.len()` after inserting, so a storage that *refuses* leaves
    /// the caret past the end of the text. `InlineText` hit exactly that
    /// — `debug_assert!(at <= self.len)` fired on the first keystroke
    /// after the buffer filled. An unbounded storage returns `true`
    /// always and costs nothing for saying so.
    fn insert_str(&mut self, at: usize, s: &str) -> bool;

    /// Remove `range`, whose ends must be `char` boundaries.
    fn remove_range(&mut self, range: core::ops::Range<usize>);

    /// How many more bytes [`insert_str`](Self::insert_str) would take:
    /// `usize::MAX` for a storage that never refuses — M95/T95.5
    /// (R-i-close-4).
    ///
    /// **Required, not provided**, so a bounded storage cannot inherit an
    /// answer that is wrong for it. An editor asks before it deletes a
    /// selection an edit would replace: it used to delete first, and a
    /// bounded storage that then refused the insert had lost the selected
    /// text while the edit answered "no change".
    fn room(&self) -> usize;
}

#[cfg(feature = "reload")]
impl TextRestore for String {
    fn from_string(s: String) -> Self {
        s
    }
}

#[cfg(feature = "alloc")]
impl TextBuffer for String {
    type Clusters = Vec<crate::cx::Cluster>;
    type Scratch = Vec<crate::cx::Cluster>;

    /// Keeps the capacity: steady-state binding updates allocate on no
    /// frame but the first for any given length.
    fn set_from_str(&mut self, s: &str) {
        self.clear();
        self.push_str(s);
    }

    fn insert_str(&mut self, at: usize, s: &str) -> bool {
        String::insert_str(self, at, s);
        true
    }

    fn remove_range(&mut self, range: core::ops::Range<usize>) {
        self.replace_range(range, "");
    }

    fn room(&self) -> usize {
        usize::MAX
    }
}

#[cfg(feature = "reload")]
#[cfg(feature = "alloc")]
impl TextRestore for Cow<'static, str> {
    fn from_string(s: String) -> Self {
        Cow::Owned(s)
    }
}

#[cfg(feature = "alloc")]
impl TextBuffer for Cow<'static, str> {
    type Clusters = Vec<crate::cx::Cluster>;
    type Scratch = Vec<crate::cx::Cluster>;

    fn insert_str(&mut self, at: usize, s: &str) -> bool {
        self.to_mut().insert_str(at, s);
        true
    }

    fn remove_range(&mut self, range: core::ops::Range<usize>) {
        self.to_mut().replace_range(range, "");
    }

    fn room(&self) -> usize {
        usize::MAX
    }

    /// Reuses the buffer when this `Cow` already owns one; a `Borrowed`
    /// literal has no buffer to reuse and becomes `Owned`.
    fn set_from_str(&mut self, s: &str) {
        match self {
            Cow::Owned(buf) => {
                buf.clear();
                buf.push_str(s);
            }
            Cow::Borrowed(_) => *self = Cow::Owned(s.to_owned()),
        }
    }
}

#[cfg(feature = "reload")]
impl TextRestore for &'static str {
    /// The documented dev-mode leak: this storage cannot own, and hot
    /// reload is a development path (§7's dlopen-without-dlclose spirit).
    /// It happens once per swap, not once per frame — which is why there
    /// is deliberately no [`TextBuffer`] impl here.
    fn from_string(s: String) -> Self {
        Box::leak(s.into_boxed_str())
    }
}

/// The identity of one glyph to rasterise — M81/T81.1
/// (`docs/plan-shaped-paint.md`, D1 c; `docs/plan-iced-roadmap.md` §2.7).
///
/// The type a shaper (`fulgurite-text`) hands a rasteriser
/// (`fulgurite-shell`), which neither crate could name in the other
/// once the shell depends on the text crate: so it lives here, beside
/// the core's other text vocabulary. The shell's `GlyphId` is a newtype
/// over it, converts to one publicly and from one only inside the shell,
/// so its contract (equal ids from one stack are identical bitmaps) is
/// still the shell's to keep.
///
/// **8 B**, field order chosen so it packs with no padding
/// (`crates/fulgurite-shell/tests/basic_placements.rs` asserts the
/// size). No core store holds one and no widget names one, so a firmware
/// links nothing for it (`docs/results-embedded.md`, M81/T81.1: Δ 0).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GlyphKey {
    /// The size in `f32` **bits**: a raster key must be comparable, and
    /// `f32` is not `Eq`. Two sizes a hair apart rasterise differently and
    /// key differently.
    pub px_bits: u32,
    /// The glyph's index in its face; it names a glyph only within it.
    pub index: u16,
    /// Which face of the stack: 0 regular, 1 bold, 2 + k fallback `k`.
    pub face: u8,
    /// The subpixel phase (M81/T81.8, `docs/plan-shaped-paint.md`, the
    /// subpixel decision): 0 is unphased, the rasteriser's own bitmap
    /// (every `Basic` glyph); 1 + *k*, *k* in 0..3, is the glyph moved
    /// *k*/3 px right, which only a shaped run's glyphs take. The shell
    /// decides it where a glyph is drawn (`text::pen_of`) and owns the
    /// raster (`FontStack::rasterize`); a shaper hands over 0.
    pub phase: u8,
}

/// Where one inked glyph of a run goes, without its pixels — M92/T92.16
/// (`docs/seams-decision.md` §5).
///
/// What a [`TextPaint`] hands a renderer. `x` and `y` are offsets from the
/// run's top-left, in the units the size was given in: physical pixels,
/// since that is what a renderer draws. `w` and `h` are the coverage's
/// size at phase 0; [`pen_of`] says where and how wide it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub key: GlyphKey,
    pub x: f32,
    pub y: f32,
    pub w: u32,
    pub h: u32,
}

/// **The face a decoration carries** — M64/T64.12: a [`Placement`] whose
/// key's `face` is this is not a glyph but a solid rect `w` × `h` at
/// [`pen_of`]'s column and the placement's row, filled in the run's colour.
///
/// A [`TextPaint`] adds one per line with ink when the run's
/// [`TextLook`](crate::style::TextLook) asks for a decoration
/// ([`decoration_of`]), after the line's glyphs and after its alignment, so
/// it spans the ink where the ink is. Riding in the placements means every
/// cache a renderer keeps of a run keeps its decoration too, keyed by the
/// look byte as it already was by the alignment. A renderer fills it
/// instead of asking [`TextPaint::coverage`], which answers nothing for it,
/// so a renderer that does not know the face draws no line rather than a
/// wrong one.
pub const DECORATION: u8 = u8::MAX;

/// **Where a face puts its underline and its strikeout**, in ems —
/// M64/T64.12: the offset of each stroke's **top** from the baseline,
/// positive downward (OpenType's `post.underlinePosition` and
/// `OS/2.yStrikeoutPosition`, negated for a y-down frame), and each
/// stroke's thickness. A [`TextPaint`] that has the face's own figures (the shell's
/// stack reads them from its `post` and `OS/2` tables) uses them; one that
/// has none uses [`DecorationMetrics::FALLBACK`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecorationMetrics {
    pub underline: f32,
    pub underline_thickness: f32,
    pub strikeout: f32,
    pub strikeout_thickness: f32,
}

impl DecorationMetrics {
    /// For a face that states neither: an underline whose top is a tenth of
    /// an em below the baseline, a strikeout whose top is three tenths above
    /// it (about half an x-height), each a fifteenth of an em thick.
    pub const FALLBACK: DecorationMetrics =
        DecorationMetrics { underline: 0.1, underline_thickness: 1.0 / 15.0, strikeout: -0.3, strikeout_thickness: 1.0 / 15.0 };
}

/// **The decoration of one placed line**, or `None` for a line with no ink
/// or no decoration — M64/T64.12, the rule every [`TextPaint`] uses.
///
/// `line` is the line's glyph placements, already aligned; `baseline` its
/// baseline's offset from the run's top, in the units `px` is in. The rect
/// spans the line's ink, the leftmost placement's `x` to the rightmost's
/// `x + w`; its top is the face's offset rounded to a whole row, and it is
/// the face's thickness rounded, at least one row.
pub fn decoration_of(
    line: &[Placement],
    baseline: f32,
    px: f32,
    decoration: crate::style::TextDecoration,
    m: &DecorationMetrics,
) -> Option<Placement> {
    let (off, thick) = match decoration {
        crate::style::TextDecoration::None => return None,
        crate::style::TextDecoration::Underline => (m.underline, m.underline_thickness),
        crate::style::TextDecoration::LineThrough => (m.strikeout, m.strikeout_thickness),
    };
    let mut x0 = f32::INFINITY;
    let mut x1 = f32::NEG_INFINITY;
    for p in line.iter().filter(|p| p.key.face != DECORATION) {
        x0 = x0.min(p.x);
        x1 = x1.max(p.x + p.w as f32);
    }
    if x1 <= x0 || !x0.is_finite() {
        return None;
    }
    let h = round_half_away(thick * px).max(1.0);
    let y = round_half_away(baseline + off * px);
    let w = crate::num::ceil(x1 - x0);
    Some(Placement { key: GlyphKey { px_bits: px.to_bits(), index: 0, face: DECORATION, phase: 0 }, x: x0, y, w: w as u32, h: h as u32 })
}

/// Where a placed glyph is drawn: its whole-pixel column, the key to ask
/// coverage for, and the bitmap's width — [`pen_of`]'s answer.
#[derive(Clone, Copy, Debug)]
pub struct Pen {
    /// The column the bitmap's column 0 lands on, whole.
    pub x: f32,
    /// The key with its phase decided: what a cache keys on and
    /// [`TextPaint::coverage`] draws.
    pub key: GlyphKey,
    /// The bitmap's width: the placement's for phase 0, two more for a
    /// derived phase.
    pub w: u32,
}

/// **The one round site** — M81/T81.8 (`docs/plan-shaped-paint.md`,
/// "Subpixel pens (M81b) are thirds"). `x` is the run's rect x plus the
/// placement's, in the renderer's pixels. Every renderer calls this where
/// it would round, so no two can disagree about a glyph's column or its
/// phase. In the core since M92/T92.16, beside the placement it reads: the
/// phase is in [`GlyphKey`] already, and a renderer over any
/// [`TextPaint`] needs the rule.
///
// ANCHOR: pen_rule
/// A placement with phase 0 (every glyph a placer did not mark) is drawn
/// at `round(x)`. A phaseable one (a shaped run's, marked 1 by the placer)
/// is drawn at `floor(x)` with phase 1 + *k*, *k* = round(3·fract(x)), and
/// a fraction within a sixth of the next pixel goes there at *k* = 0. The
/// placement already holds the bearing's floored part only, so the
/// fraction here is the pen's alone: the bitmap's column 0 holds the
/// bearing's fraction and the coverage the third, each counted once.
// ANCHOR_END: pen_rule
///
/// `#[inline]`: a renderer calls it per glyph, twice a frame, from another
/// crate. Without it the software canvas's damaged frame read 72.3 us
/// against 68.0 (`docs/results-text.md`, M92/T92.16), which was this
/// call and nothing of the trait.
#[inline]
pub fn pen_of(x: f32, p: &Placement) -> Pen {
    let key = p.key;
    if key.phase == 0 {
        return Pen { x: round_half_away(x), key, w: p.w };
    }
    let floor = crate::num::floor(x);
    let k = round_half_away((x - floor) * 3.0) as u8;
    let (x, k) = if k >= 3 { (floor + 1.0, 0) } else { (floor, k) };
    Pen { x, key: GlyphKey { phase: 1 + k, ..key }, w: p.w + 2 }
}

/// `f32::round`, which the core cannot call without `std`: to the nearest
/// whole number, a half away from zero. **Not `num::round`**, which takes
/// a half up: [`pen_of`] rounded with `f32::round` while it lived in the
/// shell, and a glyph at a negative half pixel must land where it did
/// (`pen_of_rounds_as_std_does`, below).
#[inline]
pub fn round_half_away(x: f32) -> f32 {
    if !x.is_finite() {
        return x;
    }
    // On the magnitude, where `a - floor(a)` is exact: from the signed
    // value the difference rounds, and -0.49999997 came out a half.
    let a = if x < 0.0 { -x } else { x };
    // At 2^23 and above every `f32` is whole already. Below it the
    // truncating cast is the floor of a magnitude, and one instruction
    // where `num::floor` is a call from another crate, per glyph.
    if a >= 8_388_608.0 {
        return x;
    }
    let f = (a as i32) as f32;
    let r = if a - f >= 0.5 { f + 1.0 } else { f };
    if x < 0.0 {
        -r
    } else {
        r
    }
}

/// **Text, as a renderer needs it** — M92/T92.16 (R-g-trait-3,
/// R-g-text-4; `docs/seams-decision.md` §5).
///
/// [`TextMeasure`](crate::cx::TextMeasure) is what layout asks; this is
/// what paint asks. They are the two calls every renderer here already
/// made of the shell's fontdue stack: place a run, and give one glyph's
/// coverage. A renderer written against this trait draws the text of any
/// implementor — the shell's `FontStack`, a [`BakedFace`](crate::font::BakedFace)
/// in flash, a platform's shaper — and names no font library.
///
/// **The measurer and the painter must be one face's.** A run is drawn
/// into the box it was measured into; a painter over another face draws
/// other glyphs into it. The shell hands both out of one object
/// (`fonts::Fonts`) so that they are.
///
/// **Every method is required**, the generation included: a wrapper that
/// inherited a constant would keep a renderer's caches across a change of
/// face (`AGENT.md`: a provided method is right for a leaf and wrong for a
/// wrapper).
pub trait TextPaint {
    /// Place `text` at `px` pixels, wrapping at `max_w`, at a pitch of
    /// `line_height` sixteenths of `px` (`0` is the face's own spacing),
    /// with each line moved across `max_w` by `look`'s alignment (M63/T63.3;
    /// [`LineAligner`] is the rule, and an implementor that breaks lines
    /// calls it) and, for `look`'s decoration (M64/T64.12), a
    /// [`DECORATION`] placement after each line with ink
    /// ([`decoration_of`]; an implementor that cannot find a line's
    /// baseline places none). The placements and the run's box, which
    /// `look` does not change.
    ///
    /// **The placements are the implementor's until the next call**: a
    /// caller copies what it keeps. Returning a slice makes a run one
    /// indirect call, not one per glyph.
    fn place(&mut self, text: &str, px: f32, weight: f32, line_height: u8, look: crate::style::TextLook, max_w: f32) -> (&[Placement], Size);

    /// One glyph's coverage: `f(width, height, coverage)`, 8-bit,
    /// row-major, lent for the call. `f` is not called for a key this
    /// painter has no glyph for, which draws nothing; a call with a zero
    /// width or height (a glyph with no ink at this size) draws nothing
    /// too, on every renderer (M97/T97.17, `fulgurite-wgpu`'s
    /// `tests/hostile_seams.rs`).
    ///
    /// `&self`, so a banded rasteriser can ask from several threads at
    /// once on a cache miss; a renderer asks for a key once and keeps what
    /// it is lent. Equal keys give equal coverage for as long as
    /// [`generation`](Self::generation) does not change.
    fn coverage(&self, key: GlyphKey, f: &mut dyn FnMut(u32, u32, &[u8]));

    /// Changes when equal keys may no longer mean equal coverage, or equal
    /// runs equal placements: a face was replaced. A renderer that caches
    /// either compares this before each frame and drops what it kept.
    fn generation(&self) -> u32;
}

/// **Where a placer moves each line of a run** — M63/T63.3
/// (`docs/plan-style-capabilities.md`), [`crate::style::TextAlign`]'s rule
/// in one place, so every [`TextPaint`] aligns a line the same way.
///
/// A placer that pushes its placements in line order calls
/// [`LineAligner::line`] before each glyph with the glyph's line, and
/// [`LineAligner::finish`] after the last: each finished line is moved by
/// [`TextAlign::shift`](crate::style::TextAlign::shift) of the room its
/// **ink** leaves in a box `box_w` wide (the leftmost placement's `x` to
/// the rightmost's `x + w`, a line with no ink not at all). The ink,
/// because it is what a placement holds whatever placed it — a pen is a
/// placer's private state — and what the eye and the gate
/// (`crates/fulgurite-shell/tests/text_align.rs`) see. So a tight box moves
/// a line by at most its bearings' difference, and an empty line not at
/// all. Nothing is kept between lines, so it allocates nothing.
pub struct LineAligner {
    align: crate::style::TextAlign,
    box_w: f32,
    start: usize,
    line: u32,
}

impl LineAligner {
    /// `None` for [`TextAlign::Start`](crate::style::TextAlign::Start) or a
    /// box with no right edge, which move nothing: a placer then keeps the
    /// path it had before the byte existed.
    #[inline]
    pub fn new(align: crate::style::TextAlign, box_w: f32) -> Option<LineAligner> {
        if align == crate::style::TextAlign::Start || !box_w.is_finite() {
            return None;
        }
        Some(LineAligner { align, box_w, start: 0, line: 0 })
    }

    /// The next placement, about to be pushed onto `placed`, is on `line`:
    /// a new line finishes the one before it.
    #[inline]
    pub fn line(&mut self, placed: &mut [Placement], line: u32) {
        if line != self.line {
            self.close(placed);
            self.line = line;
        }
    }

    /// The run is placed: the last line is moved too.
    #[inline]
    pub fn finish(mut self, placed: &mut [Placement]) {
        self.close(placed);
    }

    fn close(&mut self, placed: &mut [Placement]) {
        let end = placed.len();
        if let Some(line) = placed.get_mut(self.start..end) {
            align_line(line, self.align, self.box_w);
        }
        self.start = end;
    }
}

/// Move one line's placements by `align`'s shift in a box `box_w` wide —
/// [`LineAligner`]'s step, for a placer that already holds a line whole.
pub fn align_line(line: &mut [Placement], align: crate::style::TextAlign, box_w: f32) {
    let (mut left, mut right) = (f32::INFINITY, f32::NEG_INFINITY);
    for p in line.iter() {
        left = left.min(p.x);
        right = right.max(p.x + p.w as f32);
    }
    if left > right {
        return;
    }
    let dx = align.shift(box_w, left, right);
    if dx != 0.0 {
        for p in line.iter_mut() {
            p.x += dx;
        }
    }
}

#[cfg(test)]
mod pen_tests {
    use super::*;

    /// **`pen_of` rounds as it did in the shell** — M92/T92.16: every
    /// phase-0 glyph is drawn at `f32::round` of its position, which the
    /// core's own `num::round` is not (it takes a negative half up).
    /// Every sixteenth from -64 to 64, and the values either side of each
    /// half. *Injection:* `num::round` in its place: 64 negative halves
    /// differ, the first at -63.5.
    #[test]
    fn pen_of_rounds_as_std_does() {
        let key = GlyphKey { px_bits: 16.0f32.to_bits(), index: 1, face: 0, phase: 0 };
        let p = Placement { key, x: 0.0, y: 0.0, w: 8, h: 8 };
        let (mut checked, mut wrong, mut halves) = (0, alloc::vec::Vec::new(), 0);
        for i in -1024..=1024 {
            let x = i as f32 / 16.0;
            // The value and its two neighbours; zero's lower neighbour by
            // bits is a NaN, which equals nothing.
            for x in [x, f32::from_bits(x.to_bits().wrapping_sub(1)), f32::from_bits(x.to_bits() + 1)] {
                if !x.is_finite() {
                    continue;
                }
                checked += 1;
                halves += usize::from(x < 0.0 && x.fract() == -0.5);
                if pen_of(x, &p).x != x.round() {
                    wrong.push(x);
                }
            }
        }
        std::println!("pen_of against f32::round: {checked} positions, {halves} negative halves, {} differ (bound 0): {:?}", wrong.len(), wrong.first());
        assert!(halves >= 64, "setup: only {halves} negative halves were tried");
        assert!(wrong.is_empty(), "{} positions round otherwise than f32::round, the first {}", wrong.len(), wrong[0]);
    }
}
