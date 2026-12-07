//! **The glyph and path atlases give back a peak** — M98/T98.26
//! (R-m-gpu-2, `docs/results-costs-m98c.md`).
//!
//! The glyph atlas grows to hold a frame's glyphs and the path atlas to
//! hold its path tiles, each doubling to the device's limit; until T98.26
//! neither shrank. One 3840 × 2160 frame of 400 px text and a full-window
//! path left 2048² of glyphs and 4096² of path masks (20 MiB of R8) behind
//! every frame after it, however small.
//!
//! Three arms, all **counts** (atlas edges, rasterisations, path tiles),
//! so they stand on any adapter:
//!
//! - the peak: that frame, then 1,000 frames of one small label; both
//!   atlases back at their start edge, printed beside it.
//! - the refill (the kill rule): remaking an atlas empties it, so the
//!   steady page's glyphs and tiles are drawn again once after a shrink,
//!   by construction. At most one refill of the page per shrink, and none
//!   after: the last 500 frames rasterise nothing.
//! - the thrash: big and small frames alternating at two periods, one
//!   shorter than the quiet window and one longer; at most one shrink per
//!   quiet window's worth of frames, printed.
//!
//! Skips without an adapter under a plain `cargo test`; `just gpu` sets
//! FULGURITE_REQUIRE_GPU=1, under which a missing adapter fails.

use fulgurite::display::{Color, DisplayList, PathEl, PathPaint, Renderer, Scene, AFFINE_IDENTITY};
use fulgurite::Point;
use fulgurite_shell::text::FontStack;
use fulgurite_wgpu::{AtlasStats, Gpu, GLYPH_ATLAS};

const W: u32 = 3840;
const H: u32 = 2160;
/// Draws a quiet window lasts: `IMAGE_QUIET`'s 120, which the mask
/// atlases share.
const QUIET: u64 = 120;

fn gpu() -> Option<Gpu> {
    let g = Gpu::headless(W, H);
    match &g {
        Some(g) => eprintln!("gpu: {}", g.adapter()),
        None => {
            assert!(
                !std::env::var("FULGURITE_REQUIRE_GPU").is_ok_and(|v| v == "1"),
                "FULGURITE_REQUIRE_GPU=1 but no adapter (FULGURITE_ALLOW_SKIP=1 on the recipe to skip)"
            );
            eprintln!("gpu: no adapter — skipping (this is a supported configuration)");
        }
    }
    g
}

fn with_font(g: &mut Gpu) {
    let face: &'static [u8] = include_bytes!("../../fulgurite-shell/tests/fonts/DejaVuSans.ttf");
    let font = FontStack::from_static(face, None).expect("the pinned face parses");
    g.set_font(Some(&font));
}

/// The peak: 400 px text across the window and a path that fills it.
fn big() -> DisplayList {
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, W as f32, H as f32], Color(255, 255, 255, 255));
    let p = |x: f32, y: f32| Point { x, y };
    let els = [
        PathEl::Move(p(4.0, 4.0)),
        PathEl::Line(p(W as f32 - 4.0, 30.0)),
        PathEl::Line(p(W as f32 - 30.0, H as f32 - 4.0)),
        PathEl::Line(p(30.0, H as f32 - 30.0)),
        PathEl::Close,
    ];
    l.path(&els, AFFINE_IDENTITY, PathPaint { fill: Color(60, 140, 220, 255), stroke: Color(0, 0, 0, 0), width: 0.0 });
    l.text([0.0, 0.0, W as f32, H as f32], "ABCDEFGHIJ KLMNOPQRST UVWXYZ", 400.0, Color(0, 0, 0, 255));
    l
}

/// The steady page: one small label and one small path.
fn small() -> DisplayList {
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, W as f32, H as f32], Color(255, 255, 255, 255));
    l.text([10.0, 10.0, 400.0, 40.0], "Saved 12:04", 16.0, Color(0, 0, 0, 255));
    let p = |x: f32, y: f32| Point { x, y };
    let els = [PathEl::Move(p(10.0, 60.0)), PathEl::Line(p(60.0, 60.0)), PathEl::Line(p(35.0, 100.0)), PathEl::Close];
    l.path(&els, AFFINE_IDENTITY, PathPaint { fill: Color(220, 60, 60, 255), stroke: Color(0, 0, 0, 0), width: 0.0 });
    l
}

fn draw(g: &mut Gpu, l: &DisplayList) -> AtlasStats {
    g.render_scene(Scene::whole(l, W, H));
    g.atlas_stats()
}

fn mib(edge: u32) -> f64 {
    edge as f64 * edge as f64 / (1 << 20) as f64
}

