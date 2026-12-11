//! Complex-script text — `docs/plan-capabilities.md` T15.8, and the
//! shaper `docs/plan-shaped-paint.md` (M81) paints with.
//!
//! Two things live here:
//!
//! - [`Shaper`], over a [`FaceSource`]: bidirectional levels, a run per
//!   (direction, face), each shaped by rustybuzz in logical order,
//!   greedy line breaking at UAX #14 opportunities, and each line put
//!   in visual order. Its output, a [`ShapedRun`], is glyph keys a
//!   rasteriser can draw and clusters in source order. M81/T81.2 built
//!   it; since M81/T81.3 `fulgurite-shell`'s `FontStack` implements
//!   [`FaceSource`] and paints from it under its `shaping` feature, in
//!   `Shaping::Complex`.
//! - [`ComplexText`], a [`TextMeasure`] over one face: the same
//!   [`Shaper`] through a single-face [`FaceSource`], so a `Host` caller
//!   measures with it as before T81.2.
//!
//! # Why this is a crate and not a feature
//!
//! `docs/text-render-adoption-decision.md` declined a heavyweight text
//! stack twice, and the reasons still hold **for the default**: fontdue
//! measures in 2.9 µs a label and the embedded profile has a baked
//! bitmap face with no shaper at all. What was missing was a way for an
//! application that genuinely needs Arabic or Devanagari to get it
//! *without* changing that default for everyone else.
//!
//! A separate crate is that way, and it is the M15 gating policy's
//! strongest mechanism: nothing here enters a dependency graph unless a
//! manifest names it — since M81/T81.1 that manifest is the shell's,
//! behind its default-off `shaping` feature. The core is untouched,
//! `BakedFace` is untouched, and `just thumb` still builds the core with
//! no `std` and no allocator.
//!
//! # What it changes — measured and painted, under `Complex`
//!
//! Until M81/T81.3 this section was "measurement only": the shaper's box
//! and clusters were right, and the painter drew the *string* with its
//! own cmap lookup in logical order, so Arabic was painted unjoined and
//! left to right (R10-F2, `docs/plan-text-correctness.md` §2.1). Since
//! T81.3 a `FontStack` in `Shaping::Complex` measures, reports clusters
//! **and paints** through [`Shaper`] — in `FontStack::place_run_into`,
//! the one function both backends place glyphs with — so what is painted
//! is the shaper's glyphs (`fulgurite-shell/tests/paint_shaped.rs`).
//! A run in which no character needs shaping keeps fontdue's layout even
//! there: shaping Latin through rustybuzz cost 2.2–3.6× `Basic` (K81a,
//! `docs/results-text.md` M81/T81.3).
//!
//! **A program selects it** (M81/T81.4): `Program::shaping(Shaping::Complex)`
//! carries the mode to the session's measurer, the agent's audit, the
//! window (through `Session::font_source`'s mode, before its first backend
//! and after every swap) and the headless shots
//! (`docs/plan-shaped-paint.md`). A
//! bare `Host` caller builds a `Complex` stack and hands clones to its
//! measurer and canvas by hand.
#![forbid(unsafe_code)]

use fulgurite::cx::{Cluster, GlyphSink, TextMeasure};
pub use fulgurite::cx::LineIx;
use fulgurite::desc::Size;
use fulgurite::text::GlyphKey;
use rustybuzz::{Direction, Script, ShapePlan, UnicodeBuffer};
use unicode_bidi::BidiDataSource;
use unicode_script::{Script as Us, UnicodeScript};
use unicode_bidi::{BidiClass, Level, ParagraphBidiInfo};
use unicode_linebreak::BreakOpportunity;

/// Where a [`Shaper`] gets its faces: which face draws a character, and
/// that face's bytes — M81/T81.2 (`docs/plan-shaped-paint.md`, "The
/// shaper").
///
/// Two required methods (and [`FaceSource::face_for_cluster`], provided,
/// M99/T99.9) so the **rule stays with the stack that owns it**: the
/// shell's `FontStack` answers by its own regular/bold split, its
/// fallback faces and its substitution table, and the shaper never
/// copies that rule into a second crate (the review's T3 (2)). Face ids
/// are the stack's: 0 regular, 1 bold, 2 + k fallback `k`, as
/// [`GlyphKey::face`] names them.
pub trait FaceSource {
    /// The face that draws `ch` at `weight`, and the character to shape
    /// in its place (`ch` itself unless the stack substitutes one, as it
    /// does `\u{2212}` → `-` for a face without a minus sign). The
    /// substitute is shaped with `ch`'s byte offset, so a cluster still
    /// indexes the caller's string.
    fn face_for(&self, ch: char, weight: f32) -> (u8, char);

    /// That face's bytes and **its index in a collection** (0 for a
    /// single face), loading it on first use as the stack's own fallback
    /// slots do. `'static` because a parsed `rustybuzz::Face` borrows them
    /// for as long as the [`Shaper`] keeps it. `None` for a face that
    /// cannot be had; the shaper then draws that character with face 0.
    ///
    /// The index is part of the answer (M91/T91.29, R-shell-text-3): the
    /// shaper parsed every face at index 0, while the rasteriser draws the
    /// stack's slot at its own index, so a `.ttc` fallback at index 2 was
    /// shaped with face 0's glyph ids and drawn from face 2's outlines.
    fn bytes(&self, face: u8) -> Option<(&'static [u8], u32)>;

    /// The face that maps **every** character of grapheme cluster
    /// `cluster` at `weight`, the first in the source's own order — M99/T99.9
    /// (`docs/plan-review-fixes-a78486f0.md`, R-n-text-2), the rule a
    /// HarfBuzz stack and Pango follow. `None` when no one face does, or
    /// when the source cannot say: the shaper then tries the faces
    /// [`FaceSource::face_for`] gave the cluster's characters, and failing
    /// that keeps each character's own.
    ///
    /// Provided, answering `None`, because a source of one face has
    /// nothing to choose between; a source of several should answer, since
    /// the per-character faces need not include the one that maps the
    /// whole (a mark from a symbol face, its base from the primary, and a
    /// CJK face holding both).
    fn face_for_cluster(&self, cluster: &str, weight: f32) -> Option<u8> {
        let _ = (cluster, weight);
        None
    }
}

/// One shaped glyph: what a rasteriser draws and where.
///
/// `x` is from the start of its line, in px, the glyph's own offset
/// included; `y` is from the baseline, px, **downward** (rustybuzz's
/// offsets point up and are negated here, as a screen's y runs). Lines
/// are laid out from x = 0 whatever their direction: aligning a line in
/// its box is the caller's, as it is for every measurer here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapedGlyph {
    pub key: GlyphKey,
    pub x: f32,
    pub y: f32,
    pub line: LineIx,
}

/// One laid-out line of a [`ShapedRun`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapedLine {
    /// The source bytes the line holds, `start..end`.
    pub start: u32,
    pub end: u32,
    /// Its width in px. A line a soft wrap ended does not count the
    /// whitespace it ends in (that hangs past the edge); a line a
    /// paragraph or a line separator ends keeps it, as an unwrapped run
    /// always did.
    pub width: f32,
    /// The paragraph's base direction.
    pub rtl: bool,
}

