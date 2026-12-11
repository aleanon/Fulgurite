//! M19/T19.3: the blur's shape, not its speed.
//!
//! The speed is `benches --bin glass-cost` and `docs/results-glass.md`. What
//! is checked here is the property a table cannot show: **a blur must
//! not move the image**.

use fulgurite::display::{Color, DisplayList, Material};
use fulgurite_shell::software::{blur_plan, Canvas};

const W: u32 = 200;
const H: u32 = 120;

/// A surface side no window these sweeps reach is clamped at: the
/// windows of σ 600 are under 1,200 taps wide, so the bound of
/// `full_res_windows` (`2 * side + 5`) never moves them, and the sweeps
/// compare the search itself.
const SIDE: usize = 4096;

fn render(blur: f32) -> Canvas {
    let mut c = Canvas::new(W, H);
    c.clear(Color(10, 10, 10, 255));
    let mut l = DisplayList::new();
    // A single bright bar, centred exactly. Whatever the blur does to
    // it must stay centred.
    l.rect([0.0, 58.0, W as f32, 62.0], Color(250, 250, 250, 255));
    // A fully transparent tint, so what the panel shows is the blurred
    // backdrop and nothing else.
    l.glass(
        [0.0, 0.0, W as f32, H as f32],
        0.0,
        Material { blur, tint: Color(0, 0, 0, 0), ..Material::FROSTED },
    );
    fulgurite::Renderer::render_scene(&mut c, fulgurite::Scene::whole(&l, W, H));
    c
}

/// Mean luminance of a row, down the middle of the canvas.
fn row_weight(c: &Canvas, y: usize) -> f64 {
    let mut sum = 0.0;
    for x in 60..140 {
        let p = (y * W as usize + x) * 4;
        sum += c.pixels[p] as f64;
    }
    sum / 80.0
}

/// **The odd/even test.** Three equal boxes of an *even* width have no
/// centre pixel, so each pass shifts the image half a pixel and three
/// shift it 1.5 — a visible slide of the backdrop under the panel. SVG's
/// rule replaces one of them with a box of `d + 1`; this is what says
/// that rule is implemented.
///
/// Measured as the blur's centre of mass: symmetric input, so a correct
/// blur leaves it where it was.
#[test]
fn a_blur_does_not_move_what_it_blurs() {
    for sigma in [2.0f32, 4.0, 6.0, 8.0, 12.0] {
        let (k, d, _) = blur_plan(sigma);
        let c = render(sigma);
        let (mut num, mut den) = (0.0f64, 0.0f64);
        for y in 0..H as usize {
            let wgt = row_weight(&c, y) - 10.0;
            if wgt > 0.0 {
                num += wgt * y as f64;
                den += wgt;
            }
        }
        assert!(den > 0.0, "sigma {sigma}: the bar vanished");
        let centre = num / den;
        // The bar spans rows 58..62, so its centre of mass is 59.5.
        println!("sigma {sigma} (k={k}, d={d}): centre of mass {centre:.3}, want 59.5");
        assert!(
            (centre - 59.5).abs() < 0.35,
            "sigma {sigma} (d={d}) moved the image to {centre:.3}; a 1.5 px slide is what \
             three equal even-width boxes do"
        );
    }
}

/// A wider blur spreads further. Trivial to state and the thing that
/// breaks first if the downsample or the box width is wrong.
#[test]
fn a_wider_blur_spreads_further() {
    let spread = |sigma: f32| {
        let c = render(sigma);
        (0..H as usize).filter(|y| row_weight(&c, *y) > 14.0).count()
    };
    let (a, b, d) = (spread(2.0), spread(8.0), spread(24.0));
    println!("rows lit: sigma 2 -> {a}, 8 -> {b}, 24 -> {d}");
    assert!(a < b && b < d, "spread is not monotone in sigma: {a}, {b}, {d}");
}

/// The plan the renderer follows is the plan the results doc publishes,
/// and it stays inside the error the doc claims.
///
/// **Swept finely, not sampled.** The first version checked eight round
/// sigmas and passed even with the search replaced by `k = ceil(σ/2)` —
/// the rule the search exists to beat, whose worst case is near σ = 9.3
/// and which no round number lands on. A bound that only holds where
/// you looked is not a bound.
#[test]
fn the_delivered_sigma_is_within_ten_percent_everywhere() {
    let mut worst = (0.0f32, 0.0f32, 0.0f32);
    let mut sigma = 2.0f32;
    while sigma <= 32.0 {
        let (_, _, got) = blur_plan(sigma);
        let err = (got - sigma).abs() / sigma * 100.0;
        if err > worst.2 {
            worst = (sigma, got, err);
        }
        sigma += 0.05;
    }
    // Bound 12% over a measured worst of **10.0% at sigma 3.85**, which
    // is where an integer box width is least able to hit a small sigma.
    // The plan predicted "about 10%" for this search and that is what it
    // is; the bound sits just above so the number, not the bound, is
    // what a reader takes away.
    println!("worst over 2..32: sigma {:.2} -> {:.2} ({:.1}%), bound 12%", worst.0, worst.1, worst.2);
    assert!(
        worst.2 < 12.0,
        "sigma {:.2} delivered {:.2}, {:.1}% off — the bound is 12%",
        worst.0,
        worst.1,
        worst.2
    );
}

