//! M22/T22.6: the backdrop filter on both backends.
//!
//! `tests/parity.rs` cannot absorb this and `docs/plan-liquid.md` §8
//! says why. As it stood the gate would have passed with the feature
//! absent: its frame has no glass in it at all; the frosted preset has
//! no rim, so skipping the shader's dispersion would be a no-op on both
//! sides; its comparison ignores per-pixel deltas under 8 levels, which
//! a fringe over a smooth backdrop does not exceed; and a bound "stated
//! with the measurement beside it" is a bound chosen after seeing the
//! number.
//!
//! So the scene uses the **liquid** preset with dispersion and adapt
//! explicitly non-zero over a **hard, saturated colour edge** placed
//! where the refracted reads actually land; the CPU side asserts the
//! fringe exists *before* the backends are compared; and there are two
//! bounds, because one frame-wide count cannot both admit the blur's
//! disagreement and refuse a missing fringe.
//!
//! # The bounds, stated before the measurement
//!
//! **B1, the whole panel: at most `2 × b + 2` of its pixels may differ
//! by more than 8 levels**, where `b` is the panel's measured baseline on
//! the adapter classes this machine has ([`B1_BASE`]) -- `tests/parity.rs`'s
//! rule for a region since M51. Until M91/T91.64 (R-wgpu-5) B1 was 10%
//! of the panel, 2,400 px, stated before the measurement on the theory
//! that the GPU's full-resolution blur and `Rgba8Unorm` passes would
//! accumulate a few levels across the panel. Measured, they accumulate
//! none: 0 px over 8 (worst 3 on the RTX 4070, 4 on llvmpipe). So the
//! 10% gated nothing the material does away from the rim band. With
//! specular and Fresnel removed from the shader B1 read 1,016 px (4.2%,
//! worst 204), with Fresnel alone 676, with the specular highlight alone
//! 355, with the inner shadow 2,201 (9.2%) and with saturation 180
//! (0.8%): all green. Each is now red, by name, against a bound of 2.
//!
//! **B2, the rim band: the two backends' colour fringe may differ by at
//! most 8 levels on average.** A shader that skipped dispersion must not
//! sit under this. That is the whole point of a second bound: B1 absorbs
//! a missing fringe without noticing, because the rim band is a small
//! fraction of the panel — measured, deleting dispersion from the shader
//! moved B1 to 1.2% against what was then a 10% bound, comfortably green.
//!
//! **What the fringe is measured *as* took two attempts, and the first
//! was of the wrong quantity.** Blue-minus-red across the rim band is
//! dominated by the backdrop's own colour — over this scene's blue and
//! yellow it reads +110 levels whether or not the renderer disperses
//! anything, and deleting dispersion moved it by 3.3, under the bound.
//! The bound was not the problem and has not moved. The quantity has:
//! the fringe is now the *difference* the same panel makes with
//! `dispersion: 255` against `dispersion: 0`, on each backend
//! separately, which is dispersion's contribution and nothing else.

use fulgurite::display::{Color, DisplayList, Material, Renderer, Scene};
use fulgurite_shell::software::Canvas;
use fulgurite_wgpu::Gpu;

const W: u32 = 320;
const H: u32 = 240;
const PAGE: Color = Color(250, 250, 250, 255);
const PANEL: [f32; 4] = [60.0, 60.0, 260.0, 180.0];

/// The panel's measured baseline, pixels over [`SOFT`]: 0 on the RTX
/// 4070 (Vulkan, `DiscreteGpu`) and on llvmpipe (Vulkan, `Cpu`),
/// 2026-10-15 (M91/T91.64). The larger of the two classes; a third class
/// with a larger baseline raises it here, with its measurement.
const B1_BASE: usize = 0;
/// At most this many of the panel's pixels may differ by more than
/// [`SOFT`] levels: twice the baseline plus two, `tests/parity.rs`'s
/// `bound`.
const B1: usize = 2 * B1_BASE + 2;
const SOFT: u8 = 8;
/// Mean absolute difference between the backends' fringes, in levels.
const B2: f32 = 8.0;
/// What the CPU's own fringe must reach before the comparison means
/// anything.
const FRINGE_FLOOR: f32 = 15.0;

