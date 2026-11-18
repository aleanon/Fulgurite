//! **The bold face is parsed when it is first used** — M50/T50.7, R8-F10.
//!
//! fontdue's parsed faces are most of an idle window's heap: Noto Sans
//! regular is 8.6 MB of it and bold 8.4 MB more (`docs/results-competitive.md`
//! §3). `FontStack::system` parsed both at start-up, whether or not the
//! application ever drew a bold run. It reads the bold bytes at start-up
//! now, so a missing file is still found there, and parses them on the
//! first run that needs them.
//!
//! Measured with a live-bytes counting allocator, on the pinned face
//! standing in for both weights so the numbers do not depend on the
//! machine: one face's heap first, then a stack with a "bold" face, a
//! regular-only frame on it (peak below one face plus the bold bytes it
//! holds and the frame's glyph cache), then one bold run (the face appears). Its own binary, because
//! the counter is process-wide; its tests take one lock, so nothing else
//! allocates beside the one measuring.
//!
//! **K81c — the face bytes a `Complex` stack keeps** (M81/T81.3,
//! `docs/plan-shaped-paint.md`), the second test: a stack in
//! `Shaping::Complex` keeps each face's bytes resident for the shaper,
//! read once per process; its resident heap after a frame, above the same
//! stack's under `Basic`, is bounded at the face's file size + 64 KiB. And
//! a `Basic` stack built from the file keeps none: within 64 KiB of one
//! built from bytes, which cannot.
//!
//! **A fallback question does not parse a face** — M92/T92.12
//! (`docs/plan-goal-fixes-d06e7bec.md`; R-g-mem-2, R-g-text-2;
//! `docs/results-text.md`, "a fallback question"). `mod coverage`: what a
//! label holding a CJK character, an emoji and a codepoint no face covers
//! costs, in faces parsed (`text::faces_parsed`), live heap and time. A
//! pinned arm over the committed face, where nothing covers the label, and
//! a system arm, where one face does; and, per face, what answering the
//! coverage question costs against that face's full parse.
#![cfg(feature = "truetype")]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use fulgurite::display::{Color, DisplayList};
use fulgurite::Renderer;
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::FontStack;

#[path = "fonts/pinned.rs"]
mod pinned;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let now = LIVE.fetch_add(l.size(), Relaxed) + l.size();
        PEAK.fetch_max(now, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

fn frame(stack: &FontStack, weight: f32) {
    let mut c = Canvas::with_font(200, 40, stack.clone());
    let mut l = DisplayList::new();
    l.text_weighted([4.0, 4.0, 196.0, 36.0], "Regular text 0123", 16.0, weight, Color(0, 0, 0, 255));
    c.render(&l, 200, 40);
}

/// One arm at a time: the counter is process-wide.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn the_bold_face_is_parsed_on_its_first_bold_run() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let bytes = pinned::bytes();
    // One face's heap: a stack with no bold face at all.
    let base = LIVE.load(Relaxed);
    let one = FontStack::from_bytes(bytes, None).expect("parses");
    let face = LIVE.load(Relaxed) - base;
    drop(one);

    // A stack with a bold face, and a regular-only frame on it.
    let base = LIVE.load(Relaxed);
    PEAK.store(base, Relaxed);
    let stack = FontStack::from_bytes(bytes, Some(bytes)).expect("parses");
    let built = LIVE.load(Relaxed) - base;
    frame(&stack, 400.0);
    let peak = PEAK.load(Relaxed) - base;
    // The bold bytes the stack holds until they are parsed, and the frame:
    // the canvas's glyph cache reserves 2 MiB on first use (M50/T50.2).
    let margin = bytes.len() + (4 << 20);
    println!(
        "one face {face} B; stack with bold built {built} B; peak through a regular frame {peak} B \
         (bound one face + the bold bytes + 4 MiB of frame = {})",
        face + margin
    );
    assert!(peak < face + margin, "a regular-only frame peaked at {peak} B, over one face's {face} B + {margin}: bold was parsed");

    // One bold run: now the face is parsed.
    let before = LIVE.load(Relaxed);
    frame(&stack, 700.0);
    let grew = LIVE.load(Relaxed) as isize - before as isize;
    println!("after one bold run: live heap grew {grew} B (bound >= 0.9 x one face = {})", face * 9 / 10);
    assert!(grew as usize >= face * 9 / 10, "a bold run did not load the bold face (heap grew {grew} B)");

    // Accept: a stack with no bold face never parses one, bold run or not.
    let plain = FontStack::from_bytes(bytes, None).expect("parses");
    let before = LIVE.load(Relaxed);
    frame(&plain, 700.0);
    let grew = LIVE.load(Relaxed) as isize - before as isize;
    println!("no bold face, one bold run: live heap grew {grew} B (bound < one face {face})");
    assert!((grew as usize) < face / 2, "a stack with no bold face grew {grew} B on a bold run");
    drop(stack);
}

