//! **A caret move in a long `TextArea` draws what is visible** — M45/T45.0
//! item 14, for R8-F3 (`docs/plan-text-correctness.md` §1.6).
//!
//! `TextArea` painted its whole value as one text command. The software
//! backend culls per run and shapes and rasterises every glyph of a run
//! before clipping, so a caret move in a long document rasterised the
//! document — about twice per frame, since a caret move damages two small
//! regions.
//!
//! Counted, not timed: glyphs **placed** — laid out by paint-side shaping,
//! `text::text_counters().placed` — over one damage-driven render, bounded
//! by visible lines × longest line × damage regions and printed beside the
//! bound. Alone in its binary, because the counter is process-wide.
//!
//! **It counted glyphs rasterised until M50/T50.2, and the glyph cache
//! made that vacuous**: a rasterised glyph is a cache miss now, so a warm
//! canvas rasterises nothing for a caret move whether the area paints one
//! run per visible line or the whole document as one run — 0 of a bound
//! of 660 either way. Placement is what a long run still costs, per frame,
//! cache or no cache, so it is what this bounds (the plan's "What building
//! found" for T50.2).
//!
//! **And its load-independent twin, the allocator** (M45/T45.11): the same
//! render's heap allocations, counted by this binary's own global
//! allocator and bounded by twice the glyph bound. Zero since T50.2, whose
//! arms in `alloc_gate.rs` assert that; this keeps its bound because it is
//! the bound this file was written with.
// A test target is its own crate root, so the library's Android allow of
// `missing_const_for_thread_local` does not reach it (R-g-close-62;
// the reason is at the library root's attribute, R-g-close-54).
#![cfg_attr(target_os = "android", allow(clippy::missing_const_for_thread_local))]
#![cfg(feature = "fonts")]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use fulgurite::prelude::*;
use fulgurite::{Color, Event, Key, TextMeasure};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::{glyphs_rasterised, text_counters, FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::TextArea;

#[path = "fonts/pinned.rs"]
mod pinned;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("area")]
    area: TextArea,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const LINE: &str = "the quick brown fox jumps over the lazy dog 0123456789\n";

thread_local! {
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static A: Counting = Counting;

fn allocs() -> usize {
    ALLOCS.with(Cell::get)
}

/// The counter is process-wide and tests run on threads: one frame at a
/// time.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// One Left in a `bytes`-long area: (glyphs placed, bound, allocations
/// during the render).
fn frame(bytes: usize) -> (u64, u64, usize) {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let font = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    let body = LINE.repeat(bytes / LINE.len());
    let mut a = App::default();
    a.ui.area.set_str(&body);
    let mut m = FontMetrics::new(font.clone());
    let (w, h) = (640u32, 200u32);
    let mut host: Host<App> = Host::new(a, w, h);
    host.pump_with(&mut m);
    host.post(Event::Key { key: Key::Tab, down: true });
    host.pump_with(&mut m);
    assert_eq!(host.input.focus, Some(1), "setup: Tab did not focus the area");
    let mut canvas = Canvas::with_font(w, h, &font);
    canvas.clear(Color(255, 255, 255, 255));
    host.render(&mut canvas);

    let caret = host.app.ui.area.caret();
    host.post(Event::Key { key: Key::Left, down: true });
    host.pump_with(&mut m);
    assert_ne!(host.app.ui.area.caret(), caret, "setup: Left did not move the caret");
    let regions: Vec<[f32; 4]> = host.damage().regions([0.0, 0.0, w as f32, h as f32]).collect();
    assert!(!regions.is_empty(), "setup: a caret move damaged nothing");
    // On a canvas that has kept no run (M92/T92.15): the one that drew
    // the first frame finds these lines again and places nothing, which
    // would bound nothing. Its glyph cache is warmed below the count, so
    // the allocations are the placing's.
    let mut canvas = Canvas::with_font(w, h, &FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses"));
    canvas.clear(Color(255, 255, 255, 255));
    let before = text_counters().placed;
    let a0 = allocs();
    for r in &regions {
        canvas.render_within(&host.list, *r);
    }
    let heap = allocs() - a0;
    let drawn = text_counters().placed - before;

    let s = host.states[1];
    let inner_h = s.size.h - s.pad.1 - s.pad.3;
    let line_h = m.line_height(16.0);
    let visible = (inner_h / line_h).ceil() as u64 + 1;
    let longest = LINE.chars().count() as u64;
    let bound = visible * longest * regions.len() as u64;
    println!(
        "{} B area, one Left: {drawn} glyphs placed over {} damage regions (bound {bound} = {visible} lines x {longest} x {}); {heap} allocations (bound {})",
        bytes,
        regions.len(),
        regions.len(),
        2 * bound
    );
    (drawn, bound, heap)
}

#[test]
fn a_caret_move_in_a_long_area_shapes_what_is_visible() {
    let (drawn, bound, heap) = frame(64 * 1024);
    assert!(drawn > 0, "setup: the caret move drew no text");
    assert!(drawn <= bound, "{drawn} glyphs placed for a caret move; the visible bound is {bound}");
    assert!(heap as u64 <= 2 * bound, "{heap} allocations for a caret move; the visible bound is {}", 2 * bound);
}

/// **The accept direction**: an area whose whole text is visible is
/// under the same bound. Five lines: every glyph of it may be drawn.
///
/// Not the plan's 4 KB: a 4 KB area is 74 lines, and it rasterised 3,330
/// glyphs against a bound of 330 at the commit that wrote this — it is a
/// long document too, and red for the same reason.
#[test]
fn a_caret_move_in_an_area_that_fits_is_under_the_bound() {
    let (drawn, bound, heap) = frame(5 * LINE.len());
    assert!(drawn <= bound, "{drawn} > {bound}");
    assert!(heap as u64 <= 2 * bound, "{heap} allocations > {}", 2 * bound);
}

/// **A glyph outside the clip is never rasterised** — M50/T50.2, the half
/// of R8-F3 that M45 left to the glyph cache (`docs/plan-text-correctness.md`
/// §4).
///
/// A cold canvas — nothing cached — draws one long run through a damage
/// region a few glyphs wide. The run is shaped whole (placement is per
/// run), but only glyphs whose rect meets the clip are looked up, so the
/// rasterised count is at most the drawn count, printed beside it. Before
/// T50.2 every glyph of the run was rasterised and then clipped.
#[test]
fn a_run_clipped_to_a_few_glyphs_rasterises_only_those() {
    use fulgurite::display::DisplayList;
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let font = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    let mut canvas = Canvas::with_font(2000, 60, &font);
    canvas.clear(Color(255, 255, 255, 255));
    let mut l = DisplayList::new();
    let run = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".repeat(2);
    l.text([10.0, 10.0, 1990.0, 40.0], &run, 16.0, Color(0, 0, 0, 255));
    let (r0, t0) = (glyphs_rasterised(), text_counters());
    canvas.render_within(&l, [100.0, 0.0, 140.0, 60.0]);
    let (r1, t1) = (glyphs_rasterised(), text_counters());
    let (placed, drawn, rasterised) = (t1.placed - t0.placed, t1.drawn - t0.drawn, r1 - r0);
    println!("a {placed}-glyph run through a 40 px clip: {drawn} drawn, {rasterised} rasterised (bound: <= drawn)");
    assert!(drawn > 0 && placed > 4 * drawn, "setup: the clip must cut the run to a few of its glyphs ({drawn} of {placed})");
    assert!(rasterised <= drawn, "{rasterised} glyphs rasterised to draw {drawn}: glyphs outside the clip were rasterised");
}
