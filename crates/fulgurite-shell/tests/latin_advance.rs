//! **One advance rule for Latin under both modes** — M99/T99.14
//! (`docs/plan-review-fixes-a78486f0.md`, R-n-text-6, the owner's Q9 as
//! re-ruled 2026-12-09).
//!
//! Under `Shaping::Complex` a string is shaped only if it
//! [`needs_shaping`]; otherwise fontdue lays it out, as under `Basic`. So
//! one typed character (a Hebrew letter, an emoji, U+0301, 。) flipped a
//! whole Latin field between two advance rules: fontdue's pen ceiled every
//! advance and the shaper's did not, and every earlier caret moved, by up
//! to 22 px on R8's pangram. The rule now: **fontdue's path keeps
//! fractional pens for its carets, and places each glyph at the pen
//! rounded to a whole pixel** (`round(pen) + floor(xmin)`, phase 0, the
//! glyph's own 1× bitmap); the box it measures stays ceiled, because
//! fontdue's own wrap advances by `ceil(advance)`.
//!
//! **Both real paths** (rule 15): `Basic` through `FontMetrics::shape` and
//! `FontStack::place_run`, and `Complex` through the same calls on the
//! string with one shaping-triggering character appended. The shaper is
//! told not to kern ([`FontStack::with_kerning`]), since fontdue does not;
//! what kerning adds is printed per string and recorded in
//! `docs/results-text.md` (M99/T99.14) as the known difference.
//!
//! **The domain** (rule 4): every string the widget catalogue paints
//! (`fulgurite-widgets/tests/catalogue`), at the size it paints it, that
//! has nothing to shape, plus R8's pangram, with each of R8's four
//! suffixes. Two claims, each printed beside its bound:
//!
//! - **carets**: at every byte both modes stop at, before the suffix, the
//!   two carets are within 0.5 px (plus 1e-3 for `f32`);
//! - **glyphs**: each of the string's glyphs, where the two modes place
//!   the same glyph ids, lands within 0.5 px of where the shaper puts it,
//!   so a caret on a fractional pen sits on its glyph.
//!
//! On the system stack under `FULGURITE_REQUIRE_FONTS=1` (rule 21; a
//! missing face fails rather than skips), and on the pinned DejaVu face.

use fulgurite::cx::{Cluster, TextMeasure};
use fulgurite::display::Cmd;
use fulgurite::{App as DeriveApp, StaticTree};
use fulgurite_shell::fonts::Shaping;
use fulgurite_shell::text::{needs_shaping, FontMetrics, FontStack};
use fulgurite_shell::Host;

#[path = "fonts/pinned.rs"]
mod pinned;

#[path = "../../fulgurite-widgets/tests/catalogue/mod.rs"]
mod catalogue;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Page {
    #[widget_id("cat")]
    cat: catalogue::Ui,
}

#[derive(DeriveApp, Default)]
struct PageApp {
    #[tree]
    ui: Page,
    #[state]
    st: catalogue::CatApp,
}

/// R8's showing.
const PANGRAM: &str = "The quick brown fox jumps over the lazy dog";
/// R8's four: a space and a Hebrew letter, a space and an emoji, a
/// combining acute, an ideographic full stop.
const SUFFIXES: &[&str] = &[" \u{5d0}", " \u{1f600}", "\u{301}", "\u{3002}"];
/// The rounding bound, plus `f32`'s.
const BOUND: f32 = 0.5 + 1e-3;

