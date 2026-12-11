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
    /// The arms' names whose body reads a `text` parameter (M100/T100.9):
    /// `.get("text")` or `["text"]`, on whatever it is called.
    reads_text: BTreeSet<String>,
}

/// Whether a block reads a parameter named `text`.
#[derive(Default)]
struct ReadsText(bool);

impl<'a> Visit<'a> for ReadsText {
    fn visit_expr_method_call(&mut self, c: &'a syn::ExprMethodCall) {
        if c.method == "get" && c.args.first().and_then(lit_str).as_deref() == Some("text") {
            self.0 = true;
        }
        visit::visit_expr_method_call(self, c);
    }
    fn visit_expr_index(&mut self, e: &'a syn::ExprIndex) {
        if lit_str(&e.index).as_deref() == Some("text") {
            self.0 = true;
        }
        visit::visit_expr_index(self, e);
    }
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
        let mut names = BTreeSet::new();
        pat_strs(&arm.pat, &mut names);
        if !names.is_empty() {
            let mut r = ReadsText::default();
            r.visit_expr(&arm.body);
            if r.0 {
                self.reads_text.extend(names.iter().cloned());
            }
        }
        self.arms.extend(names);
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

/// `TEXT_METHODS`' names, read from the agent's source.
fn text_marked(ix: &Index) -> BTreeSet<String> {
    let file = ix.file(AGENT).expect("the agent's lib.rs is indexed");
    let c = file
        .ast
        .items
        .iter()
        .find_map(|i| match i {
            syn::Item::Const(c) if c.ident == "TEXT_METHODS" => Some(c),
            _ => None,
        })
        .expect("setup: no `const TEXT_METHODS` in the agent's lib.rs");
    let syn::Expr::Reference(r) = &*c.expr else { panic!("TEXT_METHODS is not `&[..]`") };
    let syn::Expr::Array(a) = &*r.expr else { panic!("TEXT_METHODS is not `&[..]`") };
    a.elems.iter().map(|e| lit_str(e).expect("a TEXT_METHODS entry is a string")).collect()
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
    // M100/T100.9: a method that reads `text` carries the mark, and the
    // mark names only methods that read it.
    let marked = text_marked(ix);
    let mut reads: BTreeSet<String> = agent.reads_text.clone();
    reads.extend(window.reads_text.iter().cloned());
    println!("methods: read a `text` parameter {reads:?}; marked TEXT_METHODS {marked:?}");
    for m in reads.difference(&marked) {
        bad.push(format!("`{m}` reads a `text` parameter and is not in TEXT_METHODS: a method that sends text must be marked, so the line-break matrix sends it every break"));
    }
    for m in marked.difference(&reads) {
        bad.push(format!("`{m}` is in TEXT_METHODS and no router arm for it reads `text`"));
    }
    assert!(reads.len() >= 2, "setup: the scan found {} methods reading `text`: it is blind", reads.len());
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
