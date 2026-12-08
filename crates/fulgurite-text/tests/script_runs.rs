//! **A run is shaped as its own script** — M99/T99.10
//! (`docs/plan-review-fixes-a78486f0.md`, R-n-text-3).
//!
//! Runs split on direction and face, and rustybuzz guessed the script
//! from a run's first letter, so in one face covering two scripts the
//! second was shaped with the first's shaper: "Hi किस्त" kept its i-matra
//! after ka and a bare virama, "ש سلام" its Arabic in isolated forms.
//!
//! **The fixture a stack cannot be** (rule 16): on the system stack each
//! script has its own face, and a face change already splits the run. So
//! one face covering several scripts: the pinned DejaVu Sans, and Noto
//! Sans Devanagari under `FULGURITE_REQUIRE_FONTS=1`, which maps no Latin
//! letter on the reference machine but is still handed Latin text ("Hi"
//! is a script-A word there, drawn as `.notdef`).
//!
//! **Words from the shaper** (rule 4): for each script the face covers
//! (`unicode-script` over its character map), two-character words, a
//! letter then any character of that script; a word is **complex** when
//! shaping it alone gives glyphs other than its characters' own (it joins,
//! reorders or conjoins). Each pair is a word of script A, a space, then a
//! complex word of script B, both one direction; its glyph ids must equal
//! each word shaped alone, in visual order (B first in a right-to-left
//! line). The setup floor is R8's two pairs among the red at the base:
//! Hebrew then Arabic in DejaVu, Latin then Devanagari in Noto Sans
//! Devanagari; the count of red pairs at the base is printed by the fix's
//! commit.

use fulgurite_text::{FaceSource, Shaper, ShapedRun};
use unicode_bidi::{bidi_class, BidiClass};
use unicode_script::{Script, UnicodeScript};

#[path = "../../fulgurite-shell/tests/fonts/pinned.rs"]
mod pinned;

const PX: f32 = 32.0;
const DEVANAGARI: &str = "/usr/share/fonts/truetype/noto/NotoSansDevanagari-Regular.ttf";

