//! **A canvas a device can own** — M92/T92.41 (R-g-raster-12,
//! R-g-feat-10; `docs/seams-decision.md` §6).
//!
//! The shell's `Canvas` is a retained RGBA8 frame on a machine with
//! `std`, threads and a heap. A panel on a microcontroller has none of
//! those, and often no framebuffer either: 320 × 240 at 16 bits is
//! 150 KB, more than the part has. What it has is a few rows of RAM and
//! a bus to the panel's own memory.
//!
//! [`Band`] is a [`Painter`] over those rows. The firmware lends it a
//! slice of pixels, says which rows of the screen they are, and paints
//! its tree into it; then it sends the rows and lends them again for the
//! next band. Nothing here allocates, and nothing here names `std`.
//!
//! ```
//! use fulgurite::display::{Color, Painter};
//! use fulgurite_device::{Band, NoText, Rgb565};
//!
//! // Eight rows of a 320-wide panel, starting at row 16.
//! let mut rows = [Rgb565(0); 320 * 8];
//! let mut text = NoText;
//! let mut band = Band::new(&mut rows, 320, 16, &mut text);
//! band.clear(Color(255, 255, 255, 255));
//! band.rect([10.0, 0.0, 20.0, 40.0], Color(255, 0, 0, 255));
//! // Rows 16..24 of the rect are in this band; the rest are another's.
//! assert_eq!(rows[10], Rgb565(0xF800));
//! assert_eq!(rows[9], Rgb565(0xFFFF));
//! ```
//!
//! # One walk per band
//!
//! A frame is painted once for each band of the rows that changed. The
//! band answers [`Painter::clip_bounds`] with its own rows, so a
//! container that asks culls what cannot reach them. A line buffer of
//! `k` rows over damage `h` rows tall is `ceil(h / k)` walks. That is the
//! price of having no framebuffer.
//!
//! # What it draws
//!
//! | command | |
//! |---|---|
//! | rect, rounded rect, stroked rect, clip | always |
//! | text | always: a baked face's ([`Band::baked`]), or any [`TextPaint`]'s ([`Band::new`]) |
//! | shadow, line, image | a feature each, off by default |
//! | gradient, path, glass | never: counted |
//! | a custom shader | the bracket's fallback, clipped to its rect |
//!
//! **A command this build does not carry draws nothing and is counted**
//! ([`Band::uncarried`]), so a firmware can tell a frame that is missing
//! something from one that is whole. A path needs buffers to flatten
//! into; glass reads the frame beneath it, of which a band holds only its
//! own rows; and a gradient's axis needs `cos` and `sin`, which the core
//! has only with `std`.
//!
//! # The same pixels as the desktop, to a level at an antialiased edge
//!
//! The arithmetic is the core's (`fulgurite::raster`), which the shell's
//! canvas uses too: which pixels a rect covers, the clip stack, the
//! rounded box's distance, the blend. One thing differs. A square root is
//! not in `core`, so this crate takes the core's own, which is an
//! approximation, **on a host as on a device**: a host test sees a
//! device's pixels to the byte, and an antialiased edge (a corner, a
//! ring, a shadow's falloff, a line) can differ from the desktop's by one
//! level of coverage. Nothing may decide more than that on the
//! approximate root: a shadow's step one unit inside its shape did, and
//! a tie drew a whole row on one canvas and none on the other (M94d,
//! R-h-close-51). A shadow takes the root IEEE rounds
//! (`Math::sqrt_rounded`), the desktop's to the bit, so a band's shadow
//! is the desktop's bytes. `tests/parity.rs` prints the difference
//! beside its bound, on chosen scenes (0) and on 30,000 random commands
//! (one level).
//!
//! # The destination is opaque
//!
//! A band's pixels have no alpha to keep. Every command is blended over
//! what the band holds and the result is opaque, as on the shell's
//! canvas. A translucent or layered target is not something a software
//! renderer here can produce.
#![no_std]
#![forbid(unsafe_code)]

#[cfg(feature = "alloc")]
extern crate alloc;

use fulgurite::desc::Point;
use fulgurite::display::{
    Affine, Color, GradShape, ImageId, Material, Painter, PathEl, PathPaint, Rect, Stops,
};
use fulgurite::raster::{self, clipped, cover, ClipStack, Math, Soft};
use fulgurite::font::BakedFace;
use fulgurite::style::{TextAlign, TextLook};
use fulgurite::text::{pen_of, round_half_away, GlyphKey, Placement, TextPaint};
use fulgurite::Size;

/// One pixel of a panel's format.
///
/// A firmware has one format, so a [`Band`] over it is one
/// monomorphisation and the unpack and pack below are inlined into every
/// loop.
pub trait Pixel: Copy {
    /// An opaque colour in this format.
    fn from_rgb(r: u8, g: u8, b: u8) -> Self;
    /// Source-over: `src`, its alpha under `coverage`, over this pixel.
    /// The result is opaque. A product of zero leaves the pixel as it is.
    fn blend(&mut self, src: Color, coverage: u8);
}

/// RGB565, the format of most small panels: five bits of red in the top,
/// six of green, five of blue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rgb565(pub u16);

impl Rgb565 {
    /// The three channels widened to eight bits, the low bits filled from
    /// the high ones so that full scale stays full scale.
    #[inline]
    pub fn rgb(self) -> (u8, u8, u8) {
        let (r, g, b) = ((self.0 >> 11) as u8 & 31, (self.0 >> 5) as u8 & 63, self.0 as u8 & 31);
        ((r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2))
    }
}

