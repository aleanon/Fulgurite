//! `--bin costs-m99b`: M99b's CPU-clock arms (`docs/results-costs-m99b.md`).
//!
//! ```text
//! cargo run --release -p benches --features shaping --bin costs-m99b -- [basic] [complex]
//! ```
//!
//! Each row is timed on the **thread's CPU clock** ([`bench_cpu`]), and
//! prints a fold of what it laid out beside it, so base, fix and control
//! can be seen to lay out alike (or a task that moves glyphs says so). One
//! invocation is one sample: the kill rules are judged on eight
//! invocations a side, interleaved one at a time with a placement control
//! (protocol rule 5, `docs/plan-review-fixes-a78486f0.md` §1). Nothing
//! here is a gate.
//!
//! - `basic` (K99.11, K99.9's Basic half, K99.14): the pinned face's
//!   `FontStack` in `Shaping::Basic`, over `--bin reshape`'s scene (117
//!   runs: three columns of one-line labels and a column of wrapping
//!   paragraphs): every run placed into a warm `ShapeScratch`
//!   (`FontStack::place_run_into`, the canvas's path), and every run's
//!   clusters (`TextMeasure::shape`, the caret's path), ns per run; and a
//!   16 KB Latin document measured, `--bin textarea`'s.
//! - `complex` (K99.9, K99.10, K99.13; needs `shaping`): the same stack in
//!   `Shaping::Complex` over `--bin textarea`'s mixed document (a Hebrew
//!   word in every repetition) at 1 and 16 KB, wrapped at 600 px, ns per
//!   shape; and K99.13's many-line text (a Latin line repeated, one Hebrew
//!   letter in it), 16 KB wrapped at 300 px.

use benches::bench_cpu;
use fulgurite::{Cluster, GlyphSink, TextMeasure};
use fulgurite_shell::text::{FontMetrics, FontStack, ShapeScratch};

/// The shell's pinned test face, so every machine measures the same glyphs.
fn face_bytes() -> &'static [u8] {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../crates/fulgurite-shell/tests/fonts/DejaVuSans.ttf");
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("pinned face not found: {path}: {e}"));
    Box::leak(bytes.into_boxed_slice())
}

/// `--bin reshape`'s scene, as (text, px, box width).
fn scene() -> Vec<(String, f32, f32)> {
    let mut out = Vec::new();
    for col in 0..3 {
        let (mut y, mut k) = (8.0, 0);
        while y + 20.0 < 800.0 {
            out.push((format!("row {k} col {col}: the quick brown fox"), 14.0, 284.0));
            y += 22.0;
            k += 1;
        }
    }
    let (mut y, mut k) = (8.0, 0);
    while y + 84.0 < 800.0 {
        out.push((
            format!(
                "paragraph {k}: lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor \
                 incididunt ut labore et dolore magna aliqua"
            ),
            14.0,
            348.0,
        ));
        y += 92.0;
        k += 1;
    }
    out
}

/// `--bin textarea`'s document.
fn doc(bytes: usize, mixed: bool) -> String {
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

/// Folds every cluster a run reports.
struct Fold(u64);

impl GlyphSink for Fold {
    fn cluster(&mut self, c: Cluster) {
        self.0 = self.0.wrapping_mul(31).wrapping_add(c.byte as u64 ^ (c.x.to_bits() as u64) << 8 ^ (c.line as u64) << 40);
    }
}

fn basic() {
    let stack = FontStack::from_static(face_bytes(), None).expect("the pinned face parses");
    let runs = scene();
    let mut scratch = ShapeScratch::new();
    let mut fold = 0u64;
    for (t, px, w) in &runs {
        stack.place_run_into(&mut scratch, t, *px, 400.0, 0, Default::default(), *w);
        fold = scratch.placed().iter().fold(fold, |h, p| h.wrapping_mul(31).wrapping_add(p.x.to_bits() as u64 ^ (p.key.index as u64) << 32));
    }
    println!("basic scene: {} runs, placement fold {fold:016x}", runs.len());
    bench_cpu("k99 basic scene place (per run)", 200 * runs.len(), {
        let mut i = 0;
        move || {
            let (t, px, w) = &runs[i % runs.len()];
            i += 1;
            stack.place_run_into(&mut scratch, t, *px, 400.0, 0, Default::default(), *w);
            scratch.placed().len() as u64
        }
    });
    let mut m = FontMetrics::new(FontStack::from_static(face_bytes(), None).expect("the pinned face parses"));
    let runs = scene();
    let mut f = Fold(0);
    for (t, px, w) in &runs {
        m.shape(t, *px, 400.0, *w, &mut f);
    }
    println!("basic scene: cluster fold {:016x}", f.0);
    bench_cpu("k99 basic scene clusters (per run)", 200 * runs.len(), {
        let mut i = 0;
        move || {
            let (t, px, w) = &runs[i % runs.len()];
            i += 1;
            let mut f = Fold(0);
            m.shape(t, *px, 400.0, *w, &mut f).w as u64 ^ f.0
        }
    });
    let mut m = FontMetrics::new(FontStack::from_static(face_bytes(), None).expect("the pinned face parses"));
    let d = doc(16 * 1024, false);
    let size = m.measure(&d, 16.0, 600.0);
    println!("basic doc 16 KB: {} x {}", size.w, size.h);
    bench_cpu("k99 basic doc 16 KB measure", 60, move || m.measure(&d, 16.0, 600.0).h as u64);
}

#[cfg(feature = "shaping")]
fn complex() {
    use fulgurite_shell::fonts::Shaping;
    let rows: [(&str, String, f32, usize); 3] = [
        ("k99 complex mixed 1 KB 600 px", doc(1024, true), 600.0, 2000),
        ("k99 complex mixed 16 KB 600 px", doc(16 * 1024, true), 600.0, 120),
        ("k99 complex lines 16 KB 300 px", {
            let mut s = "the quick brown fox jumps over the lazy dog, again and again. ".repeat(16 * 1024 / 62);
            s.insert(s.len() / 2, '\u{5d0}');
            s
        }, 300.0, 60),
    ];
    for (label, text, w, iters) in rows {
        let mut m = FontMetrics::new(FontStack::from_static(face_bytes(), None).expect("parses").with_shaping(Shaping::Complex));
        let mut f = Fold(0);
        let size = m.shape(&text, 16.0, 400.0, w, &mut f);
        println!("{label}: {} B, {} x {}, cluster fold {:016x}", text.len(), size.w, size.h, f.0);
        bench_cpu(label, iters, move || {
            let mut f = Fold(0);
            m.shape(&text, 16.0, 400.0, w, &mut f).h as u64 ^ f.0
        });
    }
}

#[cfg(not(feature = "shaping"))]
fn complex() {
    panic!("`complex` needs the benches `shaping` feature");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = args.is_empty();
    if all || args.iter().any(|a| a == "basic") {
        basic();
    }
    if all || args.iter().any(|a| a == "complex") {
        complex();
    }
}
