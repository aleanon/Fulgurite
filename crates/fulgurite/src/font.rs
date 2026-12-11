//! A bitmap face that measures, places and lends its coverage without an
//! allocator — `docs/plan-embedded.md` T13.7, and M92/T92.42 for the
//! placer ([`BakedFace::place`]) and the packed forms.
//!
//! `FontMetrics` is `fontdue`: it needs `alloc`, it is a `std` crate,
//! and it lives in `fulgurite-shell`, which M13 keeps `std`. So until
//! this module the M13 device had **no measurer at all**, and T13.3's
//! fixture was laying out a `Label` whose glyphs nothing could draw.
//!
//! A [`BakedFace`] is advances and coverage bitmaps in `const` data,
//! indexed by a sorted glyph table. That is what every embedded GUI
//! does, and it is the honest answer for a device whose font lives in
//! flash. `fixtures/bake-font` generates one from a TTF; the data
//! belongs in the *application*, not here — the machinery is generic,
//! the face is the app's, and a GUI framework should not ship a font.
//!
//! **What it gives up, plainly.** One size per baked face: other sizes
//! are advanced by a linear scale and drawn by scaling the baked bitmap
//! to the nearest source pixel ([`BakedFace::sample_scaled`]), which is
//! the right size and not what a rasteriser would produce there. A device
//! that wants a second size to look right bakes a second face. No
//! hinting. No complex-script shaping — already
//! recorded as deferred in `docs/text-render-adoption-decision.md`; the
//! first two are M13's and are recorded there too.

use crate::cx::{Cluster, GlyphSink, TextMeasure};
use crate::desc::Size;
use crate::text::{GlyphKey, Placement};

/// One baked glyph: its advance, and where its coverage lives in the
/// face's blob.
///
/// `off` indexes [`BakedFace::cov`] rather than each glyph owning a
/// slice, because that is how the data lands in flash — one contiguous
/// blob and a table of offsets, not 95 separate relocations.
///
/// **16 B, with no padding** (M92/T92.42, R-g-emb-10): the bearings are
/// `i8` beside the two `u8` sizes. They were `i32`, which made the record
/// 24 B, eight of them padding and sign extension a glyph table pays per
/// glyph in flash (`docs/results-embedded.md`, "The baked face draws").
/// A bearing is a few pixels; the baker refuses a glyph whose bearing does
/// not fit. The advance stays an `f32`: it is compared bit for bit with
/// the rasteriser's by T13.7's gate, and a fixed-point one would move
/// every measured width of a face whose advances are not on its grid.
#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    pub ch: char,
    /// Pen advance in px at the face's baked size.
    pub advance: f32,
    /// Byte offset of this glyph's coverage in the face blob:
    /// [`BakedFace::row_bytes`] bytes a row, `h` rows.
    pub off: u32,
    /// Coverage bitmap dimensions.
    pub w: u8,
    pub h: u8,
    /// Left bearing, and the top edge relative to the baseline
    /// (positive up). A painter places the bitmap at
    /// `(pen + left, baseline - top)`.
    pub left: i8,
    pub top: i8,
}

const _: () = assert!(core::mem::size_of::<Glyph>() == 16, "a baked glyph record is no longer 16 B");

/// A pre-rasterised face: glyph metrics and coverage in `const` data.
///
/// Everything is a `&'static` slice, so a face costs no RAM at all — it
/// is addressed in flash where the linker put it.
#[derive(Clone, Copy, Debug)]
pub struct BakedFace {
    /// The size this face was rasterised at. Measuring at another size
    /// scales advances linearly; see the module note.
    pub px: f32,
    pub line_height: f32,
    /// Baseline offset from the top of a line, in px at `px`.
    pub ascent: f32,
    /// Sorted by `ch`, so lookup is a binary search.
    pub glyphs: &'static [Glyph],
    /// Every glyph's coverage, concatenated.
    pub cov: &'static [u8],
    /// Bits of coverage a pixel: 8, 4, 2 or 1 (M92/T92.42). A row starts
    /// on a byte, most significant bits first. 8 is the rasteriser's own
    /// bytes; below it the blob is that much smaller and each sample is
    /// widened back to 8 bits when read ([`BakedFace::sample`]), so 4 is
    /// sixteen levels of grey and 1 is none. A value that is none of the
    /// four reads as 8.
    pub bpp: u8,
}

