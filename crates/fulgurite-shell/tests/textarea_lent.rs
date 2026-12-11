//! A focused `TextArea` holds its layout's buffers — M100/T100.28, T98.30's
//! option C (`docs/plan-review-fixes-fc924cb5.md` Q7, Q10;
//! `docs/results-costs-m98c.md` T98.30).
//!
//! A run past `ShapeScratch::KEEP_GLYPHS` glyphs is not kept by the
//! measurer (R-g-close-67, `tests/font_heap.rs`), so a 62 KB area laid out
//! again on every keystroke grew a fresh layout each time: 27 allocations a
//! keystroke at the base, the largest 4 MiB, and glibc's trim and regrow of
//! the heap's top behind them (`costs-m100 churn`). Since T100.28 a focused
//! area lends the measurer its own buffers (`TextMeasure::shape_lent`) and
//! gives them back when it loses focus, so one area at a time holds them.
//!
//! Counters are per thread, as `tests/alloc_gate.rs`'s are: `cargo test`
//! runs tests in parallel threads of one process.

#![cfg(feature = "fonts")]
#![cfg_attr(target_os = "android", allow(clippy::missing_const_for_thread_local))]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, StaticTree};
use fulgurite_shell::text::{FontMetrics, FontStack, ShapeScratch};
use fulgurite_shell::Host;
use fulgurite_widgets::TextArea;

#[path = "fonts/pinned.rs"]
mod pinned;

thread_local! {
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
    static LARGEST: Cell<usize> = const { Cell::new(0) };
    static LIVE: Cell<isize> = const { Cell::new(0) };
}

struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // `try_with`: during thread teardown the TLS is gone, and a panic
        // in the allocator is not recoverable.
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        let _ = LARGEST.try_with(|c| c.set(c.get().max(l.size())));
        let _ = LIVE.try_with(|c| c.set(c.get() + l.size() as isize));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let _ = LIVE.try_with(|c| c.set(c.get() - l.size() as isize));
        unsafe { System.dealloc(p, l) }
    }
    // `realloc` is the provided one, which calls `alloc` and `dealloc`, so
    // a growing buffer is counted as the block it grows into.
}
#[global_allocator]
static A: Counting = Counting;

/// Allocations and the largest block since the last call.
fn take() -> (usize, usize) {
    let n = ALLOCS.with(|c| c.replace(0));
    let big = LARGEST.with(|c| c.replace(0));
    (n, big)
}

fn live() -> isize {
    LIVE.with(Cell::get)
}

fn metrics() -> FontMetrics {
    FontMetrics::new(FontStack::from_static(pinned::bytes(), None).expect("the pinned face parses"))
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("ta")]
    ta: TextArea,
    #[widget_id("tb")]
    tb: TextArea,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

/// `costs-m97d`'s area: 1,000 lines of 62 characters, in a 300 px box at
/// 14 px, and a second, small area after it for Tab to move to.
fn host(m: &mut FontMetrics) -> Host<App> {
    let doc = "The quick brown fox jumps over the lazy dog, again and again.\n".repeat(1000);
    let mut a = App::default();
    a.ui.ta = TextArea::new(&doc);
    a.ui.tb = TextArea::new("short");
    let mut h: Host<App> = Host::new(a, 600, 400);
    h.set_stylesheet(&[
        Rule::new(Selector::Id("ta"), Patch::new().height(Length::Fixed(300.0)).font_size(14.0)),
        Rule::new(Selector::Id("tb"), Patch::new().height(Length::Fixed(40.0)).font_size(14.0)),
    ]);
    h.pump_with(m);
    let text = h.app.ui.ta.as_str();
    let glyphs = text.chars().filter(|c| *c != '\n').count();
    println!("setup: the area holds {} B, {glyphs} glyphs (KEEP_GLYPHS {})", text.len(), ShapeScratch::KEEP_GLYPHS);
    assert!(text.len() >= 62_000 && glyphs > ShapeScratch::KEEP_GLYPHS, "setup: the area is not past KEEP_GLYPHS");
    h
}

fn tab(h: &mut Host<App>, m: &mut FontMetrics) {
    h.post(Event::Key { key: fulgurite::event::Key::Tab, down: true });
    h.post(Event::Key { key: fulgurite::event::Key::Tab, down: false });
    h.pump_with(m);
}

