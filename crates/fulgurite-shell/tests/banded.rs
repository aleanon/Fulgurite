//! M17/T17.4: a banded render must equal a single-band one, exactly.
//!
//! Bands own disjoint rows and each draws every command whose ink
//! reaches those rows, in list order — so the result should be
//! identical by construction. This checks it anyway, because "by
//! construction" is an argument.
//!
//! The reference here is not a hand-written loop: it is `Surface` with
//! `y0 = 0`, i.e. the same code the threaded path runs, given one band
//! instead of N. That makes this a test of the *splitting*, which is
//! the part that is new, rather than a second copy of the rasteriser.
//!
//! Run both ways; `just threads` does:
//!
//!   cargo test -p fulgurite-shell --test banded
//!   cargo test -p fulgurite-shell --test banded --features threads

use fulgurite::display::{Color, DisplayList, Stops};
use fulgurite::Point;
use fulgurite_shell::software::Canvas;

#[cfg(feature = "fonts")]
#[path = "fonts/pinned.rs"]
mod pinned;

/// The committed face, read once: `render` runs per case, and
/// `pinned::bytes` reads and leaks the file on every call.
#[cfg(feature = "fonts")]
fn face() -> &'static [u8] {
    static FACE: std::sync::OnceLock<&'static [u8]> = std::sync::OnceLock::new();
    FACE.get_or_init(pinned::bytes)
}

const GROUND: Color = Color(250, 250, 250, 255);

/// A scene using every command that writes pixels, laid out so ink
/// crosses band boundaries at whatever N the splitter picks: a tall
/// shadow, a diagonal line, a gradient spanning the surface, rounded
/// rects at several heights, a path (M82/T82.5), and text.
fn scene(w: u32, h: u32) -> DisplayList {
    let (fw, fh) = (w as f32, h as f32);
    let mut l = DisplayList::new();
    l.gradient(
        [0.0, 0.0, fw, fh],
        Stops::two(Color(240, 240, 255, 255), Color(200, 210, 255, 255)),
        fulgurite::display::GradShape::Linear { angle: 0.7 },
        0.0,
    );
    // A shadow taller than any one band, so its rows are split.
    l.shadow([fw * 0.2, fh * 0.1, fw * 0.8, fh * 0.9], 14.0, 18.0, None, fulgurite::display::SHADOW_COLOR);
    l.rounded_rect([fw * 0.2, fh * 0.1, fw * 0.8, fh * 0.9], Color(40, 50, 80, 255), 14.0);
    // A diagonal, which crosses every boundary.
    l.line(
        Point { x: 2.0, y: 2.0 },
        Point { x: fw - 2.0, y: fh - 2.0 },
        3.0,
        Color(220, 60, 60, 255),
    );
    l.rect([4.0, fh * 0.5 - 3.0, fw - 4.0, fh * 0.5 + 3.0], Color(0, 160, 120, 200));
    // M82/T82.5: a filled and stroked path spanning most of the surface,
    // so its edges cross every band boundary and each band rasterises a
    // slice of one mask. A circle of cubics and a star of lines, so both
    // the flattened and the straight edges are split.
    use fulgurite::display::{PathEl, PathPaint, AFFINE_IDENTITY};
    let p = |x: f32, y: f32| Point { x, y };
    let (cx, cy, r) = (fw * 0.5 + 0.3, fh * 0.5 + 0.7, fh * 0.42);
    let k = 0.552_284_8 * r;
    let mut els = vec![
        PathEl::Move(p(cx + r, cy)),
        PathEl::Cubic(p(cx + r, cy + k), p(cx + k, cy + r), p(cx, cy + r)),
        PathEl::Cubic(p(cx - k, cy + r), p(cx - r, cy + k), p(cx - r, cy)),
        PathEl::Cubic(p(cx - r, cy - k), p(cx - k, cy - r), p(cx, cy - r)),
        PathEl::Cubic(p(cx + k, cy - r), p(cx + r, cy - k), p(cx + r, cy)),
        PathEl::Close,
    ];
    for i in 0..10 {
        let rr = if i % 2 == 0 { r * 0.9 } else { r * 0.35 };
        let a = -core::f32::consts::FRAC_PI_2 + i as f32 * core::f32::consts::PI / 5.0;
        let q = p(cx + rr * a.cos(), cy + rr * a.sin());
        els.push(if i == 0 { PathEl::Move(q) } else { PathEl::Line(q) });
    }
    els.push(PathEl::Close);
    l.path(&els, AFFINE_IDENTITY, PathPaint { fill: Color(120, 40, 160, 160), stroke: Color(20, 20, 20, 255), width: 5.0 });
    // A clip scope with content escaping it, and text inside.
    l.push_clip([fw * 0.25, fh * 0.3, fw * 0.75, fh * 0.7]);
    l.text([fw * 0.1, fh * 0.45, fw * 0.9, fh * 0.55], "banded render", 18.0, Color(255, 255, 255, 255));
    l.rect([0.0, fh * 0.35, fw, fh * 0.4], Color(255, 200, 0, 120));
    l.pop_clip();
    l
}

