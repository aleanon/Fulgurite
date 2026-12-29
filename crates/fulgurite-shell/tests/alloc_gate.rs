//! **Gate: a steady-state frame allocates nothing.**
//!
//! The design's central constraint (`docs/00-handoff-static-tree.md` §3,
//! §8) is zero heap allocation in steady state — the property that makes
//! a no-allocator profile possible at all. Nothing checked it. A
//! counting allocator was reached for three times by hand during the
//! 2026-09-02 review and found two violations that had shipped: the enum
//! derive allocated two `Vec`s per node per `layout`, and the agent's
//! journal allocated three collections per frame
//! (`docs/results-allocation.md`).
//!
//! The number asserted is **zero**, not a budget. Every path here is at
//! zero today, so a budget would only encode a bug.
//!
//! **What "every path" did not include until M50 — T50.1.** The first
//! raster arms render on `Canvas::new`, which draws block glyphs, and pump
//! with `BlockMetrics`. The truetype path every window runs
//! (`Canvas::with_font`, `FontMetrics`) was not measured, and it
//! allocated on every frame that drew text
//! (`docs/results-allocation.md`, "The truetype path was not covered").
//! **Since M50/T50.2 it is covered**: the truetype arms at the bottom
//! (`mod truetype`) draw that path on the pinned face — a changing label,
//! a 3000-row list with one row changed, a text field per edit — and read
//! zero, because the canvas shapes into scratch it keeps and blits from
//! a glyph cache, and `FontMetrics` measures into a layout it keeps.
//!
//! Its own binary, because `#[global_allocator]` is per-binary and would
//! otherwise tax every other test. Counters are read outside any
//! formatting — an earlier ad-hoc version measured a `println!` from the
//! previous probe leaking into the window.
// A test target is its own crate root, so the library's Android allow of
// `missing_const_for_thread_local` does not reach it (R-g-close-62;
// the reason is at the library root's attribute, R-g-close-54).
#![cfg_attr(target_os = "android", allow(clippy::missing_const_for_thread_local))]

use fulgurite::Scene;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    /// Per-thread, not global. `cargo test` runs tests in parallel
    /// threads sharing one process, so a global counter measures every
    /// other test's allocations too — which is how an earlier version of
    /// this file reported 0.16 allocations per frame from code that
    /// allocates none, and reported *more* the longer it warmed up.
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
    /// **Frees, counted since M28/T28.0.**
    ///
    /// The gate counted allocations only, and `dealloc` forwarded to the
    /// system without counting — so a frame that *frees* on the frame
    /// thread and allocates nothing read as zero, clean. That is exactly
    /// the shape M28 introduces: draining a result out of an mpsc queue
    /// frees the queue's node, on the frame thread, with no matching
    /// allocation. A one-sided counter cannot see it.
    ///
    /// Zero here is the same claim as zero above, and for the same
    /// reason: a steady-state frame that touches the allocator at all
    /// forecloses the no-allocator profile, whichever direction it
    /// touches it in.
    static FREES: Cell<usize> = const { Cell::new(0) };
}

fn allocs() -> usize {
    ALLOCS.with(Cell::get)
}

fn frees() -> usize {
    FREES.with(Cell::get)
}

/// Both counters at once, so a case reads them in one place and prints
/// the pair beside its bound — `AGENT.md`'s rule about a bound with its
/// quantity next to it.
fn counters() -> (usize, usize) {
    (allocs(), frees())
}

struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // `try_with`: during thread teardown the TLS is gone, and a
        // panic in the allocator is not recoverable.
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let _ = FREES.try_with(|c| c.set(c.get() + 1));
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

use fulgurite::hatch::{Dyn, Either, List};
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;
use fulgurite::repeat::{noop_bind, Repeat};
use fulgurite::invalidate::Everything;
use fulgurite::{Incremental, Rebuild};

/// **The arms that must reach layout run under `Everything`** — M41/T41.3.
///
/// Since M34/T34.2 a headless `Host<A>` is `Boundaries<256>`, and an idle
/// pump there marks nothing and lays nothing out. So every arm below that
/// exists to measure *layout* — a repeater's window and binds, `List`,
/// `Dyn`, an enum — measured a frame in which none of it ran:
/// `a_repeater_whose_bind_writes_text_allocates_nothing` stayed green
/// with its bind rewritten to `set(format!(..))`, T29.5's own injection.
/// Those arms name this type; the plain idle arm keeps the default,
/// because an idle frame that lays nothing out is the product's.
type Whole<A> = Host<A, Incremental, Everything>;
use fulgurite_shell::Host;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Row {
    icon: Fixed,
    name: Label<String>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Pane {
    a: Label,
    b: Fixed,
}

#[derive(StaticTree)]
enum Slot {
    Text(Label),
    Block(Fixed),
}

impl Default for Slot {
    fn default() -> Self {
        Slot::Text(Label::default())
    }
}

/// Plain: leaves and derived containers only.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 2.0)]
struct PlainUi {
    title: Label,
    value: Label<String>,
    gap: Spacer,
    go: Button<PlainApp>,
}

#[derive(DeriveApp, Default)]
struct PlainApp {
    #[tree]
    ui: PlainUi,
    #[bind(ui.value, "count: {}")]
    count: i64,
}

/// Every off-table construct at once.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct HatchUi {
    list: Repeat<Row, ()>,
    items: List<Row>,
    tabs: Either<Pane, Row>,
    island: Dyn<HatchApp>,
    maybe: Option<Fixed>,
}

#[derive(DeriveApp, Default)]
struct HatchApp {
    #[tree]
    ui: HatchUi,
}

/// Allocations **and frees** per pump, after warming up — M28/T28.0.
///
/// Generic over retention (M8b): the gate must hold for both, and
/// `Incremental` is the one that could break it — it copies the display
/// list every frame, which allocates until the retained buffers have
/// grown to the frame's size. That is what "after warming up" covers,
/// and asserting zero afterwards is what proves the copy reuses them.
///
/// Returns the pair because the second half is the one M28 needs:
/// draining a completed job out of an mpsc queue **frees** the queue's
/// node on the frame thread and allocates nothing, so a counter that
/// watched only `alloc` would report a clean frame.
fn per_pump<A: fulgurite::event::App, R: fulgurite::Retention, I: fulgurite::invalidate::Invalidation>(
    host: &mut Host<A, R, I>,
    n: usize,
) -> (f64, f64) {
    for _ in 0..5 {
        host.pump();
    }
    let before = counters();
    for _ in 0..n {
        host.pump();
    }
    let after = counters();
    ((after.0 - before.0) as f64 / n as f64, (after.1 - before.1) as f64 / n as f64)
}

#[test]
fn an_idle_frame_allocates_nothing() {
    let mut host: Host<_, Incremental> = Host::new(PlainApp::default(), 320, 200);
    let (a, f) = per_pump(&mut host, 100);
    assert_eq!((a, f), (0.0, 0.0), "plain tree, idle: {a:.2} allocs/frame, {f:.2} frees/frame");
}

#[test]
fn a_frame_carrying_a_state_change_allocates_nothing() {
    let mut host: Host<_, Incremental> = Host::new(PlainApp::default(), 320, 200);
    for _ in 0..5 {
        host.pump();
    }
    // Warm the label's capacity at the widths it will use.
    for i in 0..20 {
        host.app.count = i;
        host.pump();
    }
    let before = counters();
    for i in 0..20 {
        host.app.count = i;
        host.pump();
    }
    let after = counters();
    assert_eq!(
        (after.0 - before.0, after.1 - before.1),
        (0, 0),
        "a binding that re-formats reuses its buffer: allocs {} frees {}",
        after.0 - before.0,
        after.1 - before.1
    );
}

/// **M64/T64.7: a resize that crosses no `@media` breakpoint allocates
/// nothing** (`docs/plan-lss-parity.md`). The host asks each block's query
/// against the new window and finds the same blocks matching, so it
/// composes nothing and cascades nothing (`tests/lss_media.rs` counts the
/// cascades); a crossing composes into the buffer the sheet already has.
/// Warmed at every width first, so a crossing's own growth is behind it;
/// then each resize and the frame after it, inside one band, and a
/// crossing measured beside them for the print.
#[test]
fn a_resize_that_crosses_no_media_breakpoint_allocates_nothing() {
    use fulgurite::style::{Media, MediaQuery, Patch, Rule, Selector};
    const MEDIA: &[Media] = &[
        Media::new(&[MediaQuery::ALL.min_width(400.0)], &[Rule::new(Selector::Any, Patch::new().spacing(2.0))]),
        Media::new(&[MediaQuery::ALL.max_width(300.0), MediaQuery::ALL.min_scale(2.0)], &[Rule::new(Selector::Any, Patch::new().spacing(1.0))]),
    ];
    let mut host: Host<_, Incremental> = Host::new(PlainApp::default(), 320, 200);
    host.set_media(MEDIA);
    host.set_stylesheet(&[Rule::new(Selector::Any, Patch::new().spacing(3.0))]);
    for w in [280, 350, 450, 350, 280, 450] {
        host.resize(w, 200);
        for _ in 0..3 {
            host.pump();
        }
    }
    let before = (counters(), host.sheet_cascades());
    // Inside 400.. with a block matching: an evaluation that kept the
    // matches in a list would allocate here, and not in a band where none
    // matches (the first version of this gate measured 300..400, where an
    // injected `Vec` of matches stayed empty and the gate green).
    for w in [420, 460, 480, 430, 410, 490] {
        host.resize(w, 200);
        host.pump();
    }
    let after = (counters(), host.sheet_cascades());
    let (a, f) = (after.0 .0 - before.0 .0, after.0 .1 - before.0 .1);
    let cascaded = after.1.nodes - before.1.nodes;
    let crossing = counters();
    host.resize(350, 200);
    host.pump();
    let crossed = (counters().0 - crossing.0, counters().1 - crossing.1);
    println!("six resizes inside 400.. (block 0 matching): allocs {a} frees {f}, {cascaded} nodes cascaded; one crossing: {crossed:?}");
    assert_eq!(cascaded, 0, "a resize inside one band cascaded {cascaded} nodes");
    assert_eq!((a, f), (0, 0), "a resize that crosses no breakpoint: allocs {a} frees {f}");
}

#[test]
fn a_frame_holding_every_hatch_allocates_nothing() {
    let mut app = HatchApp::default();
    app.ui.list = Repeat::new(10_000, 20.0, noop_bind);
    app.ui.items = List::new((0..8).map(|_| Row::default()).collect());
    app.ui.tabs = Either::new(Pane::default(), Row::default());
    app.ui.island = Dyn::new(Pane::default());
    app.ui.maybe = Some(Fixed { w: 4.0, h: 4.0 });

    let mut host: Whole<_> = Host::new(app, 320, 400);
    let (a, f) = per_pump(&mut host, 100);
    assert_eq!((a, f), (0.0, 0.0), "Repeat + List + Either + Dyn + Option, idle: {a:.2} allocs/frame, {f:.2} frees/frame");
}

/// The bind that a repeater actually gets given — M29/T29.5.
///
/// **Every other repeater arm in this file uses [`noop_bind`]**, so
/// until this existed the gate proved zero allocation for a list whose
/// rows are never filled in. That is `AGENT.md`'s first vacuous shape:
/// the only thing that allocates on a repeater frame is a bind that
/// *writes*, and no arm had one.
///
/// A repeater binds **every row on every layout that reaches it** — on
/// every frame under `Everything`, and on every frame that marks or
/// passes through it under `Boundaries` (a scroll, a reported data
/// change, a sibling's change) — so a bind is on the steady-state path
/// and this gate is the one that says so. It runs under `Everything`
/// ([`Whole`]), the frame that reaches the list every time.
/// `format_into` writes through a reused scratch buffer and compares
/// before storing, which is the same machinery `#[bind]` generates for
/// a table node; `set(format!(…))` heap-allocates per row per frame and
/// is what a bind author writes first.
///
/// **It reads the state the layout lends it** (M92/T92.90): the arm is a
/// split application whose rows show a number from its `#[state]`, so
/// what is measured is the lending as well as the write. The setup
/// asserts that the lent value is what the rows show.
fn bind_row(row: &mut Row, i: usize, s: &Base) {
    fulgurite::bind::format_into(&mut row.name, format_args!("row {}", s.base + i));
}

