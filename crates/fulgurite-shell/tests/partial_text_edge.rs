//! M40/T40.0, R1-F8: a glyph redrawn inside a damage region whose far
//! edge is fractional reaches that edge.
//!
//! Every command in the software rasteriser covers `floor(x0)..ceil(x1)`
//! of its clipped rect, and `clear_within` rounds outward to match —
//! except the glyph blit, which took its far edge with a bare `as i64`.
//! A region ending at 173.2 was cleared through row 173 and the glyphs
//! were redrawn only through row 172, so row 173 stayed background until
//! something damaged it again. Once damage is physical (T40.1), a
//! fractional edge is the ordinary case: every edge of a layout at 1.25
//! or 1.5 lands between pixels.
//!
//! Pinned to DejaVu Sans rather than `FontStack::system()`, so the row
//! the glyphs cross is the same row on every machine that runs it --
//! **the committed copy** (`tests/fonts/`) since M94/T94.23
//! (R-h-close-32). It read the system's copy, so with no system face both
//! tests failed whatever FULGURITE_REQUIRE_FONTS said; they need no
//! system face at all now, and `scripts/fonts_masked.sh`'s pinned leg
//! runs them with the fonts hidden.
#![cfg(feature = "fonts")]

use fulgurite::display::{Color, DisplayList, Renderer, Scene};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::FontStack;

#[path = "fonts/pinned.rs"]
mod pinned;

const W: u32 = 360;
const H: u32 = 260;
const BG: Color = Color(10, 12, 20, 255);
const FG: Color = Color(240, 240, 240, 255);

fn face() -> FontStack {
    FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses")
}

/// A run whose glyphs cross the region's far edge.
fn frame(text: &str) -> DisplayList {
    let mut l = DisplayList::new();
    l.text_weighted([10.0, 140.0, 350.0, 200.0], text, 44.0, 400.0, FG);
    l
}

/// Paint `before` fully, then redraw `damage` from `after` the way a
/// shell does, and compare with a full render of `after` over the
/// pixels the region covers — `floor..ceil`, which is what the clear
/// touched. Returns the differing count and their bounding box.
fn partial_vs_full(damage: [f32; 4]) -> (usize, Option<[u32; 4]>, usize) {
    let font = face();
    let (before, after) = (frame("MMMMMMMMM"), frame("Hamburgefonts"));

    let mut full = Canvas::with_font(W, H, &font);
    full.clear(BG);
    full.render_scene(Scene::whole(&after, W, H));

    let mut partial = Canvas::with_font(W, H, &font);
    partial.clear(BG);
    partial.render_scene(Scene::whole(&before, W, H));
    partial.clear_within(damage, BG);
    partial.render_within(&after, damage);

    let (x0, y0) = (damage[0].floor() as u32, damage[1].floor() as u32);
    let (x1, y1) = ((damage[2].ceil() as u32).min(W), (damage[3].ceil() as u32).min(H));
    let (mut n, mut bb, mut ink) = (0, None::<[u32; 4]>, 0);
    for y in y0..y1 {
        for x in x0..x1 {
            let i = ((y * W + x) * 4) as usize;
            if full.pixels[i..i + 4] != [BG.0, BG.1, BG.2, BG.3] {
                ink += 1;
            }
            if full.pixels[i..i + 4] != partial.pixels[i..i + 4] {
                n += 1;
                bb = Some(match bb {
                    None => [x, y, x + 1, y + 1],
                    Some(r) => [r[0].min(x), r[1].min(y), r[2].max(x + 1), r[3].max(y + 1)],
                });
            }
        }
    }
    (n, bb, ink)
}

/// Ink in one row of a full render — the setup check that the glyphs
/// really cross the edge row, without which no truncation could show.
fn ink_in_row(y: u32) -> usize {
    let font = face();
    let mut full = Canvas::with_font(W, H, &font);
    full.clear(BG);
    full.render_scene(Scene::whole(&frame("Hamburgefonts"), W, H));
    (0..W)
        .filter(|&x| {
            let i = ((y * W + x) * 4) as usize;
            full.pixels[i..i + 4] != [BG.0, BG.1, BG.2, BG.3]
        })
        .count()
}

