//! The site logic of `tools/source-index/tests/harness_claims.rs`, whose
//! header says what the scan holds and what it cannot see (M100/T100.19).

use std::collections::BTreeSet;

use crate::Index;

const HARNESS: &str = "crates/fulgurite-agent/src/harness.rs";
const CASES: &str = "crates/fulgurite-agent/tests/expect_reach.rs";

/// The first element of every tuple in `const CLAIMS: &[(&str, ..)]`.
fn classed(ix: &Index) -> BTreeSet<String> {
    let f = ix.file(CASES).expect("the cases are indexed");
    let init = f
        .ast
        .items
        .iter()
        .find_map(|i| match i {
            syn::Item::Const(c) if c.ident == "CLAIMS" => Some((*c.expr).clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no `const CLAIMS` in {CASES}"));
    let syn::Expr::Reference(r) = init else { panic!("`CLAIMS` is not `&[..]`") };
    let syn::Expr::Array(a) = *r.expr else { panic!("`CLAIMS` is not `&[..]`") };
    a.elems
        .iter()
        .map(|e| match e {
            syn::Expr::Tuple(t) => match t.elems.first() {
                Some(syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. })) => s.value(),
                _ => panic!("{CASES}: a `CLAIMS` row does not start with a name"),
            },
            _ => panic!("{CASES}: a `CLAIMS` row is not a tuple"),
        })
        .collect()
}

pub fn every_test_app_method_is_classed(root: &std::path::Path) {
    let ix = Index::of_files(root, &[HARNESS]);
    let mut methods = BTreeSet::new();
    for i in ix.impls().into_iter().filter(|i| i.trait_name.is_none() && i.self_name == "TestApp") {
        for f in i.methods() {
            if matches!(f.vis, syn::Visibility::Public(_)) {
                methods.insert(f.sig.ident.to_string());
            }
        }
    }
    for u in ix.unseen() {
        println!("unseen (not judged): {}:{} {}", u.file, u.line, u.what);
    }
    let rows = classed(&Index::of_files(root, &[CASES]));
    println!("TestApp's public methods: {methods:?}");
    println!("classed in {CASES}'s CLAIMS: {rows:?}");
    assert!(methods.len() >= 10, "setup: found {} public methods of TestApp -- the index is blind", methods.len());
    let missing: Vec<_> = methods.difference(&rows).collect();
    let stale: Vec<_> = rows.difference(&methods).collect();
    let mut bad = Vec::new();
    if !missing.is_empty() {
        bad.push(format!("public methods of TestApp with no row in {CASES}'s CLAIMS (a claim, or the reason it is none): {missing:?}"));
    }
    if !stale.is_empty() {
        bad.push(format!("rows in {CASES}'s CLAIMS naming no public method of TestApp: {stale:?}"));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
