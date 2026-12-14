//! **A program's faces reach its session, its canvas and the agent** —
//! M92/T92.10 (`docs/plan-goal-fixes-d06e7bec.md`; R-g-mem-3,
//! R-g-trait-2, R-g-text-1, R-g-mob-3; `docs/seams-decision.md` §4).
//!
//! Until T92.10 nothing on the program path took a face: the session, the
//! window slot, `Offscreen` and the shot path each called
//! `FontStack::system()`, so `application(boot).fonts(..)` did not exist
//! and a program on a machine without the candidate faces drew blocks.
//!
//! **Run inside `scripts/fonts_masked.sh`'s pinned leg**, with the
//! machine's fonts hidden: the pinned face is DejaVu Sans, which is also a
//! system candidate, so on a machine without Noto a host that ignored the
//! supplied stack would still measure DejaVu's advances and pass. Masked,
//! the only alternative to the supplied face is block metrics, on every
//! machine. The script sets `FULGURITE_FONTS_MASKED=1`, and the tests
//! assert the mask when they see it.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use fulgurite::prelude::*;
use fulgurite::style::{Patch, Rule, Selector};
use fulgurite::{Color, TextMeasure};
use fulgurite_shell::fonts::{FaceRef, FontSource, Fonts};
use fulgurite_shell::program::{application, Program};
use fulgurite_shell::session::{Crashing, Local, Offscreen, Screen, Session};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::fonts::Shaping;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_widgets::prelude::*;
use serde_json::Value;

#[path = "fonts/pinned.rs"]
mod pinned;

const W: u32 = 360;
const H: u32 = 80;
const TEXT: &str = "Hamburgefonstiv 0123";
const SIZE: f32 = 20.0;
const PAGE: Color = Color(255, 255, 255, 255);

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Ui {
    #[widget_id("label")]
    label: Label<String>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn program() -> Program<App> {
    application(|| {
        let mut a = App::default();
        a.ui.label.set(TEXT.to_owned());
        a
    })
    .size(W, H)
    .page(PAGE)
    .style(|_: &App| vec![Rule::new(Selector::Id("label"), Patch::new().font_size(SIZE))])
}

fn label(s: &Local<App, Crashing>) -> [f32; 4] {
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "label").expect("#label");
    let st = &s.host.states[i];
    [st.pos.x, st.pos.y, st.size.w, st.size.h]
}

/// Whether the script hid the machine's fonts, asserted when it says so.
fn masked() -> bool {
    let masked = std::env::var("FULGURITE_FONTS_MASKED").as_deref() == Ok("1");
    if masked {
        assert!(FontStack::system().is_none(), "setup: FULGURITE_FONTS_MASKED=1 and a system face was found");
    }
    println!("fonts masked: {masked}; a system face: {}", FontStack::system().is_some());
    masked
}