/// **The downsample grid is anchored to the surface, not to the panel.**
///
/// Anchored to the capture, a panel at a different position samples a
/// different phase of the backdrop, so translating the whole scene by
/// exactly `k` pixels would change the blurred result — a shimmer as a
/// panel scrolls, invisible to every single-frame test and to the
/// incremental-vs-rebuild oracle alike, because the capture rect is
/// identical in the two renders those compare.
///
/// Rendered twice, the second shifted by `k` on both axes, and the
/// overlapping interiors must match exactly.
#[test]
fn translating_the_scene_by_k_translates_the_blur_exactly() {
    const SIGMA: f32 = 12.0;
    let (k, _, _) = blur_plan(SIGMA);
    let shift = k as f32;

    // A canvas big enough that the panel's *source region* is nowhere
    // near an edge in either placement. Clamping the capture at the
    // surface boundary is a legitimate edge rule, and the first version
    // of this test put the panel at (0, 0) where it applied — 746 of
    // 7 200 px differed for that reason and not because of the grid.
    const BW: u32 = 320;
    const BH: u32 = 240;
    let render_at = |dx: f32, dy: f32| {
        let mut c = Canvas::new(BW, BH);
        c.clear(Color(10, 10, 10, 255));
        let mut l = DisplayList::new();
        for n in 0..6 {
            let y = dy + 70.0 + n as f32 * 14.0;
            l.rect([dx + 55.0, y, dx + 205.0, y + 5.0], Color(240, 240, 240, 255));
        }
        l.glass(
            [dx + 60.0, dy + 60.0, dx + 200.0, dy + 160.0],
            0.0,
            Material { blur: SIGMA, tint: Color(0, 0, 0, 0), ..Material::FROSTED },
        );
        fulgurite::Renderer::render_scene(&mut c, fulgurite::Scene::whole(&l, BW, BH));
        c
    };

    let a = render_at(0.0, 0.0);
    let b = render_at(shift, shift);

    // Compare a's (x, y) against b's (x + k, y + k), well inside both
    // panels so no edge case is involved.
    let mut differ = 0;
    let mut checked = 0;
    for y in 70..150usize {
        for x in 70..190usize {
            let pa = (y * BW as usize + x) * 4;
            let pb = ((y + k) * BW as usize + x + k) * 4;
            checked += 1;
            if a.pixels[pa..pa + 3] != b.pixels[pb..pb + 3] {
                differ += 1;
            }
        }
    }
    println!("k = {k}: {differ} of {checked} px differ after translating by k");
    assert!(checked > 5000, "not enough sampled: {checked}");
    assert_eq!(differ, 0, "the blur is not translation-invariant at its own grid step");
}

/// **Moving the panel by one pixel must not re-bucket the backdrop.**
///
/// This is what "anchored to the surface" actually buys, and the
/// translation test above cannot see it: shifting by exactly `k`
/// preserves the grid phase whether the grid is anchored to the surface
/// or to the capture, because both origins move by `k` too. Shifting by
/// **one** is what separates them — an unanchored grid re-buckets the
/// same backdrop pixels into different cells, so the blurred result
/// changes under a panel that merely slid.
///
/// The backdrop is held still and only the panel moves, so any
/// difference over their common interior is the grid and nothing else.
#[test]
fn sliding_the_panel_by_one_pixel_does_not_change_the_blur() {
    const SIGMA: f32 = 12.0;
    const BW: u32 = 320;
    const BH: u32 = 240;
    let (k, _, _) = blur_plan(SIGMA);
    assert!(k > 1, "this test needs a downsample to exist; k = {k}");

    let render_at = |dx: f32| {
        let mut c = Canvas::new(BW, BH);
        c.clear(Color(10, 10, 10, 255));
        let mut l = DisplayList::new();
        // The backdrop does **not** move.
        for n in 0..6 {
            let y = 70.0 + n as f32 * 14.0;
            l.rect([55.0, y, 205.0, y + 5.0], Color(240, 240, 240, 255));
        }
        l.glass(
            [60.0 + dx, 60.0, 200.0 + dx, 160.0],
            0.0,
            Material { blur: SIGMA, tint: Color(0, 0, 0, 0), ..Material::FROSTED },
        );
        fulgurite::Renderer::render_scene(&mut c, fulgurite::Scene::whole(&l, BW, BH));
        c
    };

    let a = render_at(0.0);
    let b = render_at(1.0);
    let (mut differ, mut checked) = (0, 0);
    for y in 70..150usize {
        for x in 70..190usize {
            let p = (y * BW as usize + x) * 4;
            checked += 1;
            if a.pixels[p..p + 3] != b.pixels[p..p + 3] {
                differ += 1;
            }
        }
    }
    println!("k = {k}: {differ} of {checked} px differ after sliding the panel 1 px");
    assert!(checked > 5000, "not enough sampled: {checked}");
    assert_eq!(differ, 0, "the downsample grid moved with the panel instead of the surface");
}

