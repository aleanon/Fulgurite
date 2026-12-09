//! The site logic of `tools/source-index/tests/containers.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::collections::BTreeSet;

use crate::{Impl, Index};

const CASES: &str = "crates/fulgurite-shell/tests/wrapper_contract.rs";

/// Core `impl Node`s that are not containers, each with its reason.
const NOT_CONTAINERS: &[(&str, &str)] =
    &[("Vacant", "the placeholder a hidden `Dyn` holds: one row, no child, no arena, nothing laid out")];

/// The `// <contract>: <Type>` markers in the cases file.
fn marked(text: &str, contract: &str) -> BTreeSet<String> {
    let pre = format!("// {contract}: ");
    text.lines()
        .filter_map(|l| l.trim_start().strip_prefix(&pre))
        .map(|r| r.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("").to_string())
        .collect()
}

/// Whether the impl's self type takes a type parameter bound by `Widget`.
fn slotted(i: &Impl) -> bool {
    let mut widget_params = BTreeSet::new();
    let bound = |b: &syn::TypeParamBound| matches!(b, syn::TypeParamBound::Trait(t) if t.path.segments.last().is_some_and(|s| s.ident == "Widget"));
    for p in i.item.generics.type_params() {
        if p.bounds.iter().any(bound) {
            widget_params.insert(p.ident.to_string());
        }
    }
    if let Some(w) = &i.item.generics.where_clause {
        for pred in &w.predicates {
            if let syn::WherePredicate::Type(t) = pred {
                if t.bounds.iter().any(bound) {
                    if let Some(n) = crate::type_last(&t.bounded_ty) {
                        widget_params.insert(n);
                    }
                }
            }
        }
    }
    let mut used = BTreeSet::new();
    crate::idents_of(quote::ToTokens::to_token_stream(&*i.item.self_ty), &mut used);
    widget_params.iter().any(|p| used.contains(p))
}

pub fn every_core_container_and_every_slot_has_its_case(root: &std::path::Path) {
    let root = root.to_path_buf();
    let text = std::fs::read_to_string(root.join(CASES)).expect(CASES);
    let own = marked(&text, "own-size");
    let fwd = marked(&text, "forwards");
    let ix = Index::workspace_at(&root);
    for u in ix.unseen() {
        println!("unseen (not judged): {}:{} {}", u.file, u.line, u.what);
    }
    let impls = ix.impls_of("Node");
    let mut bad = Vec::new();

    let core: Vec<&Impl> = impls.iter().filter(|i| i.file.starts_with("crates/fulgurite/src/")).collect();
    let mut core_containers = Vec::new();
    for i in &core {
        if let Some((_, why)) = NOT_CONTAINERS.iter().find(|(n, _)| *n == i.self_name) {
            println!("core: {} is not a container: {why}", i.self_name);
            continue;
        }
        core_containers.push(i.self_name.clone());
        if !own.contains(&i.self_name) {
            bad.push(format!("{}:{}: core's `{}` is a container and has no `own-size: {}` case in {CASES}", i.file, i.line, i.self_name, i.self_name));
        }
    }
    for (n, _) in NOT_CONTAINERS {
        if !core.iter().any(|i| i.self_name == *n) {
            bad.push(format!("NOT_CONTAINERS names `{n}`, which is no `impl Node` in crates/fulgurite/src"));
        }
    }

    let mut slots = BTreeSet::new();
    for i in impls.iter().filter(|i| slotted(i)) {
        slots.insert(i.self_name.clone());
        if !fwd.contains(&i.self_name) {
            bad.push(format!("{}:{}: `{}` takes a widget slot and has no `forwards: {}` case in {CASES}", i.file, i.line, i.self_name, i.self_name));
        }
    }
    println!("core containers: {core_containers:?}; slotted: {} {slots:?}", slots.len());
    println!("cases: own-size {}, forwards {}", own.len(), fwd.len());
    assert!(core_containers.len() >= 4 && slots.len() >= 12, "setup: {} core containers and {} slotted -- the index is blind", core_containers.len(), slots.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
