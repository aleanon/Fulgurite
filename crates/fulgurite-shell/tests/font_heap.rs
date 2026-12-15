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
//!
//! **Face bytes are held once** — M92/T92.13 (R-g-text-8, R-g-close-18;
//! `docs/results-text.md`, "face bytes held once"). `mod held`: how many
//! copies of a face's bytes a stack holds above the application's own
//! buffer, per origin (a file, a shared buffer, static bytes), in whichever
//! of `shaping` and `vector-text` the binary was built with.
#![cfg(feature = "fonts")]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use fulgurite::display::{Color, DisplayList, Scene};
use fulgurite::Renderer;
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::FontStack;

#[path = "fonts/pinned.rs"]
mod pinned;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

std::thread_local! {
    /// This thread's net bytes, for a reading the harness's own threads
    /// must not move (M102/T102.6: libtest frees captured output while a
    /// test runs, which moved `LIVE` by kilobytes either way).
    ///
    /// The initializer is `const` already; clippy on `aarch64-linux-android`
    /// reads the macro's expansion and asks for it anyway (`just
    /// mobile-clippy`), so the lint is allowed here and nowhere else.
    #[allow(clippy::missing_const_for_thread_local)]
    static MINE: core::cell::Cell<isize> = const { core::cell::Cell::new(0) };
}

fn mine(by: isize) {
    let _ = MINE.try_with(|c| c.set(c.get() + by));
}

struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let now = LIVE.fetch_add(l.size(), Relaxed) + l.size();
        PEAK.fetch_max(now, Relaxed);
        mine(l.size() as isize);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Relaxed);
        mine(-(l.size() as isize));
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

fn frame(stack: &FontStack, weight: f32) {
    let mut c = Canvas::with_font(200, 40, stack);
    let mut l = DisplayList::new();
    l.text_weighted([4.0, 4.0, 196.0, 36.0], "Regular text 0123", 16.0, weight, Color(0, 0, 0, 255));
    c.render_scene(Scene::whole(&l, 200, 40));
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
    /// Runs a side for a time figure; the minimum is the one printed,
    /// since load only ever adds. **Times are printed, not judged**
    /// (M95/T95.14): the verdicts are the parse and heap counts
    /// (`docs/results-load-independence.md`).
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
             of its parse's heap (kill > 10%), {q_time:?} = {:.2}% of its parse's time (kill > 10%; printed, not judged)",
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
        // The kill rule's time half is printed above and not judged here
        // (M95/T95.14, R-i-gates-3; the owner's Q5): both sides are timed
        // on the wall clock, one after the other, so a scheduler that takes
        // the thread inside the question's span fails it with nothing
        // parsed (20 ms of sleep there read "took 20.1 ms, over 10% of the
        // face's parse", at 0.38% of its heap). What it guards is held by
        // count: `q_parsed` is 0 and the peak is under 10%.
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
                 peak {q_peak} B = {h:.2}% (kill > 10%), {q_time:?} = {t:.2}% (printed, not judged)",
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
            // Its time is printed, not judged: see the pinned test.
        }
        println!("font-coverage [system]: worst question: {:.2}% of its face's parse heap (kill > 10%), {:.2}% of its time (printed, not judged); load {}", worst.0, worst.1, load());
        assert!(!HELD || bad.is_empty(), "{}", bad.join("; "));
    }
}

/// M92/T92.13: how many copies of a face's bytes a stack holds.
///
/// (`docs/plan-goal-fixes-d06e7bec.md` T92.13; R-g-text-8, R-g-close-18;
/// `docs/results-text.md`, "face bytes held once".) fontdue keeps no bytes
/// once it has parsed a face. The shaper borrows them for the process
/// (`shaping`), and outlines are read from them (`vector-text`), so under
/// those features somebody holds them: the question is how many times.
///
/// Each row builds a stack over the committed face from one origin — its
/// file, a buffer the application shares (`FaceRef::Bytes`), or the
/// application's `'static` bytes — draws one frame, and counts the live
/// heap **above the application's own buffer, the parsed face and the
/// frame**: face bytes the framework holds, printed in bytes and in file
/// sizes. The frame's share is a control: the same frame over a stack that
/// can keep nothing more (`reference`).
mod held {
    use super::*;
    use fulgurite_shell::fonts::{FaceRef, FontSource};

