//! `--bin costs-m98c`: M98c's CPU-clock arms (`docs/results-costs-m98c.md`).
//!
//! ```text
//! cargo run --release -p benches --features shaping --bin costs-m98c -- [place]...
//! ```
//!
//! Each prints its rows on the **thread's CPU clock** ([`bench_cpu`]), with
//! the counts its section's bound reads beside them. One invocation is one
//! sample: the kill rules are judged on eight invocations a side,
//! interleaved one at a time with a placement control (protocol rule 5,
//! `docs/plan-review-fixes-f0cbf519.md` §1). Nothing here is a gate; the
//! gates are the tests each section names.
//!
//! - `place` (T98.25, R-m-widgets-text-2; needs `shaping`): `Shaper::shape`
//!   over the pinned face at 16 px: 26 KB of `abc שלום ` wrapped at 300 px
//!   and 36 KB of Hebrew unwrapped (the kill rule's rows), and 13 KB of the
//!   mixed text unwrapped (the cost itself).
//! - `glass` (T98.27, R-m-gpu-3): `software::blur_plan` then
//!   `software::full_res_windows`, what the GPU's `collect` runs for every
//!   glass panel of every region of every frame, at `Material::FROSTED`'s
//!   blur times the display scale 1, 2 and 3, and at σ 40.

use benches::bench_cpu;

/// The shell's pinned test face (`crates/fulgurite-shell/tests/fonts`), so
/// every machine measures the same glyphs.
#[cfg_attr(not(feature = "shaping"), allow(dead_code))]
fn face_bytes() -> &'static [u8] {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../crates/fulgurite-shell/tests/fonts/DejaVuSans.ttf");
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("pinned face not found: {path}: {e}"));
    Box::leak(bytes.into_boxed_slice())
}

#[cfg(feature = "shaping")]
fn place() {
    use fulgurite_text::{FaceSource, ShapedRun, Shaper};
    struct One(&'static [u8]);
    impl FaceSource for One {
        fn face_for(&self, ch: char, _weight: f32) -> (u8, char) {
            (0, ch)
        }
        fn bytes(&self, face: u8) -> Option<(&'static [u8], u32)> {
            (face == 0).then_some((self.0, 0))
        }
    }
    let src = One(face_bytes());
    let mut sh = Shaper::new();
    let mut out = ShapedRun::new();
    let fill = |unit: &str, bytes: usize| unit.repeat(bytes.div_ceil(unit.len()));
    let mixed = "abc \u{5e9}\u{5dc}\u{5d5}\u{5dd} ";
    let rows: [(&str, String, f32, usize); 3] = [
        ("t98.25 mixed 26 KB wrapped 300 px", fill(mixed, 26_000), 300.0, 105),
        ("t98.25 hebrew 36 KB unwrapped", fill("\u{5e9}\u{5dc}\u{5d5}\u{5dd} ", 36_000), f32::INFINITY, 105),
        ("t98.25 mixed 13 KB unwrapped", fill(mixed, 13_000), f32::INFINITY, 42),
    ];
    for (label, text, max_w, iters) in &rows {
        sh.shape(&src, text, 16.0, 400.0, *max_w, &mut out);
        // What the shaper answered, folded: base, fix and control must print
        // the same sum, or the fix changed the layout and not only its cost.
        let sum = out.glyphs.iter().fold(0u64, |h, g| {
            h.rotate_left(5) ^ u64::from(g.key.index) ^ u64::from(g.x.to_bits()) << 16 ^ u64::from(g.line) << 48
        }) ^ out.clusters.iter().fold(0u64, |h, c| h.rotate_left(7) ^ u64::from(c.byte) ^ u64::from(c.x.to_bits()) << 20);
        println!(
            "{label}: {} B, {} lines, {} glyphs, {} clusters, layout sum {sum:016x}",
            text.len(),
            out.line_count(),
            out.glyphs.len(),
            out.clusters.len()
        );
        bench_cpu(label, *iters, || {
            sh.shape(&src, text, 16.0, 400.0, *max_w, &mut out);
            out.glyphs.len() as u64
        });
    }
}

fn glass() {
    use fulgurite_shell::software::{blur_plan, full_res_windows};
    let frosted = fulgurite::display::Material::FROSTED.blur;
    for (label, sigma) in [
        ("t98.27 windows, FROSTED at scale 1", frosted),
        ("t98.27 windows, FROSTED at scale 2", frosted * 2.0),
        ("t98.27 windows, FROSTED at scale 3", frosted * 3.0),
        ("t98.27 windows, sigma 40", 40.0),
    ] {
        let (k, d, _) = blur_plan(sigma);
        println!("{label}: sigma {sigma}, k {k}, d {d}, windows {:?}", full_res_windows(k, d, 1920));
        bench_cpu(label, 42_000, || {
            let (k, d, _) = blur_plan(std::hint::black_box(sigma));
            full_res_windows(k, d, 1920)[2].0 as u64
        });
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = ["place", "glass"];
    let which: Vec<&str> = if args.is_empty() { all.to_vec() } else { args.iter().map(String::as_str).collect() };
    for w in which {
        match w {
            #[cfg(feature = "shaping")]
            "place" => place(),
            "glass" => glass(),
            other => panic!("unknown arm `{other}` (or its feature is off): one of {all:?}"),
        }
    }
}
