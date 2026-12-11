//! Layout context — plan T5.2.
//!
//! Some measurements need a service a widget cannot own: real text needs
//! a font system and a shaper. Threading that as a *type parameter*
//! would be viral through every signature and would spend §8's
//! single-type-axis budget, so it arrives as a concrete context struct
//! with `dyn` inside — the shape recorded in the renderer/executor
//! answer (`docs/plan-agent-parity.md`, appendix).

// `alloc`, not the std prelude: this crate is `no_std` when the
// `std` feature is off (M13/T13.1), and absent entirely without the
// `alloc` feature (T13.4).
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

use crate::desc::Size;

/// One cluster boundary in a shaped run: a place an insertion point may
/// sit, and where that place is on screen.
///
/// A cluster, not a glyph: the unit a caret may sit between and a hit
/// test may land on. For Latin they coincide; for a ligature or a
/// combining sequence one glyph carries several source bytes and only
/// the boundaries are addressable.
///
/// **The contract, from M81/T81.2** (`docs/plan-shaped-paint.md`):
/// clusters arrive in **source order** (rising [`Cluster::byte`]), and
/// [`Cluster::x`] is the cluster's **leading** edge — the edge reading
/// starts from, which is the left edge in a left-to-right run and the
/// right edge in a right-to-left one, as [`Cluster::rtl`] says. So in a
/// right-to-left run x *falls* as the byte rises. `ComplexText` used to
/// report visual order with left edges, which broke "in source order";
/// every measurer here now keeps it. A measurer that shapes no
/// right-to-left text (`BakedFace`, `FontMetrics`) reports `rtl: false`
/// throughout, and for it nothing changed.
///
/// **A direction change is two insertion points** (M81/T81.5): where a
/// run ends and the next character, or the text's end, runs the other
/// way, the offset between them is reported twice with one byte — first
/// the ending run's *trailing* edge (its `rtl` and line), then the next
/// cluster's leading edge. No leading edge is that boundary, so without
/// it a caret, a click or a selection's tint could not reach it. A reader
/// wanting one place per offset takes the **last** cluster with that
/// byte; a run that never changes direction reports no pair.
///
/// 12 bytes on the inline tier, where `rtl` takes a byte of what was
/// padding after `line`; 16 where there is an allocator, whose `line` is
/// a `u32` (M92/T92.70; `docs/results-embedded.md`, M81/T81.2, prints the
/// size).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cluster {
    /// Byte offset into the source string. Always on a `char` boundary.
    pub byte: u32,
    /// X from the run's origin, in px — the cluster's leading edge: its
    /// left edge when `rtl` is clear, its right edge when it is set.
    pub x: f32,
    /// Which line the cluster landed on, 0-based. Multiply by
    /// [`TextMeasure::line_height`] for its y. A [`LineIx`]: wide where
    /// there is an allocator, a `u16` that saturates on the inline tier.
    pub line: LineIx,
    /// Whether the cluster sits in a right-to-left run, so `x` is its
    /// right edge and its trailing edge lies to the left. The trailing
    /// insertion point (`byte` = the text's length) carries the
    /// paragraph's direction.
    pub rtl: bool,
}

/// A [`Cluster`]'s line index — M92/T92.70 (R-g-text-6, R-g-mem-10).
///
/// A `u32` where the core has an allocator: a cluster store there is
/// heap-backed, and a text area holding a log of more than 65,535 short
/// lines numbered line 65,536 as 0 when this was a `u16` filled with
/// `as`. On the inline tier it stays a `u16`, and every producer
/// **saturates** it: an inline store holds a few hundred clusters at
/// most and refuses the rest (`GlyphSink::is_full`), so no stored
/// cluster is past the saturation, and the clusters it refused are what
/// the store counts. T92.36's rule, applied: the width follows the
/// storage, and nothing wraps silently.
#[cfg(feature = "alloc")]
pub type LineIx = u32;
/// A [`Cluster`]'s line index: a `u16` on the inline tier, which every
/// producer saturates (see the `alloc` tier's definition).
#[cfg(not(feature = "alloc"))]
pub type LineIx = u16;

/// A [`LineIx`] widened to a `u32` whichever tier it is from: a no-op
/// where there is an allocator, which is why the lint is allowed here,
/// once.
#[allow(clippy::useless_conversion)]
#[inline]
pub fn line_u32(l: LineIx) -> u32 {
    u32::from(l)
}

/// A line index from a wider count, saturating: what every producer that
/// counts lines in a `usize` or a `u32` writes a [`Cluster`] with.
#[inline]
pub fn line_ix(n: usize) -> LineIx {
    LineIx::try_from(n).unwrap_or(LineIx::MAX)
}

