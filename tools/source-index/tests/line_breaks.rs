//! **Every line-break literal in the widgets crate asks the predicate or
//! says why it need not** — M98/T98.6's index half
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-widgets-text-1, rule 13).
//!
//! `fulgurite::text::ends_line` names the characters every measurer breaks
//! a line at (`crates/fulgurite-shell/tests/line_ends.rs` reads the set
//! from the measurers). A widget that splits, searches or compares by one
//! of them alone, `'\n'` most often, reads a different set of lines than
//! the measurer lays out: U+2028 reached single-line fields that way.
//!
//! So here a **site** is any literal in `crates/fulgurite-widgets/src`,
//! outside `#[cfg(test)]` modules, that is or holds an `ends_line`
//! character (the set read from the predicate's own body, not listed): a
//! char literal or a string literal, in an expression, a pattern or a
//! macro's tokens, whatever method it is handed to (`split`, `find`,
//! `rfind`, `matches`, `rsplit`, `push`, `==`, ..); and every call of a
//! method named `lines`, whose breaks are `str::lines`' own. Each site must
//! sit in a function with a `// line-break: <reason>` comment above it in
//! that function: why the text it reads can hold only that break (a
//! filter's guarantee), or why it writes one (a filter's output). A site
//! that should ask the predicate is rewritten to.
//!
//! **What it cannot see**: a line break computed at run time
//! (`char::from_u32(10)`), and whether the reason is true; the behaviour
//! for the reasons the fields give is
//! `crates/fulgurite-widgets/tests/set_line_ends.rs` and the event
//! matrix's line-break column.

use std::collections::BTreeSet;

use fulgurite_source_index::{line, workspace_root, Index};
use proc_macro2::{TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::Visit;

const DIR: &str = "crates/fulgurite-widgets/src";
const PREDICATE_FILE: &str = "crates/fulgurite/src/text.rs";

/// The predicate's characters, from the char literals in its body.
fn predicate_set(ix: &Index) -> BTreeSet<char> {
    let f = ix.file(PREDICATE_FILE).expect("text.rs");
    let def = f
        .ast
        .items
        .iter()
        .find_map(|i| if let syn::Item::Fn(f) = i { (f.sig.ident == "ends_line").then_some(f) } else { None })
        .expect("setup: no `fn ends_line` in core's text.rs");
    let mut set = BTreeSet::new();
    fn chars(ts: TokenStream, set: &mut BTreeSet<char>) {
        for t in ts {
            match t {
                TokenTree::Literal(l) => {
                    if let Ok(syn::Lit::Char(c)) = syn::parse_str::<syn::Lit>(&l.to_string()) {
                        set.insert(c.value());
                    }
                }
                TokenTree::Group(g) => chars(g.stream(), set),
                _ => {}
            }
        }
    }
    chars(quote::ToTokens::to_token_stream(&def.block), &mut set);
    set
}

struct Site {
    line: usize,
    what: String,
    /// The enclosing function's first line, or 0 outside one.
    fn_line: usize,
    fn_name: String,
}

struct Sites<'a> {
    set: &'a BTreeSet<char>,
    fns: Vec<(usize, String)>,
    out: Vec<Site>,
}

impl Sites<'_> {
    fn holds(&self, l: &syn::Lit) -> Option<String> {
        match l {
            syn::Lit::Char(c) if self.set.contains(&c.value()) => Some(format!("{:?}", c.value())),
            syn::Lit::Str(s) if s.value().chars().any(|c| self.set.contains(&c)) => Some(format!("{:?}", s.value())),
            _ => None,
        }
    }

    fn push(&mut self, at: proc_macro2::Span, what: String) {
        let (fn_line, fn_name) = self.fns.last().cloned().unwrap_or((0, String::new()));
        self.out.push(Site { line: line(at), what, fn_line, fn_name });
    }

    fn tokens(&mut self, ts: TokenStream) {
        for t in ts {
            match t {
                TokenTree::Literal(l) => {
                    if let Ok(lit) = syn::parse_str::<syn::Lit>(&l.to_string()) {
                        if let Some(w) = self.holds(&lit) {
                            self.push(l.span(), format!("{w} in a macro"));
                        }
                    }
                }
                TokenTree::Group(g) => self.tokens(g.stream()),
                _ => {}
            }
        }
    }
}