    /// A copy of the committed face under a path of this test's own.
    ///  interns a face file's bytes by path for the process, and
    /// K81c's test above reads the committed path: a shared path would
    /// make each test's first read depend on which ran first.
    fn face_file(name: &str, bytes: &[u8]) -> String {
        let dir = std::env::temp_dir().join(format!("fulgurite-font-bytes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a temp dir");
        let path = dir.join(name);
        std::fs::write(&path, bytes).expect("the face copy");
        path.to_str().expect("a utf-8 temp path").to_owned()
    }
    /// Slack on a count of file sizes: the shaper's own parse and plans
    /// (K81c's 64 KiB), a path, a table entry.
    const SLACK: usize = 64 << 10;

    /// A frame of Latin and Hebrew at `weight`, so a `Complex` stack
    /// shapes; the canvas is kept, as a window keeps its own.
    fn draw(stack: &FontStack, weight: f32) -> Canvas {
        let mut c = Canvas::with_font(200, 40, stack);
        let mut l = DisplayList::new();
        l.text_weighted([4.0, 4.0, 196.0, 36.0], "Regular \u{5e9}\u{5dc}\u{5d5}\u{5dd} 0123", 16.0, weight, Color(0, 0, 0, 255));
        c.render_scene(Scene::whole(&l, 200, 40));
        c
    }

    /// The live heap `build`'s stack and one frame at each of `weights`
    /// add, both kept until this returns.
    fn resident(weights: &[f32], build: impl FnOnce() -> FontStack) -> usize {
        let base = LIVE.load(Relaxed);
        let stack = build();
        let canvases: Vec<Canvas> = weights.iter().map(|&w| draw(&stack, w)).collect();
        let held = LIVE.load(Relaxed) - base;
        drop((stack, canvases));
        held
    }

    /// One fontdue parse of the committed face: the heap a parsed face is.
    fn parsed_face(bytes: &[u8]) -> usize {
        let base = LIVE.load(Relaxed);
        let f = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).unwrap();
        let heap = LIVE.load(Relaxed) - base;
        drop(f);
        heap
    }

    /// What the frames cost that is not a face or its bytes: the same
    /// frames over a `Basic` stack built from **borrowed** bytes, less its
    /// parsed faces and less the copies a stack that borrowed must keep.
    /// Those are known and held by the tests above: under `vector-text`
    /// one per face, for outlines
    /// (`vector_text_keeps_one_copy_of_each_face`); otherwise the bold
    /// face's, until its first bold run
    /// (`the_bold_face_is_parsed_on_its_first_bold_run`).
    fn frame_cost(bytes: &'static [u8], weights: &[f32], bold: bool, face: usize) -> usize {
        let held = resident(weights, || FontStack::from_bytes(bytes, bold.then_some(bytes)).expect("parses"));
        let bold_parsed = bold && weights.iter().any(|w| *w >= 600.0);
        let copies = if cfg!(feature = "vector-text") { 1 + bold as usize } else { (bold && !bold_parsed) as usize };
        held - (1 + bold_parsed as usize) * face - copies * bytes.len()
    }

    struct Row {
        what: &'static str,
        /// Face bytes held, above the application's buffer.
        held: isize,
        /// File sizes the framework needs to hold for this origin.
        need: usize,
    }

