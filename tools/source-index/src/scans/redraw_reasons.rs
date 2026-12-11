//! The site logic of `tools/source-index/tests/redraw_reasons.rs`, whose
//! header says what the scan holds and what it cannot see (M100/T100.35,
//! R-o-platform-4).

use std::path::Path;

use super::{Role, Scan, Site, Target};
use crate::{Call, CallKind, Index};

const DIR: &str = "crates/fulgurite-winit/src";
const REDRAW: &str = "request_redraw";

/// The corpus's view: the call role, with winit's `Window::request_redraw`.
pub fn scan() -> Scan {
    Scan { name: "redraw_reasons", roles: &[Role::Call], dir: DIR, targets, site: "", field_use: "", sites: Some(sites) }
}

fn targets(_: &Path) -> Vec<Target> {
    vec![Target::method(REDRAW, "Window", "winit::window::Window", "WindowExt")]
}

/// The redraw requests under `dirs`, through the library's call role: a
/// method call, a path call (`Window::request_redraw(w)`, qualified either
/// way) and one named by value (`windows.iter().for_each(Window::request_redraw)`).
fn calls(root: &Path, dirs: &[&str], targets: &[&str]) -> Vec<Call> {
    let ix = Index::of_dirs(root, dirs);
    let mut sites: Vec<_> = ix
        .calls()
        .into_iter()
        .chain(ix.refs())
        .filter(|c| matches!(c.kind, CallKind::Method | CallKind::Path | CallKind::Ref) && targets.contains(&c.callee.as_str()))
        .collect();
    sites.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    sites
}

/// Every site: a call of `request_redraw`.
pub fn sites(root: &Path, dirs: &[&str], targets: &[Target]) -> Vec<Site> {
    let names: Vec<&str> = targets.iter().map(|t| t.name.as_str()).collect();
    calls(root, dirs, &names).into_iter().map(|c| Site { file: c.file, line: c.line, what: c.callee }).collect()
}

fn in_ask_redraw(c: &Call) -> bool {
    c.in_fn.as_deref().is_some_and(|f| f == "ask_redraw" || f.ends_with("::ask_redraw"))
}

pub fn every_redraw_request_is_the_slots_own_or_says_why(root: &Path) {
    let root = root.to_path_buf();
    let sites = calls(&root, &[DIR], &[REDRAW]);
    println!(
        "redraw-reasons: {} files indexed under {DIR}; `{REDRAW}` called as a method, a path or by value",
        Index::of_dirs(&root, &[DIR]).files.len()
    );
    let (mut own, mut bad) = (0, Vec::new());
    for c in &sites {
        let what = format!("{}:{} `{}` in {}", c.file, c.line, c.callee, c.in_fn.as_deref().unwrap_or("(no fn)"));
        if in_ask_redraw(c) {
            own += 1;
            println!("site: {what}: the slot's own frame (`Slot::ask_redraw`)");
            continue;
        }
        let text = std::fs::read_to_string(root.join(&c.file)).expect("read");
        let lines: Vec<&str> = text.lines().collect();
        let others: Vec<usize> = sites.iter().filter(|d| d.file == c.file).map(|d| d.line).collect();
        match super::reason_above(&lines, c.line, "// redraw:", 4, &others) {
            Some(r) if !r.is_empty() => println!("site: {what}: {r}"),
            _ => bad.push(format!(
                "{what}: a platform redraw outside `Slot::ask_redraw`, with no `// redraw:` reason in the four lines above it \
                 (input asks `ask_input_redraw`, so a frame that changed nothing presents nothing)"
            )),
        }
    }
    println!("redraw-reasons: {} sites, {own} in Slot::ask_redraw (floor 1), {} without a reason (bound 0)", sites.len(), bad.len());
    assert!(own >= 1, "setup: no call inside `ask_redraw` -- the index is blind, or the slot's own redraw moved");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
