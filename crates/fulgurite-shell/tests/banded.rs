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

#[cfg(feature = "truetype")]
#[path = "fonts/pinned.rs"]
mod pinned;

/// The committed face, read once: `render` runs per case, and
/// `pinned::bytes` reads and leaks the file on every call.
#[cfg(feature = "truetype")]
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
    l.shadow([fw * 0.2, fh * 0.1, fw * 0.8, fh * 0.9], 14.0, 18.0);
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
    // `truetype` build silently test the block path twice (M91/T91.1).
    #[cfg(feature = "truetype")]
    let mut c = Canvas::with_font(
        w,
        h,
        fulgurite_shell::text::FontStack::from_bytes(face(), None).expect("the pinned face parses"),
    );
    #[cfg(not(feature = "truetype"))]
    let mut c = Canvas::new(w, h);
    c.clear(GROUND);
    let l = scene(w, h);
    match damage {
        Some(d) => c.render_within(&l, d),
        None => fulgurite::Renderer::render(&mut c, &l, w, h),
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
#[cfg(feature = "truetype")]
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
        let mut c = Canvas::with_font(w, h, f);
        let bands = c.bands_for_list(&l, None);
        let _one = one();
        fulgurite::Renderer::render(&mut c, &l, w, h);
        let before = text_counters();
        fulgurite::Renderer::render(&mut c, &l, w, h);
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

/// **A run that did not change is placed again by every raster that meets
/// it** — M92/T92.14, the count half of R-g-raster-5's arm
/// (`benches --bin reshape` has the times and the ceiling;
/// `docs/results-text.md`, "how often text is re-shaped").
///
/// One list, rastered region by region as a present does, twice over: the
/// second pass is the next frame of a screen on which nothing moved. The
/// count is runs placed per raster against the runs meeting that raster's
/// region, by the canvas's own cull (the bare rect against the clip).
/// **1.00 is the baseline, and the bound**: a run is placed once per
/// raster it meets, never more. A design that carries placements from
/// layout to paint reads 0.00 on the second pass, which is the gate
/// T92.15's prototype is judged by; nothing keeps them today.
#[cfg(feature = "truetype")]
#[test]
fn an_unchanged_run_is_placed_once_per_raster_that_meets_it() {
    use fulgurite_shell::text::{text_counters, FontStack};

    let (w, h) = (1280u32, 800u32);
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, w as f32, h as f32], GROUND);
    for col in 0..4 {
        let x = 16.0 + col as f32 * 300.0;
        let mut y = 8.0;
        while y + 20.0 < h as f32 {
            l.text([x, y, x + 284.0, y + 20.0], &format!("col {col}: the quick brown fox"), 14.0, Color(20, 20, 30, 255));
            y += 22.0;
        }
    }
    let regions: [[f32; 4]; 4] =
        [[20.0, 20.0, 260.0, 120.0], [340.0, 300.0, 600.0, 380.0], [640.0, 500.0, 900.0, 640.0], [940.0, 100.0, 1260.0, 300.0]];
    let meeting = |r: [f32; 4]| {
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
    let f = FontStack::from_bytes(face(), None).expect("the pinned face parses");
    let mut c = Canvas::with_font(w, h, f);
    let _one = one();
    fulgurite::Renderer::render(&mut c, &l, w, h);
    for pass in ["first frame", "next frame, nothing changed"] {
        for r in regions {
            let want = meeting(r);
            assert!(want > 0, "setup: no run meets the region {r:?}");
            let before = text_counters();
            c.render_within(&l, r);
            let after = text_counters();
            let (shaped, drawn) = (after.shaped - before.shaped, after.drawn - before.drawn);
            assert!(drawn > 0, "setup: the raster of {r:?} drew no glyph");
            println!(
                "reshape [{pass}] region {r:?}: {shaped} runs placed for {want} meeting it = {:.2} per run per raster (bound 1.00)",
                shaped as f64 / want as f64
            );
            // The baseline, stated: nothing is kept today, so the count is
            // exactly the runs meeting the region, on every pass.
            assert_eq!(shaped, want, "{pass} {r:?}: {shaped} runs placed where {want} meet the region (bound 1.00 per run)");
        }
    }
}
