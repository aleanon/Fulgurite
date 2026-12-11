//! **The index's own self-test** — M98/T98.7
//! (`docs/plan-review-fixes-f0cbf519.md`, Q2).
//!
//! The index is held to R7's planted-mutation set
//! (`docs/results-review-f0cbf519.md` §3 A), one fixture file per spelling
//! under `tests/fixtures/spellings/`, each of which a regex scan passed: a
//! qualified trait path, a rustfmt-wrapped impl header, a submodule no
//! `mod` declares, a `use` rename (of a function and of the trait), a UFCS
//! call and `.layout (`, a `type` alias and a `hashbrown` path, and a
//! release named inside a tuple, an `Option` and `matches!`. Each must be
//! found.
//!
//! And its blind spots are assertions, not discoveries: the fixtures under
//! `tests/fixtures/unseen/` (a `macro_rules!` that writes `impl Node for
//! $t`, a `quote!` that writes one, `leaf_common!`'s emitted methods, a
//! blanket impl, an `include!`) must be reported **unseen**, or not found,
//! exactly as the crate's rustdoc says.

use std::path::Path;

use fulgurite_source_index::{CallKind, Index};

fn fixtures(dir: &str) -> Index {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    Index::of_dirs(root, &[&format!("tests/fixtures/{dir}")])
}

#[test]
fn every_spelling_r7_planted_is_found() {
    let ix = fixtures("spellings");
    let files: Vec<&str> = ix.files.iter().map(|f| f.path.as_str()).collect();
    println!("files read: {files:?}");

    let nodes: Vec<String> = ix.impls_of("Node").iter().map(|i| i.self_name.clone()).collect();
    println!("Node impls: {nodes:?}");
    let mut bad = Vec::new();
    // A qualified path, a wrapped header, a submodule, a renamed trait,
    // and the two layout spellings' types.
    for want in ["Qualified", "Wrapped", "Inner", "Renamed", "Frame2", "Frame3"] {
        if !nodes.iter().any(|n| n == want) {
            bad.push(format!("`impl Node for {want}` not found"));
        }
    }
    // The owner in a submodule answers `arena_mut`, `.first_mut()` and all.
    let inner = ix.impls_of("Node").into_iter().find(|i| i.self_name == "Inner");
    if inner.as_ref().and_then(|i| i.method("arena_mut")).is_none() {
        bad.push("Inner's `arena_mut` not found".into());
    }

    let calls = ix.calls();
    // A call through `use crate::caret::spans as tint`.
    let tint = calls.iter().find(|c| c.callee == "spans");
    println!("the renamed call: {tint:?}");
    if tint.map(|c| c.path.join("::")) != Some("crate::caret::spans".into()) {
        bad.push("`tint(..)` did not resolve to `crate::caret::spans`".into());
    }
    // UFCS and `.layout (`: both are calls of `layout`, in their own types.
    let layouts: Vec<_> = calls.iter().filter(|c| c.callee == "layout").collect();
    println!("layout calls: {layouts:?}");
    if !layouts.iter().any(|c| c.kind == CallKind::Path && c.in_fn.as_deref() == Some("Frame2::layout")) {
        bad.push("the UFCS `Node::layout(&mut self.inner, ..)` in Frame2 not found".into());
    }
    if !layouts.iter().any(|c| c.kind == CallKind::Method && c.in_fn.as_deref() == Some("Frame3::layout")) {
        bad.push("`self.inner.layout (..)` in Frame3 not found".into());
    }
    // A call inside `assert!`.
    if !calls.iter().any(|c| c.callee == "dispatch_now" && c.in_macro.as_deref() == Some("assert")) {
        bad.push("`dispatch_now` inside `assert!` not found".into());
    }

    // Declared types, through an alias (twice) and a `hashbrown` path.
    let store = ix.structs().into_iter().find(|s| s.name == "Store").expect("Store");
    let ty = |f: &str| ix.type_name(&store.fields.iter().find(|(n, _)| n == f).unwrap().1);
    let types: Vec<_> = ["cache", "outer", "direct", "queue", "name", "pending"].iter().map(|f| (*f, ty(f))).collect();
    println!("field types: {types:?}");
    for (field, want) in
        [("cache", "HashMap"), ("outer", "HashMap"), ("direct", "HashMap"), ("queue", "VecDeque"), ("name", "String"), ("pending", "Option")]
    {
        if ty(field).as_deref() != Some(want) {
            bad.push(format!("field `{field}` read as {:?}, want {want}", ty(field)));
        }
    }

    // A release named in a tuple, an `Option` and `matches!`.
    for f in ["feed_tuple", "feed_option", "on_event_matches"] {
        let def = ix.fns().into_iter().find(|d| d.name == f).unwrap_or_else(|| panic!("fn {f}"));
        if !def.idents().contains("PointerUp") {
            bad.push(format!("`{f}` names `PointerUp`, and the index did not see it"));
        }
    }
    assert!(bad.is_empty(), "the index missed {} spelling(s):\n  {}", bad.len(), bad.join("\n  "));
}