/// Every render in this file holds this: the text counters the
/// shaping case reads are process-wide, and tests run on threads.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn one() -> std::sync::MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

fn render(w: u32, h: u32, damage: Option<[f32; 4]>) -> Vec<u8> {
    let _one = one();
    // Real glyphs when the feature is on, block glyphs otherwise. Both
    // are worth banding: the block path is `fill`, the real one is the
    // per-glyph coverage blit, and they take different routes through
    // a band boundary. The real glyphs are the committed face's: a
    // fallback to blocks when the machine had no system face made the
    // `fonts` build silently test the block path twice (M91/T91.1).
    #[cfg(feature = "fonts")]
    let mut c = Canvas::with_font(
        w,
        h,
        &fulgurite_shell::text::FontStack::from_bytes(face(), None).expect("the pinned face parses"),
    );
    #[cfg(not(feature = "fonts"))]
    let mut c = Canvas::new(w, h);
    c.clear(GROUND);
    let l = scene(w, h);
    match damage {
        Some(d) => c.render_within(&l, d),
        None => fulgurite::Renderer::render_scene(&mut c, fulgurite::Scene::whole(&l, w, h)),
    }
    c.pixels
}

/// Sizes chosen so `rows / bands` divides unevenly — the last band is
/// short — and so **every case actually splits**, in the full render and
/// in the damaged one.
///
/// **The previous list did not, and said it did** (fixed 2026-09-10).
/// It was `(640,480), (641,481), (800,601), (1024,769), (1920,1080)`
/// with a comment claiming the surface was "large enough to cross the
/// splitter's threshold at every one of them". Measured: **six of the
/// ten cases never split** — three sizes, in both their full and damaged
/// variants — so the cross-build checksum compared a single-band render
/// with itself and would have agreed however badly the splitter was
/// broken. `AGENT.md`'s first vacuous shape; the seventh instance found
/// on this repository.
///
/// The claim was wrong by a factor of two. `Canvas::bands_for`'s
/// threshold is not the 250 000 px floor in `workers_for` — that is the
/// pixels-per-*worker* quantum, and `render_banded` needs **two**
/// workers before it splits at all. So the real bar is 500 000 px, and
/// for the damaged cases it is 500 000 px *of the damage rect*, which is
/// 66% of the surface here. Every size below clears both, and
/// `a_full_render_is_identical_however_it_is_banded` now asserts it
/// rather than trusting this comment.
const SIZES: &[(u32, u32)] = &[(1281, 601), (1023, 769), (897, 1001), (1537, 853), (1920, 1080)];

/// The damage rect the damaged cases use — one place, so the test and
/// the checksum printer cannot drift apart about what they measured.
fn damage_of(w: u32, h: u32) -> [f32; 4] {
    [w as f32 * 0.13, h as f32 * 0.17, w as f32 * 0.91, h as f32 * 0.83]
}

/// Assert the frame this case is about **actually splits**.
///
/// Without this the suite's whole subject can be absent and every
/// comparison still passes, which is exactly what happened above. Prints
/// the band count beside the bound, per `AGENT.md`.
#[cfg(feature = "threads")]
fn assert_splits(w: u32, h: u32, damage: Option<[f32; 4]>, tag: &str) {
    let c = Canvas::new(w, h);
    let bands = c.bands_for(damage);
    assert!(
        bands >= 2,
        "{w}x{h}/{tag}: bands_for = {bands}, so this case never splits and compares \
         a single-band render with itself"
    );
}

#[cfg(not(feature = "threads"))]
fn assert_splits(_: u32, _: u32, _: Option<[f32; 4]>, _: &str) {}

