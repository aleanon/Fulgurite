//! **A baked face, painted** — the text-paint seam's second
//! implementation (M92/T92.16, `docs/seams-decision.md` §5).
//!
//! The core's `TextPaint` is the two calls a renderer makes of a font:
//! place a run, and give one glyph's coverage. The shell's fontdue stack
//! implements it. This implements it over a [`BakedFace`] — advances and
//! coverage in `const` data, no font library — so the software canvas and
//! a session draw and measure text with nothing of fontdue linked.
//!
//! **The placer is the core's** (`BakedFace::place`, promoted from here by
//! T92.42). What stays here is what needs an allocator: `TextPaint` lends
//! a run's placements as a slice, so this painter collects them in a
//! `Vec`, which the core's leaf tier cannot.
//!
//! **It reuses the face's line breaking**: the placer shapes the run
//! through `BakedFace::shape`, the measurer's own method, and places one
//! glyph per cluster it reports. Measure and paint cannot break a line
//! differently, because one function breaks it.
//!
//! **One size, scaled.** A baked face holds coverage at the size it was
//! baked at. A run at another size is placed at that size's advances and
//! drawn from the baked bitmap scaled to the nearest source pixel, by the
//! face's own rule (`BakedFace::sample_scaled`), as a device draws it.
#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use fulgurite::cx::{GlyphSink, TextMeasure};
use fulgurite::font::BakedFace;
use fulgurite::text::{GlyphKey, Placement, TextPaint};
use fulgurite::Size;
use fulgurite_shell::fonts::{Fonts, Shaping};

/// The faces a [`BakedPaint`] may draw with, and which one it does now.
///
/// Shared between a fonts object and the painters it handed out, so a
/// test can change the face under a renderer that is already drawing:
/// what `TextPaint::generation` exists to report.
pub struct Faces {
    faces: Vec<BakedFace>,
    /// Which of `faces`; the generation a painter reports is this + 1.
    current: AtomicU32,
}

impl Faces {
    pub fn new(faces: Vec<BakedFace>) -> Arc<Self> {
        assert!(!faces.is_empty(), "a painter needs a face");
        Arc::new(Faces { faces, current: AtomicU32::new(0) })
    }

    /// Draw with face `i` from the next call on.
    pub fn select(&self, i: u32) {
        assert!((i as usize) < self.faces.len(), "no face {i}");
        self.current.store(i, Ordering::Relaxed);
    }

    pub fn current(&self) -> BakedFace {
        self.faces[self.current.load(Ordering::Relaxed) as usize]
    }
}

/// A [`TextPaint`] over a baked face.
pub struct BakedPaint {
    faces: Arc<Faces>,
    placed: Vec<Placement>,
}

impl BakedPaint {
    pub fn new(faces: Arc<Faces>) -> Self {
        BakedPaint { faces, placed: Vec::new() }
    }
}

impl TextPaint for BakedPaint {
    /// The face's own placer (`BakedFace::place`, in the core since
    /// M92/T92.42), collected: this painter keeps a run because
    /// `TextPaint` lends a slice, which a painter with no allocator
    /// cannot. A device draws the same placements as they arrive
    /// (`fulgurite_device::Band::baked`).
    fn place(&mut self, text: &str, px: f32, weight: f32, line_height: u8, look: fulgurite::style::TextLook, max_w: f32) -> (&[Placement], Size) {
        let face = self.faces.current();
        self.placed.clear();
        let placed = &mut self.placed;
        let size = face.place(text, px, weight, line_height, look.align(), max_w, &mut |p: &Placement| placed.push(*p));
        (&self.placed, size)
    }

    /// Lent straight from the face's blob where that is what is asked
    /// for: 8 bits a pixel at the baked size, which on a device is flash.
    /// At another size or depth the bitmap is built for the call, by the
    /// face's one scaling rule (`BakedFace::sample_scaled`), so it is the
    /// pixels a device draws.
    fn coverage(&self, key: GlyphKey, f: &mut dyn FnMut(u32, u32, &[u8])) {
        let face = self.faces.current();
        if key.face != 0 {
            return;
        }
        let Some(g) = face.glyphs.get(key.index as usize) else { return };
        let px = f32::from_bits(key.px_bits);
        let (w, h) = face.drawn(g, px);
        if face.bpp == 8 && (w, h) == (g.w as u32, g.h as u32) {
            return f(w, h, face.coverage(g));
        }
        let cov: Vec<u8> = (0..h).flat_map(|y| (0..w).map(move |x| face.sample_scaled(g, w, h, x, y))).collect();
        f(w, h, &cov);
    }

    fn generation(&self) -> u32 {
        self.faces.current.load(Ordering::Relaxed) + 1
    }
}

/// A fonts object over baked faces: what a session measures with and a
/// renderer draws with, both from the one face in use — the shell's
/// `Fonts`, implemented without the shell's `fonts`.
pub struct BakedFonts(pub Arc<Faces>);

impl Fonts for BakedFonts {
    /// The face itself is the measurer. **At the face's own scale**: a
    /// baked face is physical pixels at one size, so this fixture's
    /// sessions run at scale 1.
    fn measurer(&self, _scale: f32) -> Box<dyn TextMeasure> {
        Box::new(Measurer { face: self.0.current(), generation: next_generation() })
    }

    fn shaping(&self) -> Shaping {
        Shaping::Basic
    }

    fn describe(&self) -> String {
        let f = self.0.current();
        format!("a baked face, {} glyphs at {} px", f.glyphs.len(), f.px)
    }

    fn painter(&self) -> Box<dyn TextPaint + Send + Sync> {
        Box::new(BakedPaint::new(self.0.clone()))
    }
}

/// Generations for this crate's measurers. From 1 << 30 up: 0 is every
/// stand-in's, and the shell's own measurers count from 1.
static NEXT: AtomicU32 = AtomicU32::new(1 << 30);

fn next_generation() -> u32 {
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// A baked face as a session's measurer: the face, and a generation of
/// its own.
///
/// **The generation is the reason this type exists.** `BakedFace` is a
/// `TextMeasure` already and answers the trait's default generation, 0,
/// which is the block stand-in's too. A session that was measuring with
/// the stand-in and is lent a face answering 0 keeps every box the
/// stand-in measured: the text memos see no new measurer
/// (`TextMeasure::generation`). Found by this fixture's own session test,
/// which measured 224 px where the face says 242. On a device a baked face
/// is the only measurer there ever is, so 0 is right there.
///
/// Every other method forwards, the provided ones included: a wrapper
/// that inherited one would answer for itself and not for the face.
struct Measurer {
    face: BakedFace,
    generation: u32,
}

impl TextMeasure for Measurer {
    fn measure(&mut self, text: &str, size: f32, max_w: f32) -> Size {
        self.face.measure(text, size, max_w)
    }
    fn measure_weighted(&mut self, text: &str, size: f32, weight: f32, max_w: f32) -> Size {
        self.face.measure_weighted(text, size, weight, max_w)
    }
    fn shape(&mut self, text: &str, size: f32, weight: f32, max_w: f32, sink: &mut dyn GlyphSink) -> Size {
        self.face.shape(text, size, weight, max_w, sink)
    }
    fn line_height(&mut self, size: f32) -> f32 {
        self.face.line_height(size)
    }
    fn lines_differ(&mut self, text: &str) -> bool {
        self.face.lines_differ(text)
    }
    fn generation(&self) -> u32 {
        self.generation
    }
    fn outline(&mut self, text: &str, size: f32, weight: f32, sink: &mut dyn fulgurite::cx::PathSink) -> bool {
        self.face.outline(text, size, weight, sink)
    }
}
