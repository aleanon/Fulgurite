//! The site logic of `tools/source-index/tests/diagnostic_lines.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::path::Path;

use super::{Role, Scan, Site, Target};
use crate::{line, macro_exprs, CallKind, Index};
use proc_macro2::{TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::Visit;

const DIRS: [&str; 2] = ["crates/fulgurite-winit/src", "crates/fulgurite-shell/src"];
const EXCLUDED: [&str; 1] = ["crates/fulgurite-shell/src/profile.rs"];
const PRINTS: [&str; 5] = ["eprintln", "eprint", "println", "print", "dbg"];
const HANDLES: [&str; 2] = ["stderr", "stdout"];

/// Whether `attrs` hold a `cfg` naming the `test` predicate: the ident
/// `test`, not a string such as `"test-hooks"`.
fn is_test(attrs: &[syn::Attribute]) -> bool {
    fn names_test(ts: TokenStream) -> bool {
        ts.into_iter().any(|t| match t {
            TokenTree::Ident(i) => i == "test",
            TokenTree::Group(g) => names_test(g.stream()),
            _ => false,
        })
    }
    attrs.iter().any(|a| {
        (a.path().is_ident("cfg") && names_test(quote::ToTokens::to_token_stream(&a.meta))) || a.path().is_ident("test")
    })
}

/// Print macros and the test-only line ranges of one file. Test code is
/// visited too, so the count of prints it holds shows the visitor sees
/// macros at all.
struct Sites {
    prints: Vec<(usize, String)>,
    tests: Vec<(usize, usize)>,
}

impl Sites {
    fn mark(&mut self, s: proc_macro2::Span) {
        self.tests.push((s.start().line, s.end().line));
    }
    fn mac(&mut self, mac: &syn::Macro) {
        let name = mac.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
        if PRINTS.contains(&name.as_str()) {
            self.prints.push((line(mac.path.span()), format!("{name}!")));
        }
        for e in macro_exprs(mac) {
            self.visit_expr(&e);
        }
    }
}

impl<'ast> Visit<'ast> for Sites {
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if is_test(&m.attrs) {
            self.mark(m.span());
        }
        syn::visit::visit_item_mod(self, m);
    }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        if is_test(&f.attrs) {
            self.mark(f.span());
        }
        syn::visit::visit_item_fn(self, f);
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        if is_test(&f.attrs) {
            self.mark(f.span());
        }
        syn::visit::visit_impl_item_fn(self, f);
    }
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        if is_test(&i.attrs) {
            self.mark(i.span());
        }
        syn::visit::visit_item_impl(self, i);
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        self.mac(m);
    }
}

/// The corpus's view: the region role (an `eprintln!` in each region) and
/// the call role (`std::io::stderr` and `stdout`).
pub fn scan() -> Scan {
    Scan {
        name: "diagnostic_lines",
        roles: &[Role::Call, Role::Region],
        dir: "crates/fulgurite-shell/src",
        targets: |_| HANDLES.iter().map(|h| Target::func(&format!("std::io::{h}"))).collect(),
        site: "eprintln!(\"x\")",
        field_use: "",
        sites: Some(sites),
    }
}

/// Every site outside test code, as `(file, line, what)`, and the count of
/// prints in test code skipped.
fn found(ix: &Index) -> (Vec<(String, usize, String)>, usize) {
    let mut sites: Vec<(String, usize, String)> = Vec::new();
    let mut tested = 0;
    // A handle called, or named by value (`let h = io::stderr;`).
    let calls: Vec<_> = ix.calls().into_iter().chain(ix.refs()).collect();
    for f in ix.files.iter().filter(|f| !EXCLUDED.contains(&f.path.as_str())) {
        let mut s = Sites { prints: Vec::new(), tests: Vec::new() };
        s.visit_file(&f.ast);
        let calls = calls.iter().filter(|c| c.file == f.path && matches!(c.kind, CallKind::Path | CallKind::Ref) && HANDLES.contains(&c.callee.as_str()));
        let handles: Vec<(usize, String)> = calls.map(|c| (c.line, format!("{}()", c.path.join("::")))).collect();
        for (at, what) in s.prints.into_iter().chain(handles) {
            if s.tests.iter().any(|&(a, b)| a <= at && at <= b) {
                tested += 1;
            } else {
                sites.push((f.path.clone(), at, what));
            }
        }
    }
    sites.sort();
    sites.dedup();
    (sites, tested)
}

pub fn sites(root: &Path, dirs: &[&str], _targets: &[Target]) -> Vec<Site> {
    found(&Index::of_dirs(root, dirs)).0.into_iter().map(|(file, line, what)| Site { file, line, what }).collect()
}

pub fn every_print_in_the_window_and_shell_is_the_hook_or_says_why(root: &std::path::Path) {
    let root = root.to_path_buf();
    let ix = Index::of_dirs(&root, &DIRS);
    let (sites, tested) = found(&ix);
    println!("diagnostic-lines: {} files indexed under {DIRS:?} ({EXCLUDED:?} excluded); {tested} print(s) in test code skipped", ix.files.len());
    let mut bad = Vec::new();
    for (file, at, what) in &sites {
        let text = std::fs::read_to_string(root.join(file)).expect("read");
        let lines: Vec<&str> = text.lines().collect();
        let reason = lines[at.saturating_sub(5)..*at].iter().find_map(|l| l.split_once("// stderr:").map(|(_, r)| r.trim().to_owned()));
        match reason {
            Some(r) if !r.is_empty() => println!("site: {file}:{at} `{what}`: {r}"),
            _ => bad.push(format!(
                "{file}:{at} `{what}`: a print outside the program's diagnostic hook, with no `// stderr:` reason in the four lines above it"
            )),
        }
    }
    println!("diagnostic-lines: {} sites outside tests, {} without a reason (bound 0)", sites.len(), bad.len());
    assert!(tested >= 1, "setup: no print in test code was seen -- the index is blind to macros");
    assert!(
        sites.iter().any(|(f, _, w)| f.ends_with("program.rs") && w == "eprintln!"),
        "setup: the default hook's own eprintln! was not seen"
    );
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