/// M92/T92.12: what a coverage question costs.
mod coverage {
    use super::*;
    use fulgurite_shell::text::faces_parsed;
    use std::time::{Duration, Instant};

    const PINNED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fonts/DejaVuSans.ttf");
    /// A CJK character, an emoji, and a private-use codepoint no face maps.
    const LABEL: &str = "\u{4e2d}\u{1f600}\u{10fffd}";
    /// The same for the committed face, which has the emoji: a CJK
    /// character, a kana and the private-use codepoint, none of which it
    /// maps.
    const UNCOVERED: &str = "\u{4e2d}\u{3042}\u{10fffd}";
    /// Runs a side for a time figure; the minimum is the one compared,
    /// since load only ever adds.
    const RUNS: usize = 8;

    fn parses() -> u32 {
        faces_parsed().iter().map(|(_, n)| n).sum()
    }

    fn load() -> String {
        std::fs::read_to_string("/proc/loadavg").map_or_else(|_| "?".into(), |s| s.split(' ').next().unwrap_or("?").to_owned())
    }

    /// One face's full parse, as a fallback slot does it (read the file,
    /// fontdue's parse): (live heap the face holds, least time of
    /// [`RUNS`]).
    fn full_parse(path: &str, index: u32) -> (usize, Duration) {
        let mut best = Duration::MAX;
        let mut heap = 0;
        for _ in 0..RUNS {
            let base = LIVE.load(Relaxed);
            let t = Instant::now();
            let bytes = std::fs::read(path).expect("setup: the face file");
            let settings = fontdue::FontSettings { collection_index: index, ..Default::default() };
            let font = fontdue::Font::from_bytes(bytes, settings).expect("setup: the face parses");
            best = best.min(t.elapsed());
            heap = LIVE.load(Relaxed) - base;
            drop(font);
        }
        (heap, best)
    }

    /// What one coverage question of one unparsed fallback face costs: a
    /// fresh stack whose only fallback is `(path, index)`, asked for a
    /// codepoint no face has. (faces parsed, heap kept, peak heap, least
    /// time of [`RUNS`]).
    fn question(primary: &'static [u8], path: &str, index: u32) -> (u32, usize, usize, Duration) {
        let mut best = Duration::MAX;
        let (mut parsed, mut kept, mut peak) = (0, 0, 0);
        for _ in 0..RUNS {
            let stack = FontStack::from_bytes(primary, None).expect("parses").with_fallbacks(&[(path, index)]);
            let (p0, base) = (parses(), LIVE.load(Relaxed));
            PEAK.store(base, Relaxed);
            let t = Instant::now();
            let face = stack.face_of('\u{10fffd}', 400.0);
            best = best.min(t.elapsed());
            assert_eq!(face, None, "setup: {path} maps U+10FFFD");
            parsed = parses() - p0;
            kept = LIVE.load(Relaxed) - base;
            peak = PEAK.load(Relaxed) - base;
            drop(stack);
        }
        (parsed, kept, peak, best)
    }

    /// The bounds the gate holds, set from the baseline
    /// (`docs/results-text.md`, "a fallback question"), where a question
    /// kept the face's whole parse: one question keeps at most 1% of that
    /// face's full parse (the kill rule's own figure is its peak, at 10%),
    /// and the system label's questions keep at most 1 MiB between them
    /// above the faces that draw it, where they kept 351 MB.
    const QUESTION_PER_CENT: usize = 1;
    const LABEL_QUESTIONS: usize = 1 << 20;

