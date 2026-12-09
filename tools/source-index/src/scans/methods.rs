//! The site logic of `tools/source-index/tests/methods.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::collections::{BTreeMap, BTreeSet};

use crate::{Index};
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

pub fn every_routed_method_has_a_row_and_every_row_is_routed(root: &std::path::Path) {
    let ix = Index::of_files(root, &[AGENT, WINIT]);
    let (bad, summary) = judge(&ix);
    println!("{summary}; failures {}", bad.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
