//! **Images an application owns, and the decoders that fill them** —
//! M84/T84.1 (`docs/plan-images-in-motion.md`).
//!
//! The core never decodes (`fulgurite::ImageSource`, and the
//! `Image` widget's module rustdoc): a renderer asks a source for an
//! [`ImageId`]'s RGBA8 pixels per command. This module is the desktop's
//! two halves of that source.
//!
//! - [`ImageStore`], an id → frames map that implements
//!   [`ImageSource`]. **Unconditional**: it needs no decoder, so an
//!   application that decodes its own pixels (or generates them) uses it
//!   with no feature at all. A stream (a video feed, M84/T84.8's
//!   `crate::video::VideoFeed`) overwrites an id's pixels with
//!   [`ImageStore::replace`].
//! - [`ImageChain`], the two-source lookup every renderer resolves a
//!   command through since M84/T84.6: the application's store, which a
//!   session hands over each present (`App::images`, through
//!   `FrameSource::images`), and then the window's (`Program::images`).
//! - Behind the shell's default-off `image` feature, `decode_png` and
//!   `decode_gif`, which answer a `DecodedImage`: full-canvas RGBA8
//!   frames and each frame's delay. A GIF's frames are **composited at
//!   decode time** — each one drawn over what its predecessor left, after
//!   that predecessor's disposal — so every frame is a picture on its
//!   own, and showing frame *n* never needs frame *n − 1*. Both are pure
//!   Rust (the `png` and `gif` crates).
//!
//! **The feature gates crates and compile time, not linked bytes.** A
//! build that never calls a decoder links none of it whatever the feature
//! says (M30's finding, `docs/results-widget-crate.md`), which is why
//! `image` is the recorded exception to K2's symbol check and its
//! falsifiable half is the crate count (`scripts/check_default_crates.sh`;
//! `docs/plan-iced-roadmap.md` K2). Its price is in
//! `docs/results-images.md` T84.1. It is not in the ABI stamp's feature
//! list (`session::abi_fields`): nothing here crosses the seam except as
//! `&dyn ImageSource`, a core trait the source hash already covers.
//!
//! **Which frame a store answers.** The frame is in the command since
//! M84/T84.2 (`fulgurite::Cmd::Image`), and [`ImageSource::image`]
//! takes it: a store answers `frames[(frame - base) % len]`, where `base`
//! is the frame [`ImageStore::insert`] answered (0 for an id's first
//! insert), so an animated image's tick writes the widget's `frame` and
//! the next present draws that frame, and a stream (one frame,
//! overwritten by [`ImageStore::replace`]) answers its latest pixels
//! whatever counter the command carries. **Both answer the frame to paint
//! at** (M97/T97.19): new pixels under an id are answered at a frame no
//! renderer can hold the old ones under.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

use fulgurite::display::{ImageId, ImageSource};

/// An id's pixels: one or more RGBA8 frames of one size.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    w: u32,
    h: u32,
    /// bound: one entry's decoded frames, `w × h × 4` each, for an image the application installed; dropped with the entry.
    frames: Vec<Vec<u8>>,
    /// The frame these pixels were answered at by [`ImageStore::insert`]
    /// or [`ImageStore::replace`]: frame `base + k` is `frames[k % len]`.
    base: u32,
    /// The highest frame this id was answered at or asked for: what a
    /// renderer may hold under `(id, frame)`, so the next insert or
    /// replace answers past it (M97/T97.19).
    last: Mark,
}

/// A frame number a renderer may have read, raised by
/// [`ImageSource::image`] through `&self` (a banded canvas asks from
/// several threads, so it is atomic).
#[derive(Debug, Default)]
struct Mark(AtomicU32);

impl Mark {
    fn new(v: u32) -> Self {
        Mark(AtomicU32::new(v))
    }
    fn get(&self) -> u32 {
        self.0.load(Ordering::Relaxed)
    }
}

impl Clone for Mark {
    fn clone(&self) -> Self {
        Mark::new(self.get())
    }
}