/// Receives cluster boundaries from [`TextMeasure::shape`].
///
/// A trait rather than a `&mut Vec<Cluster>` because the buffer belongs
/// to the text storage, and which buffer that is depends on the storage
/// (`docs/text-and-scrolling-decisions.md` B9: `String` pairs with a
/// `Vec`, an inline buffer with an array). `shape` itself never
/// allocates; a sink with a fixed capacity simply stops recording, and
/// says so through [`GlyphSink::is_full`] so a caller can tell a
/// truncated run from a short one.
pub trait GlyphSink {
    /// Record one cluster boundary. Called in source order, with `x` the
    /// leading edge ([`Cluster`]'s contract), whatever the run's
    /// direction — and twice for one byte at a direction change, the
    /// first time with the ending run's trailing edge.
    fn cluster(&mut self, c: Cluster);

    /// Whether further clusters would be dropped. `shape` checks this
    /// and stops early; the default never fills.
    fn is_full(&self) -> bool {
        false
    }
}

/// The obvious growable sink. `String` storage pairs with this one
/// (B9); a fixed-capacity storage supplies its own and overrides
/// `is_full`.
#[cfg(feature = "alloc")]
impl GlyphSink for Vec<Cluster> {
    fn cluster(&mut self, c: Cluster) {
        self.push(c);
    }
}

/// Discards every cluster — what [`TextMeasure::shape`] is given when
/// the caller wants only the size.
pub struct NoSink;

impl GlyphSink for NoSink {
    fn cluster(&mut self, _: Cluster) {}
}

/// Where [`TextMeasure::outline`] writes a run's glyph outlines —
/// M82/T82.7 (`docs/plan-paint-vocabulary.md`, "Vector text is outlines
/// from the measurer").
///
/// The outline arrives as [`PathEl`](crate::display::PathEl)s, the
/// vocabulary [`Painter::path`](crate::display::Painter::path) draws, so a
/// sink that collects them into a `Vec` holds a path ready to paint. A
/// sink, not a returned buffer, for the reason [`GlyphSink`] is one: the
/// measurer allocates nothing for the caller.
///
/// **Coordinates are the run's**, as [`TextMeasure::outline`] states them:
/// logical px, the run's top-left at the origin, y down.
pub trait PathSink {
    /// One element of the outline, in order. Each glyph's contours are
    /// whole subpaths — each starts with a `Move` and ends with a `Close`.
    fn el(&mut self, e: crate::display::PathEl);

    /// Called before glyph `index`'s elements (its id in the face that
    /// draws it), for a sink that wants to tell one glyph from the next —
    /// a test that holds each glyph's outline to its pen. A glyph with no
    /// outline (a space) is announced and adds no element. The default
    /// ignores it.
    ///
    /// **A sink that wraps another must forward this**, the provided-method
    /// hazard `AGENT.md` records for `Painter`.
    fn glyph(&mut self, index: u16) {
        let _ = index;
    }
}

/// The obvious growable sink: the elements, in order, ready for
/// [`Painter::path`](crate::display::Painter::path).
#[cfg(feature = "alloc")]
impl PathSink for Vec<crate::display::PathEl> {
    fn el(&mut self, e: crate::display::PathEl) {
        self.push(e);
    }
}

/// Counts the lines a shaped run landed on — M80/T80.2
/// (`docs/plan-text-fit.md`, "Measurement needs no `TextMeasure` change").
///
/// A widget with a line height set shapes into this and takes
/// `lines × pitch` ([`pitched_height`]), because every measurer that
/// shapes already reports each cluster's [`Cluster::line`]. A measurer
/// that reports no clusters (`BlockMetrics`, the test stand-ins) leaves
/// it at 0, and the caller keeps that measurer's own height — the
/// existing contract of [`TextMeasure::shape`]. Allocates nothing: one
/// running maximum.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LineCount {
    lines: u32,
}

impl LineCount {
    pub const fn new() -> Self {
        LineCount { lines: 0 }
    }

    /// The highest line any cluster landed on, plus one; 0 when no
    /// cluster was reported.
    pub const fn lines(&self) -> u32 {
        self.lines
    }
}

impl GlyphSink for LineCount {
    fn cluster(&mut self, c: Cluster) {
        let n = line_u32(c.line) + 1;
        if n > self.lines {
            self.lines = n;
        }
    }
}

/// The distance between lines at `line_height` sixteenths of `px` —
/// [`crate::Style::line_height`]'s pitch. 0 for `line_height` 0, which
/// means "the measurer's own spacing", not a pitch.
#[inline]
pub fn pitch(line_height: u8, px: f32) -> f32 {
    line_height as f32 / 16.0 * px
}

/// The height of `lines` lines at a pitch — M80/T80.2: `lines × pitch +
/// max(0, nls − pitch)`, where `nls` is the face's own new-line size.
///
/// At or above the face's spacing that is exactly `lines × pitch`, CSS's
/// and iced's figure. Below it the box grows by the deficit, because the
/// renderer shifts every line down by half of it so line 0's ascenders
/// and the last line's descenders stay inside the run's rect
/// (`FontStack::place_run_into` in `fulgurite-shell`, which this must
/// agree with: nothing clips a run, and `Recording` damages its rect).
#[inline]
pub fn pitched_height(lines: u32, line_height: u8, px: f32, nls: f32) -> f32 {
    let p = pitch(line_height, px);
    lines as f32 * p + (nls - p).max(0.0)
}