/// **The GPU's full-resolution windows** (M91/T91.65, R-wgpu-6):
/// `software::full_res_windows` is this canvas's arithmetic at `k == 1`,
/// never moves the image (the windows' left and right reaches sum to the
/// same), keeps its three widths within two taps of one another, and
/// delivers within 4% of the canvas pipeline's sigma, at every sigma from
/// 1 to 32 by halves. `fulgurite-wgpu`'s `glass_parity.rs` holds the
/// pixels; this holds the shape. Injection: drop the near-equal widths
/// rule, and σ 4.5 picks `[(2, 2), (2, 2), (7, 7)]` (σ 7 picks
/// `[(2, 2), (2, 2), (12, 12)]`), red here by name.
#[test]
fn the_full_resolution_windows_match_the_pipeline_and_stay_box_like() {
    use fulgurite_shell::software::{box_windows, full_res_windows};
    let var = |n: usize| ((n * n) as f64 - 1.0) / 12.0;
    let mut worst = 0.0f64;
    let mut sigma = 1.0f32;
    while sigma <= 32.0 {
        let (k, d, _) = blur_plan(sigma);
        let w = full_res_windows(k, d, SIDE);
        if k == 1 {
            assert_eq!(w, box_windows(d), "σ {sigma}: at k 1 the windows are the canvas's own");
        }
        let widths = w.map(|(l, r)| l + r + 1);
        let shift: i64 = w.iter().map(|&(l, r)| r as i64 - l as i64).sum();
        let spread = widths.iter().max().unwrap() - widths.iter().min().unwrap();
        let kk = (k * k) as f64;
        let resample = if k > 1 { (kk - 1.0) / 12.0 + kk / 6.0 } else { 0.0 };
        let target = kk * box_windows(d).iter().map(|&(l, r)| var(l + r + 1)).sum::<f64>() + resample;
        let got: f64 = widths.iter().map(|&n| var(n)).sum();
        let err = if target > 0.0 { (got.sqrt() - target.sqrt()).abs() / target.sqrt() } else { 0.0 };
        worst = worst.max(err);
        assert_eq!(shift, 0, "σ {sigma}: the windows {w:?} move the image");
        assert!(spread <= 2, "σ {sigma}: the windows {w:?} are not box-like (widths {widths:?})");
        assert!(err <= 0.04, "σ {sigma}: variance {got:.1} against the pipeline's {target:.1} (sigma {:.1}% off)", err * 100.0);
        sigma += 0.5;
    }
    println!("full-resolution windows: worst sigma error {:.2}% (bound 4%)", worst * 100.0);
}

/// The search `full_res_windows` ran until M98/T98.27: every `p` and every
/// odd `q` in `1..=max`, skipping a pair more than two taps apart only
/// after visiting it. Kept here, verbatim but for its name, as the
/// reference the narrowed search is held to.
fn full_res_windows_quadratic(k: usize, d: i64) -> [(usize, usize); 3] {
    let win = fulgurite_shell::software::box_windows(d);
    if k <= 1 {
        return win;
    }
    let var = |n: usize| ((n * n) as f32 - 1.0) / 12.0;
    let kk = (k * k) as f32;
    let target = kk * win.iter().map(|&(l, r)| var(l + r + 1)).sum::<f32>() + (kk - 1.0) / 12.0 + kk / 6.0;
    let max = ((12.0 * target + 1.0).sqrt() as usize) + 2;
    let mut best = (f32::INFINITY, win);
    for p in 1..=max {
        for q in (1..=max).step_by(2) {
            if p.abs_diff(q) > 2 {
                continue;
            }
            let err = (2.0 * var(p) + var(q) - target).abs();
            if err < best.0 {
                let pair = if p % 2 == 1 {
                    [((p - 1) / 2, (p - 1) / 2); 2]
                } else {
                    [(p / 2, p / 2 - 1), (p / 2 - 1, p / 2)]
                };
                best = (err, [pair[0], pair[1], ((q - 1) / 2, (q - 1) / 2)]);
            }
        }
    }
    best.1
}

