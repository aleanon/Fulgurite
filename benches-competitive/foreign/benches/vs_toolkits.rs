//! **Vendored for fulgurite's comparison** (M92/T92.1, R-g-critic-1): the
//! foreign half of Lumen's `benches/vs_toolkits.rs`, so the arm builds from this
//! repository alone. Copied from the Lumen checkout at `63f9e43` plus that
//! checkout's uncommitted `BENCH_SIZES` override, which is what the
//! 2026-09-08 and 2026-09-22 runs used. **What was removed is every Lumen
//! arm** and the `NullRenderer` only they used; the code that remains is
//! unchanged. Lumen's own arms still run from a Lumen checkout, through
//! `competitors.sh`, and print a named skip without one. Provenance and
//! licences: `foreign/Cargo.toml`. The header below is the original's, and
//! where it describes the Lumen side it describes the file this came from.
//!
//! BENCH3 — Lumen vs **masonry** (Xilem's widget layer) on full-frame cost.
//!
//! Companion to `vs_iced.rs`; same sizes, same 400x800 viewport, same Lumen
//! side. Read that file's header for the methodology.
//!
//! # Why masonry rather than xilem
//!
//! `xilem` is the reactive view layer; `masonry` is the widget tree, layout,
//! paint and accessibility beneath it, and it is the part with a headless
//! harness (`TestHarness`, the one Xilem's own test suite uses). So this
//! measures Xilem's *lower half*. That understates a full Xilem frame, which
//! also diffs a view tree — stated here rather than buried, because it is the
//! one asymmetry that flatters masonry against Lumen's `pump()`.
//!
//! # The stopping point, and how it is enforced
//!
//! `TestHarness::render()` calls `render_root.redraw()` — which builds a vello
//! `Scene` and an AccessKit tree update — and *then* rasterizes that scene on
//! the GPU through vello. Rasterizing would repeat the egui mistake of
//! charging one side for work the other never does.
//!
//! masonry reads `SKIP_RENDER_TESTS`, and when it is set `render()` returns a
//! 1x1 placeholder **after** `redraw()` and the AccessKit update. That is the
//! matched stopping point: scene built, accessibility tree updated, nothing
//! rasterized — the direct counterpart of Lumen's display list plus semantics
//! tree under `NullRenderer`.
//!
//! The bench sets that variable itself (see `main`), so the measurement cannot
//! silently drift into including a GPU round trip.
//!
//! # Fairness note masonry earns
//!
//! Unlike iced, masonry **does** maintain an accessibility tree every frame,
//! so this is the first comparison where Lumen is not paying for a11y alone.

use criterion::{criterion_group, criterion_main, Criterion};
// `Widget` is imported for its `with_auto_id()` method, not named directly.
use masonry::core::{NewWidget, Widget, WidgetTag};
use masonry::testing::TestHarness;
use masonry::theme::default_property_set;
use masonry::widgets::{Flex, Label};

const SIZES: [usize; 6] = [100, 250, 500, 1000, 2000, 3000];

/// The size sweep, overridable from the environment.
///
/// Restored 2026-09-08 for the UI-size sweep. The arrays above are still the
/// defaults and an **unset** `BENCH_SIZES` reproduces the run behind
/// `docs/report-framework-benchmarks-2026-08.md` and lumen-static's
/// `docs/results-competitive.md` exactly. The variable only selects WHICH N
/// are visited; it changes nothing about what a single iteration measures,
/// which is the property those reports' comparability rests on.
fn sizes(var: &str, default: &[usize]) -> Vec<usize> {
    match std::env::var(var) {
        Ok(s) if !s.trim().is_empty() => s
            .split_whitespace()
            .map(|v| {
                v.parse().unwrap_or_else(|_| panic!("{var}: expected space-separated integers, got {v:?}"))
            })
            .collect(),
        _ => default.to_vec(),
    }
}
const VIEW_W: f64 = 400.0;
const VIEW_H: f64 = 800.0;

fn masonry_frame(c: &mut Criterion) {
    let mut g = c.benchmark_group("frame/masonry");
    for n in sizes("BENCH_SIZES", &SIZES) {
        let tag: WidgetTag<Label> = WidgetTag::new("counter");
        let mut flex = Flex::column().with_child(NewWidget::new_with_tag(
            Label::new("counter: 0"),
            tag,
        ));
        for i in 1..n {
            flex = flex.with_child(Label::new(format!("row {i}")).with_auto_id());
        }
        let root = flex.with_auto_id();
        let mut h = TestHarness::create_with_size(
            default_property_set(),
            root,
            masonry::kurbo::Size::new(VIEW_W, VIEW_H),
        );
        let _ = h.render(); // warm, as the Lumen side is warmed by its first pump
        let mut bump = 0i64;
        g.bench_function(format!("{n}_rows"), |b| {
            b.iter(|| {
                bump += 1;
                h.edit_widget(tag, |mut l| {
                    Label::set_text(&mut l, format!("counter: {bump}"));
                });
                let _ = h.render();
            });
        });
    }
    g.finish();
}

fn main() {
    // Enforced here, not left to the caller: without it `render()` submits the
    // vello scene to the GPU and this stops measuring the same thing as the
    // Lumen side. See the header.
    // SAFETY: single-threaded, before any bench thread starts.
    unsafe { std::env::set_var("SKIP_RENDER_TESTS", "1") };
    benches();
    Criterion::default().configure_from_args().final_summary();
}

criterion_group!(benches, masonry_frame);