/// `text` measured as a node with [`crate::Style::line_height`] set lays
/// it out — M80/T80.2: shaped into a [`LineCount`], and `lines × pitch`
/// tall ([`pitched_height`]) where the measurer reported clusters.
///
/// `nls` is the measurer's [`TextMeasure::line_height`] at the display
/// scale, rounded up in physical pixels as fontdue rounds its new-line
/// size, so this box and the renderer's agree at every scale. A measurer
/// that reports no clusters keeps its own height. `line_height` 0 is the
/// plain [`TextMeasure::measure_weighted`], byte for byte.
pub fn measure_spaced(
    text: &mut dyn TextMeasure,
    scale: f32,
    s: &str,
    px: f32,
    weight: f32,
    line_height: u8,
    max_w: f32,
) -> Size {
    if line_height == 0 {
        return text.measure_weighted(s, px, weight, max_w);
    }
    // line-break: `LineCount::lines` counts the lines `shape` placed, which break at the predicate.
    let mut count = LineCount::new();
    let run = text.shape(s, px, weight, max_w, &mut count);
    if count.lines() == 0 {
        return run;
    }
    let k = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let nls = crate::num::ceil(text.line_height(px) * k) / k;
    Size { w: run.w, h: pitched_height(count.lines(), line_height, px, nls) }
}

/// Measures a run of text. Implemented by whatever shaping stack the
/// host composes in — `fulgurite-shell`'s `FontMetrics` (fontdue)
/// is the one that ships; the default below keeps the framework
/// runnable with none. Lumen's parley stack was measured and declined
/// (`docs/text-render-adoption-decision.md`).
pub trait TextMeasure {
    /// Size of `text` at `size` px, wrapped to at most `max_w`.
    fn measure(&mut self, text: &str, size: f32, max_w: f32) -> Size;

    /// `measure`, with a weight. The default ignores it, which is right
    /// for a stand-in with one face; a real stack overrides.
    fn measure_weighted(&mut self, text: &str, size: f32, weight: f32, max_w: f32) -> Size {
        let _ = weight;
        self.measure(text, size, max_w)
    }

    /// Measure *and* report every cluster boundary to `sink`, returning
    /// the size `measure_weighted` would.
    ///
    /// This is the method a caret, a selection rectangle and a
    /// click-to-offset hit test are built from, and the one M8's shaped
    /// cache will store the result of (`docs/text-and-scrolling-
    /// decisions.md` B2) — it exists so a text field shapes once per
    /// edit rather than once per frame per query. Reporting into a sink
    /// rather than returning a buffer is what keeps it allocation-free
    /// (T7.2b).
    ///
    /// **Once per edit is once per edit of the whole text.** A `TextArea`
    /// reshapes its whole value on every keystroke, which is linear —
    /// about 5 ms at 100 KB with `FontMetrics` since M45/T45.10 removed two
    /// quadratics from it (`docs/results-text.md` T45.10) — and is what a
    /// paragraph cache would bound, if a document size ever needs one.
    /// Under a measurer whose [`lines_differ`](Self::lines_differ) says
    /// yes, the lines laid out by another rule are shaped again, alone
    /// (M91/T91.28, `docs/results-text.md`).
    ///
    /// The default measures and reports nothing, so a stand-in stays
    /// usable: a caller that gets no clusters falls back to the run's
    /// size, which is what `BlockMetrics` deserves.
    fn shape(
        &mut self,
        text: &str,
        size: f32,
        weight: f32,
        max_w: f32,
        sink: &mut dyn GlyphSink,
    ) -> Size {
        let _ = sink;
        self.measure_weighted(text, size, weight, max_w)
    }

    /// [`shape`](Self::shape), into layout buffers the **caller** keeps —
    /// M100/T100.28, T98.30's option C (`docs/results-costs-m98c.md`).
    ///
    /// A measurer keeps no layout past a size of its own choosing (the
    /// shell's `ShapeScratch::KEEP_GLYPHS`), since one it kept would stay
    /// for as long as the measurer lives, whatever document it belonged
    /// to (R-g-close-67). A caller that shapes one large text again and
    /// again — a focused `TextArea`, once a keystroke — lends its own
    /// buffers here instead: the measurer fills and reuses them, and they
    /// go when the caller drops them ([`LentLayout::release`]). So the
    /// buffers live as long as the text that needs them, and the measurer
    /// still keeps nothing large.
    ///
    /// **The default is `shape`, and `lent` is left empty**: a measurer
    /// with no large buffers has nothing to lend. **A wrapper must forward
    /// this**, like [`generation`](Self::generation): the provided body is
    /// right for a leaf and wrong for a wrapper, which would shape through
    /// the wrapped measurer's own scratch and bring the churn back.
    #[cfg(feature = "alloc")]
    fn shape_lent(
        &mut self,
        text: &str,
        size: f32,
        weight: f32,
        max_w: f32,
        sink: &mut dyn GlyphSink,
        lent: &mut LentLayout,
    ) -> Size {
        let _ = lent;
        self.shape(text, size, weight, max_w, sink)
    }

