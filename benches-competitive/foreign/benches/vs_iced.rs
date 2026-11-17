//! **Vendored for fulgurite's comparison** (M92/T92.1, R-g-critic-1): the
//! foreign half of Lumen's `benches/vs_iced.rs`, so the arm builds from this
//! repository alone. Copied from the Lumen checkout at `63f9e43` plus that
//! checkout's uncommitted `BENCH_SIZES` override, which is what the
//! 2026-09-08 and 2026-09-22 runs used. **What was removed is every Lumen
//! arm** and the `NullRenderer` only they used; the code that remains is
//! unchanged. Lumen's own arms still run from a Lumen checkout, through
//! `competitors.sh`, and print a named skip without one. Provenance and
//! licences: `foreign/Cargo.toml`. The header below is the original's, and
//! where it describes the Lumen side it describes the file this came from.
//!
//! BENCH2 — Lumen vs **iced** on full-view build time.
//!
//! Companion to `vs_egui.rs`, and it inherits that file's methodology whole:
//! same sizes, same 400x800 viewport, same Lumen side, same matched-stopping-
//! point discipline. Read its header first; only the differences are restated.
//!
//! # Why iced is a more informative comparison than egui
//!
//! egui is immediate-mode, so it legitimately skips the reconciliation Lumen
//! does on purpose — a real difference, but an architectural one that no amount
//! of optimisation closes. iced is **retained and reactive** like Lumen: it
//! builds a widget tree, diffs it against the previous one, lays it out, then
//! draws. That makes it the closer peer, and a gap against it is an
//! optimisation backlog rather than a category difference.
//!
//! # The stopping point
//!
//! * **Lumen** — `pump()` with `NullRenderer`: build, reconcile, lay out
//!   (taffy), paint to a display list, rebuild the semantics tree. Stops at the
//!   display list.
//! * **iced** — rebuild the `Element` tree, `Tree::diff` it, `layout()`, then
//!   `draw()` into an `iced_tiny_skia::Renderer`. Stops at that renderer's
//!   primitive layers.
//!
//! Neither rasterizes and neither submits to a GPU.
//!
//! # The trap this file exists to avoid
//!
//! `iced_core` ships a null renderer — `impl Renderer for ()` — and it is the
//! obvious thing to reach for. It sets `type Paragraph = ()`, so **text shaping
//! becomes a no-op**. An N-row *text* list benchmarked against it would compare
//! Lumen's parley/swash shaping against iced doing nothing, and would have
//! produced a flattering number that meant nothing. `iced_tiny_skia` is used
//! instead because its `text::Renderer` has a real cosmic-text `Paragraph`, so
//! both sides shape every row. This is the same failure the egui harness
//! already made once, in the other direction.
//!
//! # Unfairness, both directions
//!
//! **Against Lumen:** it rebuilds the semantics tree (accessibility + agent
//! surface) every frame; iced has no equivalent, so Lumen pays for a feature
//! iced does not offer.
//!
//! **Against iced:** `Tree::diff` is called every iteration, which is what a
//! real iced app does, but the widget tree here is structurally identical
//! frame to frame, so diffing is its cheapest case. Lumen's reconciliation is
//! likewise in its cheap case. Symmetric.
//!
//! **Neither culls.** Both lay out all N rows in a 400x800 viewport.

use criterion::{criterion_group, criterion_main, Criterion};
use iced_core::{
    layout::{self, Limits},
    mouse, renderer as core_renderer,
    widget::Tree,
    Element, Font, Length, Pixels, Rectangle, Theme,
};

/// Identical to `vs_egui.rs` so the two tables can be read side by side.
const SIZES: [usize; 8] = [100, 250, 500, 750, 1000, 1400, 2000, 3000];

/// Sizes for the churn groups. Fewer points: the churn measurement is about
/// the SHAPE of the difference between steady state and worst case, and four
/// points across a 30x range show that without doubling an already long run.
const CHURN_SIZES: [usize; 4] = [100, 500, 1000, 3000];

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
const VIEW_W: f32 = 400.0;
const VIEW_H: f32 = 800.0;

type IcedElement<'a> = Element<'a, (), Theme, iced_tiny_skia::Renderer>;

/// The same N rows, one of which carries a counter that changes per iteration.
fn iced_view<'a>(n: usize, bump: i64) -> IcedElement<'a> {
    let rows: Vec<IcedElement<'a>> = (0..n)
        .map(|i| {
            let s = if i == 0 {
                format!("counter: {bump}")
            } else {
                format!("row {i}")
            };
            iced_widget::text(s).into()
        })
        .collect();
    iced_widget::Column::with_children(rows)
        .width(Length::Fixed(VIEW_W))
        .into()
}

fn iced_frame(c: &mut Criterion) {
    let mut g = c.benchmark_group("build_frame/iced");
    for n in sizes("BENCH_SIZES", &SIZES) {
        let mut renderer = iced_tiny_skia::Renderer::new(Font::default(), Pixels(16.0));
        let theme = Theme::Light;
        let style = core_renderer::Style::default();
        let viewport = Rectangle::new([0.0, 0.0].into(), [VIEW_W, VIEW_H].into());
        let limits = Limits::new([0.0, 0.0].into(), [VIEW_W, VIEW_H].into());

        // Warm the tree the way a running app has it warm.
        let first = iced_view(n, 0);
        let mut tree = Tree::new(&first);
        let mut bump = 0i64;

        g.bench_function(format!("{n}_rows"), |b| {
            b.iter(|| {
                bump += 1;
                let mut view = iced_view(n, bump);
                // What a live iced app does between frames.
                tree.diff(&view);
                let node = view.as_widget_mut().layout(&mut tree, &renderer, &limits);
                view.as_widget().draw(
                    &tree,
                    &mut renderer,
                    &theme,
                    &style,
                    layout::Layout::new(&node),
                    mouse::Cursor::Unavailable,
                    &viewport,
                );
            });
        });
    }
    g.finish();
}

fn iced_churn_view<'a>(n: usize, bump: i64) -> IcedElement<'a> {
    let rows: Vec<IcedElement<'a>> = (0..n)
        .map(|i| iced_widget::text(format!("row {i} v{bump}")).into())
        .collect();
    iced_widget::Column::with_children(rows)
        .width(Length::Fixed(VIEW_W))
        .into()
}

fn iced_churn(c: &mut Criterion) {
    let mut g = c.benchmark_group("churn_frame/iced");
    for n in sizes("BENCH_CHURN_SIZES", &CHURN_SIZES) {
        let mut renderer = iced_tiny_skia::Renderer::new(Font::default(), Pixels(16.0));
        let theme = Theme::Light;
        let style = core_renderer::Style::default();
        let viewport = Rectangle::new([0.0, 0.0].into(), [VIEW_W, VIEW_H].into());
        let limits = Limits::new([0.0, 0.0].into(), [VIEW_W, VIEW_H].into());

        let first = iced_churn_view(n, 0);
        let mut tree = Tree::new(&first);
        let mut bump = 0i64;

        g.bench_function(format!("{n}_rows"), |b| {
            b.iter(|| {
                bump += 1;
                let mut view = iced_churn_view(n, bump);
                tree.diff(&view);
                let node = view.as_widget_mut().layout(&mut tree, &renderer, &limits);
                view.as_widget().draw(
                    &tree,
                    &mut renderer,
                    &theme,
                    &style,
                    layout::Layout::new(&node),
                    mouse::Cursor::Unavailable,
                    &viewport,
                );
            });
        });
    }
    g.finish();
}

criterion_group!(benches, iced_frame, iced_churn);
criterion_main!(benches);
