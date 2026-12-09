//! The site logic of `tools/source-index/tests/arena_owners.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::collections::BTreeSet;

use crate::{Index};

const SWEEP: &str = "crates/fulgurite-widgets/tests/arena_owners.rs";

/// The first element of every tuple in `const OWNERS: &[(&str, ..)]`.
fn listed(ix: &Index) -> BTreeSet<String> {
    let f = ix.file(SWEEP).expect("the sweep is indexed");
    let init = f
        .ast
        .items
        .iter()
        .find_map(|i| match i {
            syn::Item::Const(c) if c.ident == "OWNERS" => Some((*c.expr).clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no `const OWNERS` in {SWEEP}"));
    let syn::Expr::Reference(r) = init else { panic!("`OWNERS` is not `&[..]`") };
    let syn::Expr::Array(a) = *r.expr else { panic!("`OWNERS` is not `&[..]`") };
    a.elems
        .iter()
        .map(|e| match e {
            syn::Expr::Tuple(t) => match t.elems.first() {
                Some(syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. })) => s.value(),
                _ => panic!("{SWEEP}: an `OWNERS` row does not start with a name"),
            },
            _ => panic!("{SWEEP}: an `OWNERS` row is not a tuple"),
        })
        .collect()
}

pub fn every_arena_owner_in_the_source_has_a_row_in_the_sweep(root: &std::path::Path) {
    let root = root.to_path_buf();
    let ix = Index::workspace_at(&root);
    let mut owners = BTreeSet::new();
    for i in ix.impls_of("Node") {
        if let Some(m) = i.method("arena_mut") {
            println!("owner: {} at {}:{} (`arena_mut` line {})", i.self_name, i.file, i.line, crate::line(m.sig.ident.span()));
            owners.insert(i.self_name.clone());
        }
    }
    for u in ix.unseen() {
        println!("unseen (not judged): {}:{} {}", u.file, u.line, u.what);
    }
    let rows = listed(&Index::of_files(&root, &[SWEEP]));
    println!("arena owners in source: {owners:?}; in the sweep: {rows:?}");
    assert!(owners.len() >= 6, "setup: found {} owners in source, expected at least 6 -- the index is blind", owners.len());
    let missing: Vec<_> = owners.difference(&rows).collect();
    let stale: Vec<_> = rows.difference(&owners).collect();
    let mut bad = Vec::new();
    if !missing.is_empty() {
        bad.push(format!("arena owners with no empty/filled row in {SWEEP}'s OWNERS: {missing:?}"));
    }
    if !stale.is_empty() {
        bad.push(format!("rows in {SWEEP}'s OWNERS naming no `arena_mut` owner: {stale:?}"));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
