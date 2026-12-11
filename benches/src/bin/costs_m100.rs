//! `--bin costs-m100`: M100c's counts (M100/T100.28, Q7;
//! `docs/results-costs-m98c.md`, T98.30).
//!
//! ```text
//! cargo run --release -p benches --bin costs-m100 -- churn [WARM] [MEASURED]
//! strace -c -f -e trace=brk,madvise,mprotect,mmap,munmap target/release/costs-m100 churn 1000 200
//! ```
//!
//! - `churn` (Q7's headless arm): a 62 KB `TextArea` (1,000 lines, 300 px
//!   box, 14 px, the pinned face) on a headless `Host`, focused with the
//!   caret at the end, **asserted before counting** to hold more glyphs
//!   than `ShapeScratch::KEEP_GLYPHS`, since the churn exists only past it.
//!   `WARM` keystrokes (`Text` then `Backspace`, each pumped), then
//!   `MEASURED` more; it prints the minor page faults (ru_minflt, read from
//!   `/proc/self/stat`, a count) over the measured ones. The syscalls are
//!   strace's: a run with `MEASURED` 0 and one with 200, subtracted, give
//!   the measured keystrokes' brk, madvise, mprotect, mmap and
//!   munmap calls (counting mmap and munmap alone reads a false zero:
//!   glibc moves the churn to heap trim and regrow, Q7).
//!
//! Nothing here is a gate.

use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, StaticTree};
use fulgurite_shell::text::{FontMetrics, FontStack, ShapeScratch};
use fulgurite_shell::Host;
use fulgurite_widgets::TextArea;

/// The shell's pinned test face, as `costs-m97d`'s.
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

/// This process's minor page faults so far: `/proc/self/stat`'s tenth
/// field (minflt, the count getrusage reports as ru_minflt).
fn minflt() -> i64 {
    let stat = std::fs::read_to_string("/proc/self/stat").expect("/proc/self/stat");
    // The command name is in parentheses and may hold spaces: count from
    // after the last `)`; `minflt` is the eighth field past it.
    let rest = &stat[stat.rfind(')').expect("a stat line") + 2..];
    rest.split(' ').nth(7).and_then(|v| v.parse().ok()).expect("minflt")
}

fn churn(warm: usize, measured: usize) {
    let mut m = FontMetrics::new(face());
    let doc = "The quick brown fox jumps over the lazy dog, again and again.\n".repeat(1000);
    let mut a = App::default();
    a.ui.ta = TextArea::new(&doc);
    let mut h: Host<App> = Host::new(a, 600, 400);
    h.set_stylesheet(&[Rule::new(Selector::Id("ta"), Patch::new().height(Length::Fixed(300.0)).font_size(14.0))]);
    h.pump_with(&mut m);
    h.post(Event::Key { key: fulgurite::event::Key::Tab, down: true });
    h.post(Event::Key { key: fulgurite::event::Key::Tab, down: false });
    h.pump_with(&mut m);
    assert!(h.states[1].focused, "setup: Tab did not focus the area");
    let text = h.app.ui.ta.as_str();
    let glyphs = text.chars().filter(|c| *c != '\n').count();
    println!(
        "churn: the area holds {} B, {glyphs} glyphs (KEEP_GLYPHS {}); setup asserts both",
        text.len(),
        ShapeScratch::KEEP_GLYPHS
    );
    assert!(text.len() >= 62_000, "setup: the area holds {} B", text.len());
    assert!(glyphs > ShapeScratch::KEEP_GLYPHS, "setup: {glyphs} glyphs, not past KEEP_GLYPHS");
    let key = |h: &mut Host<App>, m: &mut FontMetrics, i: usize| {
        if i.is_multiple_of(2) {
            h.post(Event::Text { ch: 'x' });
        } else {
            h.post(Event::Key { key: fulgurite::event::Key::Backspace, down: true });
            h.post(Event::Key { key: fulgurite::event::Key::Backspace, down: false });
        }
        h.pump_with(m);
    };
    for i in 0..warm {
        key(&mut h, &mut m, i);
    }
    let len = h.app.ui.ta.as_str().len();
    let f0 = minflt();
    for i in warm..warm + measured {
        key(&mut h, &mut m, i);
    }
    let f1 = minflt();
    println!(
        "churn: {warm} warm-up and {measured} measured keystrokes; minor faults over the measured {} ({:.2} a keystroke); \
         value {len} B after the warm-up, {} B at the end",
        f1 - f0,
        if measured > 0 { (f1 - f0) as f64 / measured as f64 } else { 0.0 },
        h.app.ui.ta.as_str().len()
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("churn") => {
            let n = |i: usize, d: usize| args.get(i).map_or(d, |v| v.parse().expect("a count"));
            churn(n(1, 1000), n(2, 200));
        }
        other => panic!("unknown arm {other:?}: churn [WARM] [MEASURED]"),
    }
}
