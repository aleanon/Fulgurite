//! The site logic of `tools/source-index/tests/case_fold.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::path::Path;

use super::{Role, Scan, Site, Target};
use crate::{Call, CallKind, Index};

const DIR: &str = "crates/fulgurite-widgets/src";
const FOLDS: [&str; 5] = ["eq_ignore_ascii_case", "to_ascii_lowercase", "to_ascii_uppercase", "to_lowercase", "to_uppercase"];

/// The corpus's view: the call role, with the five folds on `str`.
pub fn scan() -> Scan {
    Scan { name: "case_fold", roles: &[Role::Call], dir: DIR, targets, site: "", field_use: "", sites: Some(sites) }
}

fn targets(_: &Path) -> Vec<Target> {
    FOLDS.iter().map(|f| Target::method(f, "str", "str", "Fold")).collect()
}

/// The fold calls under `dirs` naming a target, through the library's call
/// role: a method call, a path call (`str::to_ascii_lowercase(x)`, a
/// qualified `<str>::f` or `<str as Tr>::f`) and a fold named by value
/// (`flat_map(char::to_lowercase)`, [`Index::refs`]) (M100/T100.12,
/// R-o-gates-1: method calls alone were read until then).
fn calls(root: &Path, dirs: &[&str], targets: &[&str]) -> Vec<Call> {
    let ix = Index::of_dirs(root, dirs);
    let mut sites: Vec<_> = ix.calls().into_iter().chain(ix.refs()).filter(|c| matches!(c.kind, CallKind::Method | CallKind::Path | CallKind::Ref) && targets.contains(&c.callee.as_str())).collect();
    sites.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    sites
}

/// Every site: a call of a target fold.
pub fn sites(root: &Path, dirs: &[&str], targets: &[Target]) -> Vec<Site> {
    let names: Vec<&str> = targets.iter().map(|t| t.name.as_str()).collect();
    calls(root, dirs, &names).into_iter().map(|c| Site { file: c.file, line: c.line, what: c.callee }).collect()
}

pub fn every_case_fold_in_the_widgets_is_the_shared_one_or_says_why(root: &std::path::Path) {
    let root = root.to_path_buf();
    let sites = calls(&root, &[DIR], &FOLDS);
    println!("case-fold: {} files indexed under {DIR}; folds {FOLDS:?}, called as a method, a path or by value", Index::of_dirs(&root, &[DIR]).files.len());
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
        let others: Vec<usize> = sites.iter().filter(|d| d.file == c.file).map(|d| d.line).collect();
        let reason = super::reason_above(&lines, c.line, "// fold:", 4, &others);
        match reason {
            Some(r) if !r.is_empty() => println!("site: {what}: {r}"),
            _ => bad.push(format!("{what}: a case fold that is not `same_fold`, with no `// fold:` reason in the four lines above it")),
        }
    }
    println!("case-fold: {} sites, {shared} in same_fold (floor 1), {} without a reason (bound 0)", sites.len(), bad.len());
    assert!(shared >= 1, "setup: no call inside `same_fold` -- the index is blind, or the shared fold moved");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
