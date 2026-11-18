//! **One stack per process** — M92/T92.11
//! (`docs/plan-goal-fixes-d06e7bec.md`; R-g-mem-1, R-g-desk-2,
//! R-g-text-3; `docs/results-text.md`, "One stack per process").
//!
//! A fontdue parse is megabytes of heap per face, and until M92 every
//! window paid it twice — once for its session's measurer and once for its
//! renderer — and a second window paid both again. T92.10 made a window's
//! two stacks one; this holds a **second window** to the first's: it
//! parses no face the first already parsed, and what it adds to the font
//! heap is a small fraction of what the first cost.
//!
//! **The fixture is same-content.** Both windows show the same Latin and
//! Arabic text, so the second needs exactly the faces the first loaded.
//! `just windows-rss` cannot be this arm: it reads VmRSS, and its second
//! window is the only one that lays out Arabic, so it loads fallback faces
//! the first never needed (`docs/results-windows.md`).
//!
//! **A window here is what a window slot is**: a session and the canvas
//! its frames are drawn into, with the session lent the stack the canvas
//! draws with (`Offscreen::for_session`, which is `fonts::lend` and a
//! canvas — the slot's own steps). Measured with the live-bytes counting
//! allocator of `tests/font_heap.rs`, and the process's parse counter
//! (`text::faces_parsed`), keyed by face path and collection index.
//!
//! **The font heap is isolated by a control.** A window's whole heap holds
//! its host, its lists, its canvas and its glyph cache as well as its
//! faces. The control is the same window over a stack whose faces are all
//! parsed already: everything a window costs that is not a parse.
//!
//! Its own binary: the counters are process-wide. Its tests take one lock.
#![cfg(feature = "truetype")]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Arc;

use fulgurite::prelude::*;
use fulgurite::style::{Patch, Rule, Selector};
use fulgurite::Color;
use fulgurite_shell::fonts::{FaceRef, FontSource, Fonts};
use fulgurite_shell::program::{application, Program};
use fulgurite_shell::session::{Crashing, Local, Offscreen, Screen, Session};
use fulgurite_shell::text::{faces_parsed, FontStack};
use fulgurite_widgets::prelude::*;

static LIVE: AtomicUsize = AtomicUsize::new(0);

struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        LIVE.fetch_add(l.size(), Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

/// One arm at a time: the counters are process-wide.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

const W: u32 = 360;
const H: u32 = 140;
const PAGE: Color = Color(255, 255, 255, 255);
const LATIN: &str = "The same text in both windows 0123";
const ARABIC: &str = "مرحبا بالعالم";

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("latin")]
    latin: Label<String>,
    #[widget_id("arabic")]
    arabic: Label<String>,
    #[widget_id("bold")]
    bold: Label<String>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn program(source: FontSource) -> Program<App> {
    application(|| {
        let mut a = App::default();
        a.ui.latin.set(LATIN.to_owned());
        a.ui.arabic.set(ARABIC.to_owned());
        a.ui.bold.set(LATIN.to_owned());
        a
    })
    .size(W, H)
    .page(PAGE)
    .style(|_: &App| vec![Rule::new(Selector::Id("bold"), Patch::new().font_weight(700.0))])
    .fonts(source)
}

/// A window: its session, lent the stack its canvas draws with, two frames
/// and a present. Returns the stack too, as a slot keeps it.
struct Window {
    session: Local<App, Crashing>,
    screen: Offscreen,
    stack: Option<Arc<dyn Fonts>>,
}

fn open(source: &FontSource) -> Window {
    let mut session = Local::from_program(program(source.clone()), Crashing);
    let stack = fulgurite_shell::fonts::lend(&mut session);
    let mut screen = Offscreen::new(W, H, stack.as_deref());
    session.frame(0.0, W, H);
    session.frame(0.0, W, H);
    screen.present(&mut session, PAGE);
    Window { session, screen, stack }
}

/// Parses so far, in total.
fn parses() -> u32 {
    faces_parsed().iter().map(|(_, n)| n).sum()
}

/// The faces parsed since `before`, with how many times each.
fn parsed_since(before: &[(String, u32)]) -> Vec<(String, u32)> {
    faces_parsed()
        .into_iter()
        .filter_map(|(name, n)| {
            let was = before.iter().find(|(b, _)| *b == name).map_or(0, |(_, n)| *n);
            (n > was).then(|| (short(&name), n - was))
        })
        .collect()
}

fn short(name: &str) -> String {
    name.rsplit('/').next().unwrap_or(name).to_owned()
}

