//! T15.12's gate: the same frame on both backends — **by region** since
//! M51/T51.1.
//!
//! Three claims, in increasing strength:
//!
//! 1. **The GPU path draws.** A frame is not blank and its ink is where
//!    the commands put it.
//! 2. **It agrees with the software canvas, shape by shape.** Not
//!    bit-exact, and the reason is written down rather than waved at:
//!    the GPU antialiases edges the software rasteriser rounds to whole
//!    pixels, so a fractional edge differs by up to one pixel of ramp.
//!    Each named shape in [`frame`] is counted in its own box against its
//!    own bound ([`REGIONS`]); everything outside every box is the page
//!    and must agree exactly.
//! 3. **A partial redraw equals a full one, exactly**, on the GPU path —
//!    the property `fulgurite-shell/tests/damage_oracle.rs` holds the
//!    software path to. This one *is* bit-exact, because the clip test
//!    in the shader is hard and the damage rect is snapped to whole
//!    pixels.
//!
//! **Why regions (M51/T51.1, R9-F7).** Until M51 one bound covered the
//! whole frame: fewer than 0.2% of 240×180 pixels (86 px) over 8 levels.
//! On llvmpipe the frame's baseline already spent 56 of those, and on
//! the RTX 4070 making the software border's ring coverage binary moved
//! the frame from 4 px to 60 — green. The border, which this frame exists
//! to hold to the shared `sd_round_box`, could lose its antialiasing and
//! nothing noticed. A bound belongs to a region.
//!
//! Every test here **skips** when no adapter can be found rather than
//! failing, under a plain `cargo test`; `just gpu` sets
//! FULGURITE_REQUIRE_GPU=1, under which a missing adapter fails
//! (M43/T43.10), and `the_gpu_half_ran` prints the one that ran.

use fulgurite::display::{Cmd, Color, DisplayList, GradKind, GradShape, ImageId, Renderer, Stops, Scene};
use fulgurite::Point;
use fulgurite_shell::software::Canvas;
use fulgurite_wgpu::Gpu;

const W: u32 = 240;
const H: u32 = 180;
const PAGE: Color = Color(250, 250, 250, 255);

/// How many `Cmd` variants there are. Bumped by hand, which is the point:
/// a new variant does not compile in [`kind`] until it has an index, and
/// once it has one [`the_frame_uses_every_command`] refuses to pass until
/// [`frame`] draws it or [`kind`] names the file that does.
///
/// 14 under `cfg(fulgurite_shader)` (M83/T83.3): the shader bracket's two
/// variants exist only when the core's `shader` is on in the graph.
#[cfg(not(fulgurite_shader))]
const KINDS: usize = 12;
#[cfg(fulgurite_shader)]
const KINDS: usize = 14;

/// A stable index per command kind, from an **exhaustive** match with no
/// wildcard arm — M51/T51.1, as `fulgurite-shell/tests/svg.rs` does
/// since T51.6. "Every command in the vocabulary" is a claim this file
/// made in prose and was false about (no `Image`, R9-F2); now the
/// compiler holds it. The third field is where a kind is compared when it
/// is *not* in this frame, which only glass is: a backdrop filter needs a
/// backdrop built for it and bounds of its own (`docs/plan-liquid.md` §8).
fn kind(c: &Cmd) -> (usize, &'static str, Option<&'static str>) {
    match c {
        Cmd::Rect { .. } => (0, "Rect", None),
        Cmd::RoundedRect { .. } => (1, "RoundedRect", None),
        Cmd::StrokedRect { .. } => (2, "StrokedRect", None),
        Cmd::Shadow { .. } => (3, "Shadow", None),
        Cmd::Text { .. } => (4, "Text", None),
        Cmd::Line { .. } => (5, "Line", None),
        Cmd::Gradient { .. } => (6, "Gradient", None),
        Cmd::Image { .. } => (7, "Image", None),
        Cmd::Glass { .. } => (8, "Glass", Some("tests/glass_parity.rs")),
        Cmd::PushClip { .. } => (9, "PushClip", None),
        Cmd::PopClip => (10, "PopClip", None),
        // M82/T82.6: in the frame since the GPU draws path masks; the
        // tolerance, cache and tile gates are `paths_agree_across_backends`
        // and the two after it.
        Cmd::Path { .. } => (11, "Path", None),
        // M83/T83.3: in the frame, as the bracket around the clip scope,
        // whose id no backend knows, so both draw its fallback as a clip
        // and the clip scope's region compares them. With this crate's
        // `shader` (T83.5) the frame also holds a bracket the GPU runs,
        // compared in the `shader` region.
        #[cfg(fulgurite_shader)]
        Cmd::Shader { .. } => (12, "Shader", None),
        #[cfg(fulgurite_shader)]
        Cmd::ShaderEnd => (13, "ShaderEnd", None),
    }
}

/// The image the frame's `Image` region draws.
const CARD_ID: ImageId = ImageId(1);

/// One named shape in [`frame`]: the box its pixels are counted in (whole
/// pixels, `[x0, y0, x1, y1)`, with two pixels of reach so an edge that
/// moved is inside it), and its bound.
///
/// **The bounds, and where they come from.** Each is `2 × b + 2`, where
/// `b` is the larger of the region's measured baselines on the two
/// adapter classes this machine has (`BASE_DISCRETE`, `BASE_CPU`,
/// `docs/results-gpu.md` §2). Twice, so a baseline that doubles is still
/// green and a shape that moved by a pixel — a whole edge over the line —
/// is not; plus two, so a region whose baseline is 0 is not a bound of 0
/// that one antialiased corner on a third driver would trip. On an
/// adapter class with no measured baseline the line says so, and the
/// bound still applies (§2.2: a larger baseline raises the bound, and a
/// region whose injection then stops firing is split, not loosened).
struct Region {
    name: &'static str,
    bbox: [u32; 4],
}

/// 12 with this crate's `shader` (M83/T83.5): the frame gains a bracket
/// whose shader the GPU runs.
const NREG: usize = 11 + cfg!(feature = "shader") as usize;

const REGIONS: [Region; NREG] = [
    Region { name: "rect", bbox: [8, 8, 62, 42] },
    Region { name: "rounded rect", bbox: [68, 8, 132, 47] },
    Region { name: "clip scope", bbox: [138, 2, 232, 58] },
    Region { name: "text", bbox: [8, 58, 142, 80] },
    Region { name: "shadow", bbox: [148, 60, 240, 121] },
    Region { name: "line", bbox: [8, 84, 74, 136] },
    Region { name: "gradient", bbox: [78, 86, 142, 130] },
    Region { name: "translucent rect", bbox: [8, 138, 72, 172] },
    Region { name: "image", bbox: [86, 138, 126, 176] },
    Region { name: "border", bbox: [150, 123, 234, 172] },
    Region { name: "path", bbox: [128, 132, 150, 176] },
    // M83/T83.5: a bracket the GPU draws with its shader and the canvas
    // with its fallback, identical in effect (a solid fill of the uniform
    // colour), in the gap between the rect and the text.
    #[cfg(feature = "shader")]
    Region { name: "shader", bbox: [8, 44, 62, 58] },
];

/// Per-region baselines, pixels over 8, in [`REGIONS`]' order — measured
/// 2026-09-27 on this machine: the RTX 4070 (Vulkan, `DiscreteGpu`) and
/// llvmpipe through lavapipe (Vulkan, `Cpu`), `docs/results-gpu.md` §2.
///
/// **The shadow's 0 was 54 until M91/T91.64 (R-wgpu-16), and the 54 was
/// a tie, not a gradient.** `DisplayList::shadow` drops the box 3.5 px,
/// so with a whole-pixel bottom edge the row one pixel inside it sat at a
/// signed distance of exactly −1, the threshold both backends skip
/// "interior" pixels at (`d >= -1` in software, `d < -1` discards in
/// `shader.wgsl`). Which side a GPU landed on was float noise: the RTX
/// dropped the row and llvmpipe kept it. A bound of `2 × 54 + 2` let a
/// shadow defect of 56 px through, and one did: discarding at `d < -2`
/// read 22 px, *under* the baseline. The frame's shadow box now ends at
/// 109.75 (the card's at 110), so no row sits on the tie, and the region
/// reads 0 on both classes.
///
/// The shader region's 0 on both classes was measured at M83/T83.5
/// (`docs/results-shader.md`): a whole-pixel scissor over a solid fill.
///
/// The line's 0 on the RTX was 4 until M91/T91.60 (R-wgpu-1): the shader
/// tested a line's own box at pixel centres and discarded the skirt the
/// canvas ramps into, so those 4 px were the defect, not a tolerance.
const BASE_DISCRETE: [usize; NREG] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    #[cfg(feature = "shader")]
    0,
];
const BASE_CPU: [usize; NREG] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    #[cfg(feature = "shader")]
    0,
];

fn bound(i: usize) -> usize {
    2 * BASE_DISCRETE[i].max(BASE_CPU[i]) + 2
}

/// A frame using every command in the vocabulary but glass, one named
/// shape per [`REGIONS`] entry, their boxes disjoint.
///
/// Coordinates are whole pixels wherever the shape's *edge* is, because
/// a fractional edge is exactly where the two backends are allowed to
/// differ — putting one in this list would measure the tolerance rather
/// than the agreement. `tolerance_is_bounded_at_fractional_edges` uses
/// fractional ones on purpose.
fn frame() -> DisplayList {
    let mut l = DisplayList::new();
    frame_into(&mut l);
    l
}

/// [`frame`]'s commands, through any painter — M63/T63.4, so the same
/// frame can be painted through `Faded`.
fn frame_into(l: &mut dyn fulgurite::display::Painter) {
    l.rect([10.0, 10.0, 60.0, 40.0], Color(200, 60, 60, 255));
    l.rounded_rect([70.0, 10.0, 130.0, 45.0], Color(40, 90, 200, 255), 10.0);
    // A clip scope with something escaping it on every side, so the clip
    // stack is exercised on both backends.
    //
    // M83/T83.3: in a `fulgurite_shader` build the scope sits inside a shader
    // bracket narrower than the clip, with an id no backend knows (the
    // table, under `shader`, has one entry), so what shows is the fallback
    // cut to the bracket's rect -- and a backend whose bracket arm did not
    // clip would paint the clip's wider box.
    #[cfg(fulgurite_shader)]
    l.shader([155.0, 15.0, 185.0, 45.0], fulgurite::display::ShaderId(9), &[]);
    l.push_clip([150.0, 10.0, 190.0, 50.0]);
    l.rect([140.0, 4.0, 230.0, 56.0], Color(120, 120, 120, 255));
    l.pop_clip();
    #[cfg(fulgurite_shader)]
    l.shader_end();
    // M83/T83.5: shader 0 of [`SHADERS`] writes its uniform colour, and
    // its fallback fills the same colour: the GPU runs the pipeline under
    // a scissor, the canvas draws the fallback, and the region holds them
    // to one another. A GPU that skipped the bracket would leave the page.
    #[cfg(feature = "shader")]
    {
        let c = SHADER_FILL;
        let bytes: Vec<u8> = [c.0, c.1, c.2, c.3].iter().flat_map(|v| (*v as f32 / 255.0).to_le_bytes()).collect();
        l.shader([10.0, 46.0, 60.0, 56.0], fulgurite::display::ShaderId(0), &bytes);
        l.rect([10.0, 46.0, 60.0, 56.0], c);
        l.shader_end();
    }
    l.text([10.0, 60.0, 140.0, 78.0], "parity", 14.0, Color(0, 0, 0, 255));
    // A quarter-pixel short of the card at the bottom, so the dropped
    // box's interior threshold (d = -1) falls on no pixel centre
    // (M91/T91.64, R-wgpu-16; `BASE_DISCRETE` says why).
    l.shadow([160.0, 70.0, 230.0, 109.75], 8.0, 10.0, None, fulgurite::display::SHADOW_COLOR);
    l.rounded_rect([160.0, 70.0, 230.0, 110.0], Color(30, 38, 54, 255), 8.0);
    l.line(Point { x: 12.0, y: 90.0 }, Point { x: 70.0, y: 130.0 }, 3.0, Color(20, 160, 90, 255));
    l.gradient([80.0, 88.0, 140.0, 128.0], Stops::two(Color(255, 200, 0, 255), Color(200, 0, 120, 255)), GradShape::Linear { angle: 0.0 }, 0.0);
    // Half-transparent, so the blend arithmetic is compared too and not
    // just the coverage.
    l.rect([10.0, 140.0, 70.0, 170.0], Color(0, 120, 200, 128));
    // The 16×16 card at 2× (M51/T51.1, R9-F2): no pixel corpus held an
    // image until M51, and deleting the GPU's image arm left the
    // workspace green. `images_agree_across_the_backends` has the other
    // placements.
    l.image([90.0, 140.0, 122.0, 172.0], CARD_ID, Color(255, 255, 255, 255), 0);
    // A border (M27/T27.1). The two backends compute the ring from the
    // *same* expression -- `sd_round_box` in `shader.wgsl`, transcribed
    // into `software::rr_cov` -- and the border region's own bound is what
    // holds them to it.
    l.stroked_rect([160.0, 125.0, 230.0, 170.0], Color(220, 40, 40, 255), 8.0, 3.0);
    // A filled and stroked path (M82/T82.6): two masks in the glyph
    // atlas on the GPU, `rasterize_path`'s coverage on both.
    {
        use fulgurite::display::{PathEl, PathPaint, AFFINE_IDENTITY};
        let p = |x: f32, y: f32| Point { x, y };
        let els = [PathEl::Move(p(132.0, 136.0)), PathEl::Line(p(146.0, 136.0)), PathEl::Line(p(139.0, 172.0)), PathEl::Close];
        l.path(&els, AFFINE_IDENTITY, PathPaint { fill: Color(60, 140, 220, 255), stroke: Color(20, 30, 60, 255), width: 2.0 });
    }
}

/// **A faded frame agrees across the backends** — M63/T63.4: [`frame`]
/// painted through `Faded` at `opacity: 0.5`, every command kind of it at
/// half its alpha, held to the same per-region bounds and the same page as
/// the opaque frame (`every_region_is_within_its_own_bound`). A faded
/// command is an ordinary command with a smaller alpha, so the GPU needs no
/// arm of its own; this is what says its blend agrees with the canvas's on
/// every kind. The shader's own output is not faded on the GPU (the
/// documented limit), so its region is printed and not judged.
///
/// *Injection*: the GPU handed the opaque frame, a renderer that ignored
/// the fade — every region over its bound, by name (lavapipe: 199 to
/// 2,400 px over 8 a region, bound 2).
#[test]
fn a_faded_frame_agrees_across_backends() {
    let Some(mut g) = gpu() else { return };
    let mut faded = DisplayList::new();
    frame_into(&mut fulgurite::display::Faded::new(&mut faded, fulgurite::style::fade_of_ratio(0.5)));
    let opaque = frame();
    assert_eq!(faded.cmds.len(), opaque.cmds.len(), "setup: the faded frame lost commands");
    let mut c = canvas();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&faded, W, H));
    let mut o = canvas();
    o.clear(PAGE);
    o.render_scene(Scene::whole(&opaque, W, H));
    let (_, moved) = compare(&c.pixels, &o.pixels, 8);
    println!("the faded frame differs from the opaque one in {moved} px on the canvas (setup: > 2000)");
    assert!(moved > 2000, "setup: fading the frame changed only {moved} px");
    g.clear(PAGE);
    g.render_scene(Scene::whole(&faded, W, H));
    let gp = g.read_rgba();
    let mut red = Vec::new();
    // **The shadow under its card**: the card is translucent now, so the
    // shadow's interior shows through it, which the opaque frame covers.
    // The backends disagree there (R-g-close candidate, T63.4's Built
    // text), with no opacity in play: a shadow under any translucent card
    // shows it. Printed, and the rest of the region judged.
    let card = [160u32, 70, 230, 110];
    let (under, under_worst) = region_over(&c.pixels, &gp, W, card, 8);
    println!("shadow interior under the translucent card {card:?}: {under} px over 8, worst {under_worst} (printed, not judged)");
    for (i, r) in REGIONS.iter().enumerate() {
        let (mut over, worst) = region_over(&c.pixels, &gp, W, r.bbox, 8);
        if r.name == "shadow" {
            over -= under;
        }
        let judged = !r.name.contains("shader");
        println!("{}: {over} px over 8 (bound {}{}), worst {worst}", r.name, bound(i), if judged { "" } else { ", not judged" });
        if judged && over > bound(i) {
            red.push((r.name, over, bound(i)));
        }
    }
    let mut page_over = 0;
    for y in 0..H {
        for x in 0..W {
            let inside = REGIONS.iter().any(|r| x >= r.bbox[0] && x < r.bbox[2] && y >= r.bbox[1] && y < r.bbox[3]);
            let i = ((y * W + x) * 4) as usize;
            if !inside && (0..3).any(|k| c.pixels[i + k].abs_diff(gp[i + k]) > 8) {
                page_over += 1;
            }
        }
    }
    println!("page (outside every region): {page_over} px over 8 (bound 0)");
    assert!(red.is_empty(), "faded regions over their bounds (name, px, bound): {red:?}");
    assert_eq!(page_over, 0, "{page_over} px of the faded frame differ outside every named region");
}

/// The shader region's colour (M83/T83.5).
#[cfg(feature = "shader")]
const SHADER_FILL: Color = Color(150, 60, 170, 255);

/// The frame's shader table (M83/T83.5): one shader writing its uniform
/// colour, the parity twin of a solid fill.
#[cfg(feature = "shader")]
const SHADERS: [fulgurite_shell::shader::ShaderDesc; 1] = [fulgurite_shell::shader::ShaderDesc::new(
    "parity solid",
    "struct U { color: vec4<f32> };
     @group(0) @binding(1) var<uniform> u: U;
     @fragment fn fs_main(in: FulguriteVarying) -> @location(0) vec4<f32> { return u.color; }",
    16,
)];

