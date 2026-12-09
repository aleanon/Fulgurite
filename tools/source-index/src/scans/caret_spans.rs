//! The site logic of `tools/source-index/tests/caret_spans.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::collections::BTreeSet;

use std::path::Path;

use super::{Role, Scan, Target};
use crate::{line, macro_exprs, Index};
use quote::ToTokens;
use syn::visit::{self, Visit};

/// Callers outside the catalogue, each with the behaviour test that
/// paints it (`path:fn`, test). Empty: every caller today is a catalogue
/// widget's.
const CASES: &[(&str, &str)] = &[];

const DEFINED_IN: &str = "crates/fulgurite-widgets/src/caret.rs";

struct Site {
    at: String,
    owner: Option<String>,
    in_fn: String,
    ends: Option<syn::Expr>,
    /// Named but not called.
    as_value: bool,
}

struct Walk<'a> {
    file: &'a crate::File,
    owner: Vec<Option<String>>,
    in_fn: Vec<String>,
    out: Vec<Site>,
}

fn is_spans(path: &[String]) -> bool {
    path.last().is_some_and(|l| l == "spans") && (path.len() == 1 || path.iter().any(|s| s == "caret"))
}

impl Walk<'_> {
    fn here(&self, line: usize) -> String {
        format!("{}:{line} `{}`", self.file.path, self.in_fn.last().cloned().unwrap_or_default())
    }
}

impl<'ast> Visit<'ast> for Walk<'_> {
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        self.owner.push(crate::type_last(&i.self_ty));
        visit::visit_item_impl(self, i);
        self.owner.pop();
    }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.in_fn.push(f.sig.ident.to_string());
        self.owner.push(None);
        visit::visit_item_fn(self, f);
        self.owner.pop();
        self.in_fn.pop();
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.in_fn.push(f.sig.ident.to_string());
        visit::visit_impl_item_fn(self, f);
        self.in_fn.pop();
    }
    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*c.func {
            if is_spans(&self.file.resolve(&p.path)) {
                let at = self.here(line(p.path.segments.last().unwrap().ident.span()));
                let owner = self.owner.last().cloned().flatten();
                let in_fn = self.in_fn.last().cloned().unwrap_or_default();
                self.out.push(Site { at, owner, in_fn, ends: c.args.iter().nth(2).cloned(), as_value: false });
                for a in &c.args {
                    self.visit_expr(a);
                }
                return;
            }
        }
        visit::visit_expr_call(self, c);
    }
    fn visit_expr_path(&mut self, p: &'ast syn::ExprPath) {
        // Reached only outside a call's function position.
        let r = self.file.resolve(&p.path);
        if is_spans(&r) && r.len() > 1 {
            let at = self.here(line(p.path.segments.last().unwrap().ident.span()));
            let owner = self.owner.last().cloned().flatten();
            let in_fn = self.in_fn.last().cloned().unwrap_or_default();
            self.out.push(Site { at, owner, in_fn, ends: None, as_value: true });
        }
    }
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        for e in macro_exprs(mac) {
            self.visit_expr(&e);
        }
    }
}

/// Every `const` and `static` name in the index.
fn consts(ix: &Index) -> BTreeSet<String> {
    struct C<'a>(&'a mut BTreeSet<String>);
    impl<'ast> Visit<'ast> for C<'_> {
        fn visit_item_const(&mut self, c: &'ast syn::ItemConst) {
            self.0.insert(c.ident.to_string());
        }
        fn visit_impl_item_const(&mut self, c: &'ast syn::ImplItemConst) {
            self.0.insert(c.ident.to_string());
        }
        fn visit_item_static(&mut self, s: &'ast syn::ItemStatic) {
            self.0.insert(s.ident.to_string());
        }
    }
    let mut out = BTreeSet::new();
    for f in &ix.files {
        C(&mut out).visit_file(&f.ast);
    }
    out
}

