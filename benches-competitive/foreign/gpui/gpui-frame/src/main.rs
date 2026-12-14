//! GPUI's frame arm for fulgurite's comparison -- M102/T102.17 (the
//! owner's request, 2026-12-15). Written here, for this comparison; it has
//! no counterpart in Lumen. GPUI itself is pinned by version and checksum in
//! `../Cargo.lock` and never vendored (provenance: `../../Cargo.toml`).
//!
//! The same workload and reporting shape as `slint-frame`, `gtk/frame.c`
//! and fulgurite's own arm: N text rows in a column 400 px wide in a 400x800
//! window, row 0's text replaced each iteration (`point`) or every row's
//! (`churn`), the minimum of ITERS iterations after 20 warm-ups. One line
//! per number, `gpui/<metric>   <value> us   (<n> rows)`.
//!
//! # Where it stops: the matched point, no raster
//!
//! A frame is what GPUI's own frame callback runs between a `cx.notify()`
//! and `present()` (`Window::draw`, gpui 0.3.0's `window.rs`): the view's
//! `render` builds the element tree of N rows, taffy lays it out, prepaint
//! and paint walk every element, and paint inserts each glyph's sprite into
//! the window's `Scene`. The timed span is one `cx.update` that sets the
//! state and calls `cx.notify()`: in test mode `App::flush_effects` (gpui
//! 0.3.0's `app.rs`) ends it by running `window.draw(cx).clear(cx)` for the
//! dirty window, which is that callback without its `present()`. **Nothing
//! is presented**: nothing is rasterised into a surface and nothing reaches
//! a GPU. That is the stopping point of iced (`draw` into a renderer's
//! layers), masonry (a vello `Scene`) and fulgurite's `+paint` row.
//!
//! The window is GPUI's own `TestPlatform` window (`test-support`), which
//! has no surface and no renderer, so it needs no display and no adapter.
//!
//! # Real text shaping, not the test platform's stub
//!
//! `TestPlatform::new` installs `NoopTextSystem`, whose `layout_line` gives
//! every character the same advance and shapes nothing. That is the iced
//! null-renderer trap (`../../benches/vs_iced.rs`) in GPUI's clothes, so it
//! is not used: the context is built with `build_with_text_system` over
//! `gpui_renderer_wgpu::CosmicTextSystem`, the cosmic-text/swash system
//! GPUI's Linux platform itself installs (`gpui_platform_linux`), loading
//! the machine's fonts. Only its text system is used; `wgpu` is linked and
//! never initialised. The arm asserts the shaping is real (below).
//!
//! What paint does with a glyph is GPUI's production path: resolve it in
//! the window's glyph cache, rasterising it with swash into the sprite
//! atlas the first time it is seen (the warm-ups see every glyph this
//! workload uses), and insert a sprite primitive into the scene. A
//! primitive whose clipped bounds are empty -- a row below the 800 px
//! window -- is dropped by `Scene::insert_primitive` after it was resolved.
//!
//! # What is asserted, so a frame in which nothing happened prints nothing
//!
//! - every timed iteration ran the view's `render` exactly once, inside the
//!   timer: the change reached a frame, and no second draw (the one the
//!   first draft of this arm added by hand, beside the flush's) ran in it;
//! - a probe frame (untimed, after the run) reports exactly N laid-out
//!   rows, each with a positive height;
//! - the text is shaped by a real face: row 1's line, read back from the
//!   window's line-layout cache, has one glyph per character and advances
//!   that differ by more than a pixel (`NoopTextSystem` gives 9.60..9.60),
//!   and row 1 was laid out as wide as that line, to a pixel. The glyph
//!   count, the advances and both widths are printed.
//!
//! # Unfairness, both directions
//!
//! **Against GPUI:** its frame always renders the whole root view; the
//! workload is one view of N rows, which is how a list written without
//! `uniform_list` (GPUI's virtualised list) is built. A real GPUI app would
//! virtualise a long list and lay out only the visible rows; so would a
//! fulgurite one (`Repeat`). Neither arm here virtualises.
//!
//! **For GPUI:** its line-layout cache keeps the previous frame's shaped
//! lines and reuses any whose text and style did not change, so in `point`
//! only the changed row is shaped again (in `churn`, every row is). iced
//! keeps each paragraph in its widget tree and fulgurite memoises text
//! measurement the same way, so this is the comparison's normal case, not a
//! GPUI advantage. GPUI also drops off-window glyphs from the scene after
//! resolving them; the others clip later or not at all.
//!
//! The test platform's foreground executor is deterministic and runs no
//! background work during the timed span; GPUI's Linux platform would run
//! the same `draw` on its main thread.
use std::time::Instant;