/// The rim band on the panel's left edge, where dispersion lives.
///
/// **Four columns, and which four is measured rather than assumed.**
/// The split is `refraction × u² × 0.25`, largest where `u` is 1 and
/// gone a few pixels in: profiled across this scene it is 32, 21, 5 and
/// 15 levels in columns 60–63 and **exactly zero** from 65 onwards. The
/// first version of this band ran 61..67, so half of it was dead
/// columns pulling the mean down — the same mistake T22.0's Fresnel test
/// made, and for the same reason.
const RIM_X: core::ops::Range<usize> = 60..64;
const RIM_Y: core::ops::Range<usize> = 90..150;

fn material() -> Material {
    let m = Material { dispersion: 255, ..Material::LIQUID };
    assert!(m.rim > 0.0, "a material with no rim has no bevel and no fringe");
    assert!(m.dispersion > 0, "dispersion is off; the rim-band bound would gate nothing");
    assert!(m.adapt > 0, "adapt is off; the panel's tint would not depend on the backdrop");
    m
}

fn frame(dispersion: u8) -> DisplayList {
    let mut l = DisplayList::new();
    // **A hard, saturated colour edge where the reads land.** Refraction
    // displaces the left rim's read *outward* by up to `refraction` px,
    // so a pixel at x = 61 reads near x = 50: an edge under the middle
    // of the panel would never be sampled by the rim, and the fringe
    // would measure zero on a correct renderer.
    //
    // **Bright under the panel, dark outside it.** The panel's mean
    // luminance is what drives the adaptive tint, and over a dark
    // backdrop `adapt` sits on the flat end of its curve where deleting
    // it from the shader changes 4 pixels. Here it is engaged, and
    // deleting it moves the whole panel.
    l.rect([0.0, 0.0, 52.0, H as f32], Color(0x10, 0x30, 0xa0, 0xff));
    l.rect([52.0, 0.0, W as f32, H as f32], Color(0xff, 0xf0, 0x30, 0xff));
    l.glass(PANEL, 28.0, Material { dispersion, ..material() });
    l
}

/// Whether the recipe that runs this demands an adapter (M43/T43.10):
/// `just gpu` sets FULGURITE_REQUIRE_GPU=1 unless FULGURITE_ALLOW_SKIP=1. A plain
/// `cargo test` keeps the skip, because a developer's partial run is not
/// a gate.
fn gpu_required() -> bool {
    std::env::var("FULGURITE_REQUIRE_GPU").is_ok_and(|v| v == "1")
}

fn gpu() -> Option<Gpu> {
    match Gpu::headless(W, H) {
        Some(g) => {
            eprintln!("gpu: {}", g.adapter());
            Some(g)
        }
        None => {
            assert!(
                !gpu_required(),
                "FULGURITE_REQUIRE_GPU=1 but no adapter: this run was asked to compare the GPU \
                 with the CPU and there is no GPU to compare (set FULGURITE_ALLOW_SKIP=1 on the \
                 recipe to skip deliberately)"
            );
            eprintln!("gpu: no adapter — skipping (a supported configuration)");
            None
        }
    }
}

fn at(px: &[u8], x: usize, y: usize) -> [f32; 3] {
    let i = (y * W as usize + x) * 4;
    [px[i] as f32, px[i + 1] as f32, px[i + 2] as f32]
}

/// Blue-over-red at every pixel of the rim band — the backdrop's own
/// colour included, which is why this is only ever used as a
/// *difference*.
fn split(px: &[u8]) -> Vec<f32> {
    let mut v = Vec::new();
    for y in RIM_Y {
        for x in RIM_X {
            let c = at(px, x, y);
            v.push(c[2] - c[0]);
        }
    }
    v
}

