//! **The text-paint seam, held by its second implementation** —
//! M92/T92.16 (R-g-trait-3, R-g-text-4; `docs/seams-decision.md` §5; rule
//! 4 of `docs/plan-goal-fixes-d06e7bec.md` §1).
//!
//! Every test here draws text with a painter over the core's `BakedFace`
//! and nothing of fontdue: this package asks the shell for `session`
//! alone. What they hold:
//!
//! - the canvas draws through `TextPaint` whatever implements it, and the
//!   coverage on the canvas is the face's own bytes;
//! - a painter of the measurer's face draws inside the measured box, and
//!   the check can see a painter of another face leave it (the review's
//!   showing for R-g-trait-3, kept as the control);
//! - a painter whose face changes says so through `generation`, and the
//!   canvas drops what it kept — through a forwarding wrapper too;
//! - a session measures and a canvas draws from one fonts object;
//! - a wrapper backend forwards the fonts it is told to draw with.

use std::sync::Arc;
use std::time::Instant;

use embedded::face::FACE;
use fulgurite::cx::TextMeasure;
use fulgurite::display::{Color, DisplayList, Scene};
use fulgurite::font::BakedFace;
use fulgurite::style::TextAlign;
use fulgurite::text::{GlyphKey, Placement, TextPaint};
use fulgurite::{Renderer, Size};
use fulgurite_shell::backend::{Backend, Frame};
use fulgurite_shell::fonts::Fonts;
use fulgurite_shell::session::{Crashing, FrameSource, Local, Offscreen, Screen, Session};
use fulgurite_shell::shader::ShaderTable;
use fulgurite_shell::software::Canvas;
use text_paint::{BakedFonts, BakedPaint, Faces};

const WHITE: Color = Color(255, 255, 255, 255);
const BLACK: Color = Color(0, 0, 0, 255);
const PX: f32 = 16.0;

/// The fixture's face, the same face 3 px lower, and the same face
/// claiming to be baked at 8 px, so that at 16 px every advance doubles.
fn faces() -> Arc<Faces> {
    let lower = BakedFace { ascent: FACE.ascent + 3.0, ..FACE };
    let wide = BakedFace { px: 8.0, line_height: FACE.line_height / 2.0, ascent: FACE.ascent / 2.0, ..FACE };
    Faces::new(vec![FACE, lower, wide])
}

fn measure(face: BakedFace, text: &str, max_w: f32) -> Size {
    let mut f = face;
    f.measure(text, PX, max_w)
}

/// The box of everything not white on `c`: `[x0, y0, x1, y1]`, and the
/// count of such pixels.
fn ink(c: &Canvas) -> ([u32; 4], usize) {
    let (mut b, mut n) = ([u32::MAX, u32::MAX, 0, 0], 0);
    for y in 0..c.height {
        for x in 0..c.width {
            let i = ((y * c.width + x) * 4) as usize;
            if c.pixels[i..i + 3] != [255, 255, 255] {
                b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
                n += 1;
            }
        }
    }
    (b, n)
}

fn differing(a: &[u8], b: &[u8]) -> usize {
    assert_eq!(a.len(), b.len(), "setup: canvases of different sizes");
    a.chunks_exact(4).zip(b.chunks_exact(4)).filter(|(p, q)| p != q).count()
}

/// `text` drawn at (10, 10) in `rect_size`, through a painter of `paint`.
fn draw(paint: Box<dyn TextPaint + Send + Sync>, text: &str, rect_size: Size) -> Canvas {
    let mut c = Canvas::with_painter(480, 200, paint);
    let mut l = DisplayList::new();
    l.text([10.0, 10.0, 10.0 + rect_size.w, 10.0 + rect_size.h], text, PX, BLACK);
    c.clear(WHITE);
    c.render_scene(Scene::whole(&l, 480, 200));
    c
}