/// What [`bind_row`] reads.
#[derive(Default)]
struct Base {
    base: usize,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct LentUi {
    list: Repeat<Row, Base>,
}

#[derive(DeriveApp, Default)]
struct LentApp {
    #[tree]
    ui: LentUi,
    #[state]
    store: Base,
}

#[test]
fn a_repeater_whose_bind_writes_text_allocates_nothing() {
    let mut app = LentApp::default();
    app.store.base = 4_000;
    app.ui.list = Repeat::new(10_000, 20.0, bind_row);
    let mut host: Whole<_> = Host::new(app, 320, 400);
    let (a, f) = per_pump(&mut host, 100);
    assert_eq!(
        host.app.ui.list.instance(0).name.as_str(),
        "row 4000",
        "setup: the bind did not read the state it was lent"
    );
    assert_eq!(
        (a, f),
        (0.0, 0.0),
        "a bind runs every row on every layout, so it is steady state: \
         {a:.2} allocs/frame, {f:.2} frees/frame over a {}-row window",
        host.app.ui.list.window_len()
    );
}

#[test]
fn scrolling_a_ten_thousand_row_list_allocates_nothing() {
    let mut app = HatchApp::default();
    app.ui.list = Repeat::new(10_000, 20.0, noop_bind);
    let mut host: Whole<_> = Host::new(app, 320, 400);
    for _ in 0..5 {
        host.pump();
    }
    let before = counters();
    for i in 0..100 {
        host.app.ui.list.scroll = i as f32 * 20.0;
        host.pump();
    }
    let after = counters();
    assert_eq!(
        (after.0 - before.0, after.1 - before.1),
        (0, 0),
        "a scrolling repeater materializes from its own arena: allocs {} frees {}",
        after.0 - before.0,
        after.1 - before.1
    );
}

#[test]
fn an_enum_widget_allocates_nothing() {
    // The enum derive allocated two Vecs per node per layout until
    // F4.3, in framework-generated code.
    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct EnumUi {
        one: Slot,
        two: Slot,
    }
    #[derive(DeriveApp, Default)]
    struct EnumApp {
        #[tree]
        ui: EnumUi,
    }
    let mut app = EnumApp::default();
    // One of each variant, so both index ranges are exercised.
    app.ui.two = Slot::Block(Fixed { w: 8.0, h: 8.0 });
    let mut host: Whole<_> = Host::new(app, 320, 200);
    let (a, f) = per_pump(&mut host, 100);
    assert_eq!((a, f), (0.0, 0.0), "two enum nodes, idle: {a:.2} allocs/frame, {f:.2} frees/frame");
}

/// **A `Markdown`'s span store does not allocate on a frame** — M87/T87.1,
/// kill rule K87a (`docs/plan-markdown.md`). T87.1 turned its three
/// per-word arrays into `Vec`s sized when the text is parsed; this is the
/// arm that says a layout never grows or rebuilds one. Ten hover frames
/// (the pointer moves across the document each frame), under
/// `Everything` ([`Whole`]) so every frame lays the `Markdown` out.
#[test]
fn a_markdown_hover_frame_allocates_nothing() {
    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct MdUi {
        doc: fulgurite_widgets::Markdown,
    }
    #[derive(DeriveApp, Default)]
    struct MdApp {
        #[tree]
        ui: MdUi,
    }
    let mut app = MdApp::default();
    app.ui.doc.set_str("# Title\n\nSome **bold** words and `code`, then\n\n- a bullet\n- another one");
    let mut host: Whole<_> = Host::new(app, 320, 200);
    for k in 0..5 {
        host.post(fulgurite::Event::PointerMove { x: 10.0 + k as f32, y: 12.0 });
        host.pump();
    }
    let spans = host.app.ui.doc.rich().spans().len();
    let before = counters();
    for k in 0..10 {
        host.post(fulgurite::Event::PointerMove { x: 20.0 + 8.0 * k as f32, y: 12.0 + 3.0 * k as f32 });
        host.pump();
    }
    let after = counters();
    let (a, f) = ((after.0 - before.0) as f64 / 10.0, (after.1 - before.1) as f64 / 10.0);
    println!("markdown, 10 hover frames: {a:.2} allocs/frame, {f:.2} frees/frame (bound 0) over {spans} spans");
    assert!(spans >= 10, "setup: the document parsed into only {spans} spans");
    assert_eq!((a, f), (0.0, 0.0), "a Markdown frame touched the allocator: {a:.2} allocs/frame, {f:.2} frees/frame");
}

/// **A warmed `set_images` or `set_theme` touches no allocator** —
/// M95/T95.26 (R-i-text-6, `docs/results-costs-m95d.md`). Both took the
/// source out of the span store with `mem::take` and re-parsed it with
/// `set_str`, whose parse pushed it back into the emptied `String`: one
/// document-sized allocation and one free per call, against the rustdoc's
/// "allocates nothing after the first". Each counted call changes what the
/// image resolves to (or the theme), and the setup asserts it did.
#[test]
fn a_warmed_set_images_or_set_theme_allocates_nothing() {
    use fulgurite::desc::Size;
    use fulgurite::display::ImageId;
    use fulgurite_widgets::{ImageRef, Markdown, MarkdownTheme};
    let mut src = String::from("# Notes\n\n![a chart of the week](pic)\n\n");
    while src.len() < 4096 {
        src.push_str("Some **bold** words and `code`, then a [link](there).\n");
    }
    let mut m: Markdown = Markdown::default();
    m.set_str(&src);
    // Odd calls name the image's own name, even ones another: each call
    // changes what it resolves to, so each one must re-parse.
    let refs = |k: u32| {
        [ImageRef { name: if k % 2 == 1 { "pic" } else { "elsewhere" }, id: ImageId(k), size: Size { w: 40.0, h: 30.0 } }]
    };
    for k in 0..4 {
        m.set_images(&refs(k));
    }
    let before = counters();
    let mut resolved = [false; 5];
    for (k, r) in (4..9).zip(resolved.iter_mut()) {
        m.set_images(&refs(k));
        *r = m.image_resolved(0);
    }
    let after = counters();
    let (a, f) = ((after.0 - before.0) as f64 / 5.0, (after.1 - before.1) as f64 / 5.0);
    println!("set_images, 5 warmed calls over {} B: {a:.2} allocs/call, {f:.2} frees/call (bound 0)", src.len());
    assert_eq!(resolved, [false, true, false, true, false], "setup: a call did not re-resolve the image");
    assert_eq!((a, f), (0.0, 0.0), "set_images touched the allocator: {a:.2} allocs/call, {f:.2} frees/call");

    // `set_theme`, the same shape: two themes alternated.
    let big = MarkdownTheme { h1: (3.0, 900.0), ..MarkdownTheme::default() };
    let themes = [MarkdownTheme::default(), big];
    for k in 0..4 {
        m.set_theme(themes[k % 2]);
    }
    let before = counters();
    let mut h1 = [0.0f32; 5];
    for (k, s) in (4..9).zip(h1.iter_mut()) {
        m.set_theme(themes[k % 2]);
        *s = m.rich().spans()[0].scale;
    }
    let after = counters();
    let (a, f) = ((after.0 - before.0) as f64 / 5.0, (after.1 - before.1) as f64 / 5.0);
    println!("set_theme, 5 warmed calls: {a:.2} allocs/call, {f:.2} frees/call (bound 0); heading scale {h1:?}");
    assert!(h1[0] != h1[1], "setup: the theme change did not re-parse the heading: {h1:?}");
    assert_eq!((a, f), (0.0, 0.0), "set_theme touched the allocator: {a:.2} allocs/call, {f:.2} frees/call");
}

/// **A `RichTextEditor`'s preview re-sync copies nothing** — M95/T95.26's
/// sweep, R-i-close-16. `sync` kept a copy of the text it last parsed in
/// a `String` of its own and replaced it with `to_string()` on every
/// change: a document-sized allocation and a free per edit, beside the
/// copy the preview already holds. Each counted call is a real change
/// (the setup asserts `sync` answered true and the preview's first word
/// moved); the edit itself is outside the count.
#[test]
fn a_rich_text_editor_resync_allocates_nothing() {
    use fulgurite_widgets::RichTextEditor;
    let mut body = String::new();
    while body.len() < 4096 {
        body.push_str("Some **bold** words and `code`, then more.\n");
    }
    let texts = [format!("alpha {body}"), format!("omega {body}")];
    let mut e = RichTextEditor::new(&texts[0]);
    for k in 1..5 {
        e.input.set_str(&texts[k % 2]);
        assert!(e.sync(), "setup: a warming sync saw no change");
    }
    let (mut a, mut f, mut moved) = (0usize, 0usize, 0usize);
    for k in 5..11 {
        e.input.set_str(&texts[k % 2]);
        let before = counters();
        let changed = e.sync();
        let after = counters();
        (a, f) = (a + after.0 - before.0, f + after.1 - before.1);
        assert!(changed, "setup: sync {k} saw no change");
        let first = e.preview.rich().span_str(0);
        moved += usize::from(first == &texts[k % 2][..5]);
    }
    println!("RichTextEditor::sync, 6 changes over {} B: {a} allocs, {f} frees (bound 0)", texts[0].len());
    assert_eq!(moved, 6, "setup: the preview did not follow the text");
    assert_eq!((a, f), (0, 0), "sync touched the allocator: {a} allocs, {f} frees over 6 calls");
}

/// **An open picker paints without the allocator** — M92/T92.72
/// (R-g-widgets-6). A picker's paint formatted its trigger and, open, its
/// month title and every day into a `String` each: about thirty
/// allocations a frame for a date pad. Ten frames of a `DatePicker` held
/// open with the pointer crossing its cells, under `Everything` so each
/// frame paints it.
#[test]
fn an_open_date_picker_allocates_nothing() {
    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct PickUi {
        date: fulgurite_widgets::DatePicker,
    }
    #[derive(DeriveApp, Default)]
    struct PickApp {
        #[tree]
        ui: PickUi,
    }
    let mut host: Whole<_> = Host::new(PickApp::default(), 400, 480);
    host.app.ui.date.pad.open = true;
    host.invalidate_all();
    for k in 0..5 {
        host.post(fulgurite::Event::PointerMove { x: 20.0 + 9.0 * k as f32, y: 120.0 });
        host.pump();
    }
    let texts = host.list.cmds.iter().filter(|c| matches!(c, fulgurite::Cmd::Text { .. })).count();
    let before = counters();
    for k in 0..10 {
        host.post(fulgurite::Event::PointerMove { x: 20.0 + 30.0 * (k % 7) as f32, y: 110.0 + 26.0 * (k / 2) as f32 });
        host.pump();
    }
    let after = counters();
    let (a, f) = ((after.0 - before.0) as f64 / 10.0, (after.1 - before.1) as f64 / 10.0);
    println!("an open DatePicker, 10 frames: {a:.2} allocs/frame, {f:.2} frees/frame (bound 0), {texts} text commands a frame");
    assert!(host.app.ui.date.is_open() && texts >= 30, "setup: the pad is not open and painted ({texts} text commands)");
    assert_eq!((a, f), (0.0, 0.0), "an open picker's frame touched the allocator: {a:.2} allocs/frame, {f:.2} frees/frame");
}

/// **A keyboard step in a dropdown allocates nothing** — M92/T92.72
/// (R-g-widgets-12). The three dropdown lists each collected their
/// admitted rows into a `Vec` on every Up and Down; they share one
/// stepping rule now (`step_rows`), which scans. A pick list's rows,
/// stepped down and back 40 times.
#[test]
fn a_dropdown_keyboard_step_allocates_nothing() {
    let mut pick: fulgurite_widgets::PickList<16> =
        fulgurite_widgets::PickList::new(["one", "two", "three", "four", "five", "six"]);
    pick.open();
    let rows = &mut pick.list.content;
    assert!(rows.key(fulgurite::Key::Down), "setup: a step down did nothing");
    let before = counters();
    for k in 0..40 {
        rows.key(if k % 10 < 5 { fulgurite::Key::Down } else { fulgurite::Key::Up });
    }
    let after = counters();
    let (a, f) = (after.0 - before.0, after.1 - before.1);
    println!("40 keyboard steps through a pick list: {a} allocs, {f} frees (bound 0), highlight now {:?}", rows.highlight());
    assert_eq!((a, f), (0, 0), "a keyboard step allocated: {a} allocs, {f} frees");
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct NumUi {
    #[widget_id("num")]
    num: fulgurite_widgets::NumberInput,
}

#[derive(DeriveApp, Default)]
struct NumApp {
    #[tree]
    ui: NumUi,
}

/// **A `NumberInput` step allocates nothing** — M98/T98.28 (R-m-gates-6,
/// `docs/results-costs-m98c.md`). `set_value` built its text with
/// `format!` before comparing it, so every step allocated and freed a
/// `String`. The review's probe as arms, on a focused field (0..10, step
/// 1): Increment and Decrement, SetValue 3 and 7, and Up and Down, each
/// alternated, 20 warm events and 40 counted, each with its pump; and each
/// must have moved the value on every counted event, or it priced a no-op.
/// `crates/fulgurite-widgets/tests/step_allocs.rs` holds every other
/// catalogue kind that takes a step to the same bound.
#[test]
fn a_number_input_step_allocates_nothing() {
    type H = Host<NumApp>;
    type Step = fn(&mut H, usize);
    let arms: [(&str, Step); 3] = [
        ("Increment/Decrement", |h, k| {
            h.action(1, if k.is_multiple_of(2) { fulgurite::Action::Increment } else { fulgurite::Action::Decrement });
            h.pump();
        }),
        ("SetValue 3/7", |h, k| {
            h.action(1, fulgurite::Action::SetValue(if k.is_multiple_of(2) { 3.0 } else { 7.0 }));
            h.pump();
        }),
        ("Up/Down", |h, k| {
            let key = if k.is_multiple_of(2) { Key::Up } else { Key::Down };
            h.post(Event::Key { key, down: true });
            h.pump();
            h.post(Event::Key { key, down: false });
            h.pump();
        }),
    ];
    let mut bad = Vec::new();
    for (name, step) in arms {
        let mut app = NumApp::default();
        app.ui.num = fulgurite_widgets::NumberInput::new(5.0, 0.0, 10.0, 1.0);
        let mut h: H = Host::new(app, 320, 200);
        h.pump();
        assert_eq!(fulgurite::style::index_of_wid(<NumUi as Widget>::SUB_TABLE, "num"), Some(1), "setup: the field is not node 1");
        h.action(1, fulgurite::Action::Focus);
        h.pump();
        assert_eq!(h.input.focus, Some(1), "setup: the field did not take focus");
        for k in 0..20 {
            step(&mut h, k);
        }
        let (mut a, mut f, mut moved) = (0, 0, 0);
        for k in 0..40 {
            let v0 = h.app.ui.num.value();
            let c0 = counters();
            step(&mut h, k);
            let c1 = counters();
            (a, f) = (a + c1.0 - c0.0, f + c1.1 - c0.1);
            moved += (h.app.ui.num.value() != v0) as usize;
        }
        println!("NumberInput {name}: 40 events, allocs {a} frees {f} (bound 0 each), the value moved on {moved} (setup 40)");
        assert_eq!(moved, 40, "setup: {name} moved the value on {moved} of 40 events");
        if (a, f) != (0, 0) {
            bad.push(format!("{name}: allocs {a} frees {f}"));
        }
    }
    assert!(bad.is_empty(), "a NumberInput step touched the allocator: {bad:?}");
}

/// The content a visibility change happens in: a `Pop` 140 px down a
/// 100 px `ScrollView`, so a wheel step of 60 px carries it across the fold.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ViewContent {
    #[widget_id("filler")]
    filler: Spacer,
    #[widget_id("pop")]
    pop: fulgurite_widgets::Pop<ViewApp, Button<ViewApp, &'static str>>,
    #[widget_id("tail")]
    tail: Spacer,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ViewUi {
    #[widget_id("scroll")]
    scroll: fulgurite_widgets::ScrollView<ViewContent>,
}

#[derive(DeriveApp, Default)]
struct ViewApp {
    #[tree]
    ui: ViewUi,
    shown: u32,
}

fn view_on(a: &mut ViewApp, ctx: &fulgurite::event::EventCtx) {
    if let fulgurite::Event::Visibility { visible: true } = ctx.event {
        a.shown += 1;
    }
}

/// **M96/T96.12 (R-j-shell-2): a frame carrying a visibility change
/// allocates nothing.** `after_dispatch` delivered the changes `place`
/// found with `mem::take(view_pending)`, which moved the buffer out and
/// freed it, so the next change pushed into a zero-capacity `Vec`: one
/// allocation and one free per frame on which a watched node (`Pop`)
/// crossed the fold — the lazily loaded list `Pop` was built for. No arm
/// covered that frame kind. Warmed by five round trips; then 20 wheel
/// steps into view and 20 out, three pumps each. The setup asserts 20
/// `visible: true` deliveries landed in the measured loop.
#[test]
fn a_frame_carrying_a_visibility_change_allocates_nothing() {
    use fulgurite::style::{Length, Patch, Rule, Selector};
    let fixed = |id: &'static str, w: f32, h: f32| {
        Rule::new(Selector::Id(id), Patch::new().width(Length::Fixed(w)).height(Length::Fixed(h)))
    };
    let sheet =
        vec![fixed("scroll", 200.0, 100.0), fixed("filler", 200.0, 140.0), fixed("pop", 100.0, 20.0), fixed("tail", 200.0, 400.0)];
    let mut app = ViewApp::default();
    app.ui.scroll.content.pop.on_view = Some(view_on);
    let mut h: Host<ViewApp> = Host::new(app, 300, 300);
    h.set_stylesheet(&sheet);
    h.pump();
    let step = |h: &mut Host<ViewApp>, dy: f32| {
        h.post(fulgurite::Event::Scroll { x: 100.0, y: 50.0, dx: fulgurite::Pan::ZERO, dy });
        for _ in 0..3 {
            h.pump();
        }
    };
    for _ in 0..5 {
        step(&mut h, -60.0);
        step(&mut h, 60.0);
    }
    let shown = h.app.shown;
    let before = counters();
    for _ in 0..20 {
        step(&mut h, -60.0);
        step(&mut h, 60.0);
    }
    let after = counters();
    let (a, f) = (after.0 - before.0, after.1 - before.1);
    let crossed = h.app.shown - shown;
    println!("40 wheel steps across the fold, {crossed} shown: {a} allocs, {f} frees (bound 0)");
    assert_eq!(crossed, 20, "setup: the pop did not cross the fold on every step in");
    assert_eq!((a, f), (0, 0), "a frame carrying a visibility change allocated: {a} allocs, {f} frees");
}

#[test]
fn the_retention_seam_allocates_nothing_in_either_mode() {
    // Both halves of the M8b type parameter, on the same tree, so a
    // regression in the retained copy cannot hide behind the oracle.
    let mut rebuild: Host<_, Rebuild> = Host::new(PlainApp::default(), 320, 200);
    let (a, f) = per_pump(&mut rebuild, 100);
    assert_eq!((a, f), (0.0, 0.0), "Rebuild keeps nothing: {a:.2} allocs/frame, {f:.2} frees/frame");

    let mut incr: Host<_, Incremental> = Host::new(PlainApp::default(), 320, 200);
    // Drive it through the widths it will use, so the retained command
    // list and text buffer reach their steady-state capacity.
    for i in 0..30 {
        incr.app.count = i;
        incr.pump();
        incr.take_damage_for_age(1);
    }
    let before = counters();
    for i in 0..100 {
        incr.app.count = i % 30;
        incr.pump();
        incr.take_damage_for_age(1);
    }
        let after = counters();
    assert_eq!(
        (after.0 - before.0, after.1 - before.1),
        (0, 0),
        "the retained copy reuses its buffers: allocs {} frees {}",
        after.0 - before.0,
        after.1 - before.1
    );
}

/// **Gate: rasterising a frame allocates nothing either** — M26/T26.13.
///
/// The gate above covers `pump`: input, layout, paint and retention. It
/// stops at the display list. Everything after it — the software
/// rasteriser, its clip stack, its glass scratch buffers — was outside
/// what any test could see, on a repository whose stated invariant is
/// zero steady-state allocation.
///
/// Written **before** the code it judges, which is the order this task
/// was specified in: the first run of this is the measurement of what
/// the raster path costs today.
///
/// **Block glyphs only — M50/T50.1.** It renders on `Canvas::new`, whose
/// text is the block-glyph stand-in, and pumps with `BlockMetrics`. Every
/// window renders on `Canvas::with_font` and measures with `FontMetrics`,
/// and that path allocated on every frame until M50/T50.2: fontdue
/// `Layout`s, the placement and glyph `Vec`s, one coverage `Vec` per
/// glyph (`docs/results-allocation.md`). This arm was named
/// `rasterising_a_frame_allocates_nothing` until T50.1, which read as
/// covering the frame every window draws; the truetype arms in `mod
/// truetype` below are the ones that do.
#[test]
fn rasterising_a_block_glyph_frame_allocates_nothing() {
    use fulgurite::Renderer;
    use fulgurite_shell::software::Canvas;

    let mut host: Host<_, Incremental> = Host::new(PlainApp::default(), 320, 200);
    let mut canvas = Canvas::new(320, 200);
    // Warm: the canvas, the list and every buffer either reaches its
    // steady-state capacity here.
    for i in 0..30 {
        host.app.count = i;
        host.pump();
        canvas.render_scene(Scene::whole(&host.list, 320, 200));
    }

    let before = counters();
    for i in 0..50 {
        host.app.count = i % 30;
        host.pump();
        canvas.render_scene(Scene::whole(&host.list, 320, 200));
    }
    let (n, f) = (allocs() - before.0, frees() - before.1);
    assert_eq!(
        (n, f),
        (0, 0),
        "50 rasterised frames: {n} allocs ({:.2}/frame), {f} frees ({:.2}/frame)",
        n as f64 / 50.0,
        f as f64 / 50.0
    );
}

/// **And a frame carrying glass** — M26/T26.13, part two.
///
/// The test above holds no `Cmd::Glass`, so it cannot see the blur's
/// scratch buffers: `glass_within` builds three `Vec`s — the capture,
/// its accumulator, and the ping-pong target — **per glass command**.
/// Written before the fix, so its first run is the measurement.
#[test]
fn a_frame_carrying_glass_allocates_nothing() {
    use fulgurite::display::{Color, DisplayList, Material};
    use fulgurite::Renderer;
    use fulgurite_shell::software::Canvas;

    let mut canvas = Canvas::new(200, 120);
    let mut list = DisplayList::new();
    list.rect([0.0, 0.0, 200.0, 120.0], Color(30, 60, 90, 255));
    // Two panels, so "per command" is distinguishable from "per frame".
    list.glass([20.0, 20.0, 90.0, 90.0], 8.0, Material { blur: 6.0, ..Material::default() });
    list.glass([110.0, 20.0, 180.0, 90.0], 8.0, Material { blur: 6.0, ..Material::default() });

    for _ in 0..5 {
        canvas.render_scene(Scene::whole(&list, 200, 120));
    }
    let before = counters();
    for _ in 0..20 {
        canvas.render_scene(Scene::whole(&list, 200, 120));
    }
    let (n, f) = (allocs() - before.0, frees() - before.1);
    assert_eq!(
        (n, f),
        (0, 0),
        "20 frames with two glass panels: {n} allocs ({:.2}/frame, {:.2}/panel), \
         {f} frees ({:.2}/frame)",
        n as f64 / 20.0,
        n as f64 / 40.0,
        f as f64 / 20.0
    );
}

/// An image whose frame a `Playback` moves — M84/T84.3.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct GifUi {
    img: Image,
}

