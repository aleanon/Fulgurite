//! The site logic of `tools/source-index/tests/line_breaks.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::collections::BTreeSet;

use std::path::Path;

use super::{Role, Scan, Target};
use crate::{line, Index};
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

/// The corpus's view: the literal role, with the predicate's characters
/// (read from the workspace), and the region role (a `'\n'` compared).
pub fn scan() -> Scan {
    Scan {
        name: "line_breaks",
        roles: &[Role::Literal, Role::Region],
        dir: DIR,
        targets: |root| predicate_set(&Index::of_files(root, &[PREDICATE_FILE])).into_iter().map(Target::character).collect(),
        site: "s.contains('\\n')",
        field_use: "",
        sites: Some(sites),
    }
}

/// Every file's sites, for the characters in `set`.
fn found<'a>(ix: &'a Index, set: &BTreeSet<char>) -> Vec<(&'a crate::File, Vec<Site>)> {
    let mut all = Vec::new();
    for f in &ix.files {
        let mut v = Sites { set, fns: Vec::new(), out: Vec::new() };
        v.visit_file(&f.ast);
        if !v.out.is_empty() {
            all.push((f, v.out));
        }
    }
    all
}

pub fn sites(root: &Path, dirs: &[&str], targets: &[Target]) -> Vec<super::Site> {
    let set: BTreeSet<char> = targets
        .iter()
        .filter_map(|t| t.subs.iter().find(|(k, _)| *k == "__RAW__").and_then(|(_, v)| v.chars().next()))
        .collect();
    let ix = Index::of_dirs(root, dirs);
    found(&ix, &set)
        .into_iter()
        .flat_map(|(f, out)| out.into_iter().map(|s| super::Site { file: f.path.clone(), line: s.line, what: format!("{} in `{}`", s.what, s.fn_name) }))
        .collect()
}

pub fn every_line_break_literal_in_the_widgets_asks_the_predicate_or_says_why(root: &std::path::Path) {
    let root = root.to_path_buf();
    let pred = Index::of_files(&root, &[PREDICATE_FILE]);
    let set = predicate_set(&pred);
    assert!(set.len() >= 7 && set.contains(&'\n') && set.contains(&'\u{2028}'), "setup: the predicate's set read as {set:?}");

    let ix = Index::of_dirs(&root, &[DIR]);
    let (mut n, mut fns, mut bad) = (0, BTreeSet::new(), Vec::new());
    for (f, out) in found(&ix, &set) {
        let src: Vec<String> = std::fs::read_to_string(root.join(&f.path)).unwrap().lines().map(str::to_owned).collect();
        for s in out {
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