/// What [`Shaper::shape`] produced: glyphs line by line in **visual**
/// order, clusters in **source** order, and the lines. The caller keeps
/// one and the shaper refills it, so a steady frame allocates nothing
/// for it.
#[derive(Clone, Debug, Default)]
pub struct ShapedRun {
    pub glyphs: Vec<ShapedGlyph>,
    /// Every cluster boundary, in rising byte order with `x` the leading
    /// edge ([`Cluster`]'s contract), then the trailing insertion point
    /// (byte = the text's length), which carries the last paragraph's
    /// direction and sits at that direction's end of the last line.
    ///
    /// **A direction change is two insertion points** — M81/T81.5. Where
    /// the next character (or the text's end) runs the other way, the
    /// offset between them has two places on screen: the trailing edge
    /// of the run that ends there, and the leading edge of what follows.
    /// The first is reported too, *before* the second and with the same
    /// byte, carrying the ending run's `rtl` and line. Leading edges
    /// alone cannot give it: in `abc שלום` the edge between the space
    /// and the Hebrew word is neither cluster's leading edge, so a
    /// selection's tint could not end there (`docs/plan-shaped-paint.md`,
    /// "What building found"). A run with no direction change — every
    /// run that builds no `ParagraphBidiInfo` — has none, so its list is
    /// unchanged. A reader that wants one place per offset takes the
    /// last cluster with that byte.
    pub clusters: Vec<Cluster>,
    pub lines: Vec<ShapedLine>,
    /// Whether `unicode_bidi` ordered this run: some character has a
    /// right-to-left bidi class. A run without one builds no `ParagraphBidiInfo`
    /// and allocates nothing for it; one with one allocates what
    /// `unicode_bidi` does, which M81/T81.3's allocation gate counts per
    /// run of this kind.
    pub bidi: bool,
}

impl ShapedRun {
    pub fn new() -> Self {
        Self::default()
    }

    /// Empty all three, keeping their capacity, and clear `bidi`.
    pub fn clear(&mut self) {
        self.glyphs.clear();
        self.clusters.clear();
        self.lines.clear();
        self.bidi = false;
    }

    /// The widest line, px.
    pub fn width(&self) -> f32 {
        self.lines.iter().fold(0.0, |w, l| w.max(l.width))
    }

    /// How many lines the run landed on; at least 1 once shaped.
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }
}

/// One glyph in **logical** order, before lines exist.
#[derive(Clone, Copy, Debug)]
struct Logical {
    id: u16,
    face: u8,
    /// The caller's byte offset of the cluster this glyph belongs to.
    cluster: u32,
    advance: f32,
    dx: f32,
    dy: f32,
    /// A line separator's glyph, or a default-ignorable character's
    /// ([`fulgurite::text::default_ignorable`], M99/T99.11): it takes no
    /// width and is not drawn, whatever the face holds for it.
    separator: bool,
}

/// One cluster in logical order: its glyphs are `logical[g0..g1]`.
#[derive(Clone, Copy, Debug)]
struct Unit {
    byte: u32,
    g0: u32,
    g1: u32,
    advance: f32,
    space: bool,
}

/// A paragraph's range.
#[derive(Clone, Copy, Debug)]
struct Para {
    start: usize,
    end: usize,
    /// Its base direction; set once its bidi levels exist.
    rtl: bool,
}

/// One line's place in the run being built.
#[derive(Clone, Copy, Debug)]
struct LineAt {
    units: (usize, usize),
    soft: bool,
    line: LineIx,
}

/// A text shaper over a [`FaceSource`] — M81/T81.2
/// (`docs/plan-shaped-paint.md`, "The shaper").
///
/// Per paragraph (split by this crate at LF, CR, NEL and U+2029, a CRLF
/// once, since M99/T99.12): `unicode_bidi` levels, **skipped when no
/// character has a right-to-left bidi class**, so a Latin run builds no
/// `ParagraphBidiInfo`; the paragraph split into runs of one direction and one
/// face; each run shaped by rustybuzz in logical order, characters
/// pushed one by one with their own byte offsets so a substitute keeps
/// its source byte; greedy line breaking at UAX #14 opportunities
/// (`unicode-linebreak`) within `max_w`, a word wider than `max_w`
/// broken between its clusters; then each line reordered visually
/// (`ParagraphBidiInfo::visual_runs`, which applies the line-level rules).
///
/// It keeps one parsed `rustybuzz::Face` per face id, rustybuzz's shape
/// plans per (face, direction, script), its `UnicodeBuffer`, and its
/// scratch, so shaping again allocates only what `unicode_bidi`
/// allocates (T81.3 counts it). A face is re-parsed when its source
/// hands back different bytes for its id, so one shaper can serve two
/// sources without mixing their faces.
///
/// **Joining across a line break is not re-shaped**: a run is shaped
/// once, before it is broken, so an Arabic word broken mid-word by a box
/// narrower than it keeps the joined forms it had whole.
#[derive(Default)]
pub struct Shaper {
    faces: Vec<Option<(&'static [u8], u32, rustybuzz::Face<'static>)>>,
    plans: Vec<(u8, Direction, Script, ShapePlan)>,
    buffer: Option<UnicodeBuffer>,
    logical: Vec<Logical>,
    units: Vec<Unit>,
    paras: Vec<Para>,
    breaks: Vec<(u32, bool)>,
    /// The grapheme clusters of more than one character in the paragraph
    /// being shaped, as byte ranges in rising order (M99/T99.9): a unit
    /// starting strictly inside one is not a caret stop.
    graphemes: Vec<(u32, u32)>,
    /// A cluster's faces, while one is chosen for it.
    candidates: Vec<u8>,
    /// One line's levels and visual runs while it is placed (M99/T99.13),
    /// kept so a line reorders without allocating.
    line: LineScratch,
    /// The open paired brackets of the paragraph being shaped, each with
    /// the script it was resolved to (M99/T99.10), innermost last.
    brackets: Vec<(char, Option<Us>)>,
    /// The trailing insertion points at direction changes, before they
    /// are merged into the run's clusters (`ShapedRun::clusters`).
    closing: Vec<Cluster>,
    /// Whether the plans leave out the font's kerning (OpenType's kern table)
    /// ([`Shaper::set_kerning`]); `false`, kerning on, by default.
    unkerned: bool,
}

/// Whether `c` is a right-to-left bidi class, or an embedding that can
/// make one. Arabic numbers are included: they can raise a level even in
/// a left-to-right paragraph.
fn rtl_class(c: char) -> bool {
    matches!(
        unicode_bidi::bidi_class(c),
        BidiClass::R | BidiClass::AL | BidiClass::AN | BidiClass::RLE | BidiClass::RLO | BidiClass::RLI
    )
}

/// A character that ends a line by itself: it draws nothing and takes
/// no width. **Core's [`fulgurite::text::ends_line`]** since M98/T98.6,
/// so the set the widgets filter by is this one; the break itself comes
/// from `unicode_linebreak`'s mandatory class, and
/// `crates/fulgurite-shell/tests/line_ends.rs` holds the two equal.
fn line_separator(c: char) -> bool {
    fulgurite::text::ends_line(c)
}

/// A default-ignorable character the shaper needs as itself, because it
/// changes how its neighbours shape: the joiners (U+200C, U+200D), the
/// combining grapheme joiner, the variation selectors (standardised,
/// ideographic and Mongolian U+180B–U+180D) and the emoji tag characters.
/// Every other ignorable reaches rustybuzz as a zero-width space
/// (M99/T99.11).
fn shapes_others(c: char) -> bool {
    matches!(c, '\u{200c}' | '\u{200d}' | '\u{34f}' | '\u{180b}'..='\u{180d}' | '\u{fe00}'..='\u{fe0f}'
        | '\u{e0020}'..='\u{e007f}' | '\u{e0100}'..='\u{e01ef}')
}

/// A character after which a new bidi paragraph starts: one that ends a
/// line ([`line_separator`]) and is bidi class B — LF, CR, NEL and U+2029
/// (M99/T99.12). U+001C–U+001E are class B and end no line, so they split
/// nothing; VT, FF and U+2028 end a line and are not B, so they break a
/// line inside a paragraph.
fn paragraph_separator(c: char) -> bool {
    line_separator(c) && unicode_bidi::bidi_class(c) == BidiClass::B
}