/// **What dispersion contributed**, per pixel: the same panel with the
/// field at 255 against the same panel with it at 0.
///
/// Per pixel and not as a mean, because the mean of a *signed* fringe
/// cancels — the first version of this measure read −1.2 levels over a
/// fringe that is plainly there, since the fringe is one sign on one
/// side of an edge and the other sign on the other.
fn contribution(on: &[u8], off: &[u8]) -> Vec<f32> {
    split(on).iter().zip(split(off).iter()).map(|(a, b)| a - b).collect()
}

fn mean_abs(v: &[f32]) -> f32 {
    v.iter().map(|x| x.abs()).sum::<f32>() / v.len() as f32
}

#[test]
fn the_backdrop_filter_agrees_on_both_backends() {
    let Some(mut g) = gpu() else { return };
    let soft = |d: u8| {
        let mut c = Canvas::new(W, H);
        c.clear(PAGE);
        Renderer::render_scene(&mut c, Scene::whole(&frame(d), W, H));
        c
    };
    let cpu_off = soft(0);
    let c = soft(255);
    let mut hard = |d: u8| {
        g.clear(PAGE);
        g.render_scene(Scene::whole(&frame(d), W, H));
        g.read_rgba()
    };
    let gpu_off = hard(0);
    let px = hard(255);

    // **The fringe exists before anything is compared**, and it is
    // dispersion's own contribution: the same panel with the field at
    // 255 against the same panel with it at 0.
    let cpu_c = contribution(&c.pixels, &cpu_off.pixels);
    let cpu_f = mean_abs(&cpu_c);
    println!("cpu fringe {cpu_f:.1} levels mean |chroma shift| (floor {FRINGE_FLOOR})");
    assert!(
        cpu_f > FRINGE_FLOOR,
        "the software arm has no fringe to compare ({cpu_f:.1}); the scene gates nothing"
    );

    // B1: the panel as a whole.
    let (mut over, mut n, mut worst) = (0usize, 0usize, 0u8);
    for y in PANEL[1] as usize..PANEL[3] as usize {
        for x in PANEL[0] as usize..PANEL[2] as usize {
            let i = (y * W as usize + x) * 4;
            let d = (0..3).map(|k| px[i + k].abs_diff(c.pixels[i + k])).max().unwrap();
            worst = worst.max(d);
            if d > SOFT {
                over += 1;
            }
            n += 1;
        }
    }
    let frac = over as f32 / n as f32;
    println!("B1: {over} of {n} panel px over {SOFT} ({:.1}%; bound {B1} px, baseline {B1_BASE}), worst {worst}",
        frac * 100.0);

    // B2: the two backends' dispersion contributions, pixel by pixel.
    //
    // **Not a comparison of magnitudes.** Two fringes of the same size
    // on opposite sides of the edge would agree on any summary
    // statistic, and the ordering is what makes dispersion a lens rather
    // than colour noise. A shader that skips dispersion contributes
    // zero, so this reads back the software arm's own fringe — which is
    // asserted above to exceed the bound.
    let gpu_c = contribution(&px, &gpu_off);
    let gap =
        mean_abs(&gpu_c.iter().zip(cpu_c.iter()).map(|(a, b)| a - b).collect::<Vec<_>>());
    println!("B2: gpu fringe {:.1}, gap from cpu {gap:.1} (bound {B2})", mean_abs(&gpu_c));

    assert!(over <= B1, "B1: the panel disagrees on {over} px over {SOFT} ({:.1}%), bound {B1}", frac * 100.0);
    assert!(gap <= B2, "the fringes differ by {gap:.1} levels");
}