    /// Distance between baselines at `size` px. A caret's height and a
    /// wrapped run's line spacing both come from here.
    fn line_height(&mut self, size: f32) -> f32 {
        size * 1.2
    }

    /// Whether `text`, laid out whole, may place one of its lines other
    /// than that line laid out alone would — M91/T91.28, R-shell-text-2
    /// (`docs/plan-review-fixes-26ff183.md` D5).
    ///
    /// A measurer that decides how to lay a string out **per string**
    /// answers yes for a string whose decision a substring of it might
    /// not share: `fulgurite-shell`'s `FontMetrics` under
    /// `Shaping::Complex` shapes a document with one Hebrew word through
    /// the shaper, and a Latin-only line of it through fontdue, so the
    /// document's carets and the line's glyphs came from two layouts (a
    /// caret 25 px left of the glyph it stood before). A widget that
    /// paints a measured text **line by line**, as `TextArea` does, asks
    /// this, and on a yes measures each painted line as paint lays it out.
    ///
    /// **The default answers `false`**: one rule for every string, which
    /// is what every stand-in has. **A wrapper must forward this**, like
    /// [`generation`](Self::generation): the provided `false` is right for
    /// a leaf and wrong for a wrapper, which would bring the two layouts
    /// back. None of the measurers in this workspace wraps another.
    fn lines_differ(&mut self, text: &str) -> bool {
        let _ = text;
        false
    }

    /// Which measurer is answering, and in which state — M45/T45.2.
    ///
    /// Part of every [`MeasureKey`](crate::text::MeasureKey): two answers
    /// with different generations are two different measurers' answers
    /// and must not be served for each other. A measurer that changes
    /// what it measures — a font stack that loaded a face — returns a new
    /// value; one that never changes, and every stand-in, answers the
    /// default 0.
    ///
    /// **Why the measurer reports it and the host does not**: a host is
    /// handed a `&mut dyn TextMeasure` every frame and cannot tell a new
    /// measurer from the old one except by address, and a lazily loaded
    /// fallback face changes measurement with no change of measurer at
    /// all (`docs/plan-text-correctness.md` §2.3).
    ///
    /// **A wrapper must forward this.** The provided 0 is right for a
    /// leaf and wrong for a wrapper, which would report every wrapped
    /// stack as the stand-in — the provided-method hazard `AGENT.md`
    /// records for `Painter`. None of the measurers in this workspace
    /// wraps another today.
    fn generation(&self) -> u32 {
        0
    }

    /// Write `text`'s glyph outlines at `size` px and `weight` to `sink`,
    /// laid out as [`measure_weighted`](Self::measure_weighted) lays it out
    /// on one line, and answer whether it did — M82/T82.7
    /// (`docs/plan-paint-vocabulary.md`, "Vector text is outlines from the
    /// measurer").
    ///
    /// The outline is in the run's frame: logical px, the run's top-left
    /// at the origin, y down — the frame a painter places the run's
    /// glyphs in, so an outline painted at the run's rect lands where the
    /// glyphs would. Each glyph sits at the pen the measurer advances by,
    /// so the outline's advances are the measured width's. This is what a
    /// rotated run is drawn from, since a glyph bitmap cannot take a
    /// rotation.
    ///
    /// **The default answers `false` and writes nothing**: a measurer with
    /// no outlines — a baked bitmap face, a block stand-in — says so, and
    /// the caller draws the string as ordinary text instead. A real
    /// measurer overrides it: `fulgurite-shell`'s `FontMetrics` under
    /// its `vector-text` feature, and `fulgurite-text`'s `ComplexText`.
    ///
    /// **A wrapper must forward this**, like [`generation`](Self::generation):
    /// the provided `false` is right for a leaf and wrong for a wrapper,
    /// which would report every wrapped stack as having no outlines. None
    /// of the measurers in this workspace wraps another.
    fn outline(&mut self, text: &str, size: f32, weight: f32, sink: &mut dyn PathSink) -> bool {
        let _ = (text, size, weight, sink);
        false
    }
}

/// Layout buffers a caller lends its measurer — M100/T100.28
/// ([`TextMeasure::shape_lent`]).
///
/// Opaque to the caller: the measurer decides what it holds (the shell's
/// `FontMetrics` keeps its run's layout, placements and shaped run here),
/// and a measurer handed buffers of another measurer's type replaces them.
/// Empty until a measurer fills it; [`release`](Self::release) gives the
/// buffers back to the allocator.
#[cfg(feature = "alloc")]
#[derive(Default)]
pub struct LentLayout(Option<alloc::boxed::Box<dyn core::any::Any + Send>>);

#[cfg(feature = "alloc")]
impl LentLayout {
    /// Empty.
    pub const fn new() -> Self {
        LentLayout(None)
    }

    /// Whether a measurer has filled it.
    pub fn is_held(&self) -> bool {
        self.0.is_some()
    }

    /// Drop what it holds.
    pub fn release(&mut self) {
        self.0 = None;
    }