impl Pixel for Rgb565 {
    #[inline]
    fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Rgb565(((r as u16 >> 3) << 11) | ((g as u16 >> 2) << 5) | (b as u16 >> 3))
    }
    #[inline]
    fn blend(&mut self, src: Color, coverage: u8) {
        let a = raster::alpha_cov(src.3, coverage);
        if a == 0 {
            return;
        }
        let (r, g, b) = self.rgb();
        *self = Self::from_rgb(raster::blend8(src.0, r, a), raster::blend8(src.1, g, a), raster::blend8(src.2, b, a));
    }
}

/// RGBA8 with the alpha byte always 255: the shell canvas's own layout,
/// for a host that wants a band's pixels in it and for holding the two
/// canvases against each other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rgba8(pub [u8; 4]);

impl Pixel for Rgba8 {
    #[inline]
    fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Rgba8([r, g, b, 255])
    }
    #[inline]
    fn blend(&mut self, src: Color, coverage: u8) {
        let a = raster::alpha_cov(src.3, coverage);
        if a == 0 {
            return;
        }
        let p = &mut self.0;
        *p = [raster::blend8(src.0, p[0], a), raster::blend8(src.1, p[1], a), raster::blend8(src.2, p[2], a), 255];
    }
}

/// A [`TextPaint`] that places nothing: for a band whose tree has no
/// text, or whose text another pass draws. Its runs draw no pixel and are
/// not counted as uncarried, because the band did what its painter said.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoText;

impl TextPaint for NoText {
    fn place(&mut self, _text: &str, _px: f32, _weight: f32, _line_height: u8, _look: TextLook, _max_w: f32) -> (&[Placement], Size) {
        (&[], Size { w: 0.0, h: 0.0 })
    }
    fn coverage(&self, _key: GlyphKey, _f: &mut dyn FnMut(u32, u32, &[u8])) {}
    fn generation(&self) -> u32 {
        0
    }
}

/// How many of a run's placements are copied to the stack at a time.
///
/// A painter's placements are its own until its next call, and a glyph's
/// coverage is asked of the same painter, so they are copied out first.
/// With no allocator the copy is an array of this many (24 B each) in
/// [`Band`]'s text call. A longer run is placed again for each further
/// chunk, which costs time and no memory.
pub const RUN_CHUNK: usize = 16;

/// What a band draws its text with.
enum Text<'a, T> {
    /// Any [`TextPaint`]: placed, copied out [`RUN_CHUNK`] at a time, and
    /// blended from the coverage it lends.
    Paint(&'a mut T),
    /// A baked face, drawn from flash as it is placed ([`Band::baked`]).
    Baked(BakedFace),
}

/// A band of a panel's rows, and the painter that draws into it.
///
/// `px` is `width` pixels a row; row 0 of the slice is row `y0` of the
/// screen. Coordinates everywhere are the screen's, so the same tree is
/// painted into every band unchanged.
pub struct Band<'a, P: Pixel, T: TextPaint> {
    px: &'a mut [P],
    width: u32,
    y0: u32,
    rows: u32,
    /// Slot 0 is this band, cut to the damage it was given
    /// ([`Band::within`]); a list's own scopes sit above it.
    clip: ClipStack,
    text: Text<'a, T>,
    #[cfg(feature = "image")]
    images: Option<&'a dyn fulgurite::display::ImageSource>,
    uncarried: u32,
}

impl<'a, P: Pixel> Band<'a, P, NoText> {
    /// **A band whose text is a baked face's** — M92/T92.42 (R-g-emb-10,
    /// R-g-text-11): [`Band::new`], with every run placed by
    /// [`BakedFace::place`] and blended straight from the face's
    /// coverage, which on a device is flash.
    ///
    /// This is the painter with no allocator *and no buffer*. A
    /// [`TextPaint`] lends a run's placements only until its next call,
    /// and a glyph's coverage is asked of the same painter, so a band
    /// over one copies [`RUN_CHUNK`] placements to the stack and places a
    /// longer run again for each further chunk. A baked face keeps
    /// nothing: each glyph is handed over as the shaper reaches it and
    /// drawn there, so a run of any length is placed once and costs no
    /// copy.
    ///
    /// The lines are the measurer's (`place` calls the face's own
    /// `shape`), so a label is drawn in the box it was laid out in. A run
    /// at a size the face was not baked at is the baked bitmap scaled to
    /// the nearest source pixel ([`BakedFace::sample_scaled`]): the right
    /// size, at a bitmap's quality.
    ///
    /// ```
    /// use fulgurite::display::{Color, Painter};
    /// use fulgurite::font::{BakedFace, Glyph};
    /// use fulgurite_device::{Band, Rgb565};
    ///
    /// // A face of one glyph: a 2 x 2 block, in the application's flash.
    /// static FACE: BakedFace = BakedFace {
    ///     px: 8.0,
    ///     line_height: 8.0,
    ///     ascent: 6.0,
    ///     glyphs: &[Glyph { ch: 'x', advance: 3.0, off: 0, w: 2, h: 2, left: 0, top: 2 }],
    ///     cov: &[255, 255, 255, 255],
    ///     bpp: 8,
    /// };
    /// let mut rows = [Rgb565(0xFFFF); 16 * 8];
    /// let mut band = Band::baked(&mut rows, 16, 0, FACE);
    /// band.text([0.0, 0.0, 16.0, 8.0], "xx", 8.0, Color(0, 0, 0, 255));
    /// // The baseline is row 6 and the block is two rows above it; the
    /// // second glyph is one advance along.
    /// assert_eq!([rows[4 * 16], rows[4 * 16 + 1], rows[4 * 16 + 2], rows[4 * 16 + 3]].map(|p| p.0), [0, 0, 0xFFFF, 0]);
    /// ```
    pub fn baked(px: &'a mut [P], width: u32, y0: u32, face: BakedFace) -> Self {
        let rows = if width == 0 { 0 } else { (px.len() / width as usize) as u32 };
        let whole = [0.0, y0 as f32, width as f32, (y0 + rows) as f32];
        Band {
            px,
            width,
            y0,
            rows,
            clip: ClipStack::new(whole),
            text: Text::Baked(face),
            #[cfg(feature = "image")]
            images: None,
            uncarried: 0,
        }
    }
}