/// M51 (R9-F9): the blur scratch is paid for only by a frame with glass.
///
/// Two full-surface textures, created by `build` and again by every
/// `resize` whether or not a `Cmd::Glass` is ever drawn. (Two of the
/// capture's size since M102/T102.7.) The image atlas
/// beside them has been made on first use since T15.12 and says so as a
/// principle; this holds the scratch to the same one. Each check prints
/// the scratch bytes beside what it expects.
#[test]
fn the_blur_scratch_is_made_on_the_first_glass_command() {
    let Some(mut g) = gpu() else { return };
    let mut plain = DisplayList::new();
    plain.rect([10.0, 10.0, 100.0, 60.0], Color(200, 60, 60, 255));

    g.clear(PAGE);
    g.render_scene(Scene::whole(&plain, W, H));
    let built = g.scratch_bytes();
    eprintln!("no glass, after a frame: scratch {built} B (want 0)");
    g.render_scene(Scene::whole(&plain, W + 40, H + 20));
    let resized = g.scratch_bytes();
    eprintln!("no glass, after a resize: scratch {resized} B (want 0)");
    g.render_scene(Scene::whole(&frame(255), W + 40, H + 20));
    let first = g.scratch_bytes();
    // Two of the capture's size since M102/T102.7, not two surfaces.
    let c = g.last_blur_passes()[0].0;
    let want = 2 * ((c[2] - c[0]) as u64) * ((c[3] - c[1]) as u64) * 4;
    eprintln!("one glass panel: scratch {first} B (want {want})");
    g.render_scene(Scene::whole(&frame(255), W + 40, H + 20));
    let again = g.scratch_bytes();
    eprintln!("a second glass frame: scratch {again} B (want {want}, unchanged)");
    assert_eq!((built, resized), (0, 0), "a frame with no glass paid for the blur scratch");
    assert_eq!((first, again), (want, want), "the scratch is not two capture-sized targets");
}

/// **The blur scratch is the capture's size, not the target's** —
/// M102/T102.7 (R-g-gpu-8). One 240×60 frosted panel on a 4K target held
/// two whole targets of scratch, 66,355,200 B (`docs/results-gpu.md`),
/// where the blur reads only the panel's capture. The scratch is sized to
/// the largest capture drawn and the blur passes write it at an offset.
/// Bound: under four captures (two scratch targets, and room for the
/// largest-capture rule to keep one it grew to).
#[test]
fn the_blur_scratch_is_the_capture_s_size_at_4k() {
    let Some(mut g) = gpu() else { return };
    let (w, h) = (3840, 2160);
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, w as f32, h as f32], Color(0x20, 0x60, 0xc0, 0xff));
    l.rect([1900.0, 0.0, w as f32, h as f32], Color(0xf0, 0xe0, 0x40, 0xff));
    l.glass([1800.0, 1000.0, 2040.0, 1060.0], 12.0, Material::FROSTED);
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, w, h));
    let passes = g.last_blur_passes();
    assert!(!passes.is_empty(), "setup: the frame drew no blur pass");
    let c = passes[0].0;
    let capture = ((c[2] - c[0]) as u64) * ((c[3] - c[1]) as u64) * 4;
    let scratch = g.scratch_bytes();
    println!(
        "a 240x60 frosted panel at {w}x{h}: capture {}x{} = {capture} B, scratch {scratch} B (bound {} B, 4 captures)",
        c[2] - c[0],
        c[3] - c[1],
        4 * capture
    );
    assert!(capture > 0 && capture < 240 * 60 * 4 * 64, "setup: the capture is not the panel's ({capture} B)");
    assert!(scratch < 4 * capture, "the blur scratch is {scratch} B for a {capture} B capture");
}

/// The panel over a hard black/white edge, on both backends: `(canvas,
/// gpu)` pixels, for [`a_blur_above_4_agrees_on_both_backends`].
fn edge_scene(g: &mut Gpu, m: Material) -> (Vec<u8>, Vec<u8>) {
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, 160.0, H as f32], Color(0, 0, 0, 255));
    l.rect([160.0, 0.0, W as f32, H as f32], Color(255, 255, 255, 255));
    l.glass(PANEL, 0.0, m);
    let mut c = Canvas::new(W, H);
    c.clear(PAGE);
    Renderer::render_scene(&mut c, Scene::whole(&l, W, H));
    g.clear(PAGE);
    g.render_scene(Scene::whole(&l, W, H));
    (c.pixels, g.read_rgba())
}