/// One keystroke that lands: an `x`, or a Backspace taking it away, so the
/// value's length alternates and nothing grows the text's own buffer.
fn key(h: &mut Host<App>, m: &mut FontMetrics, i: usize) {
    let before = h.app.ui.ta.as_str().len();
    if i.is_multiple_of(2) {
        h.post(Event::Text { ch: 'x' });
    } else {
        h.post(Event::Key { key: fulgurite::event::Key::Backspace, down: true });
        h.post(Event::Key { key: fulgurite::event::Key::Backspace, down: false });
    }
    h.pump_with(m);
    let after = h.app.ui.ta.as_str().len();
    assert_eq!(after, if i.is_multiple_of(2) { before + 1 } else { before - 1 }, "setup: keystroke {i} did not land");
}

/// The largest block the measurer's own scratch grows to for a run of
/// `KEEP_GLYPHS` glyphs, the most it keeps: a fresh measurer shapes one
/// such run, and its largest allocation is read. A glyph count is not a
/// size, so the bound is this, in bytes (PR-F-3).
fn kept_scratch_largest() -> usize {
    use fulgurite::TextMeasure;
    struct Drop0;
    impl fulgurite::cx::GlyphSink for Drop0 {
        fn cluster(&mut self, _: fulgurite::cx::Cluster) {}
    }
    let mut m = metrics();
    let line = "The quick brown fox jumps over the lazy dog, again and again.\n";
    let mut run = String::new();
    while run.chars().filter(|c| *c != '\n').count() + 61 <= ShapeScratch::KEEP_GLYPHS {
        run.push_str(line);
    }
    while run.chars().filter(|c| *c != '\n').count() < ShapeScratch::KEEP_GLYPHS {
        run.push('x');
    }
    m.shape(&run, 14.0, 400.0, 1e6, &mut Drop0);
    take();
    let mut m = metrics();
    m.shape(&run, 14.0, 400.0, 1e6, &mut Drop0);
    take().1
}

/// **A focused area types without growing a layout.** After a warm-up, a
/// keystroke on the focused 62 KB area allocates no block larger than the
/// measurer's own scratch at `KEEP_GLYPHS` glyphs: the layout it shapes
/// into is the area's, kept between keystrokes. At the base every
/// keystroke grew a fresh one, the largest block 4 MiB.
#[test]
fn a_focused_text_area_types_without_growing_a_layout() {
    let bound = kept_scratch_largest();
    let mut m = metrics();
    let mut h = host(&mut m);
    tab(&mut h, &mut m);
    assert!(h.states[1].focused, "setup: Tab did not focus the area");
    for i in 0..20 {
        key(&mut h, &mut m, i);
    }
    take();
    for i in 20..40 {
        key(&mut h, &mut m, i);
    }
    let (n, largest) = take();
    println!(
        "20 keystrokes on the focused area: {n} allocations ({:.2} a keystroke), the largest {largest} B \
         (bound: the measurer's own scratch at KEEP_GLYPHS glyphs, its largest block {bound} B)",
        n as f64 / 20.0
    );
    assert!(
        largest <= bound,
        "a keystroke on a focused 62 KB area allocated a {largest} B block, past the {bound} B the measurer keeps"
    );
}

/// **And gives it back when it loses focus** (Q10 (a)): the area holds
/// its layout only while focused, so one area at a time does. Live bytes
/// on this thread, after a frame with the area unfocused, focused and
/// typed in, and blurred by Tab moving to the next area.
#[test]
fn a_text_area_gives_its_layout_back_when_it_loses_focus() {
    let mut m = metrics();
    let mut h = host(&mut m);
    let len = h.app.ui.ta.as_str().len() as isize;
    let l0 = live();
    tab(&mut h, &mut m);
    assert!(h.states[1].focused, "setup: Tab did not focus the area");
    key(&mut h, &mut m, 0);
    key(&mut h, &mut m, 1);
    let l1 = live();
    tab(&mut h, &mut m);
    assert!(!h.states[1].focused && h.states[2].focused, "setup: the second Tab did not move focus on");
    let l2 = live();
    println!(
        "live bytes over the unfocused frame: focused and typed in {} B ({:.1} a byte of text), blurred {} B \
         (bound: held past 16 B a byte while focused, under 1 MiB once blurred)",
        l1 - l0,
        (l1 - l0) as f64 / len as f64,
        l2 - l0
    );
    assert!(l1 - l0 > 16 * len, "setup: the focused area holds no layout ({} B)", l1 - l0);
    assert!(l2 - l0 < 1 << 20, "the blurred area still holds {} B of layout", l2 - l0);
}