impl BakedFace {
    /// The glyph for `ch`, or `None` if this face was not baked with it.
    ///
    /// `Option`, not a substituted box: a face is a fixed set, and a
    /// caller that silently draws a placeholder cannot tell "this font
    /// lacks the character" from "this character is a box".
    pub fn glyph(&self, ch: char) -> Option<&Glyph> {
        let i = self.glyphs.binary_search_by(|g| g.ch.cmp(&ch)).ok()?;
        self.glyphs.get(i)
    }

    /// A glyph's coverage as the blob holds it: `h` rows of
    /// [`row_bytes`](Self::row_bytes), or an empty slice for a glyph with
    /// no ink (a space). At 8 bits a pixel that is `w * h` bytes, one a
    /// pixel; below it the rows are packed, and [`sample`](Self::sample)
    /// reads one.
    pub fn coverage(&self, g: &Glyph) -> &[u8] {
        let start = g.off as usize;
        let end = start + self.row_bytes(g) * g.h as usize;
        self.cov.get(start..end).unwrap_or(&[])
    }

    /// Bytes in one row of `g`'s coverage: `w` pixels at
    /// [`bpp`](Self::bpp) bits, rounded up to a byte.
    pub fn row_bytes(&self, g: &Glyph) -> usize {
        match self.bpp {
            4 => (g.w as usize).div_ceil(2),
            2 => (g.w as usize).div_ceil(4),
            1 => (g.w as usize).div_ceil(8),
            _ => g.w as usize,
        }
    }

    /// The coverage of `g` at pixel (`x`, `y`) of its bitmap, as 8 bits,
    /// whatever the face stores. 0 outside the bitmap.
    ///
    /// A packed sample is widened by repeating its bits (a 4-bit `v` is
    /// `v * 17`), so full coverage is 255 at every depth.
    #[inline]
    pub fn sample(&self, g: &Glyph, x: u32, y: u32) -> u8 {
        if x >= g.w as u32 || y >= g.h as u32 {
            return 0;
        }
        let row = g.off as usize + y as usize * self.row_bytes(g);
        let (x, at) = (x as usize, |i: usize| self.cov.get(row + i).copied().unwrap_or(0));
        match self.bpp {
            4 => ((at(x / 2) >> (4 - 4 * (x % 2))) & 0x0F) * 17,
            2 => ((at(x / 4) >> (6 - 2 * (x % 4))) & 0x03) * 85,
            1 => ((at(x / 8) >> (7 - x % 8)) & 0x01) * 255,
            _ => at(x),
        }
    }

    /// [`sample`](Self::sample) of a glyph drawn `dw × dh` pixels large:
    /// pixel (`x`, `y`) of the drawn box reads the source pixel under it,
    /// nearest, with no filtering. At the glyph's own size that is
    /// `sample(g, x, y)` exactly, so a run at the baked size is the baked
    /// bitmap 1:1.
    ///
    /// **The one rule for a size the face was not baked at**, shared by
    /// every painter of a baked face so that two of them cannot scale a
    /// glyph differently.
    #[inline]
    pub fn sample_scaled(&self, g: &Glyph, dw: u32, dh: u32, x: u32, y: u32) -> u8 {
        if dw == 0 || dh == 0 {
            return 0;
        }
        self.sample(g, x * g.w as u32 / dw, y * g.h as u32 / dh)
    }

    /// The drawn size of `g` in a run at `size`: its baked size scaled,
    /// each side rounded to a whole pixel and never to nothing. `(w, h)`
    /// itself at the baked size.
    pub fn drawn(&self, g: &Glyph, size: f32) -> (u32, u32) {
        let k = self.k(size);
        if k == 1.0 || g.w == 0 || g.h == 0 {
            return (g.w as u32, g.h as u32);
        }
        let side = |n: u8| (crate::text::round_half_away(n as f32 * k) as u32).max(1);
        (side(g.w), side(g.h))
    }

