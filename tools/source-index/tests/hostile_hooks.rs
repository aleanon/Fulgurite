//! **The hostile widget implements every `Node` hook a widget author
//! writes** — M98/T98.4's index half (`docs/plan-review-fixes-f0cbf519.md`,
//! R-m-shell-1, rule 13).
//!
//! `crates/fulgurite-shell/tests/session_guard.rs` runs every `Session`
//! entry against a session whose application and widget hooks panic when
//! armed, and classes each entry by whether it reached one. That proves
//! only what its hooks cover: a `Node` method the hostile widget leaves to
//! its provided body runs nothing that can panic, so an entry reaching it
//! unguarded would read "unreached" and pass.
//!
//! So here every method of `trait Node` (read from the core's source, not
//! listed) must be either
//!
//! - **overridden in `impl Node for Hostile`** with a body that calls
//!   `fire("<its own name>")`, or
//! - **written by `leaf_common!`** (the framework's macro every leaf uses,
//!   read with the macros it invokes), which is framework code: a widget
//!   author does not write it. Its `observe_walk` calls `Node::observe`,
//!   which is the hostile's.
//!
//! **What it cannot see**: a hook reached through another trait (the
//! application's hooks are `App`'s, listed in the test by hand), and
//! whether an entry's setup puts the session where a hook is reachable,
//! which is the behaviour test's.

use std::collections::{BTreeMap, BTreeSet};

use fulgurite_source_index::{workspace_root, Index};
use proc_macro2::{TokenStream, TokenTree};
use syn::visit::Visit;

const TRAIT_FILE: &str = "crates/fulgurite/src/widget.rs";
const MACRO_FILE: &str = "crates/fulgurite/src/ops.rs";
const TEST_FILE: &str = "crates/fulgurite-shell/tests/session_guard.rs";

/// Every `fn name` in `ts`, and every `$crate::name!` it invokes.
fn fns_and_calls(ts: TokenStream, fns: &mut BTreeSet<String>, calls: &mut BTreeSet<String>) {
    let toks: Vec<TokenTree> = ts.into_iter().collect();
    for (k, t) in toks.iter().enumerate() {
        match t {
            TokenTree::Ident(i) if i == "fn" => {
                if let Some(TokenTree::Ident(n)) = toks.get(k + 1) {
                    fns.insert(n.to_string());
                }
            }
            TokenTree::Ident(i) => {
                if matches!(toks.get(k + 1), Some(TokenTree::Punct(p)) if p.as_char() == '!') {
                    calls.insert(i.to_string());
                }
            }
            TokenTree::Group(g) => fns_and_calls(g.stream(), fns, calls),
            _ => {}
        }
    }
}

/// The functions `macro_rules! name` writes, through the macros it calls.
fn macro_fns(macros: &BTreeMap<String, TokenStream>, name: &str, seen: &mut BTreeSet<String>) -> BTreeSet<String> {
    let mut fns = BTreeSet::new();
    if !seen.insert(name.to_string()) {
        return fns;
    }
    let Some(ts) = macros.get(name) else { return fns };
    let mut calls = BTreeSet::new();
    fns_and_calls(ts.clone(), &mut fns, &mut calls);
    for c in calls {
        fns.extend(macro_fns(macros, &c, seen));
    }
    fns
}

/// Whether `b` calls `fire("<name>")`.
fn fires(b: &syn::Block, name: &str) -> bool {
    struct V<'a>(&'a str, bool);
    impl<'ast> Visit<'ast> for V<'_> {
        fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
            if let syn::Expr::Path(p) = &*c.func {
                if p.path.is_ident("fire") {
                    if let Some(syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. })) = c.args.first() {
                        if s.value() == self.0 {
                            self.1 = true;
                        }
                    }
                }
            }
            syn::visit::visit_expr_call(self, c);
        }
    }
    let mut v = V(name, false);
    v.visit_block(b);
    v.1
}

#[test]
fn the_hostile_widget_overrides_every_node_hook() {
    let root = workspace_root();
    let ix = Index::of_files(&root, &[TRAIT_FILE, MACRO_FILE, TEST_FILE]);

    // The trait's methods, from its declaration.
    let mut methods = BTreeSet::new();
    for item in &ix.file(TRAIT_FILE).expect("widget.rs").ast.items {
        if let syn::Item::Trait(t) = item {
            if t.ident == "Node" {
                for ti in &t.items {
                    if let syn::TraitItem::Fn(f) = ti {
                        methods.insert(f.sig.ident.to_string());
                    }
                }
            }
        }
    }

    // `leaf_common!`'s functions, through the macros it invokes.
    let mut macros = BTreeMap::new();
    for item in &ix.file(MACRO_FILE).expect("ops.rs").ast.items {
        if let syn::Item::Macro(m) = item {
            if let Some(id) = &m.ident {
                macros.insert(id.to_string(), m.mac.tokens.clone());
            }
        }
    }
    let leaf = macro_fns(&macros, "leaf_common", &mut BTreeSet::new());

    // The hostile's impl.
    let imp = ix
        .impls_of("Node")
        .into_iter()
        .find(|i| i.file == TEST_FILE && i.self_name == "Hostile")
        .expect("setup: no `impl Node for Hostile` in session_guard.rs");
    assert!(imp.item_macros().iter().any(|m| m == "leaf_common"), "setup: the hostile does not invoke `leaf_common!`");

    let (mut fired, mut framework, mut bad) = (0, 0, Vec::new());
    for m in &methods {
        match imp.method(m) {
            Some(f) if fires(&f.block, m) => fired += 1,
            Some(_) => bad.push(format!("`Hostile::{m}` is overridden but does not call `fire(\"{m}\")`, so a session reaching it is not seen")),
            None if leaf.contains(m) => framework += 1,
            None => bad.push(format!(
                "`Node::{m}` is a hook a widget writes and `Hostile` leaves it to its provided body ({TEST_FILE}): \
                 override it with `fire(\"{m}\")` and the provided body"
            )),
        }
    }
    println!(
        "hostile-hooks: {} `Node` methods: {fired} fire in `Hostile`, {framework} written by `leaf_common!` ({leaf:?})",
        methods.len()
    );
    assert!(methods.len() >= 40 && leaf.len() >= 7, "setup: {} methods, {} from leaf_common -- the scan is blind", methods.len(), leaf.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