impl<'a, P: Pixel, T: TextPaint> Band<'a, P, T> {
    /// A band over `px`: `width` pixels a row, starting at row `y0` of
    /// the screen, as many whole rows as the slice holds. Text is drawn
    /// through `text`.
    pub fn new(px: &'a mut [P], width: u32, y0: u32, text: &'a mut T) -> Self {
        let rows = if width == 0 { 0 } else { (px.len() / width as usize) as u32 };
        let whole = [0.0, y0 as f32, width as f32, (y0 + rows) as f32];
        Band {
            px,
            width,
            y0,
            rows,
            clip: ClipStack::new(whole),
            text: Text::Paint(text),
            #[cfg(feature = "image")]
            images: None,
            uncarried: 0,
        }
    }

    /// This band, limited to `damage`: nothing is drawn or cleared
    /// outside it. Snapped outward to whole pixels, as the shell's canvas
    /// snaps a damage region, so a pixel the region touches is redrawn
    /// whole. Call it before painting.
    pub fn within(mut self, damage: Rect) -> Self {
        let (x0, x1) = cover::<Soft>(damage[0], damage[2]);
        let (y0, y1) = cover::<Soft>(damage[1], damage[3]);
        let b = self.rows_rect();
        self.clip = ClipStack::new([
            (x0 as f32).max(b[0]),
            (y0 as f32).max(b[1]),
            (x1 as f32).min(b[2]),
            (y1 as f32).min(b[3]),
        ]);
        self
    }

    /// Resolve images through `images` (feature `image`). Without a
    /// source an image command draws nothing, which is what
    /// `ImageSource` says of a missing asset.
    #[cfg(feature = "image")]
    pub fn with_images(mut self, images: &'a dyn fulgurite::display::ImageSource) -> Self {
        self.images = Some(images);
        self
    }

    /// The rows this band holds, as a rect of the screen.
    pub fn rows_rect(&self) -> Rect {
        [0.0, self.y0 as f32, self.width as f32, (self.y0 + self.rows) as f32]
    }

    /// What this band redraws: its rows, cut to its damage.
    pub fn area(&self) -> Rect {
        self.clip.as_slice()[0]
    }

    /// Whether [`Band::area`] is empty: a host skips the walk.
    pub fn is_empty(&self) -> bool {
        let a = self.area();
        a[0] >= a[2] || a[1] >= a[3]
    }

    /// Commands painted into this band that this build does not carry:
    /// each drew nothing. Zero is a whole frame.
    pub fn uncarried(&self) -> u32 {
        self.uncarried
    }

    /// Fill [`Band::area`] with `page`, opaque whatever its alpha: a
    /// page that let the last frame through would not be a clear.
    pub fn clear(&mut self, page: Color) {
        let a = self.area();
        self.fill(a, Color(page.0, page.1, page.2, 255));
    }

    #[inline]
    fn y_hi(&self) -> i64 {
        (self.y0 + self.rows) as i64
    }

    /// The pixel columns and rows of `r` that this band holds.
    #[inline]
    fn span_of(&self, r: Rect) -> (i64, i64, i64, i64) {
        let (x0, x1) = cover::<Soft>(r[0], r[2]);
        let (y0, y1) = cover::<Soft>(r[1], r[3]);
        (x0.max(0), y0.max(self.y0 as i64), x1.min(self.width as i64), y1.min(self.y_hi()))
    }

    #[inline]
    fn at(&mut self, x: i64, y: i64) -> &mut P {
        &mut self.px[(y - self.y0 as i64) as usize * self.width as usize + x as usize]
    }

    /// One row, `[x0, x1)`, already inside the band. An opaque colour is
    /// written, not blended.
    fn span(&mut self, y: i64, x0: i64, x1: i64, c: Color) {
        if x0 >= x1 || c.3 == 0 {
            return;
        }
        let base = (y - self.y0 as i64) as usize * self.width as usize;
        let row = &mut self.px[base + x0 as usize..base + x1 as usize];
        if c.3 == 255 {
            row.fill(P::from_rgb(c.0, c.1, c.2));
        } else {
            for p in row {
                p.blend(c, 255);
            }
        }
    }

    fn fill(&mut self, r: Rect, c: Color) {
        if !r.iter().all(|v| v.is_finite()) {
            return;
        }
        let (x0, y0, x1, y1) = self.span_of(r);
        for y in y0..y1 {
            self.span(y, x0, x1, c);
        }
    }