/// The 10–90% width of the edge along the panel's middle row, in px:
/// how far apart the first columns reaching 10% and 90% of the way from
/// the row's darkest to its lightest green value are.
fn edge_width(px: &[u8]) -> usize {
    let y = ((PANEL[1] + PANEL[3]) / 2.0) as usize;
    let row: Vec<f32> = (PANEL[0] as usize..PANEL[2] as usize).map(|x| at(px, x, y)[1]).collect();
    let (lo, hi) = row.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let first = |f: f32| row.iter().position(|v| *v >= lo + (hi - lo) * f).unwrap_or(row.len());
    first(0.9) - first(0.1)
}

/// **A blur above 4 agrees on both backends** (M91/T91.65, R-wgpu-6).
///
/// The software canvas downsamples by `k` above a sigma of about 4
/// (`software::blur_plan`), blurs the small image and samples it back
/// bilinearly; until T91.65 the GPU blurred at full resolution with each
/// box window scaled by `k`, which is narrower than the canvas's whole
/// pipeline, so its sigma was about 0.86 of the canvas's at `FROSTED`.
/// [`the_backdrop_filter_agrees_on_both_backends`] renders only `LIQUID`,
/// where `k` is 1 and the two are the same arithmetic. Here: `FROSTED`
/// (σ 12, `k` 5), then every sigma from 4.5 to 32 by halves (every `k`
/// from 2 to 8), each a flat panel over a hard black/white edge, held to
/// the whole panel's pixels over [`SOFT`] (`2 × b + 2`, [`FROSTED_BASE`])
/// with the edge's 10–90% width printed on both backends.
#[test]
fn a_blur_above_4_agrees_on_both_backends() {
    let Some(mut gpu) = gpu() else { return };
    let mut cases = vec![("FROSTED".to_string(), Material::FROSTED)];
    let mut s = 4.5f32;
    while s <= 32.0 {
        cases.push((format!("σ {s}"), Material { blur: s, ..Material::FROSTED }));
        s += 0.5;
    }
    let (mut bad, mut worst_all, mut ks) = (Vec::new(), 0u8, [false; 9]);
    for (name, m) in cases {
        let (k, d, delivered) = fulgurite_shell::software::blur_plan(m.blur);
        ks[k] = true;
        let (c, g) = edge_scene(&mut gpu, m);
        let (mut over, mut n, mut worst) = (0usize, 0usize, 0u8);
        for y in PANEL[1] as usize..PANEL[3] as usize {
            for x in PANEL[0] as usize..PANEL[2] as usize {
                let i = (y * W as usize + x) * 4;
                let dd = (0..3).map(|j| g[i + j].abs_diff(c[i + j])).max().unwrap();
                worst = worst.max(dd);
                over += (dd > SOFT) as usize;
                n += 1;
            }
        }
        worst_all = worst_all.max(worst);
        let (cw, gw) = (edge_width(&c), edge_width(&g));
        println!(
            "{name}: k {k}, d {d}, delivered σ {delivered:.2}; edge 10-90% canvas {cw} px, gpu {gw} px; \
             {over} of {n} panel px over {SOFT} ({:.1}%; bound {FROSTED_B} px, baseline {FROSTED_BASE}), worst {worst}",
            over as f32 * 100.0 / n as f32
        );
        assert!(cw > 10, "{name}: the canvas's edge is {cw} px wide; the blur did not happen");
        if over > FROSTED_B {
            bad.push((name, over, worst));
        }
    }
    println!("every case: worst delta {worst_all}; k seen {:?}", (1..9).filter(|k| ks[*k]).collect::<Vec<_>>());
    assert!((2..=8).all(|k| ks[k]), "the sweep did not reach every downsample factor from 2 to 8");
    assert!(bad.is_empty(), "a blur above 4 disagrees across the backends (name, px over {SOFT}, worst): {bad:?}");
}

/// The [`a_blur_above_4_agrees_on_both_backends`] panels' measured
/// baseline: 0 px over 8 at every case, on the RTX 4070 and on llvmpipe
/// (2026-10-15, M91/T91.65; worst delta 6).
const FROSTED_BASE: usize = 0;
const FROSTED_B: usize = 2 * FROSTED_BASE + 2;

