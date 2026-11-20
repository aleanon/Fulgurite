//! **A character the primary face lacks is drawn by a face that has it**
//! — M45/T45.0 item 6, for R10-F12 (`docs/plan-text-correctness.md` §1.2,
//! §2.4).
//!
//! `FontStack::system` took the first candidate pair that loaded, and
//! `prepare` substituted `?` for every character that face lacked — so
//! CJK, Hebrew and Arabic rendered as `?` even where installed faces
//! cover them, and an IME user committing `你好` saw `??`.
//!
//! Needs **system** faces (§0 rule 3): the fallback faces are the
//! machine's, not the repository's. It prints its skip reason when none
//! of the faces below is installed, and fails instead under
//! `FULGURITE_REQUIRE_FONTS=1`, which `just fonts` sets.
#![cfg(feature = "fonts")]

use fulgurite::display::{Color, DisplayList, Renderer, Scene};
use fulgurite::TextMeasure;
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::{FontMetrics, FontStack};

/// Faces that cover each script, any one of which makes the case
/// meaningful on this machine.
const CJK: &[&str] = &[
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
    "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
];
const HEBREW: &[&str] = &[
    "/usr/share/fonts/truetype/noto/NotoSansHebrew-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
];

fn installed(list: &[&str]) -> bool {
    list.iter().any(|p| std::path::Path::new(p).exists())
}

/// The system stack, or the skip (a failure under the requirement).
fn system() -> Option<FontStack> {
    let why = match FontStack::system() {
        None => "no system face at all",
        Some(_) if !installed(CJK) || !installed(HEBREW) => "no CJK or no Hebrew face installed",
        Some(s) => return Some(s),
    };
    assert!(std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() != Ok("1"), "FULGURITE_REQUIRE_FONTS=1 but {why}");
    println!("fonts: fallback skipped -- {why}");
    None
}