/// **A painter of the measurer's face draws inside the measured box, and
/// the canvas draws it** — the seam's first claim, on a line and on a
/// paragraph that wraps.
///
/// A run is clipped to its rect, so "inside the box" is not read off one
/// frame: the run is drawn in the box it measured and again in a box far
/// larger, at the measured width so it wraps the same, and the two frames
/// must be the same pixels. Then the ink's own box is printed against the
/// measured one.
///
/// **The control is R-g-trait-3's showing**: the same text painted by a
/// face whose advances are twice the measurer's leaves the measured box,
/// which is what "by convention only" cost. The fonts object hands out
/// both sides from one face so it cannot happen by accident; this arm
/// says the check would see it.
#[test]
fn a_baked_face_draws_inside_the_box_it_measured() {
    let cases = [("Hello, baked face", f32::INFINITY), ("the quick brown fox jumps over the lazy dog", 120.0)];
    for (text, max_w) in cases {
        let f = faces();
        let size = measure(FACE, text, max_w);
        let lines = (size.h / FACE.line_height).round() as u32;
        let boxed = draw(Box::new(BakedPaint::new(f.clone())), text, size);
        let loose = draw(Box::new(BakedPaint::new(f.clone())), text, Size { w: size.w, h: 180.0 });
        let (b, n) = ink(&boxed);
        let clipped = differing(&boxed.pixels, &loose.pixels);
        println!(
            "baked face, {text:?} at {max_w}: measured {}x{} ({lines} lines); ink box x {}..{} y {}..{} ({n} px); \
             {clipped} px differ from the same run in a box 180 px tall (bound 0)",
            size.w, size.h, b[0], b[2], b[1], b[3]
        );
        assert!(n > 100, "setup: the run drew {n} px of ink");
        assert_eq!(clipped, 0, "the measured box clipped the run it was measured for");
        assert!(b[2] as f32 <= 10.0 + size.w && b[3] as f32 <= 10.0 + size.h, "ink outside the measured box");
        if max_w.is_finite() {
            assert!(lines >= 2, "setup: the paragraph did not wrap at {max_w} px");
            assert!((b[3] - b[1]) as f32 > FACE.line_height * (lines - 1) as f32, "the wrapped run was drawn on fewer lines than it measured");
        }

        // The control: another face's painter, in the box this face measured.
        f.select(2);
        let other = draw(Box::new(BakedPaint::new(f.clone())), text, Size { w: 460.0, h: 180.0 });
        let (ob, on) = ink(&other);
        let over = ob[2] as f32 - (10.0 + size.w);
        println!("  painted by a face of twice the advance: ink reaches x {} ({on} px), {over:+} px past the measured box", ob[2]);
        if !max_w.is_finite() {
            assert!(over > 4.0, "setup: a painter of another face stayed inside this face's box, so the check sees nothing");
        }
    }
}

/// **The coverage on the canvas is the face's own** — one glyph, black on
/// white, read back pixel by pixel against the baked bitmap at the place
/// the painter put it: ink exactly where the coverage is non-zero, and
/// black where it is full.
#[test]
fn the_canvas_draws_the_baked_coverage_byte_for_byte() {
    let f = faces();
    let mut p = BakedPaint::new(f.clone());
    let (placed, _) = p.place("A", PX, 400.0, 0, fulgurite::style::TextLook::START, f32::INFINITY);
    assert_eq!(placed.len(), 1, "setup: 'A' placed {} glyphs", placed.len());
    let at = placed[0];
    let g = FACE.glyph('A').expect("the face has an A");
    let cov = FACE.coverage(g);
    let c = draw(Box::new(BakedPaint::new(f)), "A", Size { w: 100.0, h: 40.0 });
    let pen = fulgurite::text::pen_of(10.0 + at.x, &at);
    let (x0, y0) = (pen.x as u32, (10.0 + at.y).round() as u32);
    let (mut wrong, mut full, mut inked) = (0, 0, 0);
    for row in 0..g.h as u32 {
        for col in 0..g.w as u32 {
            let v = cov[(row * g.w as u32 + col) as usize];
            let i = (((y0 + row) * c.width + x0 + col) * 4) as usize;
            let px = &c.pixels[i..i + 3];
            inked += usize::from(v != 0);
            full += usize::from(v == 255);
            if (v != 0) != (px != [255, 255, 255]) || (v == 255 && px != [0, 0, 0]) {
                wrong += 1;
            }
        }
    }
    let (_, n) = ink(&c);
    println!(
        "'A' at ({x0}, {y0}), {}x{}: {inked} texels of coverage, {full} full; {n} px of ink on the canvas; {wrong} disagree (bound 0)",
        g.w, g.h
    );
    assert!(inked > 20 && full > 0, "setup: the glyph has {inked} texels of coverage, {full} full");
    assert_eq!(n, inked, "the canvas holds {n} px of ink for {inked} texels of coverage");
    assert_eq!(wrong, 0, "the canvas's pixels are not the face's coverage");
}