    /// Fill `bounds`, rounding against `shape`'s corners: the shell
    /// canvas's `fill_rounded_within`, on [`Soft`].
    fn fill_rounded(&mut self, shape: Rect, bounds: Rect, c: Color, radius: f32) {
        if radius <= 0.5 {
            self.fill(bounds, c);
            return;
        }
        let r = shape;
        if !r.iter().all(|v| v.is_finite()) || !bounds.iter().all(|v| v.is_finite()) {
            return;
        }
        let rad = radius.min((r[2] - r[0]) / 2.0).min((r[3] - r[1]) / 2.0);
        // Edges near the pixels tested (R-m-close-7), as the desktop's.
        let r = fulgurite::raster::near(r, bounds, rad);
        let (x0, y0, x1, y1) = self.span_of(bounds);
        // The corner bands, in pixel rows and columns.
        let (top, bottom) = (ce(r[1] + rad), fl(r[3] - rad));
        let (left, right) = (ce(r[0] + rad), fl(r[2] - rad));
        for y in y0..y1 {
            if y >= top && y < bottom {
                self.span(y, x0, x1, c);
                continue;
            }
            let py = y as f32 + 0.5;
            let dy = (r[1] + rad - py).max(py - (r[3] - rad)).max(0.0);
            // The straight middle, then the two corners. The right one
            // starts no earlier than the left one ends, so a column in
            // both is blended once.
            self.span(y, x0.max(left), x1.min(right), c);
            for x in (x0..x1.min(left)).chain(x0.max(right).max(x1.min(left))..x1) {
                let px = x as f32 + 0.5;
                let dx = (r[0] + rad - px).max(px - (r[2] - rad)).max(0.0);
                let cov = raster::corner_cov::<Soft>(dx, dy, rad);
                if cov > 0.0 {
                    self.at(x, y).blend(c, (cov * 255.0) as u8);
                }
            }
        }
    }

    /// An inset stroked rounded rect: the shell canvas's
    /// `stroke_rounded_within`, on [`Soft`].
    fn stroke_rounded(&mut self, shape: Rect, bounds: Rect, c: Color, radius: f32, width: f32) {
        let r = shape;
        if !r.iter().all(|v| v.is_finite())
            || !bounds.iter().all(|v| v.is_finite())
            || !radius.is_finite()
            || !width.is_finite()
            || width <= 0.0
        {
            return;
        }
        let half_w = (r[2] - r[0]) / 2.0;
        let half_h = (r[3] - r[1]) / 2.0;
        let bw = width.min(half_w).min(half_h);
        let rad_o = radius.min(half_w).min(half_h).max(0.0);
        let rad_i = (rad_o - bw).max(0.0);
        // Edges near the pixels tested (R-m-close-7), as the desktop's.
        let r = fulgurite::raster::near(r, bounds, rad_o + bw);
        let inner = [r[0] + bw, r[1] + bw, r[2] - bw, r[3] - bw];
        // A zero-area inner rect covers nothing.
        let hollow = inner[2] > inner[0] && inner[3] > inner[1];
        let (x0, y0, x1, y1) = self.span_of(bounds);
        // Rows between the inner rect's corner bands: only the two
        // vertical edges can be covered.
        let (mid_top, mid_bot) = (ce(inner[1] + rad_i), fl(inner[3] - rad_i));
        let left_end = ce(inner[0]) + 1;
        let right_start = fl(inner[2]) - 1;
        for y in y0..y1 {
            let py = y as f32 + 0.5;
            let (a_end, b_start) = if y >= mid_top && y < mid_bot {
                (x1.min(left_end), x0.max(right_start).max(x1.min(left_end)))
            } else {
                (x1, x1)
            };
            for x in (x0..a_end).chain(b_start..x1) {
                let px = x as f32 + 0.5;
                let cov = raster::rr_cov::<Soft>(px, py, r, rad_o)
                    - if hollow { raster::rr_cov::<Soft>(px, py, inner, rad_i) } else { 0.0 };
                if cov > 0.0 {
                    self.at(x, y).blend(c, (cov.min(1.0) * 255.0) as u8);
                }
            }
        }
    }

    /// One run, placed by the painter and blended from its coverage.
    ///
    /// **A decoration is not drawn here** (M64/T64.12): a baked face states
    /// no underline, no firmware stores a decoration (it is `rich-style`'s),
    /// and a [`TextPaint`]'s [`fulgurite::text::DECORATION`] placement has no
    /// coverage, so it draws nothing rather than a wrong line.
    #[allow(clippy::too_many_arguments)]
    fn run(&mut self, rect: Rect, s: &str, size: f32, weight: f32, line_height: u8, look: TextLook, color: Color) {
        // A run paints inside its own rect, and is culled on it.
        let Some(run) = clipped(rect, self.clip.as_slice()) else { return };
        match self.text {
            Text::Baked(face) => self.run_baked(face, rect, run, s, size, weight, line_height, look.align(), color),
            Text::Paint(_) => self.run_chunked(rect, run, s, size, weight, line_height, look, color),
        }
    }