    /// **Place a run: `f` once per glyph that has ink, in order** —
    /// M92/T92.42 (R-g-emb-10, R-g-text-11; `docs/seams-decision.md` §5).
    /// The run's box is returned, the same one [`TextMeasure`] measures.
    ///
    /// **It breaks lines by calling [`shape`](TextMeasure::shape)**, the
    /// measurer's own method, and places one glyph per cluster that
    /// reports. So measure and paint cannot break a line differently: one
    /// function breaks it.
    ///
    /// Nothing is kept: a placement is handed to `f` and forgotten, so
    /// there is no buffer to size and no allocator, and a painter blends
    /// each glyph as it arrives ([`sample_scaled`](Self::sample_scaled)
    /// with the placement's `w` and `h`, [`glyphs`](Self::glyphs) at
    /// `key.index`). `x` and `y` are offsets from the run's top left;
    /// [`pen_of`](crate::text::pen_of) rounds the column as for any
    /// painter. `line_height` is the pitch in sixteenths of `px`, 0 for
    /// the face's own spacing, as `Cmd::Text` carries it.
    ///
    /// The key's size is the run's, not the face's: at another size the
    /// placement's `w` and `h` are the scaled box
    /// ([`drawn`](Self::drawn)), and coverage for that key is the scaled
    /// bitmap.
    ///
    /// **`align` moves each line** by [`crate::text::LineAligner`]'s rule
    /// (M63/T63.3) where the build honours it
    /// ([`crate::ops::HONOURS_TEXT_ALIGN`], the core's `rich-style`), and
    /// is ignored without it, as the firmwares build. Nothing is kept, so a
    /// line's ink is found by shaping the run once more before the line is
    /// handed out: an aligned run of *n* lines is shaped 2*n* + 1 times,
    /// which is what having no buffer costs, and only where a rule asked.
    #[allow(clippy::too_many_arguments)]
    pub fn place(
        &self,
        text: &str,
        px: f32,
        weight: f32,
        line_height: u8,
        align: crate::style::TextAlign,
        max_w: f32,
        f: &mut dyn FnMut(&Placement),
    ) -> Size {
        let mut face = *self;
        let nls = face.line_height(px);
        let (step, lead) = if line_height == 0 {
            (nls, 0.0)
        } else {
            // Each line at half-leading inside its pitch; under the face's
            // own spacing the lines are not shifted (`Cmd::Text`'s rule,
            // M80/T80.1, and `cx::pitched_height`'s box).
            let pitch = crate::cx::pitch(line_height, px);
            (pitch, if pitch > nls { (pitch - nls) / 2.0 } else { 0.0 })
        };
        let aligned = crate::ops::HONOURS_TEXT_ALIGN && crate::text::LineAligner::new(align, max_w).is_some();
        let mut none = |_: &Placement| {};
        let g = Geom { face: self, text, px, k: self.k(px), step, lead };
        let mut sink = g.placer(None, 0.0, if aligned { &mut none } else { &mut *f });
        let size = face.shape(text, px, weight, max_w, &mut sink);
        let lines = sink.lines;
        if aligned {
            for line in 0..lines {
                let mut measure = g.placer(Some((line, false)), 0.0, &mut none);
                face.shape(text, px, weight, max_w, &mut measure);
                let dx = align.shift(max_w, measure.ink.0, measure.ink.1);
                let mut emit = g.placer(Some((line, true)), dx, &mut *f);
                face.shape(text, px, weight, max_w, &mut emit);
            }
        }
        let h = if line_height == 0 {
            size.h
        } else {
            crate::num::ceil(crate::cx::pitched_height(lines, line_height, px, nls))
        };
        Size { w: size.w, h }
    }

    /// Multiplier from the baked size to `size`.
    fn k(&self, size: f32) -> f32 {
        if self.px > 0.0 {
            size / self.px
        } else {
            1.0
        }
    }

    /// Advance of `ch` at `size`, or 0 for a glyph this face lacks.
    pub fn advance(&self, ch: char, size: f32) -> f32 {
        self.glyph(ch).map_or(0.0, |g| g.advance * self.k(size))
    }
}