/// Whether `e` passes ends in a shape of correct use; `Err` names why not.
fn ends_ok(e: &syn::Expr, consts: &BTreeSet<String>) -> Result<(), String> {
    match e {
        syn::Expr::Reference(r) => ends_ok(&r.expr, consts),
        syn::Expr::Paren(p) => ends_ok(&p.expr, consts),
        syn::Expr::Group(g) => ends_ok(&g.expr, consts),
        syn::Expr::Field(_) => Ok(()),
        syn::Expr::Array(a) if !a.elems.is_empty() => Ok(()),
        syn::Expr::Array(_) => Err("an empty array".into()),
        syn::Expr::Index(i) if matches!(&*i.index, syn::Expr::Range(r) if r.start.is_none() && r.end.is_none()) => {
            ends_ok(&i.expr, consts)
        }
        syn::Expr::MethodCall(m) if m.args.is_empty() && (m.method == "as_slice" || m.method == "as_ref") => {
            ends_ok(&m.receiver, consts)
        }
        syn::Expr::Path(p) if p.qself.is_none() && p.path.segments.len() == 1 => {
            let name = p.path.segments[0].ident.to_string();
            if consts.contains(&name) {
                Err(format!("`{name}`, a const or static"))
            } else if name.starts_with(|c: char| c.is_ascii_lowercase() || c == '_') {
                Ok(())
            } else {
                Err(format!("`{name}`, not a local binding"))
            }
        }
        other => Err(format!("`{}`, not a field, a non-empty array or a local", other.to_token_stream())),
    }
}

/// The corpus's view: the call role, with `crate::caret::spans`.
pub fn scan() -> Scan {
    Scan {
        name: "caret_spans",
        roles: &[Role::Call],
        dir: "crates/fulgurite-widgets/src",
        targets: |_| vec![Target::func("crate::caret::spans")],
        site: "",
        field_use: "",
        sites: Some(sites),
    }
}

/// Every site outside the definition's file: a call, or a naming by value.
fn found(ix: &Index) -> Vec<Site> {
    let mut sites = Vec::new();
    for f in &ix.files {
        if f.path == DEFINED_IN {
            continue;
        }
        let mut s = Walk { file: f, owner: Vec::new(), in_fn: Vec::new(), out: Vec::new() };
        s.visit_file(&f.ast);
        sites.extend(s.out);
    }
    sites
}

pub fn sites(root: &Path, dirs: &[&str], _targets: &[Target]) -> Vec<super::Site> {
    found(&Index::of_dirs(root, dirs))
        .into_iter()
        .map(|s| {
            let (file, rest) = s.at.split_once(':').unwrap_or((&s.at, "0"));
            let line = rest.split(' ').next().and_then(|l| l.parse().ok()).unwrap_or(0);
            super::Site { file: file.to_string(), line, what: s.at.clone() }
        })
        .collect()
}

pub fn every_caller_of_caret_spans_passes_ends(root: &std::path::Path) {
    let ix = Index::workspace_at(root);
    let widgets_nodes: BTreeSet<String> = ix
        .impls_of("Node")
        .into_iter()
        .filter(|i| i.file.starts_with("crates/fulgurite-widgets/src/"))
        .map(|i| i.self_name)
        .collect();
    let consts = consts(&ix);
    let sites = found(&ix);
    for u in ix.unseen() {
        println!("unseen (not judged): {}:{} {}", u.file, u.line, u.what);
    }
    let mut bad = Vec::new();
    let mut outside = 0;
    for s in &sites {
        let catalogue = s.owner.as_ref().is_some_and(|o| widgets_nodes.contains(o));
        println!(
            "caret::spans caller: {} (owner {:?}, {}) ends {}",
            s.at,
            s.owner,
            if catalogue { "in the catalogue" } else { "outside it" },
            s.ends.as_ref().map_or("-".into(), |e| e.to_token_stream().to_string())
        );
        if s.as_value {
            bad.push(format!("{} names caret::spans other than in a call; its ends cannot be read", s.at));
            continue;
        }
        match &s.ends {
            None => bad.push(format!("{} calls caret::spans with fewer than three arguments", s.at)),
            Some(e) => {
                if let Err(why) = ends_ok(e, &consts) {
                    bad.push(format!("{} passes no line ends to caret::spans: {why}", s.at));
                }
            }
        }
        if !catalogue {
            outside += 1;
            let key = format!("{}:{}", s.at.split(':').next().unwrap_or(""), s.in_fn);
            if !CASES.iter().any(|c| c.0 == key) {
                bad.push(format!(
                    "{} calls caret::spans outside the catalogue (no `impl Node` for {:?} in fulgurite-widgets/src) and CASES names no behaviour test for `{key}`",
                    s.at, s.owner
                ));
            }
        }
    }
    println!("caret::spans callers: {} ({} outside the catalogue, {} cases)", sites.len(), outside, CASES.len());
    // The three callers that existed when this was written: a scan that
    // finds fewer is blind.
    assert!(sites.len() >= 3, "setup: found {} callers of caret::spans, expected at least 3 -- the index is blind", sites.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