    /// One run of a [`TextPaint`]: placed, copied out [`RUN_CHUNK`] at a
    /// time, blended from the coverage it lends. Its own function, and not
    /// inlined, so the copy's 384 B are on the stack only while a run of
    /// this kind is drawn: a band over a baked face never pays them.
    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn run_chunked(&mut self, rect: Rect, run: Rect, s: &str, size: f32, weight: f32, line_height: u8, look: TextLook, color: Color) {
        let none = Placement { key: GlyphKey { px_bits: 0, index: 0, face: 0, phase: 0 }, x: 0.0, y: 0.0, w: 0, h: 0 };
        let mut from = 0;
        loop {
            let mut chunk = [none; RUN_CHUNK];
            let n = {
                let Text::Paint(text) = &mut self.text else { return };
                let (placed, _) = text.place(s, size, weight, line_height, look, rect[2] - rect[0]);
                let rest = placed.get(from..).unwrap_or(&[]);
                let n = rest.len().min(RUN_CHUNK);
                chunk[..n].copy_from_slice(&rest[..n]);
                n
            };
            for p in &chunk[..n] {
                let pen = pen_of(rect[0] + p.x, p);
                let (gx, gy) = (pen.x, round_half_away(rect[1] + p.y));
                let Some(r) = clipped([gx, gy, gx + pen.w as f32, gy + p.h as f32], &[run]) else { continue };
                let (x0, y0, x1, y1) = self.span_of(r);
                let (px, width, band_y0) = (&mut *self.px, self.width as usize, self.y0 as i64);
                let Text::Paint(text) = &self.text else { return };
                text.coverage(pen.key, &mut |gw, gh, cov| {
                    // Bounded by the coverage's own size too, so a
                    // placement whose box disagrees with its bitmap
                    // cannot index past it.
                    let (x1, y1) = (x1.min(gx as i64 + gw as i64), y1.min(gy as i64 + gh as i64));
                    for y in y0..y1 {
                        let row = (y - gy as i64) as usize * gw as usize;
                        let base = (y - band_y0) as usize * width;
                        for x in x0..x1 {
                            let c = cov.get(row + (x - gx as i64) as usize).copied().unwrap_or(0);
                            if c != 0 {
                                px[base + x as usize].blend(color, c);
                            }
                        }
                    }
                });
            }
            from += n;
            if n < RUN_CHUNK {
                break;
            }
        }
    }

    /// One run of a baked face: each glyph blended as it is placed, from
    /// the face's own coverage. `run` is the run's rect inside the clip.
    #[allow(clippy::too_many_arguments)]
    fn run_baked(&mut self, face: BakedFace, rect: Rect, run: Rect, s: &str, size: f32, weight: f32, line_height: u8, align: TextAlign, color: Color) {
        face.place(s, size, weight, line_height, align, rect[2] - rect[0], &mut |p: &Placement| {
            let Some(g) = face.glyphs.get(p.key.index as usize) else { return };
            let pen = pen_of(rect[0] + p.x, p);
            let (gx, gy) = (pen.x, round_half_away(rect[1] + p.y));
            let Some(r) = clipped([gx, gy, gx + p.w as f32, gy + p.h as f32], &[run]) else { return };
            let (x0, y0, x1, y1) = self.span_of(r);
            for y in y0..y1 {
                for x in x0..x1 {
                    let c = face.sample_scaled(g, p.w, p.h, (x - gx as i64) as u32, (y - gy as i64) as u32);
                    if c != 0 {
                        self.at(x, y).blend(color, c);
                    }
                }
            }
        });
    }

    /// A drop shadow's falloff around `shape` (already dropped, `offset`
    /// from its caster), written inside `bounds`: the shell canvas's
    /// `shadow_within`, scalar, with its skip -- deep inside both the
    /// shape and the caster (M102/T102.9).
    #[cfg(feature = "shadow")]
    fn shadow_within(&mut self, shape: Rect, bounds: Rect, c: Color, radius: f32, spread: f32, offset: Point) {
        if !shape.iter().all(|v| v.is_finite()) || !bounds.iter().all(|v| v.is_finite()) {
            return;
        }
        let rad = radius.min((shape[2] - shape[0]).min(shape[3] - shape[1]) / 2.0).max(0.0);
        // Edges near the pixels tested (R-m-close-7), as the desktop's.
        let shape = fulgurite::raster::near(shape, bounds, rad + spread.max(0.0));
        let (cx, cy) = ((shape[0] + shape[2]) / 2.0, (shape[1] + shape[3]) / 2.0);
        let (hx, hy) = ((shape[2] - shape[0]) / 2.0 - rad, (shape[3] - shape[1]) / 2.0 - rad);
        let (ox, oy) = if offset.x.is_finite() && offset.y.is_finite() { (offset.x, offset.y) } else { (0.0, 0.0) };
        // The caster's axes from its own rect, as the desktop's and the
        // shader's are computed.
        let cast = [shape[0] - ox, shape[1] - oy, shape[2] - ox, shape[3] - oy];
        let (ccx, ccy) = ((cast[0] + cast[2]) / 2.0, (cast[1] + cast[3]) / 2.0);
        let (chx, chy) = ((cast[2] - cast[0]) / 2.0 - rad, (cast[3] - cast[1]) / 2.0 - rad);
        let (x0, y0, x1, y1) = self.span_of(bounds);
        // The shape inset by `rad`, where it lies inside the caster inset
        // by `rad` too, contributes nothing: skipped, not computed and
        // thrown away.
        let skip = rad >= 1.0;
        let (ix0, iy0) = (ce(shape[0].max(cast[0]) + rad), ce(shape[1].max(cast[1]) + rad));
        let (ix1, iy1) = (fl(shape[2].min(cast[2]) - rad), fl(shape[3].min(cast[3]) - rad));
        for y in y0..y1 {
            let qy = (y as f32 + 0.5 - cy).abs() - hy;
            let cqy = (y as f32 + 0.5 - ccy).abs() - chy;
            // An inner row is two runs with a hole between them, exactly
            // as the shell's canvas cuts them.
            // The second run starts no earlier than the first ends: a
            // pill with a fractional centre has `ix1 < ix0` (M92/T92.72,
            // R-g-close-42, fixed in both canvases at once).
            let (a_end, b_start) = if skip && y >= iy0 && y < iy1 { (x1.min(ix0), x0.max(ix1).max(x1.min(ix0))) } else { (x1, x1) };
            for x in (x0..a_end).chain(b_start..x1) {
                let qx = (x as f32 + 0.5 - cx).abs() - hx;
                let cqx = (x as f32 + 0.5 - ccx).abs() - chx;
                let a = raster::shadow_alpha::<Soft>(qx, qy, cqx, cqy, rad, spread, c.3);
                if a > 0 {
                    self.at(x, y).blend(Color(c.0, c.1, c.2, a), 255);
                }
            }
        }
    }

