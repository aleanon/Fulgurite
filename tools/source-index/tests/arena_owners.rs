//! **Every arena owner is in the empty-and-filled sweep** — M98/T98.8
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-core-style-lss-1).
//!
//! An owner that answers `arena_count` or `arena_mut` from what it holds
//! hides its row template from the sheet lint while it is empty
//! (R-j-style-2, R-k-core-style-lss-5). The behaviour is
//! `crates/fulgurite-widgets/tests/arena_owners.rs`, which builds every
//! owner in its `OWNERS` table empty and filled and requires the two to
//! agree. What that sweep cannot know is who is missing from its table:
//! its line scan (`impl` + ` Node for `) and `scripts/check_arena_mut.sh`
//! (content reads by spelling: `.first(`, not `.first_mut(`; a `None` not
//! after `::`) both passed an owner written `impl fulgurite::widget::Node
//! for X` whose `arena_mut` read `.first_mut()` and answered
//! `Option::None` (R7 probe: 7 owners counted, nothing flagged).
//!
//! Here the owners come from the index: every `impl Node` under
//! `crates/*/src` that writes an `arena_mut` with a body, however its
//! header is spelled. Each must have a row in `OWNERS` (read from its
//! initializer), and every row must name an owner. **With every owner in
//! the sweep, the sweep is the rule**: `check_arena_mut.sh`'s spelling
//! rules retired with it, and its plants became edits to real owners that
//! the sweep refuses.
//!
//! **What it cannot see** (the index's limits): an `arena_mut` a macro
//! emits (the index reports `macro_rules!` and `quote!` impls unseen, and
//! this test prints them), and one inherited from a blanket impl.

use std::collections::BTreeSet;

use fulgurite_source_index::{workspace_root, Index};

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

#[test]
fn every_arena_owner_in_the_source_has_a_row_in_the_sweep() {
    let root = workspace_root();
    let ix = Index::workspace();
    let mut owners = BTreeSet::new();
    for i in ix.impls_of("Node") {
        if let Some(m) = i.method("arena_mut") {
            println!("owner: {} at {}:{} (`arena_mut` line {})", i.self_name, i.file, i.line, fulgurite_source_index::line(m.sig.ident.span()));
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