impl Shaper {
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether runs are kerned (OpenType's kern, on by default,
    /// as HarfBuzz has it) — M99/T99.14. `Basic`'s fontdue layout does not
    /// kern, so a run with kerning off advances Latin as `Basic` does,
    /// which is how `crates/fulgurite-shell/tests/latin_advance.rs` holds
    /// the two modes' carets equal and prints what kerning adds on top
    /// (`docs/results-text.md`, M99/T99.14). A change drops the kept
    /// plans, which were built for the other setting.
    pub fn set_kerning(&mut self, on: bool) {
        if self.unkerned == on {
            self.unkerned = !on;
            self.plans.clear();
        }
    }

    /// Whether face `id` is parsed and current, parsing it (again, if
    /// its bytes moved) from `src`.
    fn ensure_face<S: FaceSource + ?Sized>(&mut self, src: &S, id: u8) -> bool {
        let Some((bytes, index)) = src.bytes(id) else { return false };
        let i = id as usize;
        if self.faces.len() <= i {
            self.faces.resize_with(i + 1, || None);
        }
        // The same bytes at another index are another face: two slots of
        // one `.ttc` share a buffer.
        if matches!(&self.faces[i], Some((b, k, _)) if core::ptr::eq(*b, bytes) && *k == index) {
            return true;
        }
        self.plans.retain(|p| p.0 != id);
        self.faces[i] = rustybuzz::Face::from_slice(bytes, index).map(|f| (bytes, index, f));
        self.faces[i].is_some()
    }

    /// The face and character `src` picks for `ch`, with face 0 standing
    /// in for a face that cannot be loaded.
    fn face_of<S: FaceSource + ?Sized>(&mut self, src: &S, ch: char, weight: f32) -> (u8, char) {
        let (face, sub) = src.face_for(ch, weight);
        if self.ensure_face(src, face) {
            (face, sub)
        } else {
            (0, ch)
        }
    }

    /// Shape `text` at `px` and `weight`, wrapped to `max_w` (no wrap
    /// when it is not finite and positive), into `out`. Each paragraph's
    /// base direction is its own first strong character's (UAX #9 P2, P3).
    pub fn shape<S: FaceSource + ?Sized>(
        &mut self,
        src: &S,
        text: &str,
        px: f32,
        weight: f32,
        max_w: f32,
        out: &mut ShapedRun,
    ) {
        self.shape_in(src, text, px, weight, max_w, None, out)
    }

    /// [`Shaper::shape`] with every paragraph's base direction given —
    /// M100/T100.1 (`docs/plan-review-fixes-fc924cb5.md`,
    /// R-o-widgets-text-1): `Some(true)` right to left, `Some(false)` left
    /// to right, `None` each paragraph's own (UAX #9 HL1). What a renderer
    /// shapes one line of a wrapped paragraph with, so the line is
    /// reordered at its paragraph's level, as the paragraph's clusters
    /// were. A run with nothing right to left in it is laid out as one
    /// left-to-right run whatever it is told, as before.
    #[allow(clippy::too_many_arguments)]
    pub fn shape_in<S: FaceSource + ?Sized>(
        &mut self,
        src: &S,
        text: &str,
        px: f32,
        weight: f32,
        max_w: f32,
        base: Option<bool>,
        out: &mut ShapedRun,
    ) {
        out.clear();
        if text.is_empty() {
            // One cluster: the caret position in an empty field, the
            // contract every measurer here honours.
            out.clusters.push(Cluster { byte: 0, x: 0.0, line: 0, rtl: false });
            out.lines.push(ShapedLine { start: 0, end: 0, width: 0.0, rtl: false });
            return;
        }
        let wrap = max_w.is_finite() && max_w > 0.0;

        // Bidi only when something can be right to left: a Latin run
        // builds no bidi levels and allocates nothing for them.
        let bidi = text.chars().any(rtl_class);
        out.bidi = bidi;
        self.paras.clear();
        if bidi {
            // **Paragraphs are this crate's, not `unicode_bidi`'s** —
            // M99/T99.12, R-n-text-5. Bidi's own split (class B) ends a
            // paragraph after a CR and again after the LF of a CRLF, so
            // `\r\n` with an RTL character anywhere was two breaks, and
            // after U+001C–U+001E, which no measurer breaks a line at. A
            // paragraph ends at a character that both ends a line
            // ([`fulgurite::text::ends_line`]) and separates bidi
            // paragraphs (LF, CR, NEL, U+2029), a CRLF once; each gets
            // its own levels ([`ParagraphBidiInfo`], which reads no class
            // B inside it as a split). VT, FF and U+2028 end a line
            // inside a paragraph, as UAX #9 has them.
            let mut start = 0usize;
            let mut chars = text.char_indices().peekable();
            // line-break: `paragraph_separator` decides; `'\r'` and `'\n'` only pair a CRLF into one separator.
            while let Some((i, c)) = chars.next() {
                if !paragraph_separator(c) || (c == '\r' && chars.peek().is_some_and(|&(_, n)| n == '\n')) {
                    continue;
                }
                let end = i + c.len_utf8();
                self.paras.push(Para { start, end, rtl: false });
                start = end;
            }
            if start < text.len() || self.paras.is_empty() {
                self.paras.push(Para { start, end: text.len(), rtl: false });
            }
        } else {
            self.paras.push(Para { start: 0, end: text.len(), rtl: false });
        }

        // Break opportunities for the whole text, (byte, mandatory), in
        // rising byte order.
        self.breaks.clear();
        self.breaks.extend(
            unicode_linebreak::linebreaks(text).map(|(b, o)| (b as u32, matches!(o, BreakOpportunity::Mandatory))),
        );

        let mut line: LineIx = 0;
        let mut last_rtl = false;
        let mut closing = core::mem::take(&mut self.closing);
        closing.clear();
        for pi in 0..self.paras.len() {
            let mut para = self.paras[pi];
            let slice = &text[para.start..para.end];
            // A paragraph with nothing right to left in a bidi text is
            // all level 0, which is what no levels at all lay out.
            let level = base.map(|rtl| if rtl { Level::rtl() } else { Level::ltr() });
            let info = (bidi && slice.chars().any(rtl_class)).then(|| ParagraphBidiInfo::new(slice, level));
            para.rtl = info.as_ref().is_some_and(|i| i.paragraph_level.is_rtl());
            last_rtl = para.rtl;
            self.shape_paragraph(src, text, px, weight, para, info.as_ref());
            self.break_and_place(px, wrap, max_w, para, info.as_ref(), &mut line, out, &mut closing);
        }

        // Clusters arrive per line in visual order; the contract is
        // source order.
        out.clusters.sort_unstable_by_key(|c| c.byte);
        // Each direction change's trailing insertion point goes in
        // before the cluster with its byte (`ShapedRun::clusters`):
        // merged from the back, a regular cluster taking the later slot
        // on a tie. Only a bidi run has any.
        if !closing.is_empty() {
            closing.sort_unstable_by_key(|c| c.byte);
            let (mut i, mut j) = (out.clusters.len(), closing.len());
            out.clusters.extend_from_slice(&closing);
            let mut k = out.clusters.len();
            while j > 0 {
                k -= 1;
                if i > 0 && out.clusters[i - 1].byte >= closing[j - 1].byte {
                    i -= 1;
                    out.clusters[k] = out.clusters[i];
                } else {
                    j -= 1;
                    out.clusters[k] = closing[j];
                }
            }
        }
        self.closing = closing;

        // The insertion point after the last character: the paragraph
        // direction's end of the last line, or the start of a new empty
        // line when the text ends in a line separator.
        let len = text.len() as u32;
        let (x, l) = if text.chars().next_back().is_some_and(line_separator) {
            out.lines.push(ShapedLine { start: len, end: len, width: 0.0, rtl: last_rtl });
            (0.0, line)
        } else {
            let w = out.lines.last().map_or(0.0, |l| l.width);
            (if last_rtl { 0.0 } else { w }, line.saturating_sub(1))
        };
        out.clusters.push(Cluster { byte: len, x, line: l, rtl: last_rtl });
    }

    /// Itemise one paragraph into runs of one direction, one face and one
    /// script (M99/T99.10),
    /// shape each, and leave its glyphs in `self.logical` and its
    /// clusters in `self.units`, both in logical order.
    fn shape_paragraph<S: FaceSource + ?Sized>(
        &mut self,
        src: &S,
        text: &str,
        px: f32,
        weight: f32,
        para: Para,
        bidi: Option<&ParagraphBidiInfo<'_>>,
    ) {
        self.logical.clear();
        self.units.clear();
        self.graphemes.clear();
        self.brackets.clear();
        let slice = &text[para.start..para.end];
        // (start, direction, face, script): a run's script is `None` while
        // it holds only Common and Inherited characters.
        let mut run: Option<(usize, bool, u8, Option<Us>)> = None;
        // **One face per grapheme cluster** — M99/T99.9, R-n-text-2: the
        // first face in stack order that maps every character of it, so a
        // joiner or mark the primary face maps is shaped with its base and
        // the shaper sees the whole sequence (र्‍य's eyelash ra, क्‍ष's half
        // form, lam-ZWJ's initial form). Where no face maps the whole, each
        // character keeps its own face, and the units are merged below.
        let bytes = slice.as_bytes();
        let mut gs = 0usize;
        while gs < slice.len() {
            // K99.9's response (`docs/results-costs-m99b.md`): an ASCII
            // character followed by ASCII (or the end) is a cluster of
            // its own, except CR before LF, so no boundary rule and no
            // line-break: CR before LF is one grapheme cluster (UAX #29 GB3), so the ASCII fast path leaves that pair to `grapheme_end`; the paragraph split is `ends_line`'s
            // cluster face is asked for it.
            let ascii = bytes[gs] < 0x80 && bytes.get(gs + 1).is_none_or(|&n| n < 0x80 && !(bytes[gs] == b'\r' && n == b'\n'));
            let ge = if ascii { gs + 1 } else { fulgurite::text::grapheme_end(slice, gs) };
            if slice[gs..ge].chars().nth(1).is_some() {
                self.graphemes.push(((para.start + gs) as u32, (para.start + ge) as u32));
            }
            let whole = if ascii { None } else { self.cluster_face(src, &slice[gs..ge], weight) };
            // **Its script** — M99/T99.10, R-n-text-3: the first real
            // script among its characters (a space and the spacing mark
            // UAX #29 joins to it are the mark's); Common and Inherited
            // take the run they fall in, a closing bracket its opener's.
            let script = self.script_of(&slice[gs..ge], run.and_then(|r| r.3));
            for (off, ch) in slice[gs..ge].char_indices() {
                let (off, byte) = (gs + off, para.start + gs + off);
                let rtl = bidi.is_some_and(|b| b.levels[off].is_rtl());
                let face = whole.unwrap_or_else(|| self.face_of(src, ch, weight).0);
                match run {
                    Some((s, r, f, sc)) if r != rtl || f != face || (sc.is_some() && script.is_some() && sc != script) => {
                        self.shape_run(src, text, (s, byte), r, f, sc, px, weight);
                        run = Some((byte, rtl, face, script));
                    }
                    None => run = Some((byte, rtl, face, script)),
                    Some((s, r, f, None)) => run = Some((s, r, f, script)),
                    _ => {}
                }
            }
            gs = ge;
        }
        if let Some((s, r, f, sc)) = run {
            self.shape_run(src, text, (s, para.end), r, f, sc, px, weight);
        }

        // Clusters, in logical order: consecutive glyphs with one
        // cluster value. `next` walks the multi-character clusters beside
        // them, both in rising byte order.
        let mut next = 0usize;
        let mut g = 0usize;
        while g < self.logical.len() {
            let byte = self.logical[g].cluster;
            let mut e = g;
            let mut advance = 0.0;
            while e < self.logical.len() && self.logical[e].cluster == byte {
                advance += self.logical[e].advance;
                e += 1;
            }
            let space = text[byte as usize..].chars().next().is_some_and(char::is_whitespace);
            // **A caret stop is a grapheme boundary** — M99/T99.9: a unit
            // that starts inside a cluster (one drawn from two faces, or
            // two directions, so shaped as two runs) joins the unit before
            // it, so no caret stop and no mid-word break falls inside it.
            // The merged unit is placed with its first character's run; a
            // direction change inside a cluster is a mark whose bidi class
            // `unicode_bidi`'s tables are older than (an unassigned Arabic
            // mark reads AL), and its glyphs stay beside their base.
            while next < self.graphemes.len() && self.graphemes[next].1 <= byte {
                next += 1;
            }
            let inside = self.graphemes.get(next).is_some_and(|&(a, _)| a < byte);
            match self.units.last_mut() {
                Some(u) if inside && u.g1 == g as u32 => {
                    u.g1 = e as u32;
                    u.advance += advance;
                }
                _ => self.units.push(Unit { byte, g0: g as u32, g1: e as u32, advance, space }),
            }
            g = e;
        }
    }

    /// The script cluster `g` is shaped as — M99/T99.10, R-n-text-3
    /// (Q2 (a)): its first character of a real script. One of only
    /// Common, Inherited or unassigned characters takes `current`, the script of
    /// the run it falls in (`None` at a paragraph's or run's start, where
    /// the run takes the next real script it meets: the preceding run's,
    /// otherwise the following). A paired bracket (UAX #9's
    /// Bidi_Paired_Bracket, as `unicode-bidi` has it) is the exception:
    /// an opener is remembered with the script it took, and its closer
    /// takes that, so `क (abc) ख`'s `)` is Devanagari, not Latin.
    fn script_of(&mut self, g: &str, current: Option<Us>) -> Option<Us> {
        let mut chars = g.chars();
        let c = chars.next()?;
        if c.is_ascii() && g.len() == 1 {
            if c.is_ascii_alphabetic() {
                return Some(Us::Latin);
            } else if !matches!(c, '(' | ')' | '[' | ']' | '{' | '}') {
                return current;
            }
        } else if let Some(s) = g.chars().map(|c| c.script()).find(|s| !matches!(s, Us::Common | Us::Inherited | Us::Unknown)) {
            return Some(s);
        }
        let Some(pair) = unicode_bidi::HardcodedBidiData.bidi_matched_opening_bracket(c) else { return current };
        if pair.is_open {
            // A bounded stack, as UAX #9's BD16 keeps (63 deep): past it
            // an opener is not remembered, and its closer takes the run's.
            if self.brackets.len() < 63 {
                self.brackets.push((pair.opening, current));
            }
            return current;
        }
        match self.brackets.iter().rposition(|&(o, _)| o == pair.opening) {
            Some(i) => {
                let opened = self.brackets[i].1;
                self.brackets.truncate(i);
                opened.or(current)
            }
            None => current,
        }
    }

    /// The face cluster `g` is shaped with — M99/T99.9: `None` for a
    /// cluster of one character (its own face) or one whose characters
    /// all come from one face; otherwise the first of its characters'
    /// faces, in stack order (the face asked for, the other primary, then
    /// the fallbacks by id), whose parsed face maps every character of it
    /// (whitespace, line separators and default-ignorable characters need
    /// no glyph). `None` too when no one face does.
    fn cluster_face<S: FaceSource + ?Sized>(&mut self, src: &S, g: &str, weight: f32) -> Option<u8> {
        let mut chars = g.chars();
        let first = chars.next()?;
        chars.next()?;
        let mut candidates = core::mem::take(&mut self.candidates);
        candidates.clear();
        let one = self.face_of(src, first, weight).0;
        candidates.push(one);
        for ch in g.chars().skip(1) {
            let f = self.face_of(src, ch, weight).0;
            if !candidates.contains(&f) {
                candidates.push(f);
            }
        }
        let chosen = if candidates.len() == 1 {
            None
        } else if let Some(f) = src.face_for_cluster(g, weight).filter(|&f| self.ensure_face(src, f)) {
            Some(f)
        } else {
            // Stack order: the face a space is given (the one `weight`
            // asks for), the other primary, then the fallbacks by id.
            let asked = self.face_of(src, ' ', weight).0;
            candidates.sort_unstable_by_key(|&f| (f != asked, f));
            let drawn = |c: char| !(c.is_whitespace() || line_separator(c) || fulgurite::text::default_ignorable(c));
            candidates.iter().copied().find(|&f| match self.faces.get(f as usize) {
                Some(Some((_, _, hb))) => g.chars().filter(|&c| drawn(c)).all(|c| hb.glyph_index(c).is_some()),
                _ => false,
            })
        };
        self.candidates = candidates;
        chosen
    }

    /// Shape `text[range]`, one direction, one face and one script,
    /// appending its glyphs to `self.logical` in logical order. The buffer
    /// is told its script (M99/T99.10): rustybuzz would guess it from the
    /// run's first letter. A run of Common characters alone is left
    /// unset, and rustybuzz's guess finds no script in it either.
    #[allow(clippy::too_many_arguments)]
    fn shape_run<S: FaceSource + ?Sized>(
        &mut self,
        src: &S,
        text: &str,
        (start, end): (usize, usize),
        rtl: bool,
        face: u8,
        script: Option<Us>,
        px: f32,
        weight: f32,
    ) {
        let mut buf = self.buffer.take().unwrap_or_default();
        buf.clear();
        buf.set_direction(if rtl { Direction::RightToLeft } else { Direction::LeftToRight });
        if let Some(tag) = script.and_then(|s| <[u8; 4]>::try_from(s.short_name().as_bytes()).ok()) {
            if let Some(s) = Script::from_iso15924_tag(rustybuzz::ttf_parser::Tag::from_bytes(&tag)) {
                buf.set_script(s);
            }
        }
        for (off, ch) in text[start..end].char_indices() {
            // Pushed one by one with the caller's byte: a substitute
            // (`\u{2212}` → `-`) keeps its source offset. A line
            // separator is shaped as a space and drawn as nothing.
            let sub = if line_separator(ch) {
                ' '
            } else if fulgurite::text::default_ignorable(ch) && !shapes_others(ch) {
                // M99/T99.11: one rustybuzz hides (its own cluster, no
                // advance), whichever ignorable it was. rustybuzz's list
                // is older than the UCD's (U+180F, the Hangul fillers,
                // the reserved members are drawn), and a mark among them
                // merges into its base's cluster, where `separator` below
                // cannot find its glyph.
                '\u{200b}'
            } else {
                self.face_of(src, ch, weight).1
            };
            buf.add(sub, (start + off) as u32);
        }
        // Fills only what is unset: a run of Common characters alone, in
        // which it finds no script either. Kept so the plan is built for
        // what rustybuzz will shape (`shape_with_plan` guesses again).
        buf.guess_segment_properties();
        let (script, direction) = (buf.script(), buf.direction());

        let Some(Some((_, _, hb))) = self.faces.get(face as usize) else {
            // No face at all, not even face 0: every character still
            // gets a cluster, with no glyph and no width.
            for (off, ch) in text[start..end].char_indices() {
                self.logical.push(Logical {
                    id: 0,
                    face,
                    cluster: (start + off) as u32,
                    advance: 0.0,
                    dx: 0.0,
                    dy: 0.0,
                    separator: line_separator(ch),
                });
            }
            self.buffer = Some(buf);
            return;
        };
        let upem = hb.units_per_em() as f32;
        let scale = if upem > 0.0 { px / upem } else { 0.0 };
        let pi = match self.plans.iter().position(|p| p.0 == face && p.1 == direction && p.2 == script) {
            Some(i) => i,
            None => {
                const UNKERNED: &[rustybuzz::Feature] = &[rustybuzz::Feature {
                    tag: rustybuzz::ttf_parser::Tag::from_bytes(b"kern"),
                    value: 0,
                    start: 0,
                    end: u32::MAX,
                }];
                let features = if self.unkerned { UNKERNED } else { &[] };
                self.plans.push((face, direction, script, ShapePlan::new(hb, direction, Some(script), None, features)));
                self.plans.len() - 1
            }
        };
        let glyphs = rustybuzz::shape_with_plan(hb, &self.plans[pi].3, buf);
        let first = self.logical.len();
        for (info, pos) in glyphs.glyph_infos().iter().zip(glyphs.glyph_positions()) {
            // A default-ignorable character draws nothing (M99/T99.11,
            // R-n-text-4): rustybuzz hides most of them as a zero-advance
            // space, but its list is HarfBuzz's, which leaves the Hangul
            // fillers, the Khmer inherent vowels, the Mongolian selectors
            // and the reserved members drawn. Its own glyph is blanked
            // here; one merged into a neighbour's cluster had no glyph.
            let separator = text[info.cluster as usize..]
                .chars()
                .next()
                .is_some_and(|c| line_separator(c) || fulgurite::text::default_ignorable(c));
            self.logical.push(Logical {
                id: info.glyph_id as u16,
                face,
                cluster: info.cluster,
                advance: if separator { 0.0 } else { pos.x_advance as f32 * scale },
                dx: pos.x_offset as f32 * scale,
                dy: pos.y_offset as f32 * scale,
                separator,
            });
        }
        if rtl {
            // rustybuzz hands a right-to-left run back in visual order;
            // the breaker wants logical.
            self.logical[first..].reverse();
        }
        self.buffer = Some(glyphs.clear());
    }

    /// The break opportunity before `byte`: `Some(true)` mandatory,
    /// `Some(false)` allowed, `None` none.
    fn opportunity(&self, byte: u32) -> Option<bool> {
        self.breaks.binary_search_by_key(&byte, |b| b.0).ok().map(|i| self.breaks[i].1)
    }

    /// Greedy line breaking over the paragraph's clusters, then each
    /// line placed in visual order into `out`.
    #[allow(clippy::too_many_arguments)]
    fn break_and_place(
        &mut self,
        px: f32,
        wrap: bool,
        max_w: f32,
        para: Para,
        bidi: Option<&ParagraphBidiInfo<'_>>,
        line: &mut LineIx,
        out: &mut ShapedRun,
        closing: &mut Vec<Cluster>,
    ) {
        let n = self.units.len();
        if n == 0 {
            // An empty paragraph still occupies a line.
            out.lines.push(ShapedLine { start: para.start as u32, end: para.end as u32, width: 0.0, rtl: para.rtl });
            *line = line.saturating_add(1);
            return;
        }
        let mut scratch = core::mem::take(&mut self.line);
        let mut start = 0usize;
        while start < n {
            // `ink` is the line's width without the whitespace it ends
            // in: a break is judged on what would be visible.
            let (mut ink, mut width) = (0.0f32, 0.0f32);
            let mut last_ok: Option<usize> = None;
            let (mut end, mut soft) = (n, false);
            for k in start..n {
                let u = self.units[k];
                if k > start {
                    match self.opportunity(u.byte) {
                        Some(true) => {
                            end = k;
                            break;
                        }
                        Some(false) => last_ok = Some(k),
                        None => {}
                    }
                }
                let w = width + u.advance;
                let i = if u.space { ink } else { w };
                if wrap && i > max_w && k > start {
                    // Back to the last opportunity on this line, or —
                    // a word wider than the box — between clusters.
                    end = last_ok.unwrap_or(k);
                    soft = true;
                    break;
                }
                (width, ink) = (w, i);
            }
            self.place_line(px, LineAt { units: (start, end), soft, line: *line }, para, bidi, out, closing, &mut scratch);
            *line = line.saturating_add(1);
            start = end;
        }
        self.line = scratch;
    }

    /// Place one line's units in visual order, and push to `closing` the
    /// trailing insertion point of every visual run whose logical
    /// successor runs the other way: the next unit on the line, or, after
    /// a paragraph's last unit, the text's end in the paragraph's
    /// direction (the trailing insertion point `shape` adds).
    #[allow(clippy::too_many_arguments)]
    fn place_line(
        &self,
        px: f32,
        at: LineAt,
        para: Para,
        bidi: Option<&ParagraphBidiInfo<'_>>,
        out: &mut ShapedRun,
        closing: &mut Vec<Cluster>,
        scratch: &mut LineScratch,
    ) {
        let (start, end) = at.units;
        let units = &self.units[start..end];
        let lb = units[0].byte as usize;
        let le = if end < self.units.len() { self.units[end].byte as usize } else { para.end };
        let line = at.line;
        let mut pen = 0.0f32;
        let place = |u: &Unit, rtl: bool, pen: &mut f32, out: &mut ShapedRun| {
            let x0 = *pen;
            let glyphs = &self.logical[u.g0 as usize..u.g1 as usize];
            let mut put = |g: &Logical| {
                if !g.separator {
                    out.glyphs.push(ShapedGlyph {
                        key: GlyphKey { px_bits: px.to_bits(), index: g.id, face: g.face, phase: 0 },
                        x: *pen + g.dx,
                        y: -g.dy,
                        line,
                    });
                }
                *pen += g.advance;
            };
            if rtl {
                glyphs.iter().rev().for_each(&mut put);
            } else {
                glyphs.iter().for_each(&mut put);
            }
            // The leading edge: where reading the cluster starts.
            out.clusters.push(Cluster { byte: u.byte, x: if rtl { *pen } else { x0 }, line, rtl });
        };
        match bidi {
            Some(info) => {
                // The paragraph's own offsets: its levels start at its
                // first byte.
                let ps = para.start;
                // **The line's own levels** (M99/T99.13, R-n-text-1):
                // `visual_runs` clones the whole paragraph's, once a line.
                scratch.reorder(info, lb - ps..le - ps);
                let (levels, runs) = (&scratch.levels, &scratch.runs);
                for r in runs {
                    let r = r.start + lb..r.end + lb;
                    let rtl = levels[r.start - lb].is_rtl();
                    // The line's units are in rising byte order (logical
                    // order), so the run's units are the slice between two
                    // bisections: linear in the line, where a `filter` and
                    // an `rposition` over every unit per run were
                    // quadratic in its direction changes (M98/T98.25,
                    // R-m-widgets-text-2, `docs/results-costs-m98c.md`).
                    let a = units.partition_point(|u| {
                        visit();
                        (u.byte as usize) < r.start
                    });
                    let b = a + units[a..].partition_point(|u| {
                        visit();
                        (u.byte as usize) < r.end
                    });
                    let inside = &units[a..b];
                    let from = pen;
                    if rtl {
                        inside.iter().rev().for_each(|u| place(u, true, &mut pen, out));
                    } else {
                        inside.iter().for_each(|u| place(u, false, &mut pen, out));
                    }
                    // The run's logically last unit, and what follows it.
                    if inside.is_empty() {
                        continue;
                    }
                    let k = start + b - 1;
                    let next = if k + 1 < end {
                        let b = self.units[k + 1].byte as usize;
                        (levels[b - lb].is_rtl() != rtl).then_some(b as u32)
                    } else if end == self.units.len() && rtl != para.rtl {
                        Some(para.end as u32)
                    } else {
                        None
                    };
                    if let Some(byte) = next {
                        // An LTR run ends at its right edge, an RTL one at
                        // its left: where the pen left it, or began it.
                        closing.push(Cluster { byte, x: if rtl { from } else { pen }, line, rtl });
                    }
                }
            }
            None => units.iter().for_each(|u| place(u, false, &mut pen, out)),
        }
        // A soft-wrapped line's whitespace hangs past its edge.
        let hanging: f32 =
            if at.soft { units.iter().rev().take_while(|u| u.space).map(|u| u.advance).sum() } else { 0.0 };
        out.lines.push(ShapedLine { start: lb as u32, end: le as u32, width: pen - hanging, rtl: para.rtl });
    }
}

/// One line's reordering, over that line alone — M99/T99.13
/// (`docs/plan-review-fixes-a78486f0.md`, R-n-text-1).
///
/// `unicode_bidi`'s `visual_runs` clones the levels of the whole paragraph
/// on every call (its L1 is private), so a wrapped paragraph with one
/// right-to-left character copied the paragraph once a line: lines times
/// bytes. This applies UAX #9's L1 (from the public `original_classes`)
/// and L2 to a copy of the line's levels the shaper keeps, so a shape
/// copies each level once. `tests/` hold it equal to `visual_runs`.
#[derive(Default)]
struct LineScratch {
    /// The line's levels after L1, indexed from the line's first byte.
    levels: Vec<Level>,
    /// The line's level runs in visual order, line-relative byte ranges.
    runs: Vec<core::ops::Range<usize>>,
}

impl LineScratch {
    /// Reorder `line` (paragraph-relative bytes, not empty) of `info`.
    fn reorder(&mut self, info: &ParagraphBidiInfo<'_>, line: core::ops::Range<usize>) {
        copied(line.len());
        self.levels.clear();
        self.levels.extend_from_slice(&info.levels[line.clone()]);
        Self::l1(&info.original_classes[line.clone()], &mut self.levels, &info.text[line], info.paragraph_level);
        Self::l2(&self.levels, &mut self.runs);
    }