    /// A stroked segment with a round cap and a pixel of feather: the
    /// shell canvas's `stroke_line`.
    #[cfg(feature = "line")]
    fn stroke_line(&mut self, a: Point, b: Point, width: f32, c: Color) {
        let hw = raster::line_half_width(width);
        let Some(r) = clipped(raster::line_box(a, b, width), self.clip.as_slice()) else { return };
        let (x0, y0, x1, y1) = self.span_of(r);
        for y in y0..y1 {
            for x in x0..x1 {
                let cov = raster::segment_cov::<Soft>(x as f32 + 0.5, y as f32 + 0.5, a, b, hw);
                if cov > 0.0 {
                    self.at(x, y).blend(c, (cov * 255.0) as u8);
                }
            }
        }
    }

    /// An image scaled into `dst` by nearest neighbour, written inside
    /// `area`: the shell canvas's `blit_image`, with its rule -- a pixel
    /// draws texel `floor((centre - x0) * k)`, `k = iw / w` computed once,
    /// and nothing outside `0..iw` (M95/T95.21, R-i-gpu-1; division-free
    /// since M100's R-o-close-12, so every raster rounds the same way).
    /// Truncating toward zero instead drew texel 0 on a pixel up to a texel
    /// left of the image.
    #[cfg(feature = "image")]
    fn blit_image(&mut self, dst: Rect, area: Rect, iw: u32, ih: u32, src: &[u8], tint: Color) {
        let (dw, dh) = (dst[2] - dst[0], dst[3] - dst[1]);
        if dw <= 0.0 || dh <= 0.0 {
            return;
        }
        let (kx, ky) = (iw as f32 / dw, ih as f32 / dh);
        let (x0, y0, x1, y1) = self.span_of(area);
        let m = |a: u8, b: u8| ((a as u32 * b as u32) / 255) as u8;
        for y in y0..y1 {
            let v = fulgurite::num::floor((y as f32 + 0.5 - dst[1]) * ky) as i64;
            if v < 0 || v >= ih as i64 {
                continue;
            }
            for x in x0..x1 {
                let u = fulgurite::num::floor((x as f32 + 0.5 - dst[0]) * kx) as i64;
                if u < 0 || u >= iw as i64 {
                    continue;
                }
                // In `u64`, then narrowed: in `u32` the offset wrapped at
                // 2³⁰ pixels, and a wrapped offset is a small one that a
                // short source holds (M92/T92.48; the `usize` here may be
                // 32 bits too).
                let o = (v as u64 * iw as u64 + u as u64) * 4;
                // A source shorter than it says draws what it holds.
                let Some(s) = usize::try_from(o).ok().and_then(|o| src.get(o..o.checked_add(4)?)) else { continue };
                self.at(x, y).blend(Color(m(s[0], tint.0), m(s[1], tint.1), m(s[2], tint.2), m(s[3], tint.3)), 255);
            }
        }
    }
}

/// `floor` and `ceil` as pixel indices, on the core's arithmetic.
#[inline]
fn fl(x: f32) -> i64 {
    Soft::floor(x) as i64
}

#[inline]
fn ce(x: f32) -> i64 {
    Soft::ceil(x) as i64
}

fn has_area(r: Rect) -> bool {
    r[2] > r[0] && r[3] > r[1]
}

