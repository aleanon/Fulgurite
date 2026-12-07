//! **One case fold for every search in the widgets** — M98/T98.36
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-widgets-other-3, Q13).
//!
//! The combobox filter folded ASCII only while type-ahead folded each
//! character by `char::to_lowercase`, so `"öl"` found nothing in
//! `"Ölberg"` that `'ö'` found. Both call `choose::same_fold` now
//! (`crates/fulgurite-widgets/tests/choose.rs` is the behaviour).
//!
//! Here a **site** is every method call named `eq_ignore_ascii_case`,
//! `to_ascii_lowercase`, `to_ascii_uppercase`, `to_lowercase` or
//! `to_uppercase` in `crates/fulgurite-widgets/src`, on any receiver (the
//! index reads method calls by name; `str`'s and `char`'s are both sites).
//! Each must be inside `same_fold`, the shared fold, or carry a
//! `// fold: <reason>` comment on its line or in the four lines above it
//! saying why it is not a search's comparison (a label shown in capitals)
//! or why ASCII is its contract.
//!
//! **What it cannot see** (the index's limits): a fold spelled without
//! these methods (a hand-written `b | 0x20`, a lookup table), and a call
//! a macro emits. Whether a reason is true is the reader's.

use fulgurite_source_index::{workspace_root, CallKind, Index};

const DIR: &str = "crates/fulgurite-widgets/src";
const FOLDS: [&str; 5] = ["eq_ignore_ascii_case", "to_ascii_lowercase", "to_ascii_uppercase", "to_lowercase", "to_uppercase"];

#[test]
fn every_case_fold_in_the_widgets_is_the_shared_one_or_says_why() {
    let root = workspace_root();
    let ix = Index::of_dirs(&root, &[DIR]);
    let mut sites: Vec<_> = ix.calls().into_iter().filter(|c| c.kind == CallKind::Method && FOLDS.contains(&c.callee.as_str())).collect();
    sites.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    println!("case-fold: {} files indexed under {DIR}; methods {FOLDS:?}", ix.files.len());
    let (mut shared, mut bad) = (0, Vec::new());
    for c in &sites {
        let what = format!("{}:{} `{}` in {}", c.file, c.line, c.callee, c.in_fn.as_deref().unwrap_or("(no fn)"));
        if c.in_fn.as_deref().is_some_and(|f| f == "same_fold" || f.ends_with("::same_fold")) {
            shared += 1;
            println!("site: {what}: the shared fold");
            continue;
        }
        let text = std::fs::read_to_string(root.join(&c.file)).expect("read");
        let lines: Vec<&str> = text.lines().collect();
        let reason = lines[c.line.saturating_sub(5)..c.line].iter().find_map(|l| l.split_once("// fold:").map(|(_, r)| r.trim().to_owned()));
        match reason {
            Some(r) if !r.is_empty() => println!("site: {what}: {r}"),
            _ => bad.push(format!("{what}: a case fold that is not `same_fold`, with no `// fold:` reason in the four lines above it")),
        }
    }
    println!("case-fold: {} sites, {shared} in same_fold (floor 1), {} without a reason (bound 0)", sites.len(), bad.len());
    assert!(shared >= 1, "setup: no call inside `same_fold` -- the index is blind, or the shared fold moved");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
