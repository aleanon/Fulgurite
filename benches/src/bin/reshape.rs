//! `--bin reshape`: how often a raster lays a text run out again, and
//! what that costs — M92/T92.14 (`docs/plan-goal-fixes-d06e7bec.md`,
//! R-g-raster-5; `docs/results-text.md`, "how often text is re-shaped").
//!
//! The software canvas places every run that meets a raster's clip on
//! every raster call: once per damage region, and again on the next frame
//! although the run did not change. Only glyph coverage is kept across
//! frames. This prints, for one text-heavy list rastered three ways (the
//! whole frame, one damage region, four regions):
//!
//! - **the count**: runs placed per raster against the runs that meet it,
//!   from the shell's own counters. Machine load cannot move it;
//! - **the raster**: clear and render of the region, in µs;
//! - **the ceiling**, by M26 Phase D's method
//!   (`docs/plan-frame-and-types.md`): the same runs placed alone, at the
//!   same widths, into a warm scratch. It is what a raster that placed
//!   nothing could save at most: a placement that crossed from layout
//!   would still be read, clipped and blended;
//! - **bytes kept**: what the canvas holds of a frame's placements, per
//!   1,000 visible glyphs. T92.15's byte bound is set from this row.
//!
//! `cargo run --release -p benches --bin reshape`, under `just
//! bench-lock`. Every row asserts its setup: the runs the counters saw
//! placed are the runs the bench's own cull says meet the region, and the
//! region drew glyphs.

use std::time::Instant;

use fulgurite::display::{Cmd, Color, DisplayList};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::{text_counters, FontStack, ShapeScratch};

const W: u32 = 1280;
const H: u32 = 800;
const INK: Color = Color(20, 20, 30, 255);
const GROUND: Color = Color(250, 250, 250, 255);

/// A text-heavy frame: three columns of one-line labels at a 22 px pitch,
/// and a fourth of paragraphs that wrap, so the list holds both shapes of
/// run a screen is made of.
fn scene() -> DisplayList {
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, W as f32, H as f32], GROUND);
    for col in 0..3 {
        let x = 16.0 + col as f32 * 300.0;
        let (mut y, mut k) = (8.0, 0);
        while y + 20.0 < H as f32 {
            l.text([x, y, x + 284.0, y + 20.0], &format!("row {k} col {col}: the quick brown fox"), 14.0, INK);
            y += 22.0;
            k += 1;
        }
    }
    let x = 16.0 + 3.0 * 300.0;
    let (mut y, mut k) = (8.0, 0);
    while y + 84.0 < H as f32 {
        l.text(
            [x, y, x + 348.0, y + 84.0],
            &format!(
                "paragraph {k}: lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor \
                 incididunt ut labore et dolore magna aliqua"
            ),
            14.0,
            INK,
        );
        y += 88.0;
        k += 1;
    }
    l
}

/// The runs of `l` that meet `r`, as the canvas culls them: on the bare
/// rect, against the raster's clip.
fn meeting(l: &DisplayList, r: [f32; 4]) -> Vec<&Cmd> {
    l.cmds
        .iter()
        .filter(|c| match c {
            Cmd::Text { rect, .. } => rect[0].max(r[0]) < rect[2].min(r[2]) && rect[1].max(r[1]) < rect[3].min(r[3]),
            _ => false,
        })
        .collect()
}

fn median(t: &mut [f64]) -> (f64, f64) {
    t.sort_by(f64::total_cmp);
    (t[t.len() / 2], t[0])
}