    /// UAX #9 L1, as `unicode_bidi` 0.3.18 applies it (`reorder_levels`):
    /// segment and paragraph separators, and the whitespace and isolate
    /// controls before them or at the line's end, go to the paragraph
    /// level; the removed embedding controls and BN take the level before.
    fn l1(classes: &[BidiClass], levels: &mut [Level], text: &str, para_level: Level) {
        use BidiClass::*;
        let mut reset_from: Option<usize> = Some(0);
        let mut reset_to: Option<usize> = None;
        let mut prev_level = para_level;
        for (i, c) in text.char_indices() {
            match classes[i] {
                B | S => {
                    reset_to = Some(i + c.len_utf8());
                    reset_from.get_or_insert(i);
                }
                WS | FSI | LRI | RLI | PDI => {
                    reset_from.get_or_insert(i);
                }
                RLE | LRE | RLO | LRO | PDF | BN => {
                    reset_from.get_or_insert(i);
                    levels[i..i + c.len_utf8()].fill(prev_level);
                }
                _ => reset_from = None,
            }
            if let (Some(from), Some(to)) = (reset_from, reset_to) {
                levels[from..to].fill(para_level);
                (reset_from, reset_to) = (None, None);
            }
            prev_level = levels[i];
        }
        if let Some(from) = reset_from {
            levels[from..].fill(para_level);
        }
    }