impl PartialEq for Mark {
    fn eq(&self, other: &Self) -> bool {
        self.get() == other.get()
    }
}

impl Eq for Mark {}

/// **`w × h × 4`, or `None` when it does not fit a `usize`** -- M92/T92.48
/// (R-g-robust-7). On a 32-bit target the product wraps at 2³⁰ pixels,
/// and a wrapped length is a small number a short slice equals: the store
/// held a 65,536 × 65,536 image of no bytes, and the canvas's guard let
/// four bytes through as a whole image. Every length check on an image
/// asks this (`tests/index_width.rs`, run on a 32-bit target by
/// `just index32`).
pub fn byte_len(w: u32, h: u32) -> Option<usize> {
    (w as usize).checked_mul(h as usize)?.checked_mul(4)
}

/// **Images an application owns**, by [`ImageId`] — what a renderer reads
/// through [`ImageSource`].
///
/// Each id holds one or more RGBA8 frames of one size, straight (not
/// premultiplied) alpha, rows top to bottom, as `Canvas` and the GPU
/// atlas read them. An insert whose pixel count does not match `w × h`
/// is refused rather than stored short: a renderer treats a short slice
/// as missing, so storing one would turn an author's mistake into a
/// silently blank image.
#[derive(Clone, Debug, Default)]
pub struct ImageStore {
    // bound: the application's own images, one entry an id it inserted;
    // not a cache, nothing is kept the application did not give.
    map: HashMap<ImageId, Entry>,
    // bound: one frame number per id the application removed, so an id
    // inserted again answers past what a renderer may hold (M97/T97.19).
    retired: HashMap<ImageId, u32>,
}

impl ImageStore {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// **The frame `id`'s next pixels are answered at**: past every frame
    /// it was answered at or asked for, so no renderer holds new pixels'
    /// `(id, frame)` from old ones. `fresh` for an id the store has never
    /// held.
    fn next(&self, id: ImageId, fresh: u32) -> u32 {
        match self.map.get(&id) {
            Some(e) => e.last.get().wrapping_add(1),
            None => self.retired.get(&id).map_or(fresh, |l| l.wrapping_add(1)),
        }
    }

    /// Hold `frames` (each `w × h × 4` bytes) under `id`, replacing what
    /// it held, and answer **the frame to paint it at** (M97/T97.19,
    /// R-k-critic-1, decision Q14 (a) of
    /// `docs/plan-review-fixes-a24949d4.md`), as [`ImageStore::replace`]
    /// does. `None`, and nothing stored, when there are no frames, a side
    /// is zero, or a frame's length is not `w × h × 4` -- which no frame's
    /// is when that product does not fit a `usize` ([`byte_len`]).
    ///
    /// **The answer goes into the widget's `frame`** (an animation paints
    /// `answer + k` for its frame `k`). A renderer keys an image on the
    /// command's `(id, frame)` -- the GPU atlas caches by it, and the
    /// change journal damages only a command that changed -- so new
    /// pixels painted at an old frame stay stale on both. An id the store
    /// has never held answers 0, so a first insert painted at the
    /// widget's default frame is drawn; every later insert of the same id,
    /// even after [`ImageStore::remove`], answers past every frame it was
    /// answered at or a renderer asked for.
    #[must_use = "the frame to paint the image at: painting an older one draws stale pixels"]
    pub fn insert(&mut self, id: ImageId, w: u32, h: u32, frames: Vec<Vec<u8>>) -> Option<u32> {
        let want = byte_len(w, h)?;
        if w == 0 || h == 0 || frames.is_empty() || frames.iter().any(|f| f.len() != want) {
            return None;
        }
        let base = self.next(id, 0);
        self.retired.remove(&id);
        self.map.insert(id, Entry { w, h, frames, base, last: Mark::new(base) });
        Some(base)
    }

