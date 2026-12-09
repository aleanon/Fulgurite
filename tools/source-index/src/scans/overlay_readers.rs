//! The site logic of `tools/source-index/tests/overlay_readers.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::collections::{BTreeMap, BTreeSet};

use std::path::Path;

use super::{Role, Scan, Site, Target};
use crate::{idents_of, line, macro_exprs, type_last, Index, StructDef};
use quote::ToTokens;
use syn::visit::{self, Visit};

const SINK: &str = "OverlaySink";
const METHODS: &[&str] = &["len", "entry", "at", "is_empty", "defer", "clear", "refused"];
const TIP_TEST: &str = "crates/fulgurite-shell/tests/overlay_passive_tip.rs";

/// Readers that need no passive-tip case: `file:fn`, why, and the test
/// that holds the reason (`file::fn`, checked to exist). `top_active` and
/// the trap routine are the answers the rules ask; the rest is the overlay
/// machinery, which walks every entry (to paint, hit, dismiss or settle
/// it) and decides nothing by which one is on top.
const ALLOWED: &[(&str, &str, &str)] = &[
    (
        "crates/fulgurite/src/pass.rs:top_active",
        "the answer: the topmost entry that is not passive",
        "crates/fulgurite-shell/tests/overlay_passive_tip.rs::the_modal_tab_trap_holds_with_a_tip_open_under_boundaries",
    ),
    (
        "crates/fulgurite/src/pass.rs:modal_span",
        "the trap routine (M98/T98.1): the topmost entry that is modal, past any above it that is not",
        "crates/fulgurite-widgets/tests/event_matrix.rs::trap",
    ),
    (
        "crates/fulgurite/src/pass.rs:paint_overlaid",
        "paints every recorded entry in order and clears the sink first",
        "crates/fulgurite/tests/overlay.rs::a_popup_inside_a_scroller_paints_after_the_clip_is_popped",
    ),
    (
        "crates/fulgurite/src/pass.rs:hit_test_overlaid",
        "walks every entry from the top down for the first that holds the point",
        "crates/fulgurite/tests/overlay_stack.rs::a_press_in_the_overlap_reaches_the_top_overlay",
    ),
    (
        "crates/fulgurite/src/pass.rs:dismiss_outside",
        "walks every entry from the top down and dismisses those above the topmost one hit",
        "crates/fulgurite/tests/dismiss_click.rs::a_click_that_dismisses_a_menu_does_not_also_press_what_is_under_it",
    ),
    (
        "crates/fulgurite/src/pass.rs:settle_overlays",
        "records every open entry and every closed record, whatever its kind",
        "crates/fulgurite-shell/tests/overlay_focus.rs::escape_from_a_modal_returns_focus_to_its_trigger",
    ),
    (
        "crates/fulgurite/src/pass.rs:overlays_unsettled",
        "settle_overlays's question, over the same entries",
        "crates/fulgurite-shell/tests/overlay_focus.rs::escape_from_a_modal_returns_focus_to_its_trigger",
    ),
    (
        "crates/fulgurite/src/overlay.rs:defer",
        "`Deferring` forwards a deferral to the sink it wraps",
        "crates/fulgurite/tests/overlay.rs::an_overlay_is_hit_before_the_content_under_it",
    ),
    (
        "crates/fulgurite-shell/src/lib.rs:open_overlays",
        "`Host::open_overlays` answers how many are open, for tests and the agent",
        "crates/fulgurite-shell/tests/veil_escape.rs::escape_on_a_freshly_opened_veil_asks_to_dismiss",
    ),
];

/// The generic parameters bounded by `OverlaySink` in `g` (inline bounds
/// and `where` clauses).
fn sink_params(g: &syn::Generics) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let bounded = |b: &syn::punctuated::Punctuated<syn::TypeParamBound, syn::Token![+]>| {
        b.iter().any(|b| matches!(b, syn::TypeParamBound::Trait(t) if t.path.segments.last().is_some_and(|s| s.ident == SINK)))
    };
    for p in g.type_params() {
        if bounded(&p.bounds) {
            out.insert(p.ident.to_string());
        }
    }
    if let Some(w) = &g.where_clause {
        for pr in &w.predicates {
            if let syn::WherePredicate::Type(t) = pr {
                if bounded(&t.bounds) {
                    if let Some(n) = type_last(&t.bounded_ty) {
                        out.insert(n);
                    }
                }
            }
        }
    }
    out
}