    /// UAX #9 L2 over a line's levels: its level runs, then every
    /// sequence at or above each odd level reversed, highest first.
    fn l2(levels: &[Level], runs: &mut Vec<core::ops::Range<usize>>) {
        runs.clear();
        let Some(&first) = levels.first() else { return };
        let (mut start, mut run_level, mut min, mut max) = (0, first, first, first);
        for (i, &l) in levels.iter().enumerate().skip(1) {
            if l != run_level {
                runs.push(start..i);
                (start, run_level) = (i, l);
                min = min.min(l);
                max = max.max(l);
            }
        }
        runs.push(start..levels.len());
        let Ok(lowest_odd) = min.new_lowest_ge_rtl() else { return };
        while max >= lowest_odd {
            let mut a = 0;
            while a < runs.len() {
                if levels[runs[a].start] < max {
                    a += 1;
                    continue;
                }
                let mut b = a + 1;
                while b < runs.len() && levels[runs[b].start] >= max {
                    b += 1;
                }
                runs[a..b].reverse();
                a = b;
            }
            if max.lower(1).is_err() {
                break;
            }
        }
    }
}

/// A [`FaceSource`] of one face: every character from face 0, as
/// itself. What [`ComplexText`] shapes with.
#[derive(Clone, Copy)]
struct OneFace(&'static [u8]);

impl FaceSource for OneFace {
    fn face_for(&self, ch: char, _weight: f32) -> (u8, char) {
        (0, ch)
    }

    fn bytes(&self, face: u8) -> Option<(&'static [u8], u32)> {
        (face == 0).then_some((self.0, 0))
    }
}

/// A text stack that shapes complex scripts — **for measurement**.
///
/// Since M81/T81.2 a [`Shaper`] over a single-face [`FaceSource`], so it
/// wraps to `max_w` at UAX #14 opportunities (it ignored `max_w`
/// before) and reports clusters **in source order with leading-edge
/// x**, which `GlyphSink`'s contract had always said and this type
/// broke by reporting them in visual order. A right-to-left cluster's
/// `x` is its right edge, and its `rtl` is set; a direction change is
/// two insertion points with one byte (M81/T81.5,
/// [`ShapedRun::clusters`]).
///
/// **Its painter is a `Complex` stack** (M81/T81.3): measured with this
/// and painted with a `Basic` `Canvas::with_font`, a run is laid out in
/// the shaper's box and drawn with fontdue's own advances and order —
/// Arabic unjoined, left to right (`docs/plan-text-correctness.md` §2.1
/// B). A `FontStack` in `Shaping::Complex` measures and paints with the
/// same [`Shaper`] instead, which is what a window uses when its program
/// says `Program::shaping(Shaping::Complex)` (M81/T81.4).
pub struct ComplexText {
    source: OneFace,
    /// For the face's vertical metrics.
    face: rustybuzz::Face<'static>,
    shaper: Shaper,
    run: ShapedRun,
}

impl ComplexText {
    /// Build from font bytes that live as long as the program.
    ///
    /// `&'static [u8]`, deliberately: a face borrows its tables, and a
    /// font loaded into a `Vec` and dropped would leave the shaper
    /// pointing at freed memory. An application that loads a font at
    /// runtime leaks it once, which is what every text stack does with
    /// system faces anyway. `px_per_em` is unused: every call carries
    /// its own size.
    pub fn new(font: &'static [u8], px_per_em: f32) -> Option<Self> {
        let _ = px_per_em;
        Some(ComplexText {
            source: OneFace(font),
            face: rustybuzz::Face::from_slice(font, 0)?,
            shaper: Shaper::new(),
            run: ShapedRun::new(),
        })
    }

    /// The glyphs `text` shapes into, **in visual order**, as `(glyph id,
    /// x)` at `px`, unwrapped — what a painter that consumes this shaper
    /// draws. `x` includes the glyph's own offset.
    ///
    /// What `fulgurite-shell/tests/paint_shaped.rs` compares a
    /// `Complex` stack's painted glyphs with, since M81/T81.3 equal.
    pub fn shaped_glyphs(&self, text: &str, px: f32) -> Vec<(u16, f32)> {
        let mut run = ShapedRun::new();
        Shaper::new().shape(&self.source, text, px, 400.0, f32::INFINITY, &mut run);
        run.glyphs.iter().map(|g| (g.key.index, g.x)).collect()
    }
}

impl TextMeasure for ComplexText {
    fn measure(&mut self, text: &str, size: f32, max_w: f32) -> Size {
        self.shape(text, size, 400.0, max_w, &mut fulgurite::NoSink)
    }

    fn shape(
        &mut self,
        text: &str,
        size: f32,
        weight: f32,
        max_w: f32,
        sink: &mut dyn GlyphSink,
    ) -> Size {
        self.shaper.shape(&self.source, text, size, weight, max_w, &mut self.run);
        for c in &self.run.clusters {
            if sink.is_full() {
                break;
            }
            sink.cluster(*c);
        }
        let lines = self.run.line_count().max(1) as f32;
        Size { w: fulgurite::num::ceil(self.run.width()), h: self.line_height(size) * lines }
    }

    /// The shaper's glyphs as outlines — M82/T82.7: each glyph's
    /// ttf-parser outline (through rustybuzz's face, which derefs to one)
    /// at the shaper's own pen and offset, on its line's baseline
    /// (`line_height` per line, the ascender below the line's top), in the
    /// run's frame [`TextMeasure::outline`] states. Unwrapped, as
    /// `measure` with no width would lay the run out, and in visual order.
    fn outline(&mut self, text: &str, size: f32, weight: f32, sink: &mut dyn fulgurite::cx::PathSink) -> bool {
        let upem = self.face.units_per_em() as f32;
        if upem <= 0.0 {
            return false;
        }
        self.shaper.shape(&self.source, text, size, weight, f32::INFINITY, &mut self.run);
        let s = size / upem;
        let ascent = self.face.ascender() as f32 * s;
        let line = self.line_height(size);
        for g in &self.run.glyphs {
            sink.glyph(g.key.index);
            let mut pen = OutlinePen { sink: &mut *sink, x: g.x, y: g.line as f32 * line + ascent + g.y, s };
            self.face.outline_glyph(rustybuzz::ttf_parser::GlyphId(g.key.index), &mut pen);
        }
        true
    }

    fn line_height(&mut self, size: f32) -> f32 {
        let upem = self.face.units_per_em() as f32;
        if upem <= 0.0 {
            return size * 1.2;
        }
        let m = self.face.ascender() as f32 - self.face.descender() as f32
            + self.face.line_gap() as f32;
        m * size / upem
    }
}

/// A ttf-parser outline builder writing [`PathEl`](fulgurite::display::PathEl)s
/// to a sink: font units scaled by `s`, y flipped, moved to `(x, y)`, the
/// glyph's pen and baseline — [`ComplexText`]'s `outline` (M82/T82.7).
struct OutlinePen<'s> {
    sink: &'s mut dyn fulgurite::cx::PathSink,
    x: f32,
    y: f32,
    s: f32,
}

impl OutlinePen<'_> {
    fn p(&self, x: f32, y: f32) -> fulgurite::Point {
        fulgurite::Point { x: self.x + x * self.s, y: self.y - y * self.s }
    }
}