/// **A panel flush with the window's edge** (M91/T91.65, R-wgpu-11).
///
/// A box pass that hangs off its capture is normalised by the samples
/// that exist on the canvas (`software::box_rows`), and until T91.65 the
/// GPU clamped instead, repeating the edge pixel into every missing tap,
/// while its comment said it normalised. Away from the window's edge the
/// capture is dilated past every tap, so no other case here can see it;
/// a sidebar or an app bar flush with the window is the ordinary case.
/// A dark 3 px strip at the window's left edge under panels at x 0 and
/// at y 0, `LIQUID` without its rim (so the bevel does not dominate the
/// edge) and `FROSTED`, each held to `2 × b + 2` px over [`SOFT`]
/// ([`FLUSH_BASE`]); the first four columns are printed on both.
#[test]
fn a_panel_flush_with_the_window_edge_agrees_on_both_backends() {
    let Some(mut g) = gpu() else { return };
    let mut bad = Vec::new();
    for (name, rect, m) in [
        ("LIQUID, no rim, at x 0", [0.0, 60.0, 120.0, 180.0], Material { rim: 0.0, ..Material::LIQUID }),
        ("FROSTED at x 0", [0.0, 60.0, 120.0, 180.0], Material::FROSTED),
        ("LIQUID, no rim, at y 0", [60.0, 0.0, 260.0, 90.0], Material { rim: 0.0, ..Material::LIQUID }),
    ] {
        let mut l = DisplayList::new();
        l.rect([0.0, 0.0, W as f32, H as f32], Color(230, 230, 230, 255));
        l.rect([0.0, 0.0, 3.0, H as f32], Color(0, 0, 0, 255));
        l.rect([0.0, 0.0, W as f32, 3.0], Color(0, 0, 0, 255));
        l.glass(rect, 0.0, m);
        let mut c = Canvas::new(W, H);
        c.clear(PAGE);
        Renderer::render_scene(&mut c, Scene::whole(&l, W, H));
        g.clear(PAGE);
        g.render_scene(Scene::whole(&l, W, H));
        let px = g.read_rgba();
        let (mut over, mut worst) = (0usize, 0u8);
        for y in rect[1] as usize..rect[3] as usize {
            for x in rect[0] as usize..rect[2] as usize {
                let i = (y * W as usize + x) * 4;
                let d = (0..3).map(|j| px[i + j].abs_diff(c.pixels[i + j])).max().unwrap();
                worst = worst.max(d);
                over += (d > SOFT) as usize;
            }
        }
        let (mx, my) = (((rect[0] + rect[2]) / 2.0) as usize, ((rect[1] + rect[3]) / 2.0) as usize);
        let edge = |p: &[u8]| -> Vec<u8> {
            (0..4).map(|i| if rect[0] == 0.0 { at(p, i, my)[1] as u8 } else { at(p, mx, i)[1] as u8 }).collect()
        };
        println!(
            "{name}: first four px from the edge canvas {:?}, gpu {:?}; {over} panel px over {SOFT} \
             (bound {FLUSH_B}, baseline {FLUSH_BASE}), worst {worst}",
            edge(&c.pixels),
            edge(&px)
        );
        if over > FLUSH_B {
            bad.push((name, over, worst));
        }
    }
    assert!(bad.is_empty(), "a panel flush with the window's edge disagrees (name, px over {SOFT}, worst): {bad:?}");
}

/// [`a_panel_flush_with_the_window_edge_agrees_on_both_backends`]'s
/// measured baseline.
const FLUSH_BASE: usize = 0;
const FLUSH_B: usize = 2 * FLUSH_BASE + 2;