    /// **A stream's next picture** — overwrite `id` with one frame of
    /// `w × h`, as a video feed does per delivered frame (M84/T84.8), and
    /// answer **the frame to paint it at** (M84/T84.6).
    ///
    /// The answer goes into the widget's `frame`, which is what makes the
    /// next present repaint the image: damage is decided from the command
    /// (`Cmd::Image` carries the frame), and the GPU atlas caches by
    /// `(id, frame)`, so new pixels under an unchanged frame would stay
    /// stale on both. It answers past every frame this id was answered at
    /// or asked for (an id never held answers 1), wrapping; the stored
    /// entry holds one frame, so the store answers these pixels for any
    /// frame the command carries.
    ///
    /// The buffer is reused when the size is unchanged, so a steady stream
    /// allocates nothing here. `None`, and the store unchanged, when the
    /// length is not `w × h × 4` or a side is zero: a refused frame keeps
    /// the last picture rather than blanking the image.
    pub fn replace(&mut self, id: ImageId, w: u32, h: u32, pixels: &[u8]) -> Option<u32> {
        if w == 0 || h == 0 || Some(pixels.len()) != byte_len(w, h) {
            return None;
        }
        let base = self.next(id, 1);
        match self.map.get_mut(&id) {
            Some(e) if e.w == w && e.h == h && e.frames.len() == 1 => {
                e.frames[0].copy_from_slice(pixels);
                e.base = base;
                e.last = Mark::new(base);
            }
            _ => {
                self.retired.remove(&id);
                self.map.insert(id, Entry { w, h, frames: vec![pixels.to_vec()], base, last: Mark::new(base) });
            }
        }
        Some(base)
    }

    /// Hold a decoded image under `id`. Behind the shell's `image`
    /// feature, beside the decoders that produce one.
    /// The frame to paint it at, as [`ImageStore::insert`] answers.
    #[cfg(feature = "image")]
    #[must_use = "the frame to paint the image at: painting an older one draws stale pixels"]
    pub fn insert_decoded(&mut self, id: ImageId, img: DecodedImage) -> Option<u32> {
        self.insert(id, img.w, img.h, img.frames)
    }

    /// Stop holding `id`. Whether it was held. The frames it was answered
    /// at are remembered, so inserting it again answers past them.
    pub fn remove(&mut self, id: ImageId) -> bool {
        match self.map.remove(&id) {
            Some(e) => {
                self.retired.insert(id, e.last.get());
                true
            }
            None => false,
        }
    }

    /// `id`'s size and every frame it holds, in order.
    pub fn frames(&self, id: ImageId) -> Option<(u32, u32, &[Vec<u8>])> {
        self.map.get(&id).map(|e| (e.w, e.h, &e.frames[..]))
    }

    /// How many ids are held.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Whether no id is held.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

impl ImageSource for ImageStore {
    /// The id's frame `(frame - base) % len`, where `base` is the frame
    /// its pixels were answered at (the module rustdoc says why), or
    /// `None` for an id the store does not hold. Never out of range: an
    /// entry holds at least one frame ([`ImageStore::insert`] refuses
    /// none). The frame asked is remembered, so the next insert or
    /// replace of `id` answers past it.
    fn image(&self, id: ImageId, frame: u32) -> Option<(u32, u32, &[u8])> {
        let e = self.map.get(&id)?;
        e.last.0.fetch_max(frame, Ordering::Relaxed);
        Some((e.w, e.h, &e.frames[frame.wrapping_sub(e.base) as usize % e.frames.len()][..]))
    }
}

/// Which store answered a command — the half of the GPU atlas's key that
/// keeps one id in two stores apart (M84/T84.6, second review A14).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImageOrigin {
    /// The application's store: `App::images`, handed over by the frame.
    App,
    /// The window's store: `Program::images`, read once.
    Window,
}

/// What a store answers for one `(id, frame)`: width, height, RGBA8 —
/// [`ImageSource::image`]'s answer, named for [`ImageChain::resolve`].
pub type Pixels<'a> = (u32, u32, &'a [u8]);