impl rustybuzz::ttf_parser::OutlineBuilder for OutlinePen<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        let p = self.p(x, y);
        self.sink.el(fulgurite::display::PathEl::Move(p));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.p(x, y);
        self.sink.el(fulgurite::display::PathEl::Line(p));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, p) = (self.p(x1, y1), self.p(x, y));
        self.sink.el(fulgurite::display::PathEl::Quad(a, p));
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b, p) = (self.p(x1, y1), self.p(x2, y2), self.p(x, y));
        self.sink.el(fulgurite::display::PathEl::Cubic(a, b, p));
    }
    fn close(&mut self) {
        self.sink.el(fulgurite::display::PathEl::Close);
    }
}

/// One unit visited by [`Shaper::place_line`]'s bidi arm: counted per
/// thread under `cfg(test)` for `place_line_cost`, a no-op in every other
/// build (M98/T98.25).
#[inline(always)]
fn visit() {
    #[cfg(test)]
    place_line_cost::VISITS.with(|n| n.set(n.get() + 1));
}

/// Count `n` level entries copied for one line's reorder, on this thread
/// under `cfg(test)` for `place_line_cost`'s model (M99/T99.13), a no-op
/// in every other build.
#[inline(always)]
fn copied(n: usize) {
    #[cfg(test)]
    place_line_cost::COPIED.with(|c| c.set(c.get() + n as u64));
    #[cfg(not(test))]
    let _ = n;
}

