//! **Every release receiver names its cancel** — M98/T98.13
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-gates-3).
//!
//! `Event::PointerCancel` ends a gesture and activates nothing (M44/T44.4):
//! the pass clears the press and tells the capture holder, which may keep
//! drag state of its own (R5 found `Drag` and `PullToRefresh` keeping
//! theirs). `scripts/check_pointer_cancel.sh` found a release by the shape
//! of its pattern (`PointerUp { .. }`, or one followed by `=>`, `|`, a
//! guard or an `if let`'s `=`), so a pattern naming every field inside a
//! tuple, an `Option` or `matches!` was no release at all (R7's probe: 21
//! sites before and after the plant).
//!
//! Here a **receiver** is a function that is handed an event: an
//! `on_event`, a `feed`, any function with a parameter whose type holds an
//! `Event` (`&Event`, `Option<&Event>`, any path, `use` renames), or a
//! method of `Event` itself taking `self`. It is a **release
//! receiver** when its tokens, macro bodies included, name `PointerUp`
//! (or a `use` rename of it), whatever pattern surrounds the name. It must
//! name `PointerCancel` too, or carry a `// pointer-cancel: <reason>`
//! comment in its body saying why a cancel leaves it nothing to undo.
//! Senders (the translation layer, the driver, the agent) build events and
//! take none, so they are not receivers and need no entries.
//!
//! **The claim is "names it", not "handles it"**: an arm
//! `Event::PointerCancel { .. } => false` passes. The behaviour is the
//! event matrix's `cancel` sweep (`crates/fulgurite-widgets/tests/event_matrix.rs`)
//! for every catalogue receiver it reaches; this scan stays for the ones
//! it cannot (M97 Q9: `fulgurite::drag::Drag`, `gesture.rs`). And a
//! receiver of a type that names a cancel must have a behaviour case, a
//! `// cancel: <Type>` marker in a test under `crates/*/tests`.
//!
//! **What it cannot see** (the index's limits): a receiver a macro emits,
//! and an event reached through a parameter typed otherwise (a generic
//! `T` that is an `Event`, a field of a struct handed in).

use std::collections::BTreeSet;

use fulgurite_source_index::{idents_of, workspace_root, FnDef, Index};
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

#[test]
fn every_release_receiver_names_its_cancel() {
    let root = workspace_root();
    let ix = Index::workspace();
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
