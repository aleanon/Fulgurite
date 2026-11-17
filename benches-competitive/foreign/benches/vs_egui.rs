//! **Vendored for fulgurite's comparison** (M92/T92.1, R-g-critic-1): the
//! foreign half of Lumen's `benches/vs_egui.rs`, so the arm builds from this
//! repository alone. Copied from the Lumen checkout at `63f9e43` plus that
//! checkout's uncommitted `BENCH_SIZES` override, which is what the
//! 2026-09-08 and 2026-09-22 runs used. **What was removed is every Lumen
//! arm** and the `NullRenderer` only they used; the code that remains is
//! unchanged. Lumen's own arms still run from a Lumen checkout, through
//! `competitors.sh`, and print a named skip without one. Provenance and
//! licences: `foreign/Cargo.toml`. The header below is the original's, and
//! where it describes the Lumen side it describes the file this came from.
//!
//! BENCH1 — Lumen vs egui on **full-view build time**.
//!
//! The owner's performance bar is relative: **A = match the industry leader,
//! A+ = surpass it**. That cannot be graded without an external number, and
//! before this the project had never benchmarked against another framework —
//! its own review called that the single most conspicuous gap in the
//! competitive story.
//!
//! # What is measured
//!
//! One frame that builds an N-row text list and produces draw commands:
//!
//! * **Lumen** — `Headless::pump()` after a signal write: re-run the view
//!   closure, reconcile, lay out (taffy), paint to a display list, and rebuild
//!   the semantics tree. The app is built with [`NullRenderer`], so the frame
//!   stops at the display list.
//! * **egui** — `Context::run()` + `tessellate()`: re-run the UI closure, lay
//!   out, and tessellate shapes into meshes.
//!
//! Both therefore cover build → layout → "ready to hand to a renderer", and
//! neither includes GPU submission or rasterization.
//!
//! # The stopping point, and why it needed fixing (2026-08-09)
//!
//! This header made the claim above while the Lumen side did **not** honour it.
//! `pump()` → `paint()` → `render_frame`/`render_damage` (`app.rs:4672`)
//! rasterizes into an `RgbaImage`; egui's `tessellate()` stops at meshes. So
//! Lumen was being charged for a CPU rasterizer that egui never ran, and every
//! ratio this harness produced was an upper bound on the real gap — most
//! visibly at 100 rows, where the cost is nearly all fixed overhead.
//!
//! `NullRenderer` is the fix: it satisfies the `Renderer` trait and returns an
//! empty image without touching a pixel. Lumen still builds the display list —
//! the artifact that *is* "ready to hand to a renderer", and egui's meshes'
//! counterpart — it simply no longer draws it. Nothing else about the app
//! changes, because the renderer is a seam (`App::with_renderer`) rather than a
//! mode.
//!
//! # What makes this comparison unfair, in both directions
//!
//! Stated up front because a competitive number is worthless without them, and
//! because it is easy to quote the ratio and drop the caveats.
//!
//! **Against Lumen:**
//! * `pump()` also builds the **semantics tree** every frame — the
//!   accessibility/agent surface. egui has no equivalent, so Lumen is paying
//!   for a feature egui does not offer. (Making that lazy is OB2, unlanded.)
//! * Lumen shapes text with parley/swash (full Unicode, bidi-capable); egui
//!   uses its own simpler layout. Different capability, different cost.
//!
//! **Against egui:**
//! * egui is immediate-mode by design — it has no retained tree to reconcile,
//!   so it skips work Lumen does on purpose. Comparing them on a *full rebuild*
//!   is the case that flatters egui least-unfairly; comparing incremental
//!   updates would be meaningless, since egui has none.
//! * egui caches galley (text layout) results across frames keyed by string.
//!   With static row labels that cache hits every frame after the first, so
//!   this measures egui's *steady state*, which is its best case.
//!
//! Conclusion to draw: an order-of-magnitude read on whether Lumen is in the
//! same class. Do NOT read a 10-20% difference as meaningful.

use criterion::{criterion_group, criterion_main, Criterion};

/// Eight sizes rather than three. The original `[100, 500, 2000]` could show
/// that Lumen's cost inflected somewhere above 500 rows but not where; bisecting
/// the size axis located it in a single run (a *cliff* between 1400 and 2000,
/// not a curve — which is what identified it as cache thrash rather than a
/// scaling property). Keep the density: it is what makes this harness
/// diagnostic instead of merely comparative.
const SIZES: [usize; 8] = [100, 250, 500, 750, 1000, 1400, 2000, 3000];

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

/// egui: the same N rows, rebuilt and tessellated each iteration.
fn egui_frame(c: &mut Criterion) {
    let mut g = c.benchmark_group("build_frame/egui");
    for n in sizes("BENCH_SIZES", &SIZES) {
        let ctx = egui::Context::default();
        // Match Lumen's 400x800 logical viewport.
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 800.0),
            )),
            ..Default::default()
        };
        input.time = Some(0.0);

        // Warm the galley cache and the font atlas, so the first measured
        // iteration isn't paying one-time setup Lumen already paid above.
        let mut counter = 0i64;
        for _ in 0..2 {
            let out = ctx.run(input.clone(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    for i in 0..n {
                        if i == 0 {
                            ui.label(format!("counter: {counter}"));
                        } else {
                            ui.label(format!("row {i}"));
                        }
                    }
                });
            });
            let _ = ctx.tessellate(out.shapes, out.pixels_per_point);
        }

        g.bench_function(format!("{n}_rows"), |b| {
            b.iter(|| {
                // Change one label per iteration, mirroring Lumen's signal
                // write, so neither side can cache the whole frame away.
                counter += 1;
                let out = ctx.run(input.clone(), |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        for i in 0..n {
                            if i == 0 {
                                ui.label(format!("counter: {counter}"));
                            } else {
                                ui.label(format!("row {i}"));
                            }
                        }
                    });
                });
                std::hint::black_box(ctx.tessellate(out.shapes, out.pixels_per_point));
            });
        });
    }
    g.finish();
}

criterion_group!(competitive, egui_frame);
criterion_main!(competitive);