use gpui::{
    div, px, size, AnyWindowHandle, AppContext, Bounds, Context, IntoElement, ParentElement,
    Pixels, Render, Styled, TestAppContext, TestDispatcher, Window,
};
use gpui_renderer_wgpu::CosmicTextSystem;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

const W: f32 = 400.0;
const H: f32 = 800.0;
const WARMUP: u64 = 20;

/// The family `.SystemUIFont` (GPUI's default) resolves to. GPUI's Linux
/// platform names "IBM Plex Sans", which is not installed on the reference
/// machine; this is what `fc-match sans-serif` answers there. On a machine
/// without it cosmic-text falls back to another system face, which the
/// shaping assertions still hold to being a real one.
const FAMILY: &str = "Noto Sans";

/// Row `i`'s text: row 0 carries the counter (`point`), or every row
/// carries it (`churn`). One allocation per row per frame, as iced's
/// `format!` per row is.
fn row_text(i: usize, bump: u64, churn: bool) -> String {
    if churn {
        format!("row {i} v{bump}")
    } else if i == 0 {
        format!("counter: {bump}")
    } else {
        format!("row {i}")
    }
}

struct Rows {
    n: usize,
    bump: u64,
    churn: bool,
    renders: u64,
    /// Set for the untimed probe frame only, so the measured frames carry no
    /// listener.
    probe: Option<Rc<RefCell<Vec<Bounds<Pixels>>>>>,
}

impl Render for Rows {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.renders += 1;
        let (bump, churn) = (self.bump, self.churn);
        let rows = (0..self.n).map(move |i| div().child(row_text(i, bump, churn)));
        let col = div()
            .flex()
            .flex_col()
            // Rows are as wide as their text, as iced's `text` (Shrink) is in
            // its fixed-width column: the probe reads a row's width as its
            // shaped line's.
            .items_start()
            .w(px(W))
            .text_size(px(16.0))
            .children(rows);
        match &self.probe {
            Some(sink) => {
                let sink = sink.clone();
                col.on_children_prepainted(move |bounds, _, _| *sink.borrow_mut() = bounds)
            }
            None => col,
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let n: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(3000);
    let iters: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(200);
    let churn = args.next().as_deref() == Some("churn");
    assert!(n >= 2, "the shaping probe reads row 1: N must be at least 2, got {n}");

    let family = FAMILY;
    let text_system = Arc::new(CosmicTextSystem::new(family));
    let mut cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, text_system);
    let handle = cx.open_window(size(px(W), px(H)), |_, _| Rows {
        n,
        bump: 0,
        churn,
        renders: 0,
        probe: None,
    });
    let view = handle.root(&mut cx).expect("the root view");
    let any: AnyWindowHandle = handle.into();
    let opened = cx.read(|cx| view.read(cx).renders);

    // One frame: the state change and the draw it causes. In test mode,
    // `App::flush_effects` (gpui 0.3.0's `app.rs`) ends every update by
    // running `update_window(.., |_, window, cx| window.draw(cx).clear(cx))`
    // for each dirty window -- the calls GPUI's platform frame callback makes
    // before `present()` (`window.rs`, `on_request_frame`), without the
    // `present()`. So the update is the frame. Returns microseconds and
    // whether `render` ran exactly once inside it.
    let frame = |cx: &mut TestAppContext, k: u64| -> (f64, bool) {
        let before = cx.read(|cx| view.read(cx).renders);
        let t = Instant::now();
        cx.update(|cx| {
            view.update(cx, |v, cx| {
                v.bump = k;
                cx.notify();
            })
        });
        let us = t.elapsed().as_secs_f64() * 1e6;
        let after = cx.read(|cx| view.read(cx).renders);
        (us, after == before + 1)
    };