/// Every (string, size, weight) the catalogue paints that has nothing to
/// shape, and the pangram at R8's 16 px.
fn domain(stack: &FontStack) -> Vec<(String, f32, f32)> {
    let app = PageApp { ui: Page { cat: catalogue::build() }, ..PageApp::default() };
    let mut h: Host<PageApp> = Host::new(app, 800, 20_000);
    let mut m = FontMetrics::new(stack.clone());
    h.pump_with(&mut m);
    let mut out: Vec<(String, f32, f32)> = vec![(PANGRAM.to_string(), 16.0, 400.0)];
    for c in &h.list.cmds {
        if let Cmd::Text { text, size, weight, .. } = c {
            let s = h.list.str_of(*text);
            if s.trim().is_empty() || needs_shaping(s) || s.contains('\n') {
                continue;
            }
            let k = (s.to_string(), *size, *weight);
            if !out.contains(&k) {
                out.push(k);
            }
        }
    }
    out
}

/// Whether the paragraph's first strong character is left to right
/// (UAX #9's P2), by `unicode-bidi`'s classes.
fn ltr_first(s: &str) -> bool {
    use unicode_bidi::BidiClass::{AL, L, R};
    s.chars().map(unicode_bidi::bidi_class).find(|c| matches!(c, L | R | AL)) == Some(L)
}

fn carets(stack: &FontStack, s: &str, px: f32, weight: f32) -> Vec<Cluster> {
    let mut m = FontMetrics::new(stack.clone());
    let mut sink: Vec<Cluster> = Vec::new();
    m.shape(s, px, weight, f32::INFINITY, &mut sink);
    sink
}

/// What one stack reads: the largest caret and glyph distances, how many
/// of each were compared, and the largest kerning residual with its
/// string.
#[derive(Default, Debug)]
struct Reading {
    caret: (f32, String),
    glyph: (f32, String),
    carets: usize,
    glyphs: usize,
    unmatched: usize,
    kern: (f32, String),
    moved: usize,
}

fn read(name: &str, stack: &FontStack) -> Reading {
    let basic = stack.clone().with_shaping(Shaping::Basic);
    let flat = stack.clone().with_shaping(Shaping::Complex).with_kerning(false);
    let kerned = stack.clone().with_shaping(Shaping::Complex);
    let strings = domain(&basic);
    // Setup (rule 16): the domain is the catalogue's, not a handful.
    println!("latin-advance {name}: {} strings (the pangram and the catalogue's), {} suffixes", strings.len(), SUFFIXES.len());
    assert!(strings.len() >= 40, "{name}: the catalogue painted only {} unshaped strings", strings.len());
    let mut r = Reading::default();
    let mut flipped = 0usize;
    let mut kerned_strings = 0usize;
    for (s, px, weight) in &strings {
        let (px, weight) = (*px, *weight);
        let mut residual = 0.0f32;
        let b = carets(&basic, s, px, weight);
        let (bp, _) = basic.place_run(s, px, weight, f32::INFINITY);
        for t in SUFFIXES {
            let st = format!("{s}{t}");
            assert!(needs_shaping(&st), "{name}: {st:?} is not shaped, so it compares nothing");
            // A right-to-left letter after a string with no strong
            // left-to-right one makes the paragraph right to left, which
            // moves every caret by design ("0:05 / 1:05 א").
            if !ltr_first(&st) {
                flipped += 1;
                continue;
            }
            // Setup: the shaper laid it out (its glyphs are phaseable),
            // not fontdue under Complex.
            let (cp, _) = flat.place_run(&st, px, weight, f32::INFINITY);
            assert!(cp.iter().any(|p| p.key.phase != 0), "{name}: {st:?} was not shaped");
            let c = carets(&flat, &st, px, weight);
            let k = carets(&kerned, &st, px, weight);
            let at = |v: &[Cluster], byte: u32| v.iter().find(|q| q.byte == byte && q.line == 0).map(|q| q.x);
            for q in b.iter().filter(|q| (q.byte as usize) < s.len() && q.line == 0) {
                if let Some(x) = at(&c, q.byte) {
                    r.carets += 1;
                    let d = (x - q.x).abs();
                    if d > r.caret.0 {
                        r.caret = (d, format!("{st:?} at {px} px, byte {}: basic {} shaped {x}", q.byte, q.x));
                    }
                    if d > BOUND {
                        r.moved += 1;
                    }
                }
                if let Some(x) = at(&k, q.byte) {
                    let d = (x - q.x).abs();
                    residual = residual.max(d);
                    if d > r.kern.0 {
                        r.kern = (d, format!("{st:?} at {px} px, byte {}", q.byte));
                    }
                }
            }
            // The string's glyphs: the shaped run's first `bp.len()` inked
            // placements (left to right, the suffix after them). A
            // combining acute composes with the last letter ("Save\u{301}"
            // draws a precomposed é), so that glyph is not the string's.
            let own = bp.len() - usize::from(t.starts_with('\u{301}') && !bp.is_empty());
            let same = cp.len() >= own && bp[..own].iter().zip(&cp).all(|(a, b)| a.key.index == b.key.index && a.key.face == b.key.face);
            if !same {
                r.unmatched += 1;
                continue;
            }
            for (a, z) in bp[..own].iter().zip(&cp) {
                r.glyphs += 1;
                let d = (a.x - z.x).abs();
                if d > r.glyph.0 {
                    r.glyph = (d, format!("{st:?} at {px} px, glyph {}: basic {} shaped {}", a.key.index, a.x, z.x));
                }
            }
        }
        if residual > 0.0 {
            kerned_strings += 1;
            println!("latin-advance {name}: kerning moves a caret of {s:?} at {px} px by up to {residual:.3} px");
        }
    }
    println!("latin-advance {name}: {kerned_strings} of {} strings kerned", strings.len());
    println!("latin-advance {name}: {flipped} string-suffix pairs skipped, a right-to-left paragraph");
    println!(
        "latin-advance {name}: carets {} compared, largest {:.3} px (bound {BOUND}), {} over: {}",
        r.carets, r.caret.0, r.moved, r.caret.1
    );
    println!(
        "latin-advance {name}: glyphs {} compared ({} string-suffix pairs with other glyph ids), largest {:.3} px (bound {BOUND}): {}",
        r.glyphs, r.unmatched, r.glyph.0, r.glyph.1
    );
    println!("latin-advance {name}: kerning's residual, largest {:.3} px: {}", r.kern.0, r.kern.1);
    r
}