#[test]
fn what_the_index_cannot_see_is_reported_unseen() {
    let ix = fixtures("unseen");
    let unseen = ix.unseen();
    for u in &unseen {
        println!("unseen: {}:{} {}", u.file, u.line, u.what);
    }
    let nodes: Vec<String> = ix.impls_of("Node").iter().map(|i| i.self_name.clone()).collect();
    println!("Node impls read: {nodes:?}");
    let mut bad = Vec::new();
    if !unseen.iter().any(|u| u.what.contains("macro_rules! stateless")) {
        bad.push("the `macro_rules!` impl is not reported unseen".to_string());
    }
    if !unseen.iter().any(|u| u.what.contains("quote!")) {
        bad.push("the `quote!` impl is not reported unseen".to_string());
    }
    if !unseen.iter().any(|u| u.what.contains("include!")) {
        bad.push("the `include!` is not reported unseen".to_string());
    }
    // Neither emitted impl is read as an item.
    if nodes.iter().any(|n| n.starts_with('$') || n.contains('#')) {
        bad.push(format!("an emitted impl was read as an item: {nodes:?}"));
    }
    // `leaf_common!` emits `place` inside the impl: not a method the index
    // lists, but a macro it names.
    let leaf = ix.impls_of("Node").into_iter().find(|i| i.self_name == "Leaf").expect("Leaf");
    if leaf.method("place").is_some() || !leaf.item_macros().contains(&"leaf_common".to_string()) {
        bad.push("`leaf_common!`'s emitted `place` was read, or the macro was not named".into());
    }
    // A blanket impl's self is the parameter, which names no type.
    if !nodes.contains(&"T".to_string()) {
        bad.push("the blanket `impl<T> Node for T` is not reported by its parameter".into());
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The workspace parses, and the positive control: the index finds the
/// families the scans read, in numbers no broken walk could reach.
#[test]
fn the_workspace_parses_and_its_families_are_found() {
    let ix = Index::workspace();
    let nodes = ix.impls_of("Node").len();
    let fns = ix.fns().len();
    let calls = ix.calls().len();
    let unseen = ix.unseen();
    println!("workspace: {} files, {nodes} Node impls, {fns} functions, {calls} calls, {} unseen", ix.files.len(), unseen.len());
    for u in &unseen {
        println!("  unseen: {}:{} {}", u.file, u.line, u.what);
    }
    assert!(ix.files.len() > 120, "setup: only {} files read under crates/*/src", ix.files.len());
    assert!(nodes > 60, "setup: only {nodes} `impl Node` found");
    assert!(fns > 3000 && calls > 20000, "setup: {fns} functions and {calls} calls -- the walk is blind");
}

/// The one reading of "test code" (M100/T100.14, R-o-gates-3), both ways:
/// each predicate R9 found read wrong, and its neighbours read right.
#[test]
fn only_under_test_evaluates_the_predicate() {
    let cases: &[(&str, bool)] = &[
        ("#[cfg(test)]", true),
        ("#[test]", true),
        ("#[cfg(all(test, feature = \"hot\"))]", true),
        ("#[cfg(not(not(test)))]", true),
        ("#[cfg(unix)] #[cfg(test)]", true),
        ("#[cfg(not(test))]", false),
        ("#[cfg(any(feature = \"hot\", test))]", false),
        ("#[cfg(feature = \"test-hooks\")]", false),
        ("#[cfg(unix)]", false),
        ("#[allow(dead_code)]", false),
        ("", false),
    ];
    for (attrs, want) in cases {
        let f: syn::ItemFn = syn::parse_str(&format!("{attrs} fn f() {{}}")).expect("parse");
        let got = fulgurite_source_index::only_under_test(&f.attrs);
        println!("only_under_test({attrs}) = {got}");
        assert_eq!(got, *want, "{attrs}");
    }
}