/// **The two sources a renderer resolves an image through, in order** —
/// M84/T84.6 (`docs/plan-images-in-motion.md`).
///
/// The application's store first (`App::images`, which a session hands
/// over through `FrameSource::images` on every present, so a store the
/// application writes is the store the next frame reads), then the
/// window's (`Program::images`, read once into the backend). An id both
/// hold draws the application's pixels; an id only the window holds still
/// draws. `Canvas`, `Offscreen`, the window's software surface and the
/// GPU backend all take one; nothing holds it past a present.
///
/// A session showing M36's panic screen hands over `None`, so its ids
/// fall through to the window's store — which is why the GPU atlas keys a
/// slot on [`ImageOrigin`] as well as the id: a fallen-through id misses
/// instead of hitting the application's pixels.
#[derive(Clone, Copy, Default)]
pub struct ImageChain<'a> {
    /// The frame's store: the application's.
    pub app: Option<&'a dyn ImageSource>,
    /// The window's store.
    pub window: Option<&'a dyn ImageSource>,
}

impl<'a> ImageChain<'a> {
    /// Whether neither source is present: a renderer may then skip
    /// image commands outright (and the software canvas may thread).
    pub fn is_empty(&self) -> bool {
        self.app.is_none() && self.window.is_none()
    }

    /// `id` at `frame`, and which store answered it.
    pub fn resolve(&self, id: ImageId, frame: u32) -> Option<(ImageOrigin, Pixels<'a>)> {
        if let Some(px) = self.app.and_then(|s| s.image(id, frame)) {
            return Some((ImageOrigin::App, px));
        }
        self.window.and_then(|s| s.image(id, frame)).map(|px| (ImageOrigin::Window, px))
    }
}

impl ImageSource for ImageChain<'_> {
    /// [`ImageChain::resolve`] without the origin.
    fn image(&self, id: ImageId, frame: u32) -> Option<(u32, u32, &[u8])> {
        self.resolve(id, frame).map(|(_, px)| px)
    }
}

#[cfg(feature = "image")]
pub use decode::{decode_gif, decode_png, DecodedImage, ImageError, ALLOC_MIN};

#[cfg(feature = "image")]
mod decode {
    use std::fmt;

    // **The limit is the caller's** — M92/T92.71 (R-g-robust-6). It was
    // `MAX_DECODED_BYTES`, a 256 MiB constant, and it bounded the frames
    // a decode answered and not what the decode held on the way: an
    // 8192 x 8192 RGB PNG peaked at 448 MiB. Both decoders take the limit
    // now, and it bounds the bytes the decode itself allocates for
    // pixels, at their peak (`tests/image_decode.rs`; the figures are
    // `docs/results-images.md`, M92/T92.71). A phone, a 32-bit target or
    // a capped desktop passes what it can spare.

    /// What a decoder answers: full-size RGBA8 frames, straight alpha,
    /// and how long each is shown.
    #[derive(Clone, Debug, PartialEq, Eq)]
    // bound: a decoded image's value: one delay per frame of its file, fixed when it is decoded
    pub struct DecodedImage {
        pub w: u32,
        pub h: u32,
        /// One `w × h × 4` buffer per frame. A PNG has one; a GIF's are
        /// composited (the module rustdoc says how).
        /// bound: the decoded file's own frames, `w × h × 4` each, handed to the caller.
        pub frames: Vec<Vec<u8>>,
        /// Each frame's delay in milliseconds, as encoded (a GIF stores
        /// hundredths of a second; a PNG's single frame has 0). Not
        /// clamped: a browser shows a 0 or 10 ms GIF frame for 100 ms,
        /// and that policy belongs to whatever plays the frames.
        pub delays_ms: Vec<u32>,
    }

    /// Why a decode failed. A malformed or truncated file is an error,
    /// never a panic.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[non_exhaustive]
    pub enum ImageError {
        /// The bytes are not a well-formed file of the format asked for,
        /// or end early. The decoder's own message.
        Malformed(String),
        /// Well-formed, in a form this decoder does not turn into RGBA8.
        Unsupported(&'static str),
        /// The pixels the decode would hold, at their peak, would exceed
        /// `limit`, the bytes the caller allowed. Or, with `frames: 1` and
        /// a size that is not the screen's, one GIF frame's own buffer
        /// would.
        TooLarge { w: u32, h: u32, frames: usize, limit: usize },
    }