/// Whether `t` holds a sink: `dyn OverlaySink`, `impl OverlaySink`, an
/// implementing type, or one of `params`.
fn is_sink_type(t: &syn::Type, impls: &BTreeSet<String>, params: &BTreeSet<String>) -> bool {
    let mut ids = BTreeSet::new();
    idents_of(t.to_token_stream(), &mut ids);
    ids.contains(SINK) || ids.iter().any(|i| impls.contains(i) || params.contains(i))
}

/// A function's name, its sink-bounded generics, its sink bindings, and
/// every binding's declared type name.
type FnScope = (String, BTreeSet<String>, BTreeSet<String>, BTreeMap<String, String>);

struct Reader {
    at: String,
    key: String,
    method: String,
    recv: String,
}

struct Walk<'a> {
    file: &'a crate::File,
    impls: &'a BTreeSet<String>,
    structs: &'a BTreeMap<String, StructDef>,
    /// The enclosing impl's self type and its sink-bounded generics.
    impl_ctx: Vec<(Option<String>, BTreeSet<String>)>,
    /// Per function: its name, its sink-bounded generics, its sink
    /// bindings, and every binding's declared type name (for `p.f`).
    fns: Vec<FnScope>,
    out: Vec<Reader>,
    seen_methods: usize,
}

impl Walk<'_> {
    fn params(&self) -> BTreeSet<String> {
        let mut p = self.impl_ctx.last().map(|c| c.1.clone()).unwrap_or_default();
        if let Some(f) = self.fns.last() {
            p.extend(f.1.iter().cloned());
        }
        p
    }

    /// Whether struct `s`'s field `f` is a sink, by its declared type and
    /// the struct's own bounds.
    fn field_is_sink(&self, s: &str, f: &str) -> bool {
        let Some(sd) = self.structs.get(s) else { return false };
        let params = sink_params(&sd.generics);
        sd.fields.iter().any(|(n, t)| n == f && is_sink_type(t, self.impls, &params))
    }

    fn recv_is_sink(&self, e: &syn::Expr) -> bool {
        match e {
            syn::Expr::Paren(p) => self.recv_is_sink(&p.expr),
            syn::Expr::Reference(r) => self.recv_is_sink(&r.expr),
            syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => self.recv_is_sink(&u.expr),
            syn::Expr::Path(p) if p.path.segments.len() == 1 => {
                let n = p.path.segments[0].ident.to_string();
                self.fns.last().is_some_and(|f| f.2.contains(&n))
            }
            syn::Expr::Field(fe) => {
                // A named field or a tuple struct's position (R-o-close-1).
                let field = crate::member_name(&fe.member);
                match &*fe.base {
                    syn::Expr::Path(p) if p.path.is_ident("self") => {
                        let owner = self.impl_ctx.last().and_then(|c| c.0.clone());
                        owner.is_some_and(|o| self.field_is_sink(&o, &field))
                    }
                    syn::Expr::Path(p) if p.path.segments.len() == 1 => {
                        let n = p.path.segments[0].ident.to_string();
                        let ty = self.fns.last().and_then(|f| f.3.get(&n).cloned());
                        ty.is_some_and(|t| self.field_is_sink(&t, &field))
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    /// The sink method a path names: `OverlaySink::m`, or `<T>::m` with
    /// `OverlaySink` in `T`.
    fn sink_method(&self, p: &syn::ExprPath) -> Option<String> {
        let path = self.file.resolve(&p.path);
        let n = path.len();
        let ufcs = n >= 2 && path[n - 2] == SINK;
        let qualified = p.qself.as_ref().is_some_and(|q| {
            let mut ids = BTreeSet::new();
            idents_of(q.ty.to_token_stream(), &mut ids);
            ids.contains(SINK)
        });
        ((ufcs || qualified) && n >= 1 && METHODS.contains(&path[n - 1].as_str())).then(|| path[n - 1].clone())
    }

    fn push(&mut self, line: usize, method: &str, recv: String) {
        let name = self.fns.last().map(|f| f.0.clone()).unwrap_or_default();
        self.out.push(Reader {
            at: format!("{}:{line} `{name}`", self.file.path),
            key: format!("{}:{name}", self.file.path),
            method: method.to_string(),
            recv,
        });
    }

    fn enter_fn(&mut self, name: String, sig: &syn::Signature) {
        let generics = sink_params(&sig.generics);
        let mut all = self.params();
        all.extend(generics.iter().cloned());
        let (mut sinks, mut types) = (BTreeSet::new(), BTreeMap::new());
        for a in &sig.inputs {
            let syn::FnArg::Typed(t) = a else { continue };
            let syn::Pat::Ident(pi) = &*t.pat else { continue };
            let n = pi.ident.to_string();
            if is_sink_type(&t.ty, self.impls, &all) {
                sinks.insert(n.clone());
            }
            if let Some(tl) = type_last(&t.ty) {
                types.insert(n, tl);
            }
        }
        self.fns.push((name, generics, sinks, types));
    }
}

impl<'ast> Visit<'ast> for Walk<'_> {
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        self.impl_ctx.push((type_last(&i.self_ty), sink_params(&i.generics)));
        visit::visit_item_impl(self, i);
        self.impl_ctx.pop();
    }
    fn visit_item_trait(&mut self, t: &'ast syn::ItemTrait) {
        self.impl_ctx.push((None, sink_params(&t.generics)));
        visit::visit_item_trait(self, t);
        self.impl_ctx.pop();
    }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.impl_ctx.push((None, BTreeSet::new()));
        self.enter_fn(f.sig.ident.to_string(), &f.sig);
        visit::visit_item_fn(self, f);
        self.fns.pop();
        self.impl_ctx.pop();
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.enter_fn(f.sig.ident.to_string(), &f.sig);
        visit::visit_impl_item_fn(self, f);
        self.fns.pop();
    }
    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        self.enter_fn(f.sig.ident.to_string(), &f.sig);
        visit::visit_trait_item_fn(self, f);
        self.fns.pop();
    }
    fn visit_local(&mut self, l: &'ast syn::Local) {
        if let syn::Pat::Type(pt) = &l.pat {
            if let syn::Pat::Ident(pi) = &*pt.pat {
                let params = self.params();
                if is_sink_type(&pt.ty, self.impls, &params) {
                    if let Some(f) = self.fns.last_mut() {
                        f.2.insert(pi.ident.to_string());
                    }
                }
            }
        }
        visit::visit_local(self, l);
    }
    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        let name = m.method.to_string();
        if METHODS.contains(&name.as_str()) {
            self.seen_methods += 1;
            if self.recv_is_sink(&m.receiver) {
                self.push(line(m.method.span()), &name, m.receiver.to_token_stream().to_string());
            }
        }
        visit::visit_expr_method_call(self, m);
    }
    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*c.func {
            if let Some(m) = self.sink_method(p) {
                let recv = c.args.first().map(|a| a.to_token_stream().to_string()).unwrap_or_default();
                self.push(line(p.path.segments.last().unwrap().ident.span()), &m, recv);
            }
        } else {
            self.visit_expr(&c.func);
        }
        // The function position is the call above, not a naming by value.
        for a in &c.args {
            self.visit_expr(a);
        }
    }
    fn visit_expr_path(&mut self, p: &'ast syn::ExprPath) {
        // A sink method named by value (`map(OverlaySink::len)`,
        // M100/T100.11): its receiver is whatever it is handed later.
        if let Some(m) = self.sink_method(p) {
            self.push(line(p.path.segments.last().unwrap().ident.span()), &m, "(named by value)".into());
        }
    }
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        for e in macro_exprs(mac) {
            self.visit_expr(&e);
        }
    }
}

