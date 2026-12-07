//! **Every identifier the macros build from a string says why the string
//! is one** — M98/T98.23 (`docs/plan-review-fixes-f0cbf519.md`,
//! R-m-agent-reload-macros-2).
//!
//! `syn::Ident::new` panics on a string that is not an identifier, and
//! `"r#type"`, what a raw field's `to_string()` gives, is not one: the
//! `StaticTree` derive rebuilt each field's name that way and panicked on
//! `struct Ui { r#type: Label }`. The expansion keeps the field's own
//! `syn::Ident` now (`crates/fulgurite-macros/tests/ui/pass_raw_ident.rs`
//! is the behaviour, for every derive).
//!
//! Here a **site** is every call of `Ident::new` (any path that resolves
//! to one: `syn::Ident::new`, `proc_macro2::Ident::new`, a `use` rename)
//! and every `format_ident!` in `crates/fulgurite-macros/src`. Each must
//! carry a `// ident: <reason>` comment on its line or in the four lines
//! above it: where the string comes from, and why it is always an
//! identifier (a name the derive chooses, a table of the core's names). A
//! string that can come from the user's source (a field's or a variant's
//! name) is not a reason: keep the token.
//!
//! **What it cannot see** (the index's limits): an identifier a `quote!`
//! spells from a string some other way, and `Ident::new_raw`, which is
//! deliberately not a site (it accepts what a raw name prints as). Whether
//! the reason is true is the reader's; the pass case is the behaviour.

use fulgurite_source_index::{line, workspace_root, CallKind, Index};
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

#[test]
fn every_ident_built_from_a_string_says_why_the_string_is_one() {
    let root = workspace_root();
    let ix = Index::of_dirs(&root, &[DIR]);
    let mut sites: Vec<(String, usize, String)> = Vec::new();
    for c in ix.calls() {
        let is_new = c.kind == CallKind::Path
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
    println!("ident-from-string: {} files indexed under {DIR}", ix.files.len());
    sites.sort();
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