/// A painter that forwards to another: the likely second implementor
/// outside this workspace, and the reason every method of `TextPaint` is
/// required.
struct Forward<P>(P);

impl<P: TextPaint> TextPaint for Forward<P> {
    fn place(&mut self, text: &str, px: f32, weight: f32, line_height: u8, look: fulgurite::style::TextLook, max_w: f32) -> (&[Placement], Size) {
        self.0.place(text, px, weight, line_height, look, max_w)
    }
    fn coverage(&self, key: GlyphKey, f: &mut dyn FnMut(u32, u32, &[u8])) {
        self.0.coverage(key, f)
    }
    fn generation(&self) -> u32 {
        self.0.generation()
    }
}

/// **A painter whose face changes says so, and the canvas drops what it
/// kept** — `TextPaint::generation`, through a forwarding wrapper.
///
/// The canvas keeps each run's placements and each glyph's coverage
/// across frames. One canvas draws a frame, the face under its painter
/// becomes the same face 3 px lower, and it draws the same list again:
/// the second frame must be a fresh canvas's over the lower face, and
/// must differ from the first.
///
/// *Injection:* `Forward::generation` answers a constant. The canvas then
/// finds the run among the ones it kept and draws the old face's frame.
#[test]
fn a_painter_that_changes_face_says_so_through_a_wrapper() {
    let f = faces();
    let text = "kept across frames, until the face changes";
    let mut l = DisplayList::new();
    l.text([10.0, 10.0, 470.0, 60.0], text, PX, BLACK);
    let frame = |c: &mut Canvas| {
        c.clear(WHITE);
        c.render_scene(Scene::whole(&l, 480, 200));
        c.pixels.clone()
    };
    let mut c = Canvas::with_painter(480, 200, Box::new(Forward(BakedPaint::new(f.clone()))));
    let first = frame(&mut c);
    let again = frame(&mut c);
    let kept = c.kept_run_stats();
    assert_eq!(differing(&first, &again), 0, "setup: two frames of one face differ");
    assert!(kept.hits >= 1, "setup: the second frame found no kept run ({kept:?})");

    f.select(1);
    let after = frame(&mut c);
    let fresh = frame(&mut Canvas::with_painter(480, 200, Box::new(BakedPaint::new(f.clone()))));
    let (moved, stale) = (differing(&first, &after), differing(&after, &fresh));
    println!(
        "face changed under a kept run: {moved} px moved from the first frame (setup > 0); {stale} px differ from a fresh \
         canvas over the new face (bound 0); runs laid out {} (want 2: once per face)",
        c.kept_run_stats().misses
    );
    assert!(differing(&first, &fresh) > 0, "setup: the two faces draw the same frame");
    assert_eq!(stale, 0, "the canvas drew what it kept from the old face: its painter's generation did not reach it");
    assert_eq!(c.kept_run_stats().misses, 2, "the run was not laid out again for the new face");
}