fn judge(name: &str, r: &Reading) {
    assert!(r.carets >= 1_000, "{name}: only {} carets compared", r.carets);
    assert!(r.glyphs >= 900, "{name}: only {} glyphs compared", r.glyphs);
    assert!(r.caret.0 <= BOUND, "{name}: a caret moves {} px when a shaped character is appended ({} over the bound): {}", r.caret.0, r.moved, r.caret.1);
    assert!(r.glyph.0 <= BOUND, "{name}: a glyph sits {} px from where the shaper puts it: {}", r.glyph.0, r.glyph.1);
}

#[test]
fn basic_and_unkerned_complex_advance_latin_alike_on_the_pinned_face() {
    // From its file, not its bytes: a `from_bytes` stack has nothing to
    // hand the shaper and keeps fontdue's layout under Complex, so the
    // two legs would compare fontdue with itself.
    pinned::bytes();
    let path = format!("{}/tests/fonts/DejaVuSans.ttf", env!("CARGO_MANIFEST_DIR"));
    let stack = FontStack::from_files(&path, None).expect("the pinned face parses");
    let r = read("pinned", &stack);
    judge("pinned", &r);
}

#[test]
fn basic_and_unkerned_complex_advance_latin_alike_on_the_system_stack() {
    let Some(stack) = FontStack::system() else {
        assert!(std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() != Ok("1"), "FULGURITE_REQUIRE_FONTS=1 but no system face");
        println!("latin-advance: no system face; the system leg is skipped");
        return;
    };
    println!("latin-advance system: {}", fulgurite_shell::fonts::Fonts::describe(&stack));
    let r = read("system", &stack);
    judge("system", &r);
}