    /// **Regular face only, after a shaped frame.** Under `shaping` and
    /// `vector-text` the file's bytes are needed once (the shaper borrows
    /// them, outlines are read from them); a shared buffer or a `'static`
    /// one serves both with no copy.
    #[test]
    fn a_face_is_held_once() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let bytes = pinned::bytes();
        let file = bytes.len();
        let face = parsed_face(bytes);
        let frame = frame_cost(bytes, &[400.0], false, face);
        let path = face_file("held-once.ttf", bytes);
        let path = path.as_str();
        let keeps = cfg!(any(feature = "shaping", feature = "vector-text"));
        let mode = |s: FontStack| {
            #[cfg(feature = "shaping")]
            let s = s.with_shaping(fulgurite_shell::fonts::Shaping::Complex);
            s
        };
        let above = |held: usize| held as isize - face as isize - frame as isize;

        let mut rows = Vec::new();
        // The file: read, parsed, and kept by whoever needs it.
        let held = resident(&[400.0], || mode(FontStack::from_files(path, None).expect("parses")));
        rows.push(Row { what: "a file", held: above(held), need: keeps as usize });
        // A second stack over the same file adds nothing.
        let first = mode(FontStack::from_files(path, None).expect("parses"));
        let c = draw(&first, 400.0);
        let reads = fulgurite_shell::text::face_files_read();
        let held = resident(&[400.0], || mode(FontStack::from_files(path, None).expect("parses")));
        let reads = fulgurite_shell::text::face_files_read() - reads;
        rows.push(Row { what: "a file, a second stack over it", held: above(held), need: 0 });
        drop((first, c));
        // While something holds the file's bytes, nobody reads it again.
        println!("font-bytes [regular; {}]: a second stack over the file read it {reads} times (bound {})", features(), !keeps as u64);
        assert!(!HELD || reads == !keeps as u64, "a second stack over a file read it {reads} times, with its bytes {}", if keeps { "resident" } else { "not kept" });
        // A buffer the application shares: its `Arc` is the one copy.
        let shared = fulgurite_shell::fonts::FaceBuffer::new(bytes.to_vec());
        let source = FontSource::listed(FaceRef::Bytes { bytes: shared.clone(), index: 0 }, None);
        let held = resident(&[400.0], || mode(FontStack::from_source(&source).expect("parses")));
        rows.push(Row { what: "a shared buffer", held: above(held), need: 0 });
        // The application's static bytes.
        let held = resident(&[400.0], || mode(FontStack::from_static(bytes, None).expect("parses")));
        rows.push(Row { what: "static bytes", held: above(held), need: 0 });
        drop((shared, source));
        std::fs::remove_file(path).ok();