/// **A wrapper forwards the alignment** — M63/T63.3, rule 6 of
/// `docs/plan-goal-fixes-d06e7bec.md` §1 for the byte `TextPaint::place`
/// gained: the seam's second implementation, over a baked face, aligns each
/// line itself (`BakedFace::place`), and a forwarding wrapper must hand it
/// on. Two lines in a 300 px box, `End`: through the wrapper the canvas
/// paints what it paints with the painter alone, and that frame's ink ends
/// within a pixel of the box, so neither side can agree by both dropping it.
///
/// *Injection:* `Forward::place` handing on `Start`: "the wrapper dropped
/// the alignment: 1180 px differ".
#[test]
fn a_wrapper_forwards_the_alignment() {
    let f = faces();
    let rect = [10.0, 10.0, 310.0, 80.0];
    let mut l = DisplayList::new();
    l.text_spaced(rect, "one\ntwo three", PX, 400.0, 0, TextAlign::End, BLACK);
    let frame = |c: &mut Canvas| {
        c.clear(WHITE);
        c.render_scene(Scene::whole(&l, 480, 200));
        c.pixels.clone()
    };
    let direct = frame(&mut Canvas::with_painter(480, 200, Box::new(BakedPaint::new(f.clone()))));
    let wrapped = frame(&mut Canvas::with_painter(480, 200, Box::new(Forward(BakedPaint::new(f.clone())))));
    let right = (0..480u32)
        .filter(|&x| (0..200u32).any(|y| direct[((y * 480 + x) * 4) as usize] != 255))
        .max()
        .map_or(0.0, |x| x as f32 + 1.0);
    let differ = differing(&direct, &wrapped);
    println!("End in a box ending at {}: the painter's ink ends at {right} (setup: within 1 px); wrapped differs by {differ} px (bound 0)", rect[2]);
    assert!((rect[2] - right).abs() <= 1.0, "setup: the baked face did not align the run: its ink ends at {right}");
    assert_eq!(differ, 0, "the wrapper dropped the alignment: {differ} px differ");
}

mod app {
    use fulgurite::{App as DeriveApp, StaticTree};
    use fulgurite_widgets::ops::Label;

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    pub struct Ui {
        #[widget_id("label")]
        pub label: Label<String>,
    }

    #[derive(DeriveApp, Default)]
    pub struct Demo {
        #[tree]
        pub ui: Ui,
    }
}

const W: u32 = 360;
const H: u32 = 80;
const TEXT: &str = "one face measures and paints";

fn session() -> Local<app::Demo, Crashing> {
    use fulgurite::style::{Patch, Rule, Selector};
    let program = fulgurite_shell::program::application(|| {
        let mut a = app::Demo::default();
        a.ui.label.set(TEXT.to_owned());
        a
    })
    .size(W, H)
    .page(WHITE)
    .style(|_: &app::Demo| vec![Rule::new(Selector::Id("label"), Patch::new().font_size(PX))]);
    Local::from_program(program, Crashing)
}

fn label(s: &Local<app::Demo, Crashing>) -> [f32; 4] {
    let i = fulgurite::style::index_of_wid(<app::Ui as fulgurite::Widget>::SUB_TABLE, "label").expect("#label");
    let st = &s.host.states[i];
    [st.pos.x, st.pos.y, st.size.w, st.size.h]
}

