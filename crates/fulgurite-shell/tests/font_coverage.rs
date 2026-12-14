//! **A face's character map answers as its parse does** — M92/T92.12
//! (`docs/plan-goal-fixes-d06e7bec.md`; R-g-mem-2, R-g-text-2).
//!
//! A fallback face is asked whether it has a character from its character
//! map alone (`text::Coverage`), and only the face that answers yes is
//! parsed. Which face draws a character is "the first in the list that
//! has it", and "has it" was fontdue's parsed map, so the question must
//! give fontdue's answer for **every** codepoint: a `no` where fontdue
//! says `yes` would hand a character to a later face, or substitute it,
//! and move every golden that draws it.
//!
//! So: every `char` there is, 1,112,064 of them, asked of the map and of
//! the parsed face; disagreements bound 0. On the committed face, as a
//! file and as bytes; and on the system's fallback faces, a collection at
//! two of its indices among them, which fails without them under
//! `FULGURITE_REQUIRE_FONTS=1` (`scripts/fonts_masked.sh`).
//!
//! What a question costs is `tests/font_heap.rs`'s `mod coverage`.
#![cfg(feature = "fonts")]

use fulgurite_shell::fonts::FaceRef;
use fulgurite_shell::text::{faces_parsed, Coverage, FontStack};

#[path = "fonts/pinned.rs"]
mod pinned;

const PINNED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fonts/DejaVuSans.ttf");

/// **One test at a time** — M97 (R-k-close-12). `coverage_reads` and
/// `faces_parsed` are process-wide and the harness runs these tests on
/// threads, so a sibling's maps and parses landed inside
/// `a_stack_parses_no_fallback_it_does_not_draw_from`'s span (shown red
/// as an order: 13 maps looked for against 3, and 3 faces parsed against
/// 0). Every test here holds it, since every one of them asks for maps.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn one() -> std::sync::MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Ask the map and the parsed face about every `char`: (characters the
/// parsed face has, disagreements, the first few).
fn compare(face: &FaceRef, bytes: &[u8], index: u32) -> (usize, usize, Vec<char>) {
    let settings = fontdue::FontSettings { collection_index: index, ..Default::default() };
    let font = fontdue::Font::from_bytes(bytes, settings).expect("setup: the face parses");
    let map = Coverage::of(face).expect("setup: the face has a character map");
    let (mut has, mut wrong, mut first) = (0, 0, Vec::new());
    for ch in (0..=0x10ffffu32).filter_map(char::from_u32) {
        let parsed = font.lookup_glyph_index(ch) != 0;
        has += parsed as usize;
        if map.has(ch) != parsed {
            wrong += 1;
            if first.len() < 5 {
                first.push(ch);
            }
        }
    }
    (has, wrong, first)
}

#[test]
fn the_map_answers_as_the_parsed_face_does() {
    let _one = one();
    let bytes = pinned::bytes();
    for (what, face) in [("a file", FaceRef::file(PINNED)), ("bytes", FaceRef::from_static(bytes))] {
        let (has, wrong, first) = compare(&face, bytes, 0);
        println!("font-coverage [pinned, as {what}]: the parsed face has {has} characters (setup > 5000); the map disagrees on {wrong} of 1112064 (bound 0) {first:?}");
        assert!(has > 5000, "setup: the pinned face has {has} characters");
        assert_eq!(wrong, 0, "the map of the pinned face, as {what}, disagrees with its parse on {wrong} characters, first {first:?}");
    }
}