    /// Whether the bounds are held. The arm was committed before the fix
    /// (`1f377dad`), printing and asserting only its setup; the fix's
    /// commit turned this on.
    const HELD: bool = true;

    /// **Pinned: a label no face covers parses no fallback face.** Three
    /// fallback slots over the committed face file, behind the committed
    /// face as primary, so nothing in the stack has the label's characters
    /// and every slot is asked.
    ///
    /// Injection (T92.12's commit): `Slot::covers` answers from the parsed
    /// face (`self.get()`), as `fallback_for` did; "parsed 3 fallback
    /// faces" fires.
    #[test]
    fn a_label_no_face_covers_parses_no_fallback_face() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let bytes = pinned::bytes();
        let (face, parse) = full_parse(PINNED, 0);

        let mut best = Duration::MAX;
        let (mut parsed, mut kept, mut peak) = (0, 0, 0);
        for _ in 0..RUNS {
            let stack = FontStack::from_bytes(bytes, None).expect("parses").with_fallbacks(&[(PINNED, 0); 3]);
            let (p0, base) = (parses(), LIVE.load(Relaxed));
            PEAK.store(base, Relaxed);
            let t = Instant::now();
            let (placed, size) = stack.place_run(UNCOVERED, 16.0, 400.0, f32::INFINITY);
            best = best.min(t.elapsed());
            // Setup: the label was laid out, three substitutes wide.
            assert_eq!(placed.len(), 3, "setup: the label placed {} glyphs, not its three substitutes", placed.len());
            assert!(size.w > 0.0, "setup: the label measured nothing");
            drop(placed);
            parsed = parses() - p0;
            kept = LIVE.load(Relaxed) - base;
            peak = PEAK.load(Relaxed) - base;
            assert!(UNCOVERED.chars().all(|c| stack.face_of(c, 400.0).is_none()), "setup: a face covers the label");
            drop(stack);
        }
        let (q_parsed, q_kept, q_peak, q_time) = question(bytes, PINNED, 0);
        println!(
            "font-coverage [pinned]: one face's full parse {face} B, {parse:?}; the label over 3 fallback slots: \
             parsed {parsed} fallback faces (bound 0), kept {kept} B = {:.2}% of their parses (bound {QUESTION_PER_CENT}%), \
             peak {peak} B, {best:?} = {:.2}% of their parses' time; load {}",
            100.0 * kept as f64 / (3 * face) as f64,
            100.0 * best.as_secs_f64() / (3.0 * parse.as_secs_f64()),
            load()
        );
        println!(
            "font-coverage [pinned]: one question of one face: parsed {q_parsed}, kept {q_kept} B, peak {q_peak} B = {:.2}% \
             of its parse's heap (kill > 10%), {q_time:?} = {:.2}% of its parse's time (kill > 10%)",
            100.0 * q_peak as f64 / face as f64,
            100.0 * q_time.as_secs_f64() / parse.as_secs_f64()
        );
        if !HELD {
            return;
        }
        assert_eq!(parsed, 0, "a label no face covers parsed {parsed} fallback faces to learn that");
        assert!(kept * 100 <= 3 * face * QUESTION_PER_CENT, "three coverage questions kept {kept} B, over {QUESTION_PER_CENT}% of three parses ({face} B each)");
        assert!(q_kept * 100 <= face * QUESTION_PER_CENT, "a coverage question kept {q_kept} B, over {QUESTION_PER_CENT}% of the face's parse ({face} B)");
        assert_eq!(q_parsed, 0, "one coverage question parsed a face");
        assert!(q_peak * 10 <= face, "K: a coverage question peaked at {q_peak} B, over 10% of the face's parse ({face} B)");
        assert!(q_time * 10 <= parse, "K: a coverage question took {q_time:?}, over 10% of the face's parse ({parse:?})");
    }

    /// The reference machine's fallback faces, in the stack's order
    /// (`text.rs`'s list is private); the ones installed are priced.
    const SYSTEM: &[(&str, u32)] = &[
        ("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 0),
        ("/usr/share/fonts/truetype/noto/NotoSansHebrew-Regular.ttf", 0),
        ("/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf", 0),
        ("/usr/share/fonts/truetype/noto/NotoSansDevanagari-Regular.ttf", 0),
        ("/usr/share/fonts/truetype/noto/NotoSansThai-Regular.ttf", 0),
        ("/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf", 0),
        ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 0),
        ("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc", 0),
        ("/usr/share/fonts/truetype/noto/NotoSansSymbols-Regular.ttf", 0),
        ("/usr/share/fonts/truetype/noto/NotoSansSymbols2-Regular.ttf", 0),
        ("/usr/share/fonts/truetype/noto/NotoSansMath-Regular.ttf", 0),
        ("/usr/share/fonts/truetype/noto/NotoEmoji-Regular.ttf", 0),
    ];

    /// **System: the label parses only the faces that draw it.** On the
    /// system's stack the CJK character is in a face late in the list and
    /// the private-use codepoint in none, so the walk asks every face.
    /// Needs a system face and a CJK one; fails without under
    /// `FULGURITE_REQUIRE_FONTS=1` (`scripts/fonts_masked.sh`).
    ///
    /// Injection: the pinned test's; "parsed N faces, M draw it" fires.
    #[test]
    fn a_cjk_label_parses_only_the_faces_that_draw_it() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let cjk = SYSTEM[5..8].iter().any(|(p, _)| std::path::Path::new(p).exists());
        let stack = match FontStack::system() {
            Some(s) if cjk => s,
            other => {
                let why = if other.is_none() { "no system face" } else { "no CJK face installed" };
                assert!(std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() != Ok("1"), "FULGURITE_REQUIRE_FONTS=1 but {why}");
                println!("fonts: coverage skipped -- {why}");
                return;
            }
        };
        // The bold face first: a character the regular face lacks is asked
        // of the other primary face before any fallback, which parses it
        // (M50/T50.7), and that is not this test's quantity.
        drop(stack.place_run("a", 16.0, 700.0, f32::INFINITY));
        let before = faces_parsed();
        let base = LIVE.load(Relaxed);
        let t = Instant::now();
        let (placed, _) = stack.place_run(LABEL, 16.0, 400.0, f32::INFINITY);
        let took = t.elapsed();
        assert_eq!(placed.len(), 3, "setup: the label placed {} glyphs", placed.len());
        drop(placed);
        let grew = LIVE.load(Relaxed) - base;
        let parsed: Vec<(String, u32)> = faces_parsed()
            .into_iter()
            .filter_map(|(name, n)| {
                let was = before.iter().find(|(b, _)| *b == name).map_or(0, |(_, n)| *n);
                (n > was).then_some((name, n - was))
            })
            .collect();
        let drawn: Vec<Option<usize>> = LABEL.chars().map(|c| stack.face_of(c, 400.0)).collect();
        assert_eq!(parses(), before.iter().map(|(_, n)| n).sum::<u32>() + parsed.iter().map(|(_, n)| n).sum::<u32>(), "setup");
        let mut winners: Vec<usize> = drawn.iter().flatten().copied().filter(|&k| k > 0).collect();
        winners.sort_unstable();
        winners.dedup();
        assert!(drawn[0].is_some_and(|k| k > 0), "setup: no fallback face draws the CJK character ({drawn:?})");
        assert_eq!(drawn[2], None, "setup: a face maps U+10FFFD");
        drop(stack);

        // What the faces that were parsed cost on their own.
        let mut needed = 0;
        for (name, _) in &parsed {
            let (path, index) = name.rsplit_once('#').expect("a parsed face is path#index");
            let (heap, time) = full_parse(path, index.parse().unwrap());
            println!("font-coverage [system]:   parsed {name}: {heap} B, {time:?}");
            needed += heap;
            // Under `vector-text` a parsed face's bytes are kept beside it
            // for its outlines (M82/T82.7): part of what drawing from the
            // face costs there, not of asking it.
            if cfg!(feature = "vector-text") {
                needed += std::fs::metadata(path).map_or(0, |m| m.len() as usize);
            }
        }
        let asked = SYSTEM.iter().filter(|(p, _)| std::path::Path::new(p).exists()).count();
        println!(
            "font-coverage [system]: the label's faces {drawn:?} (0 primary, 1 + k fallback k, None substituted): \
             parsed {} fallback faces (bound {} that draw it) of {asked} installed, live heap grew {grew} B, {took:?}; \
             the parsed faces alone hold {needed} B, so the questions kept {} B (bound {LABEL_QUESTIONS}); load {}",
            parsed.len(),
            winners.len(),
            grew as isize - needed as isize,
            load()
        );
        let mut bad: Vec<String> = Vec::new();
        if parsed.len() != winners.len() {
            bad.push(format!("the label parsed {} faces, {} draw it: {parsed:?}", parsed.len(), winners.len()));
        }
        if grew > needed + LABEL_QUESTIONS {
            bad.push(format!("the label grew the heap {grew} B, over its faces' {needed} B + {LABEL_QUESTIONS}"));
        }

        // Per face: a coverage question against that face's full parse.
        let primary = pinned::bytes();
        let mut worst = (0.0f64, 0.0f64);
        for &(path, index) in SYSTEM.iter().filter(|(p, _)| std::path::Path::new(p).exists()) {
            let (heap, time) = full_parse(path, index);
            let (q_parsed, q_kept, q_peak, q_time) = question(primary, path, index);
            let (h, t) = (100.0 * q_peak as f64 / heap as f64, 100.0 * q_time.as_secs_f64() / time.as_secs_f64());
            println!(
                "font-coverage [system]:   {}: file {} B, full parse {heap} B {time:?}; a question parsed {q_parsed}, kept {q_kept} B, \
                 peak {q_peak} B = {h:.2}% (kill > 10%), {q_time:?} = {t:.2}% (kill > 10%)",
                path.rsplit('/').next().unwrap(),
                std::fs::metadata(path).map_or(0, |m| m.len())
            );
            worst = (worst.0.max(h), worst.1.max(t));
            if q_parsed != 0 {
                bad.push(format!("a coverage question of {path} parsed it"));
            }
            if q_kept * 100 > heap * QUESTION_PER_CENT {
                bad.push(format!("a coverage question of {path} kept {q_kept} B, over {QUESTION_PER_CENT}% of its parse ({heap} B)"));
            }
            if q_peak * 10 > heap {
                bad.push(format!("K: a coverage question of {path} peaked at {q_peak} B, over 10% of its parse ({heap} B)"));
            }
            if q_time * 10 > time {
                bad.push(format!("K: a coverage question of {path} took {q_time:?}, over 10% of its parse ({time:?})"));
            }
        }
        println!("font-coverage [system]: worst question: {:.2}% of its face's parse heap, {:.2}% of its time (kill > 10%); load {}", worst.0, worst.1, load());
        assert!(!HELD || bad.is_empty(), "{}", bad.join("; "));
    }
}