    for k in 0..WARMUP {
        frame(&mut cx, k);
    }
    let (mut best, mut rendered) = (f64::INFINITY, 0u64);
    for k in 0..iters {
        let (us, once) = frame(&mut cx, 100 + k);
        best = best.min(us);
        rendered += once as u64;
    }
    let renders = cx.read(|cx| view.read(cx).renders);

    // The probe frame: untimed, with the listener on.
    let sink = Rc::new(RefCell::new(Vec::new()));
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.probe = Some(sink.clone());
            cx.notify();
        })
    });
    let rows = sink.borrow().clone();
    let laid = rows.len();
    let tall = rows.iter().filter(|b| b.size.height > px(0.0)).count();
    let column: f32 = rows.iter().map(|b| f32::from(b.size.height)).sum();

    // Row 1's line, from the window's own line-layout cache: the same text,
    // size and style the frame shaped, so this is the frame's entry.
    let bump = cx.read(|cx| view.read(cx).bump);
    let text = row_text(1, bump, churn);
    let line = cx
        .update_window(any, |_, window, _| {
            let run = window.text_style().to_run(text.len());
            window.text_system().layout_line(text.as_str(), px(16.0), &[run], None)
        })
        .expect("the window");
    let glyphs: Vec<f32> =
        line.runs.iter().flat_map(|r| r.glyphs.iter()).map(|g| f32::from(g.position.x)).collect();
    let mut advances: Vec<f32> = glyphs.windows(2).map(|p| p[1] - p[0]).collect();
    advances.push(f32::from(line.width) - glyphs.last().copied().unwrap_or(0.0));
    let (lo, hi) = advances.iter().fold((f32::INFINITY, 0.0f32), |(l, h), &a| (l.min(a), h.max(a)));
    let row1 = f32::from(rows[1].size.width);
    let shaped = f32::from(line.width);

    eprintln!(
        "gpui: {laid} rows laid out ({tall} with height), column {column:.0} px; \
         renders inside the timer {rendered} of {iters} ({} after opening); \
         face '{family}': {text:?} shaped to {} glyphs, advances {lo:.2}..{hi:.2} px, \
         line {shaped:.2} px, row 1 laid out {row1:.2} px wide",
        renders - opened,
        glyphs.len()
    );
    assert_eq!(laid, n, "the probe frame laid out {laid} rows for {n}: the rows were not built");
    assert_eq!(tall, n, "{} of {n} rows have no height", n - tall);
    assert_eq!(
        rendered, iters,
        "render ran once inside the timed draw on {rendered} of {iters} iterations: \
         the change did not reach the frame, or something drew it outside the timer"
    );
    assert_eq!(
        renders - opened,
        WARMUP + iters,
        "render ran {} times for {} frames",
        renders - opened,
        WARMUP + iters
    );
    assert_eq!(glyphs.len(), text.chars().count(), "{text:?} shaped to {} glyphs", glyphs.len());
    // `NoopTextSystem` gives every character the same advance; a
    // proportional face does not give 'w' and ' ' the same one.
    assert!(
        hi - lo > 1.0,
        "every glyph of {text:?} advances {lo:.3}..{hi:.3} px: equal advances are the \
         test platform's stub, not a face"
    );
    assert!(
        (row1 - shaped).abs() <= 1.0,
        "row 1 was laid out {row1:.2} px wide and its shaped line is {shaped:.2} px: \
         the frame did not lay out the text this probe shaped"
    );

    let what = if churn { "ALL rows: update+draw" } else { "update+draw (no present)" };
    println!("gpui/{what:<26} {best:9.1} us   ({n} rows)");
}