    /// The buffers, as the measurer's own type `T`: the ones it held, or
    /// `make()`'s when it held none or another type's.
    pub fn slot<T: core::any::Any + Send>(&mut self, make: impl FnOnce() -> T) -> &mut T {
        if !self.0.as_ref().is_some_and(|b| b.is::<T>()) {
            self.0 = Some(alloc::boxed::Box::new(make()));
        }
        match self.0.as_mut().and_then(|b| b.downcast_mut::<T>()) {
            Some(t) => t,
            None => unreachable!("filled with a `T` above"),
        }
    }
}

#[cfg(feature = "alloc")]
impl core::fmt::Debug for LentLayout {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("LentLayout").field("held", &self.is_held()).finish()
    }
}

/// The stand-in used until a shaping stack is composed in: a fixed
/// advance per byte, a line per hard break. Deliberately crude, and the
/// only thing that has to change for real text to work.
///
/// **A line ends at every character [`crate::text::ends_line`] names**
/// (M98/T98.6, R-m-widgets-text-1), `"\r\n"` once, as every other
/// measurer has it: until then the stand-in laid any text on one line, so
/// a box measured with it disagreed with the same box under a face. The
/// break's own bytes take no width.
#[derive(Default, Debug)]
pub struct BlockMetrics;

impl TextMeasure for BlockMetrics {
    fn measure(&mut self, text: &str, size: f32, max_w: f32) -> Size {
        let advance = size * 0.5;
        let (mut w, mut lines, mut run) = (0.0f32, 0.0f32, 0usize);
        let mut chars = text.chars().peekable();
        // line-break: the predicate decides the break; `'\r'` only pairs a CRLF into one.
        loop {
            let c = chars.next();
            let ends = c.is_some_and(|c| crate::text::ends_line(c) && !(c == '\r' && chars.peek() == Some(&'\n')));
            if c.is_some() && !ends {
                // The `'\r'` of a `"\r\n"` takes no width either.
                run += if c == Some('\r') { 0 } else { c.map_or(0, char::len_utf8) };
                continue;
            }
            // One line, or this line's wrap by character count — enough
            // to make wrapping *happen*, so the layout model is
            // exercised; a real shaper breaks on grapheme and word
            // boundaries.
            let natural = advance * run as f32;
            if max_w <= 0.0 || natural <= max_w {
                w = w.max(natural);
                lines += 1.0;
            } else {
                let per_line = crate::num::floor(max_w / advance).max(1.0);
                w = max_w;
                lines += crate::num::ceil(run as f32 / per_line);
            }
            run = 0;
            if c.is_none() {
                return Size { w, h: size * lines };
            }
        }
    }
}

/// **The measurer a layout pass asks, with its answers held finite** —
/// M92/T92.96 (R-g-robust-10).
///
/// A measurer is the one input to layout no cascade checks: a style
/// length is repaired where a `Patch` applies it (`style::Patch::repairs`,
/// `W1012`), and a measurer's `Size` went straight into `NodeState`. One
/// NaN answer made every rect above it NaN, so in a release build the
/// window was blank and unclickable with no signal (a debug build stopped
/// at [`crate::pass::debug_assert_finite`], blaming a style length). So
/// [`LayoutCx::text`] is this wrapper, in every build: a width, a height
/// or a line height that is NaN, infinite or negative is answered as 0,
/// and counted ([`Finite::repairs`]), which the frame driver adds to a
/// counter the host reports (`Host::layout_repairs`).
///
/// **It forwards every method of [`TextMeasure`]**, the provided ones
/// included: a wrapper that inherited `generation`, `lines_differ` or
/// `outline` would report the wrapped stack as the stand-in (the
/// provided-method hazard `AGENT.md` records). Glyph positions a
/// [`GlyphSink`] is handed are not checked; the size the run answers is.
pub struct Finite<'a> {
    inner: &'a mut dyn TextMeasure,
    repairs: u32,
}

impl<'a> Finite<'a> {
    /// Wrap `inner`, with no repairs counted yet.
    pub fn new(inner: &'a mut dyn TextMeasure) -> Self {
        Finite { inner, repairs: 0 }
    }

    /// How many answers this pass repaired: one per measurement whose
    /// width, height or line height was not finite and non-negative.
    pub fn repairs(&self) -> u32 {
        self.repairs
    }

    /// Whether `v` is a length: `v >= 0.0` is false for a NaN, and
    /// `is_finite` refuses an infinity.
    #[inline]
    fn ok(v: f32) -> bool {
        v.is_finite() && v >= 0.0
    }

    #[inline]
    fn length(&mut self, v: f32) -> f32 {
        if Self::ok(v) {
            return v;
        }
        self.repairs = self.repairs.saturating_add(1);
        0.0
    }

    #[inline]
    fn size(&mut self, s: Size) -> Size {
        if Self::ok(s.w) && Self::ok(s.h) {
            return s;
        }
        self.repairs = self.repairs.saturating_add(1);
        Size { w: if Self::ok(s.w) { s.w } else { 0.0 }, h: if Self::ok(s.h) { s.h } else { 0.0 } }
    }
}