/// The live heap a stack and a canvas that drew one regular frame hold,
/// both kept: (resident bytes, the stack, the canvas).
#[cfg(feature = "shaping")]
fn resident(build: impl FnOnce() -> FontStack) -> (usize, FontStack, Canvas) {
    // Hebrew in it, so the run needs the shaper under Complex
    // (`needs_shaping`, K81a's response): plain Latin takes fontdue's path
    // and would load no bytes to measure.
    let base = LIVE.load(Relaxed);
    let stack = build();
    let mut c = Canvas::with_font(200, 40, stack.clone());
    let mut l = DisplayList::new();
    l.text_weighted([4.0, 4.0, 196.0, 36.0], "Regular \u{5e9}\u{5dc}\u{5d5}\u{5dd} 0123", 16.0, 400.0, Color(0, 0, 0, 255));
    c.render(&l, 200, 40);
    (LIVE.load(Relaxed) - base, stack, c)
}

/// **K81c** — a `Complex` stack's resident heap above a `Basic` one's is
/// at most the face's file size + 64 KiB; a `Basic` stack keeps no bytes.
/// Injection (T81.3's commit): keep the bytes under `Basic` too; the
/// `Basic` bound fires.
#[cfg(feature = "shaping")]
#[test]
fn a_complex_stack_keeps_one_copy_of_its_face_bytes() {
    use fulgurite_shell::text::{text_counters, Shaping};
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fonts/DejaVuSans.ttf");
    let file = std::fs::metadata(PATH).expect("the pinned face").len() as usize;
    let bytes = pinned::bytes();

    let (from_bytes, a, b) = resident(|| FontStack::from_bytes(bytes, None).expect("parses"));
    drop((a, b));
    let (basic, a, b) = resident(|| FontStack::from_files(PATH, None).expect("parses"));
    drop((a, b));
    let before = text_counters().complex;
    let (complex, stack, canvas) =
        resident(|| FontStack::from_files(PATH, None).expect("parses").with_shaping(Shaping::Complex));
    let shaped = text_counters().complex - before;
    // A second Complex stack over the same file reads nothing again.
    let (again, s2, c2) =
        resident(|| FontStack::from_files(PATH, None).expect("parses").with_shaping(Shaping::Complex));
    let k = 64 << 10;
    println!(
        "resident after one frame: Basic from bytes {from_bytes} B, Basic from the file {basic} B \
         (bound from bytes + 64 KiB = {}); Complex from the file {complex} B, {} B above Basic \
         (bound file {file} + 64 KiB = {}); a second Complex stack {again} B, {} B above Basic; \
         {shaped} runs through the shaper (setup > 0)",
        from_bytes + k,
        complex as isize - basic as isize,
        file + k,
        again as isize - basic as isize
    );
    assert!(shaped > 0, "setup: the Complex frame laid nothing out through the shaper");
    assert!(complex > basic + file / 2, "setup: the Complex stack kept no face bytes ({complex} B against {basic})");
    assert!(basic <= from_bytes + k, "a Basic stack built from the file kept {} B more than one from bytes: it keeps face bytes", basic - from_bytes);
    assert!(complex <= basic + file + k, "a Complex stack kept {} B above Basic, over the file's {file} + 64 KiB", complex - basic);
    assert!(again <= basic + k, "a second Complex stack over the same file kept {} B above Basic: the bytes were not interned", again.saturating_sub(basic));
    drop((stack, canvas, s2, c2));
}

