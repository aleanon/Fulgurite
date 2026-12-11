//! The site logic of `tools/source-index/tests/coverage_consumers.rs`, whose
//! header says what the scan holds and what it cannot see (M100/T100.24).

use std::path::Path;

use super::{Role, Scan, Site, Target};
use crate::{Call, CallKind, Index};

/// The directory the corpus writes into; the scan itself reads every
/// `crates/*/src`.
const DIR: &str = "crates/fulgurite-shell/src";

/// **Every consumer of a `TextPaint::coverage` slice, with the hostile
/// case that drives it**: the function calling `coverage`, the test file
/// and test that hands it a short slice (and the other edges the contract
/// allows). A consumer named here whose call is gone is refused, as is a
/// call in a function not named here.
pub const CONSUMERS: &[(&str, &str, &str, &str)] = &[
    (
        "crates/fulgurite-shell/src/software.rs",
        "draw_uncached",
        "crates/fulgurite-wgpu/tests/hostile_seams.rs",
        "a_short_coverage_slice_draws_what_it_covers_on_both_backends",
    ),
    (
        "crates/fulgurite-shell/src/glyphs.rs",
        "fill_miss",
        "crates/fulgurite-wgpu/tests/hostile_seams.rs",
        "a_short_coverage_slice_draws_what_it_covers_on_both_backends",
    ),
    (
        "crates/fulgurite-wgpu/src/lib.rs",
        "glyphs",
        "crates/fulgurite-wgpu/tests/hostile_seams.rs",
        "a_short_coverage_slice_draws_what_it_covers_on_both_backends",
    ),
    (
        "crates/fulgurite-device/src/lib.rs",
        "run_chunked",
        "crates/fulgurite-device/tests/parity.rs",
        "a_short_coverage_slice_draws_what_it_covers_on_the_band",
    ),
];

/// The corpus's view: the call role, with `coverage` on `TextPaint`.
pub fn scan() -> Scan {
    Scan { name: "coverage_consumers", roles: &[Role::Call], dir: DIR, targets, site: "", field_use: "", sites: Some(sites) }
}

fn targets(_: &Path) -> Vec<Target> {
    vec![Target::method("coverage", "dyn TextPaint", "TextPaint", "TextPaint")]
}

/// The calls of `coverage` under `dirs`: as a method, a path call
/// (`TextPaint::coverage(p, ..)`, qualified forms) and by value.
fn calls(root: &Path, dirs: &[&str]) -> Vec<Call> {
    let ix = Index::of_dirs(root, dirs);
    let mut sites: Vec<_> = ix
        .calls()
        .into_iter()
        .chain(ix.refs())
        .filter(|c| matches!(c.kind, CallKind::Method | CallKind::Path | CallKind::Ref) && c.callee == "coverage")
        .collect();
    sites.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    sites
}

/// Every site: a call of `coverage`.
pub fn sites(root: &Path, dirs: &[&str], _: &[Target]) -> Vec<Site> {
    calls(root, dirs).into_iter().map(|c| Site { file: c.file, line: c.line, what: c.callee }).collect()
}

/// `crates/*/src`, every one.
fn crate_srcs(root: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(root.join("crates"))
        .expect("crates/")
        .flatten()
        .map(|e| format!("crates/{}/src", e.file_name().to_string_lossy()))
        .filter(|d| root.join(d).is_dir())
        .collect();
    out.sort();
    out
}

pub fn every_coverage_consumer_runs_the_hostile_seam(root: &Path) {
    let dirs = crate_srcs(root);
    let dirs: Vec<&str> = dirs.iter().map(String::as_str).collect();
    let sites = calls(root, &dirs);
    let mut bad = Vec::new();
    let mut seen = vec![0usize; CONSUMERS.len()];
    for c in &sites {
        let f = c.in_fn.as_deref().unwrap_or("(no fn)");
        let what = format!("{}:{} `coverage` in {f}", c.file, c.line);
        match CONSUMERS.iter().position(|(file, func, _, _)| *file == c.file && (f == *func || f.ends_with(&format!("::{func}")))) {
            Some(k) => {
                seen[k] += 1;
                println!("site: {what}: driven by {}", CONSUMERS[k].3);
            }
            None => bad.push(format!(
                "{what}: a consumer of a `TextPaint::coverage` slice not in `CONSUMERS` \
                 (tools/source-index/src/scans/coverage_consumers.rs): name it with the hostile case that hands it a short slice"
            )),
        }
    }
    for (k, (file, func, test_file, test)) in CONSUMERS.iter().enumerate() {
        if seen[k] == 0 {
            bad.push(format!("`{func}` in {file} is in `CONSUMERS` and calls `coverage` no longer: take it out"));
        }
        let text = std::fs::read_to_string(root.join(test_file)).unwrap_or_default();
        if !text.contains(&format!("fn {test}(")) {
            bad.push(format!("`{func}`'s hostile case `{test}` is not in {test_file}"));
        }
    }
    println!(
        "coverage-consumers: {} crate src dirs indexed; {} calls of `coverage` in {} consumers (each with a hostile case), {} problems (bound 0)",
        dirs.len(),
        sites.len(),
        CONSUMERS.len(),
        bad.len()
    );
    assert!(dirs.len() >= 8 && !sites.is_empty(), "setup: {} dirs, {} sites -- the scan is blind", dirs.len(), sites.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