// The methods are inherent as well as the trait's, so a widget writes
// `cx.text.measure(..)` with no import; the trait impl below forwards to
// them, and `&mut cx.text` is a `&mut dyn TextMeasure` where one is asked.
// The four that check are out of line: inlined at each of layout's call
// sites they cost the interactive firmware 788 B, over K4's 550 B; out of
// line the whole of T92.96 costs it 470 B (`just firmware-delta`).
#[allow(missing_docs)]
impl Finite<'_> {
    #[inline(never)]
    pub fn measure(&mut self, text: &str, size: f32, max_w: f32) -> Size {
        let s = self.inner.measure(text, size, max_w);
        self.size(s)
    }
    #[inline(never)]
    pub fn measure_weighted(&mut self, text: &str, size: f32, weight: f32, max_w: f32) -> Size {
        let s = self.inner.measure_weighted(text, size, weight, max_w);
        self.size(s)
    }
    #[inline(never)]
    pub fn shape(&mut self, text: &str, size: f32, weight: f32, max_w: f32, sink: &mut dyn GlyphSink) -> Size {
        let s = self.inner.shape(text, size, weight, max_w, sink);
        self.size(s)
    }
    #[cfg(feature = "alloc")]
    #[inline(never)]
    pub fn shape_lent(
        &mut self,
        text: &str,
        size: f32,
        weight: f32,
        max_w: f32,
        sink: &mut dyn GlyphSink,
        lent: &mut LentLayout,
    ) -> Size {
        let s = self.inner.shape_lent(text, size, weight, max_w, sink, lent);
        self.size(s)
    }
    #[inline(never)]
    pub fn line_height(&mut self, size: f32) -> f32 {
        let h = self.inner.line_height(size);
        self.length(h)
    }
    #[inline]
    pub fn lines_differ(&mut self, text: &str) -> bool {
        self.inner.lines_differ(text)
    }
    #[inline]
    pub fn generation(&self) -> u32 {
        self.inner.generation()
    }
    #[inline]
    pub fn outline(&mut self, text: &str, size: f32, weight: f32, sink: &mut dyn PathSink) -> bool {
        self.inner.outline(text, size, weight, sink)
    }
}

impl TextMeasure for Finite<'_> {
    fn measure(&mut self, text: &str, size: f32, max_w: f32) -> Size {
        Finite::measure(self, text, size, max_w)
    }
    fn measure_weighted(&mut self, text: &str, size: f32, weight: f32, max_w: f32) -> Size {
        Finite::measure_weighted(self, text, size, weight, max_w)
    }
    fn shape(&mut self, text: &str, size: f32, weight: f32, max_w: f32, sink: &mut dyn GlyphSink) -> Size {
        Finite::shape(self, text, size, weight, max_w, sink)
    }
    #[cfg(feature = "alloc")]
    fn shape_lent(
        &mut self,
        text: &str,
        size: f32,
        weight: f32,
        max_w: f32,
        sink: &mut dyn GlyphSink,
        lent: &mut LentLayout,
    ) -> Size {
        Finite::shape_lent(self, text, size, weight, max_w, sink, lent)
    }
    fn line_height(&mut self, size: f32) -> f32 {
        Finite::line_height(self, size)
    }
    fn lines_differ(&mut self, text: &str) -> bool {
        Finite::lines_differ(self, text)
    }
    fn generation(&self) -> u32 {
        Finite::generation(self)
    }
    fn outline(&mut self, text: &str, size: f32, weight: f32, sink: &mut dyn PathSink) -> bool {
        Finite::outline(self, text, size, weight, sink)
    }
}