#[derive(DeriveApp, Default)]
#[app(tick = gif_tick)]
struct GifApp {
    #[tree]
    ui: GifUi,
    spin: fulgurite::anim::Playback,
}

fn gif_tick(g: &mut GifApp, dt: f32) -> bool {
    match g.spin.tick(dt) {
        Some(f) => {
            g.ui.img.frame = f;
            true
        }
        None => false,
    }
}

/// **An animated image allocates nothing per frame** — M84/T84.3
/// (`docs/plan-images-in-motion.md`, `docs/results-images.md`).
///
/// A `Playback` advances an `Image` through 100 frame changes on the
/// software path: tick, pump (the tick marks the tree, so layout runs),
/// and render, which asks the `ImageStore` for each frame's pixels. The
/// store answers a slice it holds; a source that built its answer per call
/// would allocate once per frame. *Injection:* `ImageStore::image` clones
/// the frame -- 100 allocations (and 100 frees), printed.
#[test]
fn an_animated_image_allocates_nothing() {
    use fulgurite::display::ImageId;
    use fulgurite::Renderer;
    use fulgurite_shell::image::ImageStore;
    use fulgurite_shell::software::Canvas;

    const S: u32 = 32;
    let mut store = ImageStore::new();
    let frames: Vec<Vec<u8>> = (0..4u8)
        .map(|k| [60 * k, 200 - 40 * k, 90, 255].iter().copied().cycle().take((S * S * 4) as usize).collect())
        .collect();
    assert!(store.insert(ImageId(3), S, S, frames).is_some(), "setup: the store refused four 32 px frames");
    let mut app = GifApp { spin: fulgurite::anim::Playback::new(&[100; 4]), ..Default::default() };
    app.ui.img = Image::new(ImageId(3), fulgurite::desc::Size { w: S as f32, h: S as f32 });
    let mut host: Host<_, Incremental> = Host::new(app, 120, 80);
    let mut canvas = Canvas::new(120, 80);
    canvas.images = Some(Box::new(store));
    // Warm: two cycles, so every buffer and the store's every frame has
    // been through the canvas once.
    for _ in 0..8 {
        host.tick(100.0);
        host.pump();
        canvas.render_scene(Scene::whole(&host.list, 120, 80));
    }

    let mut changes = 0;
    let before = counters();
    for _ in 0..100 {
        if host.tick(100.0) {
            changes += 1;
        }
        host.pump();
        canvas.render_scene(Scene::whole(&host.list, 120, 80));
    }
    let (n, f) = (allocs() - before.0, frees() - before.1);
    // Read after the counters, so the check's own formatting is outside.
    let shown = host.list.cmds.iter().filter(|c| matches!(c, fulgurite::Cmd::Image { .. })).count();
    println!(
        "an animated image, 100 ticks: {changes} frame changes (setup: want 100), {shown} image \
         command(s) in the list; {n} allocs ({:.2}/frame), {f} frees ({:.2}/frame) (bound 0, 0)",
        n as f64 / 100.0,
        f as f64 / 100.0
    );
    assert_eq!(changes, 100, "setup: the playback did not change frame on every 100 ms tick");
    assert_eq!(shown, 1, "setup: the list does not paint the image");
    assert_eq!((n, f), (0, 0), "an animated image's frames: {n} allocs, {f} frees over 100 frame changes");
}

/// A video the application's feed fills — M84/T84.8.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ClipUi {
    v: Video<ClipState>,
}

#[derive(Default)]
struct ClipState {
    store: fulgurite_shell::image::ImageStore,
    frame: u32,
    position_ms: u32,
}

#[derive(DeriveApp, Default)]
#[app(msg = fulgurite_shell::video::VideoFrame, apply = clip_apply, images = clip_images)]
#[app(after_update = clip_refresh)]
struct ClipApp {
    #[tree]
    ui: ClipUi,
    #[state]
    st: ClipState,
}

fn clip_apply(s: &mut ClipState, f: fulgurite_shell::video::VideoFrame) -> bool {
    match s.store.replace(fulgurite::display::ImageId(9), f.w, f.h, &f.rgba) {
        Some(n) => {
            s.frame = n;
            s.position_ms = f.position_ms;
            true
        }
        None => false,
    }
}

fn clip_images(a: &ClipApp) -> Option<&dyn fulgurite::ImageSource> {
    Some(&a.st.store)
}

fn clip_refresh(a: &mut ClipApp) -> bool {
    let v = &mut a.ui.v;
    let changed = v.frame != a.st.frame || v.position_ms != a.st.position_ms;
    v.frame = a.st.frame;
    v.position_ms = a.st.position_ms;
    changed
}

/// **A video frame allocates nothing on the frame thread** — M84/T84.8
/// (`docs/plan-images-in-motion.md`, `docs/results-images.md`).
///
/// The feed allocates each frame's buffer on its worker; here the frames
/// are built before the count opens, which stands in for that. Each one is
/// sent, applied (`ImageStore::replace` copies into the id's reused
/// buffer), written onto the `Video` by `after_update`, laid out (its time
/// text formats into a fixed buffer), and rendered with the application's
/// store first. **Frees are printed and bounded at one per frame**, not
/// zero: the message's own buffer is dropped on the frame thread once it
/// is copied, and handing buffers back to the worker would take a return
/// channel (`docs/plan-images-in-motion.md`, "What building found", T84.8).
/// *Injection:* `replace` copies into a new `Vec` -- one allocation per
/// frame, printed.
#[test]
fn a_video_frame_allocates_nothing() {
    use fulgurite::display::ImageId;
    use fulgurite_shell::software::Canvas;
    use fulgurite_shell::video::VideoFrame;

    const S: u32 = 32;
    let frame = |k: u32| VideoFrame {
        key: 1,
        index: k % 4,
        pts_ms: k as u64 * 100,
        position_ms: (k % 4) * 100,
        duration_ms: 400,
        w: S,
        h: S,
        rgba: [(k * 40) as u8, 90, 200, 255].repeat((S * S) as usize),
    };
    let mut app = ClipApp::default();
    app.ui.v = Video::new(ImageId(9), fulgurite::desc::Size { w: S as f32, h: S as f32 });
    app.ui.v.duration_ms = 400;
    let mut host: Host<_, Incremental> = Host::new(app, 400, 400);
    let tx = host.sender();
    let mut canvas = Canvas::new(400, 400);
    let draw = |host: &Host<ClipApp, Incremental>, canvas: &mut Canvas| {
        canvas.render_within_from(&host.list, [0.0, 0.0, 400.0, 400.0], fulgurite::event::App::images(&host.app));
    };
    // Warm: the store's buffer, the list's, the canvas's.
    for k in 0..8 {
        tx.send(frame(k)).expect("capacity");
        host.pump();
        draw(&host, &mut canvas);
    }
    // Iterated by reference and dropped after the count, so the queue of
    // prepared frames frees its own buffer outside the window.
    let mut pending = (8..58).map(frame).collect::<Vec<VideoFrame>>().into_iter();
    let f0 = host.app.st.frame;
    let before = counters();
    for f in pending.by_ref() {
        tx.send(f).expect("capacity");
        host.pump();
        draw(&host, &mut canvas);
    }
    let (n, fr) = (allocs() - before.0, frees() - before.1);
    drop(pending);
    let applied = host.app.st.frame - f0;
    let painted = host.list.cmds.iter().any(|c| matches!(c, fulgurite::Cmd::Image { frame, .. } if *frame == host.app.st.frame));
    println!(
        "a video, 50 frames applied (setup: want 50): {applied}; the list paints the last: {painted}; \
         {n} allocs ({:.2}/frame, bound 0), {fr} frees ({:.2}/frame, bound 1: the message's buffer)",
        n as f64 / 50.0,
        fr as f64 / 50.0
    );
    assert_eq!(applied, 50, "setup: the frames did not all land");
    assert!(painted, "setup: the list does not paint the newest frame");
    assert_eq!(n, 0, "a video frame allocated {n} times over 50 frames on the frame thread");
    assert!(fr <= 50, "a video frame freed {fr} times over 50 frames, more than its own buffer each");
}

/// **The free counter must be able to see a free** — M28/T28.0.
///
/// A counter that never moves is indistinguishable from a counter that
/// does not work, and every assertion above reports zero. This is the
/// other direction: the exact shape M28 introduces, asserted to be
/// visible *before* anything in M28 is built.
///
/// A worker allocates and sends; **this** thread drains and drops. The
/// allocation is charged to the worker's counter and the free to ours,
/// so the frame thread shows `allocs 0, frees N` — a frame that touches
/// the allocator while every existing assertion here reads clean.
///
/// That asymmetry is the whole reason the counter was added. M28's
/// `Host::pump` will drain completed jobs out of exactly such a queue,
/// and `docs/00-handoff-static-tree.md` §3's invariant is that a
/// steady-state frame does not touch the allocator — in either
/// direction.
#[test]
fn the_free_counter_sees_a_drain_that_only_frees() {
    use std::sync::mpsc;

    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    let worker = std::thread::spawn(move || {
        for i in 0..16u8 {
            // Allocated on the worker's thread, so the worker's ALLOCS
            // moves and ours does not.
            let _ = tx.send(vec![i; 64]);
        }
    });
    worker.join().expect("the worker finished");

    let before = counters();
    let mut drained = 0usize;
    while let Ok(v) = rx.try_recv() {
        drained += v.len();
        // `v` drops here, on this thread.
    }
    let after = counters();
    let (a, f) = (after.0 - before.0, after.1 - before.1);

    println!("drained {drained} bytes: allocs {a}, frees {f}");
    assert_eq!(drained, 16 * 64, "setup: every message arrived");
    assert_eq!(a, 0, "the drain must not allocate on this thread; it allocated {a} times");
    assert!(
        f >= 16,
        "the free counter did not see 16 frees from a drain that performs them — it \
         reported {f}, so the counter cannot gate what M28 is about to add"
    );
}