fn is_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| a.path().is_ident("cfg") && quote::ToTokens::to_token_stream(&a.meta).to_string().contains("test"))
}

impl<'ast> Visit<'ast> for Sites<'_> {
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if !is_test(&m.attrs) {
            syn::visit::visit_item_mod(self, m);
        }
    }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        if is_test(&f.attrs) {
            return;
        }
        self.fns.push((line(f.span()), f.sig.ident.to_string()));
        syn::visit::visit_item_fn(self, f);
        self.fns.pop();
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        if is_test(&f.attrs) {
            return;
        }
        self.fns.push((line(f.span()), f.sig.ident.to_string()));
        syn::visit::visit_impl_item_fn(self, f);
        self.fns.pop();
    }
    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        self.fns.push((line(f.span()), f.sig.ident.to_string()));
        syn::visit::visit_trait_item_fn(self, f);
        self.fns.pop();
    }
    fn visit_expr_closure(&mut self, c: &'ast syn::ExprClosure) {
        // A closure is its enclosing function's: its reason is there.
        syn::visit::visit_expr_closure(self, c);
    }
    fn visit_attribute(&mut self, _: &'ast syn::Attribute) {
        // A doc comment is an attribute; prose is not a site.
    }
    fn visit_lit(&mut self, l: &'ast syn::Lit) {
        if let Some(w) = self.holds(l) {
            self.push(l.span(), w);
        }
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        self.tokens(m.tokens.clone());
    }
    fn visit_expr_method_call(&mut self, c: &'ast syn::ExprMethodCall) {
        if c.method == "lines" && c.args.is_empty() {
            self.push(c.method.span(), "`.lines()`".into());
        }
        syn::visit::visit_expr_method_call(self, c);
    }
}

#[test]
fn every_line_break_literal_in_the_widgets_asks_the_predicate_or_says_why() {
    let root = workspace_root();
    let pred = Index::of_files(&root, &[PREDICATE_FILE]);
    let set = predicate_set(&pred);
    assert!(set.len() >= 7 && set.contains(&'\n') && set.contains(&'\u{2028}'), "setup: the predicate's set read as {set:?}");

    let ix = Index::of_dirs(&root, &[DIR]);
    let (mut n, mut fns, mut bad) = (0, BTreeSet::new(), Vec::new());
    for f in &ix.files {
        let mut v = Sites { set: &set, fns: Vec::new(), out: Vec::new() };
        v.visit_file(&f.ast);
        if v.out.is_empty() {
            continue;
        }
        let src: Vec<String> = std::fs::read_to_string(root.join(&f.path)).unwrap().lines().map(str::to_owned).collect();
        for s in v.out {
            n += 1;
            // Outside a function (a site in a macro's tokens), the three
            // lines above it.
            let lo = if s.fn_line == 0 { s.line.saturating_sub(3).max(1) } else { s.fn_line };
            let said = (lo..=s.line).any(|k| {
                src.get(k - 1)
                    .and_then(|l| l.trim_start().strip_prefix("// line-break:"))
                    .is_some_and(|r| !r.trim().is_empty())
            });
            println!("site: {}:{} {} in `{}`{}", f.path, s.line, s.what, s.fn_name, if said { "" } else { " -- NO REASON" });
            if said {
                fns.insert(format!("{}:{}", f.path, s.fn_name));
            } else {
                bad.push(format!(
                    "{}:{} {} in `{}` reads or writes a line break by itself: ask `fulgurite::text::ends_line`, or say why it need not in a `// line-break:` comment above it in the function",
                    f.path, s.line, s.what, s.fn_name
                ));
            }
        }
    }
    println!("line-breaks: {n} sites in {DIR} (predicate {set:?}), {} functions say why", fns.len());
    assert!(n >= 10, "setup: {n} sites -- the scan is blind");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