fn diagnostics(s: &mut Local<App, Crashing>, screen: &mut Offscreen) -> Value {
    let r: Value =
        serde_json::from_str(&s.agent(r#"{"jsonrpc":"2.0","id":1,"method":"app.diagnostics","params":{}}"#, screen))
            .expect("JSON");
    r["result"]["process"]["fonts"].clone()
}

/// Pixels of `a` and `b` that differ.
fn differing(a: &[u8], b: &[u8]) -> usize {
    assert_eq!(a.len(), b.len(), "setup: canvases of different sizes");
    a.chunks_exact(4).zip(b.chunks_exact(4)).filter(|(p, q)| p != q).count()
}

/// **Show 1 and Show 2.** A headless `Program` host given the pinned face
/// lays its label out at that face's width and paints that face's ink.
///
/// *Injections* (`docs/plan-goal-fixes-d06e7bec.md`, T92.10, Show 2):
/// `Local::set_fonts` keeps no measurer — red on width, the label at the
/// block's width; `Offscreen::new` ignores its face — red on ink, with
/// the width still right.
#[test]
fn a_program_given_the_pinned_face_measures_and_paints_with_it() {
    masked();
    let face = fulgurite_shell::fonts::FaceBuffer::new(pinned::bytes().to_vec());
    let source = FontSource::listed(FaceRef::Bytes { bytes: face.clone(), index: 0 }, None);
    let mut s = Local::from_program(program().fonts(source.clone()), Crashing);
    assert_eq!(s.font_source(), source, "setup: the session does not answer its program's source");
    let mut screen = Offscreen::for_session(W, H, &mut s);
    s.frame(0.0, W, H);
    s.frame(0.0, W, H);
    screen.present(&mut s, PAGE);

    // The two measures the label could have: the pinned face's, and the
    // block stand-in's -- which is what a session that kept no stack uses.
    let direct = FontStack::from_bytes(&face, None).expect("the pinned face parses");
    let want = FontMetrics::new(direct.clone()).measure(TEXT, SIZE, f32::INFINITY);
    let block = fulgurite::cx::BlockMetrics.measure(TEXT, SIZE, f32::INFINITY);
    let got = label(&s);
    println!(
        "#label laid out {}x{}; the pinned face measures {}x{}, the block stand-in {}x{} (bound 0.01 px)",
        got[2], got[3], want.w, want.h, block.w, block.h
    );
    assert!((want.w - block.w).abs() > 4.0, "setup: the pinned face and the block measure alike, so nothing can show");
    assert!(
        (got[2] - want.w).abs() <= 0.01,
        "the session did not measure with the face its program supplied: #label is {} px wide, the pinned face makes it {}",
        got[2],
        want.w
    );

    // The ink: the frame's list drawn by a canvas over the pinned face, and
    // by one with no face at all.
    let mut glyphs = Canvas::with_font(W, H, &direct);
    glyphs.clear(PAGE);
    s.host.render(&mut glyphs);
    let mut blocks = Canvas::new(W, H);
    blocks.clear(PAGE);
    s.host.render(&mut blocks);
    let apart = differing(&glyphs.pixels, &blocks.pixels);
    let off = differing(&screen.canvas.pixels, &glyphs.pixels);
    let ink = screen.canvas.pixels.chunks_exact(4).filter(|p| p[..3] != [255, 255, 255]).count();
    println!(
        "ink: {ink} px drawn; vs a pinned-face canvas {off} differing (bound 0); a faceless canvas differs from that \
         one by {apart} px"
    );
    assert!(apart > 100, "setup: glyphs and blocks draw alike, so nothing can show");
    assert!(ink > 100, "setup: the session's canvas drew no text");
    assert_eq!(off, 0, "the session's canvas did not paint with the face its program supplied");

    // And the agent says which face that is.
    let fonts = diagnostics(&mut s, &mut screen);
    println!("app.diagnostics process.fonts: {fonts}");
    assert_eq!(fonts["face"], format!("bytes ({} B)", face.len()));
    assert_eq!(fonts["shaping"], format!("{:?}", Shaping::Basic));
}

/// **Show 3.** A session whose source resolves to no face says so through
/// the agent: `process.fonts.face` is `block`. Until T92.10 it was one
/// stderr line from the window slot, which no drive could read.
///
/// Two arms. A program that names a face file that is not there, on any
/// machine. And, under the mask, a program that says nothing: the system's
/// faces, of which there are none. Unmasked, the second arm instead holds
/// the report to what `FontStack::system` found.
///
/// *Injection:* `Live::process_info` adds no `fonts` — both arms read
/// `null`.
#[test]
fn a_session_with_no_face_reports_the_block_fallback_through_the_agent() {
    let masked = masked();

    let missing = FontSource::listed(FaceRef::file("/nonexistent/fulgurite/no-such-face.ttf"), None);
    let mut s = Local::from_program(program().fonts(missing), Crashing);
    let mut screen = Offscreen::for_session(W, H, &mut s);
    s.frame(0.0, W, H);
    let fonts = diagnostics(&mut s, &mut screen);
    let block = fulgurite::cx::BlockMetrics.measure(TEXT, SIZE, f32::INFINITY);
    println!("a listed face that is not there: process.fonts {fonts}; #label {} px wide (block: {})", label(&s)[2], block.w);
    assert_eq!(fonts["face"], "block", "a session with no face did not say so");
    assert!((label(&s)[2] - block.w).abs() <= 0.01, "setup: a session with no face did not measure with the block");

    let mut s = Local::from_program(program(), Crashing);
    assert_eq!(s.font_source(), FontSource::system(), "setup: a program that says nothing asks for the system's faces");
    let mut screen = Offscreen::for_session(W, H, &mut s);
    s.frame(0.0, W, H);
    let fonts = diagnostics(&mut s, &mut screen);
    println!("no source supplied: process.fonts {fonts}");
    match FontStack::system() {
        None => assert_eq!(fonts["face"], "block", "no system face, and the session did not say so"),
        Some(system) => {
            assert!(!masked);
            assert_eq!(fonts["face"], system.describe(), "the session reports another face than the system's")
        }
    }
}

/// A second implementation of [`Fonts`], outside the shell: a wrapper that
/// counts what it is asked and forwards to the stack it wraps.
struct Counting {
    inner: Arc<FontStack>,
    asked: AtomicU32,
    /// Painters handed out (M92/T92.16).
    painters: AtomicU32,
}

impl Fonts for Counting {
    fn measurer(&self, scale: f32) -> Box<dyn TextMeasure> {
        self.asked.fetch_add(1, Ordering::Relaxed);
        self.inner.measurer(scale)
    }
    fn shaping(&self) -> Shaping {
        self.inner.shaping()
    }
    fn describe(&self) -> String {
        format!("counted: {}", self.inner.describe())
    }
    fn painter(&self) -> Box<dyn fulgurite::text::TextPaint + Send + Sync> {
        self.painters.fetch_add(1, Ordering::Relaxed);
        self.inner.painter()
    }
}

/// **Rule 4: the seam has a second implementation, and a session uses
/// it.** A wrapper lent through [`Session::set_fonts`] is what the session
/// measures with — its measurer is asked for, at the session's scale and
/// again when the scale moves — and what the agent names.
///
/// *Injection:* the wrapper's `measurer` answers a block measurer instead
/// of forwarding — red on the label's width, which is why every method of
/// the trait is required.
#[test]
fn a_session_measures_through_whatever_fonts_it_is_lent() {
    let face = fulgurite_shell::fonts::FaceBuffer::new(pinned::bytes().to_vec());
    let stack = Arc::new(FontStack::from_bytes(&face, None).expect("the pinned face parses"));
    let fonts = Arc::new(Counting { inner: stack.clone(), asked: AtomicU32::new(0), painters: AtomicU32::new(0) });
    let mut s = Local::from_program(program(), Crashing);
    // The canvas draws with the lent object's painter (M92/T92.16), so
    // the renderer's side of the seam goes through the wrapper too.
    let mut screen = Offscreen::new(W, H, Some(&*fonts));
    assert_eq!(fonts.painters.load(Ordering::Relaxed), 1, "the canvas did not take its painter from the fonts it was given");
    s.frame(0.0, W, H);
    let unlent = label(&s)[2];
    s.set_fonts(Some(fonts.clone()));
    let after_lend = fonts.asked.load(Ordering::Relaxed);
    s.frame(0.0, W, H);
    let want = FontMetrics::new((*stack).clone()).measure(TEXT, SIZE, f32::INFINITY);
    let lent = label(&s)[2];
    // Lending it again is not a change.
    s.set_fonts(Some(fonts.clone()));
    let after_again = fonts.asked.load(Ordering::Relaxed);
    // A new scale is a new measurer.
    s.set_scale(2.0);
    let after_scale = fonts.asked.load(Ordering::Relaxed);
    println!(
        "#label {unlent} px wide before any fonts were lent, {lent} after (the pinned face: {}); measurers asked: \
         {after_lend} on lending, {after_again} after lending the same again, {after_scale} after set_scale(2.0)",
        want.w
    );
    assert!((unlent - want.w).abs() > 4.0, "setup: the unlent session already measured as the pinned face does");
    assert!(after_lend >= 1, "the session never asked the fonts it was lent for a measurer");
    assert!((lent - want.w).abs() <= 0.01, "the session did not measure through the fonts it was lent");
    assert_eq!(after_again, after_lend, "lending the stack already held built another measurer");
    assert!(after_scale > after_again, "a new scale did not ask for a measurer at that scale");
    let reported = diagnostics(&mut s, &mut screen);
    assert_eq!(reported["face"], fonts.describe(), "the agent names another face than the one lent");
}