#[test]
fn a_full_render_is_identical_however_it_is_banded() {
    for &(w, h) in SIZES {
        assert_splits(w, h, None, "full");
        let got = render(w, h, None);
        // Within one binary both paths are the same build, so this half
        // checks determinism and ink; the *banded vs single-band*
        // comparison is the cross-build checksum below, which
        // `scripts/check_banded.sh` runs with and without `threads`.
        let again = render(w, h, None);
        assert_eq!(got, again, "{w}x{h}: rendering is not deterministic");
        let inked = got
            .chunks_exact(4)
            .filter(|p| p[0] != GROUND.0 || p[1] != GROUND.1 || p[2] != GROUND.2)
            .count();
        let frac = inked as f32 / (w * h) as f32;
        assert!(frac > 0.5, "{w}x{h}: only {frac:.3} inked — nothing to compare");
    }
}

#[test]
fn a_damaged_render_is_identical_however_it_is_banded() {
    for &(w, h) in SIZES {
        // A band that starts and ends mid-surface, so the split's first
        // and last bands are partial rows of the damage rect.
        let d = damage_of(w, h);
        assert_splits(w, h, Some(d), "damaged");
        let got = render(w, h, Some(d));
        let again = render(w, h, Some(d));
        assert_eq!(got, again, "{w}x{h}: damaged rendering is not deterministic");
    }
}

/// The golden: a checksum of every scene, which must be the same number
/// whether or not `threads` is on.
///
/// Printed rather than hard-coded, and compared across builds by
/// `just threads`. A hard-coded constant would have to be regenerated
/// on every legitimate rasteriser change and would rot into a rubber
/// stamp.
/// **A list with a backdrop filter in it must not be banded** —
/// M19/T19.5.
///
/// A band owns disjoint rows; `Cmd::Glass` reads `3σ + 4` px past its
/// panel on every side, into rows another worker owns. The renderer
/// declines, and this asserts the decline rather than trusting it — a
/// splitter that silently started threading a glass frame would produce
/// a wrong picture only under load, which is the worst way to find out.
///
/// Only meaningful with `threads`: without it nothing bands, so a
/// decline is indistinguishable from the default and the control below
/// cannot hold.
#[cfg(feature = "threads")]
#[test]
fn a_list_with_glass_is_not_banded() {
    let (w, h) = (1920u32, 1080u32);
    let c = Canvas::new(w, h);
    // The same geometry without glass *does* band, so this is a
    // statement about the command and not about the size.
    assert!(c.bands_for(None) >= 2, "the control does not band; this proves nothing");

    let plain = scene(w, h);
    assert!(c.bands_for_list(&plain, None) >= 2, "the same scene without glass must band");

    let mut l = scene(w, h);
    l.glass([100.0, 100.0, 500.0, 200.0], 8.0, fulgurite::display::Material::FROSTED);
    let bands = c.bands_for_list(&l, None);
    assert_eq!(bands, 1, "a list with a backdrop filter was banded into {bands}");
}

/// **A store with no image drawn does not keep a frame on one thread**
/// — M92/T92.65 (R-g-raster-2).
///
/// The splitter declined whenever a store was registered at all (the
/// canvas's or the frame's), whatever the list held, while
/// [`Canvas::bands_for_list`] answered the worker count: an application
/// that returned a store from `App::images` rendered every frame on one
/// thread and the predicate said otherwise. Both now ask the list. The
/// workers' strips are counted (`band_strips_drawn`, test-only), so the
/// claim is that a worker ran, printed beside what the predicate said;
/// and a list that does draw an image is still declined, both ways.
#[cfg(all(feature = "threads", feature = "raster-counters"))]
#[test]
fn a_store_with_no_image_drawn_still_bands() {
    use fulgurite_shell::software::band_strips_drawn;
    struct Empty;
    impl fulgurite::ImageSource for Empty {
        fn image(&self, _: fulgurite::display::ImageId, _: u32) -> Option<(u32, u32, &[u8])> {
            None
        }
    }
    let _one = one();
    let (w, h) = (1920u32, 1080u32);
    let mut c = Canvas::new(w, h);
    c.images = Some(Box::new(Empty));
    let plain = scene(w, h);
    let said = c.bands_for_list(&plain, None);
    let before = band_strips_drawn();
    fulgurite::Renderer::render_scene(&mut c, fulgurite::Scene::whole(&plain, w, h));
    let ran = band_strips_drawn() - before;
    println!("no image drawn, a store registered: bands_for_list {said}, strips drawn by workers {ran} (bound above 0)");
    assert!(said >= 2, "bands_for_list declined a list with no image: {said}");
    assert!(ran > 0, "a registered store kept a frame with no image on one thread: {ran} strips by workers");

    let mut drawn = scene(w, h);
    drawn.image([10.0, 10.0, 60.0, 60.0], fulgurite::display::ImageId(1), Color(255, 255, 255, 255), 0);
    let said = c.bands_for_list(&drawn, None);
    let before = band_strips_drawn();
    fulgurite::Renderer::render_scene(&mut c, fulgurite::Scene::whole(&drawn, w, h));
    let ran = band_strips_drawn() - before;
    println!("an image drawn: bands_for_list {said} (bound 1), strips drawn by workers {ran} (bound 0)");
    assert_eq!(said, 1, "bands_for_list would band a list that draws an image");
    assert_eq!(ran, 0, "a list that draws an image was banded");
}

