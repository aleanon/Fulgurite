//! The site logic of `tools/source-index/tests/ident_from_string.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::path::Path;

use super::{Role, Scan, Site, Target};
use crate::{line, CallKind, Index};
use syn::visit::Visit;

const DIR: &str = "crates/fulgurite-macros/src";

struct Formats(Vec<(String, usize)>, String);

impl<'ast> Visit<'ast> for Formats {
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        if m.path.segments.last().is_some_and(|s| s.ident == "format_ident") {
            self.0.push((self.1.clone(), line(m.path.segments.last().unwrap().ident.span())));
        }
        syn::visit::visit_macro(self, m);
    }
}

/// The corpus's view: the call role, with `Ident::new` (a `format_ident!`
/// is a macro, not a call, and is no corpus member).
pub fn scan() -> Scan {
    Scan { name: "ident_from_string", roles: &[Role::Call], dir: DIR, targets, site: "", field_use: "", sites: Some(sites) }
}

fn targets(_: &Path) -> Vec<Target> {
    vec![Target::assoc("proc_macro2::Ident", "new")]
}

/// Every site: an `Ident::new` call and a `format_ident!`, as
/// `(file, line, what)`.
fn found(ix: &Index) -> Vec<(String, usize, String)> {
    let mut sites: Vec<(String, usize, String)> = Vec::new();
    // A call, or `Ident::new` named by value (`map(Ident::new)`).
    for c in ix.calls().into_iter().chain(ix.refs()) {
        let is_new = matches!(c.kind, CallKind::Path | CallKind::Ref)
            && c.callee == "new"
            && c.path.len() >= 2
            && c.path[c.path.len() - 2] == "Ident";
        if is_new {
            sites.push((c.file.clone(), c.line, format!("`{}`", c.path.join("::"))));
        }
    }
    for file in &ix.files {
        let mut v = Formats(Vec::new(), file.path.clone());
        v.visit_file(&file.ast);
        sites.extend(v.0.into_iter().map(|(f, l)| (f, l, "`format_ident!`".to_owned())));
    }
    sites.sort();
    sites
}

pub fn sites(root: &Path, dirs: &[&str], _targets: &[Target]) -> Vec<Site> {
    found(&Index::of_dirs(root, dirs)).into_iter().map(|(file, line, what)| Site { file, line, what }).collect()
}

pub fn every_ident_built_from_a_string_says_why_the_string_is_one(root: &std::path::Path) {
    let root = root.to_path_buf();
    let ix = Index::of_dirs(&root, &[DIR]);
    let sites = found(&ix);
    println!("ident-from-string: {} files indexed under {DIR}", ix.files.len());
    let mut bad = Vec::new();
    for (file, at, what) in &sites {
        let text = std::fs::read_to_string(root.join(file)).expect("read");
        let lines: Vec<&str> = text.lines().collect();
        let from = at.saturating_sub(5);
        let reason = lines[from..*at].iter().find_map(|l| l.split_once("// ident:").map(|(_, r)| r.trim().to_owned()));
        match reason {
            Some(r) if !r.is_empty() => println!("site: {file}:{at} {what}: {r}"),
            _ => bad.push(format!("{file}:{at}: {what} builds an identifier from a string with no `// ident:` reason in the four lines above it")),
        }
    }
    println!("ident-from-string: {} sites in {DIR}, {} without a reason (bound 0)", sites.len(), bad.len());
    assert!(sites.len() >= 5, "setup: found {} sites, expected at least 5 -- the index is blind", sites.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