/// Whether the recipe that runs this demands an adapter (M43/T43.10):
/// `just gpu` sets FULGURITE_REQUIRE_GPU=1 unless FULGURITE_ALLOW_SKIP=1. A plain
/// `cargo test` keeps the skip, because a developer's partial run is not
/// a gate.
fn gpu_required() -> bool {
    std::env::var("FULGURITE_REQUIRE_GPU").is_ok_and(|v| v == "1")
}

/// `None` when there is no GPU here, and the test returns early. Its
/// "skipping" line is captured by libtest on a pass, so on its own a skip
/// looked exactly like a pass (R17-F6); under FULGURITE_REQUIRE_GPU=1, which
/// `just gpu` sets, a missing adapter panics instead, and
/// `the_gpu_half_ran` below says which adapter did run.
fn gpu() -> Option<Gpu> {
    gpu_sized(W, H)
}

fn gpu_sized(w: u32, h: u32) -> Option<Gpu> {
    match Gpu::headless(w, h) {
        Some(mut g) => {
            eprintln!("gpu: {}", g.adapter());
            if let Some(f) = fulgurite_shell::text::FontStack::system() {
                g.set_font(Some(&f));
            }
            g.set_images(Box::new(Card::new()));
            #[cfg(feature = "shader")]
            assert_eq!(g.set_shaders(fulgurite_shell::shader::ShaderTable::new(&SHADERS)), 0, "the parity shader was refused");
            Some(g)
        }
        None => {
            assert!(
                !gpu_required(),
                "FULGURITE_REQUIRE_GPU=1 but no adapter: this run was asked to compare the GPU \
                 with the CPU and there is no GPU to compare (set FULGURITE_ALLOW_SKIP=1 on the \
                 recipe to skip deliberately)"
            );
            eprintln!("gpu: no adapter — skipping (this is a supported configuration)");
            None
        }
    }
}

fn canvas() -> Canvas {
    let mut c = match fulgurite_shell::text::FontStack::system() {
        Some(f) => Canvas::with_font(W, H, &f),
        None => Canvas::new(W, H),
    };
    c.images = Some(Box::new(Card::new()));
    c
}

/// Which baseline row applies to the adapter that ran, from the device
/// type the adapter line carries (M51 §0 rule 1).
fn baseline_for(adapter: &str) -> (&'static str, Option<&'static [usize; NREG]>) {
    if adapter.contains("DiscreteGpu") {
        ("discrete", Some(&BASE_DISCRETE))
    } else if adapter.contains("Cpu") {
        ("cpu", Some(&BASE_CPU))
    } else {
        ("unmeasured class", None)
    }
}

/// Pixels over `soft` inside `r` (`[x0, y0, x1, y1)`, whole pixels,
/// clamped to the frame), and the worst channel delta there.
fn region_over(a: &[u8], b: &[u8], w: u32, r: [u32; 4], soft: u8) -> (usize, u8) {
    same_frame(a, b);
    let h = (a.len() / 4) as u32 / w;
    let mut over = 0;
    let mut worst = 0u8;
    for y in r[1]..r[3].min(h) {
        for x in r[0]..r[2].min(w) {
            let i = ((y * w + x) * 4) as usize;
            let d = (0..3).map(|k| a[i + k].abs_diff(b[i + k])).max().unwrap_or(0);
            worst = worst.max(d);
            if d > soft {
                over += 1;
            }
        }
    }
    (over, worst)
}

/// **Two buffers of one frame, or a failure by name** (M91/T91.64,
/// R-wgpu-15). `compare` zipped its buffers, so a readback that came back
/// empty (`Gpu::read_rgba`'s answer to a failed map) scored as identical
/// to any canvas, and two comparing tests stayed green with the GPU's
/// pixels gone.
fn same_frame(a: &[u8], b: &[u8]) {
    assert!(
        !a.is_empty() && a.len() == b.len() && a.len().is_multiple_of(4),
        "the two frames are not the same size: {} and {} bytes (an empty one is a failed readback)",
        a.len(),
        b.len()
    );
}

/// Per-pixel comparison over the whole frame: the worst channel
/// difference, and how many pixels differ by more than `soft`.
fn compare(a: &[u8], b: &[u8], soft: u8) -> (u8, usize) {
    same_frame(a, b);
    let mut worst = 0u8;
    let mut over = 0usize;
    for (pa, pb) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        let mut d = 0u8;
        for k in 0..3 {
            d = d.max(pa[k].abs_diff(pb[k]));
        }
        worst = worst.max(d);
        if d > soft {
            over += 1;
        }
    }
    (worst, over)
}

/// M51/T51.1: [`frame`] draws every kind [`kind`] knows, except those
/// `kind` names another file for. Runs without an adapter.
#[test]
fn the_frame_uses_every_command() {
    let mut seen = [false; KINDS];
    for c in &frame().cmds {
        seen[kind(c).0] = true;
    }
    // One sample of every kind, to ask `kind` for its name and owner:
    // the exhaustive match cannot be iterated, so the samples are the
    // list, and a missing sample is an uncovered index below.
    let r = [0.0, 0.0, 1.0, 1.0];
    let samples = [
        Cmd::Rect { rect: r, color: PAGE },
        Cmd::RoundedRect { rect: r, color: PAGE, radius: 0.0 },
        Cmd::StrokedRect { rect: r, color: PAGE, radius: 0.0, width: 1.0 },
        Cmd::Shadow { rect: r, color: PAGE, radius: 0.0, spread: 1.0, offset: Point::default() },
        Cmd::Text { rect: r, text: (0, 0), size: 1.0, weight: 400.0, line_height: 0, look: fulgurite::style::TextLook::START, color: PAGE },
        Cmd::Line { a: Point { x: 0.0, y: 0.0 }, b: Point { x: 1.0, y: 1.0 }, width: 1.0, color: PAGE },
        Cmd::Gradient { rect: r, stops: Stops::two(PAGE, PAGE), kind: GradKind::Linear, geom: [0.0; 3], corner: 0.0 },
        Cmd::Image { rect: r, id: CARD_ID, tint: PAGE, frame: 0 },
        Cmd::Glass { rect: r, radius: 0.0, material: fulgurite::display::Material::LIQUID },
        Cmd::PushClip { rect: r },
        Cmd::PopClip,
        Cmd::Path { rect: r, els: (0, 0), fill: PAGE, stroke: PAGE, width: 1.0 },
        #[cfg(fulgurite_shader)]
        Cmd::Shader { rect: r, id: fulgurite::display::ShaderId(0), uniforms: (0, 0) },
        #[cfg(fulgurite_shader)]
        Cmd::ShaderEnd,
    ];
    let mut named = [false; KINDS];
    let mut missing = Vec::new();
    for c in &samples {
        let (i, name, elsewhere) = kind(c);
        named[i] = true;
        match elsewhere {
            Some(file) => println!("{name}: compared in {file}"),
            None if seen[i] => println!("{name}: in the frame"),
            None => missing.push(name),
        }
    }
    let unsampled: Vec<usize> = (0..KINDS).filter(|i| !named[*i]).collect();
    assert!(unsampled.is_empty(), "kinds with no sample here: {unsampled:?}");
    assert!(missing.is_empty(), "commands the parity frame does not draw: {missing:?}");
}

#[test]
fn the_gpu_path_draws_a_frame() {
    let Some(mut g) = gpu() else { return };
    g.clear(PAGE);
    g.render_scene(Scene::whole(&frame(), W, H));
    let px = g.read_rgba();
    assert_eq!(px.len(), (W * H * 4) as usize);

    let inked = px
        .chunks_exact(4)
        .filter(|p| p[0] != PAGE.0 || p[1] != PAGE.1 || p[2] != PAGE.2)
        .count();
    let frac = inked as f32 / (W * H) as f32;
    assert!(frac > 0.10, "the frame is nearly blank ({frac:.3} inked)");

    // The red rect's interior is exactly the colour asked for: coverage
    // is 1 well inside a shape, so this is not a tolerance question.
    let at = |x: u32, y: u32| {
        let i = ((y * W + x) * 4) as usize;
        Color(px[i], px[i + 1], px[i + 2], px[i + 3])
    };
    assert_eq!(at(40, 25), Color(200, 60, 60, 255), "inside the rect");
    assert_eq!(at(5, 5), Color(250, 250, 250, 255), "outside everything");
    // Clipped away: the grey rect spans x 140..230 but its scope starts
    // at 150, so 145 must still be the page.
    assert_eq!(at(145, 30), Color(250, 250, 250, 255), "escaped its clip scope");
    assert_eq!(at(170, 30), Color(120, 120, 120, 255), "inside its clip scope");
}

/// M51/T51.1 (R9-F7, R9-F2): every region within its own bound, and the
/// page outside every region identical.
#[test]
fn every_region_is_within_its_own_bound() {
    let Some(mut g) = gpu() else { return };
    let mut c = canvas();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&frame(), W, H));
    g.clear(PAGE);
    g.render_scene(Scene::whole(&frame(), W, H));
    let gp = g.read_rgba();
    let (class, base) = baseline_for(g.adapter());
    println!("adapter: {} -- baselines: {class}", g.adapter());
    // M83/T83.5: the shader region's setup -- the GPU ran its pipeline
    // rather than the fallback both backends would agree on anyway.
    #[cfg(feature = "shader")]
    {
        let passes = g.shader_stats().passes;
        println!("shader passes in the GPU frame: {passes} (setup >= 1)");
        assert!(passes >= 1, "the GPU drew the shader region's fallback, not its pipeline");
    }

    let mut red = Vec::new();
    for (i, r) in REGIONS.iter().enumerate() {
        let (over, worst) = region_over(&c.pixels, &gp, W, r.bbox, 8);
        let b = match base {
            Some(row) => format!("baseline {} on {class}", row[i]),
            None => format!("no baseline for {class}"),
        };
        println!("{}: {over} px over 8 (bound {}, {b}), worst {worst}", r.name, bound(i));
        if over > bound(i) {
            red.push((r.name, over, bound(i)));
        }
    }
    // The page: every pixel in no region's box.
    let mut page_over = 0;
    for y in 0..H {
        for x in 0..W {
            let inside = REGIONS.iter().any(|r| x >= r.bbox[0] && x < r.bbox[2] && y >= r.bbox[1] && y < r.bbox[3]);
            if !inside {
                let i = ((y * W + x) * 4) as usize;
                if (0..3).any(|k| c.pixels[i + k].abs_diff(gp[i + k]) > 8) {
                    page_over += 1;
                }
            }
        }
    }
    println!("page (outside every region): {page_over} px over 8 (bound 0)");
    let (worst, over) = compare(&c.pixels, &gp, 8);
    println!(
        "whole frame, for the record: {over} px ({:.2}%) over 8, worst {worst} -- no longer a bound",
        over as f32 / (W * H) as f32 * 100.0
    );
    assert!(red.is_empty(), "regions over their bounds (name, px, bound): {red:?}");
    assert_eq!(page_over, 0, "{page_over} px differ outside every named region: a shape escaped its box");
}

#[test]
fn interiors_are_identical_not_merely_close() {
    // The stronger half of the comparison: away from every edge, the
    // two backends must agree almost exactly. If they do not, the
    // difference is a blend or a colour-space bug rather than
    // antialiasing, and the region bounds would have hidden it.
    let Some(mut g) = gpu() else { return };
    let mut c = canvas();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&frame(), W, H));
    g.clear(PAGE);
    g.render_scene(Scene::whole(&frame(), W, H));
    let gp = g.read_rgba();

    for (x, y, what) in [
        (40u32, 25u32, "opaque rect"),
        (100, 28, "rounded rect"),
        (195, 90, "card over its shadow"),
        (40, 155, "translucent rect over the page"),
        (110, 108, "gradient"),
        (98, 148, "image"),
    ] {
        let i = ((y * W + x) * 4) as usize;
        for k in 0..3 {
            let d = c.pixels[i + k].abs_diff(gp[i + k]);
            assert!(d <= 2, "{what} at ({x},{y}) channel {k}: {} vs {} ", c.pixels[i + k], gp[i + k]);
        }
    }
}

#[test]
fn a_partial_redraw_is_bit_identical_to_a_full_one() {
    let Some(mut g) = gpu() else { return };

    // Frame 1, the ground both later frames are compared from.
    g.clear(PAGE);
    g.render_scene(Scene::whole(&frame(), W, H));
    let full_first = g.read_rgba();

    // The change, and the region it damaged.
    //
    // **Both are placed inside the translucent rect on purpose, and the
    // region's edges are fractional on purpose.** Those two choices are
    // what give the test teeth, and it took a fault injection to learn
    // it: with whole-pixel damage over opaque content, this test passes
    // whether or not `snap_out` exists, because a boundary pixel that
    // is then covered by an opaque command has its half-cleared value
    // overwritten, and a boundary pixel over unchanged background is
    // being blended with a copy of itself.
    //
    // Under *translucent* content neither rescue applies: an
    // antialiased clear leaves `0.7·page + 0.3·(page under glass)` at
    // the edge, the glass is then blended over it a second time, and
    // the pixel differs from a full render. That is the artefact
    // `snap_out` exists to prevent, and this is where it shows.
    let mut second = frame();
    second.rect([20.0, 148.0, 60.0, 162.0], Color(0, 0, 0, 255));
    let damage = [15.3, 144.7, 65.2, 166.4];

    g.draw(&second, Some(damage), Some((PAGE, damage)));
    let partial = g.read_rgba();

    g.clear(PAGE);
    g.render_scene(Scene::whole(&second, W, H));
    let full = g.read_rgba();

    assert_ne!(partial, full_first, "the second frame changed nothing — the test proves nothing");
    let (worst, over) = compare(&partial, &full, 0);
    assert_eq!(
        (worst, over),
        (0, 0),
        "a partial redraw must be *identical* to a full one on this backend"
    );
}

#[test]
fn tolerance_is_bounded_at_fractional_edges() {
    // The one place the two backends are known to disagree, isolated:
    // a rect whose edges land between pixels. The software canvas fills
    // from floor(x0) to ceil(x1) — whole pixels, no ramp — and the GPU
    // ramps. The disagreement must stay *at the edge*: one column and
    // one row, not a shifted shape.
    let Some(mut g) = gpu() else { return };
    let mut l = DisplayList::new();
    l.rect([10.4, 10.4, 60.6, 50.6], Color(0, 0, 0, 255));

    let mut c = canvas();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&l, W, H));
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, W, H));
    let gp = g.read_rgba();

    let at = |px: &[u8], x: u32, y: u32| px[((y * W + x) * 4) as usize];
    // Interiors agree exactly.
    assert_eq!(at(&c.pixels, 30, 30), at(&gp, 30, 30), "interior");
    assert_eq!(at(&c.pixels, 5, 5), at(&gp, 5, 5), "exterior");
    // The boundary column is where they differ, and the difference is
    // the software arm being *more* covered, not less.
    assert_eq!(at(&c.pixels, 10, 30), 0, "software fills the boundary pixel whole");
    assert!(at(&gp, 10, 30) > 0, "the GPU ramps it");

    // **What has no ramp to differ by: a clip, a line's own box, and a
    // text run's rect** (M91/T91.60, R-wgpu-1). A shape's *coverage* may
    // ramp; which pixels a command may touch at all is the module rule of
    // `fulgurite_shell::software` -- `floor(x0)..ceil(x1)` of its clipped
    // rect -- and `Scaled` snaps none of these three, so at 1.25 or 1.5
    // they reach both backends fractional as a rule. Until T91.60 the GPU
    // tested the clip at pixel *centres*: a row less than half inside a
    // clip scope was dropped (255 levels), a line's one-pixel antialiased
    // skirt was discarded by the line's own box (50 levels), and a glyph
    // row under a text run's fractional far edge was cut.
    //
    // The edges here are `.75` and `.25` and `.3`, not `.4`/`.6`: at a
    // centre-test the first two lose a whole row and the third a column,
    // which is the case the check above cannot see.
    let mut l = DisplayList::new();
    l.push_clip([0.0, 10.75, 64.0, 20.25]);
    l.rect([0.0, 0.0, 64.0, 40.0], Color(0, 0, 0, 255));
    l.pop_clip();
    l.line(Point { x: 80.3, y: 10.0 }, Point { x: 80.3, y: 60.0 }, 1.0, Color(0, 0, 0, 255));
    // Glyphs taller than the rect, so its far edge cuts their ink.
    l.text([10.0, 100.0, 230.0, 109.4], "HHHHHHHHHHHHHHHHHHHH", 18.0, Color(0, 0, 0, 255));
    let mut c = canvas();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&l, W, H));
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, W, H));
    let gp = g.read_rgba();
    // Each path's edge row or column, over 8 levels, and the worst delta.
    let row = |y: u32, x0: u32, x1: u32| region_over(&c.pixels, &gp, W, [x0, y, x1, y + 1], 8);
    let col = |x: u32, y0: u32, y1: u32| region_over(&c.pixels, &gp, W, [x, y0, x + 1, y1], 8);
    let (clip_top, clip_bot) = (row(10, 0, 64), row(20, 0, 64));
    let line = col(79, 12, 58);
    let text = row(109, 10, 230);
    // The setup landed: each edge pixel is inked on the side that obeys
    // the module rule, so a pair of blank rows cannot agree vacuously.
    let ink = |y: u32, x0: u32, x1: u32| (x0..x1).filter(|&x| at(&c.pixels, x, y) < 128).count();
    assert_eq!(ink(10, 0, 64), 64, "the software canvas inks clip row 10 (floor of 10.75)");
    assert_eq!(ink(20, 0, 64), 64, "the software canvas inks clip row 20 (ceil of 20.25 is 21)");
    assert!(at(&c.pixels, 79, 30) < 230, "the line's skirt column 79 carries ramp on the canvas: {}", at(&c.pixels, 79, 30));
    let text_ink = ink(109, 10, 230);
    assert!(text_ink >= 20, "the run's glyphs reach its far edge row 109: {text_ink} px inked");
    println!(
        "fractional clip/line/text edges, px over 8 (bound 0): clip row 10 {clip_top:?}, clip row 20 \
         {clip_bot:?}, line column 79 {line:?} (canvas {} gpu {}), text row 109 {text:?} ({text_ink} px inked)",
        at(&c.pixels, 79, 30),
        at(&gp, 79, 30)
    );
    assert_eq!(clip_top.0, 0, "a clip's fractional top edge: row 10 differs on {} px, worst {}", clip_top.0, clip_top.1);
    assert_eq!(clip_bot.0, 0, "a clip's fractional bottom edge: row 20 differs on {} px, worst {}", clip_bot.0, clip_bot.1);
    assert_eq!(line.0, 0, "a line's antialiased skirt: column 79 differs on {} px, worst {}", line.0, line.1);
    assert_eq!(text.0, 0, "a text run's fractional far edge: row 109 differs on {} px, worst {}", text.0, text.1);
}