/// The pinned test face (M43/T43.11), for `place_line_cost`; at the root
/// because a `#[path]` inside an inline module resolves from a directory
/// that does not exist.
#[cfg(test)]
#[path = "../../fulgurite-shell/tests/fonts/pinned.rs"]
mod pinned;

/// **`place_line` is linear in a line's units** — M98/T98.25,
/// R-m-widgets-text-2 (`docs/results-costs-m98c.md`).
///
/// A unit test, not an integration test, because the visit counter is a
/// `cfg(test)` item of the library, which an integration test cannot see;
/// per thread, so a sibling test cannot move it (R-k-close-12).
#[cfg(test)]
mod place_line_cost {
    use super::{pinned, FaceSource, ShapedRun, Shaper};

    std::thread_local! {
        pub(super) static VISITS: core::cell::Cell<u64> = const { core::cell::Cell::new(0) };
        pub(super) static COPIED: core::cell::Cell<u64> = const { core::cell::Cell::new(0) };
    }

    struct One(&'static [u8]);

    impl FaceSource for One {
        fn face_for(&self, ch: char, _weight: f32) -> (u8, char) {
            (0, ch)
        }
        fn bytes(&self, face: u8) -> Option<(&'static [u8], u32)> {
            (face == 0).then_some((self.0, 0))
        }
    }

    /// `abc שלום ` repeated to at least `bytes`: a direction change every
    /// five characters, so a line's visual runs grow with its length.
    fn mixed(bytes: usize) -> String {
        let unit = "abc \u{5e9}\u{5dc}\u{5d5}\u{5dd} ";
        unit.repeat(bytes.div_ceil(unit.len()))
    }

    /// Units visited shaping `text` at 16 px into `max_w`.
    fn visits(sh: &mut Shaper, src: &One, text: &str, max_w: f32) -> (u64, usize) {
        let mut out = ShapedRun::new();
        VISITS.with(|n| n.set(0));
        sh.shape(src, text, 16.0, 400.0, max_w, &mut out);
        (VISITS.with(|n| n.get()), out.line_count())
    }

    /// The finding's sizes, unwrapped (a single-line field's run): visits
    /// per byte within 2x of each other, printed beside the bound. The
    /// base visited every unit of the line twice per visual run, about 4x
    /// per doubling.
    #[test]
    fn an_unwrapped_mixed_line_visits_each_unit_a_bounded_number_of_times() {
        let src = One(pinned::bytes());
        let mut sh = Shaper::new();
        let mut per_byte = Vec::new();
        for kb in [3_250usize, 6_500, 13_000, 26_000] {
            let text = mixed(kb);
            let (v, lines) = visits(&mut sh, &src, &text, f32::INFINITY);
            assert_eq!(lines, 1, "setup: the {kb} B run wrapped into {lines} lines");
            assert!(v > 0, "setup: the bidi arm visited nothing on {kb} B");
            let r = v as f64 / text.len() as f64;
            println!("place_line: {} B unwrapped, {v} unit visits, {r:.2} per byte", text.len());
            per_byte.push(r);
        }
        let (lo, hi) = per_byte.iter().fold((f64::MAX, 0.0f64), |(lo, hi), &r| (lo.min(r), hi.max(r)));
        println!("place_line: visits per byte {lo:.2}..{hi:.2}, ratio {:.2} (bound 2.00)", hi / lo);
        assert!(hi / lo <= 2.0, "place_line is not linear: visits per byte {lo:.2}..{hi:.2}, ratio {:.2} over 2", hi / lo);
    }

    /// **A line reorders only its own levels** — M99/T99.13, R-n-text-1.
    /// One paragraph, a Latin line repeated with one Hebrew letter at its
    /// head, wrapped at 300 px into many lines (at least 100 at 16 KB,
    /// printed): the level entries copied for reordering, a model (each
    /// reorder adds the length it copies; unicode-bidi's `visual_runs`
    /// clones the whole paragraph's levels, which the commit verified by
    /// counting the allocation around one call), at most 2x the text's
    /// bytes. The base copied the paragraph once a line.
    #[test]
    fn a_wrapped_bidi_paragraph_copies_its_levels_a_bounded_number_of_times() {
        let src = One(pinned::bytes());
        let mut sh = Shaper::new();
        let line = "The quick brown fox jumps over the lazy dog. ";
        let mut worst = 0.0f64;
        for kb in [16usize, 32, 64, 128, 256] {
            let mut text = String::from("\u{5d0} ");
            text.push_str(&line.repeat((kb * 1024).div_ceil(line.len())));
            let mut out = ShapedRun::new();
            COPIED.with(|c| c.set(0));
            sh.shape(&src, &text, 16.0, 400.0, 300.0, &mut out);
            let n = COPIED.with(|c| c.get());
            let lines = out.line_count();
            if kb == 16 {
                assert!(lines >= 100, "setup: 16 KB wrapped into only {lines} lines");
            }
            assert!(n > 0, "setup: the bidi arm reordered nothing on {kb} KB");
            let r = n as f64 / text.len() as f64;
            println!("place_line: {} B in {lines} lines, {n} level entries copied, {r:.2} per byte (bound 2.00)", text.len());
            worst = worst.max(r);
        }
        assert!(worst <= 2.0, "a line copies more than its own levels: {worst:.2} entries a byte, over 2");
    }
}

/// M99/T99.10: a closing bracket takes its opener's script, not the run
/// it closes; anything Common takes the run's; nesting closes innermost
/// first, and a closer with no opener takes the run's.
#[cfg(test)]
mod script_of {
    use super::Shaper;
    use unicode_script::Script as Us;

