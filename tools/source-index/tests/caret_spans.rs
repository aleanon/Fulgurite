//! **Every caller of `caret::spans` passes line ends** — M98/T98.12
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-widgets-text-4).
//!
//! `caret::spans` gives a line-final cluster its trailing edge from its
//! `ends` argument; a caller passing none leaves the last glyph of every
//! line untinted (R-j-text-2). M96's scan read the top level of the
//! widgets crate's `src/` for the text `caret::spans(` and judged the ends
//! by whether the third comma-split argument was the text `&[]`, so an
//! alias (`use crate::caret::spans as tint`), a bare import, a file in a
//! subdirectory and an empty slice spelled otherwise all passed (R7's
//! probe: `planted.rs found: False`).
//!
//! **The behaviour is `crates/fulgurite-shell/tests/selection_tint_sweep.rs`**:
//! every catalogue node that Ctrl+A leaves holding selected text, painted
//! wrapped under the pinned face and judged by its pixels. This scan is
//! kept for what that sweep cannot reach, and it says which:
//!
//! - **every call**, found by the index (through `use` renames, in any
//!   directory under `crates/*/src`, inside macro arguments), passes ends
//!   in one of the shapes of correct use (rule 2): a field (`&self.line_ends`,
//!   through `&`, parentheses, `[..]`, `.as_slice()` or `.as_ref()`), a
//!   non-empty array literal (`&[self.shaped_size.0]`), or a local binding
//!   (a lower-case name that is not a `const` or `static` in the index).
//!   Everything else is refused: `&[]`, `&[][..]`, `[].as_slice()`, a
//!   zero-length repeat, `Default::default()`, a `const`;
//! - **a caller outside the catalogue** (a function whose `impl` is not of a
//!   type with an `impl Node` in `fulgurite-widgets/src`, which
//!   `catalogue_rows.rs` holds to the catalogue's rows) needs a behaviour
//!   case in [`CASES`], since the sweep cannot paint it;
//! - **`caret::spans` named other than in a call** (taken as a value) is
//!   refused, since its ends cannot be read.
//!
//! **What it cannot see** (the index's limits): a call a `macro_rules!`
//! body or a `quote!` writes, and a call through a function pointer stored
//! elsewhere than where `spans` is named. The sweep holds those for every
//! catalogue widget; a local whose value is an empty slice is accepted by
//! name, and the sweep is what judges it.

use std::collections::BTreeSet;

use fulgurite_source_index::{line, macro_exprs, Index};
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

struct Scan<'a> {
    file: &'a fulgurite_source_index::File,
    owner: Vec<Option<String>>,
    in_fn: Vec<String>,
    out: Vec<Site>,
}

fn is_spans(path: &[String]) -> bool {
    path.last().is_some_and(|l| l == "spans") && (path.len() == 1 || path.iter().any(|s| s == "caret"))
}

impl Scan<'_> {
    fn here(&self, line: usize) -> String {
        format!("{}:{line} `{}`", self.file.path, self.in_fn.last().cloned().unwrap_or_default())
    }
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        self.owner.push(fulgurite_source_index::type_last(&i.self_ty));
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

#[test]
fn every_caller_of_caret_spans_passes_ends() {
    let ix = Index::workspace();
    let widgets_nodes: BTreeSet<String> = ix
        .impls_of("Node")
        .into_iter()
        .filter(|i| i.file.starts_with("crates/fulgurite-widgets/src/"))
        .map(|i| i.self_name)
        .collect();
    let consts = consts(&ix);
    let mut sites = Vec::new();
    for f in &ix.files {
        if f.path == DEFINED_IN {
            continue;
        }
        let mut s = Scan { file: f, owner: Vec::new(), in_fn: Vec::new(), out: Vec::new() };
        s.visit_file(&f.ast);
        sites.extend(s.out);
    }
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
