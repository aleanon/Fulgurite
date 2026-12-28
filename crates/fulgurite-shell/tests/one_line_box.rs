//! **A one-line run's box follows its pen** — M104/T104.14 (GitHub #18),
//! the owner's reversal of M99/T99.14's Q9 (c) for one-line runs.
//!
//! Under `Shaping::Basic` a run's width was the sum of `ceil(advance)` a
//! glyph, the room fontdue's own wrap gives it, while the carets and the
//! glyphs ride the unrounded pen. A shrink label was wider than its text
//! by up to a pixel a glyph: "Turn off everywhere" at 13 px measured 140
//! with its last caret at 132.08, and "Settings and preferences for
//! everything" 280 against 260.02, so a centred label sat off centre and a
//! row of them drifted. And a run whose pen fitted an offer its ceiled sum
//! did not wrapped onto two lines.
//!
//! Now a run with no hard break whose unrounded pen fits its offer is laid
//! out on one line, and its box is the larger of its pen and its ink,
//! ceiled. A run that wraps keeps the ceiled rule. Measured with the
//! pinned face through `FontMetrics`, carets through `shape`, glyphs
//! through `FontStack::place_run`, the function both backends paint from.
#![cfg(feature = "fonts")]

use fulgurite::cx::{Cluster, GlyphSink, TextMeasure};
use fulgurite_shell::text::{FontMetrics, FontStack};

#[path = "fonts/pinned.rs"]
mod pinned;

const PX: f32 = 13.0;
const W: f32 = 400.0;
const RUNS: &[&str] = &["iiiii", "Turn off everywhere", "Settings and preferences for everything", "Wj, fly"];

struct Carets(Vec<f32>);
impl GlyphSink for Carets {
    fn cluster(&mut self, c: Cluster) {
        self.0.push(c.x);
    }
}

fn metrics() -> FontMetrics {
    FontMetrics::new(FontStack::from_bytes(pinned::bytes(), None).unwrap())
}

/// The last caret (where the pen ends) and the ink's right end, laid out
/// with no limit.
fn pen_and_ink(s: &str) -> (f32, f32) {
    let mut m = metrics();
    let mut c = Carets(Vec::new());
    m.shape(s, PX, W, f32::INFINITY, &mut c);
    let pen = c.0.iter().copied().fold(0.0, f32::max);
    let (pl, _) = FontStack::from_bytes(pinned::bytes(), None).unwrap().place_run(s, PX, W, f32::INFINITY);
    let ink = pl.iter().map(|p| p.x + p.w as f32).fold(0.0, f32::max);
    (pen, ink)
}

/// How many rows the painter puts the run's glyphs on, laid out in `w`.
fn painted_rows(s: &str, w: f32) -> usize {
    let (pl, _) = FontStack::from_bytes(pinned::bytes(), None).unwrap().place_run(s, PX, W, w);
    // Placements come in reading order: a glyph left of the one before
    // it starts a row (glyph bottoms cannot say, a descender moves them).
    pl.windows(2).filter(|p| p[1].x < p[0].x).count() + 1
}

#[test]
fn a_one_line_box_is_its_pen_or_its_ink_ceiled() {
    let mut bad = Vec::new();
    for s in RUNS {
        let (pen, ink) = pen_and_ink(s);
        let want = pen.max(ink).ceil();
        let got = metrics().measure_weighted(s, PX, W, f32::INFINITY).w;
        println!("{s:42} measured {got:6.1}  pen {pen:7.2}  ink end {ink:6.1}  want {want:6.1}");
        if got != want {
            bad.push(format!("{s:?}: measured {got}, its pen and ink end at {want}"));
        }
    }
    assert!(bad.is_empty(), "{} run(s) measured wider than their pen:\n  {}", bad.len(), bad.join("\n  "));
}

