//! The site logic of `tools/source-index/tests/pointer_cancel.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::collections::BTreeSet;

use crate::{idents_of, FnDef, Index};
use quote::ToTokens;

/// The methods that receive a gesture by name.
const RECEIVERS: &[&str] = &["on_event", "feed"];

/// The names a file gives `variant` (itself, and every `use` rename of a
/// path ending in it).
fn names_of(ix: &Index, file: &str, variant: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::from([variant.to_string()]);
    if let Some(f) = ix.file(file) {
        for (alias, full) in &f.renames {
            if full.last().is_some_and(|l| l == variant) {
                out.insert(alias.clone());
            }
        }
    }
    out
}

/// Whether a parameter's type holds an `Event` anywhere in it (`&Event`,
/// `Option<&Event>`, `&[Event]`, any path, a rename of a path ending
/// `Event`), or the function is a method of `Event` taking `self`.
fn takes_event(ix: &Index, f: &FnDef) -> bool {
    let file = ix.file(&f.file);
    // A method of `Event` itself is handed one as `self`.
    if f.owner.as_deref() == Some("Event") && matches!(f.sig.inputs.first(), Some(syn::FnArg::Receiver(_))) {
        return true;
    }
    let is_event = |n: &String| {
        n == "Event" || file.and_then(|fl| fl.renames.get(n)).is_some_and(|p| p.last().is_some_and(|l| l == "Event"))
    };
    f.sig.inputs.iter().any(|a| {
        let syn::FnArg::Typed(t) = a else { return false };
        let mut ids = BTreeSet::new();
        idents_of(t.ty.to_token_stream(), &mut ids);
        ids.iter().any(is_event)
    })
}

/// The body's source lines, comments included (the index's tree has none).
fn body_text(root: &std::path::Path, f: &FnDef) -> String {
    let src = std::fs::read_to_string(root.join(&f.file)).unwrap_or_default();
    let end = f.block.brace_token.span.close().end().line;
    src.lines().skip(f.line.saturating_sub(1)).take(end + 1 - f.line).collect::<Vec<_>>().join("\n")
}

pub fn every_release_receiver_names_its_cancel(root: &std::path::Path) {
    let root = root.to_path_buf();
    let ix = Index::workspace_at(&root);
    let tests: String = {
        let mut s = String::new();
        let mut dirs: Vec<_> = std::fs::read_dir(root.join("crates")).unwrap().flatten().map(|e| e.path().join("tests")).collect();
        dirs.sort();
        fn walk(d: &std::path::Path, s: &mut String) {
            let Ok(rd) = std::fs::read_dir(d) else { return };
            let mut ps: Vec<_> = rd.flatten().map(|e| e.path()).collect();
            ps.sort();
            for p in ps {
                if p.is_dir() {
                    walk(&p, s);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    s.push_str(&std::fs::read_to_string(&p).unwrap_or_default());
                }
            }
        }
        for d in dirs {
            walk(&d, &mut s);
        }
        s
    };
    let mut bad = Vec::new();
    let (mut sites, mut named, mut reasoned, mut typed, mut cased) = (0, 0, 0, 0, 0);
    let mut by_name = 0;
    for f in ix.fns() {
        let by_method = RECEIVERS.contains(&f.name.as_str());
        if !by_method && !takes_event(&ix, &f) {
            continue;
        }
        let idents = f.idents();
        let up = names_of(&ix, &f.file, "PointerUp");
        if idents.is_disjoint(&up) {
            continue;
        }
        sites += 1;
        println!("release receiver: {}", f.at());
        if by_method {
            by_name += 1;
        }
        let cancel = names_of(&ix, &f.file, "PointerCancel");
        let at = f.at();
        if !idents.is_disjoint(&cancel) {
            named += 1;
            if let (true, Some(owner)) = (by_method, &f.owner) {
                typed += 1;
                let marker = format!("// cancel: {owner}");
                let found = tests.match_indices(&marker).any(|(k, _)| {
                    !tests[k + marker.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_')
                });
                if found {
                    cased += 1;
                } else {
                    bad.push(format!("{at} names a cancel and no test under crates/*/tests carries a `// cancel: {owner}` case"));
                }
            }
        } else if body_text(&root, &f).lines().any(|l| l.split_once("// pointer-cancel:").is_some_and(|(_, r)| !r.trim().is_empty())) {
            reasoned += 1;
        } else {
            bad.push(format!(
                "{at} receives a release and names no cancel (name `PointerCancel`, or say why not with `// pointer-cancel: <reason>`)"
            ));
        }
    }
    for u in ix.unseen() {
        println!("unseen (not judged): {}:{} {}", u.file, u.line, u.what);
    }
    println!(
        "pointer-cancel: {sites} release receivers ({by_name} by name, {} by an `Event` parameter; {named} name a cancel, {reasoned} say why not), {typed} typed receivers ({cased} cases)",
        sites - by_name
    );
    for b in &bad {
        println!("pointer-cancel: {b}");
    }
    // Positive control: a scan that found no release receiver would pass.
    assert!(sites >= 12, "setup: found {sites} release receivers, expected at least 12 -- the index is blind");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