#[test]
fn print_checksums_for_cross_build_comparison() {
    let mut out = String::new();
    for &(w, h) in SIZES {
        for (tag, d) in [
            ("full", None),
            ("damaged", Some(damage_of(w, h))),
        ] {
            let px = render(w, h, d);
            let mut hash = 0xcbf29ce484222325u64;
            for b in &px {
                hash ^= *b as u64;
                hash = hash.wrapping_mul(0x100000001b3);
            }
            out.push_str(&format!("{w}x{h}/{tag} {hash:016x}\n"));
        }
    }
    print!("{out}");
}

/// **Each visible run is shaped once per frame, however the frame is
/// banded** — M50/T50.0, for R8-F2.
///
/// A band culls a run against its own rows padded by one em and then
/// shapes and rasterises the whole run, so a run whose padded reach
/// straddles a strip boundary is shaped by every strip it touches. The
/// scene is rows of labels 26 px apart, whose 46 px padded reach crosses
/// a boundary at every strip height the splitter picks.
///
/// Counts, from `text::text_counters`: runs shaped over one full frame,
/// divided by the runs the frame shows — the text commands whose padded
/// reach meets the surface, which is the pre-pass's own cull. Printed
/// beside the bound. Without `threads` there is one band and the ratio is
/// 1.00 today, which is the accept direction; with it, it is the review's
/// straddle ratio until T50.3 shapes on the frame thread.
#[cfg(feature = "fonts")]
#[test]
fn each_visible_run_is_shaped_once_per_frame() {
    use fulgurite_shell::text::{text_counters, FontStack};

    let mut over = Vec::new();
    for (w, h) in [(1920u32, 1080u32), (3840, 2160)] {
        let mut l = DisplayList::new();
        l.rect([0.0, 0.0, w as f32, h as f32], GROUND);
        let mut y = 4.0;
        let mut k = 0;
        while y + 24.0 < h as f32 {
            l.text([16.0, y + 2.0, w as f32 - 16.0, y + 20.0], &format!("row {k}: the quick brown fox"), 14.0, Color(20, 20, 30, 255));
            y += 26.0;
            k += 1;
        }
        // The runs a frame shows: padded reach meets the surface.
        let visible = l
            .cmds
            .iter()
            .filter(|c| match c {
                fulgurite::display::Cmd::Text { rect, size, .. } => {
                    rect[0] - size < w as f32 && rect[2] + size > 0.0 && rect[1] - size < h as f32 && rect[3] + size > 0.0
                }
                _ => false,
            })
            .count();
        let f = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
        let mut c = Canvas::with_font(w, h, &f);
        let bands = c.bands_for_list(&l, None);
        let _one = one();
        // The canvas's first frame: nothing is kept yet, so every visible
        // run is laid out, and the count is what banding does to it. A
        // second frame lays out none (M92/T92.15, below).
        let before = text_counters();
        fulgurite::Renderer::render_scene(&mut c, fulgurite::Scene::whole(&l, w, h));
        let shaped = text_counters().shaped - before.shaped;
        let ratio = shaped as f64 / visible as f64;
        println!("{w}x{h}: bands {bands}, {shaped} runs shaped for {visible} visible runs = {ratio:.2} per run (bound 1.00)");
        assert!(visible > 0, "setup: the scene shows no run");
        if shaped != visible as u64 {
            over.push(format!("{w}x{h}: {ratio:.2} shaping calls per visible run with {bands} bands"));
        }
    }
    assert!(over.is_empty(), "runs shaped more than once per frame (bound 1.00): {over:?}");
}

