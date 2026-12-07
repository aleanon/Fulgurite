//! **Every method a router answers has a row in `METHODS`, and every row
//! is routed** — M99/T99.6 (`docs/plan-review-fixes-a78486f0.md`,
//! R-n-agent-6).
//!
//! A recording kept a method by its prefix (`input.*`), so `app.setPalette`
//! and `app.retry` were dropped. `fulgurite_agent::METHODS` classes each
//! method (query, step, the window's), and a `match` over `&str` always has
//! a `_` arm, so the compiler cannot hold the routers to it. This scan
//! does: it reads the string patterns of every `match` arm, and every
//! `method == "…"` comparison, in the agent's routers (`Agent::handle`,
//! `Agent::handle_input`, `Agent::dispatch_input`) and the window's
//! (`answer_agent` in `fulgurite-winit`), and holds the set equal to the
//! table's rows, both ways. A name the window's `match` answers must be
//! classed as the window's, and one the agent's answer must not.
//!
//! **What it cannot see** (the index's limits): a name routed by a
//! function the routers call with a computed string, or inside a macro's
//! tokens (`matches!`): the routers use neither for routing, and a name
//! only a macro routes would read as a row nobody routes, which fails.

use std::collections::{BTreeMap, BTreeSet};

use fulgurite_source_index::{workspace_root, Index};
use syn::visit::{self, Visit};

const AGENT: &str = "crates/fulgurite-agent/src/lib.rs";
const WINIT: &str = "crates/fulgurite-winit/src/lib.rs";
const AGENT_ROUTERS: [&str; 3] = ["handle", "handle_input", "dispatch_input"];
const WINDOW_ROUTER: &str = "answer_agent";

fn is_method_name(s: &str) -> bool {
    let Some((ns, name)) = s.split_once('.') else { return false };
    matches!(ns, "ui" | "app" | "input") && !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric())
}

/// The method names a function routes: string patterns of its `match`
/// arms, and string operands of `==` against a path.
#[derive(Default)]
struct Routed {
    arms: BTreeSet<String>,
    compared: BTreeSet<String>,
}

fn lit_str(e: &syn::Expr) -> Option<String> {
    match e {
        syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) => Some(s.value()),
        _ => None,
    }
}

fn pat_strs(p: &syn::Pat, out: &mut BTreeSet<String>) {
    match p {
        syn::Pat::Lit(syn::PatLit { lit: syn::Lit::Str(s), .. }) => {
            if is_method_name(&s.value()) {
                out.insert(s.value());
            }
        }
        syn::Pat::Or(o) => o.cases.iter().for_each(|c| pat_strs(c, out)),
        syn::Pat::Paren(pp) => pat_strs(&pp.pat, out),
        _ => {}
    }
}

impl<'a> Visit<'a> for Routed {
    fn visit_arm(&mut self, arm: &'a syn::Arm) {
        pat_strs(&arm.pat, &mut self.arms);
        visit::visit_arm(self, arm);
    }
    fn visit_expr_binary(&mut self, b: &'a syn::ExprBinary) {
        if matches!(b.op, syn::BinOp::Eq(_)) {
            for (l, r) in [(&*b.left, &*b.right), (&*b.right, &*b.left)] {
                if let (Some(s), syn::Expr::Path(_)) = (lit_str(l), r) {
                    if is_method_name(&s) {
                        self.compared.insert(s);
                    }
                }
            }
        }
        visit::visit_expr_binary(self, b);
    }
}

/// `METHODS`' rows, `(name, class)`, read from the agent's source.
fn table(ix: &Index) -> BTreeMap<String, String> {
    let file = ix.file(AGENT).expect("the agent's lib.rs is indexed");
    let mut rows = BTreeMap::new();
    for item in &file.ast.items {
        let syn::Item::Const(c) = item else { continue };
        if c.ident != "METHODS" {
            continue;
        }
        let syn::Expr::Reference(r) = &*c.expr else { panic!("METHODS is not `&[..]`") };
        let syn::Expr::Array(a) = &*r.expr else { panic!("METHODS is not `&[..]`") };
        for e in &a.elems {
            let syn::Expr::Tuple(t) = e else { panic!("a METHODS row is not a tuple") };
            let name = lit_str(&t.elems[0]).expect("a row's first field is a string");
            let syn::Expr::Path(p) = &t.elems[1] else { panic!("a row's class is not a path") };
            let class = p.path.segments.last().unwrap().ident.to_string();
            assert!(rows.insert(name.clone(), class).is_none(), "METHODS holds `{name}` twice");
        }
    }
    rows
}

fn routed(ix: &Index, file: &str, names: &[&str]) -> Routed {
    let mut r = Routed::default();
    let mut found = Vec::new();
    for f in ix.fns().into_iter().filter(|f| f.file == file && names.contains(&f.name.as_str())) {
        found.push(f.name.clone());
        r.visit_block(&f.block);
    }
    for n in names {
        assert!(found.iter().any(|f| f == n), "setup: no `{n}` in {file}: the router moved");
    }
    r
}

/// The verdict for one tree of sources: the failures, by name.
fn judge(ix: &Index) -> (Vec<String>, String) {
    let rows = table(ix);
    let agent = routed(ix, AGENT, &AGENT_ROUTERS);
    let window = routed(ix, WINIT, &[WINDOW_ROUTER]);
    let mut all: BTreeSet<String> = BTreeSet::new();
    all.extend(agent.arms.iter().cloned());
    all.extend(agent.compared.iter().cloned());
    all.extend(window.arms.iter().cloned());
    all.extend(window.compared.iter().cloned());
    let mut bad = Vec::new();
    for m in &all {
        if !rows.contains_key(m) {
            bad.push(format!("`{m}` is routed and has no row in METHODS"));
        }
    }
    for m in rows.keys() {
        if !all.contains(m) {
            bad.push(format!("`{m}` has a row in METHODS and no router answers it"));
        }
    }
    for m in &window.arms {
        if rows.get(m).is_some_and(|c| !c.starts_with("Window")) {
            bad.push(format!("`{m}` is answered by the window's router and not classed as the window's"));
        }
    }
    for m in agent.arms.iter().chain(&agent.compared) {
        if rows.get(m).is_some_and(|c| c.starts_with("Window")) {
            bad.push(format!("`{m}` is answered by the agent and classed as the window's"));
        }
    }
    let summary = format!(
        "methods: {} rows; routed {} (agent arms {}, agent comparisons {}, window arms {}, window comparisons {}); bound >= 30",
        rows.len(),
        all.len(),
        agent.arms.len(),
        agent.compared.len(),
        window.arms.len(),
        window.compared.len()
    );
    assert!(all.len() >= 30, "setup: the scan read {} routed names: it is blind", all.len());
    (bad, summary)
}

#[test]
fn every_routed_method_has_a_row_and_every_row_is_routed() {
    let ix = Index::of_files(&workspace_root(), &[AGENT, WINIT]);
    let (bad, summary) = judge(&ix);
    println!("{summary}; failures {}", bad.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