    impl fmt::Display for ImageError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                ImageError::Malformed(m) => write!(f, "malformed image: {m}"),
                ImageError::Unsupported(m) => write!(f, "unsupported image: {m}"),
                ImageError::TooLarge { w, h, frames, limit } => {
                    write!(f, "image too large: {frames} frame(s) of {w}x{h} exceed {limit} bytes")
                }
            }
        }
    }

    impl std::error::Error for ImageError {}

    /// The byte offset of pixel `(x, y)` in an RGBA buffer `w` pixels
    /// wide — **in `usize`** (M92/T92.72, R-g-close-69). It was
    /// `((y * w + x) * 4) as usize` in `u32`, which wraps once a frame
    /// passes 2³⁰ pixels (a 40000 × 40000 GIF frame, which a caller's
    /// limit may now allow): a panic, or a pixel written at the wrong
    /// place. The caller has checked the buffer's size with `byte_len`,
    /// so the offset of a pixel inside it cannot overflow.
    #[inline]
    pub(super) fn px_at(x: u32, y: u32, w: u32) -> usize {
        (y as usize * w as usize + x as usize) * 4
    }

    /// **The least a heap allocation is charged** — M99/T99.25
    /// (R-n-shell-2, Q8 (a)). A GIF's frames are one allocation each, and
    /// an allocator hands out no less than a minimum chunk (32 B on glibc
    /// for any request up to 24 B), so a 1 × 1 frame's 4 bytes of pixels
    /// hold 32 at the least. The limit is stated on requested bytes; this
    /// constant is the rounding a decode charges on top of them, per frame.
    pub const ALLOC_MIN: usize = 32;

    /// The bytes a vector of `len` elements of `elem` bytes, with capacity
    /// `cap`, holds once one more is pushed: its capacity's worth, or, when
    /// the push doubles it, the old buffer and the new one together, both
    /// live while the elements move (the standard vector grows to twice the old
    /// capacity, and to at least four elements of this size).
    fn vec_peak(len: usize, cap: usize, elem: usize) -> usize {
        if len < cap {
            cap.saturating_mul(elem)
        } else {
            cap.saturating_add(cap.saturating_mul(2).max(4)).saturating_mul(elem)
        }
    }

    /// Whether `frames` RGBA frames of `w × h` exceed `limit` bytes.
    fn too_large(w: u32, h: u32, frames: usize, limit: usize) -> bool {
        (w as usize).saturating_mul(h as usize).saturating_mul(4).saturating_mul(frames) > limit
    }

    /// Decode a PNG to one RGBA8 frame.
    ///
    /// Palette, grey and 16-bit images are normalised to eight bits a
    /// channel (`png::Transformations::normalize_to_color8`), then grey,
    /// grey-alpha and RGB are widened to RGBA with an opaque alpha. An
    /// animated PNG decodes to its default image only.
    ///
    /// **At most `limit` bytes of pixels, at the peak** (M92/T92.71): one
    /// buffer of the RGBA size, which the decoder fills with its own rows
    /// and which is widened to RGBA in place, from the back, so a narrower
    /// source never holds a second copy. Past `limit` the answer is
    /// [`ImageError::TooLarge`] and nothing of that size is allocated.
    pub fn decode_png(bytes: &[u8], limit: usize) -> Result<DecodedImage, ImageError> {
        let mal = |e: png::DecodingError| ImageError::Malformed(e.to_string());
        let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
        dec.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = dec.read_info().map_err(mal)?;
        let (w, h) = {
            let i = reader.info();
            (i.width, i.height)
        };
        let big = ImageError::TooLarge { w, h, frames: 1, limit };
        if too_large(w, h, 1, limit) {
            return Err(big);
        }
        let n = w as usize * h as usize;
        let size = reader.output_buffer_size().ok_or(big.clone())?;
        // One buffer, the larger of the decoder's rows and the RGBA frame.
        let mut buf = vec![0; size.max(n * 4)];
        if buf.len() > limit {
            return Err(big);
        }
        let out = reader.next_frame(&mut buf[..size]).map_err(mal)?;
        if out.bit_depth != png::BitDepth::Eight {
            return Err(ImageError::Unsupported("a bit depth other than 8 after normalisation"));
        }
        let channels = match out.color_type {
            png::ColorType::Rgba => 4,
            png::ColorType::Rgb => 3,
            png::ColorType::GrayscaleAlpha => 2,
            png::ColorType::Grayscale => 1,
            png::ColorType::Indexed => {
                return Err(ImageError::Unsupported("an indexed image after normalisation"))
            }
        };
        if out.buffer_size() != n * channels {
            return Err(ImageError::Malformed(format!("{} bytes of pixels for {w}x{h}", out.buffer_size())));
        }
        // Widened in place from the last pixel back: pixel `i`'s RGBA
        // ends at or after its source's end, so no source byte is written
        // before it is read.
        for i in (0..n).rev() {
            let s = i * channels;
            let px = match channels {
                3 => [buf[s], buf[s + 1], buf[s + 2], 255],
                2 => [buf[s], buf[s], buf[s], buf[s + 1]],
                1 => [buf[s], buf[s], buf[s], 255],
                _ => break,
            };
            buf[i * 4..i * 4 + 4].copy_from_slice(&px);
        }
        buf.truncate(n * 4);
        Ok(DecodedImage { w, h, frames: vec![buf], delays_ms: vec![0] })
    }

    /// Decode a GIF to every frame, **composited** to the logical
    /// screen's size.
    ///
    /// The canvas starts transparent. Each frame is drawn over it at its
    /// offset, skipping its transparent index, and the canvas is copied
    /// out as that frame's picture; then the frame's disposal is applied
    /// before the next is drawn: `Keep` (and the unspecified `Any`)
    /// leaves it, `Background` clears the frame's rect to transparent,
    /// `Previous` restores the canvas as it was before the frame. A frame
    /// partly outside the screen is clipped to it.
    ///
    /// **At most `limit` bytes, at the peak** (M92/T92.71): the frames
    /// answered, the canvas they are composited on, the copy a `Previous`
    /// disposal keeps, and the decoder's own buffer for the frame it reads,
    /// which `gif` is told it may make only as large as what is left. A
    /// frame over it answers [`ImageError::TooLarge`] with that frame's
    /// size (M91/R-l-39). **And what holds the frames** (M99/T99.25,
    /// R-n-shell-2): each frame is charged at least [`ALLOC_MIN`] bytes,
    /// and the answer's two vectors are charged their capacities, both
    /// buffers of a doubling while it moves; a GIF of many tiny frames
    /// went 1.99× over a 16 MiB limit counting pixels alone. **And the
    /// buffers a larger frame left** (M100/T100.27, R-o-shell-1): the read
    /// buffer and `gif`'s index buffer keep the largest frame's capacity,
    /// so each later frame is charged at that size; a full-screen frame
    /// then a 1 × 1 one held 1.31× its limit. The limit
    /// bounds requested bytes; what the allocator rounds them to past
    /// `ALLOC_MIN`, and the decoder's own tables (about 37 KB, measured in
    /// `tests/image_decode.rs`), are not in it.
    pub fn decode_gif(bytes: &[u8], limit: usize) -> Result<DecodedImage, ImageError> {
        let mal = |e: gif::DecodingError| ImageError::Malformed(e.to_string());
        let mut opts = gif::DecodeOptions::new();
        opts.set_color_output(gif::ColorOutput::RGBA);
        // **One limit, the caller's** (M91/R-l-39). `gif` caps each
        // frame's buffer on its own, at 50 MB unless told otherwise, so a
        // well-formed 3700 x 3700 frame was refused as `Malformed` far
        // under the limit. It is told what is left once the canvas is
        // held (M92/T92.71), so its buffer is inside the peak.
        // The logical screen's size, from the header (bytes 6 to 9, little
        // endian), so the limit can be set before the decoder reads it; a
        // header too short is the decoder's error to report.
        let side = |at: usize| bytes.get(at..at + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) as usize);
        let canvas_bytes = side(6).saturating_mul(side(8)).saturating_mul(4);
        opts.set_memory_limit(match core::num::NonZeroU64::new(limit.saturating_sub(canvas_bytes) as u64) {
            Some(n) => gif::MemoryLimit::Bytes(n),
            None => gif::MemoryLimit::Bytes(core::num::NonZeroU64::MIN),
        });
        let mut dec = opts.read_info(bytes).map_err(mal)?;
        let (w, h) = (dec.width() as u32, dec.height() as u32);
        if w == 0 || h == 0 {
            return Err(ImageError::Malformed(format!("a {w}x{h} logical screen")));
        }
        // The canvas is one frame's worth, and is asked for before any
        // frame is read: check it first, as `decode_png` does. A few
        // dozen bytes naming a 65535 x 65535 screen asked for 17 GB here
        // (M91/T91.5, R-shell-raster-3).
        if too_large(w, h, 1, limit) {
            return Err(ImageError::TooLarge { w, h, frames: 1, limit });
        }
        // Both sizes are refused before anything is indexed if their bytes
        // do not fit a `usize` (M92/T92.72, R-g-close-69), so every offset
        // `px_at` computes inside them fits one too.
        let Some(n) = super::byte_len(w, h) else {
            return Err(ImageError::TooLarge { w, h, frames: 1, limit });
        };
        let mut canvas = vec![0u8; n];
        let mut frames: Vec<Vec<u8>> = Vec::new();
        let mut delays_ms: Vec<u32> = Vec::new();
        // The decoder's frame is read into this, one buffer reused, after
        // the frame's size is known and checked against what is left
        // (M92/T92.71): the decoder's own frame read allocated the frame's buffer
        // before anything here could ask whether it fit.
        let mut scratch: Vec<u8> = Vec::new();
        // The largest frame read so far, in RGBA bytes: `scratch` keeps its
        // capacity and the decoder keeps its index buffer at that frame's
        // size (M100/T100.27), so a later, smaller frame is charged for it.
        let mut widest = 0usize;
        loop {
            let (fx, fy, fw, fh, dispose, delay) = match dec.next_frame_info() {
                Ok(Some(f)) => (f.left as u32, f.top as u32, f.width as u32, f.height as u32, f.dispose, f.delay),
                Ok(None) => break,
                // The decoder's refusal of a frame's buffer is a size
                // limit, not a broken file, and it names the frame's own
                // size (`gif` 0.14 answers `OutOfMemory` for a buffer
                // over its limit, and `MemoryLimit` for the LZW one).
                Err(gif::DecodingError::OutOfMemory | gif::DecodingError::MemoryLimit) => {
                    let (fw, fh) = dec.current_frame_info().map_or((w, h), |f| (f.width as u32, f.height as u32));
                    return Err(ImageError::TooLarge { w: fw, h: fh, frames: 1, limit });
                }
                Err(e) => return Err(mal(e)),
            };
            // ANCHOR: composite
            // Held once this frame is read: the frames answered, the
            // canvas, the frame's own buffer and the decoder's buffer of
            // its palette indices (a byte a pixel), the frame about to be
            // answered and, for `Previous`, the canvas's copy. **The two
            // buffers are charged at the largest frame read so far**, not
            // this one (M100/T100.27, R-o-shell-1): both keep their
            // capacity, so a full-screen frame and then a 1 x 1 one held
            // about 1.31 times the limit the charge accepted.
            let Some(frame_rgba) = super::byte_len(fw, fh) else {
                return Err(ImageError::TooLarge { w: fw, h: fh, frames: 1, limit });
            };
            // `scratch.capacity()` only past a larger frame (K100.27's
            // written response, `docs/results-costs-m100.md`): a `Vec`'s
            // least allocation is 8 bytes, so counting it always charged a
            // uniform 1 x 1 GIF 5 B more than it holds of frames.
            let kept = if frame_rgba < widest { widest.max(scratch.capacity()) } else { frame_rgba };
            let frame_bytes = kept.saturating_add(kept / 4);
            if frame_bytes.saturating_add(n) > limit {
                return Err(ImageError::TooLarge { w: fw, h: fh, frames: 1, limit });
            }
            let previous = dispose == gif::DisposalMethod::Previous;
            // The frames answered and this one, each at least `ALLOC_MIN`;
            // the canvas and a `Previous` copy; the frame's own buffers;
            // and the answer's vectors once this frame is pushed.
            let held = n
                .max(ALLOC_MIN)
                .saturating_mul(frames.len() + 1)
                .saturating_add(n.saturating_mul(1 + usize::from(previous)))
                .saturating_add(frame_bytes)
                .saturating_add(vec_peak(frames.len(), frames.capacity(), core::mem::size_of::<Vec<u8>>()))
                .saturating_add(vec_peak(delays_ms.len(), delays_ms.capacity(), core::mem::size_of::<u32>()));
            if held > limit {
                return Err(ImageError::TooLarge { w, h, frames: frames.len() + 1, limit });
            }
            widest = widest.max(kept);
            scratch.resize(dec.buffer_size(), 0);
            dec.read_into_buffer(&mut scratch).map_err(mal)?;
            let saved = previous.then(|| canvas.clone());
            if scratch.len() < frame_rgba {
                return Err(ImageError::Malformed(format!(
                    "a frame of {} bytes for {fw}x{fh}",
                    scratch.len()
                )));
            }
            let visible = |x: u32, y: u32| x < w && y < h;
            for y in 0..fh {
                for x in 0..fw {
                    let (cx, cy) = (fx + x, fy + y);
                    let s = px_at(x, y, fw);
                    if visible(cx, cy) && scratch[s + 3] != 0 {
                        let d = px_at(cx, cy, w);
                        canvas[d..d + 4].copy_from_slice(&scratch[s..s + 4]);
                    }
                }
            }
            frames.push(canvas.clone());
            delays_ms.push(delay as u32 * 10);
            match dispose {
                gif::DisposalMethod::Background => {
                    for y in fy..(fy + fh).min(h) {
                        for x in fx..(fx + fw).min(w) {
                            let d = px_at(x, y, w);
                            canvas[d..d + 4].fill(0);
                        }
                    }
                }
                gif::DisposalMethod::Previous => canvas = saved.unwrap_or(canvas),
                gif::DisposalMethod::Keep | gif::DisposalMethod::Any => {}
            }
            // ANCHOR_END: composite
        }
        if frames.is_empty() {
            return Err(ImageError::Malformed("a GIF with no frames".into()));
        }
        Ok(DecodedImage { w, h, frames, delays_ms })
    }
}

/// M92/T92.72 (R-g-close-69): a pixel's offset past 2³⁰ pixels. The
/// whole decode that reaches it needs a frame of more than 4 GiB, which a
/// test cannot hold, so the arithmetic is held here: the last pixel of a
/// 40000 × 40000 frame (GIF sides go to 65,535) is at byte 6,399,999,996,
/// which the `u32` form wrapped to 2,105,032,700.
#[cfg(all(test, feature = "image"))]
mod offsets {
    #[test]
    fn a_pixel_offset_past_two_to_the_thirty_does_not_wrap() {
        let (x, y, w) = (39_999u32, 39_999u32, 40_000u32);
        let got = super::decode::px_at(x, y, w);
        let wrapped = (y.wrapping_mul(w).wrapping_add(x)).wrapping_mul(4) as usize;
        println!("pixel ({x}, {y}) of a {w}-wide frame: byte {got}, the u32 form's {wrapped}");
        assert_eq!(got, 6_399_999_996usize, "the offset wrapped");
        assert_ne!(got, wrapped, "setup: the u32 form does not wrap here");
        assert_eq!(super::byte_len(w, w), Some(6_400_000_000), "setup: the frame's bytes fit a usize");
    }
}