/// **A run that did not change is not laid out again** — M92/T92.15,
/// R-g-raster-5; the count half of T92.14's arm (`benches --bin reshape`
/// has the times; `docs/results-text.md`, "how often text is re-shaped"
/// and "placements are kept").
///
/// One list, rastered region by region as a present does, on a canvas
/// that has drawn nothing. The count is runs laid out per raster against
/// the runs meeting that raster's region, by the canvas's own cull (the
/// bare rect against the clip):
///
/// - **the first frame**: each region lays out the runs that meet it,
///   once. 1.00 per run, the bound T92.14 recorded as the baseline for
///   every raster;
/// - **the next frame, nothing changed**: 0. Until T92.15 this read 1.00
///   again, and so did a second region meeting the same run;
/// - **one label's text changed**: the one run, in the one region it is
///   in;
/// - **the accept direction for the key**: the same text at another
///   width, size or weight is another run, and is laid out.
///
/// And the pixels are a cold canvas's: a kept placement draws what a
/// fresh layout would.
#[cfg(feature = "fonts")]
#[test]
fn an_unchanged_run_is_not_laid_out_again() {
    use fulgurite_shell::text::{text_counters, FontStack};

    let (w, h) = (1280u32, 800u32);
    let scene = |changed: bool| {
        let mut l = DisplayList::new();
        l.rect([0.0, 0.0, w as f32, h as f32], GROUND);
        for col in 0..4 {
            let x = 16.0 + col as f32 * 300.0;
            let (mut y, mut row) = (8.0, 0);
            while y + 20.0 < h as f32 {
                let s = if changed && col == 0 && row == 2 {
                    "col 0, row 2: edited".to_string()
                } else {
                    format!("col {col}, row {row}: the quick brown fox")
                };
                l.text([x, y, x + 284.0, y + 20.0], &s, 14.0, Color(20, 20, 30, 255));
                y += 22.0;
                row += 1;
            }
        }
        l
    };
    let l = scene(false);
    let regions: [[f32; 4]; 4] =
        [[20.0, 20.0, 260.0, 120.0], [340.0, 300.0, 600.0, 380.0], [640.0, 500.0, 900.0, 640.0], [940.0, 100.0, 1260.0, 300.0]];
    let meeting = |l: &DisplayList, r: [f32; 4]| {
        l.cmds
            .iter()
            .filter(|c| match c {
                fulgurite::display::Cmd::Text { rect, .. } => {
                    rect[0].max(r[0]) < rect[2].min(r[2]) && rect[1].max(r[1]) < rect[3].min(r[3])
                }
                _ => false,
            })
            .count() as u64
    };
    let stack = || FontStack::from_bytes(face(), None).expect("the pinned face parses");
    let mut c = Canvas::with_font(w, h, &stack());
    let _one = one();
    let count = |c: &mut Canvas, l: &DisplayList, r: [f32; 4]| {
        let before = text_counters();
        c.render_within(l, r);
        let after = text_counters();
        assert!(after.drawn > before.drawn, "setup: the raster of {r:?} drew no glyph");
        after.shaped - before.shaped
    };
    let mut wrong = Vec::new();
    for (pass, per_run) in [("first frame", 1u64), ("next frame, nothing changed", 0)] {
        for r in regions {
            let meet = meeting(&l, r);
            assert!(meet > 0, "setup: no run meets the region {r:?}");
            let (shaped, want) = (count(&mut c, &l, r), meet * per_run);
            println!("reshape [{pass}] region {r:?}: {shaped} runs laid out for {meet} meeting it (bound {want})");
            if shaped != want {
                wrong.push(format!("{pass} {r:?}: {shaped} runs laid out where {meet} meet the region (bound {want})"));
            }
        }
    }
    // One label edited: region 0 holds it, and lays out that run alone.
    let edited = scene(true);
    let shaped = count(&mut c, &edited, regions[0]);
    println!("reshape [one label edited] region {:?}: {shaped} runs laid out (bound 1)", regions[0]);
    if shaped != 1 {
        wrong.push(format!("one label edited: {shaped} runs laid out (bound 1)"));
    }
    // The key: one text, at another width, size and weight. Each is its
    // own run. The first is the scene's own label, already kept.
    let s = "col 1, row 14: the quick brown fox";
    let r = [316.0, 316.0, 600.0, 336.0];
    assert!(r[1] >= regions[1][1] && r[3] <= regions[1][3], "setup: the keyed run is not one region 1 drew");
    for (what, width, size, weight, want) in [
        ("the kept run again", 284.0, 14.0, 400.0, 0u64),
        ("a narrower box", 120.0, 14.0, 400.0, 1),
        ("a larger size", 284.0, 15.0, 400.0, 1),
        ("another weight", 284.0, 14.0, 700.0, 1),
    ] {
        let mut k = DisplayList::new();
        k.rect(r, GROUND);
        k.text_weighted([r[0], r[1], r[0] + width, r[1] + 60.0], s, size, weight, Color(20, 20, 30, 255));
        let shaped = count(&mut c, &k, [r[0], r[1], r[0] + 300.0, r[1] + 60.0]);
        println!("reshape [key: {what}]: {shaped} runs laid out (bound {want})");
        if shaped != want {
            wrong.push(format!("key, {what}: {shaped} runs laid out (bound {want})"));
        }
    }
    assert!(wrong.is_empty(), "runs laid out, against what the kept placements allow:\n{}", wrong.join("\n"));

    // The pixels: the canvas that kept its placements against one that has
    // none, over the same frames in the same order.
    let frames = |c: &mut Canvas| {
        fulgurite::Renderer::render_scene(c, fulgurite::Scene::whole(&l, w, h));
        fulgurite::Renderer::render_scene(c, fulgurite::Scene::whole(&edited, w, h));
        fulgurite::Renderer::render_scene(c, fulgurite::Scene::whole(&l, w, h));
        c.pixels.clone()
    };
    let kept = frames(&mut c);
    let stats = c.kept_run_stats();
    assert!(stats.hits > 0, "setup: the warm canvas found no kept run");
    let cold = {
        let mut cold = Canvas::with_font(w, h, &stack());
        fulgurite::Renderer::render_scene(&mut cold, fulgurite::Scene::whole(&l, w, h));
        cold.pixels.clone()
    };
    let differing = kept.iter().zip(&cold).filter(|(a, b)| a != b).count();
    println!("reshape [pixels]: {differing} bytes differ between kept placements and a cold canvas (bound 0); {stats:?}");
    assert_eq!(differing, 0, "a kept placement drew other pixels than a fresh layout");
}