#[derive(Clone, Copy)]
struct One(&'static [u8]);

impl FaceSource for One {
    fn face_for(&self, ch: char, _weight: f32) -> (u8, char) {
        (0, ch)
    }
    fn bytes(&self, face: u8) -> Option<(&'static [u8], u32)> {
        (face == 0).then_some((self.0, 0))
    }
}

fn ids(shaper: &mut Shaper, src: &One, s: &str) -> Vec<u16> {
    let mut out = ShapedRun::new();
    shaper.shape(src, s, PX, 400.0, f32::INFINITY, &mut out);
    out.glyphs.iter().map(|g| g.key.index).collect()
}

/// A letter's direction: `Some(true)` right to left, `Some(false)` left
/// to right, `None` for anything that is not a strong letter.
fn strong(c: char) -> Option<bool> {
    if !c.is_alphabetic() {
        return None;
    }
    match bidi_class(c) {
        BidiClass::L => Some(false),
        BidiClass::R | BidiClass::AL => Some(true),
        _ => None,
    }
}

struct Script1 {
    script: Script,
    rtl: bool,
    /// A plain word of the script (two of its letters).
    plain: String,
    /// Its complex two-character words.
    complex: Vec<String>,
}

/// Every script `bytes` covers with at least two letters, its words.
fn scripts(bytes: &'static [u8], shaper: &mut Shaper) -> Vec<Script1> {
    let face = rustybuzz::Face::from_slice(bytes, 0).expect("the face parses");
    let src = One(bytes);
    let mut by: Vec<(Script, Vec<char>)> = Vec::new();
    for c in (0..0x30000u32).filter_map(char::from_u32) {
        let s = c.script();
        if matches!(s, Script::Common | Script::Inherited | Script::Unknown) || face.glyph_index(c).is_none() {
            continue;
        }
        match by.iter_mut().find(|(t, _)| *t == s) {
            Some((_, v)) => v.push(c),
            None => by.push((s, vec![c])),
        }
    }
    let mut out = Vec::new();
    if !by.iter().any(|(s, _)| *s == Script::Latin) {
        // A script face without Latin (the system's Noto Sans Devanagari)
        // still meets Latin text: its letters draw as `.notdef`, and the
        // run's script must not follow them (R8's "Hi किस्त").
        out.push(Script1 { script: Script::Latin, rtl: false, plain: "Hi".into(), complex: Vec::new() });
    }
    for (script, chars) in by {
        // A letter starts a cluster after a space (UAX #29 joins a
        // spacing mark to the space before it, so a mark is no word start).
        let starts = |c: char| fulgurite::text::grapheme_end(&format!(" {c}"), 0) == 1;
        let letters: Vec<char> = chars.iter().copied().filter(|&c| strong(c).is_some() && starts(c)).take(8).collect();
        if letters.len() < 2 {
            continue;
        }
        let rtl = strong(letters[0]).unwrap();
        let plain: String = letters[..2].iter().collect();
        let mut complex = Vec::new();
        for &a in &letters {
            for &b in chars.iter().take(160) {
                let w: String = [a, b].iter().collect();
                let own: Vec<u16> = w.chars().map(|c| face.glyph_index(c).map_or(0, |g| g.0)).collect();
                let mut shaped = ids(shaper, &src, &w);
                if rtl {
                    shaped.reverse();
                }
                if shaped != own && complex.len() < 64 {
                    complex.push(w);
                }
            }
        }
        out.push(Script1 { script, rtl, plain, complex });
    }
    out
}

/// The red pairs of `bytes`, and how many were tried.
fn sweep(name: &str, bytes: &'static [u8]) -> (Vec<String>, usize) {
    let mut shaper = Shaper::new();
    let src = One(bytes);
    let all = scripts(bytes, &mut shaper);
    let space = ids(&mut shaper, &src, " ");
    let (mut red, mut tried) = (Vec::new(), 0usize);
    for a in &all {
        for b in all.iter().filter(|b| b.script != a.script && b.rtl == a.rtl) {
            for w in &b.complex {
                tried += 1;
                let text = format!("{} {w}", a.plain);
                let got = ids(&mut shaper, &src, &text);
                let (first, second) = (ids(&mut shaper, &src, &a.plain), ids(&mut shaper, &src, w));
                let want: Vec<u16> = if a.rtl {
                    second.iter().chain(&space).chain(&first).copied().collect()
                } else {
                    first.iter().chain(&space).chain(&second).copied().collect()
                };
                if got != want {
                    red.push(format!("{name}: {:?} then {:?} {text:?}: {got:?}, want {want:?}", a.script, b.script));
                }
            }
        }
    }
    let complex: usize = all.iter().map(|s| s.complex.len()).sum();
    println!(
        "script-runs: {name}: {} scripts, {complex} complex words, {tried} same-direction pairs, {} wrong (bound 0){}",
        all.len(),
        red.len(),
        if red.is_empty() { String::new() } else { format!(": {:?}", &red[..red.len().min(6)]) }
    );
    (red, tried)
}

#[test]
fn every_pair_of_scripts_in_one_face_shapes_each_as_its_own() {
    let mut red = Vec::new();
    let (r, tried) = sweep("DejaVu Sans", pinned::bytes());
    assert!(tried >= 100, "setup: only {tried} DejaVu pairs");
    red.extend(r);
    let required = std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() == Ok("1");
    match std::fs::read(DEVANAGARI) {
        Ok(b) => {
            let (r, tried) = sweep("Noto Sans Devanagari", Box::leak(b.into_boxed_slice()));
            assert!(tried >= 10, "setup: only {tried} Noto Sans Devanagari pairs");
            red.extend(r);
        }
        Err(e) => {
            assert!(!required, "FULGURITE_REQUIRE_FONTS=1 but {DEVANAGARI}: {e}");
            println!("script-runs: {DEVANAGARI} missing; its leg skipped");
        }
    }
    assert!(red.is_empty(), "{} pairs shaped as another script, first {:?}", red.len(), &red[..red.len().min(12)]);
}

#[test]
fn r8s_pairs_shape_as_their_own_scripts() {
    let mut shaper = Shaper::new();
    let dejavu = One(pinned::bytes());
    let arabic = ids(&mut shaper, &dejavu, "\u{633}\u{644}\u{627}\u{645}");
    let mixed = ids(&mut shaper, &dejavu, "\u{5e9} \u{633}\u{644}\u{627}\u{645}");
    println!("script-runs: DejaVu, salaam alone {arabic:?}, after shin and a space {mixed:?}");
    let mut wrong = Vec::new();
    if !mixed.starts_with(&arabic) {
        wrong.push(format!("DejaVu: salaam after shin {mixed:?}, alone {arabic:?}"));
    }
    let required = std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() == Ok("1");
    match std::fs::read(DEVANAGARI) {
        Ok(b) => {
            let deva = One(Box::leak(b.into_boxed_slice()));
            let kist = ids(&mut shaper, &deva, "\u{915}\u{93f}\u{938}\u{94d}\u{924}");
            let mixed = ids(&mut shaper, &deva, "Hi \u{915}\u{93f}\u{938}\u{94d}\u{924}");
            println!("script-runs: Noto Sans Devanagari, kist alone {kist:?}, after \"Hi \" {mixed:?}");
            if !mixed.ends_with(&kist) {
                wrong.push(format!("Noto Sans Devanagari: kist after Hi {mixed:?}, alone {kist:?}"));
            }
            // A run that starts with Common characters takes the first
            // real script it meets, and still splits at the next.
            let led = ids(&mut shaper, &deva, "(Hi) \u{915}\u{93f}\u{938}\u{94d}\u{924}");
            println!("script-runs: Noto Sans Devanagari, kist after \"(Hi) \" {led:?}");
            if !led.ends_with(&kist) {
                wrong.push(format!("Noto Sans Devanagari: kist after (Hi) {led:?}, alone {kist:?}"));
            }
        }
        Err(e) => assert!(!required, "FULGURITE_REQUIRE_FONTS=1 but {DEVANAGARI}: {e}"),
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