/// What is not a face has no map, and says so without a panic: bytes that
/// are not a font, a face index a single face does not have, a missing
/// file, and a font cut off inside its table directory.
#[test]
fn what_is_not_a_face_has_no_map() {
    let _one = one();
    let bytes = pinned::bytes();
    assert!(Coverage::of(&FaceRef::from_static(b"not a face at all")).is_none());
    assert!(Coverage::of(&FaceRef::Bytes { bytes: bytes.to_vec().into(), index: 1 }).is_none(), "a single face has no face 1");
    assert!(Coverage::of(&FaceRef::file_at(PINNED, 1)).is_none(), "a single face file has no face 1");
    assert!(Coverage::of(&FaceRef::file("/nonexistent/face.ttf")).is_none());
    let dir = std::env::temp_dir().join(format!("fulgurite-font-coverage-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, cut) in [("cut-header.ttf", 8), ("cut-directory.ttf", 40), ("cut-table.ttf", bytes.len() / 2)] {
        let path = dir.join(name);
        std::fs::write(&path, &bytes[..cut]).unwrap();
        let map = Coverage::of(&FaceRef::file(path.to_str().unwrap()));
        // A file cut inside or before its character map has none; one cut
        // after it still answers, and the parse that follows refuses it.
        println!("font-coverage [cut at {cut} B]: a map {}", if map.is_some() { "was read" } else { "was refused" });
        if cut < 1000 {
            assert!(map.is_none(), "a font cut at {cut} B answered a character map");
        }
        // And a stack over it substitutes rather than panics.
        let stack = FontStack::from_bytes(bytes, None).expect("parses").with_fallbacks(&[(path.to_str().unwrap(), 0)]);
        assert_eq!(stack.face_of('\u{4e2d}', 400.0), None);
    }
    std::fs::remove_dir_all(&dir).ok();
}

/// **A stack asks each fallback's map once and parses none it does not
/// draw from.** Three fallback slots behind the committed face: a file
/// that is not there, and the committed face twice. Two characters no
/// face has walk the whole list twice; each slot's map is looked for once
/// (the missing file's refusal is remembered too), and nothing is parsed.
#[test]
fn a_stack_parses_no_fallback_it_does_not_draw_from() {
    let _one = one();
    let bytes = pinned::bytes();
    let stack = FontStack::from_bytes(bytes, None).expect("parses").with_fallbacks(&[("/nonexistent/face.ttf", 0), (PINNED, 0), (PINNED, 0)]);
    let before: u32 = faces_parsed().iter().map(|(_, n)| n).sum();
    let reads = fulgurite_shell::text::coverage_reads();
    assert_eq!(stack.face_of('A', 400.0), Some(0));
    assert_eq!(stack.face_of('\u{4e2d}', 400.0), None);
    assert_eq!(stack.face_of('\u{10fffd}', 400.0), None);
    let parsed = faces_parsed().iter().map(|(_, n)| n).sum::<u32>() - before;
    let asked = fulgurite_shell::text::coverage_reads() - reads;
    println!("font-coverage [stack]: 3 fallback slots asked for 2 characters none has: {asked} character maps looked for (setup 3), {parsed} faces parsed (bound 0)");
    assert_eq!(asked, 3, "setup: the three slots were not each asked once");
    assert_eq!(parsed, 0, "a stack parsed {parsed} fallback faces to learn they lack a character");
}

/// The reference machine's fallback faces, a collection at two indices.
const SYSTEM: &[(&str, u32)] = &[
    ("/usr/share/fonts/truetype/noto/NotoSansHebrew-Regular.ttf", 0),
    ("/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf", 0),
    ("/usr/share/fonts/truetype/noto/NotoSansDevanagari-Regular.ttf", 0),
    ("/usr/share/fonts/truetype/noto/NotoSansThai-Regular.ttf", 0),
    ("/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf", 0),
    ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 0),
    ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 2),
    ("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc", 0),
    ("/usr/share/fonts/truetype/noto/NotoSansSymbols-Regular.ttf", 0),
    ("/usr/share/fonts/truetype/noto/NotoSansSymbols2-Regular.ttf", 0),
    ("/usr/share/fonts/truetype/noto/NotoSansMath-Regular.ttf", 0),
    ("/usr/share/fonts/truetype/noto/NotoEmoji-Regular.ttf", 0),
];

#[test]
fn the_systems_maps_answer_as_their_parsed_faces_do() {
    let _one = one();
    let installed: Vec<(&str, u32)> = SYSTEM.iter().copied().filter(|(p, _)| std::path::Path::new(p).exists()).collect();
    let collection = installed.iter().any(|(p, i)| p.ends_with(".ttc") && *i > 0);
    if installed.len() < 3 || !collection {
        assert!(
            std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() != Ok("1"),
            "FULGURITE_REQUIRE_FONTS=1 but {} of the system's fallback faces are installed, a collection among them: {collection}",
            installed.len()
        );
        println!("fonts: coverage skipped -- too few system fallback faces");
        return;
    }
    let mut bad = Vec::new();
    for (path, index) in installed {
        let bytes = std::fs::read(path).unwrap();
        let (has, wrong, first) = compare(&FaceRef::file_at(path, index), &bytes, index);
        let name = path.rsplit('/').next().unwrap();
        println!("font-coverage [system]: {name}#{index}: the parsed face has {has} characters; the map disagrees on {wrong} of 1112064 (bound 0) {first:?}");
        assert!(has > 0, "setup: {name}#{index} has no characters");
        if wrong > 0 {
            bad.push(format!("{name}#{index}: {wrong}, first {first:?}"));
        }
    }
    assert!(bad.is_empty(), "a character map disagrees with its face's parse: {}", bad.join("; "));
}