    #[test]
    fn a_closing_bracket_takes_its_openers_script() {
        let mut sh = Shaper::new();
        let mut cur = None;
        let mut got = Vec::new();
        for g in ["\u{915}", " ", "(", "a", "[", "\u{3b1}", "]", "b", ")", " ", "]", "\u{916}"] {
            let s = sh.script_of(g, cur);
            got.push(s);
            cur = s.or(cur);
        }
        let (d, l, gr) = (Some(Us::Devanagari), Some(Us::Latin), Some(Us::Greek));
        println!("script-runs: brackets {got:?}");
        assert_eq!(got, vec![d, d, d, l, l, gr, l, l, d, d, d, d]);
    }
}

/// M99/T99.13: a line's own L1 and L2 equal `unicode_bidi`'s
/// `visual_runs` over the whole paragraph, on generated strings of every
/// bidi class, each paragraph level, and every line at character
/// boundaries of the shorter ones.
#[cfg(test)]
mod line_scratch {
    use super::LineScratch;
    use unicode_bidi::{Level, ParagraphBidiInfo};

    /// One character of each class (B only last: it ends a paragraph).
    const CLASSES: [char; 22] = [
        'a', '\u{5d0}', '\u{627}', '1', '+', '$', '\u{660}', ',', '\u{301}', '\u{ad}', '\t', ' ', '!', '\u{202a}',
        '\u{202d}', '\u{202b}', '\u{202e}', '\u{202c}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}',
    ];

    #[test]
    fn a_lines_own_reorder_equals_visual_runs() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((seed >> 33) as usize) % n
        };
        let mut sc = LineScratch::default();
        let (mut lines, mut wrong, mut reversed) = (0u64, Vec::new(), 0u64);
        let mut text = String::new();
        for _ in 0..4000 {
            text.clear();
            for _ in 0..1 + next(16) {
                text.push(CLASSES[next(CLASSES.len())]);
            }
            if next(4) == 0 {
                text.push('\u{2029}');
            }
            let bounds: Vec<usize> = text.char_indices().map(|(i, _)| i).chain([text.len()]).collect();
            for level in [None, Some(Level::ltr()), Some(Level::rtl())] {
                let info = ParagraphBidiInfo::new(&text, level);
                for (i, &a) in bounds.iter().enumerate() {
                    for &b in &bounds[i + 1..] {
                        lines += 1;
                        let (theirs, truns) = info.visual_runs(a..b);
                        sc.reorder(&info, a..b);
                        let mine: Vec<_> = sc.runs.iter().map(|r| r.start + a..r.end + a).collect();
                        reversed += u64::from(truns.windows(2).any(|w| w[0].start > w[1].start));
                        if theirs[a..b] != sc.levels[..] || truns != mine {
                            wrong.push(format!("{text:?} {level:?} {a}..{b}: runs {mine:?}, visual_runs {truns:?}"));
                        }
                    }
                }
            }
        }
        println!("line-scratch: {lines} lines, {reversed} with runs reordered (floor 10000), {} wrong (bound 0)", wrong.len());
        assert!(reversed >= 10_000, "setup: only {reversed} lines reordered anything");
        assert!(wrong.is_empty(), "{} lines differ, first {:?}", wrong.len(), &wrong[..wrong.len().min(8)]);
    }
}