/// **The peak is given back, and the page refilled once.** The big frame,
/// then 1,000 small ones: both atlases at their start edge, at most one
/// refill of the small page per shrink, and nothing rasterised in the last
/// 500 frames.
#[test]
fn the_mask_atlases_give_back_a_peak_and_refill_once() {
    let Some(mut g) = gpu() else { return };
    with_font(&mut g);
    let start = g.atlas_stats();
    let peak = draw(&mut g, &big());
    assert!(peak.glyph_size > start.glyph_size, "setup: the 400 px text did not grow the glyph atlas: {peak:?}");
    assert!(peak.path_size > GLYPH_ATLAS, "setup: the full-window path did not grow the path atlas: {peak:?}");
    // The page's own cost, on a renderer that never saw the peak.
    let page = {
        let Some(mut h) = gpu() else { return };
        with_font(&mut h);
        let a = h.atlas_stats();
        let b = draw(&mut h, &small());
        (b.glyph_rasters - a.glyph_rasters, b.path_masks - a.path_masks)
    };
    assert!(page.0 > 0 && page.1 > 0, "setup: the small page rasterised {page:?} (glyphs, tiles)");
    let first = draw(&mut g, &small());
    let mut half = first;
    let (mut gs, mut ps) = (0u64, 0u64);
    let mut prev = first;
    for f in 1..1000 {
        let s = draw(&mut g, &small());
        gs += (s.glyph_size < prev.glyph_size) as u64;
        ps += (s.path_size < prev.path_size) as u64;
        prev = s;
        if f == 499 {
            half = s;
        }
    }
    let end = prev;
    let refill = (end.glyph_rasters - peak.glyph_rasters, end.path_masks - peak.path_masks);
    let late = (end.glyph_rasters - half.glyph_rasters, end.path_masks - half.path_masks);
    println!(
        "peak: glyph {}² ({:.0} MiB), path {}² ({:.0} MiB); after 1,000 small frames: glyph {}² (bound {}²), \
         path {}² (bound {}²); shrinks: glyph {gs}, path {ps}",
        peak.glyph_size,
        mib(peak.glyph_size),
        peak.path_size,
        mib(peak.path_size),
        end.glyph_size,
        start.glyph_size,
        end.path_size,
        GLYPH_ATLAS,
    );
    println!(
        "the small page is {page:?} (glyphs, tiles); drawn over 1,000 frames it rasterised {refill:?} \
         (bound {:?}: once, and once more per shrink); the last 500 frames {late:?} (bound (0, 0))",
        (page.0 * (1 + gs), page.1 * (1 + ps))
    );
    assert!(end.glyph_size <= start.glyph_size, "the glyph atlas kept its peak: {}² after 1,000 small frames", end.glyph_size);
    assert!(end.path_size <= GLYPH_ATLAS, "the path atlas kept its peak: {}² after 1,000 small frames", end.path_size);
    assert!(
        refill.0 <= page.0 * (1 + gs) && refill.1 <= page.1 * (1 + ps),
        "the page was refilled more than once per shrink: {refill:?} against {page:?} a fill, shrinks {gs} and {ps}"
    );
    assert_eq!(late, (0, 0), "the steady page kept rasterising after the shrink");
}

/// **No thrash.** Big and small frames alternating, `period` frames each,
/// for 1,440 frames: a period shorter than the quiet window shrinks
/// nothing, and a longer one at most once per quiet window's worth of
/// frames.
#[test]
fn alternating_big_and_small_frames_shrink_at_most_once_a_quiet_window() {
    let Some(mut g) = gpu() else { return };
    with_font(&mut g);
    let (b, s) = (big(), small());
    for period in [QUIET / 2, QUIET + QUIET / 4] {
        let mut prev = g.atlas_stats();
        let (mut shrinks, mut grows) = (0u64, 0u64);
        let frames = 1440u64;
        for f in 0..frames {
            let st = draw(&mut g, if (f / period).is_multiple_of(2) { &b } else { &s });
            shrinks += (st.glyph_size < prev.glyph_size) as u64 + (st.path_size < prev.path_size) as u64;
            grows += (st.glyph_size > prev.glyph_size) as u64 + (st.path_size > prev.path_size) as u64;
            prev = st;
        }
        // Two atlases, each at most one shrink a quiet window.
        let bound = 2 * frames / QUIET;
        println!("period {period}: {grows} growth(s), {shrinks} shrink(s) over {frames} frames (bound {bound})");
        assert!(shrinks <= bound, "period {period}: {shrinks} shrinks over {frames} frames (bound {bound})");
        if period < QUIET {
            assert_eq!(shrinks, 0, "period {period}, under the quiet window: {shrinks} shrinks");
        }
    }
}

/// **Partial draws are not evidence.** The big page drawn whole, then 300
/// draws damaged over one small corner only, which touch one glyph: the
/// big glyphs are still on screen, so neither atlas shrinks, and the next
/// whole draw of the same page grows nothing and rasterises nothing.
/// Judged on what each draw touched, the atlases shrink at the 120th
/// partial draw and regrow on the repaint.
#[test]
fn partial_draws_over_a_corner_do_not_shrink_what_the_screen_shows() {
    let Some(mut g) = gpu() else { return };
    with_font(&mut g);
    let page = big();
    let full = [0.0, 0.0, W as f32, H as f32];
    let a = draw(&mut g, &page);
    for _ in 0..300 {
        g.draw(&page, Some([0.0, 0.0, 300.0, 200.0]), None);
    }
    let b = g.atlas_stats();
    g.draw(&page, None, Some((Color(255, 255, 255, 255), full)));
    let c = g.atlas_stats();
    println!(
        "whole: glyph {}², path {}²; after 300 corner draws: glyph {}², path {}²; the whole page again: \
         growths {} (bound 0), glyphs rasterised {} (bound 0), path tiles {} (bound 0)",
        a.glyph_size,
        a.path_size,
        b.glyph_size,
        b.path_size,
        c.growths - b.growths,
        c.glyph_rasters - b.glyph_rasters,
        c.path_masks - b.path_masks
    );
    assert!(a.glyph_size > GLYPH_ATLAS && a.path_size > GLYPH_ATLAS, "setup: the page grew nothing: {a:?}");
    assert_eq!((b.glyph_size, b.path_size), (a.glyph_size, a.path_size), "partial draws shrank an atlas the screen needs");
    assert_eq!(
        (c.growths - b.growths, c.glyph_rasters - b.glyph_rasters, c.path_masks - b.path_masks),
        (0, 0, 0),
        "the whole page regrew or refilled after partial draws"
    );
}
