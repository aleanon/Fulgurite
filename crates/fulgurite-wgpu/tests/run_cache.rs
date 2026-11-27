//! **A text run is placed once, not once a frame** — M92/T92.82
//! (R-g-gpu-13), the placed-run cache (`src/runs.rs`).
//!
//! Counts, not timings (`AtlasStats::runs_placed`, one per run asked of
//! the painter): `examples/gpu_costs.rs instance` times what the cache
//! saves. Three things are held:
//!
//! 1. a frame asks the painter once per distinct run (five of its six
//!    runs read alike), an unchanged frame asks for none, and a frame
//!    with one run edited asks for that one;
//! 2. the pixels are the uncached renderer's, byte for byte, on the first
//!    frame, the repeated one, the edited one and a moved one;
//! 3. a new painter places every run again: a cache kept across
//!    `set_painter` would draw the old painter's placements.
//!
//! Skips without an adapter under a plain `cargo test`; `just gpu` sets
//! FULGURITE_REQUIRE_GPU=1, under which a missing adapter fails.

use fulgurite::display::{Color, DisplayList, Renderer, Scene};
use fulgurite::text::{Placement, TextPaint};
use fulgurite_shell::text::FontStack;
use fulgurite_wgpu::Gpu;

const W: u32 = 320;
const H: u32 = 160;
const RUNS: usize = 6;
/// The page's distinct runs: the line five rows share, and the third.
const DISTINCT: u64 = 2;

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

fn face(bytes: &'static [u8]) -> FontStack {
    FontStack::from_static(bytes, None).expect("the pinned face parses")
}

fn dejavu() -> FontStack {
    face(include_bytes!("../../fulgurite-shell/tests/fonts/DejaVuSans.ttf"))
}

/// Six runs, the third reading `third`, every run moved `dx` across.
fn page(third: &str, dx: f32) -> DisplayList {
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, W as f32, H as f32], Color(255, 255, 255, 255));
    for i in 0..RUNS {
        let y = 4.0 + i as f32 * 24.0;
        let text = if i == 2 { third } else { "Placed once, drawn every frame" };
        l.text([8.0 + dx, y, 300.0 + dx, y + 22.0], text, 15.0, Color(20, 20, 24, 255));
    }
    l
}

fn draw(g: &mut Gpu, l: &DisplayList) -> (Vec<u8>, u64) {
    let before = g.atlas_stats().runs_placed;
    g.render_scene(Scene::whole(l, W, H));
    let px = g.read_rgba();
    (px, g.atlas_stats().runs_placed - before)
}

#[test]
fn an_unchanged_run_is_not_placed_again_and_draws_the_same_pixels() {
    let Some(mut g) = gpu() else { return };
    let Some(mut plain) = gpu() else { return };
    let font = dejavu();
    g.set_font(Some(&font));
    plain.set_font(Some(&font));
    plain.set_run_cache(false);

    let frames = [
        // Two distinct runs: five read alike, and one run's placements
        // serve every run of the same inputs wherever it is drawn.
        ("first", page("an edited run", 0.0), DISTINCT),
        ("unchanged", page("an edited run", 0.0), 0),
        ("one run edited", page("an edited run, longer", 0.0), 1),
        ("moved 3.25 px", page("an edited run, longer", 3.25), 0),
    ];
    for (name, list, want) in &frames {
        let (ours, placed) = draw(&mut g, list);
        let (theirs, asked) = draw(&mut plain, list);
        let inked = ours.chunks(4).filter(|p| p[0] < 128).count();
        let differ = ours.chunks(4).zip(theirs.chunks(4)).filter(|(a, b)| a != b).count();
        println!(
            "{name}: {placed} runs placed (want {want}; the uncached renderer asked {asked}), \
             {inked} px inked, {differ} px differ from the uncached renderer (bound 0)"
        );
        assert_eq!(ours.len(), (W * H * 4) as usize, "setup: the readback is {} bytes", ours.len());
        assert!(inked > 500, "setup: the {name} frame inked {inked} px, so it drew no text");
        assert_eq!(asked, RUNS as u64, "setup: the uncached renderer asked {asked} runs on the {name} frame");
        assert_eq!(placed, *want, "the {name} frame placed {placed} runs");
        assert_eq!(differ, 0, "the {name} frame differs from the uncached renderer in {differ} px");
    }
}

/// **Another painter**: DejaVu's placements moved 5 px right, so a frame
/// drawn with the first painter's kept placements lands 5 px off. One face
/// is pinned in the repository, and a cache that outlived `set_painter`
/// would otherwise draw the same pixels by coincidence.
struct Shifted(Box<dyn TextPaint + Send + Sync>, Vec<Placement>);

impl TextPaint for Shifted {
    fn place(
        &mut self,
        text: &str,
        px: f32,
        weight: f32,
        line_height: u8,
        align: fulgurite::style::TextAlign,
        max_w: f32,
    ) -> (&[Placement], fulgurite::Size) {
        let (p, size) = self.0.place(text, px, weight, line_height, align, max_w);
        self.1.clear();
        self.1.extend(p.iter().map(|g| Placement { x: g.x + 5.0, ..*g }));
        (&self.1, size)
    }
    fn coverage(&self, key: fulgurite::text::GlyphKey, f: &mut dyn FnMut(u32, u32, &[u8])) {
        self.0.coverage(key, f)
    }
    fn generation(&self) -> u32 {
        self.0.generation()
    }
}

fn shifted(font: &FontStack) -> Box<dyn TextPaint + Send + Sync> {
    use fulgurite_shell::fonts::Fonts;
    Box::new(Shifted(font.painter(), Vec::new()))
}

#[test]
fn a_new_painter_places_every_run_again() {
    let Some(mut g) = gpu() else { return };
    let font = dejavu();
    let list = page("an edited run", 0.0);
    g.set_font(Some(&font));
    let _ = draw(&mut g, &list);
    // The same generation, so only `set_painter` itself can clear.
    g.set_painter(Some(shifted(&font)));
    let (ours, placed) = draw(&mut g, &list);
    let Some(mut fresh) = gpu() else { return };
    fresh.set_painter(Some(shifted(&font)));
    let (theirs, _) = draw(&mut fresh, &list);
    let differ = ours.chunks(4).zip(theirs.chunks(4)).filter(|(a, b)| a != b).count();
    println!(
        "after set_painter with another painter: {placed} runs placed (want {DISTINCT}); \
         {differ} px differ from a renderer that only had that painter (bound 0)"
    );
    assert_eq!(placed, DISTINCT, "a new painter placed {placed} of {DISTINCT} distinct runs");
    assert_eq!(differ, 0, "a new painter's frame differs from a fresh renderer's in {differ} px");
}