        report("regular", file, &rows);
    }

    /// **A stack with a bold face, before and after its first bold run.**
    /// In the default build the unparsed bold face's bytes are the only
    /// bytes a stack holds, until the first bold run (M50/T50.7): a copy
    /// for a file, and no copy at all for a buffer the application already
    /// holds.
    #[test]
    fn an_unparsed_bold_face_is_held_once() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let bytes = pinned::bytes();
        let file = bytes.len();
        let face = parsed_face(bytes);
        let outlines = cfg!(feature = "vector-text") as usize;
        let above = |held: usize, faces: usize, frame: usize| held as isize - (faces * face) as isize - frame as isize;
        let regular = frame_cost(bytes, &[400.0], true, face);
        let both = frame_cost(bytes, &[400.0, 700.0], true, face);
        // Two files, as a regular and a bold face are.
        let (r, b) = (face_file("bold-regular.ttf", bytes), face_file("bold-bold.ttf", bytes));
        let (r, b) = (r.as_str(), b.as_str());

        let mut rows = Vec::new();
        // Basic throughout: this is the default build's row, and the bold
        // face's bytes are a `Basic` matter.
        // Under `vector-text` both faces' bytes are kept for outlines,
        // parsed or not; otherwise only the unparsed bold's.
        let held = resident(&[400.0], || FontStack::from_files(r, Some(b)).expect("parses"));
        rows.push(Row { what: "files, bold unparsed", held: above(held, 1, regular), need: 1 + outlines });
        let held = resident(&[400.0, 700.0], || FontStack::from_files(r, Some(b)).expect("parses"));
        rows.push(Row { what: "files, after a bold run", held: above(held, 2, both), need: 2 * outlines });
        let shared = fulgurite_shell::fonts::FaceBuffer::new(bytes.to_vec());
        let face_ref = FaceRef::Bytes { bytes: shared.clone(), index: 0 };
        let source = FontSource::listed(face_ref.clone(), Some(face_ref));
        let held = resident(&[400.0], || FontStack::from_source(&source).expect("parses"));
        rows.push(Row { what: "a shared buffer, bold unparsed", held: above(held, 1, regular), need: 0 });
        let held = resident(&[400.0], || FontStack::from_static(bytes, Some(bytes)).expect("parses"));
        rows.push(Row { what: "static bytes, bold unparsed", held: above(held, 1, regular), need: 0 });
        drop((shared, source));
        std::fs::remove_file(r).ok();
        std::fs::remove_file(b).ok();

        report("with bold", file, &rows);
    }

    /// **R-g-close-18: a static face named in a source is copied once per
    /// process, not once per source.** A program states its source in
    /// boot, and a second window, a second session and every hot swap
    /// state it again.
    #[test]
    fn a_static_face_is_not_copied_per_source() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let bytes = pinned::bytes();
        let file = bytes.len();
        let base = LIVE.load(Relaxed);
        let sources: Vec<FontSource> = (0..4).map(|_| FontSource::listed(FaceRef::from_static(bytes), None)).collect();
        let held = LIVE.load(Relaxed) - base;
        println!(
            "font-bytes [static, 4 sources]: {held} B = {:.2} file sizes (bound 1 + 64 KiB; one per source is 4.00)",
            held as f64 / file as f64
        );
        assert!(sources.windows(2).all(|w| w[0] == w[1]), "setup: the four sources are not equal");
        assert!(held >= file / 2, "setup: the sources hold no bytes at all ({held} B)");
        assert!(!HELD || held <= file + SLACK, "four sources over one static face hold {held} B, over one copy ({file} B) + 64 KiB");
        drop(sources);
        // And nothing is left once the last source is gone. The copy is
        // held weakly, and a weak reference keeps its allocation until it
        // is dropped, which the next call does.
        drop(FaceRef::from_static(b"another static"));
        let left = LIVE.load(Relaxed) as isize - base as isize;
        println!("font-bytes [static, sources dropped]: {left} B left (bound 64 KiB)");
        assert!(!HELD || left <= SLACK as isize, "{left} B of a static face's copy outlived every source");
    }

    fn report(arm: &str, file: usize, rows: &[Row]) {
        let mut bad = Vec::new();
        for r in rows {
            let bound = (r.need * file + SLACK) as isize;
            println!(
                "font-bytes [{arm}; {}]: {}: holds {} B = {:.2} file sizes of face bytes (need {}, bound {} B)",
                features(),
                r.what,
                r.held,
                r.held as f64 / file as f64,
                r.need,
                bound
            );
            // Setup: a row that needs the bytes holds them.
            if r.need > 0 && r.held < (r.need * file) as isize - SLACK as isize {
                bad.push(format!("setup: {} holds {} B, under the {} copy it needs", r.what, r.held, r.need));
            }
            if r.held > bound {
                bad.push(format!("{} holds {} B of face bytes, over {} file sizes ({file} B each) + 64 KiB", r.what, r.held, r.need));
            }
        }
        assert!(!HELD || bad.is_empty(), "{}", bad.join("; "));
    }

    fn features() -> &'static str {
        match (cfg!(feature = "shaping"), cfg!(feature = "vector-text")) {
            (false, false) => "fonts",
            (true, false) => "shaping",
            (false, true) => "vector-text",
            (true, true) => "shaping,vector-text",
        }
    }

    /// Whether the bounds are held. The arm was committed before the fix
    /// (`5f432739`), printing and asserting only its setup; the fix's
    /// commit turned this on.
    const HELD: bool = true;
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
    let mut c = Canvas::with_font(200, 40, &stack);
    let mut l = DisplayList::new();
    l.text_weighted([4.0, 4.0, 196.0, 36.0], "Regular \u{5e9}\u{5dc}\u{5d5}\u{5dd} 0123", 16.0, 400.0, Color(0, 0, 0, 255));
    c.render_scene(Scene::whole(&l, 200, 40));
    (LIVE.load(Relaxed) - base, stack, c)
}