/// The corpus's view: the call role, with the sink's methods on a receiver
/// declared `&mut dyn OverlaySink`, and the field role (a sink field
/// declared each way, then read through `self`).
pub fn scan() -> Scan {
    Scan {
        name: "overlay_readers",
        roles: &[Role::Call, Role::Field],
        dir: "crates/fulgurite/src",
        targets: |_| {
            let mut t: Vec<Target> = METHODS.iter().map(|m| Target::method(m, "dyn OverlaySink", "OverlaySink", "OverlaySink")).collect();
            t.push(Target::typed("Box<dyn OverlaySink>", "sink", &["field"]));
            t
        },
        site: "",
        field_use: "impl Probe {\n    fn probe(&mut self) {\n        let _ = self.__ACCESS__.len();\n    }\n}",
        sites: Some(sites),
    }
}

/// The sink types, every reader of a declared sink, and how many calls of
/// a sink method's name were judged by receiver.
fn found(ix: &Index) -> (BTreeSet<String>, Vec<Reader>, usize) {
    let impls: BTreeSet<String> = ix.impls_of(SINK).into_iter().map(|i| i.self_name).collect();
    // A `type` alias that names a sink is one (R-o-close-2), through
    // chains of aliases: `type Kept = Box<dyn OverlaySink>;`.
    let mut sinky = impls.clone();
    let aliases = ix.type_aliases();
    loop {
        let more: BTreeSet<String> =
            aliases.iter().filter(|(n, t)| !sinky.contains(*n) && is_sink_type(t, &sinky, &BTreeSet::new())).map(|(n, _)| n.clone()).collect();
        if more.is_empty() {
            break;
        }
        sinky.extend(more);
    }
    let structs: BTreeMap<String, StructDef> = ix.structs().into_iter().map(|s| (s.name.clone(), s)).collect();
    let mut readers = Vec::new();
    let mut seen = 0;
    for f in &ix.files {
        let mut s = Walk { file: f, impls: &sinky, structs: &structs, impl_ctx: Vec::new(), fns: Vec::new(), out: Vec::new(), seen_methods: 0 };
        s.visit_file(&f.ast);
        seen += s.seen_methods;
        readers.extend(s.out);
    }
    (impls, readers, seen)
}