/// **A session measures and a canvas draws from one fonts object, with no
/// fontdue** — the seam end to end: `Session::set_fonts` takes the baked
/// fonts, `Offscreen::new` takes the same object, and the label's box is
/// the face's measure with the face's ink inside it.
#[test]
fn a_session_and_its_canvas_share_one_baked_fonts_object() {
    let fonts: Arc<dyn Fonts> = Arc::new(BakedFonts(faces()));
    let mut s = session();
    s.frame(0.0, W, H);
    let unlent = label(&s)[2];
    s.set_fonts(Some(fonts.clone()));
    let mut screen = Offscreen::new(W, H, Some(&*fonts));
    assert!(screen.canvas.has_font(), "setup: the canvas took no painter from the fonts");
    s.frame(0.0, W, H);
    screen.present(&mut s, WHITE);
    let want = measure(FACE, TEXT, f32::INFINITY);
    let b = label(&s);
    let (i, n) = ink(&screen.canvas);
    println!(
        "#label {unlent} px wide before the fonts were lent, {} after (the baked face measures {}); ink x {}..{} y {}..{} \
         ({n} px) in a box x {}..{} y {}..{}; the session says: {}",
        b[2],
        want.w,
        i[0],
        i[2],
        i[1],
        i[3],
        b[0],
        b[0] + b[2],
        b[1],
        b[1] + b[3],
        fonts.describe()
    );
    assert!((unlent - want.w).abs() > 2.0, "setup: the unlent session already measured as the baked face does");
    assert!((b[2] - want.w).abs() <= 0.01, "the session did not measure with the fonts it was lent");
    assert!(n > 200, "setup: the frame drew {n} px of ink");
    assert!(
        i[0] as f32 >= b[0] && i[2] as f32 <= b[0] + b[2] && i[1] as f32 >= b[1] && i[3] as f32 <= b[1] + b[3],
        "the canvas drew outside the box the session measured"
    );
}

/// A backend over a headless canvas: what the window crate's software
/// backend does, minus the window.
struct Headless(Offscreen);

impl Backend for Headless {
    fn resize(&mut self, width: u32, height: u32) -> bool {
        let changed = (self.0.canvas.width, self.0.canvas.height) != (width, height);
        self.0.canvas.resize(width, height);
        changed
    }
    fn present(&mut self, src: &mut dyn FrameSource, page: Color, _start: Instant) -> Frame {
        self.0.present(src, page);
        Frame::default()
    }
    fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        None
    }
    fn set_images(&mut self, _images: Box<dyn fulgurite::ImageSource>) {}
    fn take_images(&mut self) -> Option<Box<dyn fulgurite::ImageSource>> {
        None
    }
    fn invalidate_images(&mut self) {}
    fn set_font(&mut self, fonts: Option<Arc<dyn Fonts>>) {
        self.0.canvas.set_font(fonts.as_deref());
    }
    fn set_shaders(&mut self, _table: ShaderTable<'_>) -> Vec<String> {
        Vec::new()
    }
    fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
        Some((self.0.canvas.width, self.0.canvas.height, &self.0.canvas.pixels))
    }
    fn name(&self) -> &str {
        "headless"
    }
    fn lost(&self) -> bool {
        false
    }
}

/// A backend that wraps another and forwards to it: the shape a
/// consumer's instrumented or filtering backend has.
struct Wrapping<B>(B);

impl<B: Backend> Backend for Wrapping<B> {
    fn resize(&mut self, width: u32, height: u32) -> bool {
        self.0.resize(width, height)
    }
    fn present(&mut self, src: &mut dyn FrameSource, page: Color, start: Instant) -> Frame {
        self.0.present(src, page, start)
    }
    fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        self.0.fetch_rgba()
    }
    fn set_images(&mut self, images: Box<dyn fulgurite::ImageSource>) {
        self.0.set_images(images)
    }
    fn take_images(&mut self) -> Option<Box<dyn fulgurite::ImageSource>> {
        self.0.take_images()
    }
    fn invalidate_images(&mut self) {
        self.0.invalidate_images()
    }
    fn set_font(&mut self, fonts: Option<Arc<dyn Fonts>>) {
        self.0.set_font(fonts)
    }
    fn set_shaders(&mut self, table: ShaderTable<'_>) -> Vec<String> {
        self.0.set_shaders(table)
    }
    fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
        self.0.frame_rgba()
    }
    fn name(&self) -> &str {
        self.0.name()
    }
    fn lost(&self) -> bool {
        self.0.lost()
    }
}