/// Canvas pixels of `text` at 24 px, and the glyph ids the painter used.
fn paint(font: &FontStack, text: &str) -> (u64, Vec<u16>, f32) {
    let w = FontMetrics::new(font.clone()).measure(text, 24.0, f32::INFINITY).w;
    let mut list = DisplayList::new();
    list.text_weighted([4.0, 4.0, 4.0 + w, 40.0], text, 24.0, 400.0, Color(0, 0, 0, 255));
    let mut c = Canvas::with_font(200, 48, font);
    c.clear(Color(255, 255, 255, 255));
    c.render_scene(Scene::whole(&list, 200, 48));
    let hash = c.pixels.iter().fold(0xcbf29ce484222325u64, |h, &b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    let (placed, _) = font.place_run(text, 24.0, 400.0, f32::INFINITY);
    (hash, placed.iter().map(|p| p.key.index).collect(), w)
}

#[test]
fn cjk_and_hebrew_are_drawn_from_a_face_that_has_them() {
    let Some(font) = system() else { return };
    let (_, q, _) = paint(&font, "?");
    let q = q[0];
    let mut wrong = 0;
    for (text, tofu) in [("\u{4f60}\u{597d}", "??"), ("\u{5e9}\u{5dc}\u{5d5}\u{5dd}", "????")] {
        let (h, ids, w) = paint(&font, text);
        let (ht, _, wt) = paint(&font, tofu);
        let substituted = ids.iter().filter(|&&g| g == q).count();
        let faces: Vec<Option<usize>> = text.chars().map(|c| font.face_of(c, 400.0)).collect();
        println!("{text:?}: face per character {faces:?} (0 primary, 1 + k fallback k, None substituted)");
        let ok = h != ht && w != wt && substituted == 0;
        println!(
            "{text:?}: glyphs {ids:?} ('?' is {q}, {substituted} substituted), width {w} vs {tofu:?} {wt}, pixels differ {} {}",
            h != ht,
            if ok { "ok" } else { "WRONG" }
        );
        wrong += !ok as usize;
    }
    assert_eq!(wrong, 0, "{wrong} of 2 scripts drawn as '?' although an installed face covers them");
}

/// **Latin is drawn from the primary face, pixel for pixel as before** —
/// T45.3's accept direction and its kill rule's first half. The hash of
/// T45.0 item 1's twelve strings, painted through the system stack, is
/// printed so a commit can compare it across the change.
#[test]
fn latin_is_unchanged_by_the_fallback_faces() {
    let Some(font) = FontStack::system() else {
        assert!(std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() != Ok("1"), "FULGURITE_REQUIRE_FONTS=1 but no system face");
        println!("fonts: no system face -- latin hash skipped");
        return;
    };
    let strings = ["Taj", "Tj", "fj", "Settings", "jejunj", "Hij", "POSITIVE", "Wolf", "gypsy", "quay j", "Taj Mahal", "W"];
    let mut all = 0xcbf29ce484222325u64;
    for s in strings {
        for px in [11.0f32, 16.0, 24.0] {
            let (h, _, _) = paint_at(&font, s, px);
            all = (all ^ h).wrapping_mul(0x100000001b3);
        }
    }
    println!("latin corpus hash through the system stack: {all:#018x}");
}

fn paint_at(font: &FontStack, text: &str, px: f32) -> (u64, Vec<u16>, f32) {
    let w = FontMetrics::new(font.clone()).measure(text, px, f32::INFINITY).w;
    let mut list = DisplayList::new();
    list.text_weighted([4.0, 4.0, 4.0 + w, 44.0], text, px, 400.0, Color(0, 0, 0, 255));
    let mut c = Canvas::with_font(240, 48, font);
    c.clear(Color(255, 255, 255, 255));
    c.render_scene(Scene::whole(&list, 240, 48));
    let hash = c.pixels.iter().fold(0xcbf29ce484222325u64, |h, &b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    (hash, Vec::new(), w)
}

#[derive(Default)]
struct Clusters(Vec<fulgurite::cx::Cluster>);

impl fulgurite::cx::GlyphSink for Clusters {
    fn cluster(&mut self, c: fulgurite::cx::Cluster) {
        self.0.push(c);
    }
}

/// **A run drawn from several faces reports its caret positions in the
/// caller's string.** fontdue counts a glyph's byte offset from the start
/// of the segment it was appended in, and a run split by face is several
/// segments: a caret after `你` must land at byte 5 of `ab你好cd`, not at
/// byte 3 of `你好`.
#[test]
fn a_run_split_across_faces_reports_the_callers_offsets() {
    let Some(font) = system() else { return };
    let text = "ab\u{4f60}\u{597d}cd";
    let mut c = Clusters::default();
    let mut m = FontMetrics::new(font);
    m.shape(text, 16.0, 400.0, f32::INFINITY, &mut c);
    let bytes: Vec<u32> = c.0.iter().map(|c| c.byte).collect();
    let xs: Vec<f32> = c.0.iter().map(|c| c.x).collect();
    let want: Vec<u32> = text.char_indices().map(|(i, _)| i as u32).chain([text.len() as u32]).collect();
    println!("clusters {bytes:?} (want {want:?}), x {xs:?}");
    assert_eq!(bytes, want, "a cluster's byte is not the caller's offset");
    assert!(xs.windows(2).all(|w| w[1] > w[0]), "x does not rise across the faces: {xs:?}");
}

/// **A fallback face at a collection index is shaped from that face** —
/// M91/T91.29, R-shell-text-3. The shaper parsed every face at
/// collection index 0 (`Face::from_slice(bytes, 0)`; `FaceSource` could
/// not pass an index), while fontdue rasterises the slot's own index. So
/// under `Complex` a `.ttc` fallback at index 2 was shaped with face 0's
/// cmap, and its glyph ids were drawn from face 2. Noto Sans CJK's
/// collection maps `直` to a different glyph per region: 27873 in face 0
/// (JP), 27874 in face 2 (SC). The run has a Hebrew letter, so it needs
/// the shaper (asserted); the pinned face has no `直`, so it is the
/// fallback's (asserted).
#[cfg(feature = "shaping")]
#[test]
fn a_collection_fallback_is_shaped_at_its_own_index() {
    const TTC: &str = "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc";
    if !std::path::Path::new(TTC).exists() {
        assert!(std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() != Ok("1"), "FULGURITE_REQUIRE_FONTS=1 but no {TTC}");
        println!("fonts: collection index skipped -- no {TTC}");
        return;
    }
    let bytes = std::fs::read(TTC).expect("the collection reads");
    let id_in = |k: u32| {
        let f = fontdue::Font::from_bytes(&bytes[..], fontdue::FontSettings { collection_index: k, ..Default::default() })
            .expect("the face parses");
        f.lookup_glyph_index('\u{76f4}')
    };
    let (in0, in2) = (id_in(0), id_in(2));
    assert_ne!(in0, in2, "setup: `直` is the same glyph in faces 0 and 2, so this cannot tell them apart");
    let pinned = include_bytes!("fonts/DejaVuSans.ttf");
    let font = FontStack::from_static(pinned, None)
        .expect("the pinned face parses")
        .with_fallbacks(&[(TTC, 2)])
        .with_shaping(fulgurite_shell::fonts::Shaping::Complex);
    assert_eq!(font.face_of('\u{76f4}', 400.0), Some(1), "setup: `直` is not the fallback's");
    let before = fulgurite_shell::text::text_counters().complex;
    let (placed, _) = font.place_run("\u{5e9}\u{76f4}", 24.0, 400.0, f32::INFINITY);
    assert!(fulgurite_shell::text::text_counters().complex > before, "setup: the run did not go through the shaper");
    let ids: Vec<(u8, u16)> = placed.iter().map(|p| (p.key.face, p.key.index)).collect();
    let got = ids.iter().find(|(f, _)| *f == 2).map(|&(_, i)| i);
    println!("`直` shaped from fallback face (collection index 2): glyph {got:?} (face 0 has {in0}, face 2 has {in2}; want {in2}); placed {ids:?}");
    assert_eq!(got, Some(in2), "the shaper took `直`'s glyph from collection index 0");
}

/// **A bold face at a collection index is that face** — M91/T91.29,
/// R-shell-text-6's mechanism, on a collection this machine has (macOS's
/// Helvetica is not here). `FontStack::from_collection_files` with
/// Noto Sans CJK's face 0 as the regular and its face 2 as the "bold": a
/// weight-700 `直` must be face 2's glyph under `Basic` (fontdue) and
/// under `Complex` (the shaper), and the regular's must be face 0's.
#[test]
fn a_bold_at_a_collection_index_is_that_face() {
    const TTC: &str = "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc";
    if !std::path::Path::new(TTC).exists() {
        assert!(std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() != Ok("1"), "FULGURITE_REQUIRE_FONTS=1 but no {TTC}");
        println!("fonts: collection bold skipped -- no {TTC}");
        return;
    }
    let bytes = std::fs::read(TTC).expect("the collection reads");
    let id_in = |k: u32| {
        fontdue::Font::from_bytes(&bytes[..], fontdue::FontSettings { collection_index: k, ..Default::default() })
            .expect("the face parses")
            .lookup_glyph_index('\u{76f4}')
    };
    let (in0, in2) = (id_in(0), id_in(2));
    assert_ne!(in0, in2, "setup: `直` is the same glyph in faces 0 and 2");
    let stack = FontStack::from_collection_files((TTC, 0), Some((TTC, 2))).expect("the collection loads");
    let glyph = |s: &FontStack, text: &str, w: f32| {
        let (placed, _) = s.place_run(text, 24.0, w, f32::INFINITY);
        placed.iter().map(|p| p.key.index).find(|&i| i == in0 || i == in2)
    };
    let (reg, bold) = (glyph(&stack, "\u{76f4}", 400.0), glyph(&stack, "\u{76f4}", 700.0));
    println!("Basic: regular {reg:?} (want {in0}), bold {bold:?} (want {in2})");
    assert_eq!((reg, bold), (Some(in0), Some(in2)), "Basic: a face was not drawn at its own index");
    #[cfg(feature = "shaping")]
    {
        let complex = stack.with_shaping(fulgurite_shell::fonts::Shaping::Complex);
        // A combining mark makes the run need the shaper (asserted).
        let before = fulgurite_shell::text::text_counters().complex;
        let (reg, bold) = (glyph(&complex, "\u{76f4}\u{301}", 400.0), glyph(&complex, "\u{76f4}\u{301}", 700.0));
        assert!(fulgurite_shell::text::text_counters().complex >= before + 2, "setup: the runs did not go through the shaper");
        println!("Complex: regular {reg:?} (want {in0}), bold {bold:?} (want {in2})");
        assert_eq!((reg, bold), (Some(in0), Some(in2)), "Complex: a face was shaped at another index");
    }
}
