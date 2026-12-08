//! **A default-ignorable character draws nothing and takes no width** —
//! M99/T99.11 (`docs/plan-review-fixes-a78486f0.md`, R-n-text-4, the
//! owner's Q3).
//!
//! The domain is the UCD's own `Default_Ignorable_Code_Point` set, read
//! here from the pinned file core's table is generated from
//! (`crates/fulgurite/ucd/`), not from the predicate under test: a member
//! the predicate drops is still tried, and names itself (4,174 in Unicode
//! 17.0.0). Each goes between `a` and `b`, and the
//! run must place exactly the glyphs `ab` places (face, glyph, phase, x, y,
//! size) and measure exactly as wide:
//!
//! - **Basic**, the default mode: fontdue's layout;
//! - **Complex, shaped**: `a`, the character, `b`, then a Thai letter on
//!   both sides, so every string goes through the shaper (a string with
//!   nothing to shape keeps fontdue's layout under Complex, and a string
//!   holding an ignorable the no-shaping list does not name would compare
//!   the shaper with fontdue, which is R-n-text-6's difference, not this);
//!   A bidi formatting character (an override, an embedding, an isolate)
//!   may reorder what follows it, which is its job: for those the glyphs
//!   are compared as a set beside the width;
//! - **Complex, unshaped**: the characters whose string takes fontdue's
//!   layout under Complex (the soft hyphen, the word joiner block), alone.
//!
//! On the pinned DejaVu stack and the system's (under
//! `FULGURITE_REQUIRE_FONTS=1` a missing system face fails rather than
//! skips). **Core's own measurers are outside the domain** (Q3): `BakedFace`
//! and `BlockMetrics` are a firmware path whose faces carry none of these.

/// The pinned UCD file's `Default_Ignorable_Code_Point` set.
fn domain() -> Vec<char> {
    let path = format!("{}/../fulgurite/ucd/DerivedCoreProperties-17.0.0-extract.txt", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let mut f = line.split(';').map(str::trim);
        let (Some(span), Some("Default_Ignorable_Code_Point")) = (f.next(), f.next()) else { continue };
        let (lo, hi) = span.split_once("..").unwrap_or((span, span));
        let (lo, hi) = (u32::from_str_radix(lo, 16).unwrap(), u32::from_str_radix(hi, 16).unwrap());
        out.extend((lo..=hi).filter_map(char::from_u32));
    }
    out
}
use fulgurite_shell::fonts::Shaping;
use fulgurite_shell::text::{needs_shaping, FontStack};

#[path = "fonts/pinned.rs"]
mod pinned;

const PX: f32 = 32.0;
const SHAPE: &str = "\u{e01}";

/// What a run places: every glyph's identity and box, and its width.
fn placed(stack: &FontStack, s: &str) -> (Vec<Glyph>, f32) {
    let (p, size) = stack.place_run(s, PX, 400.0, f32::INFINITY);
    let p = p
        .iter()
        .map(|p| (p.key.index, p.key.face, p.key.phase, (p.x * 64.0) as i32, (p.y * 64.0) as i32, p.w, p.h))
        .collect();
    (p, size.w)
}

/// Every ignorable code point that, between `a` and `b`, does not place
/// what `ab` places; and how many were tried.
fn sweep(stack: &FontStack, domain: &[char], suffix: &str, only_unshaped: bool) -> (Vec<String>, usize) {
    let want = placed(stack, &format!("ab{suffix}"));
    let mut wrong = Vec::new();
    let mut tried = 0;
    for &c in domain {
        let s = format!("a{c}b{suffix}");
        if only_unshaped && needs_shaping(&s) {
            continue;
        }
        tried += 1;
        let got = placed(stack, &s);
        // A bidi control may reorder what follows it (an override turns
        // `b` and the Thai letter right to left): for those the glyphs are
        // compared as a set, and the width, not where each landed.
        let same = got == want || (bidi_control(c) && got.1 == want.1 && sorted(&got.0) == sorted(&want.0));
        if !same {
            let ink = got.0.len() as i64 - want.0.len() as i64;
            wrong.push(format!("U+{:04X} (glyphs {ink:+}, width {:+})", c as u32, got.1 - want.1));
        }
    }
    (wrong, tried)
}

type Glyph = (u16, u8, u8, i32, i32, u32, u32);

/// The glyphs by identity and size, without their x.
fn sorted(g: &[Glyph]) -> Vec<(u16, u8, u8, i32, u32, u32)> {
    let mut v: Vec<_> = g.iter().map(|&(i, f, p, _, y, w, h)| (i, f, p, y, w, h)).collect();
    v.sort_unstable();
    v
}

/// A bidi formatting character or mark: it may change the order of what
/// follows it, which is its job.
fn bidi_control(c: char) -> bool {
    use unicode_bidi::BidiClass::*;
    matches!(unicode_bidi::bidi_class(c), LRE | RLE | LRO | RLO | PDF | LRI | RLI | FSI | PDI)
}

/// A named stack, built fresh for each leg.
type Stack = (&'static str, Box<dyn Fn() -> FontStack>);

fn stacks() -> Vec<Stack> {
    let mut out: Vec<Stack> =
        vec![("dejavu", Box::new(|| FontStack::from_static(pinned::bytes(), None).expect("the pinned face parses")))];
    match FontStack::system() {
        Some(_) => out.push(("system", Box::new(|| FontStack::system().expect("found once")))),
        None => {
            assert!(std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() != Ok("1"), "FULGURITE_REQUIRE_FONTS=1 but no system face");
            println!("default-ignorable: no system face; the system legs are skipped");
        }
    }
    out
}

#[test]
fn every_default_ignorable_places_nothing_and_takes_no_width() {
    let domain = domain();
    assert!(domain.len() >= 4000, "setup: the UCD file's property holds only {} code points", domain.len());
    let mut failed = Vec::new();
    for (name, make) in stacks() {
        let legs: [(&str, Shaping, &str, bool); 3] = [
            ("basic", Shaping::Basic, "", false),
            ("complex shaped", Shaping::Complex, SHAPE, false),
            ("complex unshaped", Shaping::Complex, "", true),
        ];
        for (leg, mode, suffix, only_unshaped) in legs {
            let stack = make().with_shaping(mode);
            let (wrong, tried) = sweep(&stack, &domain, suffix, only_unshaped);
            println!(
                "default-ignorable [{name}, {leg}]: {tried} code points between a and b at {PX} px, {} mismatches (bound 0){}",
                wrong.len(),
                if wrong.is_empty() { String::new() } else { format!(": {:?}", &wrong[..wrong.len().min(16)]) }
            );
            assert!(tried > 0, "setup: the {name} {leg} leg tried nothing");
            if !wrong.is_empty() {
                failed.push(format!("{name}, {leg}: {} mismatches, first {:?}", wrong.len(), &wrong[..wrong.len().min(8)]));
            }
        }
    }
    println!("default-ignorable: domain {} code points from the UCD file (floor 4000)", domain.len());
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