pub fn sites(root: &Path, dirs: &[&str], _targets: &[Target]) -> Vec<Site> {
    found(&Index::of_dirs(root, dirs)).1.into_iter().map(|r| Site { file: r.at.split(':').next().unwrap_or("").to_string(), line: r.at.split(':').nth(1).and_then(|l| l.split(' ').next()).and_then(|l| l.parse().ok()).unwrap_or(0), what: format!("{}.{}", r.recv, r.method) }).collect()
}

pub fn every_overlay_sink_reader_is_known(root: &std::path::Path) {
    let root = root.to_path_buf();
    let ix = Index::workspace_at(&root);
    let (impls, readers, seen) = found(&ix);
    let test = std::fs::read_to_string(root.join(TIP_TEST)).expect("the passive-tip test");
    let cased = |fname: &str| {
        let marker = format!("site: {fname}");
        test.match_indices(&marker).any(|(k, _)| !test[k + marker.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    };
    let mut by_fn: BTreeMap<String, Vec<&Reader>> = BTreeMap::new();
    for r in &readers {
        by_fn.entry(r.key.clone()).or_default().push(r);
    }
    let mut bad = Vec::new();
    for (key, rs) in &by_fn {
        let fname = key.rsplit(':').next().unwrap_or("");
        let why = ALLOWED.iter().find(|a| a.0 == key).map(|a| a.1.to_string());
        let how = match why {
            Some(w) => format!("allowed: {w}"),
            None if cased(fname) => format!("a `site: {fname}` case in {TIP_TEST}"),
            None => {
                for r in rs {
                    bad.push(format!(
                        "{} reads an overlay sink (`{}.{}(..)`) and is neither allowed nor given a `site: {fname}` case in {TIP_TEST}; ask `pass::top_active` for the topmost non-passive entry",
                        r.at, r.recv, r.method
                    ));
                }
                "UNKNOWN".to_string()
            }
        };
        let calls: Vec<String> = rs.iter().map(|r| format!("{}.{}", r.recv, r.method)).collect();
        println!("overlay reader: {key} ({how}): {calls:?}");
    }
    for (key, _, case) in ALLOWED {
        if !by_fn.contains_key(*key) {
            bad.push(format!("ALLOWED names `{key}`, which reads no overlay sink"));
        }
        let (file, f) = case.split_once("::").expect("a case is `file::fn`");
        let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
        if !text.contains(&format!("fn {f}(")) {
            bad.push(format!("ALLOWED's `{key}` cites `{case}`, and {file} has no `fn {f}`"));
        }
    }
    // The rules that ask `top_active` each have a case with a passive
    // overlay open (M96/T96.0, the retired script's second half).
    let mut askers = BTreeSet::new();
    for c in ix.calls() {
        if c.callee == "top_active" {
            if let Some(f) = &c.in_fn {
                let fname = f.rsplit("::").next().unwrap_or(f).to_string();
                if !cased(&fname) {
                    bad.push(format!("{}:{} `{f}` asks `top_active` and has no `site: {fname}` case in {TIP_TEST}", c.file, c.line));
                }
                askers.insert(fname);
            }
        }
    }
    println!("top_active askers: {askers:?}");
    for u in ix.unseen() {
        println!("unseen (not judged): {}:{} {}", u.file, u.line, u.what);
    }
    println!(
        "overlay-readers: {} reads of a declared sink in {} functions; sink types {impls:?}; {seen} calls of a sink method's name judged by receiver",
        readers.len(),
        by_fn.len()
    );
    assert!(
        by_fn.len() >= 3 && by_fn.keys().any(|k| k.ends_with(":top_active")) && askers.len() >= 3,
        "setup: {} readers (top_active among them: {}), {} askers -- the scan is blind",
        by_fn.len(),
        by_fn.keys().any(|k| k.ends_with(":top_active")),
        askers.len()
    );
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