/// Services layout may need. Passed by `&mut` through every `layout`
/// call; concrete, so no type parameter goes viral.
pub struct LayoutCx<'a> {
    /// The measurer, behind [`Finite`]: every size it answers is finite
    /// and non-negative, and a repaired one is counted.
    pub text: Finite<'a>,
    /// What `Fill` resolves against on an axis whose maximum is not a
    /// real bound.
    ///
    /// A scroll region measures its content against an **unbounded**
    /// main axis — that is the only way `Shrink` content can exceed the
    /// viewport, because `resolve_self` clamps every node to the limits
    /// it was given. But `Fill` cannot mean "infinity": `used += ∞` then
    /// `free = (∞ − ∞).max(0.0)` is **NaN**, and NaN sizes reach
    /// `NodeState`, make every `contains` false, hash by bit pattern
    /// into the journal and slip past the audit's `EPS` comparisons.
    ///
    /// So the scroller publishes its viewport here for the duration of
    /// its content's layout, and `Fill` inside means *the viewport* —
    /// never the content. That is A5 of
    /// `docs/text-and-scrolling-decisions.md`, and it is the reason no
    /// infinity ever reaches a size.
    ///
    /// `None` outside a scroller, where the constraint's own maximum is
    /// the answer.
    fill_span: Option<Size>,
    /// The display scale the measurer is answering at — M26/T26.17
    /// Phase D #12.
    ///
    /// Part of every [`MeasureKey`](crate::text::MeasureKey), because a
    /// hinted face's advances are not linear in size and the measurer
    /// therefore returns a different logical width at a different scale
    /// for the same text, size and limits. `1.0` unless a host says
    /// otherwise, which is correct for every headless caller: the bug
    /// needs a scale that *changes*, and only a windowed host has one.
    scale: f32,
    /// `text.generation()`, read once when the context is built. M45's
    /// memo key reads it for every text node, and through
    /// `&mut dyn TextMeasure` that was a virtual call in the hot layout
    /// loop (`docs/results-text.md`, "The memo key's generation"). A
    /// measurer's generation changes only through `&mut self` on the
    /// concrete type, which the borrow here excludes for the whole pass;
    /// code that replaces `text` must build a new context.
    generation: u32,
    /// Which subtrees changed this frame — `docs/plan-invalidation.md`
    /// T16.7.
    ///
    /// A container may skip a child whose range this reports clean. It
    /// rides in the context for the same reason `text` does: threading
    /// it as a type parameter would be viral through every `layout`
    /// signature and would spend §8's single-type-axis budget, and
    /// adding a parameter to `Node::layout` would change every widget
    /// in the workspace to say something most of them do not care
    /// about.
    ///
    /// [`crate::invalidate::Changed::ALL`] unless a caller says otherwise, so
    /// [`LayoutCx::new`] behaves exactly as it did before T16.7 and
    /// every existing caller is unaffected.
    pub changed: crate::invalidate::Changed<'a>,
    /// The host's palette — M25/T25.3 — for a widget that wants a colour
    /// no stylesheet rule sets. A rule that names a role does not need it:
    /// the cascade already resolved that role into the node's `Style`
    /// (M25/T25.11).
    ///
    /// Here for the reason `changed` is: a parameter on `Node::layout`
    /// would change every widget to say something most do not use. The
    /// host sets it with [`LayoutCx::with_palette`];
    /// [`crate::style::Palette::LIGHT`] otherwise, which is the colours the
    /// widgets' defaults already are, so every existing caller is
    /// unaffected.
    pub palette: &'a crate::style::Palette,
    /// The window, in logical px — M57/A18 (`docs/plan-widget-fixes.md`).
    ///
    /// What an out-of-flow popup must stay inside. `layout` is handed only
    /// its parent's limits, which for a dropdown in a form is the form, not
    /// the screen; so a tooltip near the right edge ran off it and a long
    /// option list ran off the bottom (`docs/widget-audit.md`, Tooltip,
    /// FilePicker). Infinite unless the caller knows the window: the host
    /// and [`crate::pass::layout_with`] set it from the root's limits.
    pub viewport: crate::desc::Size,
    /// **Where the window's usable part starts**, in logical px — M92/T92.53
    /// (R-g-mob-5): the top-left inset a status bar or a cutout leaves, so
    /// a popup is kept inside `viewport_at .. viewport_at + viewport` and
    /// not under the bar. The origin on a desktop.
    pub viewport_at: crate::desc::Point,
    /// **The application's state, lent for the pass** — M92/T92.90
    /// (`docs/events-decision.md`, "A row bind is lent the state").
    ///
    /// What a [`Repeat`](crate::repeat::Repeat)'s row bind reads its
    /// data from. Erased, for the reason `text` is a `dyn`: a type
    /// parameter here would be viral through every `layout` signature.
    /// The frame driver sets it from [`App::layout_parts`](crate::event::App::layout_parts);
    /// a hand-built context sets it with [`LayoutCx::with_state`]. `&()`
    /// otherwise, which is the state of a repeater whose bind reads none.
    state: &'a dyn core::any::Any,
    /// **How much larger an interactive row or cell is drawn** — M92/T92.56
    /// (R-g-widgets-7): `1.0` on a desktop, [`TOUCH_DENSITY`] where a finger
    /// is the pointer. A widget whose rows are fixed metrics (a tree, an
    /// option list, a menu, a picker's cells, a grid's header) multiplies
    /// them by it at layout and keeps the result for its hit test, which
    /// runs where there is no context. Set by the host
    /// ([`LayoutCx::with_density`]; `Host::set_density`). **Only with
    /// `alloc`**: no firmware tree has such a widget, so a leaf build keeps
    /// no field and [`LayoutCx::density`] answers `1.0`.
    #[cfg(feature = "alloc")]
    density: f32,
}

/// The density a touch screen asks for: a 26 px tree row is 45.5 px, over
/// the 44 px a finger needs (WCAG 2.5.5; Apple's 44 pt, Material's 48 dp
/// are the same order) — M92/T92.56.
pub const TOUCH_DENSITY: f32 = 1.75;

impl<'a> LayoutCx<'a> {
    pub fn new(text: &'a mut dyn TextMeasure) -> Self {
        let generation = text.generation();
        LayoutCx {
            text: Finite::new(text),
            generation,
            fill_span: None,
            scale: 1.0,
            changed: crate::invalidate::Changed::ALL,
            palette: &crate::style::Palette::LIGHT,
            viewport: crate::desc::Size { w: f32::INFINITY, h: f32::INFINITY },
            viewport_at: crate::desc::Point { x: 0.0, y: 0.0 },
            state: &(),
            #[cfg(feature = "alloc")]
            density: 1.0,
        }
    }