/// **A pump that actually applies deferred results** — M28/T28.2.
///
/// Every case above has `Msg = Never`, so the drain `Host::pump` performs
/// is a `try_recv` on a queue nothing can write to: it proves the drain
/// is free when there is nothing to drain, which is the easy half.
///
/// This is the other half, and it is the one the free counter was added
/// for. The messages are `u32` — no heap payload — so anything the
/// allocator sees here belongs to the **queue**, not to the message. An
/// unbounded `mpsc::channel` allocates a node per send and frees it per
/// receive, which would put a free on the frame thread for every result
/// applied; `sync_channel`'s buffer is allocated once, at construction.
///
/// That difference is the reason `Inbox` is bounded, and it is measured
/// rather than argued: `the_free_counter_sees_a_drain_that_only_frees`
/// above drains sixteen messages out of an **unbounded** `mpsc::channel`
/// and reports `allocs 0, frees 16` — one free per message, on the
/// draining thread. This test drains fifty out of the bounded one and
/// reports `frees 0`. Same counter, same thread, two channel types.
#[test]
fn a_pump_that_applies_results_allocates_nothing() {
    use fulgurite::event::App;
    use fulgurite::prelude::*;

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct DeferUi {
        a: Fixed,
        b: Fixed,
    }

    #[derive(Default)]
    struct Defer {
        ui: DeferUi,
        total: u64,
    }

    impl App for Defer {
    // M33: this app keeps handlers on the whole of itself.
    type State = Self;
    fn state_mut(&mut self) -> &mut Self::State {
        self
    }
        type Tree = DeferUi;
        type Msg = u32;
        fn tree(&self) -> &DeferUi {
            &self.ui
        }
        fn tree_mut(&mut self) -> &mut DeferUi {
            &mut self.ui
        }
        fn apply(this: &mut Self, m: u32) -> bool {
            this.total += m as u64;
            true
        }
    }

    let mut host: Host<Defer, Incremental> = Host::new(Defer::default(), 320, 200);
    let tx = host.sender();
    // Warm: every buffer reaches its steady-state capacity, including
    // the ones a marked-dirty frame grows.
    for i in 0..30u32 {
        tx.send(i).expect("capacity");
        host.pump();
    }

    let before = counters();
    let n = 50u32;
    for i in 0..n {
        tx.send(i).expect("capacity");
        host.pump();
    }
    let after = counters();
    let (a, f) = (after.0 - before.0, after.1 - before.1);

    println!(
        "{n} frames each applying one result: allocs {a}, frees {f} (applied total {})",
        host.app.total
    );
    assert!(host.app.total > 0, "setup: results actually landed");
    assert_eq!(
        (a, f),
        (0, 0),
        "a frame that applies a deferred result touched the allocator: {a} allocs, {f} frees"
    );
}

/// **Taking an empty request queue allocates nothing** — M88/T88.3
/// (`docs/plan-platform-requests.md`). The window calls
/// `Session::take_requests` on every frame, so on an application whose
/// `Requests` is empty it must answer `Vec::new()`, which does not
/// allocate. Setup landed: the arm's `requests()` is `Some`.
/// Injection (T88.3's commit): `take_requests` always calling
/// `Vec::with_capacity(8)` reads 1 alloc and 1 free per
/// frame.
#[test]
fn a_frame_that_takes_an_empty_request_queue_allocates_nothing() {
    use fulgurite::event::App;
    use fulgurite::request::{AnyRequests, Requests};

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct AskUi {
        a: Fixed,
    }

    #[derive(Default)]
    struct Ask {
        ui: AskUi,
        requests: Requests<8>,
    }

    impl App for Ask {
        type State = Self;
        fn state_mut(&mut self) -> &mut Self::State {
            self
        }
        type Tree = AskUi;
        type Msg = fulgurite::event::Never;
        fn tree(&self) -> &AskUi {
            &self.ui
        }
        fn tree_mut(&mut self) -> &mut AskUi {
            &mut self.ui
        }
        fn requests(&mut self) -> Option<&mut AnyRequests> {
            Some(&mut self.requests)
        }
        fn apply(_: &mut Self, m: fulgurite::event::Never) -> bool {
            match m {}
        }
    }

    let mut host: Host<Ask, Incremental> = Host::new(Ask::default(), 320, 200);
    assert!(host.app.requests().is_some(), "setup: the arm's requests() is None");
    for _ in 0..5 {
        host.pump();
        let _ = host.take_requests();
    }
    let n = 100;
    let mut taken = 0;
    let before = counters();
    for _ in 0..n {
        host.pump();
        taken += host.take_requests().len();
    }
    let after = counters();
    let (a, f) = ((after.0 - before.0) as f64 / n as f64, (after.1 - before.1) as f64 / n as f64);
    println!("{n} frames, each pump + take_requests on an empty queue: {a:.2} allocs/frame, {f:.2} frees/frame (bound 0); taken {taken}");
    assert_eq!((a, f), (0.0, 0.0), "taking an empty request queue touched the allocator: {a:.2} allocs, {f:.2} frees per frame");
}