/// **The guards are the display list's.** A tree painted straight into a
/// band must draw what the same tree draws through a list and a canvas,
/// so each method refuses what `DisplayList` would not have recorded: a
/// rect with no area, a transparent rounded rect, a border with no width.
impl<P: Pixel, T: TextPaint> Painter for Band<'_, P, T> {
    fn rect(&mut self, rect: Rect, color: Color) {
        if !has_area(rect) {
            return;
        }
        if let Some(r) = clipped(rect, self.clip.as_slice()) {
            self.fill(r, color);
        }
    }

    fn text_run(&mut self, rect: Rect, s: &str, size: f32, weight: f32, line_height: u8, look: TextLook, color: Color) {
        if has_area(rect) {
            self.run(rect, s, size, weight, line_height, look, color);
        }
    }

    fn rounded_rect(&mut self, rect: Rect, color: Color, radius: f32) {
        if !has_area(rect) || color.3 == 0 {
            return;
        }
        if let Some(r) = clipped(rect, self.clip.as_slice()) {
            // Rounded against the whole rect, filled inside the clipped
            // one, so a clipped card does not square off.
            self.fill_rounded(rect, r, color, radius);
        }
    }

    fn stroked_rect(&mut self, rect: Rect, color: Color, radius: f32, width: f32) {
        if width <= 0.0 || color.3 == 0 {
            return;
        }
        if let Some(r) = clipped(rect, self.clip.as_slice()) {
            self.stroke_rounded(rect, r, color, radius, width);
        }
    }

    fn shadow(&mut self, rect: Rect, radius: f32, spread: f32, offset: Option<Point>, color: Color) {
        if !has_area(rect) || spread <= 0.0 || color.3 == 0 {
            return;
        }
        #[cfg(feature = "shadow")]
        {
            // Moved (or dropped) and coloured as the display list records
            // it (M63/T63.6).
            let shape = fulgurite::display::shadow_drop(rect, spread, offset);
            let reach = [shape[0] - spread, shape[1] - spread, shape[2] + spread, shape[3] + spread];
            if let Some(r) = clipped(reach, self.clip.as_slice()) {
                let moved = Point { x: shape[0] - rect[0], y: shape[1] - rect[1] };
                self.shadow_within(shape, r, color, radius, spread, moved);
            }
        }
        #[cfg(not(feature = "shadow"))]
        {
            let _ = (radius, offset);
            self.uncarried += 1;
        }
    }

    fn line(&mut self, a: Point, b: Point, width: f32, color: Color) {
        if width > 0.0 && (a.x != b.x || a.y != b.y) {
            #[cfg(feature = "line")]
            self.stroke_line(a, b, width, color);
            #[cfg(not(feature = "line"))]
            {
                let _ = color;
                self.uncarried += 1;
            }
        }
    }

    /// **Not carried.** A gradient's axis needs `cos` and `sin`, which the
    /// core has only with `std` (`display::GradAxis`), so there is no
    /// formula here for a device to share with the desktop.
    fn gradient(&mut self, rect: Rect, stops: Stops, shape: GradShape, corner: f32) {
        if !has_area(rect) || stops.len == 0 {
            return;
        }
        // Not carried, and not the flat first stop the trait provides:
        // see the crate's table.
        let _ = (shape, corner);
        self.uncarried += 1;
    }

    fn image(&mut self, rect: Rect, id: ImageId, tint: Color, frame: u32) {
        if !has_area(rect) {
            return;
        }
        #[cfg(feature = "image")]
        if let Some(r) = clipped(rect, self.clip.as_slice()) {
            // A missing asset draws nothing, and is not a missing
            // capability.
            if let Some((iw, ih, src)) = self.images.and_then(|s| s.image(id, frame)) {
                self.blit_image(rect, r, iw, ih, src, tint);
            }
        }
        #[cfg(not(feature = "image"))]
        {
            let _ = (id, tint, frame);
            self.uncarried += 1;
        }
    }

    /// **Not carried**: glass reads the frame beneath it, and a band holds
    /// only its own rows. Nothing is drawn, not the tinted fallback the
    /// trait provides: a panel that is not glass should not be mistaken
    /// for one that is.
    fn glass(&mut self, rect: Rect, _radius: f32, _material: Material) {
        if has_area(rect) {
            self.uncarried += 1;
        }
    }

    /// **Not carried**: flattening a path needs buffers this tier has not
    /// got.
    fn path(&mut self, els: &[PathEl], _xf: Affine, _paint: PathPaint) {
        if !els.is_empty() {
            self.uncarried += 1;
        }
    }

    fn push_clip(&mut self, rect: Rect) {
        self.clip.push(rect);
    }

    fn pop_clip(&mut self) {
        self.clip.pop();
    }

    /// An empty table: every node paints its flat background.
    fn fills(&self) -> &[fulgurite::style::Fill] {
        &[]
    }

    /// The band's rows, cut to its damage, so a container culls what
    /// cannot reach them.
    fn clip_bounds(&self) -> Option<Rect> {
        Some(self.area())
    }
}

/// **The clip nesting a band paints exactly** — M100/T100.10
/// (R-o-critic-1, Q1 (a)). A band painted as a [`Painter`] streams its
/// commands and keeps no list, so past [`fulgurite::raster::MAX_CLIPS`]
/// scopes it folds the deeper ones into one rect in fixed memory, and
/// closing one of them does not restore the others: a sibling of a closed
/// deep scope is clipped to it, and draws less (64 px of 1,088 in R9's
/// nest). Exactness would need memory growing with the depth. This is the
/// limit, and [`fits_streaming`] refuses a tree past it at boot. A band
/// rendering a list ([`fulgurite::display::Renderer`], `alloc`) re-derives
/// the fold and has no limit.
pub const STREAMING_CLIPS: usize = fulgurite::raster::MAX_CLIPS;

/// [`fits_streaming`]'s refusal: the deepest clip nesting the paint
/// reached, and [`STREAMING_CLIPS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooDeep {
    pub depth: usize,
    pub limit: usize,
}

/// **Whether a paint fits a streaming band** — M100/T100.10 (Q1 (a)).
/// Runs `paint` once into a painter that draws nothing and counts the
/// clip nesting (a shader bracket is a clip), and refuses a nesting past
/// [`STREAMING_CLIPS`], which a [`Band`] painted as a [`Painter`] would
/// draw short of. A firmware calls it at boot, with the paint it will run
/// into its bands:
///
/// ```
/// use fulgurite::display::Painter;
/// // Nine scopes fit; a tenth does not.
/// let nest = |depth: usize| move |p: &mut dyn Painter| {
///     for _ in 0..depth { p.push_clip([0.0, 0.0, 8.0, 8.0]); }
///     for _ in 0..depth { p.pop_clip(); }
/// };
/// assert!(fulgurite_device::fits_streaming(nest(9)).is_ok());
/// assert_eq!(fulgurite_device::fits_streaming(nest(10)).unwrap_err().depth, 10);
/// ```
///
/// What it measures is that paint: a tree whose nesting grows with its
/// state (a popup opened later) is measured by the paint that state
/// produces.
pub fn fits_streaming(paint: impl FnOnce(&mut dyn Painter)) -> Result<(), TooDeep> {
    let mut d = Depth { now: 0, deepest: 0 };
    paint(&mut d);
    if d.deepest > STREAMING_CLIPS {
        Err(TooDeep { depth: d.deepest, limit: STREAMING_CLIPS })
    } else {
        Ok(())
    }
}