/// What two windows over `source` cost: per window, the faces it parsed
/// and the heap it added; and the control's heap, a window that parses
/// nothing.
struct Reading {
    parsed: [Vec<(String, u32)>; 2],
    heap: [usize; 2],
    control: usize,
    /// Ink on each window's canvas, so "it parsed nothing" is not "it drew
    /// nothing".
    ink: [usize; 2],
    same_stack: bool,
}

fn ink(w: &Window) -> usize {
    w.screen.canvas.pixels.chunks_exact(4).filter(|p| p[..3] != [255, 255, 255]).count()
}

fn read(source: &FontSource) -> Reading {
    // The control first, and dropped: a window over a stack every face of
    // which is already parsed (a first window warms it), so its heap is
    // everything a window costs that is not a parse -- the host, the
    // lists, the canvas, the measurer's scratch and the glyph cache.
    let warm = FontStack::from_source(source).expect("setup: the source resolves to a face");
    drop(open_with(&warm));
    let before = parses();
    let base = LIVE.load(Relaxed);
    let lent = open_with(&warm);
    let control = LIVE.load(Relaxed) - base;
    assert_eq!(parses(), before, "setup: the control window parsed a face, so it is not a control");
    drop(lent);
    drop(warm);

    let before = faces_parsed();
    let base = LIVE.load(Relaxed);
    let first = open(source);
    let heap1 = LIVE.load(Relaxed) - base;
    let parsed1 = parsed_since(&before);

    let before = faces_parsed();
    let base = LIVE.load(Relaxed);
    let second = open(source);
    let heap2 = LIVE.load(Relaxed) - base;
    let parsed2 = parsed_since(&before);

    let same_stack = first.stack.is_some() && fulgurite_shell::fonts::same(first.stack.as_ref(), second.stack.as_ref());
    assert_eq!(first.session.font_source(), *source, "setup: the window's session does not answer the source");
    Reading { parsed: [parsed1, parsed2], heap: [heap1, heap2], control, ink: [ink(&first), ink(&second)], same_stack }
}

/// A window that costs everything but a parse: its session measures and
/// its canvas draws with `stack`, which is already built.
fn open_with(stack: &FontStack) -> Window {
    let mut session = Local::from_program(program(FontSource::system()), Crashing);
    let stack: Arc<dyn Fonts> = Arc::new(stack.clone());
    session.set_fonts(Some(stack.clone()));
    let mut screen = Offscreen::new(W, H, Some(&*stack));
    session.frame(0.0, W, H);
    session.frame(0.0, W, H);
    screen.present(&mut session, PAGE);
    Window { session, screen, stack: Some(stack) }
}

/// Print a reading and hold it to T92.11's bounds: the second window
/// parses no face, and its font heap is at most 10% of the first's.
fn judge(what: &str, r: &Reading) {
    // A window's font heap is its heap less the control's.
    let window = r.control;
    let font = [r.heap[0].saturating_sub(window), r.heap[1].saturating_sub(window)];
    let n: [u32; 2] = [r.parsed[0].iter().map(|(_, n)| n).sum(), r.parsed[1].iter().map(|(_, n)| n).sum()];
    println!("font-sharing [{what}]: window 1 parsed {} face(s) {:?}; heap +{} B", n[0], r.parsed[0], r.heap[0]);
    println!(
        "font-sharing [{what}]: window 2 parsed {} face(s) {:?} (bound 0); heap +{} B; one `Arc`: {}",
        n[1], r.parsed[1], r.heap[1], r.same_stack
    );
    println!(
        "font-sharing [{what}]: a window without a parse {window} B; font heap window 1 {} B, window 2 {} B = {:.1}% \
         of the first's (bound 10%); ink {} px and {} px",
        font[0],
        font[1],
        100.0 * font[1] as f64 / font[0].max(1) as f64,
        r.ink[0],
        r.ink[1]
    );
    assert!(n[0] >= 2, "setup: the first window parsed {} face(s): the fixture must need at least two", n[0]);
    assert!(font[0] > 1 << 20, "setup: the first window's font heap is {} B, under a megabyte: nothing was parsed", font[0]);
    assert!(r.ink[0] > 200 && r.ink[1] == r.ink[0], "setup: the two windows did not draw the same text");
    assert_eq!(
        n[1], 0,
        "the second window parsed {:?} again: every face the first parsed is in the process's stack for this source",
        r.parsed[1]
    );
    assert!(r.same_stack, "the second window holds another stack than the first's");
    assert!(
        font[1] * 10 <= font[0],
        "the second window's font heap is {} B, over 10% of the first's {} B",
        font[1],
        font[0]
    );
}