/// **The pixel buffer grows exactly and gives memory back** — M50/T50.0,
/// for R8-F7.
///
/// `Canvas::resize` cleared and `resize`d its `Vec`, so a grow past
/// capacity took `Vec`'s amortised doubling — one pixel wider at 4K
/// reserved a second 4K frame — and a shrink kept whatever it had. A
/// resize is not the steady state (`docs/results-allocation.md`), so
/// this bounds what a resize costs rather than asserting zero: exact
/// growth, memory returned on a large shrink, and a drag that allocates
/// only when it passes what it already holds. Each check prints its
/// capacity beside its length.
/// **A running subscription allocates nothing per pump** — M94/T94.18
/// (R-h-shell-5, `docs/results-review-282f4ac4.md`). The host diffs the
/// application's declared subscriptions against the running set on every
/// pump, idle and skipped frames included, so a clock, a video or a feed
/// running is the steady state of every application that has one. Until
/// T94.18 the diff copied the declared set into a fresh `Vec` each pump:
/// 100 allocations and 100 frees over 100 pumps, against 0 with nothing
/// declared. Setup landed: the subscription is running before and after
/// the measured pumps, and its job is alive (it returns only when told
/// it was stopped, with a ceiling so a broken stop cannot hang the run).
#[test]
fn a_pump_with_a_running_subscription_allocates_nothing() {
    use fulgurite::deferred::{AnyOutbox, AnySubs, Descriptor, Outbox, Subs};
    use fulgurite::event::App;
    use fulgurite::spawn::JobFn;

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct SubUi {
        a: Fixed,
    }

    #[derive(Default)]
    struct Sub {
        ui: SubUi,
        outbox: Outbox<8>,
        subs: Subs<4>,
    }

    fn hold(_d: Descriptor, tx: &fulgurite::inbox::Sender<u64>) {
        // Until stopped; the ceiling is a hang guard, not a timing.
        for _ in 0..60_000 {
            if tx.is_stopped() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    impl App for Sub {
        type State = Self;
        fn state_mut(&mut self) -> &mut Self::State {
            self
        }
        type Tree = SubUi;
        type Msg = u64;
        fn tree(&self) -> &SubUi {
            &self.ui
        }
        fn tree_mut(&mut self) -> &mut SubUi {
            &mut self.ui
        }
        fn apply(_: &mut Self, _: u64) -> bool {
            true
        }
        fn outbox(&mut self) -> Option<&mut AnyOutbox> {
            Some(&mut self.outbox)
        }
        fn subscriptions(&mut self) -> Option<&mut AnySubs> {
            Some(&mut self.subs)
        }
        fn job_for(_d: Descriptor) -> Option<JobFn<u64>> {
            Some(hold)
        }
    }

    let mut host: Host<Sub, Incremental> = Host::new(Sub::default(), 320, 200);
    host.set_spawner(Box::new(fulgurite::spawn::Threads::new(2, 2)));
    let (a0, f0) = per_pump(&mut host, 100);
    host.app.subs.declare(7, 1);
    let (a, f) = per_pump(&mut host, 100);
    let running = host.subscriptions_running();
    println!(
        "100 pumps: nothing declared {a0:.2} allocs, {f0:.2} frees a pump; \
         one subscription running ({running}) {a:.2} allocs, {f:.2} frees a pump (bound 0)"
    );
    assert_eq!(running, 1, "setup: the subscription is running");
    assert_eq!((a0, f0), (0.0, 0.0), "nothing declared: {a0:.2} allocs/pump, {f0:.2} frees/pump");
    assert_eq!((a, f), (0.0, 0.0), "a running subscription: {a:.2} allocs/pump, {f:.2} frees/pump");
    host.app.subs.clear();
    host.pump();
    assert_eq!(host.subscriptions_running(), 0, "the subscription stopped");
}

#[test]
fn resizing_the_canvas_grows_exactly_and_gives_memory_back() {
    use fulgurite_shell::software::Canvas;

    // (1) 4K, then one pixel wider: exact, in one allocation.
    let mut c = Canvas::new(3840, 2160);
    let a = counters();
    c.resize(3841, 2160);
    let n = allocs() - a.0;
    let (len, cap) = (c.pixels.len(), c.pixels.capacity());
    println!("(1) 3840x2160 -> 3841x2160: len {len}, capacity {cap} (bound: capacity == len), {n} allocations (bound 1)");
    assert_eq!((cap, n), (len, 1), "a one-pixel grow at 4K reserved {cap} bytes for {len} in {n} allocations");

    // (2) Shrink to 720p: the 4K reservation goes back.
    c.resize(1280, 720);
    let (len, cap) = (c.pixels.len(), c.pixels.capacity());
    println!("(2) -> 1280x720: len {len}, capacity {cap} (bound: capacity <= 2 x len = {})", 2 * len);
    assert!(cap <= 2 * len, "a shrink to 720p kept {cap} bytes for {len}");

    // (3) A drag of +-1 px around 800x600: an allocation only for a step
    // whose length passes everything the buffer has held since.
    let mut c = Canvas::new(800, 600);
    let (mut high, mut past) = (c.pixels.len(), 0usize);
    let a = counters();
    for k in 0..40u32 {
        let w = if k.is_multiple_of(2) { 801 } else { 800 };
        let h = 600 + (k % 3);
        let want = w as usize * h as usize * 4;
        if want > high {
            past += 1;
            high = want;
        }
        c.resize(w, h);
    }
    let n = allocs() - a.0;
    println!("(3) 40-step drag at 800x600: {n} allocations (bound {past}, the steps past capacity); len {}, capacity {}", c.pixels.len(), c.pixels.capacity());
    assert!(n <= past, "a drag allocated {n} times for {past} steps past capacity");

    // Accept: a resize to the same size allocates nothing.
    let a = counters();
    c.resize(c.width, c.height);
    assert_eq!(allocs() - a.0, 0, "a resize to the same size allocated");
    let _ = frees();
}

/// **The truetype arms — M50/T50.0, for R8-F1.**
///
/// Everything above renders block glyphs on `Canvas::new` and pumps with
/// `BlockMetrics`. A window renders on `Canvas::with_font` and measures
/// with `FontMetrics`, so these three arms draw that path, on the pinned
/// face (`tests/fonts`) so the count does not depend on the machine's
/// fonts. Each asserts its setup first — runs were shaped, the frame
/// really drew text — and prints what the frame did beside the count:
/// runs shaped, glyphs rasterised and glyphs drawn per frame.
///
/// `dev-shape` runs this binary with `--features fonts` by name and
/// `scripts/check_test_counts.sh` refuses it at zero tests, so a feature
/// split cannot compile these out and leave the file green (M43/R17-F1's
/// shape).
#[cfg(feature = "fonts")]
#[path = "fonts/pinned.rs"]
mod pinned;

/// **A warm frame with two shader brackets allocates nothing** — M83/T83.3
/// (`docs/plan-gpu-extension.md`, the allocation gate).
///
/// The uniform bytes go into the list's own `uniforms` buffer, cleared with
/// the frame like `text`, so recording a bracket reuses its capacity. The
/// list is re-recorded every frame, as a host's is, and rasterised; the
/// fallback is a clipped fill. `cfg(fulgurite_shader)` from this crate's
/// `build.rs`; `dev-shape` runs it with `--features fonts,shader` and
/// counts the arm present.
#[cfg(fulgurite_shader)]
mod shader {
    use super::{allocs, counters, frees};
    use fulgurite::display::{Color, DisplayList, ShaderId};
    use fulgurite::Renderer;
    use fulgurite_shell::software::Canvas;

    fn record(list: &mut DisplayList, k: u8) {
        list.clear();
        list.rect([0.0, 0.0, 200.0, 120.0], Color(30, 60, 90, 255));
        for (i, x) in [20.0f32, 110.0].into_iter().enumerate() {
            list.shader([x, 20.0, x + 70.0, 90.0], ShaderId(i as u16), &[k; 16]);
            list.rect([x - 10.0, 10.0, x + 80.0, 100.0], Color(200, 80, 40, 255));
            list.shader_end();
        }
    }

    #[test]
    fn a_frame_with_two_shader_brackets_allocates_nothing() {
        let mut canvas = Canvas::new(200, 120);
        let mut list = DisplayList::new();
        for k in 0..5 {
            record(&mut list, k);
            canvas.render_scene(fulgurite::Scene::whole(&list, 200, 120));
        }
        assert_eq!(list.uniforms.len(), 32, "setup: two brackets of 16 bytes each");
        let before = counters();
        for k in 0..20 {
            record(&mut list, k);
            canvas.render_scene(fulgurite::Scene::whole(&list, 200, 120));
        }
        let (n, f) = (allocs() - before.0, frees() - before.1);
        println!("20 frames with two shader brackets: {n} allocs, {f} frees (bound 0, 0)");
        assert_eq!(
            (n, f),
            (0, 0),
            "20 frames with two shader brackets: {n} allocs ({:.2}/frame), {f} frees ({:.2}/frame)",
            n as f64 / 20.0,
            f as f64 / 20.0
        );
    }
}

#[cfg(feature = "fonts")]
mod truetype {
    use super::{allocs, counters, frees, PlainApp};
    use fulgurite::event::{Event, Key};
    use fulgurite::hatch::List;
    use fulgurite::prelude::*;
    use fulgurite::{Color, Incremental, Renderer};
    use fulgurite_shell::software::Canvas;
    use fulgurite_shell::text::{text_counters, FontMetrics, FontStack, TextCounters};
    use fulgurite_shell::Host;
    use fulgurite_widgets::prelude::*;
    use fulgurite_widgets::TextInput;

    use super::pinned;

    /// The text counters are process-wide and these arms run on threads:
    /// one arm at a time, so a frame's counts are its own. The block-glyph
    /// arms above never shape, so they cannot move them. Shared with
    /// `mod complex` (M81/T81.3).
    use super::truetype_lock::ONE;

    fn face() -> FontStack {
        FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses")
    }

    /// Frames an arm warms through before it counts: enough changing
    /// values to empty the canvas's kept runs at least twice, which each
    /// arm asserts (M92/T92.15).
    const WARM: i64 = 400;

    /// What `frames` frames did, per frame, for the line an arm prints.
    fn per_frame(a: TextCounters, b: TextCounters, frames: usize) -> String {
        let n = frames as f64;
        format!(
            "runs shaped {:.2}/frame, glyphs placed {:.2}/frame, runs measured {:.2}/frame, glyphs rasterised {:.2}/frame, glyphs drawn {:.2}/frame",
            (b.shaped - a.shaped) as f64 / n,
            (b.placed - a.placed) as f64 / n,
            (b.measured - a.measured) as f64 / n,
            (b.rasterised - a.rasterised) as f64 / n,
            (b.drawn - a.drawn) as f64 / n,
        )
    }

    /// **Arm (i): the gate's own `PlainApp`, a changing label every frame,
    /// full redraws.** The review measured 4.60 pump + 25.80 raster
    /// allocations per frame here.
    #[test]
    fn a_truetype_frame_allocates_nothing() {
        let _one = super::lock(&ONE);
        let f = face();
        let mut m = FontMetrics::new(f.clone());
        let mut host: Host<_, Incremental> = Host::new(PlainApp::default(), 320, 200);
        let mut canvas = Canvas::with_font(320, 200, &f);
        // Warm: every digit's glyph seen, and the canvas's kept runs
        // through two resets, so its buffers are the size they stop at
        // (M92/T92.15). Six digits throughout, so the label's own string
        // never grows.
        for i in 0..WARM {
            host.app.count = 100_000 + i;
            host.pump_with(&mut m);
            canvas.render_scene(fulgurite::Scene::whole(&host.list, 320, 200));
        }
        let resets = canvas.kept_run_stats().resets;
        assert!(resets >= 2, "setup: the kept runs reset {resets} times in {WARM} warm frames (want >= 2)");
        let t0 = text_counters();
        let (mut pump, mut raster) = ((0, 0), (0, 0));
        for i in 0..50 {
            // A value no frame has shown: its run is laid out, not found.
            host.app.count = 100_000 + WARM + i;
            let a = counters();
            host.pump_with(&mut m);
            let b = counters();
            canvas.render_scene(fulgurite::Scene::whole(&host.list, 320, 200));
            let c = counters();
            pump = (pump.0 + b.0 - a.0, pump.1 + b.1 - a.1);
            raster = (raster.0 + c.0 - b.0, raster.1 + c.1 - b.1);
        }
        let t1 = text_counters();
        let what = per_frame(t0, t1, 50);
        println!(
            "truetype PlainApp, 50 changing frames: pump allocs {} frees {}, raster allocs {} frees {} (bound 0 each); {what}",
            pump.0, pump.1, raster.0, raster.1
        );
        assert!(t1.shaped - t0.shaped >= 50, "setup: the frames shaped no text ({what})");
        assert!(t1.measured - t0.measured >= 50, "setup: the changing label was never measured ({what})");
        assert!(t1.drawn - t0.drawn >= 50, "setup: no glyph was drawn ({what})");
        assert_eq!((pump, raster), ((0, 0), (0, 0)), "a truetype frame touched the allocator: {what}");
    }

    #[derive(StaticTree, Default)]
    #[widget(row, spacing = 0.0)]
    struct ListRow {
        icon: Fixed,
        name: Label<String>,
    }

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct ListUi {
        items: List<ListRow>,
    }

    #[derive(DeriveApp, Default)]
    struct ListApp {
        #[tree]
        ui: ListUi,
    }

    /// **Arm (ii): a 3000-row list, one row changed per frame, drawn over
    /// the damage regions** — what a window presents. The review measured
    /// 6.00 pump (0.00 since M29 and M34) and 156.00 raster allocations per
    /// frame.
    #[test]
    fn a_truetype_list_with_one_row_changed_allocates_nothing() {
        let _one = super::lock(&ONE);
        let (w, h) = (800u32, 800u32);
        let f = face();
        let mut m = FontMetrics::new(f.clone());
        let mut app = ListApp::default();
        app.ui.items = List::new(
            (0..3000)
                .map(|i| {
                    let mut r = ListRow { icon: Fixed { w: 12.0, h: 12.0 }, ..Default::default() };
                    r.name.set(format!("row number {i} of the list"));
                    r
                })
                .collect(),
        );
        let mut host: Host<_, Incremental> = Host::new(app, w, h);
        let mut canvas = Canvas::with_font(w, h, &f);
        let vp = [0.0, 0.0, w as f32, h as f32];
        host.pump_with(&mut m);
        canvas.render_scene(fulgurite::Scene::whole(&host.list, w, h));
        host.take_damage_for_age(1);
        let mut step = |host: &mut Host<ListApp, Incremental>, canvas: &mut Canvas, k: usize| {
            // A text no frame has shown, so the row is laid out and not
            // found among the canvas's kept runs (M92/T92.15). One length
            // throughout; formatted here, outside the counted span.
            let s = format!("row number 5 of the list, edit {k:05}");
            host.app.ui.items.items[5].name.set_str(&s);
            // A direct write is marked by its writer: since M53/T53.3 an
            // unmarked pump is skipped outright, and this one would damage
            // nothing (the setup assertion below says so). Marked here,
            // outside the counted span; the list has no author id.
            host.invalidate_all();
            let a = counters();
            host.pump_with(&mut m);
            let b = counters();
            let mut regions = 0usize;
            for r in host.take_damage_for_age(1).regions(vp) {
                canvas.clear_within(r, Color(255, 255, 255, 255));
                canvas.render_within(&host.list, r);
                regions += 1;
            }
            let c = counters();
            ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1), regions)
        };
        // Warm until the kept runs have emptied twice, so the canvas's
        // buffers are the size they stop at.
        let mut k = 0;
        while canvas.kept_run_stats().resets < 2 {
            step(&mut host, &mut canvas, k);
            k += 1;
            assert!(k < 5_000, "setup: the kept runs never reset twice in {k} one-row frames");
        }
        let t0 = text_counters();
        let (mut pump, mut raster, mut regions) = ((0, 0), (0, 0), 0);
        for k in k..k + 50 {
            let (p, r, n) = step(&mut host, &mut canvas, k);
            pump = (pump.0 + p.0, pump.1 + p.1);
            raster = (raster.0 + r.0, raster.1 + r.1);
            regions += n;
        }
        let t1 = text_counters();
        let what = per_frame(t0, t1, 50);
        println!(
            "truetype 3000-row list, one row changed, 50 frames over {regions} damage regions: \
             pump allocs {} frees {}, raster allocs {} frees {} (bound 0 each); {what}",
            pump.0, pump.1, raster.0, raster.1
        );
        assert!(regions >= 50, "setup: a changed row damaged nothing ({regions} regions)");
        assert!(t1.shaped - t0.shaped >= 50, "setup: the damaged row was never drawn ({what})");
        assert_eq!((pump, raster), ((0, 0), (0, 0)), "a one-row change touched the allocator: {what}");
    }

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct EditUi {
        #[widget_id("input")]
        input: TextInput,
        #[widget_id("lbl")]
        lbl: Label<String>,
    }

    #[derive(DeriveApp, Default)]
    struct EditApp {
        #[tree]
        ui: EditUi,
    }

    /// One edit cycle that leaves the field as it found it, so a count is
    /// the frames' and not the value's growth: an edit that makes the
    /// string longer allocates for the string, which is the application's
    /// data and not the frame.
    type Cycle = fn(&mut Host<EditApp, Incremental>, &mut FontMetrics);

    fn key(host: &mut Host<EditApp, Incremental>, m: &mut FontMetrics, k: Key) {
        host.post(Event::Key { key: k, down: true });
        host.pump_with(m);
    }

    const CYCLES: &[(&str, Cycle)] = &[
        ("Text then Backspace", |h, m| {
            h.post(Event::Text { ch: 'x' });
            h.pump_with(m);
            key(h, m, Key::Backspace);
        }),
        ("Left then Right", |h, m| {
            key(h, m, Key::Left);
            key(h, m, Key::Right);
        }),
        ("paste \"hello\" then five Backspaces", |h, m| {
            h.paste_with("hello", m);
            for _ in 0..5 {
                key(h, m, Key::Backspace);
            }
        }),
    ];

    /// **Arm (iii): a focused `TextInput`, per event** — typing, caret
    /// moves, deleting and a paste, each cycle drawn over its damage. The
    /// review measured `Text` 7.00 + 106.76, `Left` 0 + 162.00, `Backspace`
    /// 5.66 + 62.28 and a paste 0.08 + 475.56 allocations per event (pump +
    /// raster).
    #[test]
    fn truetype_text_input_events_allocate_nothing() {
        let _one = super::lock(&ONE);
        let (w, h) = (400u32, 120u32);
        let f = face();
        let mut m = FontMetrics::new(f.clone());
        let mut app = EditApp::default();
        app.ui.input.set_str("the quick brown fox");
        app.ui.lbl.set_str("a label beside it");
        let mut host: Host<_, Incremental> = Host::new(app, w, h);
        let mut canvas = Canvas::with_font(w, h, &f);
        let vp = [0.0, 0.0, w as f32, h as f32];
        host.pump_with(&mut m);
        key(&mut host, &mut m, Key::Tab);
        assert!(host.input.focus.is_some(), "setup: Tab focused nothing");
        canvas.render_scene(fulgurite::Scene::whole(&host.list, w, h));
        host.take_damage_for_age(1);
        let mut failures = Vec::new();
        for (name, cycle) in CYCLES {
            let mut run = |host: &mut Host<EditApp, Incremental>, canvas: &mut Canvas| {
                let a = counters();
                cycle(host, &mut m);
                let b = counters();
                let mut regions = 0usize;
                for r in host.take_damage_for_age(1).regions(vp) {
                    canvas.clear_within(r, Color(255, 255, 255, 255));
                    canvas.render_within(&host.list, r);
                    regions += 1;
                }
                let c = counters();
                ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1), regions)
            };
            for _ in 0..2 {
                run(&mut host, &mut canvas);
            }
            let before = host.app.ui.input.as_str().to_string();
            let t0 = text_counters();
            let (mut pump, mut raster, mut regions) = ((0, 0), (0, 0), 0);
            for _ in 0..20 {
                let (p, r, n) = run(&mut host, &mut canvas);
                pump = (pump.0 + p.0, pump.1 + p.1);
                raster = (raster.0 + r.0, raster.1 + r.1);
                regions += n;
            }
            let t1 = text_counters();
            let what = per_frame(t0, t1, 20);
            println!(
                "truetype TextInput, {name}, 20 cycles over {regions} damage regions: \
                 pump allocs {} frees {}, raster allocs {} frees {} (bound 0 each); per cycle: {what}",
                pump.0, pump.1, raster.0, raster.1
            );
            assert_eq!(host.app.ui.input.as_str(), before, "setup: {name} did not leave the field as it found it");
            assert!(regions >= 20, "setup: {name} damaged nothing ({regions} regions)");
            // Drawn, not laid out: a cycle returns to texts the canvas
            // has kept, so its rasters place nothing (M92/T92.15).
            assert!(t1.drawn > t0.drawn, "setup: {name} drew no text ({what})");
            if (pump, raster) != ((0, 0), (0, 0)) {
                failures.push(format!("{name}: pump {pump:?}, raster {raster:?}"));
            }
        }
        let _ = (allocs(), frees());
        assert!(failures.is_empty(), "a text-input event touched the allocator: {failures:?}");
    }
}

// ---- M97/T97.13: one arm per event variant ----------------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct VarUi {
    #[widget_id("field")]
    field: fulgurite_widgets::TextInput<String>,
    #[widget_id("one")]
    one: Button<VarApp>,
    #[widget_id("two")]
    two: Button<VarApp>,
    #[widget_id("count")]
    count: Label<String>,
    #[widget_id("rows")]
    rows: Repeat<Row, ()>,
}

/// `Reloadable` because the host-entry arms open it as a window program,
/// which a `reload` build requires (`program::WindowApp`); so not `Default`
/// (M31/T31.2's refusal): [`var_app`] builds it.
#[derive(DeriveApp, fulgurite::Reloadable)]
struct VarApp {
    #[tree]
    #[reload(fresh)]
    ui: VarUi,
    #[bind(ui.count, "clicks: {}")]
    #[reload(fresh)]
    clicks: i64,
}

type VarHost<I> = Host<VarApp, Incremental, I>;

fn var_host<I: fulgurite::invalidate::Invalidation + Default>() -> VarHost<I> {
    let app = var_app();
    let mut h: VarHost<I> = Host::new(app, 320, 400);
    // A viewport, so the wheel has somewhere to scroll.
    h.set_stylesheet(VAR_SHEET);
    h.pump();
    h.pump();
    h
}

const VAR_SHEET: &[fulgurite::Rule] =
    &[fulgurite::Rule::new(fulgurite::Selector::Id("rows"), fulgurite::Patch::new().height(fulgurite::Length::Fixed(120.0)))];

fn var_app() -> VarApp {
    let mut app = VarApp { ui: VarUi::default(), clicks: 0 };
    // The field's value has its room already: typing grows the string, the
    // application's data, which steady state is not about (the plan's
    // per-arm definition). A cycle leaves its length as it found it.
    app.ui.field.set_str(&"x".repeat(64));
    app.ui.field.set_str("abc");
    app.ui.one.label = "one";
    app.ui.two.label = "two";
    app.ui.one.on_click = Some(|a: &mut VarApp, _: &fulgurite::EventCtx| a.clicks = (a.clicks + 1) % 5);
    app.ui.two.on_click = Some(|a: &mut VarApp, _: &fulgurite::EventCtx| a.clicks = (a.clicks + 4) % 5);
    // Rows that draw, so a scroll changes pixels; the bind copies into the
    // row's own string (steady state once warm).
    app.ui.rows = Repeat::new(1_000, 20.0, |r: &mut Row, i: usize, _: &()| {
        r.name.set_str(["zero", "one", "two", "three", "four"][i % 5]);
    });
    app
}

