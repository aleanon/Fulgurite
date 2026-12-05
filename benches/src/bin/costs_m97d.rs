//! `--bin costs-m97d`: M97d's CPU-clock arms (`docs/results-costs-m97d.md`).
//!
//! ```text
//! cargo run --release -p benches --bin costs-m97d -- [textarea|panic|runstore]...
//! ```
//!
//! Each prints its rows on the **thread's CPU clock** ([`bench_cpu`], or
//! [`thread_cpu_ns`] around a whole arm), with the counts the section's
//! bound reads beside them. One invocation is one sample: the kill rules
//! are judged on eight invocations a side, interleaved one at a time with
//! a control (the base's binary again, at a path of the same length).
//! Nothing here is a gate; the gates are the tests each section names.
//!
//! - `textarea` (T97.27, R-k-widgets-text-3): a 62 KB `TextArea` (1,000
//!   lines) in a 300 px box under the pinned face; one paint into a
//!   `DisplayList` focused with the caret at the end, with nothing
//!   selected and with everything selected; and a keystroke typed, laid
//!   out and painted, which runs first (see [`textarea`]).
//! - `panic` (T97.28, R-k-shell-5): `failure_frame` at 800 × 600 under the
//!   pinned face, for the 257,827-byte message an `assert_eq!` on a
//!   20,000-element `Vec` prints, and for a short one.
//! - `runstore` (T97.30, R-k-shell-4): the software canvas's kept-run store
//!   at 800 × 600, 50 labels a frame of which one changes, 20,000 frames;
//!   once with no large frame, once after one frame of a 200,000-character
//!   run, and once rastering only the changing label, the whole frame every
//!   100th.

use benches::{bench_cpu, load1, thread_cpu_ns};
use fulgurite::display::{Cmd, Color, DisplayList};
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::widget::Node;
use fulgurite::{App as DeriveApp, Event, StaticTree};
use fulgurite_shell::recover::{failure_frame, PanicReport};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::TextArea;

/// The shell's pinned test face (`crates/fulgurite-shell/tests/fonts`), so
/// every machine measures the same glyphs.
fn face() -> FontStack {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../crates/fulgurite-shell/tests/fonts/DejaVuSans.ttf");
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("pinned face not found: {path}: {e}"));
    FontStack::from_bytes(Box::leak(bytes.into_boxed_slice()), None).expect("the pinned face parses")
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("ta")]
    ta: TextArea,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

/// One paint of the area into a fresh list: (commands, rects).
fn paint(h: &Host<App>) -> (usize, usize) {
    let mut dl = DisplayList::new();
    h.app.ui.ta.paint(&h.states, 1, &mut dl);
    (dl.cmds.len(), dl.cmds.iter().filter(|c| matches!(c, Cmd::Rect { .. })).count())
}

/// The area holding [`doc`], laid out once in a 300 px box.
fn area(doc: &str, m: &mut FontMetrics) -> Host<App> {
    let mut a = App::default();
    a.ui.ta = TextArea::new(doc);
    let mut h: Host<App> = Host::new(a, 600, 400);
    h.set_stylesheet(&[Rule::new(Selector::Id("ta"), Patch::new().height(Length::Fixed(300.0)).font_size(14.0))]);
    h.pump_with(m);
    h
}

fn doc() -> String {
    "The quick brown fox jumps over the lazy dog, again and again.\n".repeat(1000)
}

fn textarea() {
    let font = face();
    let mut m = FontMetrics::new(font);
    let doc = doc();
    // **The keystroke row first, on its own host.** Laying the area out
    // frees large blocks every keystroke, and glibc's malloc raises its
    // mmap threshold when a large block is freed: a row that runs after
    // the select-all paint (1,021 commands a list, on the base) inherits
    // the threshold that paint left, and one after the fix's 38-command
    // lists does not -- 1.1 ms a keystroke apart, with the fix executing
    // none of its code there (`docs/results-costs-m97d.md`, T97.27).
    let mut h = area(&doc, &mut m);
    h.post(Event::Key { key: fulgurite::event::Key::Tab, down: true });
    h.post(Event::Key { key: fulgurite::event::Key::Tab, down: false });
    h.pump_with(&mut m);
    assert!(h.states[1].focused, "setup: Tab did not focus the area");
    assert_eq!(h.app.ui.ta.caret(), doc.len(), "setup: the caret is not at the end");
    bench_cpu("t97.27 paint, focused, caret at end", 21_000, || paint(&h).0 as u64);
    let before = h.app.ui.ta.as_str().len();
    bench_cpu("t97.27 keystroke + layout + paint", 420, || {
        h.post(Event::Text { ch: 'x' });
        h.pump_with(&mut m);
        paint(&h).0 as u64
    });
    let typed = h.app.ui.ta.as_str().len() - before;
    println!("textarea: {typed} keystrokes landed (setup > 0)");
    assert!(typed > 0, "setup: no keystroke reached the area");

    let mut h = area(&doc, &mut m);
    let plain = paint(&h);
    bench_cpu("t97.27 paint, nothing selected", 21_000, || paint(&h).0 as u64);
    h.app.ui.ta.select_all();
    h.invalidate_all();
    h.pump_with(&mut m);
    let all = paint(&h);
    println!(
        "textarea: {} bytes, 300 px box; nothing selected {} commands / {} rects, all selected {} / {}",
        doc.len(),
        plain.0,
        plain.1,
        all.0,
        all.1
    );
    bench_cpu("t97.27 paint, all selected", 2_100, || paint(&h).0 as u64);
}