/// M40/T40.0, R9-F5's GPU twin: hairlines painted **through `Scaled`**
/// at a fractional display scale agree within the stated tolerance.
///
/// `tolerance_is_bounded_at_fractional_edges` isolates the ramp
/// difference on a hand-built list, which is the documented one. What no
/// test did was paint through `Scaled` at a scale other than 1, which is
/// how every edge of a HiDPI frame is produced: at 1.25 each
/// 1-logical-px divider's edges land between pixels, the software canvas
/// fills both boundary rows whole and the GPU ramps them, and the review
/// measured 7.92% of a frame's pixels over 8 levels against this file's
/// 0.2% (`docs/results-deep-review.md` R9-F5). Snapping a rect's scaled
/// edges to device pixels (`docs/plan-physical-damage.md` §2.2) makes
/// the two agree, because a whole-pixel edge is where they already do.
const HAIRLINE_BOUND: usize = 2;

#[test]
fn hairlines_through_scaled_agree_at_fractional_scales() {
    let Some(mut g) = gpu() else { return };
    let mut worst_over = 0usize;
    for scale in [1.25f32, 1.5] {
        let mut l = DisplayList::new();
        {
            let mut s = fulgurite::Scaled::new(&mut l, scale);
            let p: &mut dyn fulgurite::Painter = &mut s;
            for y in [10.0f32, 13.0, 17.0, 22.0, 28.0, 35.0, 41.0, 50.0, 63.0, 77.0, 90.0, 111.0] {
                p.rect([3.0, y, 180.0, y + 1.0], Color(40, 40, 40, 255));
            }
            // Two fills that share a fractional edge, and a column rule.
            p.rect([3.0, 120.0, 90.0, 131.0], Color(200, 60, 60, 255));
            p.rect([3.0, 131.0, 90.0, 139.0], Color(40, 90, 200, 255));
            p.rect([150.0, 115.0, 151.0, 140.0], Color(0, 0, 0, 255));
        }
        let mut c = canvas();
        c.clear(PAGE);
        c.render_scene(Scene::whole(&l, W, H));
        g.clear(PAGE);
        g.render_scene(Scene::whole(&l, W, H));
        let (worst, over) = compare(&c.pixels, &g.read_rgba(), 8);
        // M51/T51.1: a region of its own, like every shape in `frame`.
        // The whole list is the region; its baseline is 0 on both adapter
        // classes (M40/T40.3 measured 0 before the move, and it reads 0
        // after it), so the bound is `2 × 0 + 2` where it was 0.2% of the
        // frame, 86 px.
        let bound = HAIRLINE_BOUND;
        println!(
            "hairlines at {scale}: {over} px over 8 (bound {bound}, baseline 0 on discrete and cpu), \
             worst {worst}"
        );
        worst_over = worst_over.max(over);
    }
    assert!(worst_over <= HAIRLINE_BOUND, "hairlines differ on {worst_over} px at a fractional scale (bound {HAIRLINE_BOUND})");
}

/// The GPU half of this file ran at all (M43/T43.10). Every other test
/// here returns early without an adapter, and a run of early returns is
/// green; this one prints the adapter and backend a comparison used, and
/// under FULGURITE_REQUIRE_GPU=1 fails when there is none.
#[test]
fn the_gpu_half_ran() {
    match gpu() {
        Some(g) => println!("adapter: {}", g.adapter()),
        None => println!("adapter: none -- the GPU half of this file compared nothing"),
    }
}

/// **Radial and rounded gradients on both backends** — M82/T82.2
/// (`docs/plan-paint-vocabulary.md`).
///
/// Two shapes, each rendered by both backends and held to the gradient
/// region's own bound ([`REGIONS`]):
///
/// - a radial whose resolved centre is pixel (47, 47)'s centre and whose
///   radius is 48 px along that row: the centre pixel is stop 0 and the
///   pixel at the radius, (95, 47), the last stop, within 2/255 on each
///   backend. Setup: the list holds exactly one radial `Gradient`;
/// - a gradient of one colour with `corner = 12` at (150, 20): the pixel
///   at (1, 1) inside it has coverage ≤ 1/255, and its centre is the stop
///   colour, on each backend. Not (3, 3), which is half-covered on
///   correct code.
///
/// **And it is the first frame here with two gradients in it.** The
/// rounded one is second on purpose: until T82.2 the shader's `Grad` was
/// 112 B against the Rust struct's 96 (a `vec3<u32>` pad aligns to 16),
/// so every gradient after the first read the wrong entry and drew
/// nothing (`shader.wgsl`, `Grad`).
///
/// Injections (T82.2's commit): the shader measures a radial from its
/// far end -- centre and edge swapped -- and the radial's region fails
/// parity; the shader ignores `params.x` for `KIND_GRADIENT`, and the
/// GPU's corner pixel is the stop colour; the `vec3<u32>` pad restored,
/// and the GPU's rounded gradient is the page.
#[test]
fn radial_and_rounded_gradients_agree_across_backends() {
    const FROM: Color = Color(250, 30, 30, 255);
    const TO: Color = Color(30, 30, 250, 255);
    // 128 x 64 at (16, 16): (47.5 - 16) / 128 and / 64 are exact in binary.
    let rect = [16.0, 16.0, 144.0, 80.0];
    let center = [0.24609375, 0.4921875];
    // The farthest corner from (47.5, 47.5) is (144, 80): 96.5 x 32.5.
    let radius = 48.0 / (96.5f32 * 96.5 + 32.5 * 32.5).sqrt();
    let rounded = [150.0, 20.0, 230.0, 80.0];
    let mut l = DisplayList::new();
    l.gradient(rect, Stops::two(FROM, TO), GradShape::Radial { center, radius }, 0.0);
    l.gradient(rounded, Stops::two(FROM, FROM), GradShape::Linear { angle: 0.0 }, 12.0);
    let radials = l.cmds.iter().filter(|c| matches!(c, Cmd::Gradient { kind: GradKind::Radial, .. })).count();
    println!("setup: {radials} radial gradient(s), {} command(s) (want 1 and 2)", l.cmds.len());
    assert_eq!((radials, l.cmds.len()), (1, 2), "the fixture must hold one radial and one rounded gradient");

    let Some(mut g) = gpu() else { return };
    let mut c = canvas();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&l, W, H));
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, W, H));
    let gp = g.read_rgba();

    let at = |px: &[u8], x: u32, y: u32| {
        let i = ((y * W + x) * 4) as usize;
        Color(px[i], px[i + 1], px[i + 2], 255)
    };
    let d = |a: Color, b: Color| a.0.abs_diff(b.0).max(a.1.abs_diff(b.1)).max(a.2.abs_diff(b.2));
    let cov = |got: Color| {
        let ch = |g: u8, i: u8, p: u8| if i == p { 0.0 } else { (g as f32 - p as f32) / (i as f32 - p as f32) };
        ch(got.0, FROM.0, PAGE.0).max(ch(got.1, FROM.1, PAGE.1)).max(ch(got.2, FROM.2, PAGE.2))
    };
    let mut wrong = Vec::new();
    for (name, px) in [("cpu", &c.pixels[..]), ("gpu", &gp[..])] {
        let (dc, de) = (d(at(px, 47, 47), FROM), d(at(px, 95, 47), TO));
        let (k, mid) = (cov(at(px, 151, 21)), at(px, 190, 50));
        println!(
            "{name}: radial centre {dc}/255 from stop 0, radius {de}/255 from the last stop (bound 2); \
             corner (1, 1) coverage {:.1}/255 (bound 1), centre {mid:?}",
            k * 255.0
        );
        if dc > 2 || de > 2 {
            wrong.push(format!("{name}: radial {dc}/{de}"));
        }
        if k > 1.0 / 255.0 || mid != FROM {
            wrong.push(format!("{name}: corner {:.1}/255, centre {mid:?}", k * 255.0));
        }
    }
    let gradient = REGIONS.iter().position(|r| r.name == "gradient").expect("a gradient region");
    let (ro, rw) = region_over(&c.pixels, &gp, W, [14, 14, 146, 82], 8);
    let (co, cw) = region_over(&c.pixels, &gp, W, [148, 18, 232, 82], 8);
    println!(
        "parity: radial {ro} px over 8 (worst {rw}), rounded {co} px over 8 (worst {cw}); bound {} (the gradient region's)",
        bound(gradient)
    );
    assert!(wrong.is_empty(), "probes off on a backend: {wrong:?}");
    assert!(ro <= bound(gradient), "the radial disagrees across backends: {ro} px over 8");
    assert!(co <= bound(gradient), "the rounded gradient disagrees across backends: {co} px over 8");
}

/// **Each backend passes the line pitch** — M80/T80.1.
///
/// Both backends place glyphs with the same `FontStack::place_run_into`,
/// so this cannot see a placer bug (`tests/line_height.rs` in the shell
/// is that gate); it sees a backend that drops `Cmd::Text.line_height`
/// on its way there, which would paint the second line at the face's
/// spacing on one side and at the pitch on the other. The text region's
/// own bound applies.
#[test]
fn a_line_pitch_reaches_both_backends() {
    let Some(mut g) = gpu() else { return };
    let mut l = DisplayList::new();
    l.text_spaced([10.0, 20.0, 140.0, 100.0], "pitch\npitch", 14.0, 400.0, 24, fulgurite::style::TextAlign::Start, Color(0, 0, 0, 255));
    let mut c = canvas();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&l, W, H));
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, W, H));
    let gp = g.read_rgba();
    let bbox = [8, 18, 142, 102];
    let ink = |px: &[u8]| {
        (bbox[1]..bbox[3])
            .filter(|&y| (bbox[0]..bbox[2]).any(|x| px[((y * W + x) * 4) as usize] < 128))
            .count()
    };
    let (rows_cpu, rows_gpu) = (ink(&c.pixels), ink(&gp));
    let (over, worst) = region_over(&c.pixels, &gp, W, bbox, 8);
    let text = REGIONS.iter().position(|r| r.name == "text").expect("a text region");
    println!(
        "line_height 24: {over} px over 8 (bound {}, the text region's), worst {worst}; \
         inked rows cpu {rows_cpu}, gpu {rows_gpu}",
        bound(text)
    );
    assert!(rows_cpu > 14, "setup: the canvas painted {rows_cpu} rows, not two lines");
    assert!(over <= bound(text), "the backends disagree on a pitched run: {over} px over 8");
}

/// **Each backend passes the alignment** — M63/T63.3.
///
/// The same shape of check as the line pitch's: both backends place
/// through the painter's `TextPaint::place`, which aligns each line, so
/// this sees a backend that drops `Cmd::Text.align` on its way there and
/// paints every line at the left on one side. Two lines of different
/// widths, `End` in a box much wider than either, and each backend's right
/// ink edge is read beside the region's bound.
///
/// *Injection:* the GPU handing the painter `Start`: the GPU's ink ends at
/// x 43 against the canvas's 139, 462 px over 8 against a bound of 2.
#[test]
fn an_alignment_reaches_both_backends() {
    let Some(mut g) = gpu() else { return };
    let mut l = DisplayList::new();
    l.text_spaced([10.0, 20.0, 140.0, 100.0], "pitch\nit", 14.0, 400.0, 24, fulgurite::style::TextAlign::End, Color(0, 0, 0, 255));
    let mut c = canvas();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&l, W, H));
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, W, H));
    let gp = g.read_rgba();
    let bbox = [8, 18, 142, 102];
    let right = |px: &[u8]| {
        (bbox[0]..bbox[2])
            .filter(|&x| (bbox[1]..bbox[3]).any(|y| px[((y * W + x) * 4) as usize] < 128))
            .max()
            .unwrap_or(0)
    };
    let (cpu, gpu) = (right(&c.pixels), right(&gp));
    let (over, worst) = region_over(&c.pixels, &gp, W, bbox, 8);
    let text = REGIONS.iter().position(|r| r.name == "text").expect("a text region");
    println!(
        "align End: {over} px over 8 (bound {}, the text region's), worst {worst}; \
         rightmost ink column cpu {cpu}, gpu {gpu} (the box ends at 140)",
        bound(text)
    );
    assert!(cpu > 120, "setup: the canvas's ink ends at x {cpu}, so the run was not aligned to the end");
    assert!(over <= bound(text), "the backends disagree on an aligned run: {over} px over 8, ink ending at {cpu} and {gpu}");
}

/// **Each backend draws a decoration** — M64/T64.12.
///
/// Both backends place through the painter, which adds the decoration as
/// a `text::DECORATION` placement; this sees a backend that hands the
/// painter the alignment alone, or that looks a decoration up as a glyph
/// (which draws nothing). Two lines underlined, and the rows each backend
/// inks across the first line's whole ink span are read beside the text
/// region's bound.
///
/// *Injection:* the GPU skipping a decoration placement: named in the plan's
/// T64.12 entry.
#[test]
fn a_decoration_reaches_both_backends() {
    let Some(mut g) = gpu() else { return };
    let look = fulgurite::style::TextLook::new(fulgurite::style::TextAlign::Start, fulgurite::style::TextDecoration::Underline);
    let mut l = DisplayList::new();
    l.text_run([10.0, 20.0, 140.0, 100.0], "HEH\nHE", 14.0, 400.0, 24, look, Color(0, 0, 0, 255));
    let mut c = canvas();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&l, W, H));
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, W, H));
    let gp = g.read_rgba();
    let bbox = [8, 18, 142, 102];
    // Rows whose ink runs unbroken for at least 20 px: a decoration's, not
    // a capital's, whose strokes are a few px wide and apart.
    let lines = |px: &[u8]| {
        (bbox[1]..bbox[3])
            .filter(|&y| {
                let mut run = 0;
                let mut best = 0;
                for x in bbox[0]..bbox[2] {
                    run = if px[((y * W + x) * 4) as usize] < 128 { run + 1 } else { 0 };
                    best = best.max(run);
                }
                best >= 20
            })
            .count()
    };
    let (cpu, gpu) = (lines(&c.pixels), lines(&gp));
    let (over, worst) = region_over(&c.pixels, &gp, W, bbox, 8);
    let text = REGIONS.iter().position(|r| r.name == "text").expect("a text region");
    println!(
        "underline: {over} px over 8 (bound {}, the text region's), worst {worst}; \
         rows inked 20 px unbroken: cpu {cpu}, gpu {gpu}",
        bound(text)
    );
    assert!(cpu > 0, "setup: the canvas drew no decoration");
    assert_eq!(cpu, gpu, "the backends disagree on how many rows the decoration inks");
    assert!(over <= bound(text), "the backends disagree on a decorated run: {over} px over 8");
}

/// **An offset, coloured shadow agrees across the backends** — M63/T63.6.
///
/// The offset moves its rect in the display list (and, since M102/T102.9,
/// travels in the command so a renderer knows where the caster is) and the
/// colour was always the command's, so this sees a backend
/// that ignores the command's colour (the 30% black every shadow had
/// before T63.6) or draws at a rect of its own. The shadow region's own
/// bound applies, and the GPU's ink is read as red over green at the
/// offset side, so a grey shadow on one backend fails by name.
#[test]
fn an_offset_coloured_shadow_agrees_across_backends() {
    let Some(mut g) = gpu() else { return };
    let red = Color(210, 30, 30, 150);
    let mut l = DisplayList::new();
    l.shadow([40.0, 40.0, 120.0, 100.0], 8.0, 10.0, Some(Point { x: 14.0, y: -8.0 }), red);
    let Cmd::Shadow { rect, color, .. } = l.cmds[0] else { panic!("setup: no shadow recorded") };
    println!("setup: the shadow's rect {rect:?} (want [54, 32, 134, 92]), colour {color:?}");
    assert_eq!((rect, color), ([54.0, 32.0, 134.0, 92.0], red), "setup: the list did not move or colour the shadow");
    let mut c = canvas();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&l, W, H));
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, W, H));
    let gp = g.read_rgba();
    let bbox = [40, 18, 150, 106];
    let (over, worst) = region_over(&c.pixels, &gp, W, bbox, 8);
    let shadow = REGIONS.iter().position(|r| r.name == "shadow").expect("a shadow region");
    // The ring's right edge, past the box's own: (140, 62) is 6 px out.
    let hue = |px: &[u8]| {
        let i = ((62 * W + 139) * 4) as usize;
        px[i] as i32 - px[i + 1] as i32
    };
    println!(
        "offset shadow: {over} px over 8 (bound {}, the shadow region's), worst {worst}; red over green at (139, 62): cpu {}, gpu {} (page {})",
        bound(shadow),
        hue(&c.pixels),
        hue(&gp),
        PAGE.0 as i32 - PAGE.1 as i32
    );
    assert!(hue(&c.pixels) > 10, "setup: the canvas did not ink the shadow red where the offset puts it");
    assert!(hue(&gp) > 10, "the GPU did not ink the shadow in its colour where the offset puts it");
    assert!(over <= bound(shadow), "the backends disagree on an offset, coloured shadow: {over} px over 8");
}