/// **The kept placements are bounded by what a raster reads** —
/// M92/T92.15. A label whose text changes on every frame adds a run a
/// frame; the store empties itself when it holds more than half as much
/// again as the fullest raster read (and more than its floor), so the
/// bytes it holds stay under a bound however long the screen runs.
#[cfg(feature = "fonts")]
#[test]
fn kept_placements_are_bounded_by_what_a_raster_reads() {
    use fulgurite_shell::text::FontStack;

    let (w, h) = (1280u32, 800u32);
    let frame = |k: usize| {
        let mut l = DisplayList::new();
        l.rect([0.0, 0.0, w as f32, h as f32], GROUND);
        for col in 0..4 {
            let x = 16.0 + col as f32 * 300.0;
            let (mut y, mut row) = (8.0, 0);
            while y + 44.0 < h as f32 {
                l.text([x, y, x + 284.0, y + 20.0], &format!("col {col}, row {row}: the quick brown fox"), 14.0, Color(20, 20, 30, 255));
                y += 22.0;
                row += 1;
            }
        }
        l.text([16.0, 770.0, 1264.0, 792.0], &format!("a row that changes on every frame: {k:06}"), 14.0, Color(20, 20, 30, 255));
        l
    };
    let mut c = Canvas::with_font(w, h, &FontStack::from_bytes(face(), None).expect("the pinned face parses"));
    let _one = one();
    fulgurite::Renderer::render_scene(&mut c, fulgurite::Scene::whole(&frame(0), w, h));
    let first = c.kept_run_stats();
    assert!(first.bytes > 0 && first.misses >= 2, "setup: the first frame kept nothing ({first:?})");
    let mut peak = first.bytes;
    for k in 1..2000 {
        fulgurite::Renderer::render_scene(&mut c, fulgurite::Scene::whole(&frame(k), w, h));
        peak = peak.max(c.kept_run_stats().bytes);
    }
    let last = c.kept_run_stats();
    // Half as much again as the frame reads, and the run a frame adds
    // before the store is next asked whether it is over.
    let bound = first.bytes * 3 / 2 + 4096;
    println!(
        "kept placements over 2000 frames of one changing label: first frame {} B, peak {peak} B (bound {bound}), {} resets (setup >= 1), {} runs laid out",
        first.bytes, last.resets, last.misses
    );
    assert!(last.resets >= 1, "setup: 2000 changing frames never emptied the store ({last:?})");
    assert!(peak <= bound, "the kept placements reached {peak} B over a {} B frame (bound {bound})", first.bytes);
}