/// An offer the pen fits and the ceiled sum does not: one line, and the
/// box is no wider than the offer. Then the painter, handed that box,
/// draws one row (the containment the box exists for).
#[test]
fn a_run_whose_pen_fits_its_offer_stays_on_one_line() {
    let mut checked = 0;
    for s in RUNS {
        let (pen, ink) = pen_and_ink(s);
        let one = metrics().measure_weighted(s, PX, W, f32::INFINITY);
        let offer = pen.max(ink).ceil();
        let got = metrics().measure_weighted(s, PX, W, offer);
        let rows = painted_rows(s, got.w);
        println!("{s:42} offer {offer:6.1}: box {:6.1} x {:5.1} (one line {:5.1}), painted rows {rows}", got.w, got.h, one.h);
        assert_eq!(got.h, one.h, "{s:?} wrapped at an offer its pen fits ({offer})");
        assert!(got.w <= offer, "{s:?}: box {} wider than its offer {offer}", got.w);
        assert_eq!(rows, 1, "{s:?}: the painter wrapped it inside its own box ({})", got.w);
        checked += 1;
    }
    assert_eq!(checked, RUNS.len());
}

/// The other direction: a run that does not fit still wraps, keeps the
/// ceiled rule (its box within the offer), and paints on as many rows as
/// it measured.
#[test]
fn a_run_that_does_not_fit_still_wraps_inside_its_box() {
    let s = "Settings and preferences for everything";
    let (pen, _) = pen_and_ink(s);
    let one = metrics().measure_weighted(s, PX, W, f32::INFINITY);
    for offer in [pen * 0.4, pen * 0.6, pen - 1.0] {
        let got = metrics().measure_weighted(s, PX, W, offer);
        let lines = (got.h / one.h).round() as usize;
        let rows = painted_rows(s, got.w);
        println!("offer {offer:6.1}: box {:6.1} x {:5.1}, {lines} measured lines, {rows} painted rows", got.w, got.h);
        assert!(lines >= 2, "setup: offer {offer} did not wrap the run");
        assert!(got.w <= offer.ceil(), "box {} wider than its offer {offer}", got.w);
        assert_eq!(rows, lines, "painted {rows} rows inside a box measured for {lines}");
    }
}

/// **Rounding enough to pass the walk's own bound** — K104.14's skip
/// (`FontStack::pen_fits`). At 14.47 px the pinned face's `i` advances
/// 4.02 and its ceiled advance is 5, so "i " 125 times has a pen that
/// fits an offer its ceiled sum passes by far more than the bearing
/// slack: the run must still come back on one line, which only the bound's
/// pixel-a-glyph term allows (without it, this run is skipped as "too far
/// over to be rounding" and wraps). The ceiled sum is printed beside the
/// pen and the offer, so the case can be seen to need it.
#[test]
fn a_run_rounding_lost_a_pixel_a_glyph_on_still_fits() {
    const PX: f32 = 14.47;
    let s = "i ".repeat(125);
    let mut m = metrics();
    let mut c = Carets(Vec::new());
    m.shape(&s, PX, W, f32::INFINITY, &mut c);
    let pen = c.0.iter().copied().fold(0.0, f32::max);
    let stack = FontStack::from_bytes(pinned::bytes(), None).unwrap();
    let ceiled: f32 = {
        let mut sum = 0.0;
        for ch in s.chars() {
            let mut one = Carets(Vec::new());
            m.shape(&ch.to_string(), PX, W, f32::INFINITY, &mut one);
            sum += one.0.iter().copied().fold(0.0, f32::max).ceil();
        }
        sum
    };
    let offer = pen.ceil();
    let one = metrics().measure_weighted(&s, PX, W, f32::INFINITY);
    let got = metrics().measure_weighted(&s, PX, W, offer);
    let (pl, _) = stack.place_run(&s, PX, W, got.w);
    let rows = pl.windows(2).filter(|p| p[1].x < p[0].x).count() + 1;
    println!("\"i \" x125 at {PX} px: pen {pen:.2}, ceiled {ceiled}, offer {offer}, box {} x {} (one line {}), painted rows {rows}", got.w, got.h, one.h);
    assert!(ceiled - offer > 2.0 * (4.0 * PX + 1.0), "setup: the ceiled sum ({ceiled}) is not past the offer ({offer}) by more than two lines' bearing slack");
    assert_eq!(got.h, one.h, "a run whose pen fits ({pen} <= {offer}) wrapped");
    assert_eq!(rows, 1, "the painter wrapped it inside its own box");
}