/// [`BakedFace::place`]'s sink: each cluster the shaper reports becomes
/// the placement of the glyph that starts there.
struct Placer<'a> {
    face: &'a BakedFace,
    text: &'a str,
    px: f32,
    k: f32,
    step: f32,
    lead: f32,
    lines: u32,
    /// One line only, for an aligned run (M63/T63.3): `(line, false)`
    /// gathers its ink into `ink` and hands nothing out, `(line, true)`
    /// hands its glyphs out moved by `dx`.
    only: Option<(u32, bool)>,
    ink: (f32, f32),
    dx: f32,
    f: &'a mut dyn FnMut(&Placement),
}

/// No ink yet: the left edge past the right, as `text::align_line` reads it.
const INK_NONE: (f32, f32) = (f32::INFINITY, f32::NEG_INFINITY);

/// What every pass of [`BakedFace::place`] over one run shares.
#[derive(Clone, Copy)]
struct Geom<'a> {
    face: &'a BakedFace,
    text: &'a str,
    px: f32,
    k: f32,
    step: f32,
    lead: f32,
}

impl<'a> Geom<'a> {
    fn placer<'f>(self, only: Option<(u32, bool)>, dx: f32, f: &'f mut dyn FnMut(&Placement)) -> Placer<'f>
    where
        'a: 'f,
    {
        Placer { face: self.face, text: self.text, px: self.px, k: self.k, step: self.step, lead: self.lead, lines: 1, only, ink: INK_NONE, dx, f }
    }
}

impl GlyphSink for Placer<'_> {
    fn cluster(&mut self, c: Cluster) {
        self.lines = self.lines.max(crate::cx::line_u32(c.line) + 1);
        // The aligned passes (M63/T63.3), folded away where the build does
        // not align: a firmware's placer is the one it had before.
        if crate::ops::HONOURS_TEXT_ALIGN {
            if let Some((line, _)) = self.only {
                if crate::cx::line_u32(c.line) != line {
                    return;
                }
            }
        }
        // The end-of-text cluster has no character; a glyph the face
        // lacks, or one with no ink, has nothing to place.
        let Some(ch) = self.text.get(c.byte as usize..).and_then(|s| s.chars().next()) else { return };
        let Ok(i) = self.face.glyphs.binary_search_by(|g| g.ch.cmp(&ch)) else { return };
        let g = &self.face.glyphs[i];
        if g.w == 0 || g.h == 0 {
            return;
        }
        let (w, h) = self.face.drawn(g, self.px);
        let mut x = c.x + g.left as f32 * self.k;
        if crate::ops::HONOURS_TEXT_ALIGN {
            if let Some((_, false)) = self.only {
                // Gathering this line's ink for its shift (M63/T63.3).
                self.ink = (self.ink.0.min(x), self.ink.1.max(x + w as f32));
                return;
            }
            x += self.dx;
        }
        (self.f)(&Placement {
            key: GlyphKey { px_bits: self.px.to_bits(), index: i as u16, face: 0, phase: 0 },
            x,
            y: crate::text::round_half_away(
                c.line as f32 * self.step + self.lead + (self.face.ascent - g.top as f32) * self.k,
            ),
            w,
            h,
        });
    }
}

impl TextMeasure for BakedFace {
    fn measure(&mut self, text: &str, size: f32, max_w: f32) -> Size {
        self.shape(text, size, 400.0, max_w, &mut crate::cx::NoSink)
    }

    /// One face, so weight is ignored — the same choice `BlockMetrics`
    /// makes, and for the same reason: a baked face has exactly the
    /// weights someone baked.
    fn measure_weighted(&mut self, text: &str, size: f32, weight: f32, max_w: f32) -> Size {
        let _ = weight;
        self.measure(text, size, max_w)
    }