fn centre_of<I: fulgurite::invalidate::Invalidation>(h: &VarHost<I>, wid: &str) -> (f32, f32) {
    let i = fulgurite::style::index_of_wid(<VarUi as Widget>::SUB_TABLE, wid).expect(wid);
    let s = h.states[i];
    (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
}

/// One variant's steady state: `measured` runs the event of the variant and
/// the pump it owes, counted; `around` returns the host to where it was
/// (uncounted), so the cycle can repeat. `k` alternates between two
/// targets, so every counted event changes something.
struct VarArm<I: fulgurite::invalidate::Invalidation> {
    name: &'static str,
    /// The `Event` kind it delivers (M98/T98.15); `None` for a host entry
    /// that is not an event (a composition, a paste).
    kind: Option<fulgurite::event::EventKind>,
    measured: fn(&mut VarHost<I>, usize) -> bool,
    around: fn(&mut VarHost<I>, usize),
    /// **The reason column** (M98/T98.15): how the kind is delivered and
    /// whether it must change a frame.
    why: Why,
}

/// How an arm delivers its kind.
#[derive(Clone, Copy)]
enum Why {
    /// Posted as itself; at least half its counted events change a frame.
    Direct,
    /// Never enqueued by a host: `dispatch` or the driver synthesizes it
    /// from the input the arm counts, which must change a frame as Direct.
    Via(&'static str),
    /// Changes no pixel of this tree by design, and why: its zero is
    /// measured all the same, and it must change no frame at all.
    Quiet(&'static str),
}

fn key_tap<I: fulgurite::invalidate::Invalidation>(h: &mut VarHost<I>, k: Key) {
    h.post(Event::Key { key: k, down: true });
    h.pump();
    h.post(Event::Key { key: k, down: false });
    h.pump();
}

fn focus_field<I: fulgurite::invalidate::Invalidation>(h: &mut VarHost<I>) {
    let f = fulgurite::style::index_of_wid(<VarUi as Widget>::SUB_TABLE, "field").unwrap() as u32;
    if h.input.focus != Some(f) {
        h.action(f, fulgurite::Action::Focus);
        h.pump();
    }
}

fn var_arms<I: fulgurite::invalidate::Invalidation>() -> Vec<VarArm<I>> {
    use fulgurite::event::{Composition, PointerButton};
    fn at<I: fulgurite::invalidate::Invalidation>(h: &VarHost<I>, k: usize) -> (f32, f32) {
        centre_of(h, if k.is_multiple_of(2) { "one" } else { "two" })
    }
    vec![
        VarArm {
            name: "PointerMove",
            kind: Some(fulgurite::event::EventKind::PointerMove),
            why: Why::Direct,
            measured: |h, k| {
                let (x, y) = at(h, k);
                h.post(Event::PointerMove { x, y });
                h.pump()
            },
            around: |_, _| {},
        },
        VarArm {
            name: "PointerDown",
            kind: Some(fulgurite::event::EventKind::PointerDown),
            why: Why::Direct,
            measured: |h, k| {
                let (x, y) = at(h, k);
                h.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 });
                h.pump()
            },
            around: |h, k| {
                let (x, y) = at(h, k);
                h.post(Event::PointerUp { x, y, button: PointerButton::Left });
                h.pump();
            },
        },
        VarArm {
            name: "PointerUp",
            kind: Some(fulgurite::event::EventKind::PointerUp),
            why: Why::Direct,
            measured: |h, k| {
                let (x, y) = at(h, k);
                h.post(Event::PointerUp { x, y, button: PointerButton::Left });
                h.pump()
            },
            around: |h, k| {
                let (x, y) = at(h, k + 1);
                h.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 });
                h.pump();
            },
        },
        VarArm {
            name: "Scroll",
            kind: Some(fulgurite::event::EventKind::Scroll),
            why: Why::Direct,
            measured: |h, k| {
                // Just inside its top: a repeater as tall as its content
                // has its centre far below the window.
                let i = fulgurite::style::index_of_wid(<VarUi as Widget>::SUB_TABLE, "rows").unwrap();
                let (x, y) = (h.states[i].pos.x + 10.0, h.states[i].pos.y + 10.0);
                h.post(Event::Scroll { x, y, dx: Default::default(), dy: if k.is_multiple_of(2) { -60.0 } else { 60.0 } });
                h.pump()
            },
            around: |_, _| {},
        },
        VarArm {
            name: "Key",
            kind: Some(fulgurite::event::EventKind::Key),
            why: Why::Direct,
            measured: |h, k| {
                h.post(Event::Key { key: if k.is_multiple_of(2) { Key::Left } else { Key::Right }, down: true });
                h.pump()
            },
            around: |h, k| {
                focus_field(h);
                h.post(Event::Key { key: if k.is_multiple_of(2) { Key::Left } else { Key::Right }, down: false });
                h.pump();
            },
        },
        VarArm {
            name: "Text",
            kind: Some(fulgurite::event::EventKind::Text),
            why: Why::Direct,
            measured: |h, _| {
                h.post(Event::Text { ch: 'x' });
                h.pump()
            },
            around: |h, _| {
                focus_field(h);
                key_tap(h, Key::Backspace);
            },
        },
        VarArm {
            name: "Preedit",
            kind: None,
            why: Why::Direct,
            measured: |h, k| {
                h.compose(Composition::Preedit(if k.is_multiple_of(2) { "p" } else { "" }, None));
                h.pump()
            },
            around: |h, _| focus_field(h),
        },
        VarArm {
            name: "Commit",
            kind: None,
            why: Why::Direct,
            measured: |h, _| {
                h.compose(Composition::Commit("c"));
                h.pump()
            },
            around: |h, _| {
                focus_field(h);
                key_tap(h, Key::Backspace);
            },
        },
        VarArm {
            name: "Paste",
            kind: None,
            why: Why::Direct,
            measured: |h, _| {
                h.paste("v");
                h.pump()
            },
            around: |h, _| {
                focus_field(h);
                key_tap(h, Key::Backspace);
            },
        },
        VarArm {
            name: "Action::Default",
            kind: Some(fulgurite::event::EventKind::Action),
            why: Why::Direct,
            measured: |h, k| {
                let wid = if k.is_multiple_of(2) { "one" } else { "two" };
                let i = fulgurite::style::index_of_wid(<VarUi as Widget>::SUB_TABLE, wid).unwrap() as u32;
                h.action(i, fulgurite::Action::Default);
                h.pump()
            },
            around: |_, _| {},
        },
        VarArm {
            name: "Action::Focus",
            kind: Some(fulgurite::event::EventKind::Action),
            why: Why::Direct,
            measured: |h, k| {
                let wid = if k.is_multiple_of(2) { "one" } else { "two" };
                let i = fulgurite::style::index_of_wid(<VarUi as Widget>::SUB_TABLE, wid).unwrap() as u32;
                h.action(i, fulgurite::Action::Focus);
                h.pump()
            },
            around: |_, _| {},
        },
        // ---- M98/T98.15: the kinds T97.13's arms did not deliver ----
        VarArm {
            name: "PointerCancel",
            kind: Some(fulgurite::event::EventKind::PointerCancel),
            why: Why::Direct,
            measured: |h, k| {
                let (x, y) = at(h, k);
                h.post(Event::PointerCancel { x, y });
                h.pump()
            },
            around: |h, k| {
                let (x, y) = at(h, k + 1);
                h.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 });
                h.pump();
            },
        },
        VarArm {
            name: "PointerLeft",
            kind: Some(fulgurite::event::EventKind::PointerLeft),
            why: Why::Direct,
            measured: |h, _| {
                h.post(Event::PointerLeft);
                h.pump()
            },
            around: |h, k| {
                let (x, y) = at(h, k + 1);
                h.post(Event::PointerMove { x, y });
                h.pump();
            },
        },
        VarArm {
            name: "Hover",
            kind: Some(fulgurite::event::EventKind::Hover),
            why: Why::Via("`dispatch` offers it with every move over a node while nothing is captured; the arm moves between the two buttons"),
            measured: |h, k| {
                let (x, y) = at(h, k);
                h.post(Event::PointerMove { x, y });
                h.pump()
            },
            around: |_, _| {},
        },
        VarArm {
            name: "Focus",
            kind: Some(fulgurite::event::EventKind::Focus),
            why: Why::Via("`dispatch` sends it to the node focus left and the one it reached; the arm moves focus between the two buttons by press"),
            measured: |h, k| {
                let (x, y) = at(h, k);
                h.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 });
                h.pump()
            },
            around: |h, k| {
                let (x, y) = at(h, k);
                h.post(Event::PointerUp { x, y, button: PointerButton::Left });
                h.pump();
            },
        },
        VarArm {
            name: "Leave",
            kind: Some(fulgurite::event::EventKind::Leave),
            why: Why::Via("`dispatch` sends it to the node a move left; the arm moves off a button to the window's empty foot and back"),
            measured: |h, k| {
                let (x, y) = if k.is_multiple_of(2) { (300.0, 395.0) } else { at(h, 0) };
                h.post(Event::PointerMove { x, y });
                h.pump()
            },
            around: |_, _| {},
        },
        VarArm {
            name: "ScrollEnd",
            kind: Some(fulgurite::event::EventKind::ScrollEnd),
            why: Why::Quiet("sent by the driver's tick once no wheel came for SCROLL_END_MS; this tree's repeater keeps no momentum and nothing here springs back on it"),
            measured: |h, _| {
                h.tick(fulgurite::event::SCROLL_END_MS + 1.0);
                h.pump()
            },
            around: |h, k| {
                let i = fulgurite::style::index_of_wid(<VarUi as Widget>::SUB_TABLE, "rows").unwrap();
                let (x, y) = (h.states[i].pos.x + 10.0, h.states[i].pos.y + 10.0);
                h.post(Event::Scroll { x, y, dx: Default::default(), dy: if k.is_multiple_of(2) { -60.0 } else { 60.0 } });
                h.pump();
                h.take_damage_for_age(1);
            },
        },
        VarArm {
            name: "Linger",
            kind: Some(fulgurite::event::EventKind::Linger),
            why: Why::Quiet("sent by the driver's tick once the pointer rested for LINGER_MS; nothing in this tree opens a tooltip on it"),
            measured: |h, _| {
                h.tick(fulgurite::event::LINGER_MS + 1.0);
                h.pump()
            },
            around: |h, k| {
                let (x, y) = at(h, k + 1);
                h.post(Event::PointerMove { x, y });
                h.pump();
                h.take_damage_for_age(1);
            },
        },
        VarArm {
            name: "Reveal",
            kind: Some(fulgurite::event::EventKind::Reveal),
            why: Why::Via("the driver sends it up the focus's ancestors after input aimed at the focus; the arm types into the focused field (Key's caret steps)"),
            measured: |h, k| {
                h.post(Event::Key { key: if k.is_multiple_of(2) { Key::Left } else { Key::Right }, down: true });
                h.pump()
            },
            around: |h, k| {
                focus_field(h);
                h.post(Event::Key { key: if k.is_multiple_of(2) { Key::Left } else { Key::Right }, down: false });
                h.pump();
            },
        },
        VarArm {
            name: "Touch",
            kind: Some(fulgurite::event::EventKind::Touch),
            why: Why::Direct,
            measured: |h, k| {
                let (x, y) = at(h, 0);
                let phase = if k.is_multiple_of(2) { fulgurite::event::TouchPhase::Begin } else { fulgurite::event::TouchPhase::End };
                h.post(Event::Touch { id: 1, x, y, phase });
                h.pump()
            },
            around: |_, _| {},
        },
        VarArm {
            name: "Modifiers",
            kind: Some(fulgurite::event::EventKind::Modifiers),
            why: Why::Quiet("a modifier alone changes no state this tree paints"),
            measured: |h, k| {
                h.post(Event::Modifiers(if k.is_multiple_of(2) { fulgurite::event::Mods::SHIFT } else { fulgurite::event::Mods::NONE }));
                h.pump()
            },
            around: |_, _| {},
        },
        VarArm {
            name: "Visibility",
            kind: Some(fulgurite::event::EventKind::Visibility),
            why: Why::Via("sent when a watched node crosses the fold, which a scroll does; this tree watches none, so the arm prices the scroll, and `a_frame_carrying_a_visibility_change_allocates_nothing` prices the delivery itself"),
            measured: |h, k| {
                let i = fulgurite::style::index_of_wid(<VarUi as Widget>::SUB_TABLE, "rows").unwrap();
                let (x, y) = (h.states[i].pos.x + 10.0, h.states[i].pos.y + 10.0);
                h.post(Event::Scroll { x, y, dx: Default::default(), dy: if k.is_multiple_of(2) { -60.0 } else { 60.0 } });
                h.pump()
            },
            around: |_, _| {},
        },
        VarArm {
            name: "ContextRequest",
            kind: Some(fulgurite::event::EventKind::ContextRequest),
            why: Why::Quiet("no widget here opens a context menu, so the request is declined"),
            measured: |h, k| {
                let (x, y) = at(h, k);
                h.post(Event::ContextRequest { x, y });
                h.pump()
            },
            around: |_, _| {},
        },
        VarArm {
            name: "Menu",
            kind: Some(fulgurite::event::EventKind::Menu),
            why: Why::Quiet("a menu command: this application binds none"),
            measured: |h, k| {
                h.post(Event::Menu { id: 1 + (k % 2) as u32, from: fulgurite::menu::MenuSource::Tray });
                h.pump()
            },
            around: |_, _| {},
        },
        VarArm {
            name: "Theme",
            kind: Some(fulgurite::event::EventKind::Theme),
            why: Why::Quiet("the platform's light or dark switch: this host follows no system theme (a `Program` with `.on_theme` answers it; a bare `Host` keeps its palette)"),
            measured: |h, k| {
                h.post(Event::Theme { dark: k.is_multiple_of(2) });
                h.pump()
            },
            around: |_, _| {},
        },
        VarArm {
            name: "Navigate",
            kind: Some(fulgurite::event::EventKind::Navigate),
            why: Why::Quiet("back or forward (M104/T104.20): addressed to the program's hook, which this host has none of, and to no node"),
            measured: |h, k| {
                h.post(Event::Navigate { forward: k.is_multiple_of(2) });
                h.pump()
            },
            around: |_, _| {},
        },
    ]
}

