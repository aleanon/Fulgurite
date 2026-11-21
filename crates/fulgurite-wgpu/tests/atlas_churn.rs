//! **An animating path does not churn the glyphs and images** — M92/T92.82
//! (R-g-gpu-4), the arm.
//!
//! Path masks are keyed by content, and the atlas has no per-key eviction:
//! a path whose geometry changes every frame (a chart line, a progress arc)
//! inserts new tiles each frame until the atlas is full, and the answer to
//! full was to reset **every** atlas and build the frame again, which
//! re-rasterises every visible glyph and re-uploads every image.
//!
//! The scene is the finding's: a label and an image beside a 300×200
//! filled and stroked path whose points move each frame, drawn for 60
//! frames, then 10 idle frames. Printed: the glyph atlas's resets, the
//! glyph rasterisations (the glyph atlas's inserts), the image uploads and
//! their bytes, and the path tiles, per phase. These are **counts**, not
//! timings, so lavapipe's figures are the structure's and stand on any
//! adapter.
//!
//! Skips without an adapter under a plain `cargo test`; `just gpu` sets
//! FULGURITE_REQUIRE_GPU=1, under which a missing adapter fails.

use fulgurite::display::{Color, DisplayList, ImageId, PathEl, PathPaint, Renderer, Scene, AFFINE_IDENTITY};
use fulgurite::Point;
use fulgurite_shell::text::FontStack;
use fulgurite_wgpu::{AtlasStats, Gpu};

const W: u32 = 640;
const H: u32 = 400;
const IMAGE: ImageId = ImageId(7);

/// A 64×64 image the window's store answers for `IMAGE`.
struct Store(Vec<u8>);
impl fulgurite::ImageSource for Store {
    fn image(&self, id: ImageId, _frame: u32) -> Option<(u32, u32, &[u8])> {
        (id == IMAGE).then_some((64, 64, &self.0[..]))
    }
}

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

/// Frame `t`: the label, the image and a wave whose phase moves with `t`.
fn frame(t: u32) -> DisplayList {
    let mut l = DisplayList::new();
    l.text([10.0, 10.0, 330.0, 40.0], "Throughput, last minute: 12,345 req/s", 18.0, Color(0, 0, 0, 255));
    l.image([10.0, 50.0, 74.0, 114.0], IMAGE, Color(255, 255, 255, 255), 0);
    let p = |x: f32, y: f32| Point { x, y };
    let (x0, y0) = (300.0f32, 150.0f32);
    let mut els = vec![PathEl::Move(p(x0, y0 + 200.0))];
    for i in 0..=30 {
        let x = x0 + i as f32 * 10.0;
        let y = y0 + 100.0 + 80.0 * ((i as f32 * 0.4) + t as f32 * 0.21).sin();
        els.push(PathEl::Line(p(x, y)));
    }
    els.push(PathEl::Line(p(x0 + 300.0, y0 + 200.0)));
    els.push(PathEl::Close);
    l.path(&els, AFFINE_IDENTITY, PathPaint { fill: Color(60, 140, 220, 255), stroke: Color(20, 30, 60, 255), width: 2.0 });
    l
}

/// What one phase did to the atlases: `b - a`.
fn delta(a: &AtlasStats, b: &AtlasStats, glyphs: (u64, u64)) -> String {
    format!(
        "resets {}, path-atlas resets {}, glyph rasterisations {}, image uploads {} ({} B), path tiles {}",
        b.resets - a.resets,
        b.path_resets - a.path_resets,
        glyphs.1 - glyphs.0,
        b.image_uploads - a.image_uploads,
        b.image_upload_bytes - a.image_upload_bytes,
        b.path_masks - a.path_masks
    )
}

#[test]
fn an_animating_path_beside_a_label_resets_no_glyph_or_image() {
    let Some(mut g) = gpu() else { return };
    let face: &'static [u8] = include_bytes!("../../fulgurite-shell/tests/fonts/DejaVuSans.ttf");
    let font = FontStack::from_static(face, None).expect("the pinned face parses");
    g.set_font(Some(&font));
    g.set_images(Box::new(Store(vec![200; 64 * 64 * 4])));
    let draw = |g: &mut Gpu, l: &DisplayList| g.render_scene(Scene::whole(l, W, H));

    // The first frame fills the atlases; it is not counted.
    draw(&mut g, &frame(0));
    let start = g.atlas_stats();
    let g0 = start.glyph_rasters;
    assert!(start.path_masks > 0, "setup: the path drew no mask");
    assert!(g0 > 0, "setup: the label rasterised no glyph");
    assert!(start.image_uploads == 1, "setup: the image was uploaded {} times, not once", start.image_uploads);

    for t in 1..=60 {
        draw(&mut g, &frame(t));
    }
    let moved = g.atlas_stats();
    let g1 = moved.glyph_rasters;
    let still = frame(60);
    for _ in 0..10 {
        draw(&mut g, &still);
    }
    let idle = g.atlas_stats();
    let g2 = idle.glyph_rasters;
    println!("first frame: glyph atlas {}², {g0} glyphs, {} path tiles", start.glyph_size, start.path_masks);
    println!("60 moving frames: {}", delta(&start, &moved, (g0, g1)));
    println!("10 idle frames:   {}", delta(&moved, &idle, (g1, g2)));

    // An idle frame does nothing to any atlas: the arm's floor.
    assert_eq!(idle.resets, moved.resets, "an idle frame reset an atlas");
    assert_eq!(idle.path_masks, moved.path_masks, "an idle frame rasterised a path tile");
    // The finding: a moving path must cost path tiles only. Bound 0.
    assert!(moved.path_masks > start.path_masks, "setup: the path did not move");
    assert_eq!(g1 - g0, 0, "a moving path re-rasterised {} glyphs of an unchanged label (bound 0)", g1 - g0);
    assert_eq!(
        moved.image_uploads - start.image_uploads,
        0,
        "a moving path re-uploaded an unchanged image {} times (bound 0)",
        moved.image_uploads - start.image_uploads
    );
}
