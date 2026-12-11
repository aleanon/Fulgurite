//! The site logic of `tools/source-index/tests/stack_series.rs`, whose
//! header says what the scan holds and what it cannot see (M100/T100.18,
//! R-o-embedded-docs-goals-1).

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::{self, Visit};

use crate::{Impl, Index};

/// The firmware whose `series!` lines `just stack` judges.
pub const FWQ: &str = "fixtures/embedded/src/bin/fwq.rs";

/// The crates whose hand-written `impl Widget`s are judged.
const DIRS: &[&str] = &["crates/fulgurite/src/", "crates/fulgurite-widgets/src/"];

/// The shapes a series may name that are the derive's, not a hand-written
/// impl's: `#[widget(column)]` and the rest, and a derived enum.
const DERIVED: &[&str] = &["column", "row", "stack", "wrap", "grid", "enum"];

/// The marker of a reason a container is not swept, on the impl's line or
/// in the [`WINDOW`] lines above it.
pub const MARKER: &str = "// stack series:";
const WINDOW: usize = 3;

/// Every path in an expression whose last segment is `STACK`, with its
/// `<T as Trait>::` self type when it has one: `W::STACK`,
/// `<Popup<W> as Widget>::STACK`, inside any call or block.
struct StackRefs(Vec<String>);

impl<'ast> Visit<'ast> for StackRefs {
    fn visit_expr_path(&mut self, p: &'ast syn::ExprPath) {
        if p.path.segments.last().is_some_and(|s| s.ident == "STACK") {
            let ty = match &p.qself {
                Some(q) => quote::ToTokens::to_token_stream(&*q.ty).to_string(),
                None => p.path.segments.iter().take(p.path.segments.len() - 1).map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::"),
            };
            self.0.push(ty);
        }
        visit::visit_expr_path(self, p);
    }
}

/// What an impl's `STACK` const names of another type's `STACK`, or `None`
/// when the impl writes no `STACK` (a macro does, or the trait is not
/// `Widget`).
pub fn stack_refs(i: &Impl) -> Option<Vec<String>> {
    i.item.items.iter().find_map(|it| match it {
        syn::ImplItem::Const(c) if c.ident == "STACK" => {
            let mut v = StackRefs(Vec::new());
            v.visit_expr(&c.expr);
            Some(v.0)
        }
        _ => None,
    })
}

/// The shape literal of every `series!(..)` in [`FWQ`], with its line.
struct Series(Vec<(String, usize)>);

impl<'ast> Visit<'ast> for Series {
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        if crate::last_segment(&m.path).as_deref() == Some("series") {
            if let Some(syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. })) = crate::macro_exprs(m).first() {
                self.0.push((s.value(), crate::line(s.span())));
            }
        }
        visit::visit_macro(self, m);
    }
}

/// The series the firmware sweeps, by shape (a type's name or a derived
/// shape), each with the line of its first `series!`.
pub fn series(root: &std::path::Path) -> BTreeMap<String, usize> {
    let ix = Index::of_files(root, &[FWQ]);
    let f = ix.file(FWQ).unwrap_or_else(|| panic!("{FWQ} is not indexed"));
    let mut v = Series(Vec::new());
    // A `macro_rules!` body is tokens, not items: only the calls in `run`
    // are `series!` invocations syn parses as a macro with arguments.
    v.visit_file(&f.ast);
    let mut out = BTreeMap::new();
    for (s, l) in v.0 {
        out.entry(s).or_insert(l);
    }
    out
}

pub fn every_container_has_a_stack_series(root: &std::path::Path) {
    let ix = Index::workspace_at(root);
    for u in ix.unseen() {
        println!("unseen (not judged): {}:{} {}", u.file, u.line, u.what);
    }
    let impls: Vec<Impl> = ix.impls_of("Widget").into_iter().filter(|i| DIRS.iter().any(|d| i.file.starts_with(d))).collect();
    let swept = series(root);
    let mut bad = Vec::new();
    let mut containers = BTreeSet::new();
    let mut reasoned = BTreeSet::new();
    let mut own_priced = Vec::new();
    // Per file, the lines of every `impl Widget`, so a reason binds to the
    // next impl only (`scans::reason_above`).
    let mut sites: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for i in &impls {
        sites.entry(i.file.as_str()).or_default().push(i.line);
    }
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for i in &impls {
        let Some(refs) = stack_refs(i) else { continue };
        let text = texts.entry(i.file.clone()).or_insert_with(|| std::fs::read_to_string(root.join(&i.file)).unwrap_or_default());
        let lines: Vec<&str> = text.lines().collect();
        let others: Vec<usize> = sites[i.file.as_str()].iter().copied().filter(|&l| l != i.line).collect();
        let reason = super::reason_above(&lines, i.line, MARKER, WINDOW, &others);
        if refs.is_empty() {
            // A leaf, or a wrapper over a fixed leaf: no other type's price
            // flows through it, so its level cannot compound.
            let c = i.item.items.iter().find_map(|it| match it {
                syn::ImplItem::Const(c) if c.ident == "STACK" => Some(quote::ToTokens::to_token_stream(&c.expr).to_string()),
                _ => None,
            });
            if let Some(c) = c.filter(|c| !c.ends_with("LEAF_STACK_BYTES") && !c.contains("WRAPPER_STACK_BYTES")) {
                own_priced.push(format!("{} = {c} ({}:{})", i.self_name, i.file, i.line));
            }
            if let Some(r) = reason {
                bad.push(format!("{}:{}: `{}` is no container (its `STACK` names no other type's), and carries a `{MARKER} {r}` reason", i.file, i.line, i.self_name));
            }
            continue;
        }
        containers.insert(i.self_name.clone());
        match (swept.get(&i.self_name), reason) {
            (Some(l), Some(r)) => bad.push(format!(
                "{}:{}: `{}` is swept ({FWQ}:{l}) and also carries a `{MARKER} {r}` reason: one or the other",
                i.file, i.line, i.self_name
            )),
            (Some(_), None) => {}
            (None, Some(r)) => {
                println!("not swept: {} ({}:{}): {r}", i.self_name, i.file, i.line);
                reasoned.insert(i.self_name.clone());
            }
            (None, None) => bad.push(format!(
                "{}:{}: `{}` is a container (its `STACK` names {refs:?}) and {FWQ} has no `series!(\"{}\", ..)` for it, and the impl carries no `{MARKER} <reason>` line",
                i.file, i.line, i.self_name, i.self_name
            )),
        }
    }
    for (s, l) in &swept {
        if !DERIVED.contains(&s.as_str()) && !containers.contains(s) {
            bad.push(format!("{FWQ}:{l}: `series!(\"{s}\", ..)` names no derived shape and no hand-written container"));
        }
    }
    println!("containers ({}): {containers:?}", containers.len());
    println!("series ({}): {:?}", swept.len(), swept.keys().collect::<Vec<_>>());
    println!("not swept, with a reason: {}", reasoned.len());
    println!("leaves with their own price (not containers): {own_priced:?}");
    assert!(containers.len() >= 20 && swept.len() >= 14, "setup: {} containers and {} series -- the index or the series parse is blind", containers.len(), swept.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
