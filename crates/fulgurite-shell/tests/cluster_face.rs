//! **A grapheme cluster is shaped in one face, and no caret stop falls
//! inside one** — M99/T99.9 (`docs/plan-review-fixes-a78486f0.md`,
//! R-n-text-2).
//!
//! The stack's faces are chosen per character, so a joiner the primary
//! face maps went to the primary inside a Devanagari or Arabic word, and
//! the shaper never saw the sequence: र्‍य lost its eyelash ra, क्‍ष its
//! half form, lam-ZWJ its initial form, and every face change was a caret
//! stop. The rule now: **(a)** a cluster takes the first face in stack order
//! that maps every character of it; **(b)** where none does (A, then the
//! enclosing circle U+20DD from a symbol face), it is still drawn from two
//! faces, but its caret stops are its own boundaries.
//!
//! **The fixture a pinned face cannot be** (rule 16): one face never
//! changes face inside a word. So an explicit multi-face stack, Noto Sans
//! and the reference machine's fallbacks, under `FULGURITE_REQUIRE_FONTS=1`
//! (a missing face fails rather than skips), its faces printed; and as
//! setup, R8's three strings split across faces per character (a floor of
//! three, printed).
//!
//! **Members, from an independent rule** (rule 4): every scalar value that
//! does not start a new grapheme after a base, **by `unicode-segmentation`**
//! (not core's `grapheme_end`), after a base of each script the stack
//! covers. For each: where a face maps the whole cluster, the shaper's
//! glyphs over the stack equal that face's alone; in every case, under
//! Complex, its clusters are the string's two ends and nothing between.
//! Basic reports a caret stop per character by design (fontdue's layout),
//! and is held to the face rule through `prepare`: every character of a
//! cluster a face maps is placed from that face.

use fulgurite_shell::fonts::Shaping;
use fulgurite_shell::text::FontStack;
use fulgurite_text::{FaceSource, ShapedRun, Shaper};
use unicode_segmentation::UnicodeSegmentation;

const PRIMARY: &str = "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf";

/// The reference machine's script and symbol fallbacks, in the order
/// `FontStack::system` tries them (`tests/font_coverage.rs` names the
/// same files; the two it lists that the machine lacks are left out).
const FALLBACKS: &[(&str, u32)] = &[
    ("/usr/share/fonts/truetype/noto/NotoSansHebrew-Regular.ttf", 0),
    ("/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf", 0),
    ("/usr/share/fonts/truetype/noto/NotoSansDevanagari-Regular.ttf", 0),
    ("/usr/share/fonts/truetype/noto/NotoSansThai-Regular.ttf", 0),
    ("/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf", 0),
    ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 0),
    ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 2),
    ("/usr/share/fonts/truetype/noto/NotoSansSymbols-Regular.ttf", 0),
    ("/usr/share/fonts/truetype/noto/NotoSansSymbols2-Regular.ttf", 0),
    ("/usr/share/fonts/truetype/noto/NotoSansMath-Regular.ttf", 0),
];

const PX: f32 = 32.0;