/// Every arm on a fresh host of strategy `I`: `(name, allocs, frees,
/// frames that changed)` over 40 counted events, after 20 warm cycles.
type ArmRow = (&'static str, Why, usize, usize, usize);

fn run_var_arms<I: fulgurite::invalidate::Invalidation + Default>() -> Vec<ArmRow> {
    let mut out = Vec::new();
    for arm in var_arms::<I>() {
        let mut h = var_host::<I>();
        (arm.around)(&mut h, 1);
        for k in 0..20 {
            (arm.measured)(&mut h, k);
            (arm.around)(&mut h, k);
        }
        let len = h.app.ui.field.as_str().len();
        let (mut a, mut f, mut changed) = (0, 0, 0);
        for k in 0..40 {
            h.take_damage_for_age(1);
            let c0 = counters();
            (arm.measured)(&mut h, k);
            let c1 = counters();
            (a, f) = (a + c1.0 - c0.0, f + c1.1 - c0.1);
            // Whether the counted event changed a frame: its damage, read
            // outside the count.
            changed += !matches!(h.take_damage_for_age(1), fulgurite::Damage::None) as usize;
            (arm.around)(&mut h, k);
        }
        assert_eq!(h.app.ui.field.as_str().len(), len, "setup: {} did not leave the field as it found it", arm.name);
        out.push((arm.name, arm.why, a, f, changed));
    }
    out
}

/// **One arm per event variant the event matrix drives, in steady state,
/// each 0 allocations and 0 frees** — M97/T97.13 (R-k-shell-3,
/// `docs/plan-review-fixes-a24949d4.md`).
///
/// M96/T96.12's `view_pending` take was a frame kind no arm covered, and its
/// guard was a scan of one spelling. The arms are the matrix's variants:
/// the pointer's move, press and release over two buttons, the wheel over a
/// repeater, a key (the caret's Left and Right), a typed character, a
/// preedit and a commit, a paste, and the two AT actions. Each counted
/// event is followed by what returns the host to where it was, uncounted
/// (a release after a press, a Backspace after a character), so the field's
/// string, whose room is reserved, is the same length every cycle: typing
/// grows the application's data, which steady state is not about. Every
/// arm must also have damaged the frame on at least half its events, or it
/// priced a no-op. Both strategies.
///
/// **Since M98/T98.15 the rows are core's `EventKind::ALL`** (R-m-gates-5,
/// `docs/plan-review-fixes-f0cbf519.md`): a kind with no arm fails by name,
/// and a new `Event` variant joins `ALL` by construction. Each arm carries
/// a reason column ([`Why`]): a kind no host enqueues is priced through
/// the input that synthesizes it, and a kind that changes no pixel of this
/// tree says why and must change no frame. The host's own entries are the
/// `session` module's arms below.
#[test]
fn every_event_variant_allocates_nothing_in_steady_state() {
    // M98/T98.15: an arm per kind of core's `EventKind::ALL`, which a new
    // `Event` variant joins by construction (M98/T98.0).
    let arms = var_arms::<Everything>();
    let missing: Vec<_> = fulgurite::event::EventKind::ALL.iter().filter(|k| !arms.iter().any(|a| a.kind == Some(**k))).collect();
    println!("event kinds: {} in EventKind::ALL, {} arms", fulgurite::event::EventKind::ALL.len(), arms.len());
    assert!(missing.is_empty(), "event kinds with no alloc arm: {missing:?}");
    let mut bad = Vec::new();
    for (strategy, rows) in [
        ("boundaries", run_var_arms::<fulgurite::invalidate::Boundaries<256>>()),
        ("everything", run_var_arms::<Everything>()),
    ] {
        for (name, why, a, f, changed) in rows {
            let note = match why {
                Why::Direct => String::new(),
                Why::Via(w) => format!(" (synthesized: {w})"),
                Why::Quiet(w) => format!(" (quiet by design: {w})"),
            };
            println!("{strategy}: {name}: 40 events, allocs {a} frees {f} (bound 0 each), {changed} changed a frame{note}");
            match why {
                Why::Direct | Why::Via(_) => assert!(changed >= 20, "setup: {strategy} {name} changed a frame on {changed} of 40 events"),
                // A quiet kind that changes frames is not quiet: its reason
                // is stale.
                Why::Quiet(q) => assert!(changed == 0, "{strategy} {name} is listed quiet ({q}) and changed a frame on {changed} of 40 events"),
            }
            if (a, f) != (0, 0) {
                bad.push(format!("{strategy}: {name}: allocs {a} frees {f}"));
            }
        }
    }
    let _ = (allocs(), frees());
    assert!(bad.is_empty(), "an event variant touched the allocator in steady state: {bad:#?}");
}

/// A poisoned lock is still a lock: one arm failing must not fail the
/// next one for a reason that is not its own.
#[cfg(feature = "fonts")]
fn lock(m: &'static std::sync::Mutex<()>) -> std::sync::MutexGuard<'static, ()> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// **`Shaping::Complex` frames** — M81/T81.3 (`docs/plan-shaped-paint.md`,
/// `docs/results-allocation.md` M81/T81.3).
///
/// The shaper keeps its parsed faces, shape plans, buffer and scratch in
/// the canvas's and the measurer's `ShapeScratch`, so a steady frame on a
/// `Complex` stack touches the allocator no more than a `Basic` one:
///
/// - a changing left-to-right label that needs the shaper (a combining
///   mark), full redraws: **0** (no right-to-left character, so no
///   `ParagraphBidiInfo` is built); and plain Latin, which since K81a's response
///   never reaches the shaper: **0**, through fontdue;
/// - a still right-to-left screen, drawn over its damage: **0**;
/// - a changing right-to-left label, drawn over its damage: exactly what
///   `unicode_bidi` allocates for each run the shaper laid out — one
///   `ParagraphBidiInfo` (and, before M99/T99.13, one `visual_runs` per
///   line), counted here by calling it on the same strings — and nothing
///   else. The file's one text
///   budget, with its reopen condition in the results doc: a bidi pass
///   into caller-kept buffers would make it 0.
///
/// Injection (T81.3's commit): build a shape plan per call instead of
/// from the scratch; the left-to-right arm prints its allocations.
#[cfg(feature = "shaping")]
mod complex {
    use super::{counters, PlainApp};
    use fulgurite::prelude::*;
    use fulgurite::{Color, Incremental, Renderer};
    use fulgurite_shell::software::Canvas;
    use fulgurite_shell::fonts::Shaping;
    use fulgurite_shell::text::{text_counters, FontMetrics, FontStack};
    use fulgurite_shell::Host;
    use fulgurite_widgets::prelude::*;

    use super::pinned;

    fn face() -> FontStack {
        FontStack::from_static(pinned::bytes(), None).expect("the pinned face parses").with_shaping(Shaping::Complex)
    }

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct MarkUi {
        #[widget_id("value")]
        value: Label<String>,
    }

    #[derive(DeriveApp, Default)]
    struct MarkApp {
        #[tree]
        ui: MarkUi,
    }

    /// Thirty values of one shape, each with a combining acute, so every
    /// run needs the shaper (`needs_shaping`) and none needs `unicode_bidi`.
    /// Plain Latin no longer reaches the shaper at all since K81a's
    /// response, so it could not exercise the shaper's kept scratch.
    fn marked(i: usize) -> String {
        format!("cafe\u{301} {i:04}")
    }

    #[test]
    fn a_changing_left_to_right_label_on_a_complex_stack_allocates_nothing() {
        let _one = super::lock(&super::truetype_lock::ONE);
        let f = face();
        let mut m = FontMetrics::new(f.clone());
        let mut host: Host<_, Incremental> = Host::new(MarkApp::default(), 320, 200);
        let mut canvas = Canvas::with_font(320, 200, &f);
        // The 50 counted values first, so the glyph cache has every glyph
        // of theirs at the third it lands on; then 400 more, so the
        // canvas's kept runs have emptied twice, their buffers have stopped
        // growing and the counted values are no longer among them
        // (M92/T92.15). Each counted frame then lays its run out through
        // the shaper on the paint side too, which the kept runs' own count
        // of runs laid out says below.
        let mut values: Vec<String> = (0..450).map(marked).collect();
        for v in values[400..].iter().chain(&values[..400]) {
            host.app.ui.value.set_str(v);
            assert!(host.invalidate("value"), "setup: #value is not addressable");
            host.pump_with(&mut m);
            canvas.render_scene(fulgurite::Scene::whole(&host.list, 320, 200));
        }
        let resets = canvas.kept_run_stats().resets;
        assert!(resets >= 2, "setup: the kept runs reset {resets} times in 400 warm frames (want >= 2)");
        let laid_out = canvas.kept_run_stats().misses;
        let t0 = text_counters();
        let (mut pump, mut raster) = ((0, 0), (0, 0));
        for i in 0..50 {
            let v = std::mem::take(&mut values[400 + i]);
            host.app.ui.value.set_str(&v);
            values[400 + i] = v;
            assert!(host.invalidate("value"), "setup: #value is not addressable");
            let a = counters();
            host.pump_with(&mut m);
            let b = counters();
            canvas.render_scene(fulgurite::Scene::whole(&host.list, 320, 200));
            let c = counters();
            pump = (pump.0 + b.0 - a.0, pump.1 + b.1 - a.1);
            raster = (raster.0 + c.0 - b.0, raster.1 + c.1 - b.1);
        }
        let t1 = text_counters();
        let (shaped, bidi) = (t1.complex - t0.complex, t1.bidi - t0.bidi);
        println!(
            "Complex, changing combining-mark label, 50 frames: pump allocs {} frees {}, raster allocs {} frees {} \
             (bound 0 each); {:.2} runs through the shaper per frame (setup >= 1), {bidi} through unicode_bidi (setup 0)",
            pump.0, pump.1, raster.0, raster.1, shaped as f64 / 50.0
        );
        let laid_out = canvas.kept_run_stats().misses - laid_out;
        assert_eq!(laid_out, 50, "setup: the canvas laid out {laid_out} runs in 50 counted frames (want 50: none found kept)");
        // Twice a frame: once measured, once placed for the raster.
        assert!(shaped >= 100, "setup: the Complex frames went through the shaper {shaped} times in 50 frames (want >= 100: a measure and a raster each)");
        assert_eq!(bidi, 0, "setup: a left-to-right label went through unicode_bidi");
        assert_eq!((pump, raster), ((0, 0), (0, 0)), "a Complex left-to-right frame touched the allocator");
    }

    /// **Plain Latin under `Complex` takes fontdue's path** — K81a's
    /// response: `PlainApp`'s changing label reaches the shaper 0 times and
    /// allocates nothing, as under `Basic`.
    #[test]
    fn a_changing_latin_label_on_a_complex_stack_takes_fontdue_and_allocates_nothing() {
        let _one = super::lock(&super::truetype_lock::ONE);
        let f = face();
        let mut m = FontMetrics::new(f.clone());
        let mut host: Host<_, Incremental> = Host::new(PlainApp::default(), 320, 200);
        let mut canvas = Canvas::with_font(320, 200, &f);
        // Warm and counted as `a_truetype_frame_allocates_nothing` is: the
        // kept runs through two resets, then values no frame has shown.
        for i in 0..400 {
            host.app.count = 100_000 + i;
            host.pump_with(&mut m);
            canvas.render_scene(fulgurite::Scene::whole(&host.list, 320, 200));
        }
        let resets = canvas.kept_run_stats().resets;
        assert!(resets >= 2, "setup: the kept runs reset {resets} times in 400 warm frames (want >= 2)");
        let t0 = text_counters();
        let (mut pump, mut raster) = ((0, 0), (0, 0));
        for i in 0..50 {
            host.app.count = 100_400 + i;
            let a = counters();
            host.pump_with(&mut m);
            let b = counters();
            canvas.render_scene(fulgurite::Scene::whole(&host.list, 320, 200));
            let c = counters();
            pump = (pump.0 + b.0 - a.0, pump.1 + b.1 - a.1);
            raster = (raster.0 + c.0 - b.0, raster.1 + c.1 - b.1);
        }
        let t1 = text_counters();
        println!(
            "Complex PlainApp, 50 changing frames: pump allocs {} frees {}, raster allocs {} frees {} (bound 0 each); \
             {} runs through the shaper (bound 0), {:.2} runs shaped per frame (setup >= 1)",
            pump.0, pump.1, raster.0, raster.1, t1.complex - t0.complex, (t1.shaped - t0.shaped) as f64 / 50.0
        );
        assert!(t1.shaped - t0.shaped >= 50, "setup: the frames painted no text");
        assert_eq!(t1.complex - t0.complex, 0, "plain Latin went through the shaper under Complex");
        assert_eq!((pump, raster), ((0, 0), (0, 0)), "a Complex Latin frame touched the allocator");
    }

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct RtlUi {
        #[widget_id("title")]
        title: Label,
        #[widget_id("rtl")]
        rtl: Label<String>,
    }

    #[derive(DeriveApp, Default)]
    struct RtlApp {
        #[tree]
        ui: RtlUi,
    }

    /// Two right-to-left values of one shape: same length, same bidi
    /// classes, so each costs `unicode_bidi` the same.
    const VALUES: [&str; 2] = ["\u{5e9}\u{5dc}\u{5d5}\u{5dd} \u{5e2}\u{5d5}\u{5dc}\u{5dd}", "\u{5e2}\u{5d5}\u{5dc}\u{5dd} \u{5e9}\u{5dc}\u{5d5}\u{5dd}"];

    /// What `unicode_bidi` allocates for one single-line run of `text`, as
    /// the shaper calls it: one `ParagraphBidiInfo` per paragraph (since
    /// M99/T99.12 the shaper splits paragraphs itself). No `visual_runs`:
    /// since M99/T99.13 a line is reordered in a scratch the shaper keeps,
    /// which allocates nothing once warm (the base's two a line, the
    /// paragraph's levels cloned and the runs, are gone).
    fn bidi_allocs(text: &str) -> usize {
        let a = counters().0;
        let info = unicode_bidi::ParagraphBidiInfo::new(text, None);
        let n = counters().0 - a;
        drop(info);
        n
    }

    /// One frame over its damage; (allocs, frees) of pump and raster.
    fn frame(host: &mut Host<RtlApp, Incremental>, m: &mut FontMetrics, canvas: &mut Canvas) -> ((usize, usize), (usize, usize), usize) {
        let vp = [0.0, 0.0, 320.0, 120.0];
        let a = counters();
        host.pump_with(m);
        let b = counters();
        let mut regions = 0;
        for r in host.take_damage_for_age(1).regions(vp) {
            canvas.clear_within(r, Color(255, 255, 255, 255));
            canvas.render_within(&host.list, r);
            regions += 1;
        }
        let c = counters();
        ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1), regions)
    }

    #[test]
    fn right_to_left_frames_allocate_only_inside_unicode_bidi() {
        let _one = super::lock(&super::truetype_lock::ONE);
        let f = face();
        let mut m = FontMetrics::new(f.clone());
        let mut app = RtlApp::default();
        app.ui.title = Label::new("Inbox");
        app.ui.rtl.set(VALUES[0].to_owned());
        let mut host: Host<_, Incremental> = Host::new(app, 320, 120);
        let mut canvas = Canvas::with_font(320, 120, &f);
        canvas.clear(Color(255, 255, 255, 255));
        host.pump_with(&mut m);
        canvas.render_scene(fulgurite::Scene::whole(&host.list, 320, 120));
        host.take_damage_for_age(1);
        let per_run: Vec<usize> = VALUES.iter().map(|v| bidi_allocs(v)).collect();
        assert!(per_run.iter().all(|&n| n == per_run[0] && n > 0), "setup: the two values cost bidi {per_run:?}");
        let per_run = per_run[0];

        // A changing right-to-left label.
        let change = |host: &mut Host<RtlApp, Incremental>, m: &mut FontMetrics, canvas: &mut Canvas, k: usize| {
            host.app.ui.rtl.set_str(VALUES[k % 2]);
            assert!(host.invalidate("rtl"), "setup: #rtl is not addressable");
            frame(host, m, canvas)
        };
        for k in 0..10 {
            change(&mut host, &mut m, &mut canvas, k);
        }
        let t0 = text_counters();
        let (mut pump, mut raster, mut regions) = ((0, 0), (0, 0), 0);
        for k in 0..40 {
            let (p, r, n) = change(&mut host, &mut m, &mut canvas, k);
            pump = (pump.0 + p.0, pump.1 + p.1);
            raster = (raster.0 + r.0, raster.1 + r.1);
            regions += n;
        }
        let t1 = text_counters();
        let (shaped, bidi) = ((t1.complex - t0.complex) as usize, (t1.bidi - t0.bidi) as usize);
        let allocs = pump.0 + raster.0;
        println!(
            "Complex, changing RTL label, 40 frames over {regions} damage regions: pump allocs {} frees {}, \
             raster allocs {} frees {}; {shaped} runs through the shaper, {bidi} of them ordered by unicode_bidi \
             x {per_run} unicode_bidi allocations per run = {} (bound: allocs == that)",
            pump.0,
            pump.1,
            raster.0,
            raster.1,
            bidi * per_run
        );
        assert!(regions >= 40, "setup: the changes damaged nothing ({regions} regions)");
        assert!(bidi >= 40, "setup: the changed label was not laid out through unicode_bidi ({bidi} of {shaped} runs)");
        assert_eq!(allocs, bidi * per_run, "a changing RTL label allocated outside unicode_bidi");

        // A still right-to-left screen.
        let (mut pump, mut raster) = ((0, 0), (0, 0));
        for _ in 0..40 {
            let (p, r, _) = frame(&mut host, &mut m, &mut canvas);
            pump = (pump.0 + p.0, pump.1 + p.1);
            raster = (raster.0 + r.0, raster.1 + r.1);
        }
        let held = host.list.cmds.iter().any(|c| matches!(c, fulgurite::Cmd::Text { text, .. } if host.list.str_of(*text) == VALUES[1]));
        println!(
            "Complex, still RTL screen, 40 frames: pump allocs {} frees {}, raster allocs {} frees {} (bound 0 each); \
             the list holds the RTL run: {held}",
            pump.0, pump.1, raster.0, raster.1
        );
        assert!(held, "setup: the still screen holds no right-to-left run");
        assert_eq!((pump, raster), ((0, 0), (0, 0)), "a still RTL screen touched the allocator");
    }
}