/// **Runs that ink nothing are bounded too** — M95/T95.25 (R-i-shell-3,
/// `docs/results-costs-m95d.md`). The store emptied itself by its
/// *placements* alone, and a whitespace-only run places none: its text and
/// its key were kept and never counted, so distinct blank runs grew the
/// store without limit. Two arms, one run a frame: letters (the store doing
/// what it was built for) and distinct whitespace runs.
#[cfg(feature = "fonts")]
#[test]
fn kept_runs_that_ink_nothing_are_bounded() {
    use fulgurite_shell::text::FontStack;

    const FRAMES: usize = 4000;
    let stack = FontStack::from_bytes(face(), None).expect("the pinned face parses");
    let _one = one();
    let draw = |c: &mut Canvas, s: &str| {
        let mut l = DisplayList::new();
        l.text([0.0, 0.0, 200.0, 50.0], s, 14.0, Color(0, 0, 0, 255));
        c.render_within(&l, [0.0, 0.0, 200.0, 50.0]);
    };
    // Distinct for every k below FRAMES: 1..=200 spaces, then that many
    // no-break spaces after them.
    let spaces = |k: usize| " ".repeat(k % 200 + 1) + &"\u{a0}".repeat(k / 200);
    let arm = |text: &dyn Fn(usize) -> String| {
        let mut c = Canvas::with_font(200, 50, &stack);
        let mut peak = 0usize;
        for k in 0..FRAMES {
            draw(&mut c, &text(k));
            peak = peak.max(c.kept_run_stats().bytes);
        }
        (peak, c.kept_run_stats())
    };
    let (letters_peak, letters) = arm(&|k| format!("v{k}"));
    let (spaces_peak, blank) = arm(&spaces);
    // The largest frame's need: the longest run, kept alone.
    let need = (0..FRAMES).max_by_key(|&k| spaces(k).len()).map_or(0, |k| {
        let mut c = Canvas::with_font(200, 50, &stack);
        draw(&mut c, &spaces(k));
        c.kept_run_stats().bytes
    });
    let bound = 2 * letters_peak.max(need * 3 / 2);
    println!(
        "kept runs over {FRAMES} frames: letters peak {letters_peak} B, {} resets; spaces peak {spaces_peak} B, {} resets, largest frame {need} B (bound {bound})",
        letters.resets, blank.resets
    );
    assert!(letters.resets >= 1, "setup: the letters arm never emptied the store ({letters:?})");
    assert_eq!(blank.misses, FRAMES as u64, "setup: a spaces frame was not a distinct run ({blank:?})");
    assert!(spaces_peak <= bound, "runs that ink nothing kept {spaces_peak} B (bound {bound}, letters {letters_peak} B, largest frame {need} B)");
}

/// One frame drawing more distinct glyphs than the glyph cache's default
/// 4,096 entries: the pinned face's printable ASCII at 49 sizes, 12 to
/// 60 px, each size on rows of its own.
#[cfg(feature = "fonts")]
fn many_glyphs(w: u32, h: u32) -> DisplayList {
    let ascii: String = (' '..='~').collect();
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, w as f32, h as f32], GROUND);
    let mut y = 0.0f32;
    for px in 12..=60 {
        let px = px as f32;
        for chunk in ascii.as_bytes().chunks(24) {
            let s = core::str::from_utf8(chunk).expect("ascii");
            l.text([0.0, y, w as f32, y + px * 1.4], s, px, Color(20, 20, 30, 255));
            y += px * 1.4;
        }
    }
    l
}