/// **No seam between a card and its shadow, on the GPU** — M102/T102.9
/// (`docs/plan-gpu-fidelity.md`, M51 §6).
///
/// The shader skipped every pixel deeper than one unit inside the
/// *dropped* shadow box, so the rows between the card's bottom edge and
/// that line were painted by nothing: the page showed through. The probe
/// reads the column under the card's centre, from its bottom edge down,
/// on both backends, and prints each reading beside the page. The
/// software half is `fulgurite-shell/tests/shadow_seam.rs`.
#[test]
fn the_shadow_has_no_seam_under_its_card() {
    let Some(mut g) = gpu() else { return };
    let card = [40.0, 40.0, 160.0, 100.0];
    let mut l = DisplayList::new();
    l.shadow(card, 8.0, 8.0, None, Color(0, 0, 0, 80));
    l.rounded_rect(card, Color(255, 255, 255, 255), 8.0);
    let drop = fulgurite::display::shadow_drop(card, 8.0, None);
    let mut c = canvas();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&l, W, H));
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, W, H));
    let gp = g.read_rgba();
    let x = 100u32;
    let at = |px: &[u8], y: u32| px[((y * W + x) * 4) as usize];
    let (y0, y1) = (card[3] as u32, drop[3].floor() as u32);
    assert!(y1 > y0 + 1, "setup: the drop leaves rows to probe ({y0}..{y1})");
    for y in y0..y1 {
        let (cpu, gpu) = (at(&c.pixels, y), at(&gp, y));
        println!("under the card at ({x}, {y}): cpu {cpu}, gpu {gpu}, page {}", PAGE.0);
        assert!(cpu + 20 < PAGE.0, "the canvas leaves a seam at ({x}, {y}): {cpu}, the page is {}", PAGE.0);
        assert!(gpu + 20 < PAGE.0, "the GPU leaves a seam at ({x}, {y}): {gpu}, the page is {}", PAGE.0);
        assert!((cpu as i32 - gpu as i32).abs() <= 2, "the backends disagree under the card at ({x}, {y}): {cpu} vs {gpu}");
    }
}

/// **Both backends paint shaped** — M81/T81.3 (`docs/plan-shaped-paint.md`).
///
/// A region holding `שלום world 123` on a stack in `Shaping::Complex`,
/// given to both backends: each places its glyphs through the same
/// `FontStack::place_run_into`, whose `Complex` branch shapes, so the
/// region agrees within the text region's own bound. Setup: the region
/// has ink on both, and the run went through `unicode_bidi` (2 runs: one
/// per backend, printed).
///
/// Injection (T81.3's commit): the GPU shapes with a `Basic` clone of the
/// stack it was given (a GPU-only break; G9's "logical order" injection
/// could not fire, since glyph positions are absolute); the region's
/// differing pixels exceed its bound.
///
/// **Phased since M81/T81.8**: both backends draw a shaped glyph at the
/// column and third `text::pen_of` decides, and the region's glyphs land on
/// more than one third (counted from the same placements, printed; setup
/// ≥ 2). Injection (T81.8's commit): the wgpu site rounds instead of
/// calling `pen_of`; the region's differing pixels print over the bound.
#[cfg(feature = "shaping")]
#[test]
fn a_shaped_run_agrees_across_the_backends() {
    use fulgurite_shell::fonts::Shaping;
    use fulgurite_shell::text::{text_counters, FontStack};
    let Some(mut g) = gpu() else { return };
    let font = FontStack::system().expect("a system face").with_shaping(Shaping::Complex);
    g.set_font(Some(&font));
    let mut c = Canvas::with_font(W, H, &font);
    let mut l = DisplayList::new();
    l.text([10.0, 20.0, 230.0, 44.0], "\u{5e9}\u{5dc}\u{5d5}\u{5dd} world 123", 16.0, Color(0, 0, 0, 255));
    let before = text_counters();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&l, W, H));
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, W, H));
    let after = text_counters();
    let gp = g.read_rgba();
    let bbox = [8, 18, 232, 46];
    let ink = |px: &[u8]| {
        (bbox[1]..bbox[3])
            .flat_map(|y| (bbox[0]..bbox[2]).map(move |x| (x, y)))
            .filter(|&(x, y)| px[((y * W + x) * 4) as usize] < 128)
            .count()
    };
    let (ink_cpu, ink_gpu) = (ink(&c.pixels), ink(&gp));
    let (over, worst) = region_over(&c.pixels, &gp, W, bbox, 8);
    let text = REGIONS.iter().position(|r| r.name == "text").expect("a text region");
    let (shaped, bidi) = (after.complex - before.complex, after.bidi - before.bidi);
    let (placed, _) = font.place_run(l.str_of(text_range(&l)), 16.0, 400.0, 220.0);
    let mut phases = [0usize; 4];
    for p in &placed {
        phases[fulgurite::text::pen_of(10.0 + p.x, p).key.phase as usize] += 1;
    }
    let thirds = phases[1..].iter().filter(|&&n| n > 0).count();
    println!(
        "shaped region: {over} px over 8 (bound {}, the text region's), worst {worst}; inked px cpu {ink_cpu}, \
         gpu {ink_gpu}; {shaped} runs through the shaper, {bidi} ordered by unicode_bidi (setup > 0); \
         glyphs per phase 0/1/2/3 {phases:?}, {thirds} thirds (setup ≥ 2)",
        bound(text)
    );
    assert!(thirds >= 2, "setup: the shaped region's glyphs land on {thirds} third(s) {phases:?}: nothing phased to compare");
    assert!(ink_cpu > 0 && ink_gpu > 0, "setup: the region has no ink (cpu {ink_cpu}, gpu {ink_gpu})");
    // At least the software canvas shaped it; a GPU that did not is the
    // defect, and the bound below names it.
    assert!(bidi >= 1, "setup: the run was never shaped ({bidi} bidi runs)");
    assert!(over <= bound(text), "the backends disagree on a shaped run: {over} px over 8");
}

/// The string range of the list's first `Cmd::Text`.
#[cfg(feature = "shaping")]
fn text_range(l: &DisplayList) -> (u32, u32) {
    l.cmds
        .iter()
        .find_map(|c| match c {
            Cmd::Text { text, .. } => Some(*text),
            _ => None,
        })
        .expect("the list holds a text run")
}

/// M51/T51.0 (R9-F1): a glyph set larger than one frame's atlas.
///
/// The review's corpus: printable ASCII in eight sizes and two weights,
/// painted **through `Scaled` at 2** into a 3840×2160 frame, which is a
/// 4K HiDPI screen of type specimens. At scale 1 it fits the 1024² glyph
/// atlas; at 2 it does not fit an *empty* one either, and until M51 the
/// give-up branch submitted what fitted, counted nothing and logged
/// nothing — so a tenth of the text's ink was missing every frame while
/// three documents said a glyph is never dropped.
///
/// Two frames: the first fills the atlas from empty, the second is the
/// steady state. Printed: resets and give-ups per frame, the atlas edge,
/// and the dark-pixel count on both backends beside each other.
fn specimen(scale: f32) -> DisplayList {
    let ascii: String = (0x20u8..0x7f).map(char::from).collect();
    let mut l = DisplayList::new();
    {
        let mut s = fulgurite::Scaled::new(&mut l, scale);
        let p: &mut dyn fulgurite::Painter = &mut s;
        let mut y = 4.0f32;
        for size in [10.0f32, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0] {
            for weight in [400.0f32, 700.0] {
                p.text_weighted([4.0, y, 1916.0, y + size * 1.4], &ascii, size, weight, Color(0, 0, 0, 255));
                y += size * 1.4;
            }
        }
    }
    l
}

/// Dark pixels, which on a light page is text ink.
fn ink(px: &[u8]) -> usize {
    px.chunks_exact(4).filter(|p| p[0] < 128).count()
}

fn atlas_case(scale: f32) -> Option<(fulgurite_wgpu::AtlasStats, usize, usize)> {
    const AW: u32 = 3840;
    const AH: u32 = 2160;
    let mut g = gpu_sized(AW, AH)?;
    let face = fulgurite_shell::text::FontStack::system()
        .expect("the atlas case needs a real face: block glyphs never touch the atlas");
    g.set_font(Some(&face));
    let list = specimen(scale);
    let mut c = Canvas::with_font(AW, AH, &face);
    c.clear(PAGE);
    c.render_scene(Scene::whole(&list, AW, AH));
    let mut per_frame = Vec::new();
    for _ in 0..2 {
        let before = g.atlas_stats();
        g.clear(PAGE);
        g.render_scene(Scene::whole(&list, AW, AH));
        let after = g.atlas_stats();
        per_frame.push((
            after.resets - before.resets,
            after.growths - before.growths,
            after.give_ups - before.give_ups,
        ));
    }
    let stats = g.atlas_stats();
    let (sw, gw) = (ink(&c.pixels), ink(&g.read_rgba()));
    eprintln!(
        "atlas at scale {scale}: resets/growths/give-ups per frame {per_frame:?}, glyph atlas {}², \
         ink software {sw} px, gpu {gw} px ({:.1}% missing)",
        stats.glyph_size,
        (sw as f64 - gw as f64) / sw as f64 * 100.0
    );
    Some((stats, sw, gw))
}

#[test]
fn a_glyph_set_that_fits_is_drawn_whole_at_scale_1() {
    let Some((stats, sw, gw)) = atlas_case(1.0) else { return };
    assert_eq!(
        (stats.resets, stats.growths, stats.give_ups),
        (0, 0, 0),
        "scale 1 fits the starting atlas: nothing to reset, grow or give up"
    );
    assert!(sw > 10_000, "the corpus drew almost nothing ({sw} px): the setup did not happen");
    let d = sw.abs_diff(gw) as f64 / sw as f64;
    assert!(d < 0.001, "text ink differs by {:.3}% (bound 0.1%)", d * 100.0);
}

#[test]
fn a_glyph_set_larger_than_the_atlas_is_drawn_whole_at_scale_2() {
    let Some((stats, sw, gw)) = atlas_case(2.0) else { return };
    assert!(sw > 10_000, "the corpus drew almost nothing ({sw} px): the setup did not happen");
    assert_eq!(stats.give_ups, 0, "the atlas gave up {} times: glyphs were dropped", stats.give_ups);
    // The setup: this corpus must overflow the starting atlas, or the
    // growth path was never taken and the case proves nothing about it.
    assert!(stats.growths >= 1, "the atlas never grew: the corpus did not overflow it");
    let d = sw.abs_diff(gw) as f64 / sw as f64;
    assert!(d < 0.001, "text ink differs by {:.3}% (bound 0.1%)", d * 100.0);
}



/// A 16×16 RGBA test card: four quadrants of distinct colour, one of them
/// half transparent, and a one-texel dark frame so a wrong scale or a
/// half-texel shift moves ink across an edge the comparison can see.
struct Card(Vec<u8>);

const CARD: u32 = 16;

impl Card {
    fn new() -> Card {
        let mut px = Vec::with_capacity((CARD * CARD * 4) as usize);
        for y in 0..CARD {
            for x in 0..CARD {
                let c = if x == 0 || y == 0 || x == CARD - 1 || y == CARD - 1 {
                    [20, 20, 30, 255]
                } else {
                    match (x < CARD / 2, y < CARD / 2) {
                        (true, true) => [220, 40, 40, 255],
                        (false, true) => [40, 180, 60, 255],
                        (true, false) => [40, 80, 220, 255],
                        (false, false) => [240, 200, 0, 128],
                    }
                };
                px.extend_from_slice(&c);
            }
        }
        Card(px)
    }
}

impl fulgurite::display::ImageSource for Card {
    fn image(&self, _: fulgurite::display::ImageId, _: u32) -> Option<(u32, u32, &[u8])> {
        Some((CARD, CARD, &self.0))
    }
}

/// The image placements: 1:1, 2×, tinted at 3×, with a translucent tint,
/// and one fractional placement. Each is `(name, rect, tint)`.
fn image_cases() -> [(&'static str, [f32; 4], Color); 5] {
    [
        ("1:1", [10.0, 10.0, 26.0, 26.0], Color(255, 255, 255, 255)),
        ("2x", [40.0, 10.0, 72.0, 42.0], Color(255, 255, 255, 255)),
        ("tinted 3x", [80.0, 10.0, 128.0, 58.0], Color(255, 160, 60, 255)),
        ("alpha", [140.0, 10.0, 172.0, 42.0], Color(255, 255, 255, 128)),
        ("fractional", [10.3, 70.6, 42.3, 102.6], Color(255, 255, 255, 255)),
    ]
}

fn image_frame() -> DisplayList {
    let mut l = DisplayList::new();
    // A dark bar under the translucent placement, so alpha is blended
    // over something that is not the page.
    l.rect([130.0, 20.0, 190.0, 32.0], Color(30, 30, 30, 255));
    for (_, r, tint) in image_cases() {
        l.image(r, fulgurite::display::ImageId(1), tint, 0);
    }
    l
}

/// M51/T51.0 (R9-F2): images agree across the backends.
///
/// No pixel corpus held a `Cmd::Image` until now, so deleting the GPU's
/// image arm left the workspace green. Each placement's interior (one
/// pixel in from its box) must agree to 8 levels, and its ink — pixels
/// that are not the page — must cover more than half its area, so an
/// image that is not drawn at all cannot pass by agreeing with a page
/// that is not drawn either.
#[test]
fn images_agree_across_the_backends() {
    let Some(mut g) = gpu() else { return };
    g.set_images(Box::new(Card::new()));
    let mut c = canvas();
    c.images = Some(Box::new(Card::new()));
    c.clear(PAGE);
    c.render_scene(Scene::whole(&image_frame(), W, H));
    g.clear(PAGE);
    g.render_scene(Scene::whole(&image_frame(), W, H));
    let gp = g.read_rgba();
    for (name, r, _) in image_cases() {
        let inner = [r[0].ceil() as u32 + 1, r[1].ceil() as u32 + 1, r[2].floor() as u32 - 1, r[3].floor() as u32 - 1];
        let area = ((inner[2] - inner[0]) * (inner[3] - inner[1])) as usize;
        let (over, worst) = region_over(&c.pixels, &gp, W, inner, 8);
        let inked = |px: &[u8]| {
            let mut n = 0;
            for y in inner[1]..inner[3] {
                for x in inner[0]..inner[2] {
                    let i = ((y * W + x) * 4) as usize;
                    if px[i..i + 3] != [PAGE.0, PAGE.1, PAGE.2] {
                        n += 1;
                    }
                }
            }
            n
        };
        let (ci, gi) = (inked(&c.pixels), inked(&gp));
        eprintln!(
            "image {name}: {over} px over 8 inside (bound 0), worst {worst}; inked software {ci}, \
             gpu {gi} of {area} (bound > {})",
            area / 2
        );
        assert!(gi > area / 2 && ci > area / 2, "image {name} is not drawn: inked {ci}/{gi} of {area}");
        assert_eq!(over, 0, "image {name}: {over} px differ by more than 8 inside the placement");
    }
}

/// A circle of radius `r` about `(cx, cy)` as four cubics (κ = 0.5523).
fn circle(cx: f32, cy: f32, r: f32) -> Vec<fulgurite::display::PathEl> {
    use fulgurite::display::PathEl;
    let k = 0.552_284_8 * r;
    let p = |x: f32, y: f32| Point { x: cx + x, y: cy + y };
    vec![
        PathEl::Move(p(r, 0.0)),
        PathEl::Cubic(p(r, k), p(k, r), p(0.0, r)),
        PathEl::Cubic(p(-k, r), p(-r, k), p(-r, 0.0)),
        PathEl::Cubic(p(-r, -k), p(-k, -r), p(0.0, -r)),
        PathEl::Cubic(p(k, -r), p(r, -k), p(r, 0.0)),
        PathEl::Close,
    ]
}

/// A ten-vertex star (not a pentagram: T82.5's "What building found").
fn star(cx: f32, cy: f32, outer: f32, inner: f32) -> Vec<fulgurite::display::PathEl> {
    use fulgurite::display::PathEl;
    let mut v = Vec::new();
    for i in 0..10 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let r = if i % 2 == 0 { outer } else { inner };
        let q = Point { x: cx + r * a.cos(), y: cy + r * a.sin() };
        v.push(if i == 0 { PathEl::Move(q) } else { PathEl::Line(q) });
    }
    v.push(PathEl::Close);
    v
}

/// The paths' parity scene: a filled star (lines), a filled **and
/// stroked** circle (cubics) at a fractional origin, and a stroked bar
/// rotated 30° by its transform.
fn path_scene() -> DisplayList {
    use fulgurite::display::{PathPaint, AFFINE_IDENTITY};
    let mut l = DisplayList::new();
    let none = Color(0, 0, 0, 0);
    l.path(&star(60.0, 60.0, 44.0, 20.0), AFFINE_IDENTITY, PathPaint { fill: Color(220, 60, 40, 255), stroke: none, width: 0.0 });
    l.path(
        &circle(160.375, 62.625, 36.0),
        AFFINE_IDENTITY,
        PathPaint { fill: Color(40, 120, 220, 200), stroke: Color(20, 30, 60, 255), width: 3.0 },
    );
    let (s, c) = (30f32.to_radians().sin(), 30f32.to_radians().cos());
    let bar = [
        fulgurite::display::PathEl::Move(Point { x: -40.0, y: 0.0 }),
        fulgurite::display::PathEl::Line(Point { x: 40.0, y: 0.0 }),
    ];
    l.path(&bar, [c, s, -s, c, 120.0, 140.0], PathPaint { fill: none, stroke: Color(30, 150, 80, 255), width: 6.0 });
    l
}

fn inked(px: &[u8]) -> usize {
    px.chunks_exact(4).filter(|q| q[0] != PAGE.0 || q[1] != PAGE.1 || q[2] != PAGE.2).count()
}