    /// Measure and report clusters, wrapping at `max_w`.
    ///
    /// Wraps at the last space that fits, hard-breaks a word with no
    /// break in it, and starts a new line after every character
    /// [`crate::text::ends_line`] names (M91, R-l-30: until then a newline
    /// was a glyph the face lacks, so two lines measured as one and ran
    /// together) — the minimum a text box needs to be usable. **The
    /// predicate's whole set** since M98/T98.6 (R-m-widgets-text-1): until
    /// then only `'\n'` broke, so a U+2028 or a lone `'\r'` laid out on
    /// one line here and on two under the desktop's measurers. `"\r\n"` is
    /// one break, at its `'\n'`, as the desktop's measurers have it. **True
    /// since M45/T45.12** (R10-F10): until then an overflow rewound only
    /// the widest-line counter, so the word's glyphs already placed
    /// stayed on the old line and the break landed mid-word, with the
    /// moved half-word counted in the width. A wrapped line's width is
    /// its last word's end, not its trailing space
    /// (`fixtures/embedded/tests/wrap.rs`). It is
    /// not fontdue's line breaker and does not claim to match it; what
    /// T13.7's gate checks is that the *glyph coverage* agrees, which is
    /// the part a bitmap face can be wrong about silently.
    fn shape(
        &mut self,
        text: &str,
        size: f32,
        weight: f32,
        max_w: f32,
        sink: &mut dyn GlyphSink,
    ) -> Size {
        let _ = weight;
        let lh = self.line_height(size);
        if text.is_empty() {
            // One cluster: the caret position in an empty field. Same
            // contract as the desktop measurer.
            sink.cluster(Cluster { byte: 0, x: 0.0, line: 0, rtl: false });
            return Size { w: 0.0, h: lh };
        }

        let wrap = max_w > 0.0;
        // `ink` is where the current line's last non-space glyph ends: a
        // line finished by a wrap is as wide as its words, not its
        // trailing space. `widest` is updated only when a line finishes,
        // so a word that moves to the next line never widens this one.
        let (mut x, mut ink, mut line, mut widest) = (0.0f32, 0.0f32, 0 as crate::cx::LineIx, 0.0f32);
        let mut prev_space = true;

        let mut chars = text.char_indices();
        // line-break: the predicate decides the break; `'\r'` and `'\n'` only pair a CRLF into one.
        while let Some((byte, ch)) = chars.next() {
            // `"\r\n"` breaks once, at the `'\n'`: its `'\r'` is a
            // character with no advance on the line it ends.
            if crate::text::ends_line(ch) && !(ch == '\r' && chars.clone().next().is_some_and(|(_, c)| c == '\n')) {
                // A hard break (M91, R-l-30). Its own cluster ends the
                // line it breaks, and whatever follows -- the next
                // character or the end of the text -- starts the next
                // line at x 0, as the desktop measurer has it. The line
                // it ends keeps its trailing spaces, like the last one.
                if !sink.is_full() {
                    sink.cluster(Cluster { byte: byte as u32, x, line, rtl: false });
                }
                widest = widest.max(x);
                x = 0.0;
                ink = 0.0;
                line = line.saturating_add(1);
                prev_space = true;
                continue;
            }
            let adv = self.advance(ch, size);
            if wrap && ch != ' ' && x > 0.0 {
                // A word that would overflow moves whole to a new line —
                // measured in a first pass over its own bytes, since
                // there is no allocator to buffer its clusters in
                // (M45/T45.12). A word wider than the box still breaks
                // at a glyph: the second test, once it is on its own
                // line.
                let breaks = if prev_space {
                    // A clone of the iterator, not a slice and a `split`:
                    // those link the pattern machinery and a panicking
                    // char-boundary check into a firmware that had
                    // neither, and cost 4.5 KB of `.text` when tried.
                    let mut ww = adv;
                    for (_, c) in chars.clone() {
                        if c == ' ' || crate::text::ends_line(c) {
                            break;
                        }
                        ww += self.advance(c, size);
                    }
                    x + ww > max_w
                } else {
                    x + adv > max_w
                };
                if breaks {
                    widest = widest.max(ink);
                    x = 0.0;
                    ink = 0.0;
                    line = line.saturating_add(1);
                }
            }
            if !sink.is_full() {
                sink.cluster(Cluster { byte: byte as u32, x, line, rtl: false });
            }
            x += adv;
            if ch != ' ' {
                ink = x;
            }
            prev_space = ch == ' ';
        }
        // The last line keeps its trailing spaces, as an unwrapped run
        // always did: a caret after "abc " sits past the space.
        widest = widest.max(x);
        // The insertion point after the last character.
        if !sink.is_full() {
            sink.cluster(Cluster { byte: text.len() as u32, x, line, rtl: false });
        }
        Size { w: crate::num::ceil(widest), h: crate::num::ceil(lh * (line as f32 + 1.0)) }
    }

    fn line_height(&mut self, size: f32) -> f32 {
        self.line_height * self.k(size)
    }
}
