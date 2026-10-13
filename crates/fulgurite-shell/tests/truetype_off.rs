//! **A bare `cargo test -p fulgurite-shell` says what it did not run**
//! (M91/T91.1, R-scripts-gates-1).
//!
//! `truetype` is off by default, so a plain package test compiles every
//! `truetype` test to nothing and reports the rest green -- the "gate
//! never runs" shape (AGENT.md). This test exists only in that build. It
//! counts the `#[test]`s behind the feature, by reading `tests/` and the
//! manifest's `required-features`, and prints the count where a passing
//! run shows it: on the real stderr, which libtest's capture (it captures
//! the `print!` macros only) does not swallow.
#![cfg(not(feature = "truetype"))]

use std::io::Write;

/// `#[test]`s in `src` behind `truetype`: all of them under an inner
/// `#![cfg(...truetype...)]`, else those whose attribute run names it.
fn gated_tests(src: &str, whole_file: bool) -> usize {
    let lines: Vec<&str> = src.lines().map(str::trim).collect();
    let inner = whole_file
        || lines.iter().any(|l| l.starts_with("#![cfg(") && l.contains("feature = \"truetype\"") && !l.contains("not("));
    let mut n = 0;
    for (i, l) in lines.iter().enumerate() {
        if *l != "#[test]" {
            continue;
        }
        // The attributes stacked on this item, above and below `#[test]`.
        let mut j = i;
        while j > 0 && lines[j - 1].starts_with("#[") {
            j -= 1;
        }
        let mut k = i + 1;
        while k < lines.len() && lines[k].starts_with("#[") {
            k += 1;
        }
        let attrs = &lines[j..k];
        let gated = attrs.iter().any(|a| a.starts_with("#[cfg(") && a.contains("feature = \"truetype\"") && !a.contains("not("));
        if inner || gated {
            n += 1;
        }
    }
    n
}

#[test]
fn truetype_is_off_and_says_how_many_tests_that_compiled_out() {
    let root = env!("CARGO_MANIFEST_DIR");
    let manifest = std::fs::read_to_string(format!("{root}/Cargo.toml")).expect("Cargo.toml");
    // `[[test]]` targets that require the feature: cargo does not build them at all.
    let mut required = Vec::new();
    let mut name = None;
    for l in manifest.lines().map(str::trim) {
        if l == "[[test]]" {
            name = None;
        } else if let Some(v) = l.strip_prefix("name = ") {
            name = Some(v.trim_matches('"').to_string());
        } else if l.starts_with("required-features") && l.contains("\"truetype\"") {
            if let Some(n) = name.take() {
                required.push(n);
            }
        }
    }
    let (mut tests, mut files) = (0usize, 0usize);
    let mut dir: Vec<_> = std::fs::read_dir(format!("{root}/tests")).expect("tests/").flatten().collect();
    dir.sort_by_key(|e| e.file_name());
    for e in dir {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("rs") {
            continue;
        }
        let stem = p.file_stem().and_then(|x| x.to_str()).unwrap_or("").to_string();
        let src = std::fs::read_to_string(&p).unwrap_or_default();
        let n = gated_tests(&src, required.contains(&stem));
        if n > 0 {
            tests += n;
            files += 1;
        }
    }
    let _ = writeln!(
        std::io::stderr(),
        "fulgurite-shell: `truetype` is OFF -- {tests} tests in {files} files compiled to nothing \
         (run with --features truetype; `just ci` does)"
    );
    // A floor, so a parser that stopped matching cannot report a quiet 0:
    // at M91 the count was well over a hundred.
    assert!(tests >= 50, "counted only {tests} truetype-gated tests (bound >= 50): the scan has lost them");
}