/// One face's bytes and index, as a single-face source.
#[derive(Clone, Copy)]
struct One(&'static [u8], u32);

impl FaceSource for One {
    fn face_for(&self, ch: char, _weight: f32) -> (u8, char) {
        (0, ch)
    }
    fn bytes(&self, face: u8) -> Option<(&'static [u8], u32)> {
        (face == 0).then_some((self.0, self.1))
    }
}

/// The stack's faces in stack order, as (stack face id, bytes, index):
/// the primary is 0, fallback k is 2 + k. `None` when a face is missing.
fn faces() -> Option<Vec<(u8, &'static [u8], u32)>> {
    let read = |p: &str| std::fs::read(p).ok().map(|b| &*Box::leak(b.into_boxed_slice()));
    let mut out = vec![(0u8, read(PRIMARY)?, 0u32)];
    for (k, &(p, i)) in FALLBACKS.iter().enumerate() {
        if let Some(b) = read(p) {
            out.push((2 + k as u8, b, i));
        }
    }
    Some(out)
}

/// Whether the face maps `c`, as the stack asks: whitespace and
/// default-ignorable characters need no glyph.
fn maps(face: &ttf_parser::Face<'_>, c: char) -> bool {
    c.is_whitespace() || fulgurite::text::default_ignorable(c) || face.glyph_index(c).is_some()
}

struct Fixture {
    stack: FontStack,
    basic: FontStack,
    faces: Vec<(u8, &'static [u8], u32)>,
    parsed: Vec<ttf_parser::Face<'static>>,
}

fn fixture() -> Option<Fixture> {
    let required = std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() == Ok("1");
    let Some(faces) = faces().filter(|f| f.len() == FALLBACKS.len() + 1) else {
        assert!(!required, "FULGURITE_REQUIRE_FONTS=1 but a face of the multi-face stack is missing");
        println!("cluster-face: a face of the multi-face stack is missing; skipped");
        return None;
    };
    let stack = FontStack::from_files(PRIMARY, None).expect("the primary parses").with_fallbacks(FALLBACKS).with_shaping(Shaping::Complex);
    let basic = FontStack::from_files(PRIMARY, None).expect("the primary parses").with_fallbacks(FALLBACKS);
    let parsed = faces.iter().map(|&(_, b, i)| ttf_parser::Face::parse(b, i).expect("a stack face parses")).collect();
    println!("cluster-face: stack {PRIMARY} + {} fallbacks", faces.len() - 1);
    Some(Fixture { stack, basic, faces, parsed })
}

impl Fixture {
    /// The first face in stack order that maps every character of `s`.
    fn whole(&self, s: &str) -> Option<usize> {
        self.parsed.iter().position(|f| s.chars().all(|c| maps(f, c)))
    }

    /// The shaper's run of `s` over the stack.
    fn shaped(&self, s: &str) -> ShapedRun {
        let mut out = ShapedRun::new();
        Shaper::new().shape(&self.stack, s, PX, 400.0, f32::INFINITY, &mut out);
        out
    }

    /// `s` shaped by face `k` alone: its glyph ids, in visual order.
    fn alone(&self, k: usize, s: &str) -> Vec<u16> {
        let (_, b, i) = self.faces[k];
        let mut out = ShapedRun::new();
        Shaper::new().shape(&One(b, i), s, PX, 400.0, f32::INFINITY, &mut out);
        out.glyphs.iter().map(|g| g.key.index).collect()
    }

    /// What is wrong with `s` under Basic: a glyph placed from another
    /// face than the one that maps the whole cluster.
    fn judge_basic(&self, s: &str) -> Option<String> {
        let id = self.faces[self.whole(s)?].0;
        let (placed, _) = self.basic.place_run(s, PX, 400.0, f32::INFINITY);
        let faces: Vec<u8> = placed.iter().map(|p| p.key.face).collect();
        faces.iter().any(|&f| f != id).then(|| format!("Basic placed from faces {faces:?}, want {id}"))
    }

    /// What is wrong with `s`, one grapheme by `unicode-segmentation`.
    fn judge(&self, s: &str) -> Option<String> {
        let run = self.shaped(s);
        let inside: Vec<u32> = run.clusters.iter().map(|c| c.byte).filter(|&b| b > 0 && (b as usize) < s.len()).collect();
        if !inside.is_empty() {
            return Some(format!("caret stops inside the cluster at {inside:?}"));
        }
        let k = self.whole(s)?;
        let id = self.faces[k].0;
        let got: Vec<(u8, u16)> = run.glyphs.iter().map(|g| (g.key.face, g.key.index)).collect();
        let want: Vec<(u8, u16)> = self.alone(k, s).into_iter().map(|g| (id, g)).collect();
        (got != want).then(|| format!("glyphs {got:?}, want face {id} alone {want:?}"))
    }
}

fn code(s: &str) -> String {
    s.chars().map(|c| format!("U+{:04X}", c as u32)).collect::<Vec<_>>().join(" ")
}

#[test]
fn r8s_strings_are_one_cluster_in_one_face() {
    let Some(fx) = fixture() else { return };
    let named = [
        ("ra virama ZWJ ya", "\u{930}\u{94d}\u{200d}\u{92f}"),
        ("ka virama ZWJ ssa", "\u{915}\u{94d}\u{200d}\u{937}"),
        ("lam ZWJ", "\u{644}\u{200d}"),
        ("A, enclosing circle", "A\u{20dd}"),
    ];
    let mut split = 0;
    let mut wrong = Vec::new();
    for (name, s) in named {
        assert_eq!(s.graphemes(true).count(), 1, "setup: {name} is not one grapheme by the oracle");
        let per_char: Vec<Option<usize>> = s.chars().map(|c| fx.stack.face_of(c, 400.0)).collect();
        let splits = per_char.windows(2).any(|w| w[0] != w[1]);
        split += usize::from(splits && name != "A, enclosing circle");
        let run = fx.shaped(s);
        let got: Vec<(u8, u16)> = run.glyphs.iter().map(|g| (g.key.face, g.key.index)).collect();
        let carets: Vec<u32> = run.clusters.iter().map(|c| c.byte).collect();
        println!("cluster-face: {name} ({}): faces per character {per_char:?}, glyphs {got:?}, carets {carets:?}", code(s));
        for w in [fx.judge(s), fx.judge_basic(s)].into_iter().flatten() {
            wrong.push(format!("{name}: {w}"));
        }
    }
    println!("cluster-face: R8's strings split across faces per character: {split} (floor 3)");
    assert!(split >= 3, "setup: only {split} of R8's three strings split across faces per character");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_extending_character_after_a_base_is_one_cluster_in_one_face() {
    let Some(fx) = fixture() else { return };
    let bases = ['a', '\u{3b1}', '\u{434}', '\u{5e9}', '\u{644}', '\u{915}', '\u{e01}', '\u{4e2d}', '\u{ac00}'];
    let mut wrong = Vec::new();
    let (mut members, mut whole) = (0usize, 0usize);
    let mut s = String::new();
    for &b in &bases {
        for c in (0..=0x10FFFFu32).filter_map(char::from_u32) {
            s.clear();
            s.push(b);
            s.push(c);
            if s.graphemes(true).count() != 1 {
                continue;
            }
            members += 1;
            whole += usize::from(fx.whole(&s).is_some());
            for w in [fx.judge(&s), fx.judge_basic(&s)].into_iter().flatten() {
                wrong.push(format!("{} after {}: {w}", code(&s[b.len_utf8()..]), code(&s[..b.len_utf8()])));
            }
        }
    }
    println!(
        "cluster-face: {} bases, {members} two-character clusters by unicode-segmentation (floor 5000), {whole} with a face that maps the whole, {} wrong (bound 0){}",
        bases.len(),
        wrong.len(),
        if wrong.is_empty() { String::new() } else { format!(": {:?}", &wrong[..wrong.len().min(12)]) }
    );
    assert!(members >= 5000, "setup: only {members} members");
    assert!(wrong.is_empty(), "{} clusters wrong, first {:?}", wrong.len(), &wrong[..wrong.len().min(12)]);
}

