//! **A window's lines go through the program's hook** — M98/T98.34
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-platform-3; its shell
//! siblings R-m-close-8).
//!
//! `Program::on_diagnostic` says the window's diagnostics go to the hook,
//! and three lines of the window crate (the tray that did not start, a
//! dropped software present, the GPU's path-mask line) and three of the
//! shell (a live `.lss` that did not read, a `FULGURITE_FONT` naming no
//! face, a source with no face) went to stderr behind it. The behaviour is
//! `crates/fulgurite-winit/src/tray.rs`'s unit test and
//! `crates/fulgurite-shell/tests/window_diagnostics.rs`.
//!
//! Here a **site** is any `eprintln!`, `eprint!`, `println!`, `print!` or
//! `dbg!` (matched by the macro path's last segment, so `std::eprintln!`
//! is one), and any path call ending in `stderr` or `stdout`
//! (`std::io::stderr()`, a `use`d alias resolved), in
//! `crates/fulgurite-winit/src` and `crates/fulgurite-shell/src`, outside
//! `#[cfg(test)]` modules and functions (a `cfg` naming the `test`
//! predicate, not a feature such as `test-hooks`). Each must carry a
//! `// stderr: <reason>` comment on its line or in the four lines above it:
//! the default hook itself, or a line that cannot wait for one.
//! `crates/fulgurite-shell/src/profile.rs` is excluded: a measurement
//! tool run by a recipe, which prints its table by design.
//!
//! **What it cannot see** (the index's limits): a print a macro emits
//! (`say!` is the hook, so its body is not a site), a write through a
//! handle obtained elsewhere (`std::fs::File` on fd 2), and a library the
//! crates call that prints. Whether a reason is true is the reader's.

use fulgurite_source_index::{line, macro_exprs, workspace_root, CallKind, Index};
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

#[test]
fn every_print_in_the_window_and_shell_is_the_hook_or_says_why() {
    let root = workspace_root();
    let ix = Index::of_dirs(&root, &DIRS);
    let mut sites: Vec<(String, usize, String)> = Vec::new();
    let mut tested = 0;
    for f in ix.files.iter().filter(|f| !EXCLUDED.contains(&f.path.as_str())) {
        let mut s = Sites { prints: Vec::new(), tests: Vec::new() };
        s.visit_file(&f.ast);
        let calls = ix.calls().into_iter().filter(|c| c.file == f.path && c.kind == CallKind::Path && HANDLES.contains(&c.callee.as_str()));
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