    /// The same context, lending `state` to every row bind under it
    /// (M92/T92.90). `state` is what [`LayoutCx::state`] answers with for
    /// its own type, so a `Repeat<Row, S>` laid out under this context is
    /// bound from it.
    pub fn with_state(mut self, state: &'a dyn core::any::Any) -> Self {
        self.state = state;
        self
    }

    /// The state this pass was lent, if it is an `S`.
    ///
    /// `()` is always lent: a repeater whose bind reads no state is
    /// `Repeat<Row, ()>`, and it binds under every context, whatever
    /// else that context carries. One `TypeId` comparison, or two: paid
    /// once per repeater laid out, never per row.
    pub fn state<S: 'static>(&self) -> Option<&'a S> {
        match self.state.downcast_ref::<S>() {
            Some(s) => Some(s),
            None => (&() as &dyn core::any::Any).downcast_ref::<S>(),
        }
    }

    /// The same context, knowing the window's usable part is `viewport`
    /// with its top-left corner `at` (M57/A18; the corner since
    /// M92/T92.53, where an inset moves it off the origin).
    pub fn with_viewport(mut self, at: crate::desc::Point, viewport: crate::desc::Size) -> Self {
        self.viewport_at = at;
        self.viewport = viewport;
        self
    }

    /// The same context, measuring for a display with this scale factor
    /// (M26/T26.17 Phase D #12).
    ///
    /// A shell calls this with its own scale; nothing else needs to.
    pub fn with_scale(mut self, scale: f32) -> Self {
        self.scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        self
    }

    /// The same context, drawing interactive rows `density` times their
    /// desktop size (M92/T92.56). A non-finite or non-positive value is
    /// `1.0`. A no-op below `alloc`, where [`LayoutCx::density`] is `1.0`.
    #[cfg_attr(not(feature = "alloc"), allow(unused_mut))]
    pub fn with_density(mut self, density: f32) -> Self {
        #[cfg(feature = "alloc")]
        {
            self.density = if density.is_finite() && density > 0.0 { density } else { 1.0 };
        }
        #[cfg(not(feature = "alloc"))]
        let _ = density;
        self
    }

    /// The row density in force: `1.0` unless a host set one.
    pub fn density(&self) -> f32 {
        #[cfg(feature = "alloc")]
        {
            self.density
        }
        #[cfg(not(feature = "alloc"))]
        {
            1.0
        }
    }

    /// The display scale in force — [`MeasureKey::new`](crate::text::MeasureKey::new)
    /// reads it.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// The measurer's generation, as read when this context was built.
    pub fn generation(&self) -> u32 {
        self.generation
    }

    /// The same context, resolving looks against `palette` (M25/T25.3).
    pub fn with_palette(mut self, palette: &'a crate::style::Palette) -> Self {
        self.palette = palette;
        self
    }

    /// A context that knows which subtrees changed, so containers may
    /// skip the ones that did not (T16.7).
    ///
    /// The whole-tree walk is what [`LayoutCx::new`] gives and what the
    /// oracle uses; this is the bounded one.
    pub fn with_changed(
        text: &'a mut dyn TextMeasure,
        changed: crate::invalidate::Changed<'a>,
    ) -> Self {
        let generation = text.generation();
        LayoutCx {
            text: Finite::new(text),
            generation,
            fill_span: None,
            scale: 1.0,
            changed,
            palette: &crate::style::Palette::LIGHT,
            viewport: crate::desc::Size { w: f32::INFINITY, h: f32::INFINITY },
            viewport_at: crate::desc::Point { x: 0.0, y: 0.0 },
            state: &(),
            #[cfg(feature = "alloc")]
            density: 1.0,
        }
    }

    /// Run `f` with `span` as the `Fill` reference, restoring whatever
    /// was there before.
    ///
    /// Restoring matters: scrollers nest, and an inner one must not
    /// leave its viewport in place for the outer one's remaining
    /// children.
    pub fn with_fill_span<R>(&mut self, span: Size, f: impl FnOnce(&mut Self) -> R) -> R {
        let saved = self.fill_span.replace(span);
        let out = f(self);
        self.fill_span = saved;
        out
    }

    /// The extent `Fill` resolves against along one axis: the
    /// constraint's own maximum when that is a real bound, else the
    /// enclosing scroller's viewport, else zero.
    ///
    /// Zero rather than infinity for the last case: a `Fill` with
    /// nothing to fill against occupies nothing, which is visible and
    /// inert. An infinity would propagate into `NodeState`.
    #[inline]
    pub fn fill_extent(&self, bound: f32, vertical: bool) -> f32 {
        if bound.is_finite() {
            return bound;
        }
        match self.fill_span {
            Some(s) if vertical => s.h,
            Some(s) => s.w,
            None => 0.0,
        }
    }
}