/// One row: `regions` rastered `n` times, then the same runs placed alone.
fn row(name: &str, font: &FontStack, list: &DisplayList, regions: &[[f32; 4]], n: usize) {
    // Setup, on a canvas that has drawn nothing: the first raster of each
    // region places exactly the runs the bench's own cull says meet it, so
    // the ceiling below times the runs a raster asks for.
    let runs: Vec<Vec<&Cmd>> = regions.iter().map(|r| meeting(list, *r)).collect();
    let meet: usize = runs.iter().map(Vec::len).sum();
    assert!(meet > 0, "setup: no run meets the {name} row's regions");
    for (r, want) in regions.iter().zip(&runs) {
        let mut fresh = Canvas::with_font(W, H, font.clone());
        let before = text_counters().shaped;
        fresh.render_within(list, *r);
        let first = text_counters().shaped - before;
        assert_eq!(
            first,
            want.len() as u64,
            "setup: a first raster of {r:?} placed {first} runs, and the bench's own cull finds {} meeting it -- the \
             ceiling below would time other runs than a raster places",
            want.len()
        );
    }

    let mut canvas = Canvas::with_font(W, H, font.clone());
    // Warm: the glyph cache and every buffer hold this frame.
    canvas.render_within(list, [0.0, 0.0, W as f32, H as f32]);
    for r in regions {
        canvas.render_within(list, *r);
    }

    let before = text_counters();
    let mut t: Vec<f64> = (0..n)
        .map(|_| {
            let s = Instant::now();
            for r in regions {
                canvas.clear_within(*r, GROUND);
                canvas.render_within(list, *r);
            }
            s.elapsed().as_secs_f64() * 1e6
        })
        .collect();
    let after = text_counters();
    let (raster, raster_min) = median(&mut t);

    let rasters = (n * regions.len()) as u64;
    let shaped = after.shaped - before.shaped;
    let placed = after.placed - before.placed;
    let drawn = after.drawn - before.drawn;
    assert!(drawn > 0, "setup: the {name} row drew no glyph");

    // The ceiling: the same runs, placed alone, into a warm scratch.
    let mut scratch = ShapeScratch::new();
    let place = |scratch: &mut ShapeScratch| {
        for cmds in &runs {
            for c in cmds {
                if let Cmd::Text { rect, text, size, weight, line_height, .. } = c {
                    font.place_run_into(scratch, list.str_of(*text), *size, *weight, *line_height, rect[2] - rect[0]);
                }
            }
        }
    };
    place(&mut scratch);
    let mut t: Vec<f64> = (0..n)
        .map(|_| {
            let s = Instant::now();
            place(&mut scratch);
            s.elapsed().as_secs_f64() * 1e6
        })
        .collect();
    let (alone, alone_min) = median(&mut t);

    println!(
        "{name}: {:.2} runs placed per raster for {:.2} meeting it = {:.2} per run per raster, unchanged \
         ({} rasters; {:.1} glyphs placed and {:.1} drawn per raster)",
        shaped as f64 / rasters as f64,
        meet as f64 / regions.len() as f64,
        shaped as f64 / (meet * n) as f64,
        rasters,
        placed as f64 / rasters as f64,
        drawn as f64 / rasters as f64,
    );
    println!(
        "{name}: raster median {raster:.2} us  min {raster_min:.2} us; placing alone (the ceiling) median {alone:.2} us  \
         min {alone_min:.2} us = {:.1}% of the raster, {:.0} ns per run",
        100.0 * alone / raster,
        1e3 * alone / meet as f64,
    );
    if regions.len() == 1 && regions[0] == [0.0, 0.0, W as f32, H as f32] {
        // What the canvas keeps of the frame's placements, by its own
        // account: placements, keys and the runs' text, with the raster's
        // (command, start, end) triple per visible run.
        let kept = canvas.kept_run_stats();
        let glyphs = drawn / n as u64;
        println!(
            "{name}: placements kept: {} B for {glyphs} visible glyphs of {meet} runs = {:.0} B per 1,000 visible glyphs \
             (bound 48740); {} runs found kept, {} laid out, {} resets",
            kept.bytes,
            1e3 * kept.bytes as f64 / glyphs as f64,
            kept.hits,
            kept.misses,
            kept.resets,
        );
    }
}

fn main() {
    let Some(font) = FontStack::system() else {
        println!("no system face; skipped");
        return;
    };
    let list = scene();
    let runs = list.cmds.iter().filter(|c| matches!(c, Cmd::Text { .. })).count();
    println!("scene: {W}x{H}, {runs} text runs");
    row("full frame", &font, &list, &[[0.0, 0.0, W as f32, H as f32]], 401);
    row("one region", &font, &list, &[[320.0, 200.0, 720.0, 420.0]], 2001);
    row(
        "four regions",
        &font,
        &list,
        &[[20.0, 20.0, 260.0, 120.0], [340.0, 300.0, 600.0, 380.0], [640.0, 500.0, 900.0, 640.0], [940.0, 100.0, 1260.0, 300.0]],
        2001,
    );
}