/// The lock the truetype arms share — `mod truetype`'s, reachable from
/// `mod complex`, whose arms read the same process-wide text counters.
#[cfg(feature = "fonts")]
mod truetype_lock {
    pub static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
}

/// **What the window asks a session after each frame allocates nothing**
/// — M92/T92.68 (R-g-desk-13).
///
/// The window's event-loop callback is entered by no headless test, so its
/// per-frame allocation (the title, re-asked after every frame as an owned
/// `String`) was never counted. This drives a `Session` through the calls
/// the window makes around each frame, in its order: the frame, the
/// title, the cursor, the next deadline and the poll, the backlog, the
/// requests and the damage, for 100 still frames of a program with a
/// constant title. The bound is zero, and the count is printed beside it.
#[cfg(feature = "session")]
mod session_after_frame {
    use super::counters;
    use fulgurite::prelude::*;
    use fulgurite_shell::program::{application, Lifecycle, OpenProgram};
    use fulgurite_widgets::prelude::*;

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct StillUi {
        shown: Label,
    }

    #[derive(Default, fulgurite::Reloadable)]
    struct Still {
        #[reload(fresh)]
        ui: StillUi,
    }

    impl App for Still {
        type State = Self;
        fn state_mut(&mut self) -> &mut Self {
            self
        }
        type Tree = StillUi;
        type Msg = ();
        fn tree(&self) -> &StillUi {
            &self.ui
        }
        fn tree_mut(&mut self) -> &mut StillUi {
            &mut self.ui
        }
        fn apply(_: &mut Self, _: ()) -> bool {
            false
        }
    }

    #[test]
    fn the_calls_a_window_makes_after_a_still_frame_allocate_nothing() {
        let p = application(Still::default).title("still").size(320, 200);
        let mut s = (Box::new(p) as Box<dyn OpenProgram>).session(false, None);
        // Warm: the first frames lay out and fill every cache.
        for _ in 0..5 {
            s.frame(16.0, 320, 200);
            let _ = s.title();
            let _ = s.take_requests();
        }
        let shown: String = s.title().to_string();
        let before = counters();
        let mut same = 0;
        for _ in 0..100 {
            s.frame(16.0, 320, 200);
            let title = s.title();
            same += usize::from(title == shown.as_str());
            core::hint::black_box(s.cursor());
            core::hint::black_box(s.next_deadline_ms());
            core::hint::black_box(s.poll_ms());
            core::hint::black_box(s.more_deferred());
            core::hint::black_box(s.take_requests().len());
            core::hint::black_box(s.damage());
        }
        let after = counters();
        let (allocs, frees) = (after.0 - before.0, after.1 - before.1);
        println!(
            "100 still frames and the calls after each: allocs {allocs} ({:.2} a frame), frees {frees} (bound 0 each); \
             the title read {shown:?} every time: {same} of 100",
            allocs as f64 / 100.0
        );
        assert_eq!(same, 100, "setup: the title changed under a constant program");
        assert_eq!((allocs, frees), (0, 0), "what the window asks after a still frame touched the allocator");
    }

    // ---- M98/T98.15: one arm per host entry ---------------------------------

    include!("support/session_entries.rs");
    session_entries!(session_entry_enum);

    use fulgurite_shell::session::{Offscreen, Session};

    /// What an entry may allocate and free per call in steady state, and
    /// why: `(allocs, frees, reason)`. `(0, 0, "")` for every entry that
    /// keeps nothing for its caller. **A cell that allocates by design says
    /// so and is bounded at that**, not exempted (the plan's reason column).
    fn bound(e: SessionEntry) -> (usize, usize, &'static str) {
        use SessionEntry as E;
        match e {
            E::list | E::take_damage_for_age | E::timings | E::images => (0, 0, ""),
            E::post | E::has_focus | E::focus | E::compose | E::caret_rect => (0, 0, ""),
            E::copy => (1, 1, "the selected text, handed to the caller as its own `String` (the clipboard's), and dropped here"),
            E::paste => (0, 0, ""),
            E::set_scale | E::scale | E::to_logical | E::resize | E::set_insets => (0, 0, ""),
            E::lifecycle | E::frame | E::failed | E::retry | E::title | E::cursor => (0, 0, ""),
            E::next_deadline_ms | E::poll_ms | E::poll | E::more_deferred | E::set_waker | E::page => (0, 0, ""),
            E::agent if cfg!(feature = "agent") => (
                764,
                764,
                "`ui.getTree`'s reply: the tree as JSON, built per request for a development endpoint (`docs/results-agent-cost.md`); measured on this tree",
            ),
            E::agent => (1, 1, "the reply, a `String` the window sends: without `agent` it is the refusal"),
            E::agent_frame_done => (0, 0, ""),
            E::save | E::take_restore_log | E::reissued | E::repaint_all | E::damage => (0, 0, ""),
            E::a11y_tree if cfg!(feature = "a11y") => (
                50,
                50,
                "the accessibility tree, built when the platform asks for one (never per frame); measured on this tree",
            ),
            E::a11y_tree | E::a11y_action | E::shape | E::wants_quit | E::font_source | E::set_fonts | E::shaders => (0, 0, ""),
            E::take_requests | E::answer | E::tray_model | E::menu_state | E::start_carried | E::forget_held_keys => (0, 0, ""),
        }
    }

    struct Wake;
    impl fulgurite::inbox::Waker for Wake {
        fn wake(&self) {}
    }

    /// Call `e` once, the `k`th time: arguments alternate so each call has
    /// something to do.
    fn call(e: SessionEntry, s: &mut dyn Session, screen: &mut Offscreen, waker: &std::sync::Arc<dyn fulgurite::inbox::Waker>, k: usize) {
        use core::hint::black_box as bb;
        use SessionEntry as E;
        let odd = !k.is_multiple_of(2);
        match e {
            E::list => drop(bb(s.list().len())),
            E::take_damage_for_age => drop(bb(s.take_damage_for_age(1))),
            E::timings => drop(bb(s.timings())),
            E::images => drop(bb(s.images().is_some())),
            E::post => s.post(fulgurite::Event::Key { key: if odd { fulgurite::Key::Left } else { fulgurite::Key::Right }, down: true }),
            E::copy => drop(bb(s.copy())),
            E::has_focus => drop(bb(s.has_focus())),
            E::focus => drop(bb(s.focus())),
            E::paste => drop(bb(s.paste("v"))),
            E::compose => drop(bb(s.compose(fulgurite::event::Composition::Preedit(if odd { "p" } else { "" }, None)))),
            E::caret_rect => drop(bb(s.caret_rect())),
            E::set_scale => s.set_scale(if odd { 2.0 } else { 1.0 }),
            E::scale => drop(bb(s.scale())),
            E::to_logical => drop(bb(s.to_logical(10.0, 10.0))),
            E::resize => s.resize(if odd { 300 } else { 320 }, 400),
            E::set_insets => s.set_insets([0, if odd { 10 } else { 0 }, 0, 0]),
            E::lifecycle => drop(bb(s.lifecycle(if odd { Lifecycle::Suspended } else { Lifecycle::Resumed }))),
            E::frame => drop(bb(s.frame(16.0, 320, 400))),
            E::failed => drop(bb(s.failed())),
            E::retry => drop(bb(s.retry())),
            E::title => drop(bb(s.title().len())),
            E::cursor => drop(bb(s.cursor())),
            E::next_deadline_ms => drop(bb(s.next_deadline_ms())),
            E::poll_ms => drop(bb(s.poll_ms())),
            E::poll => drop(bb(s.poll())),
            E::more_deferred => drop(bb(s.more_deferred())),
            E::set_waker => s.set_waker(waker.clone()),
            E::page => drop(bb(s.page())),
            E::agent => drop(bb(s.agent(r#"{"jsonrpc":"2.0","id":1,"method":"ui.getTree","params":{}}"#, screen))),
            E::agent_frame_done => s.agent_frame_done(fulgurite_shell::session::FrameTimes::default()),
            E::save => drop(bb(s.save())),
            E::take_restore_log => drop(bb(s.take_restore_log())),
            E::reissued => drop(bb(s.reissued())),
            E::repaint_all => s.repaint_all(),
            E::damage => drop(bb(s.damage())),
            E::a11y_tree => drop(bb(s.a11y_tree().is_some())),
            E::a11y_action => drop(bb(s.a11y_action(1, fulgurite::Action::Default))),
            E::shape => drop(bb(s.shape())),
            E::wants_quit => drop(bb(s.wants_quit())),
            E::font_source => drop(bb(s.font_source())),
            E::set_fonts => s.set_fonts(None),
            E::shaders => drop(bb(s.shaders())),
            E::take_requests => drop(bb(s.take_requests().len())),
            E::answer => s.answer(7, fulgurite::request::Answer::Refused(fulgurite::request::Refusal::Unsupported)),
            E::tray_model => drop(bb(s.tray_model().is_some())),
            E::menu_state => drop(bb(s.menu_state())),
            E::start_carried => s.start_carried(),
            E::forget_held_keys => s.forget_held_keys(),
        }
    }

    /// What returns the session to where it was after a call, uncounted:
    /// a paste's character taken back out, so the field's string (whose
    /// room is reserved) is the same length every call.
    fn after(e: SessionEntry, s: &mut dyn Session) {
        if e == SessionEntry::paste {
            s.post(fulgurite::Event::Key { key: fulgurite::Key::Backspace, down: true });
            s.post(fulgurite::Event::Key { key: fulgurite::Key::Backspace, down: false });
        }
    }

    /// **One arm per host entry, each at its bound** — M98/T98.15
    /// (`docs/plan-review-fixes-f0cbf519.md`, R-m-gates-5).
    ///
    /// The entries are `Session`'s and `FrameSource`'s methods, from the
    /// list the compiler holds to both traits (`support/session_entries.rs`,
    /// M98/T98.4), and [`bound`] decides each exhaustively. Each runs on a
    /// fresh session of the per-kind arms' program (a focused field, two
    /// buttons, a scrolled repeater): 20 calls to warm, then 40 counted, a
    /// frame after each (uncounted, so the call's own cost is what is read).
    #[test]
    fn every_host_entry_allocates_at_its_bound_in_steady_state() {
        use super::{var_app, VAR_SHEET};
        let mut bad = Vec::new();
        let waker: std::sync::Arc<dyn fulgurite::inbox::Waker> = std::sync::Arc::new(Wake);
        for &e in SessionEntry::ALL {
            let p = application(var_app).style(VAR_SHEET).size(320, 400);
            let mut s = (Box::new(p) as Box<dyn OpenProgram>).session(false, None);
            let mut screen = Offscreen::new(320, 400, None);
            for _ in 0..3 {
                s.frame(16.0, 320, 400);
            }
            let f = <super::VarUi as fulgurite::Widget>::SUB_TABLE.iter().position(|d| d.wid == "field").unwrap() as u32;
            s.post(fulgurite::Event::Action { node: f, action: fulgurite::Action::Focus });
            s.frame(16.0, 320, 400);
            assert_eq!(s.focus(), Some(f), "setup: the field is not focused");
            // Its text selected, so `copy` has something to hand over.
            s.post(fulgurite::Event::Modifiers(fulgurite::event::Mods::CTRL));
            s.post(fulgurite::Event::Key { key: fulgurite::Key::Char('a'), down: true });
            s.post(fulgurite::Event::Key { key: fulgurite::Key::Char('a'), down: false });
            s.post(fulgurite::Event::Modifiers(fulgurite::event::Mods::NONE));
            s.frame(16.0, 320, 400);
            if e == SessionEntry::copy {
                assert_eq!(s.copy().as_deref(), Some("abc"), "setup: the field's text is not selected");
            }
            if e == SessionEntry::paste {
                // Collapse the selection, so a paste inserts and a
                // Backspace takes it back out.
                s.post(fulgurite::Event::Key { key: fulgurite::Key::End, down: true });
                s.post(fulgurite::Event::Key { key: fulgurite::Key::End, down: false });
                s.frame(16.0, 320, 400);
                assert_eq!(s.paste("v"), Some(1), "setup: a paste into the field inserted nothing");
                after(e, &mut *s);
                s.frame(16.0, 320, 400);
            }
            for k in 0..20 {
                call(e, &mut *s, &mut screen, &waker, k);
                after(e, &mut *s);
                s.frame(16.0, 320, 400);
            }
            let (mut a, mut fr) = (0, 0);
            for k in 0..40 {
                let c0 = counters();
                call(e, &mut *s, &mut screen, &waker, k);
                let c1 = counters();
                (a, fr) = (a + c1.0 - c0.0, fr + c1.1 - c0.1);
                after(e, &mut *s);
                s.frame(16.0, 320, 400);
            }
            let (ba, bf, why) = bound(e);
            println!(
                "entry {e:?}: 40 calls, allocs {a} frees {fr} (bound {} and {}){}",
                ba * 40,
                bf * 40,
                if why.is_empty() { String::new() } else { format!(" -- by design: {why}") }
            );
            if a > ba * 40 || fr > bf * 40 {
                bad.push(format!("{e:?}: allocs {a} frees {fr}, bound {} and {}", ba * 40, bf * 40));
            }
        }
        assert!(bad.is_empty(), "a host entry touched the allocator past its bound in steady state: {bad:#?}");
    }

}