/// What `assert_eq!` prints for two 20,000-element vectors.
fn long_report() -> PanicReport {
    let v: Vec<u32> = (0..20_000).collect();
    let message = format!("assertion `left == right` failed\n  left: {v:?}\n right: {:?}", &v[1..]);
    PanicReport { message, location: Some(("src/main.rs".into(), 12, 9)), app_frame: None, note: None }
}

/// `tests/failure_screen.rs`'s report: a message that fits.
fn short_report() -> PanicReport {
    PanicReport {
        message: "index out of bounds: the len is 4 but the index is 10000, which a handler \
                  passed to a function that trusts its caller about the table it walks"
            .into(),
        location: Some(("crates/fulgurite/src/style.rs".into(), 1147, 18)),
        app_frame: Some(("fixtures/panic-app/src/lib.rs".into(), 136)),
        note: None,
    }
}

fn panic_screen() {
    let mut m = FontMetrics::new(face());
    let (long, short) = (long_report(), short_report());
    let n = |r: &PanicReport, m: &mut FontMetrics| failure_frame(r, 800, 600, 1.0, m).cmds.len();
    println!(
        "panic: long message {} bytes, {} commands at 800x600; short message {} commands",
        long.message.len(),
        n(&long, &mut m),
        n(&short, &mut m)
    );
    bench_cpu("t97.28 failure_frame, short message", 21_000, || n(&short, &mut m) as u64);
    bench_cpu("t97.28 failure_frame, long message", 21, || n(&long, &mut m) as u64);
}

/// Fifty labels, the last of which shows `count`; the others never change.
fn labels(count: u32) -> DisplayList {
    let mut l = DisplayList::new();
    for k in 0..50u32 {
        let y = 2.0 + k as f32 * 11.5;
        let text = if k == 49 { format!("count {count}") } else { format!("label {k}") };
        l.text([4.0, y, 300.0, y + 11.0], &text, 10.0, Color(0, 0, 0, 255));
    }
    l
}

/// The kept-run store's arm: `spike` or not, then 20,000 frames of
/// [`labels`], each rastered whole. Prints the store's bytes (what it holds,
/// and the capacity its buffers keep) and the runs it laid out over the
/// last 10,000 frames, and the CPU time of all 20,000.
fn runstore_arm(spike: bool) {
    let font = face();
    let mut c = Canvas::with_font(800, 600, &font);
    let whole = [0.0, 0.0, 800.0, 600.0];
    c.render_within(&labels(0), whole);
    let before = c.kept_run_stats();
    if spike {
        let big: String = (0..200_000).map(|i| char::from(b'a' + (i % 26) as u8)).collect();
        let mut l = DisplayList::new();
        l.text(whole, &big, 14.0, Color(0, 0, 0, 255));
        c.render_within(&l, whole);
    }
    let after_big = c.kept_run_stats();
    let (mut peak, mut misses_half) = (0usize, 0u64);
    let t0 = thread_cpu_ns();
    for f in 1..=20_000u32 {
        if f == 10_001 {
            misses_half = c.kept_run_stats().misses;
        }
        c.render_within(&labels(f), whole);
        if f > 10_000 {
            peak = peak.max(c.kept_run_stats().bytes);
        }
    }
    let ms = (thread_cpu_ns() - t0) as f64 / 1e6;
    let end = c.kept_run_stats();
    println!(
        "t97.30 {}: bytes {} before, {} after the first frame{}, {} at the end, peak {} over the last 10,000 frames, \
         held {} at the end; runs laid out over the last 10,000 frames {}, resets {}; 20,000 frames {ms:.1} ms (cpu, load {})",
        if spike { "after a 200,000-character frame" } else { "no large frame" },
        before.bytes,
        after_big.bytes,
        if spike { " and the large one" } else { "" },
        end.bytes,
        peak,
        end.held,
        end.misses - misses_half,
        end.resets,
        load1()
    );
}

/// The kept-run store under partial rasters: [`labels`] with only the
/// changing label's rect rastered, and the whole frame every 100th, 20,000
/// frames. The runs laid out are the count the kill rule reads: a store
/// whose bound falls between whole rasters lays the whole frame out again.
fn runstore_partial() {
    let font = face();
    let mut c = Canvas::with_font(800, 600, &font);
    let whole = [0.0, 0.0, 800.0, 600.0];
    let counter = [0.0, 2.0 + 49.0 * 11.5, 300.0, 2.0 + 49.0 * 11.5 + 11.0];
    let t0 = thread_cpu_ns();
    for f in 0..20_000u32 {
        c.render_within(&labels(f), if f % 100 == 0 { whole } else { counter });
    }
    let ms = (thread_cpu_ns() - t0) as f64 / 1e6;
    let end = c.kept_run_stats();
    println!(
        "t97.30 partial rasters, whole every 100th: runs laid out {}, resets {}, bytes {} at the end, held {}; \
         20,000 frames {ms:.1} ms (cpu, load {})",
        end.misses,
        end.resets,
        end.bytes,
        end.held,
        load1()
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = ["textarea", "panic", "runstore"];
    let which: Vec<&str> = if args.is_empty() { all.to_vec() } else { args.iter().map(String::as_str).collect() };
    for w in which {
        match w {
            "textarea" => textarea(),
            "panic" => panic_screen(),
            "runstore" => {
                runstore_arm(false);
                runstore_arm(true);
                runstore_partial();
            }
            other => panic!("unknown arm `{other}`: one of {all:?}"),
        }
    }
}