#[test]
fn an_integer_edged_region_redraws_exactly() {
    // The accept direction: whole-pixel edges were never affected, before
    // or after the fix.
    let (n, bb, ink) = partial_vs_full([0.0, 87.0, 360.0, 173.0]);
    println!("integer edge [0,87,360,173]: ink px {ink}; px differing {n} / bound 0; bbox {bb:?}");
    assert!(ink > 0, "setup: the run must ink inside the region");
    assert_eq!(n, 0, "an integer-edged region differs from a full render");
}

#[test]
fn a_fractional_far_edge_is_redrawn_through_its_last_row() {
    let edge_ink = ink_in_row(173);
    let (n, bb, ink) = partial_vs_full([0.0, 87.2, 360.0, 173.2]);
    println!(
        "fractional edge [0,87.2,360,173.2]: ink px {ink}, of them in row 173: {edge_ink}; \
         px differing {n} / bound 0; bbox {bb:?}"
    );
    assert!(edge_ink > 0, "setup: the glyphs must cross row 173, or no truncation can show");
    assert_eq!(n, 0, "the glyph redraw stopped short of the region's far edge: bbox {bb:?}");
}

/// **A run that ends in the pixel a region starts in is redrawn** --
/// M94d, R-h-close-50. The surface clears and draws a region snapped
/// outward to whole pixels (M57/D6), but the frame shaped its runs
/// (`TextState::prepare`) against the region as given: a run whose rect
/// ends at x = 5.3 was not prepared for a region starting at 5.6, the
/// band cleared column 5 and admitted the run, found no placements, and
/// drew nothing there. The same on y, for a run's bottom against a
/// region's top. Each case's control starts the region on the whole
/// pixel, which was right before and after the fix.
#[test]
fn a_run_ending_in_a_regions_first_pixel_is_redrawn() {
    let font = face();
    let (w, h) = (80u32, 40u32);
    // (the run's rect, the region, what the case is)
    let cases = [
        ([2.0, 4.0, 5.3, 34.0], [5.6, 0.0, 60.0, 40.0], "x: run ends at 5.3, region starts at 5.6"),
        ([2.0, 4.0, 5.3, 34.0], [5.0, 0.0, 60.0, 40.0], "x control: region starts at 5.0"),
        ([2.0, 4.0, 40.0, 20.3], [0.0, 20.6, 60.0, 40.0], "y: run ends at 20.3, region starts at 20.6"),
        ([2.0, 4.0, 40.0, 20.3], [0.0, 20.0, 60.0, 40.0], "y control: region starts at 20.0"),
    ];
    let mut bad = Vec::new();
    for (rect, d, what) in cases {
        let mut l = DisplayList::new();
        l.text(rect, "I", 20.0, Color(0, 0, 0, 255));
        let page = Color(255, 255, 255, 255);
        let mut full = Canvas::with_font(w, h, &font);
        full.clear(page);
        full.render_within(&l, [0.0, 0.0, w as f32, h as f32]);
        let mut part = Canvas::with_font(w, h, &font);
        part.clear(page);
        part.render_within(&l, [0.0, 0.0, w as f32, h as f32]);
        part.clear_within(d, page);
        part.render_within(&l, d);
        // Setup: the run inks the pixel the region starts in, or the case
        // compares two blank pixels.
        let (x0, y0) = (d[0].floor() as u32, d[1].floor() as u32);
        let shared: usize = if d[0] > 0.0 {
            (0..h).filter(|&y| full.pixels[((y * w + x0) * 4) as usize] != 255).count()
        } else {
            (0..w).filter(|&x| full.pixels[((y0 * w + x) * 4) as usize] != 255).count()
        };
        let n = full.pixels.chunks_exact(4).zip(part.pixels.chunks_exact(4)).filter(|(a, b)| a != b).count();
        println!("{what}: {shared} inked px in the shared line; {n} px differ (bound 0)");
        assert!(shared > 0, "setup: {what}: the run inks nothing in the region's first pixel line");
        if n > 0 {
            bad.push((what, n));
        }
    }
    assert!(bad.is_empty(), "a partial redraw erased a run's last pixels: {bad:?}");
}