/// Resident set size from `/proc/self/status`, in bytes; 0 elsewhere.
#[cfg(feature = "vector-text")]
fn rss() -> usize {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("VmRSS:")).and_then(|l| l.split_whitespace().nth(1)?.parse::<usize>().ok()))
        .map_or(0, |kb| kb * 1024)
}

/// **The face bytes `vector-text` keeps** — M82/T82.7
/// (`docs/plan-paint-vocabulary.md`, "Under the feature, `FontStack` keeps
/// each parsed face's bytes"). A stack with a bold face, after a bold run,
/// holds above its two parsed faces exactly one copy of each face's bytes:
/// at least the two files' size (the setup: they are kept), at most that +
/// 64 KiB. Printed with the RSS the same build moves by.
///
/// Injection (T82.7's commit): `Bold::new` keeps the bytes in its parse
/// buffer as well as in `kept`; the upper bound fires.
#[cfg(feature = "vector-text")]
#[test]
fn vector_text_keeps_one_copy_of_each_face() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let bytes = pinned::bytes();
    let base = LIVE.load(Relaxed);
    let parsed = [
        fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).unwrap(),
        fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).unwrap(),
    ];
    let faces = LIVE.load(Relaxed) - base;
    drop(parsed);

    let (base, rss0) = (LIVE.load(Relaxed), rss());
    let stack = FontStack::from_bytes(bytes, Some(bytes)).expect("parses");
    frame(&stack, 700.0);
    let held = LIVE.load(Relaxed) - base;
    let rss1 = rss();
    let kept = held as isize - faces as isize;
    let files = 2 * bytes.len();
    let k = 64 << 10;
    println!(
        "vector-text: a regular + bold stack holds {held} B after a bold run, its two parsed faces {faces} B; \
         kept {kept} B (bound files {files} B .. + 64 KiB = {}); RSS moved {} B",
        files + k,
        rss1 as isize - rss0 as isize
    );
    assert!(kept >= files as isize - k as isize, "setup: the stack kept {kept} B, not the faces' {files} B");
    assert!(kept <= (files + k) as isize, "the stack kept {kept} B above its faces, over one copy of each ({files} B) + 64 KiB");
    drop(stack);
}