/// **Paths on both backends** — M82/T82.6 (`docs/plan-paint-vocabulary.md`;
/// it inverts T82.5's pin, under which the GPU drew 0 px of a path the
/// software canvas inked 6,400 px of).
///
/// The GPU rasterises each paint's mask with the software canvas's own
/// `rasterize_path`, at the origin the canvas uses, so the coverage is the
/// same bytes and only the blend may round differently: **max channel
/// delta ≤ 1 for each paint alone over the opaque page** (four paints:
/// the star's fill, the circle's fill and stroke, the bar's stroke), and
/// ≤ 2 over the whole scene, where the circle's stroke blends over its
/// translucent fill and each of the two blends may round by one
/// (`docs/plan-paint-vocabulary.md`, "What building found", T82.6: 31 px
/// at 2 on llvmpipe, 0 on the RTX 4070). The inked pixel count is printed
/// (setup: both backends ink, the GPU at least half the software
/// count). The filled-and-stroked circle rasterises exactly 2 masks.
///
/// Injections (T82.6's commit): one key for both paints (the stroke draws
/// the fill's mask); the mask rasterised at the integer origin, without
/// the fractional offset.
#[test]
fn paths_agree_across_backends() {
    let l = path_scene();
    let paths = l.cmds.iter().filter(|c| matches!(c, Cmd::Path { .. })).count();
    assert_eq!(paths, 3, "setup: the scene must hold three paths");
    let mut c = canvas();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&l, W, H));
    let Some(mut g) = gpu() else { return };
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, W, H));
    let gp = g.read_rgba();
    let (si, gi) = (inked(&c.pixels), inked(&gp));
    let (worst, over) = compare(&c.pixels, &gp, 1);
    let (_, differ) = compare(&c.pixels, &gp, 0);
    println!(
        "path parity: inked software {si} px, gpu {gi} px; {differ} px differ at all, {over} by more than 1; \
         worst channel delta {worst} (bound 2, one per blend); masks rasterised {}",
        g.atlas_stats().path_masks
    );
    assert!(si > 4000 && gi > si / 2, "setup: both backends must ink the scene ({si} / {gi})");

    // Each paint alone, over the opaque page: one blend, one rounding.
    let none = Color(0, 0, 0, 0);
    let mut alone = Vec::new();
    for cmd in &l.cmds {
        let Cmd::Path { fill, stroke, .. } = *cmd else { continue };
        for (name, keep_fill) in [("fill", true), ("stroke", false)] {
            if (if keep_fill { fill } else { stroke }).3 == 0 {
                continue;
            }
            let mut one = DisplayList::new();
            one.paths = l.paths.clone();
            let mut c1 = *cmd;
            if let Cmd::Path { fill, stroke, .. } = &mut c1 {
                if keep_fill { *stroke = none } else { *fill = none }
            }
            one.cmds.push(c1);
            let mut cc = canvas();
            cc.clear(PAGE);
            cc.render_scene(Scene::whole(&one, W, H));
            g.clear(PAGE);
            g.render_scene(Scene::whole(&one, W, H));
            let gg = g.read_rgba();
            let (w1, o1) = compare(&cc.pixels, &gg, 1);
            alone.push((name, inked(&cc.pixels), w1, o1));
        }
    }
    println!("each paint alone (name, inked px, worst, px over 1; bound worst 1): {alone:?}");
    assert_eq!(alone.len(), 4, "setup: four paints in the scene");
    assert!(alone.iter().all(|a| a.1 > 200), "setup: every paint inks on its own: {alone:?}");
    assert!(alone.iter().all(|a| a.2 <= 1), "a paint's mask disagrees across backends: {alone:?}");
    assert!(worst <= 2, "the backends disagree on the scene: worst channel delta {worst} over {over} px (bound 2)");

    // The filled-and-stroked circle alone: two masks under two keys.
    let mut one = DisplayList::new();
    let both = l.cmds.iter().position(|c| matches!(c, Cmd::Path { fill, stroke, .. } if fill.3 != 0 && stroke.3 != 0)).expect("a filled and stroked path");
    one.paths = l.paths.clone();
    one.cmds.push(l.cmds[both]);
    let mut g = gpu().expect("the adapter above");
    g.clear(PAGE);
    g.render_scene(Scene::whole(&one, W, H));
    let n = g.atlas_stats().path_masks;
    println!("a filled and stroked path rasterises {n} masks (want 2)");
    assert_eq!(n, 2, "one mask per paint");
}

/// **The mask cache** — M82/T82.6. An idle second frame rasterises 0
/// masks; a changed path rasterises exactly 1; the same path moved by an
/// integer 1 px rasterises 0, because the key hashes the path at its
/// integer-floor origin. Each count is printed beside its bound, and the
/// moved frame's ink is asserted to have moved (setup).
///
/// Injection (T82.6's commit): the key hashes absolute position; the 1 px
/// case prints 1.
#[test]
fn path_masks_are_cached_and_survive_a_whole_pixel_scroll() {
    use fulgurite::display::PathPaint;
    let paint = PathPaint { fill: Color(220, 60, 40, 255), stroke: Color(0, 0, 0, 0), width: 0.0 };
    let at = |dx: f32, outer: f32| {
        let mut l = DisplayList::new();
        l.path(&star(60.25, 60.5, outer, 20.0), [1.0, 0.0, 0.0, 1.0, dx, 0.0], paint);
        l
    };
    let Some(mut g) = gpu() else { return };
    let frame = |g: &mut Gpu, l: &DisplayList| {
        let before = g.atlas_stats().path_masks;
        g.clear(PAGE);
        g.render_scene(Scene::whole(l, W, H));
        (g.atlas_stats().path_masks - before, g.read_rgba())
    };
    let (first, a) = frame(&mut g, &at(0.0, 44.0));
    let (idle, _) = frame(&mut g, &at(0.0, 44.0));
    let (changed, _) = frame(&mut g, &at(0.0, 40.0));
    let (moved, b) = frame(&mut g, &at(1.0, 40.0));
    let (_, c0) = frame(&mut g, &at(0.0, 40.0));
    // Setup: the moved frame is the unmoved one shifted one pixel right.
    let shifted = (0..H)
        .flat_map(|y| (1..W).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let (i, j) = (((y * W + x) * 4) as usize, ((y * W + x - 1) * 4) as usize);
            b[i..i + 3] != c0[j..j + 3]
        })
        .count();
    println!(
        "path masks: first frame {first}, idle frame {idle} (bound 0), changed path {changed} (want 1), \
         moved 1 px {moved} (bound 0); the moved frame differs from the shifted original at {shifted} px (want 0)"
    );
    assert!(first >= 1 && inked(&a) > 1000, "setup: the first frame must rasterise and ink ({first}, {})", inked(&a));
    assert_eq!(shifted, 0, "setup: the 1 px move did not move the ink by 1 px");
    assert_eq!(idle, 0, "an idle frame rasterised a mask");
    assert_eq!(changed, 1, "a changed path must rasterise exactly one mask");
    assert_eq!(moved, 0, "an integer scroll rasterised a mask: the key is not origin-relative");

    // **The key carries the tile's size** (M91/T91.68, R-wgpu-13). The
    // tile is `ceil(ink[2]) - floor(ink[0])` wide, and a command's ink
    // rect is its own field: the same elements under a rect whose far
    // edge crosses a pixel (a raw or decoded list, or a stroke width under
    // 1/256 px) hashed the same and sampled the 10-texel mask stretched
    // over an 11 px quad. A square (10.9, 10.9)-(20, 20), then the same
    // elements under a rect ending at 20.001.
    let square = || {
        use fulgurite::display::{PathEl, AFFINE_IDENTITY};
        let p = |x: f32, y: f32| Point { x, y };
        let els = [PathEl::Move(p(10.9, 10.9)), PathEl::Line(p(20.0, 10.9)), PathEl::Line(p(20.0, 20.0)), PathEl::Line(p(10.9, 20.0)), PathEl::Close];
        let mut l = DisplayList::new();
        l.path(&els, AFFINE_IDENTITY, PathPaint { fill: Color(0, 0, 0, 255), stroke: Color(0, 0, 0, 0), width: 0.0 });
        l
    };
    let mut grazing = square();
    let mut edges = None;
    for c in &mut grazing.cmds {
        if let Cmd::Path { rect, .. } = c {
            edges = Some(*rect);
            rect[2] = 20.001;
            rect[3] = 20.001;
        }
    }
    println!("setup: the square's ink rect {edges:?}, then its far edges at 20.001");
    assert!(matches!(edges, Some(r) if r[2] == 20.0 && r[3] == 20.0), "setup: the square's ink rect does not end at 20");
    let (_, _) = frame(&mut g, &square());
    let (grazed, gp) = frame(&mut g, &grazing);
    let mut c = canvas();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&grazing, W, H));
    let (over, worst) = region_over(&c.pixels, &gp, W, [8, 8, 24, 24], 8);
    let col = |px: &[u8]| px[((15 * W + 20) * 4) as usize];
    println!(
        "the same square under a rect ending at 20.001: masks rasterised {grazed} (want 1); \
         column 20 at row 15: canvas {}, gpu {}; {over} px over 8 in its box (bound 0), worst {worst}",
        col(&c.pixels),
        col(&gp)
    );
    assert_eq!(grazed, 1, "a tile of another size reused a cached mask");
    assert_eq!(over, 0, "the GPU stretched a mask over a tile of another size");
}

/// **A wide path is drawn in tiles** — M82/T82.6. A 2,000 × 100 px filled
/// path is cut into [`fulgurite_wgpu::PATH_TILE`] tiles, each its own
/// slot in the starting 1024² atlas, so the frame draws with **0 atlas
/// resets** and 0 growths; the tile count is printed, and pixels near
/// both ends are inked (setup).
///
/// Injection (T82.6's commit): `PATH_TILE` set to 4096, so the mask is
/// one 2,000 px slot; the frame resets and grows the atlas.
#[test]
fn a_wide_path_is_drawn_in_tiles_without_a_reset() {
    use fulgurite::display::{PathEl, PathPaint, AFFINE_IDENTITY};
    let (w, h) = (2048u32, 128u32);
    let p = |x: f32, y: f32| Point { x, y };
    let els = [PathEl::Move(p(20.0, 10.0)), PathEl::Line(p(2020.0, 10.0)), PathEl::Line(p(2020.0, 110.0)), PathEl::Line(p(20.0, 110.0)), PathEl::Close];
    let mut l = DisplayList::new();
    l.path(&els, AFFINE_IDENTITY, PathPaint { fill: Color(40, 120, 220, 255), stroke: Color(0, 0, 0, 0), width: 0.0 });
    let Some(mut g) = gpu_sized(w, h) else { return };
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, w, h));
    let px = g.read_rgba();
    let s = g.atlas_stats();
    let at = |x: u32, y: u32| {
        let i = ((y * w + x) * 4) as usize;
        Color(px[i], px[i + 1], px[i + 2], 255)
    };
    println!(
        "wide path: {} tile(s) rasterised, {} texels resident; atlas resets {} (bound 0), growths {} (bound 0), \
         edge {}²; (30, 60) {:?}, (2010, 60) {:?}",
        s.path_masks, s.path_texels, s.resets, s.growths, s.glyph_size, at(30, 60), at(2010, 60)
    );
    let blue = Color(40, 120, 220, 255);
    assert!(at(30, 60) == blue && at(2010, 60) == blue, "setup: the path must be drawn end to end");
    assert_eq!((s.resets, s.growths), (0, 0), "the wide path did not fit the atlas in tiles");
}

/// **What one `ui.screenshot` costs on the GPU** — M88/T88.2, K88c
/// (`docs/plan-platform-requests.md`).
///
/// `GpuBackend::frame_rgba` answers by reading the target back on each
/// call (the copy, the map and the blocking wait in `Gpu::read_rgba`),
/// so its price is paid per screenshot, never per frame. Median of 8 at
/// 1920×1080, printed beside K88c's 100 ms: above it, a GPU window would
/// refuse screenshot requests as unsupported and `ui.screenshot`
/// would keep its "does not render" answer. The figure lives in
/// `docs/results-gpu.md`, "Readback".
///
/// **Judged only by `just readback-cost`** (`FULGURITE_MEASURE=1`): a time
/// on a machine in use is not a pre-commit gate
/// (docs/results-load-independence.md). Under `just gpu` it checks its
/// setup, which is the load-independent half, and prints the time.
///
/// Setup landed: the readback is the whole frame (its length) and holds
/// the frame's red rect, so the timing is of a read that read something.
/// Injection (T88.2's commit): read back a 1×1 target; the length check
/// fires.
#[test]
fn readback_cost() {
    const RW: u32 = 1920;
    const RH: u32 = 1080;
    let Some(mut g) = gpu_sized(RW, RH) else { return };
    g.clear(PAGE);
    g.render_scene(Scene::whole(&frame(), RW, RH));
    let mut ms = Vec::new();
    let mut px = Vec::new();
    for _ in 0..8 {
        let t = std::time::Instant::now();
        px = g.read_rgba();
        ms.push(t.elapsed().as_secs_f64() * 1e3);
    }
    assert_eq!(px.len(), (RW * RH * 4) as usize, "setup: the readback is not the whole target");
    let i = ((25 * RW + 40) * 4) as usize;
    assert_eq!(&px[i..i + 4], &[200, 60, 60, 255], "setup: the readback does not hold the frame");
    ms.sort_by(f64::total_cmp);
    let median = (ms[3] + ms[4]) / 2.0;
    println!(
        "readback_cost: {RW}x{RH} median {median:.2} ms of 8 (min {:.2}, max {:.2}); K88c bound 100 ms; adapter {}",
        ms[0],
        ms[7],
        g.adapter()
    );
    if std::env::var("FULGURITE_MEASURE").as_deref() == Ok("1") {
        assert!(median <= 100.0, "K88c fired: a {RW}x{RH} readback costs {median:.2} ms (bound 100)");
    } else {
        println!("readback_cost: K88c not judged (a measurement: `just readback-cost`)");
    }
}

/// **An inverted rect panics neither backend and draws nothing on
/// either** — M91/T91.6, R-shell-raster-4.
///
/// A `Shadow`'s corner radius was clamped with `f32::clamp` to `0..=`
/// half the shorter side, on both backends; an inverted rect (x0 > x1,
/// which a raw `cmds` list or `wire::decode` can carry and `DisplayList`'s
/// builders never emit) makes that bound negative, and `clamp` panicked.
/// The review said the GPU drew nothing; it panicked too. Each command is
/// pushed raw, rendered under `catch_unwind` on each backend, and its ink
/// over the page printed beside the bound. The software half is
/// `fulgurite-shell/tests/clip_test.rs`'s `an_inverted_rect_draws_nothing`.
#[test]
fn an_inverted_rect_panics_neither_backend() {
    const SPREAD: f32 = 60.0;
    let flip = |r: [f32; 4]| [r[2], r[3], r[0], r[1]];
    let r = flip([40.0, 30.0, 140.0, 90.0]);
    let ink = Color(200, 30, 30, 255);
    let cmds = [
        ("Rect", Cmd::Rect { rect: r, color: ink }),
        ("RoundedRect", Cmd::RoundedRect { rect: r, color: ink, radius: 12.0 }),
        ("StrokedRect", Cmd::StrokedRect { rect: r, color: ink, radius: 6.0, width: 8.0 }),
        // A spread over half the inverted width, so the GPU's reach
        // (`rect` grown by `spread`) is a real rect and the quad is built:
        // at 20 the reach is inverted too, is clipped away first, and the
        // clamp is never reached (asserted below).
        ("Shadow", Cmd::Shadow { rect: r, color: Color(0, 0, 0, 80), radius: 8.0, spread: SPREAD, offset: Point::default() }),
        (
            "Gradient",
            Cmd::Gradient {
                rect: r,
                stops: Stops::two(ink, Color(30, 30, 200, 255)),
                kind: GradKind::Linear,
                geom: [0.0; 3],
                corner: 12.0,
            },
        ),
        ("Image", Cmd::Image { rect: r, id: ImageId(1), tint: Color(255, 255, 255, 255), frame: 0 }),
    ];
    let reach = [r[0] - SPREAD, r[1] - SPREAD, r[2] + SPREAD, r[3] + SPREAD];
    println!("setup: the inverted shadow's reach {reach:?} (want x0 < x1 and y0 < y1)");
    assert!(reach[0] < reach[2] && reach[1] < reach[3], "setup: the reach is inverted, so no quad reaches the clamp");
    let Some(mut g) = gpu() else { return };
    let wrong = inked_on_either(&mut g, "inverted", cmds);
    assert!(wrong.is_empty(), "an inverted rect drew or panicked: {wrong:?}");
}

/// Each raw command alone on both backends, under `catch_unwind`: what
/// either inked over the page or why it panicked, printed per command
/// beside its bound of 0 -- `an_inverted_rect_panics_neither_backend`'s
/// loop, shared with the non-finite arm since M91/T91.68.
fn inked_on_either(g: &mut Gpu, what: &str, cmds: impl IntoIterator<Item = (&'static str, Cmd)>) -> Vec<String> {
    let page = |px: &[u8]| px.chunks_exact(4).filter(|p| p[..3] != [PAGE.0, PAGE.1, PAGE.2]).count();
    let msg = |e: Box<dyn std::any::Any + Send>| {
        e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
    };
    let mut wrong = Vec::new();
    for (name, cmd) in cmds {
        let mut l = DisplayList::new();
        l.cmds.push(cmd);
        let cpu = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut c = canvas();
            c.clear(PAGE);
            c.render_scene(Scene::whole(&l, W, H));
            page(&c.pixels)
        }));
        let gp = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            g.clear(PAGE);
            g.render_scene(Scene::whole(&l, W, H));
            page(&g.read_rgba())
        }));
        let show = |r: &Result<usize, Box<dyn std::any::Any + Send>>| match r {
            Ok(n) => format!("{n} px inked"),
            Err(_) => "PANICKED".to_string(),
        };
        println!("{name:>12}: {what} -- cpu {}, gpu {} (bound 0 each)", show(&cpu), show(&gp));
        for (side, r) in [("cpu", cpu), ("gpu", gp)] {
            match r {
                Ok(0) => {}
                Ok(n) => wrong.push(format!("{name}/{side}: inked {n} px")),
                Err(e) => wrong.push(format!("{name}/{side}: panicked: {}", msg(e))),
            }
        }
        if wrong.iter().any(|w| w.contains("gpu: panicked")) {
            // A panic mid-frame may leave the device half-way; start over.
            *g = gpu().expect("the adapter was there a moment ago");
        }
    }
    wrong
}