/// The pinned face as a file, for a reading no machine's fonts change:
/// DejaVu Sans as the regular face and as the bold one. It covers Arabic,
/// so the Arabic label needs no third face; the bold label makes the second
/// parse.
fn pinned() -> FontSource {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fonts/DejaVuSans.ttf");
    assert!(std::fs::metadata(path).is_ok(), "pinned face not found: {path}");
    FontSource::listed(FaceRef::file(path), Some(FaceRef::file(path)))
}

/// **In process, the pinned face.** Two windows over one source: the
/// second parses nothing and adds at most 10% of the first's font heap.
///
/// *Injections:* `FontStack::shared` builds a stack per call — the second
/// window parses both faces again and its font heap is the first's;
/// `fonts::lend` hands the session one stack and answers another — the
/// same, by the same assertion.
#[test]
fn a_second_window_parses_no_face_the_first_parsed() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    judge("pinned", &read(&pinned()));
}

/// **In process, the system's faces**: the Latin from the primary face and
/// the Arabic from whichever fallback face has it — the case
/// `docs/results-windows.md` measured at +74.5 MB for a second window.
/// Needs a system face; under `FULGURITE_REQUIRE_FONTS=1` its absence is a
/// failure.
#[test]
fn a_second_window_shares_the_systems_faces() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    if FontStack::system().is_none() {
        assert!(std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() != Ok("1"), "FULGURITE_REQUIRE_FONTS=1 but no system face");
        println!("font-sharing [system]: no system face; the pinned arm is the gate on this machine");
        return;
    }
    judge("system", &read(&FontSource::system()));
}

/// **A hot swap, as the loader takes it.** The running session is replaced
/// by a new one that answers an equal source, which is what a swapped-in
/// build's session does when its program's fonts did not change; the
/// loader lends it the stack for that source and drops the old session.
/// Bounds: no face parsed, the same `Arc`, and the live heap after the
/// swap no larger than before it.
///
/// The session here is in this process's image. A real library's is
/// behind `Hot`, with its own copy of the shell: `just hot-window-drive`
/// holds that one to the same count, in the loader (`app.fonts`) and in
/// the library (`process.fonts.parsed_here`, bound 0).
///
/// *Injection:* `FontStack::shared` builds a stack per call — the swap
/// parses both faces and the heap grows by a face before the old session
/// is dropped; the `Arc` assertion fires.
#[test]
fn a_swap_with_an_unchanged_source_parses_nothing_and_grows_no_heap() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let source = pinned();
    let mut running: Box<dyn Session> = Box::new(Local::from_program(program(source.clone()), Crashing));
    let stack = fulgurite_shell::fonts::lend(&mut *running).expect("the pinned face");
    let mut screen = Offscreen::new(W, H, Some(&*stack));
    // Two swaps before the reading, so what a first swap allocates once
    // (a text memo's capacity, the canvas's glyph cache) is already there.
    let swap = |running: &mut Box<dyn Session>, screen: &mut Offscreen| {
        let mut next: Box<dyn Session> = Box::new(Local::from_program(program(source.clone()), Crashing));
        let lent = fulgurite_shell::fonts::lend(&mut *next).expect("the pinned face");
        *running = next;
        running.repaint_all();
        running.frame(0.0, W, H);
        running.frame(0.0, W, H);
        screen.present(&mut **running, PAGE);
        lent
    };
    swap(&mut running, &mut screen);
    swap(&mut running, &mut screen);
    let (before, heap_before) = (parses(), LIVE.load(Relaxed));
    let lent = swap(&mut running, &mut screen);
    let (after, heap_after) = (parses(), LIVE.load(Relaxed));
    let grew = heap_after as isize - heap_before as isize;
    let drawn = screen.canvas.pixels.chunks_exact(4).filter(|p| p[..3] != [255, 255, 255]).count();
    println!(
        "font-sharing [swap]: faces parsed across one swap {} (bound 0); live heap {heap_before} B -> {heap_after} B, \
         {grew:+} B (bound 0 growth); the new session holds the old one's `Arc`: {}; {drawn} px of ink after it",
        after - before,
        fulgurite_shell::fonts::same(Some(&stack), Some(&lent))
    );
    assert!(drawn > 200, "setup: the swapped-in session drew no text");
    assert_eq!(after - before, 0, "a swap whose source did not change parsed a face");
    assert!(fulgurite_shell::fonts::same(Some(&stack), Some(&lent)), "a swap whose source did not change was lent another stack");
    assert!(grew <= 0, "a swap whose source did not change grew the live heap by {grew} B");
}
