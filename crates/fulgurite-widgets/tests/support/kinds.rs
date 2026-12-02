//! **Every `Widget::KIND` the framework ships, read from its source** —
//! M94/T94.12 (R-h-widgets-1).
//!
//! `style_reads.rs` claimed "every kind in both crates, measured" and
//! measured 38 of 86; `audit_is_inert.rs`'s sweep claimed "every leaf kind
//! the widget crate ships" and left out ten (M94/T94.17). Both lists were
//! written from memory. This one is not: it reads every `.rs` file under
//! `crates/fulgurite/src` and `crates/fulgurite-widgets/src` and collects
//! the string literals of every `const KIND: &'static str = ...;`
//! (a plain literal, an `if` or a `match` over a const parameter). A
//! forward (`W::KIND`, `K::KIND`) names no kind of its own, and the
//! derive's `#name_str` is the application's ident, which the gates
//! measure through their own derived fixtures.
//!
//! **Scope: the two framework crates.** A widget an example, a fixture or a
//! test defines is the application's, and its mask is that author's claim.
//!
//! Shared by path (`#[path]`) so both gates read one table.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The crates whose kinds are the framework's, relative to the workspace.
pub const CRATES: [&str; 2] = ["crates/fulgurite/src", "crates/fulgurite-widgets/src"];

fn workspace() -> PathBuf {
    // Both users live one level under `crates/`.
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .map(|e| e.expect("a directory entry").path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Every kind string, with the `file:line` of the `const KIND` that names
/// it (a kind named twice keeps both sites).
pub fn framework_kinds() -> BTreeMap<String, Vec<String>> {
    let root = workspace();
    let mut files = Vec::new();
    for c in CRATES {
        rust_files(&root.join(c), &mut files);
    }
    let mut kinds: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for f in &files {
        let src = std::fs::read_to_string(f).expect("a readable source file");
        let lines: Vec<&str> = src.lines().collect();
        for (n, line) in lines.iter().enumerate() {
            let Some(at) = line.find("const KIND: &'static str") else { continue };
            let mut expr = line[at..].to_owned();
            if !expr.contains('=') {
                // A trait's declaration (`const KIND: &'static str;`).
                continue;
            }
            let mut k = n;
            while !expr.contains(';') {
                k += 1;
                expr.push_str(lines.get(k).expect("a `const KIND` ends with `;`"));
            }
            let body = &expr[expr.find('=').unwrap() + 1..expr.find(';').unwrap()];
            let site = format!("{}:{}", f.strip_prefix(&root).unwrap_or(f).display(), n + 1);
            for (j, part) in body.split('"').enumerate() {
                if j % 2 == 1 {
                    kinds.entry(part.to_owned()).or_default().push(site.clone());
                }
            }
        }
    }
    kinds
}