/// **A stroke whose width or radius is not a number draws nothing on
/// either backend** (M91/T91.68, R-wgpu-10). The software canvas's
/// `stroke_rounded_within` returns on any non-finite input; the GPU's
/// `collect` clamped `width.min(half_w)`, and `f32::min` returns the
/// operand that is a number, so a NaN width became half the box and the
/// border filled it. `DisplayList::stroked_rect` refuses only
/// `width <= 0`, which NaN passes, so the builder reaches it too.
///
/// **And a line whose width is not positive** (R-wgpu-14):
/// `DisplayList::line` refuses it, but a raw or `wire::decode`d list does
/// not, and the GPU drew a hairline (`(width / 2).max(0.5)` before its
/// cull) where the canvas drew nothing for a horizontal line -- and a
/// hairline for a diagonal one, whose zero-width box still has area. Both
/// now follow the builder's rule.
///
/// The setup asserts each finite twin inks on both, so the zeros below
/// are the guard and not an empty frame.
#[test]
fn a_non_finite_or_empty_stroke_draws_nothing_on_either_backend() {
    let r = [40.0, 30.0, 140.0, 90.0];
    let ink = Color(20, 20, 20, 255);
    let line = |a: (f32, f32), b: (f32, f32), width: f32| Cmd::Line {
        a: Point { x: a.0, y: a.1 },
        b: Point { x: b.0, y: b.1 },
        width,
        color: ink,
    };
    let Some(mut g) = gpu() else { return };
    let twin = inked_on_either(
        &mut g,
        "finite twin",
        [
            ("StrokedRect", Cmd::StrokedRect { rect: r, color: ink, radius: 6.0, width: 4.0 }),
            ("Line", line((20.0, 100.0), (210.0, 100.0), 1.0)),
        ],
    );
    assert_eq!(twin.len(), 4, "setup: a finite stroke did not ink on both backends: {twin:?}");
    let mut l = DisplayList::new();
    l.stroked_rect(r, ink, 4.0, f32::NAN);
    println!("setup: the builder records a NaN-width stroke: {} command(s)", l.cmds.len());
    assert_eq!(l.cmds.len(), 1, "setup: the builder refused NaN, so only a raw list reaches it");
    let wrong = inked_on_either(
        &mut g,
        "non-finite or empty",
        [
            ("width NaN", Cmd::StrokedRect { rect: r, color: ink, radius: 6.0, width: f32::NAN }),
            ("radius NaN", Cmd::StrokedRect { rect: r, color: ink, radius: f32::NAN, width: 4.0 }),
            ("width inf", Cmd::StrokedRect { rect: r, color: ink, radius: 6.0, width: f32::INFINITY }),
            ("line NaN", line((20.0, 100.0), (210.0, 100.0), f32::NAN)),
            ("line 0", line((20.0, 100.0), (210.0, 100.0), 0.0)),
            ("line 0, diag", line((20.0, 100.0), (210.0, 160.0), 0.0)),
            ("line -2", line((20.0, 100.0), (210.0, 160.0), -2.0)),
        ],
    );
    assert!(wrong.is_empty(), "a non-finite or empty stroke drew or panicked: {wrong:?}");
}

/// **A text run is cut at its rect, on both backends** — M91, R-close-2
/// (D11). A wrapping run given a rect one line tall drew its later lines
/// below it, where `Recording` damages nothing; both backends now hold the
/// run's glyphs to its rect. The same list through each, with the same
/// face, so a backend that forgot the clip is the one that inks below.
#[test]
fn a_text_run_is_cut_at_its_rect_on_both_backends() {
    let Some(mut g) = gpu() else { return };
    let rect = [20.0, 20.0, 140.0, 40.0];
    let mut list = DisplayList::new();
    list.text_weighted(
        rect,
        "a run long enough to wrap over several lines in a rect one line tall",
        16.0,
        400.0,
        Color(20, 20, 20, 255),
    );
    let outside = |px: &[u8], w: u32| {
        let (mut out, mut ins) = (0usize, 0usize);
        for (i, p) in px.chunks_exact(4).enumerate() {
            if p[0] == PAGE.0 && p[1] == PAGE.1 && p[2] == PAGE.2 {
                continue;
            }
            let (x, y) = ((i as u32 % w) as f32 + 0.5, (i as u32 / w) as f32 + 0.5);
            if x >= rect[0] && x < rect[2] && y >= rect[1] && y < rect[3] {
                ins += 1;
            } else {
                out += 1;
            }
        }
        (out, ins)
    };
    g.clear(PAGE);
    g.render_scene(Scene::whole(&list, W, H));
    let (g_out, g_in) = outside(&g.read_rgba(), W);
    let mut c = canvas();
    c.clear(PAGE);
    <Canvas as fulgurite::Renderer>::render_scene(&mut c, fulgurite::Scene::whole(&list, W, H));
    let (c_out, c_in) = outside(&c.pixels, W);
    println!(
        "a wrapping run in a 20 px rect: GPU {g_in} px inside, {g_out} outside; software {c_in} inside, {c_out} outside (bound 0)"
    );
    assert!(g_in > 0 && c_in > 0, "setup: a backend drew nothing inside the rect");
    assert_eq!((g_out, c_out), (0, 0), "a text run inked outside its rect (GPU, software)");
}

/// **A new font stack takes its own cap shift** — M91/T91.29,
/// R-shell-text-5. `Gpu::set_font` reset the glyph atlas and kept its
/// `ShapeScratch`, whose cap-shift table is keyed by (face id, size): the
/// new stack's regular face is id 0 too, so every run kept the old face's
/// vertical shift. The reference is a fresh `Gpu` given the second stack
/// from the start; the first draws with the pinned DejaVu, then switches
/// to Noto Sans (a face whose capitals sit elsewhere, asserted by the
/// fresh frames differing). Differing pixels printed beside the bound 0.
#[test]
fn a_new_font_takes_its_own_cap_shift() {
    use fulgurite_shell::text::FontStack;
    const NOTO: &str = "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf";
    let Some(noto) = FontStack::from_files(NOTO, None) else {
        assert!(std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() != Ok("1"), "FULGURITE_REQUIRE_FONTS=1 but no {NOTO}");
        eprintln!("fonts: cap shift skipped -- no {NOTO}");
        return;
    };
    let pinned: &'static [u8] = include_bytes!("../../fulgurite-shell/tests/fonts/DejaVuSans.ttf");
    let dejavu = FontStack::from_static(pinned, None).expect("the pinned face parses");
    let mut l = DisplayList::new();
    l.text([10.0, 20.0, 230.0, 70.0], "HEH", 32.0, Color(0, 0, 0, 255));
    let draw = |g: &mut Gpu| {
        g.clear(PAGE);
        g.render_scene(Scene::whole(&l, W, H));
        g.read_rgba()
    };
    let Some(mut fresh) = gpu() else { return };
    fresh.set_font(Some(&dejavu));
    let first = draw(&mut fresh);
    let Some(mut reference) = gpu() else { return };
    reference.set_font(Some(&noto));
    let want = draw(&mut reference);
    let differ = |a: &[u8], b: &[u8]| a.chunks(4).zip(b.chunks(4)).filter(|(p, q)| p != q).count();
    assert!(differ(&first, &want) > 0, "setup: DejaVu and Noto drew the same pixels");
    fresh.set_font(Some(&noto));
    let got = draw(&mut fresh);
    let d = differ(&got, &want);
    println!("after set_font(Noto): {d} pixels differ from a Gpu that had Noto from the start (bound 0)");
    assert_eq!(d, 0, "set_font kept the old face's cap shift");
}

/// **The GPU renderer can be put back on the block stand-in** —
/// M92/T92.16, R-g-close-17. `Gpu::set_font` took a stack, so a renderer
/// that had been given a face kept it for good: after a swap to a build
/// with no face, the window's session measured blocks and this drew
/// glyphs. `None` is a value now. The reference is a `Gpu` that never had
/// a face; the first draws with the pinned face (asserted to differ), is
/// told there is none, and must draw the reference's frame. And told the
/// face again, its own first frame: the atlas is refilled.
#[test]
fn the_gpu_draws_blocks_again_when_told_there_is_no_face() {
    use fulgurite_shell::text::FontStack;
    let pinned: &'static [u8] = include_bytes!("../../fulgurite-shell/tests/fonts/DejaVuSans.ttf");
    let dejavu = FontStack::from_static(pinned, None).expect("the pinned face parses");
    let mut l = DisplayList::new();
    l.text([10.0, 20.0, 230.0, 70.0], "blocks or glyphs", 20.0, Color(0, 0, 0, 255));
    let draw = |g: &mut Gpu| {
        g.clear(PAGE);
        g.render_scene(Scene::whole(&l, W, H));
        g.read_rgba()
    };
    let differ = |a: &[u8], b: &[u8]| a.chunks(4).zip(b.chunks(4)).filter(|(p, q)| p != q).count();
    // `gpu()` gives its renderer the system face; the reference is one
    // that was never given any.
    if gpu().is_none() {
        return;
    }
    let mut reference = Gpu::headless(W, H).expect("the adapter `gpu()` just found");
    let blocks = draw(&mut reference);
    let mut g = Gpu::headless(W, H).expect("the adapter `gpu()` just found");
    g.set_font(Some(&dejavu));
    let glyphs = draw(&mut g);
    assert!(differ(&glyphs, &blocks) > 100, "setup: the face and the block stand-in drew the same pixels");
    g.set_font(None);
    let after = draw(&mut g);
    let d = differ(&after, &blocks);
    g.set_font(Some(&dejavu));
    let back = differ(&draw(&mut g), &glyphs);
    println!(
        "after set_font(None): {d} pixels differ from a Gpu that never had a face (bound 0); the face's frame differs from \
         blocks by {}; told the face again, {back} pixels differ from its first frame (bound 0)",
        differ(&glyphs, &blocks)
    );
    assert_eq!(d, 0, "told there is no face, the GPU renderer went on drawing glyphs");
    assert_eq!(back, 0, "told the face again, the GPU renderer did not draw its first frame");
}

/// **The fontless stand-in is the same on both backends** — M96/T96.17
/// (R-j-gpu-4). The GPU's `blocks()` says it was transcribed from the
/// canvas so a fontless comparison is still a comparison, and no test
/// compared the two without a face: [`gpu()`] and [`canvas()`] always load
/// the system face, and the test above compares the GPU with itself. The
/// stand-in's blocks have half-pixel edges (`x + 0.5`, `x + advance - 0.5`);
/// the canvas fills them whole, and the GPU pushed them as an SDF rect,
/// which half-inks those columns (the review's probe: 384 px over 8 levels
/// at size 16).
///
/// The family is every size whose advance lands the edges on a different
/// fraction (whole, half and quarter pixels), at a whole and a fractional
/// origin, against a canvas and a renderer that were never given a face.
#[test]
fn the_fontless_stand_in_is_the_same_on_both_backends() {
    if gpu().is_none() {
        return;
    }
    let mut g = Gpu::headless(W, H).expect("the adapter `gpu()` just found");
    let mut worst_over = 0;
    for x0 in [10.0f32, 10.25] {
        for size in [14.0f32, 15.0, 16.0, 13.5] {
            let mut l = DisplayList::new();
            l.text([x0, 10.0, 230.0, 40.0], "Fontless stand-in", size, Color(0, 0, 0, 255));
            let mut c = Canvas::new(W, H);
            c.clear(PAGE);
            c.render_scene(Scene::whole(&l, W, H));
            g.clear(PAGE);
            g.render_scene(Scene::whole(&l, W, H));
            let gp = g.read_rgba();
            let ink = |px: &[u8]| px.chunks(4).filter(|p| p[0] < 128).count();
            let (worst, over) = compare(&c.pixels, &gp, 8);
            println!(
                "origin x {x0}, size {size}: canvas inks {} px, gpu {} px; {over} px over 8 levels (bound 0), worst {worst}",
                ink(&c.pixels),
                ink(&gp)
            );
            assert!(ink(&c.pixels) > 500, "setup: the canvas drew no blocks at size {size}");
            worst_over = worst_over.max(over);
            assert_eq!(over, 0, "origin x {x0}, size {size}: the GPU's stand-in differs from the canvas's on {over} px");
        }
    }
    println!("worst case: {worst_over} px over 8 levels (bound 0)");
}

/// **A translucent shape blends each pixel once, on both backends** —
/// M91/T91.31 (R-shell-raster-1, R-shell-raster-5).
///
/// The software rasteriser split a corner row into a left and a right
/// range that overlapped when they met — an odd circle's centre column,
/// a box narrower than its border's two widths — and blended that column
/// twice; the GPU's one SDF per pixel cannot. `gpu_parity.sh`'s
/// window-wide 1% bound and [`frame`]'s regions are far wider than one
/// column, so each shape here is held to its **own** box, the narrowest
/// region that contains the disagreement, with the count printed beside
/// a bound of zero over 8 levels (both edges are on whole pixels, so
/// there is no ramp to forgive).
#[test]
fn translucent_shapes_blend_once_on_both_backends() {
    const HALF: Color = Color(0, 0, 0, 128);
    let cases: [(&str, [f32; 4], Option<f32>); 3] = [
        // (name, box, Some(border) or None for a circle)
        ("21 px circle", [20.0, 20.0, 41.0, 41.0], None),
        ("3 px box, 1.5 px border", [60.0, 20.0, 63.0, 60.0], Some(1.5)),
        ("2 px box, 1 px border", [80.0, 20.0, 82.0, 60.0], Some(1.0)),
    ];
    let mut l = DisplayList::new();
    for (_, b, border) in cases {
        match border {
            None => l.rounded_rect(b, HALF, (b[2] - b[0]) / 2.0),
            Some(bw) => l.stroked_rect(b, HALF, 0.0, bw),
        }
    }
    let Some(mut g) = gpu() else { return };
    let mut c = canvas();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&l, W, H));
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, W, H));
    let gp = g.read_rgba();
    let mut worst = 0;
    for (name, b, border) in cases {
        // A circle's disagreement is its centre column, so the region is
        // that column (its rim ramps differently on the two backends by
        // design); a narrow stroke's is the whole box.
        let r = match border {
            None => {
                let cx = ((b[0] + b[2]) / 2.0) as u32;
                [cx, b[1] as u32 + 3, cx + 1, b[3] as u32 - 3]
            }
            Some(_) => [b[0] as u32, b[1] as u32, b[2] as u32, b[3] as u32],
        };
        let i = ((r[1] + 4) * W + r[0]) as usize * 4;
        let (over, d) = region_over(&c.pixels, &gp, W, r, 8);
        println!("{name}: region {r:?}, {over} px over 8 (bound 0), worst {d}; software {} gpu {} at its first column", c.pixels[i], gp[i]);
        assert!(c.pixels[i] < 250 && gp[i] < 250, "setup: {name} inked nothing at {r:?}");
        worst = worst.max(over);
    }
    assert_eq!(worst, 0, "a translucent shape differs between the backends inside its own box");

    // **A border that fills its box is the filled box, on the GPU too**
    // (M91/T91.84, R-close-6). The two backends agreed above, and agreed
    // on the wrong thing: a 3 px box's clamped inner rect has zero width
    // and both read half coverage on its centre line, so the middle
    // column was 192 where the filled box is 127. Each narrow stroke
    // against its own filled box, on the GPU.
    let mut fills = DisplayList::new();
    for (_, b, border) in cases {
        if border.is_some() {
            fills.rect(b, HALF);
        }
    }
    g.clear(PAGE);
    g.render_scene(Scene::whole(&fills, W, H));
    let filled = g.read_rgba();
    let mut bad = Vec::new();
    for (name, b, border) in cases {
        if border.is_none() {
            continue;
        }
        let r = [b[0] as u32, b[1] as u32, b[2] as u32, b[3] as u32];
        let (over, d) = region_over(&gp, &filled, W, r, 0);
        let y = (r[1] + 10) * W;
        let row: Vec<u8> = (r[0]..r[2]).map(|x| gp[((y + x) * 4) as usize]).collect();
        let want: Vec<u8> = (r[0]..r[2]).map(|x| filled[((y + x) * 4) as usize]).collect();
        println!("{name} on the GPU: stroke row {row:?}, filled box {want:?}; {over} px differ (bound 0), worst {d}");
        if over > 0 {
            bad.push((name, over, d));
        }
    }
    assert!(bad.is_empty(), "a border that fills its box is not the filled box on the GPU: {bad:?}");
}

/// **Every snapped path agrees across the backends at a fractional
/// scale** — M91/T91.34's first lead question: does the GPU snap
/// hairlines and shared edges as the software now does (T91.30)?
///
/// `Scaled` snaps before either backend sees the list, so the question
/// is whether each backend draws a whole-pixel edge the same way for
/// every snapped command, not only for `rect`
/// (`hairlines_through_scaled_agree_at_fractional_scales`). Rounded and
/// stroked hairlines, a rect and a rounded rect sharing a `.5` edge, and
/// a square gradient inside a 1 px border, at 1.0, 1.25 and 1.5.
#[test]
fn every_snapped_path_agrees_across_backends_at_fractional_scales() {
    let Some(mut g) = gpu() else { return };
    let mut worst_over = 0usize;
    for scale in [1.0f32, 1.25, 1.5] {
        let mut l = DisplayList::new();
        {
            let mut s = fulgurite::Scaled::new(&mut l, scale);
            let p: &mut dyn fulgurite::Painter = &mut s;
            for (k, y) in [10.5f32, 13.5, 17.25, 22.75, 28.5, 35.5].into_iter().enumerate() {
                let x = 3.0 + k as f32 * 0.5;
                p.rounded_rect([x, y, 60.0 + x, y + 1.0], Color(40, 40, 40, 255), 0.0);
                p.stroked_rect([70.0 + x, y - 0.5, 130.0 + x, y + 3.0], Color(40, 40, 40, 255), 0.0, 1.0);
            }
            // A rect and a rounded rect sharing a half-pixel edge.
            p.rect([3.0, 60.0, 90.0, 70.5], Color(200, 60, 60, 160));
            p.rounded_rect([3.0, 70.5, 90.0, 80.0], Color(40, 90, 200, 160), 0.0);
            // A gradient inside a 1 px border on half-pixel edges.
            p.gradient([100.5, 60.5, 150.5, 90.5], Stops::two(Color(250, 30, 30, 255), Color(30, 30, 250, 255)), GradShape::Linear { angle: 0.0 }, 0.0);
            p.stroked_rect([100.5, 60.5, 150.5, 90.5], Color(0, 0, 0, 255), 0.0, 1.0);
        }
        let mut c = canvas();
        c.clear(PAGE);
        c.render_scene(Scene::whole(&l, W, H));
        g.clear(PAGE);
        g.render_scene(Scene::whole(&l, W, H));
        let (worst, over) = compare(&c.pixels, &g.read_rgba(), 8);
        println!("every snapped path at {scale}: {over} px over 8 (bound {HAIRLINE_BOUND}), worst {worst}; {} commands", l.cmds.len());
        worst_over = worst_over.max(over);
    }
    assert!(worst_over <= HAIRLINE_BOUND, "snapped paths differ on {worst_over} px between the backends (bound {HAIRLINE_BOUND})");
}