/// **A glass blur's windows are searched once per blur value, not per
/// frame** — M98/T98.27 (R-m-gpu-3, `docs/results-costs-m98c.md`).
/// Two panels of two blurs (FROSTED's, and σ 40) drawn whole for 30
/// frames: two searches in all, printed beside the bound. Then four new
/// blurs, both panels at one, each drawn twice in turn: four searches, so
/// the second round finds all four kept. Injection: `collect`
/// searching on every panel (the cache's lookup skipped) reads 60 on the
/// first leg, red by name.
#[test]
fn a_glass_blur_is_searched_once_per_value() {
    let Some(mut g) = gpu() else { return };
    let two = |a: f32, b: f32| {
        let mut l = DisplayList::new();
        l.rect([0.0, 0.0, W as f32, H as f32], Color(30, 60, 140, 255));
        l.glass([20.0, 20.0, 150.0, 120.0], 12.0, Material { blur: a, ..Material::FROSTED });
        l.glass([170.0, 120.0, 300.0, 220.0], 12.0, Material { blur: b, ..Material::FROSTED });
        l
    };
    let frame = two(Material::FROSTED.blur, 40.0);
    let before = g.glass_searches();
    for _ in 0..30 {
        g.render_scene(Scene::whole(&frame, W, H));
    }
    let steady = g.glass_searches() - before;
    eprintln!("two blurs over 30 frames: {steady} window searches (bound 2)");
    assert_eq!(steady, 2, "the windows were searched {steady} times for two blur values");
    let mid = g.glass_searches();
    for b in [5.0, 6.0, 7.0, 8.0, 5.0, 6.0, 7.0, 8.0] {
        g.render_scene(Scene::whole(&two(b, b), W, H));
    }
    let churn = g.glass_searches() - mid;
    eprintln!("four new blurs, each drawn twice: {churn} searches (bound 4)");
    assert_eq!(churn, 4, "four blur values drawn twice were searched {churn} times");
}

/// **A blur pass's window is bounded by its capture** — M100/T100.22
/// (R-o-gpu-1, `docs/results-costs-m100.md`). A tap farther from a pixel
/// than its capture's extent less one is outside the capture, and the
/// shader skips it, so a window past that reach is work for no pixel. Two
/// panels, at FROSTED's blur and at σ 1e6 and 1e9: every `KIND_BLUR` pass's
/// `(left, right)` is at most its capture's extent along its direction less
/// one, printed beside the bound. At the base the σ 1e6 panel's windows
/// were the blur's own (about two million taps a side against a 130 px
/// capture). Injection: the clamp removed from `collect`, red by name on
/// the σ 1e6 panel.
#[test]
fn a_blur_window_is_bounded_by_its_capture() {
    let Some(mut g) = gpu() else { return };
    for blur in [Material::FROSTED.blur, 1e6, 1e9] {
        let mut l = DisplayList::new();
        l.rect([0.0, 0.0, W as f32, H as f32], Color(30, 60, 140, 255));
        l.glass([20.0, 20.0, 150.0, 120.0], 12.0, Material { blur, ..Material::FROSTED });
        g.render_scene(Scene::whole(&l, W, H));
        let passes = g.last_blur_passes();
        assert_eq!(passes.len(), 6, "setup: σ {blur} drew {} blur passes, not six", passes.len());
        let mut worst = (0u32, 0u32);
        for (cap, dir, (left, right)) in passes {
            let extent = if dir == 0 { cap[2] - cap[0] } else { cap[3] - cap[1] } as u32;
            let reach = left.max(right);
            if reach >= worst.0 {
                worst = (reach, extent);
            }
            assert!(
                reach < extent,
                "σ {blur}: a pass reaches {reach} taps (left {left}, right {right}) over a {extent} px capture (bound {})",
                extent - 1
            );
            if blur >= 1e6 {
                // What the open windows did at the base: every tap of the
                // capture, from every pixel in it. The bound may not
                // narrow that.
                assert_eq!(left.min(right) + 1, extent, "σ {blur}: a bounded window no longer covers its {extent} px capture");
            }
        }
        println!("σ {blur:e}: widest blur reach {} taps over a {} px capture (bound {})", worst.0, worst.1, worst.1 - 1);
    }
}