/// **A wrapper backend forwards the fonts it is told to draw with** —
/// rule 4's injection target. A backend that starts on the block
/// stand-in is told the session's fonts, as the window tells its backend
/// after a swap; its frame must be the one a canvas over those fonts
/// draws, and then, told there are none, the block frame again.
///
/// *Injection:* `Wrapping::set_font` does not forward. The inner backend
/// stays on blocks and the frame differs from the reference by every
/// glyph: required or not, a wrapper's method is only right if it
/// forwards, which is what this holds.
#[test]
fn a_wrapper_backend_forwards_the_fonts_it_is_told() {
    let fonts: Arc<dyn Fonts> = Arc::new(BakedFonts(faces()));
    let mut s = session();
    s.set_fonts(Some(fonts.clone()));
    let frame = |b: &mut dyn Backend, s: &mut Local<app::Demo, Crashing>| {
        s.repaint_all();
        s.frame(0.0, W, H);
        b.present(s, WHITE, Instant::now());
        b.frame_rgba().expect("a headless backend has its frame").2.to_vec()
    };
    let mut backend = Wrapping(Headless(Offscreen::new(W, H, None)));
    let blocks = frame(&mut backend, &mut s);
    let reference = frame(&mut Headless(Offscreen::new(W, H, Some(&*fonts))), &mut s);
    assert!(differing(&blocks, &reference) > 100, "setup: the block frame and the face's frame are the same");

    backend.set_font(Some(fonts.clone()));
    let told = frame(&mut backend, &mut s);
    let d = differing(&told, &reference);
    println!(
        "a wrapper told the session's fonts: {d} px differ from a backend built with them (bound 0); the block frame differs by {}",
        differing(&blocks, &reference)
    );
    assert_eq!(d, 0, "the wrapper did not pass the fonts on: its frame is not the face's");

    backend.set_font(None);
    let none = frame(&mut backend, &mut s);
    assert_eq!(differing(&none, &blocks), 0, "told there is no face, the wrapper's backend did not go back to blocks");
}

/// A backend whose `lost` answers as it was built: `(inner, lost)`. What
/// the forwarding test below wraps. It held `vsync` too until
/// R-g-close-66 removed the vsync method: pacing trusts no backend's claim
/// to wait for the display.
struct Answering(Headless, bool);
impl Backend for Answering {
    fn resize(&mut self, width: u32, height: u32) -> bool {
        self.0.resize(width, height)
    }
    fn present(&mut self, src: &mut dyn FrameSource, page: Color, start: Instant) -> Frame {
        self.0.present(src, page, start)
    }
    fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        self.0.fetch_rgba()
    }
    fn set_images(&mut self, images: Box<dyn fulgurite::ImageSource>) {
        self.0.set_images(images)
    }
    fn take_images(&mut self) -> Option<Box<dyn fulgurite::ImageSource>> {
        self.0.take_images()
    }
    fn invalidate_images(&mut self) {
        self.0.invalidate_images()
    }
    fn set_font(&mut self, fonts: Option<Arc<dyn Fonts>>) {
        self.0.set_font(fonts)
    }
    fn set_shaders(&mut self, table: ShaderTable<'_>) -> Vec<String> {
        self.0.set_shaders(table)
    }
    fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
        self.0.frame_rgba()
    }
    fn name(&self) -> &str {
        "answering"
    }
    fn lost(&self) -> bool {
        self.1
    }
}

/// **A wrapper backend forwards whether its device is lost** — M92/T92.80
/// (R-g-gpu-2), rule 4. The window asks every backend after a present and
/// moves each that answers `true` to the software canvas: a wrapper that
/// answered for itself around a GPU backend would keep its window on a
/// dead device, presenting nothing, for the rest of the run.
///
/// *Injection:* `Wrapping::lost` answering `false` -- "the wrapper said
/// false where the backend it wraps said true".
#[test]
fn a_wrapper_backend_forwards_its_loss() {
    for inner in [true, false] {
        let w = Wrapping(Answering(Headless(Offscreen::new(8, 8, None)), inner));
        println!("inner lost {inner}: the wrapper says {}", w.lost());
        assert_eq!(w.lost(), inner, "the wrapper said {} where the backend it wraps said {inner}", w.lost());
    }
}