/// **The glyph cache's capacity is the consumer's** — M92/T92.71
/// (R-g-text-7). It was 4,096 entries and 2 MiB, private constants: a
/// frame needing more emptied the cache mid-frame, every frame, and the
/// warm frame rasterised again, while the glyphs the bands then drew
/// straight from the painter were counted nowhere (`uncached` counts only
/// a glyph too large to keep). The reset-everything policy stays (a
/// recorded decision, `docs/plan-raster-allocation.md` §2.1); what is new
/// is that the bands' fallbacks are counted, `fallbacks`, and that a
/// canvas can be given room: with it, the warm frame rasterises nothing.
#[cfg(feature = "fonts")]
#[test]
fn a_frame_over_the_glyph_cache_is_counted_and_a_larger_cache_holds_it() {
    use fulgurite_shell::text::FontStack;
    let (w, h) = (1600u32, 32_000u32);
    let frame = many_glyphs(w, h);
    let stack = FontStack::from_bytes(face(), None).expect("the pinned face parses");
    let _one = one();
    let twice = |c: &mut Canvas| {
        fulgurite::Renderer::render_scene(c, fulgurite::Scene::whole(&frame, w, h));
        let cold = c.glyph_cache_stats();
        fulgurite::Renderer::render_scene(c, fulgurite::Scene::whole(&frame, w, h));
        let warm = c.glyph_cache_stats();
        (cold, warm)
    };
    let mut small = Canvas::with_font(w, h, &stack);
    let (cold, warm) = twice(&mut small);
    println!(
        "default cache: cold frame {} kept, {} resets, {} band fallbacks; warm frame +{} rasterised, +{} resets, +{} band fallbacks",
        cold.misses,
        cold.resets,
        cold.fallbacks,
        warm.misses - cold.misses,
        warm.resets - cold.resets,
        warm.fallbacks - cold.fallbacks
    );
    assert!(cold.misses > 4096, "setup: the frame drew {} distinct glyphs, not more than the default cache holds", cold.misses);
    assert!(warm.resets > cold.resets, "setup: the warm frame did not empty the default cache");
    assert!(warm.fallbacks > cold.fallbacks, "the bands drew glyphs the cache lost and nothing counted them");

    let mut large = Canvas::with_font(w, h, &stack);
    large.set_glyph_capacity(16_384, 32 << 20);
    let (cold, warm) = twice(&mut large);
    println!(
        "16,384 entries, 32 MiB: warm frame +{} rasterised (bound 0), +{} resets (bound 0), +{} band fallbacks (bound 0)",
        warm.misses - cold.misses,
        warm.resets - cold.resets,
        warm.fallbacks - cold.fallbacks
    );
    assert_eq!(
        (warm.misses - cold.misses, warm.resets - cold.resets, warm.fallbacks),
        (0, 0, 0),
        "a cache given room for the frame still lost glyphs"
    );
}

/// **The kept-run store comes back down after one large frame** —
/// M97/T97.30 (R-k-shell-4, Q7, `docs/results-costs-m97d.md`). The bound
/// was half as much again as the most one raster had *ever* read, so one
/// frame of a 200,000-character run kept 5 MB of runs, and the buffers
/// under them, for the canvas's life under a screen of small labels. Two
/// canvases draw the same 1,500 frames of 50 labels (one changing), the
/// second after one large frame: over the last 500, the second's peak
/// bytes, and the capacity its buffers keep at the end, are at most twice
/// the first's.
#[cfg(feature = "fonts")]
#[test]
fn the_kept_runs_come_back_down_after_one_large_frame() {
    use fulgurite_shell::text::FontStack;

    let stack = FontStack::from_bytes(face(), None).expect("the pinned face parses");
    let _one = one();
    let (w, h) = (320u32, 600u32);
    let whole = [0.0, 0.0, w as f32, h as f32];
    let labels = |count: u32| {
        let mut l = DisplayList::new();
        for k in 0..50u32 {
            let y = 2.0 + k as f32 * 11.5;
            let text = if k == 49 { format!("count {count}") } else { format!("label {k}") };
            l.text([4.0, y, 300.0, y + 11.0], &text, 10.0, Color(0, 0, 0, 255));
        }
        l
    };
    let arm = |spike: bool| {
        let mut c = Canvas::with_font(w, h, &stack);
        c.render_within(&labels(0), whole);
        if spike {
            let big: String = (0..200_000).map(|i| char::from(b'a' + (i % 26) as u8)).collect();
            let mut l = DisplayList::new();
            l.text(whole, &big, 14.0, Color(0, 0, 0, 255));
            c.render_within(&l, whole);
        }
        let after = c.kept_run_stats();
        let mut peak = 0;
        for f in 1..=1500u32 {
            c.render_within(&labels(f), whole);
            if f > 1000 {
                peak = peak.max(c.kept_run_stats().bytes);
            }
        }
        (after, peak, c.kept_run_stats())
    };
    let (_, plain_peak, plain) = arm(false);
    let (big, peak, end) = arm(true);
    let (bytes_bound, held_bound) = (2 * plain_peak, 2 * plain.held);
    println!(
        "after the large frame: {} B kept, {} B held; over the last 500 of 1,500 label frames: peak {peak} B (bound {bytes_bound}, \
         the same frames with no large one {plain_peak}), held at the end {} B (bound {held_bound}, with no large one {}); \
         resets {} and {}",
        big.bytes, big.held, end.held, plain.held, end.resets, plain.resets
    );
    assert!(big.bytes > 20 * plain_peak, "setup: the large frame kept only {} B", big.bytes);
    assert!(plain.resets >= 1, "setup: the label frames never emptied the store ({plain:?})");
    assert!(peak <= bytes_bound, "1,500 frames after one large frame the store keeps {peak} B (bound {bytes_bound})");
    assert!(end.held <= held_bound, "1,500 frames after one large frame the store's buffers hold {} B (bound {held_bound})", end.held);
}