/// **Overlapping damage regions over a glass panel, on the GPU**
/// (M91/T91.62, R-wgpu-3) — `fulgurite-shell/tests/damage_oracle.rs`'s
/// `overlapping_damage_over_a_glass_panel_redraws_like_a_full_frame`,
/// on this backend. The regions come from `Damage::union`, the mechanism
/// at fault: `Regions::push` grew a region over one it had already
/// passed, so the region path's "disjoint by construction" was false, and
/// the later region re-blurred the panel from the earlier region's
/// finished pixels. `a_partial_redraw_is_bit_identical_to_a_full_one`
/// draws one region, which cannot overlap anything.
#[test]
fn overlapping_damage_over_a_glass_panel_redraws_like_a_full_frame() {
    use fulgurite::display::{Material, Painter};
    use fulgurite::retain::Damage;
    const OW: u32 = 200;
    const OH: u32 = 400;
    let panel = [60.0, 40.0, 140.0, 120.0];
    let Some(mut g) = gpu_sized(OW, OH) else { return };
    let mut l = DisplayList::new();
    {
        let p: &mut dyn Painter = &mut l;
        for k in 0..10 {
            let x = k as f32 * 20.0;
            p.rect([x, 0.0, x + 10.0, OH as f32], Color(40 + 20 * k as u8, 60, 120, 255));
        }
        p.glass(panel, 12.0, Material::FROSTED);
    }
    let d = Damage::rect([20.0, 0.0, 180.0, 160.0])
        .union(Damage::rect([0.0, 100.0, 15.0, 320.0]))
        .union(Damage::rect([10.0, 170.0, 200.0, 200.0]));
    let regions: Vec<[f32; 4]> = d.regions([0.0, 0.0, OW as f32, OH as f32]).collect();
    let src = fulgurite::display::glass_source(panel, &Material::FROSTED);
    println!("regions {regions:?}; the panel {panel:?} reads {src:?}");
    // Setup: the damage holds the panel's whole source.
    let inside = |x: f32, y: f32| regions.iter().any(|r| x >= r[0] && x < r[2] && y >= r[1] && y < r[3]);
    let held = (src[1].max(0.0) as u32..src[3].min(OH as f32) as u32)
        .all(|y| (src[0].max(0.0) as u32..src[2].min(OW as f32) as u32).all(|x| inside(x as f32 + 0.5, y as f32 + 0.5)));
    assert!(held, "setup: the damage {regions:?} does not hold the panel's source {src:?}");
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, OW, OH));
    let full = g.read_rgba();
    assert!(full.len() == (OW * OH * 4) as usize, "setup: the readback is {} bytes", full.len());
    g.draw_regions(&l, &regions, Some(PAGE));
    let partial = g.read_rgba();
    let (worst, over) = compare(&full, &partial, 0);
    println!("gpu partial vs full over {} region(s): {over} px differ (bound 0), worst {worst}", regions.len());
    assert_eq!(over, 0, "a partial redraw over these regions differs from a full one by {over} px, worst {worst}");
}

/// **A moved hairline damages its old feather row on the GPU too** (M94d,
/// R-h-close-52). A line under a pixel wide is drawn at half-width 0.5
/// and feathers half a pixel past that; `Recording::line` damaged it at
/// `width / 2`, the box every backend's partial redraw is cut to, so the
/// old feather row stayed on the target. The GPU's own cull already used
/// the drawn half-width; the damage is the core's, shared. The second leg
/// is the review's cull case (`line1.rs`), held here as on the canvas.
#[test]
fn a_moved_hairline_leaves_no_feather_on_the_gpu() {
    use fulgurite::display::Painter;
    use fulgurite::retain::{Incremental, Recording, Retention};
    const LW: u32 = 64;
    const LH: u32 = 48;
    let Some(mut g) = gpu_sized(LW, LH) else { return };
    let mut ret = Incremental::default();
    let mut last = DisplayList::new();
    for (age, y) in [(0u8, 10.3f32), (1, 30.3)] {
        let mut l = DisplayList::new();
        {
            let mut p = Recording::new(&mut l, &mut ret);
            p.line(Point { x: 5.0, y }, Point { x: 40.0, y }, 0.2, Color(20, 20, 20, 255));
        }
        let _ = ret.finish();
        let d = ret.take_damage_for_age(age);
        let regions: Vec<[f32; 4]> = d.regions([0.0, 0.0, LW as f32, LH as f32]).collect();
        if age == 0 {
            g.clear(PAGE);
            g.render_scene(Scene::whole(&l, LW, LH));
        } else {
            println!("moved hairline: damage {regions:?}");
            g.draw_regions(&l, &regions, Some(PAGE));
        }
        last = l;
    }
    let partial = g.read_rgba();
    g.clear(PAGE);
    g.render_scene(Scene::whole(&last, LW, LH));
    let full = g.read_rgba();
    let (worst, over) = compare(&full, &partial, 0);
    println!("gpu moved hairline: {over} px differ from a full render (bound 0), worst {worst}");
    assert_eq!(over, 0, "a moved hairline left {over} px of feather on the GPU, worst {worst}");

    let mut l = DisplayList::new();
    l.cmds.push(Cmd::Line { a: Point { x: 51.55, y: 42.5 }, b: Point { x: 33.25, y: 3.25 }, width: 0.29264, color: Color(133, 74, 50, 200) });
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, LW, LH));
    let full = g.read_rgba();
    g.draw_regions(&l, &[[52.25, 18.5, 83.5, 43.8]], Some(PAGE));
    let partial = g.read_rgba();
    let (worst, over) = compare(&full, &partial, 0);
    println!("gpu hairline cull: {over} px differ from a full render (bound 0), worst {worst}");
    assert_eq!(over, 0, "a partial redraw dropped a hairline's feather on the GPU: {over} px, worst {worst}");
}

/// **A run that ends in the pixel a region starts in is redrawn on the
/// GPU** (M94d, R-h-close-50). The software canvas shaped its runs for
/// the region as given and drew it snapped, so a run ending at x = 5.3
/// lost its last column under a region starting at 5.6. The GPU builds
/// each region at `snap_out(region)`, its text included, so it held; this
/// is that, printed. The control starts the region on the whole pixel.
#[test]
fn a_run_ending_in_a_regions_first_pixel_is_redrawn_on_the_gpu() {
    const TW: u32 = 80;
    const TH: u32 = 40;
    let Some(mut g) = gpu_sized(TW, TH) else { return };
    for (rect, d, what) in [
        ([2.0, 4.0, 5.3, 34.0], [5.6, 0.0, 60.0, 40.0], "x: run ends at 5.3, region starts at 5.6"),
        ([2.0, 4.0, 40.0, 20.3], [0.0, 20.6, 60.0, 40.0], "y: run ends at 20.3, region starts at 20.6"),
        ([2.0, 4.0, 5.3, 34.0], [5.0, 0.0, 60.0, 40.0], "x control: region starts at 5.0"),
    ] {
        let mut l = DisplayList::new();
        l.text(rect, "I", 20.0, Color(0, 0, 0, 255));
        g.clear(PAGE);
        g.render_scene(Scene::whole(&l, TW, TH));
        let full = g.read_rgba();
        let inked = full.chunks_exact(4).filter(|p| p[..3] != [PAGE.0, PAGE.1, PAGE.2]).count();
        g.draw_regions(&l, &[d], Some(PAGE));
        let partial = g.read_rgba();
        let (worst, over) = compare(&full, &partial, 0);
        println!("gpu {what}: {inked} px inked; {over} px differ from a full render (bound 0), worst {worst}");
        assert!(inked > 0, "setup: {what}: the run inked nothing");
        assert_eq!(over, 0, "gpu {what}: a partial redraw erased {over} px of the run, worst {worst}");
    }
}

/// **A shadow's inner step is decided alike on the GPU** (M94d,
/// R-h-close-51). The shadow is nothing past one unit inside its shape and
/// nearly full short of it, so a pixel centre on that line flips a whole
/// row. Each backend decided it on a rooted distance, and the review's
/// seed 28,006 (a half-pixel edge whose radius puts pixel centres exactly
/// one unit in) put the device's and the desktop's roots on opposite sides
/// of it. The device takes the root IEEE rounds now, as the desktop's
/// `f32::sqrt` and the shader's are; the RTX 4070 agreed with the canvas
/// on this seed before and after (worst 1). Printed against the shadow
/// region's tolerance, 8 levels; with the shader's inner discard
/// deleted it reads 1,224 px, worst 124.
#[test]
fn a_shadow_at_its_inner_step_agrees_across_backends() {
    const SW: u32 = 64;
    const SH: u32 = 48;
    let Some(mut g) = gpu_sized(SW, SH) else { return };
    let mut l = DisplayList::new();
    l.cmds.push(Cmd::Shadow { rect: [5.8, 24.5, 69.1, 60.75], color: Color(104, 8, 98, 128), radius: 13.374, spread: 10.01288, offset: Point::default() });
    let white = Color(255, 255, 255, 255);
    let mut c = Canvas::new(SW, SH);
    c.clear(white);
    c.render_scene(Scene::whole(&l, SW, SH));
    g.clear(white);
    g.render_scene(Scene::whole(&l, SW, SH));
    let gp = g.read_rgba();
    let (over, worst) = region_over(&c.pixels, &gp, SW, [0, 0, SW, SH], 8);
    let row25 = (0..SW).filter(|&x| c.pixels[((25 * SW + x) * 4) as usize] != 255).count();
    println!("shadow at its inner step: canvas inks {row25} px of row 25; {over} px differ by more than 8 (bound 0), worst {worst}");
    assert!(row25 > 0, "setup: the canvas drew no shadow on row 25, the step's row");
    assert_eq!(over, 0, "the GPU and the canvas disagree at the shadow's step: {over} px, worst {worst}");
}

/// **A target past the device's texture limit is refused or clamped,
/// never a panic** (M91/T91.67, R-wgpu-8). `make_target` made the target
/// at whatever size it was asked, from `Gpu::on` and from `Gpu::resize`,
/// and wgpu panicked in `create_texture` past `max_texture_dimension_2d`
/// (32,768 on the RTX 4070, 16,384 on llvmpipe). A window spanning
/// several monitors on an adapter limited to 8,192 or 16,384 is the
/// realistic case; the software canvas has no limit.
///
/// The limit is the adapter's own (`Gpu::max_texture_side`, read from the
/// device's limits), never a constant. Both directions: one texel past it
/// a new renderer is `None` and a resize clamps to it; at it, a renderer
/// is made and draws.
#[test]
fn a_target_past_the_texture_limit_is_refused_or_clamped() {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let Some(mut g) = gpu() else { return };
    let lim = g.max_texture_side();
    let over = catch_unwind(|| Gpu::headless(lim + 1, 4).map(|g| g.size()));
    println!("headless({}, 4) past the limit {lim}: {:?} (want Ok(None))", lim + 1, over.as_ref().map_err(|_| "panicked"));
    assert!(matches!(over, Ok(None)), "a headless target past the device's limit panicked or was made");

    let at = catch_unwind(|| Gpu::headless(lim, 4).map(|g| g.size()));
    println!("headless({lim}, 4) at the limit: {:?} (want Ok(Some(({lim}, 4))))", at.as_ref().map_err(|_| "panicked"));
    assert!(matches!(at, Ok(Some((w, 4))) if w == lim), "a target at the device's limit was refused");

    let resized = catch_unwind(AssertUnwindSafe(|| {
        g.resize(lim + 1, 6);
        let mut l = DisplayList::new();
        l.rect([0.0, 0.0, 8.0, 6.0], Color(200, 60, 60, 255));
        g.draw(&l, None, Some((PAGE, [0.0, 0.0, (lim + 1) as f32, 6.0])));
        (g.size(), g.read_rgba().get(..4).map(|p| p.to_vec()))
    }));
    println!(
        "resize({}, 6) past the limit: {:?} (want size ({lim}, 6) and the rect's [200, 60, 60, 255] at the origin)",
        lim + 1,
        resized.as_ref().map_err(|_| "panicked")
    );
    let Ok((size, first)) = resized else { panic!("a resize past the device's limit panicked") };
    assert_eq!(size, (lim, 6), "a resize past the device's limit was not clamped to it");
    assert_eq!(first.as_deref(), Some(&[200u8, 60, 60, 255][..]), "the clamped target does not draw");
}

// ---- images and a shadow at fractional rects (M95/T95.17) -----------------

/// **Which fractional-rect cases are known to disagree, on which adapter**
/// — M95/T95.17. The corpus below can see R-i-gpu-1 and -2
/// (`docs/results-review-7536906f.md`). A case listed here for the
/// adapter that ran is reported and **not** held to zero; a listed case
/// that reads zero is refused as a stale allowance; every case not listed
/// is held to zero. **Empty since M95/T95.21**, which fixed both findings
/// on the RTX 4070 and on llvmpipe; it stays so a later known defect has
/// the same rule.
///
/// `class` is the adapter's device type as `baseline_for` reads it:
/// `"discrete"` (the RTX 4070), `"cpu"` (llvmpipe/lavapipe), or `"any"`.
const KNOWN_RED: &[(&str, &str, &str)] = &[
];

/// A 16x8 ramp with three frames, each its own colour in blue and alpha:
/// the review's s39 source.
struct Ramp3(Vec<u8>);
impl Ramp3 {
    fn new() -> Self {
        let mut v = Vec::new();
        for f in 0..3u8 {
            for y in 0..8u8 {
                for x in 0..16u8 {
                    // Wrapping, as the probe's release build computed them.
                    v.extend_from_slice(&[x * 16, 255 - x * 16, (y * 30).wrapping_add(f * 70), 128u8.wrapping_add(f * 60)]);
                }
            }
        }
        Ramp3(v)
    }
}
impl fulgurite::display::ImageSource for Ramp3 {
    fn image(&self, _: ImageId, f: u32) -> Option<(u32, u32, &[u8])> {
        let n = 16 * 8 * 4;
        Some((16, 8, &self.0[f as usize * n..(f as usize + 1) * n]))
    }
}

/// Pixels of `a` and `b` whose channels differ by more than `soft`, and
/// the worst difference.
fn over_soft(a: &[u8], b: &[u8], soft: u8) -> (usize, u8) {
    let (mut n, mut worst) = (0, 0u8);
    for (p, q) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        let d = (0..3).map(|k| p[k].abs_diff(q[k])).max().unwrap();
        worst = worst.max(d);
        if d > soft {
            n += 1;
        }
    }
    (n, worst)
}

/// One case: a list drawn on a fresh GPU and on the canvas, at `(w, h)`
/// over a dark page, compared at `soft`.
fn fractional_case(w: u32, h: u32, l: &DisplayList, soft: u8) -> Option<(String, usize, u8)> {
    let page = Color(18, 22, 32, 255);
    let mut g = gpu_sized(w, h)?;
    g.set_images(Box::new(Ramp3::new()));
    g.render_scene(Scene { damage: fulgurite::retain::Damage::All, page: Some(page), ..Scene::whole(l, w, h) });
    let gp = g.read_rgba();
    let src = Ramp3::new();
    let mut c = Canvas::new(w, h);
    c.clear(page);
    c.render_scene(Scene { images: Some(&src), ..Scene::whole(l, w, h) });
    let (n, worst) = over_soft(&gp, &c.pixels, soft);
    Some((g.adapter().to_string(), n, worst))
}

