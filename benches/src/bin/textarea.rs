//! `--bin textarea`: one keystroke plus layout in a `TextArea`, at a
//! document size given on the command line — M45/T45.10
//! (`docs/plan-text-correctness.md`, `docs/results-text.md` T45.10).
//!
//! `cargo run --release -p benches --bin textarea -- 1 100 1024` prints,
//! per size in KB, the median and minimum of the keystrokes it times.
//! Every row asserts that its keystrokes landed — the area's text grew by
//! one byte each — and prints the count (`typed`, below).
//! The whole document is reshaped per edit — linear, and what §5's kill
//! rule weighs against a 16.7 ms frame; the two quadratics T45.10 removed
//! are what made it superlinear.
//!
//! **`--shaping basic|complex`** (M81/T81.3, kill rule K81a,
//! `docs/plan-shaped-paint.md`): new rows beside the one above, which is
//! K3's arm and is computed first and unchanged — "keystroke + layout +
//! paint \[mode\]", the same keystroke laid out and then rendered into a
//! truetype `Canvas`, on a stack in that mode. `complex` exists only with
//! the benches `shaping` feature. K81a weighs `[complex]` against
//! `[basic]` at 1.5×; the setup line prints the runs the shaper laid out
//! (> 0 under `complex`).
//!
//! **`--doc mixed`** (M91/T91.28): the same words with a Hebrew word in
//! each repetition, so the document needs the shaper while most of its
//! wrapped lines do not — the case where a `TextArea` measures each
//! painted line by the decision paint makes for it. `latin` (the default)
//! is the document K81a was first measured on.

use fulgurite::Scene;
use std::time::Instant;

use fulgurite::{App as DeriveApp, Event, Key, StaticTree};
use fulgurite::{Color, Renderer};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::fonts::Shaping;
use fulgurite_shell::text::{text_counters, FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::TextArea;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("area")]
    area: TextArea,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn text(bytes: usize, mixed: bool) -> String {
    let words = if mixed {
        "lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor \u{5e9}\u{5dc}\u{5d5}\u{5dd} "
    } else {
        "lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor "
    };
    let mut s = String::with_capacity(bytes + words.len());
    while s.len() < bytes {
        s.push_str(words);
    }
    s
}

fn main() {
    let Some(font) = FontStack::system() else {
        println!("no system face; skipped");
        return;
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.iter().position(|a| a == "--shaping").map(|i| match args.get(i + 1).map(String::as_str) {
        Some("basic") => (Shaping::Basic, "basic"),
        #[cfg(feature = "shaping")]
        Some("complex") => (Shaping::Complex, "complex"),
        other => panic!("--shaping takes basic or complex (complex needs the `shaping` feature), not {other:?}"),
    });
    let mixed = match args.iter().position(|a| a == "--doc").map(|i| args.get(i + 1).map(String::as_str)) {
        None | Some(Some("latin")) => false,
        Some(Some("mixed")) => true,
        Some(other) => panic!("--doc takes latin or mixed, not {other:?}"),
    };
    println!("document: {}", if mixed { "mixed" } else { "latin" });
    let sizes: Vec<usize> = args.iter().filter_map(|a| a.parse().ok()).collect();
    let sizes = if sizes.is_empty() { vec![1, 100, 1024] } else { sizes };
    for &kb in &sizes {
        let mut a = App::default();
        a.ui.area.set_str(&text(kb * 1024, mixed));
        let doc = a.ui.area.as_str().len();
        let mut m = FontMetrics::new(font.clone());
        let mut h: Host<App> = Host::new(a, 480, 400);
        h.pump_with(&mut m);
        h.post(Event::Key { key: Key::Tab, down: true });
        h.pump_with(&mut m);
        let n = if kb >= 512 { 5 } else { 21 };
        let mut t: Vec<f64> = (0..n)
            .map(|_| {
                h.post(Event::Text { ch: 'x' });
                let s = Instant::now();
                h.pump_with(&mut m);
                s.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        t.sort_by(f64::total_cmp);
        let typed = typed(&h, doc, n);
        println!(
            "keystroke + layout, {kb} KB: median {:.3} ms  min {:.3} ms  ({n} keystrokes; setup: {typed} of {n} landed)",
            t[n / 2],
            t[0]
        );
    }
    if let Some((shaping, name)) = mode {
        let font = font.with_shaping(shaping);
        for &kb in &sizes {
            paint_row(&font, name, kb, mixed);
        }
    }
}

/// How many of the `n` keystrokes a row timed reached the area: its text
/// must have grown from `doc` bytes by exactly `n` — M91, R-l-21.
///
/// **Asserted, and printed beside the timing.** Until this, a Tab that no
/// longer focused the area, or a `Text` nothing consumed, left every row a
/// still-frame timing with nothing to say so, and K81a's 1.5× compares two
/// such rows. `--bin markdown` asserts its appends the same way.
fn typed(h: &Host<App>, doc: usize, n: usize) -> usize {
    let len = h.app.ui.area.as_str().len();
    assert_eq!(
        len,
        doc + n,
        "setup: the area holds {len} bytes after {n} keystrokes into {doc} (want {}) -- the keystrokes did not land, \
         so the row would time a frame in which nothing was typed",
        doc + n
    );
    assert!(h.app.ui.area.as_str().contains('x'), "setup: no typed 'x' in the area");
    len - doc
}

/// One "keystroke + layout + paint \[mode\]" row (M81/T81.3): the keystroke
/// arm above, then the frame rendered into a truetype canvas over the
/// same stack, timed together.
fn paint_row(font: &FontStack, name: &str, kb: usize, mixed: bool) {
    let mut a = App::default();
    a.ui.area.set_str(&text(kb * 1024, mixed));
    let doc = a.ui.area.as_str().len();
    let mut m = FontMetrics::new(font.clone());
    let mut h: Host<App> = Host::new(a, 480, 400);
    let mut canvas = Canvas::with_font(480, 400, font);
    h.pump_with(&mut m);
    h.post(Event::Key { key: Key::Tab, down: true });
    h.pump_with(&mut m);
    canvas.render_scene(Scene::whole(&h.list, 480, 400));
    let n = if kb >= 512 { 5 } else { 21 };
    let before = text_counters();
    let mut t: Vec<f64> = (0..n)
        .map(|_| {
            h.post(Event::Text { ch: 'x' });
            let s = Instant::now();
            h.pump_with(&mut m);
            canvas.clear(Color(255, 255, 255, 255));
            canvas.render_scene(Scene::whole(&h.list, 480, 400));
            s.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    let after = text_counters();
    t.sort_by(f64::total_cmp);
    let typed = typed(&h, doc, n);
    println!(
        "keystroke + layout + paint [{name}], {kb} KB: median {:.3} ms  min {:.3} ms  ({n} keystrokes; \
         setup: {typed} of {n} landed, {} runs through the shaper, {} painted)",
        t[n / 2],
        t[0],
        after.complex - before.complex,
        after.shaped - before.shaped
    );
}