/// **The narrowed window search answers as the old one did** — M98/T98.27
/// (R-m-gpu-3, `docs/results-costs-m98c.md`). The search visits `q` in
/// `p − 2 ..= p + 2` only (odd, at least 1, at most `max`), which are the
/// candidates the old one did not skip, in the same order, so the same
/// strict-`<` winner; linear in `max` where the old one was quadratic.
/// Held at every σ from 0 to 200 by halves, at display scales 1, 2 and 3
/// (the GPU multiplies a material's blur by the scale), and at the plans
/// `(k, d)` each answers. Prints the plans compared.
#[test]
fn the_narrowed_window_search_answers_as_the_quadratic_one() {
    use fulgurite_shell::software::full_res_windows;
    let mut plans = std::collections::BTreeSet::new();
    let mut differ = Vec::new();
    for half in 0..=400u32 {
        for scale in 1..=3u32 {
            let sigma = half as f32 / 2.0 * scale as f32;
            let (k, d, _) = blur_plan(sigma);
            if !plans.insert((k, d)) {
                continue;
            }
            let (got, want) = (full_res_windows(k, d, SIDE), full_res_windows_quadratic(k, d));
            if got != want {
                differ.push(format!("σ {sigma} (k {k}, d {d}): {got:?}, the quadratic search {want:?}"));
            }
        }
    }
    let ks: std::collections::BTreeSet<usize> = plans.iter().map(|p| p.0).collect();
    println!("window search: {} distinct plans over σ 0..600, k in {ks:?}; differ {} (bound 0)", plans.len(), differ.len());
    assert!(plans.len() >= 100 && ks.len() >= 8, "setup: only {} plans, k in {ks:?}", plans.len());
    assert!(differ.is_empty(), "the narrowed search answers differently: {differ:#?}");
}

/// **The window search is bounded by the surface, not the blur** —
/// M100/T100.22 (R-o-gpu-1, `docs/results-costs-m100.md`). At σ 1e6 and
/// 1e9 on a 1920 px side, the pairs `full_res_search` evaluates are at most
/// three per width up to `2 * side + 5`, printed beside the bound; at the
/// base (no `side`) the search ran to the blur's own widest window, R9's
/// 15 ms and 13.8 s. And **the bound moves no pixel**: on sides 4 to 120 and
/// every σ from 0 to 600 by halves, the bounded windows and the unbounded
/// ones, each clamped to every reach a capture on that side can have (the
/// GPU's clamp, `side - 1` at most), are equal. Injection: the bound
/// removed from `full_res_search` reads 8,140,527 pairs at σ 1e6,
/// red by name; the bound at `side` widths instead of `2 * side + 5`
/// differs on the second leg, red by name.
#[test]
fn the_window_search_is_bounded_by_the_surface() {
    use fulgurite_shell::software::{full_res_search, full_res_windows};
    let side = 1920usize;
    let bound = 3 * (2 * side as u64 + 5);
    for sigma in [1e6f32, 1e9] {
        let (k, d, _) = blur_plan(sigma);
        let (w, n) = full_res_search(k, d, side);
        println!("σ {sigma:e} on a {side} px side: k {k}, d {d}, {n} pairs evaluated (bound {bound}), windows {w:?}");
        assert!(k > 1, "setup: σ {sigma} plans k {k}, which runs no search");
        assert!(n <= bound, "σ {sigma}: the search evaluated {n} pairs on a {side} px side (bound {bound})");
    }
    let mut compared = 0u64;
    let mut differ = Vec::new();
    for side in [4usize, 9, 16, 33, 50, 120] {
        for half in 0..=1200u32 {
            let sigma = half as f32 / 2.0;
            let (k, d, _) = blur_plan(sigma);
            let (bounded, open) = (full_res_windows(k, d, side), full_res_windows(k, d, usize::MAX / 4));
            for reach in 0..side {
                let clamp = |w: [(usize, usize); 3]| w.map(|(l, r)| (l.min(reach), r.min(reach)));
                compared += 1;
                if clamp(bounded) != clamp(open) {
                    differ.push(format!("side {side}, σ {sigma}, reach {reach}: {bounded:?} against {open:?}"));
                }
            }
        }
    }
    println!("bounded against open windows: {compared} (side, σ, reach) compared, {} differ (bound 0)", differ.len());
    assert!(compared > 100_000, "setup: only {compared} compared");
    assert!(differ.is_empty(), "the surface bound moved a window a capture can see: {:#?}", &differ[..differ.len().min(10)]);
}