/// [`fits_streaming`]'s painter: draws nothing, counts clip scopes.
struct Depth {
    now: usize,
    deepest: usize,
}

impl Painter for Depth {
    fn rect(&mut self, _: Rect, _: Color) {}
    fn text_run(&mut self, _: Rect, _: &str, _: f32, _: f32, _: u8, _: fulgurite::style::TextLook, _: Color) {}
    fn rounded_rect(&mut self, _: Rect, _: Color, _: f32) {}
    fn shadow(&mut self, _: Rect, _: f32, _: f32, _: Option<Point>, _: Color) {}
    fn stroked_rect(&mut self, _: Rect, _: Color, _: f32, _: f32) {}
    fn push_clip(&mut self, _: Rect) {
        self.now += 1;
        self.deepest = self.deepest.max(self.now);
    }
    fn pop_clip(&mut self) {
        self.now = self.now.saturating_sub(1);
    }
    fn fills(&self) -> &[fulgurite::style::Fill] {
        &[]
    }
    fn path(&mut self, _: &[PathEl], _: Affine, _: PathPaint) {}
}

/// **A band as a renderer of a display list** — behind `alloc`, because
/// the core's `Renderer` names a list and the leaf tier has none
/// (`docs/seams-decision.md` §6). For a device that does keep a list, and
/// for a host that wants a device's pixels from a frame it already has.
///
/// Each region of the scene's damage that meets this band is cleared to
/// the scene's page and drawn. The scene's text painter is not used: a
/// band draws through the one it was made with, which is its type's. Its
/// image store is not used either: `Band::with_images` (feature `image`) is the band's.
#[cfg(feature = "alloc")]
impl<P: Pixel, T: TextPaint> fulgurite::display::Renderer for Band<'_, P, T> {
    fn render_scene(&mut self, scene: fulgurite::display::Scene<'_>) {
        use fulgurite::display::Cmd;
        let rows = self.rows_rect();
        let outer = self.clip;
        for region in scene.damage.regions([0.0, 0.0, self.width as f32, scene.height as f32]) {
            let (x0, x1) = cover::<Soft>(region[0], region[2]);
            let (y0, y1) = cover::<Soft>(region[1], region[3]);
            let area = [(x0 as f32).max(rows[0]), (y0 as f32).max(rows[1]), (x1 as f32).min(rows[2]), (y1 as f32).min(rows[3])];
            // Inside whatever the band was already limited to.
            let Some(area) = clipped(area, &outer.as_slice()[..1]) else { continue };
            self.clip = ClipStack::new(area);
            if let Some(page) = scene.page {
                self.clear(page);
            }
            let list = scene.list;
            for (at, cmd) in list.cmds.iter().enumerate() {
                // **A non-finite value draws nothing** (M98/T98.33, Q11),
                // the canvas's and the GPU's rule. A clip is never refused;
                // `ClipStack::push` opens it empty.
                if cmd.refused() {
                    continue;
                }
                match cmd {
                    Cmd::Rect { rect, color } => {
                        if let Some(r) = clipped(*rect, self.clip.as_slice()) {
                            self.fill(r, *color);
                        }
                    }
                    Cmd::RoundedRect { rect, color, radius } => {
                        if let Some(r) = clipped(*rect, self.clip.as_slice()) {
                            self.fill_rounded(*rect, r, *color, *radius);
                        }
                    }
                    Cmd::StrokedRect { rect, color, radius, width } => {
                        if let Some(r) = clipped(*rect, self.clip.as_slice()) {
                            self.stroke_rounded(*rect, r, *color, *radius, *width);
                        }
                    }
                    Cmd::Text { rect, text, size, weight, line_height, look, color } => {
                        self.run(*rect, list.str_of(*text), *size, *weight, *line_height, *look, *color)
                    }
                    Cmd::PushClip { rect } => self.clip.push(*rect),
                    // Exactly, from the list (M100/T100.10, R-o-critic-1):
                    // the streaming `pop_clip` cannot, and keeps the limit.
                    Cmd::PopClip => self.clip.pop_in(&list.cmds, at),
                    #[cfg(feature = "shadow")]
                    Cmd::Shadow { rect, color, radius, spread, offset } => {
                        let reach = [rect[0] - spread, rect[1] - spread, rect[2] + spread, rect[3] + spread];
                        if let Some(r) = clipped(reach, self.clip.as_slice()) {
                            self.shadow_within(*rect, r, *color, *radius, *spread, *offset);
                        }
                    }
                    #[cfg(feature = "line")]
                    Cmd::Line { a, b, width, color } => {
                        if *width > 0.0 {
                            self.stroke_line(*a, *b, *width, *color);
                        }
                    }
                    #[cfg(feature = "image")]
                    Cmd::Image { rect, id, tint, frame } => {
                        if let Some(r) = clipped(*rect, self.clip.as_slice()) {
                            if let Some((iw, ih, src)) = self.images.and_then(|s| s.image(*id, *frame)) {
                                self.blit_image(*rect, r, iw, ih, src, *tint);
                            }
                        }
                    }
                    // A shader's bracket is a clip around its fallback.
                    #[cfg(fulgurite_shader)]
                    Cmd::Shader { rect, .. } => self.clip.push(*rect),
                    #[cfg(fulgurite_shader)]
                    Cmd::ShaderEnd => self.clip.pop_in(&list.cmds, at),
                    // Everything else this build does not carry.
                    #[allow(unreachable_patterns)]
                    _ => self.uncarried += 1,
                }
            }
        }
        self.clip = outer;
    }
}