/// **K81c** — a `Complex` stack's resident heap above a `Basic` one's is
/// at most the face's file size + 64 KiB; a `Basic` stack keeps no bytes.
/// Injection (T81.3's commit): keep the bytes under `Basic` too; the
/// `Basic` bound fires.
///
/// With `vector-text` as well (M92/T92.13) the bound is tighter: a
/// `Complex` stack holds nothing above a `Basic` one, since the buffer the
/// outlines keep is the one the shaper borrows.
#[cfg(feature = "shaping")]
#[test]
fn a_complex_stack_keeps_one_copy_of_its_face_bytes() {
    use fulgurite_shell::fonts::Shaping;
    use fulgurite_shell::text::text_counters;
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
    if cfg!(feature = "vector-text") {
        // M92/T92.13: the outlines already keep the file's bytes, under
        // `Basic` too, and the shaper borrows that buffer. It read a second
        // copy of its own until then, which is what this arm's setup saw.
        assert!(complex <= basic + k, "under `vector-text` a Complex stack kept {} B above Basic: the shaper holds a copy of its own", complex - basic);
        drop((stack, canvas, s2, c2));
        return;
    }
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

/// What a laid-out text area keeps — M92/T92.70 (R-g-text-9,
/// R-g-widgets-10): live bytes after one layout of `text`, less the text
/// itself, per byte of text, with the cluster size printed beside it.
///
/// `focused` lays it out as a focused area, which holds its layout's
/// buffers (M100/T100.28, Q10 (a)): an unfocused one is what the 1.5 bound
/// holds, and a focused one's figure is printed, since it is the layout's.
fn area_bytes(metrics: &mut fulgurite_shell::text::FontMetrics, text: &str, focused: bool) -> (usize, f64, usize) {
    let base = LIVE.load(Relaxed);
    let mut area: fulgurite_widgets::TextArea<String> = fulgurite_widgets::TextArea::new(text);
    let styles = fulgurite::pass::default_styles(&area);
    let mut st = vec![fulgurite::NodeState::default(); 1];
    st[0].focused = focused;
    let limits = fulgurite::Constraints { min_w: 0.0, max_w: 640.0, min_h: 0.0, max_h: 600.0 };
    for _ in 0..2 {
        // Twice, with the text changed between, so a scratch buffer kept
        // warm across layouts is in the figure.
        {
            let mut cx = fulgurite::LayoutCx::new(metrics);
            fulgurite::widget::Node::layout(&mut area, &mut cx, limits, &styles, &mut st, 0);
        }
        let mut t = area.as_str().to_string();
        t.push('x');
        area.set_str(&t);
    }
    let with = LIVE.load(Relaxed);
    drop(area);
    // What the area held: the measurer keeps its own scratch (fontdue's
    // layout, a glyph record per character), which outlives the area and
    // is not what this asks about; it is printed apart.
    let kept = with - LIVE.load(Relaxed) - text.len();
    let measurer = LIVE.load(Relaxed).saturating_sub(base);
    println!("  the measurer keeps {measurer} B after the area is gone");
    (kept, kept as f64 / text.len() as f64, measurer)
}

/// The one buffer of clusters an **unfocused** text area needs — M92/T92.70,
/// narrowed by M100/T100.28 (Q10 (a)). A text area kept its clusters and a
/// second buffer of the same shape, swapped in whenever the measurer says a
/// painted line lays out other than the document
/// (`TextMeasure::lines_differ`: a mixed document under
/// `Shaping::Complex`). Bound: under 1.5 cluster sizes per byte of text on
/// both documents, which one buffer of one cluster per byte meets and two
/// do not.
///
/// **A focused area also holds its layout's buffers** (T100.28,
/// `tests/textarea_lent.rs`), lent to the measurer so a keystroke reuses
/// them: its bytes per byte are printed, not bounded, and asserted past
/// the unfocused bound so the focused path is the one measured. **The
/// measurer's 1 MiB holds either way**: the buffers are the area's, gone
/// with it, and a fix that kept them in the measurer instead fails it.
#[test]
fn a_text_area_keeps_one_buffer_of_clusters() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let cluster = core::mem::size_of::<fulgurite::Cluster>() as f64;
    let latin: String = "the quick brown fox jumps over the lazy dog 0123456789\n".repeat(1 << 20 >> 6);
    let stack = FontStack::from_static(pinned::bytes(), None).expect("the pinned face parses");
    let mut docs: Vec<(&str, fulgurite_shell::text::FontMetrics, String)> =
        vec![("Basic", fulgurite_shell::text::FontMetrics::new(stack.clone()), latin.clone())];
    #[cfg(feature = "shaping")]
    {
        let mixed = format!("שלום world\n{}", &latin[..latin.len() / 16]);
        let mut complex = fulgurite_shell::text::FontMetrics::new(stack.clone().with_shaping(fulgurite_shell::fonts::Shaping::Complex));
        use fulgurite::TextMeasure;
        assert!(complex.lines_differ(&mixed), "setup: the mixed document does not ask for a reline");
        docs.push(("Complex", complex, mixed));
    }
    for (name, metrics, text) in &mut docs {
        for focused in [false, true] {
            let state = if focused { "focused" } else { "unfocused" };
            let (kept, per, measurer) = area_bytes(metrics, text, focused);
            // R-g-close-67 (M92/T92.100): what the measurer itself keeps
            // once the area is gone. fontdue's layout of the whole document
            // stayed: 209 B per byte of text. Bound: 1 MiB, about a fifth
            // of a byte per byte here.
            println!("{name}, {state}: the measurer keeps {measurer} B after the area is gone (bound 1 MiB)");
            assert!(
                measurer < 1 << 20,
                "{name}, {state}: the measurer keeps {measurer} B of a {} B document's layout after its text area is gone",
                text.len()
            );
            println!(
                "{name}, {state}, {} KB: {kept} B kept, {per:.2} B per byte of text ({:.2} clusters of {cluster} B; \
                 bound 1.5 unfocused, printed focused)",
                text.len() >> 10,
                per / cluster
            );
            if focused {
                assert!(per / cluster > 1.5, "setup: a focused {name} area holds no layout ({:.2} cluster sizes a byte)", per / cluster);
            } else {
                assert!(per / cluster < 1.5, "an unfocused {name} area keeps {:.2} cluster sizes per byte: two buffers", per / cluster);
            }
        }
    }
}

/// **A static face's copy is returned when its last user goes** —
/// M102/T102.6 (R-g-close-23). `FaceRef::from_static` shares one copy per
/// process through a table of weak references, and a weak reference to
/// the bytes kept the whole allocation until the table's next lookup. A
/// hot library's image is never looked up in again after its swap, so its
/// table kept one copy of every static face it named, per swap. Shown
/// here as that state: a source named, dropped, and no lookup after; what
/// stays resident must be the table's entry, not the face.
#[test]
fn a_static_face_copy_is_returned_with_its_last_user() {
    static FACE: [u8; 1 << 20] = [7; 1 << 20];
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let here = || MINE.with(core::cell::Cell::get);
    let before = here();
    let face = fulgurite_shell::fonts::FaceRef::from_static(&FACE);
    let named = (here() - before).max(0) as usize;
    drop(face);
    let kept = (here() - before).max(0) as usize;
    println!("a {} B static face: {named} B while named, {kept} B after its last user, no lookup since (bound 1024)", FACE.len());
    assert!(named >= FACE.len(), "setup: naming the face copied {named} B, not its {} B", FACE.len());
    assert!(kept <= 1024, "{kept} B of a dropped static face's copy stay resident until the next lookup");
}