/// **Images and a shadow at fractional rects agree across the backends**
/// — M95/T95.17, test work for R-i-gpu-1 and -2. Until this, the image
/// corpus drew only at integer rects (`images_agree_across_the_backends`,
/// `image_frames.rs`), so neither finding could be seen by any gate.
///
/// Three cases, each the review's probe at its geometry:
///
/// - **an image's edge column in its second slot** (s39): frame 0 at
///   `[48, 58.5, 53, 74.5]`, then frame 1 at `[70.5, 4, 84.5, 18.5]`,
///   which takes the id's side slot, so its left column is not at atlas
///   x 0; 96x64, held at 2 levels;
/// - **a ramp at x 10.5005** (img): the 16x8 ramp at `[10.5005, 4,
///   26.5005, 12]`, 64x32, at 2 levels;
/// - **a shadow at y 40.49924** (shadow2): a raw `Cmd::Shadow` at `[22,
///   40.49924, 40, 45.49924]`, radius 2.5, spread 1.4264, whose first
///   interior row's exact distance is -1.00076, 64x56, at 2 levels.
///
/// Each prints its count beside its bound and whether `KNOWN_RED` lists
/// it for the adapter that ran.
#[test]
fn images_and_shadows_at_fractional_rects_agree_across_the_backends() {
    let mut s39 = DisplayList::new();
    s39.image([48.0, 58.5, 53.0, 74.5], ImageId(1), Color(255, 255, 255, 255), 0);
    s39.image([70.5, 4.0, 84.5, 18.5], ImageId(1), Color(255, 255, 255, 255), 1);
    // M95/T95.21: frame 1 at a quarter of its size in the side slot, at
    // x 70.99, so the first column's centre (70.5) is 0.49 px left of the
    // rect and its texel index is -2: past the one-texel gutter, into the
    // slot beside it. Only the image arm's discard keeps it out.
    let mut quarter = DisplayList::new();
    quarter.image([48.0, 58.5, 53.0, 74.5], ImageId(1), Color(255, 255, 255, 255), 0);
    quarter.image([70.99, 4.0, 74.99, 6.0], ImageId(1), Color(255, 255, 255, 255), 1);
    let mut ramp = DisplayList::new();
    ramp.image([10.5005, 4.0, 26.5005, 12.0], ImageId(1), Color(255, 255, 255, 255), 0);
    let mut shadow = DisplayList::new();
    let y0 = 40.49924f32;
    shadow.cmds.push(Cmd::Shadow { rect: [22.0, y0, 40.0, y0 + 5.0], color: Color(153, 174, 225, 100), radius: 2.5, spread: 1.4264, offset: Point::default() });
    let cases: [(&str, u32, u32, &DisplayList); 4] = [
        ("an image's edge column in its second slot", 96, 64, &s39),
        ("a quarter-size image at x 70.99 in its second slot", 96, 64, &quarter),
        ("a ramp at x 10.5005", 64, 32, &ramp),
        ("a shadow at y 40.49924", 64, 56, &shadow),
    ];
    let mut wrong = Vec::new();
    for (name, w, h, l) in cases {
        let Some((adapter, n, worst)) = fractional_case(w, h, l, 2) else { return };
        let (class, _) = baseline_for(&adapter);
        let listed = KNOWN_RED.iter().find(|(c, _, k)| *c == name && (*k == "any" || *k == class));
        match listed {
            Some((_, finding, _)) => {
                println!("{name}: {n} px differ by > 2, worst {worst} (KNOWN RED on {class}: {finding}, M95/T95.21; not held to 0)");
                if n == 0 {
                    wrong.push(format!("{name} reads 0 px on {class} but KNOWN_RED lists it ({finding}): remove the entry"));
                }
            }
            None => {
                println!("{name}: {n} px differ by > 2, worst {worst} (bound 0 on {class})");
                if n != 0 {
                    wrong.push(format!("{name}: {n} px differ by more than 2 levels, worst {worst}, on {class}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("; "));
}

/// **`Gpu::draw`'s damage and page, as its rustdoc says** — M98/T98.35
/// (R-m-gpu-5, Q10 (a)). The single-rect form computed
/// `damage.or(page_rect)`, so a `None` damage with a small page rect
/// clipped every command to the page rect, and a full damage with a small
/// page rect cleared the whole damage. Under Q10 (a) a `None` damage is the
/// whole surface, and the page clears its own rect inside the damage.
///
/// Both readings at (70, 70) of a 100 × 100 target painted white first,
/// with a page rect of [0, 0, 10, 10] in blue: (1) damage `None` and a red
/// rect over (70, 70) must read red; (2) full damage and an empty list must
/// read white there (not cleared), and blue at (5, 5) (cleared).
#[test]
fn draw_takes_none_damage_as_the_surface_and_clears_only_the_page_rect() {
    let Some(mut g) = gpu_sized(100, 100) else { return };
    let white = Color(255, 255, 255, 255);
    let blue = Color(0, 0, 255, 255);
    let at = |px: &[u8], x: usize, y: usize| px[(y * 100 + x) * 4..(y * 100 + x) * 4 + 3].to_vec();
    g.clear(white);
    let mut l = DisplayList::new();
    l.rect([50.0, 50.0, 90.0, 90.0], Color(255, 0, 0, 255));
    g.draw(&l, None, Some((blue, [0.0, 0.0, 10.0, 10.0])));
    let px = g.read_rgba();
    let (a, a0) = (at(&px, 70, 70), at(&px, 5, 5));
    println!("damage None, page [0,0,10,10]: (70,70) {a:?} (want red [255, 0, 0]); (5,5) {a0:?} (want blue)");
    g.clear(white);
    g.draw(&DisplayList::new(), Some([0.0, 0.0, 100.0, 100.0]), Some((blue, [0.0, 0.0, 10.0, 10.0])));
    let px = g.read_rgba();
    let (b, b0) = (at(&px, 70, 70), at(&px, 5, 5));
    println!("damage whole, page [0,0,10,10]: (70,70) {b:?} (want white, not cleared); (5,5) {b0:?} (want blue)");
    assert_eq!(a0, vec![0, 0, 255], "setup: the page rect was not cleared");
    assert_eq!(a, vec![255, 0, 0], "a None damage clipped the list to the page rect");
    assert_eq!(b0, vec![0, 0, 255], "setup: the page rect was not cleared under a full damage");
    assert_eq!(b, vec![255, 255, 255], "the page cleared the whole damage, not its own rect");
}

#[path = "../../fulgurite-shell/tests/support/nonfinite.rs"]
mod nonfinite;

/// Each list alone on both backends, under `catch_unwind`: what each inked
/// over the page, or that it panicked.
fn ink_both(g: &mut Gpu, l: &DisplayList) -> (Result<usize, String>, Result<usize, String>) {
    let page = |px: &[u8]| px.chunks_exact(4).filter(|p| p[..3] != [PAGE.0, PAGE.1, PAGE.2]).count();
    let cpu = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut c = canvas();
        c.clear(PAGE);
        c.render_scene(Scene::whole(l, W, H));
        page(&c.pixels)
    }))
    .map_err(|_| "PANICKED".to_string());
    let gp = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        g.clear(PAGE);
        g.render_scene(Scene::whole(l, W, H));
        page(&g.read_rgba())
    }))
    .map_err(|_| "PANICKED".to_string());
    if gp.is_err() {
        // A panic mid-frame may leave the device half-way; start over.
        *g = gpu().expect("the adapter was there a moment ago");
    }
    (cpu, gp)
}

/// **A non-finite value draws nothing on either backend, clips included**
/// — M98/T98.33 (R-m-shell-3, R-m-gpu-4, Q11). T91.68 set the rule for a
/// stroke's width and radius and a line's width; R7 found the rest open in
/// both directions (`RoundedRect { radius: -inf }` 6,000 px on the canvas
/// and 0 on the GPU, a radial gradient with a NaN geometry the reverse, a
/// NaN clip edge admitting a guessed region).
///
/// Every command kind and every float field it carries
/// (`fulgurite-shell/tests/support/nonfinite.rs`, an exhaustive match),
/// set in turn to NaN, inf and -inf: **each backend is held to 0 px on its
/// own**, since two backends inking the same wrong region agree. The setup
/// asserts each finite base inks on both.
#[test]
fn a_non_finite_value_in_any_command_draws_nothing_on_either_backend() {
    let Some(mut g) = gpu() else { return };
    let bases = nonfinite::bases(CARD_ID, &[]);
    for b in &bases {
        let (c, p) = ink_both(&mut g, &b.list);
        println!("setup: {:>12} finite: cpu {c:?}, gpu {p:?}", b.name);
        assert!(matches!((&c, &p), (Ok(x), Ok(y)) if *x > 0 && *y > 0), "setup: the finite {} does not ink on both", b.name);
    }
    let cases = nonfinite::cases(&bases, &nonfinite::NON_FINITE);
    let mut wrong = Vec::new();
    for (name, l) in &cases {
        let (c, p) = ink_both(&mut g, l);
        for (side, r) in [("cpu", c), ("gpu", p)] {
            match r {
                Ok(0) => {}
                Ok(n) => wrong.push(format!("{name}/{side}: inked {n} px")),
                Err(e) => wrong.push(format!("{name}/{side}: {e}")),
            }
        }
    }
    println!(
        "non-finite: {} kinds ({}), {} cases x 2 backends, {} inked or panicked (bound 0)",
        bases.len(),
        bases.iter().map(|b| b.name).collect::<Vec<_>>().join(", "),
        cases.len(),
        wrong.len()
    );
    for w in &wrong {
        println!("  {w}");
    }
    assert!(wrong.is_empty(), "{} non-finite cases drew or panicked: {wrong:#?}", wrong.len());
}

/// **Finite but odd values: the backends agree** — M98/T98.33's sweep at
/// -40 and 1e9, filed as R-m-close-7. Every float field of every command
/// kind (`fulgurite-shell/tests/support/nonfinite.rs`) at those values;
/// the inked counts within 2% of the larger plus 8 px (antialiased edges).
/// Not a text size or a glass blur of 1e9, whose cost is in proportion.
///
/// It found the GPU losing a far edge at a coordinate of 1e9: the quad
/// carries the whole rect to the shader, whose `f32` coverage arithmetic
/// near 1e9 has a step of 64 px, so a rect from x 40 to 1e9 inked 192 of
/// the canvas's 200 columns.
#[test]
fn finite_odd_values_agree_across_backends() {
    let Some(mut g) = gpu() else { return };
    let bases = nonfinite::bases(CARD_ID, &[]);
    // Not a text size of 1e9: both backends do work in proportion to it
    // (a glyph rasterised whole), which is a question of cost and not of
    // agreement (plan section 7). A glass blur of 1e9 was here too until
    // M100/T100.22 (R-o-gpu-1): M98's reason was half true, since the
    // canvas's blur is a running sum whose work the blur never moved, and
    // the GPU's window search ran to the blur's widest window (13.8 s at
    // 1e9, R9). Its windows are bounded by the capture now, and the case
    // runs.
    const COSTLY: [&str; 1] = ["Text.size = 1e9"];
    let odd: Vec<_> = nonfinite::cases(&bases, &nonfinite::ODD).into_iter().filter(|(n, _)| !COSTLY.contains(&n.as_str())).collect();
    let mut apart = Vec::new();
    for (name, l) in &odd {
        let (c, p) = ink_both(&mut g, l);
        match (c, p) {
            (Ok(c), Ok(p)) => {
                let bound = c.max(p) / 50 + 8;
                if c.abs_diff(p) > bound {
                    apart.push(format!("{name}: cpu {c} px, gpu {p} px, {} apart (bound {bound})", c.abs_diff(p)));
                }
            }
            (c, p) => apart.push(format!("{name}: cpu {c:?}, gpu {p:?}")),
        }
    }
    println!("odd: {} kinds, {} cases (every float field x -40, 1e9), {} apart (bound 0)", bases.len(), odd.len(), apart.len());
    for w in &apart {
        println!("  {w}");
    }
    assert!(apart.is_empty(), "the backends disagree on finite values: {apart:#?}");
}

/// **An edge at 1e9 draws what an edge at 4,000 draws, on the GPU** —
/// R-m-close-7. The canvas and the GPU agreed on a shadow reaching 1e9
/// because both lost precision there; each is held to itself with the edge
/// just past the surface (`fulgurite-shell/tests/support/nonfinite.rs`'s
/// `far_cases`; the canvas's half is `fulgurite-shell/tests/nonfinite.rs`).
#[test]
fn an_edge_far_past_the_surface_draws_as_one_just_past_it_on_the_gpu() {
    let Some(mut g) = gpu() else { return };
    let cases = nonfinite::far_cases(&nonfinite::bases(CARD_ID, &[]));
    let mut wrong = Vec::new();
    for (name, near, far) in &cases {
        let mut draw = |l: &DisplayList| {
            g.clear(PAGE);
            g.render_scene(Scene::whole(l, W, H));
            g.read_rgba()
        };
        let (a, b) = (draw(near), draw(far));
        let px = a.chunks_exact(4).zip(b.chunks_exact(4)).filter(|(x, y)| x != y).count();
        if px > 0 {
            wrong.push(format!("{name}: {px} px differ from the edge at 4,000"));
        }
    }
    println!("gpu: {} far-edge cases, {} differ (bound 0)", cases.len(), wrong.len());
    for w in &wrong {
        println!("  {w}");
    }
    assert!(cases.len() >= 20, "setup: only {} cases", cases.len());
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A closed deep clip scope, on both backends** — M100/T100.10
/// (R-o-critic-1). R9's nest (`outer` window clips, scope A, a closed
/// scope B holding an 8x8 rect, then a 32x32 sibling inside A) at every
/// `outer` from 0 to 16: the GPU's stack is exact (a `Vec`) and inked
/// 1,088 at the base, where the canvas inked 64 past the slots; now both
/// ink 1,088 everywhere, the same pixels.
#[test]
fn a_closed_deep_clip_scope_restores_its_parents_clip_on_both_backends() {
    let Some(mut g) = gpu() else { return };
    let ink = |px: &[u8]| px.chunks_exact(4).filter(|p| (p[0], p[1], p[2]) != (PAGE.0, PAGE.1, PAGE.2)).count();
    let mut bad = Vec::new();
    let mut row = Vec::new();
    for outer in 0..=16usize {
        let mut list = DisplayList::new();
        for _ in 0..=outer {
            list.push_clip([0.0, 0.0, W as f32, H as f32]);
        }
        list.push_clip([0.0, 0.0, 8.0, 8.0]);
        list.rect([0.0, 0.0, 8.0, 8.0], Color(255, 0, 0, 255));
        list.pop_clip();
        list.rect([16.0, 16.0, 48.0, 48.0], Color(0, 0, 255, 255));
        for _ in 0..=outer {
            list.pop_clip();
        }
        g.clear(PAGE);
        g.render_scene(Scene::whole(&list, W, H));
        let gpu_px = g.read_rgba();
        let mut c = canvas();
        c.clear(PAGE);
        <Canvas as fulgurite::Renderer>::render_scene(&mut c, fulgurite::Scene::whole(&list, W, H));
        let (gi, ci) = (ink(&gpu_px), ink(&c.pixels));
        let differ = gpu_px.chunks_exact(4).zip(c.pixels.chunks_exact(4)).filter(|(a, b)| a != b).count();
        row.push(format!("{outer}:{gi}/{ci}/{differ}"));
        if gi != 1088 || ci != 1088 || differ != 0 {
            bad.push(format!("outer {outer}: GPU {gi} px, canvas {ci} px, {differ} differ (want 1088, 1088, 0)"));
        }
    }
    println!("deep clip (GPU/canvas inked/pixels differing): {}", row.join(" "));
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **A glyph past the atlas's limit is drawn, as the canvas draws it** —
/// M100/T100.23 (R-o-gpu-2). An "8" at 6,000 px on a device whose
/// `max_texture_dimension_2d` is 4,096: its bitmap fits no atlas the
/// device can make. At the base the GPU drew none of it (canvas ink 21,812
/// px, GPU 0), gave up, and on each of five more frames reset the glyph
/// atlas and gave up again (resets 6, give-ups 6), because "never fits"
/// read as "full". The GPU's ink is held to the canvas's, printed beside
/// the bound; the first frame grows nothing, and five more add no reset,
/// no give-up, no growth and no raster (the tiles on screen are resident).
/// Injection: "never fits" answered as "full" again, red by name on the
/// ink and the resets.
#[test]
fn a_glyph_past_the_atlas_limit_is_drawn_as_the_canvas_draws_it() {
    use fulgurite_shell::fonts::Fonts;
    use fulgurite_shell::text::FontStack;
    let pinned: &'static [u8] = include_bytes!("../../fulgurite-shell/tests/fonts/DejaVuSans.ttf");
    let font = FontStack::from_static(pinned, None).expect("the pinned face parses");
    let size = 6000.0f32;
    let mut l = DisplayList::new();
    l.text([-(size * 0.2), -(size * 0.3), W as f32 + size, H as f32 + size], "8", size, Color(0, 0, 0, 255));
    let ink = |px: &[u8]| px.chunks_exact(4).filter(|p| p[0] < 128).count();
    let mut c = Canvas::new(W, H);
    c.set_font(Some(&font as &dyn Fonts));
    c.clear(PAGE);
    c.render_within(&l, [0.0, 0.0, W as f32, H as f32]);
    let want = ink(&c.pixels);
    assert!(want > 1000, "setup: the canvas inked only {want} px of the glyph");
    let limits = wgpu::Limits { max_texture_dimension_2d: 4096, ..Default::default() };
    let Some(mut g) = Gpu::headless_limited(W, H, limits, true) else {
        assert!(!gpu_required(), "FULGURITE_REQUIRE_GPU=1 but no adapter for a 4,096 px limit");
        return;
    };
    assert_eq!(g.max_texture_side(), 4096, "setup: the limited device's atlas limit");
    g.set_font(Some(&font as &dyn Fonts));
    let page = Some((PAGE, [0.0, 0.0, W as f32, H as f32]));
    g.draw(&l, None, page);
    let got = ink(&g.read_rgba());
    let first = g.atlas_stats();
    for _ in 0..5 {
        g.draw(&l, None, page);
        g.wait();
    }
    let s = g.atlas_stats();
    let bound = want / 50 + 8;
    println!(
        "a 6,000 px glyph on a 4,096 px device: canvas ink {want} px, gpu {got} px ({} apart, bound {bound}); \
         five more frames: resets {} -> {}, give-ups {} -> {}, growths {} -> {}, glyph atlas {}",
        want.abs_diff(got),
        first.resets,
        s.resets,
        first.give_ups,
        s.give_ups,
        first.growths,
        s.growths,
        s.glyph_size
    );
    assert!(want.abs_diff(got) <= bound, "the GPU inked {got} px of a glyph the canvas inks {want} px of (bound {bound})");
    assert_eq!(s.give_ups, 0, "a glyph past the atlas's limit gave up {} times", s.give_ups);
    assert_eq!(s.resets, first.resets, "five more frames reset the glyph atlas {} times", s.resets - first.resets);
    assert_eq!(s.growths, first.growths, "five more frames grew an atlas {} times", s.growths - first.growths);
    assert_eq!(first.growths, 0, "the first frame grew an atlas {} times for a glyph none can hold", first.growths);
    assert_eq!(
        s.glyph_rasters, first.glyph_rasters,
        "five more frames asked for the glyph {} times; its tiles are resident",
        s.glyph_rasters - first.glyph_rasters
    );
}
