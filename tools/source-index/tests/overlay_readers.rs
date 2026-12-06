//! **Every reader of an overlay sink is a known one, where the index can
//! tell** — M98/T98.14 (`docs/plan-review-fixes-f0cbf519.md`, R-m-gates-4).
//!
//! Overlay rules about focus must ask for the topmost **non-passive**
//! overlay (`pass::top_active`): a tooltip opens whenever its control has
//! keyboard focus, so the topmost entry of any kind is often passive
//! (R-j-frame-2, -3). `scripts/check_overlay_top.sh` refused the shapes of
//! a last-entry read it knew (`<ov>.len() - 1`, `saturating_sub(1)`, ..)
//! on receivers named like a sink (`ov`, `*overlay*`), so
//! `sink.entry(sink.len() - 1)`, `ov.entry(ov.len() - 1usize)` and
//! `(0..ov.len()).map(|k| ov.entry(k)).last()` all passed (R7's probe:
//! "last-entry reads 1 (Escape 1)" before and after). Matching sink
//! methods by name alone cannot replace it: `len` and `entry` are also
//! `Vec::len` and `HashMap::entry`, and the index has no receiver types.
//!
//! So this scan **enumerates readers, not shapes of misuse** (rule 2),
//! where the receiver's type is declared: every call of an
//! [`OverlaySink`](../../crates/fulgurite/src/overlay.rs) method (`len`,
//! `entry`, `at`, `is_empty`, `defer`, `clear`, `refused`) whose receiver is
//!
//! - a parameter or typed `let` whose type holds `dyn OverlaySink`, `impl
//!   OverlaySink`, a type that implements it (`Overlays`, `NoOverlays`), or
//!   a generic parameter bounded by it (on the function or its `impl`);
//! - a field (`self.f`, `p.f` for a parameter `p` of a workspace struct)
//!   whose declared type is one of those, the struct's own generic bounds
//!   read;
//! - or a UFCS `OverlaySink::m(..)` call,
//!
//! is in a function that [`ALLOWED`] names with its reason (`top_active`,
//! the trap routine `modal_span`, the overlay machinery that paints, hits
//! and dismisses every entry), or in one with a `site: <fn>` case in
//! `crates/fulgurite-shell/tests/overlay_passive_tip.rs`, which runs its
//! rule with a passive overlay open. The members are printed.
//!
//! **What it cannot see, and what holds the rule there**: a receiver whose
//! type is not declared where the index reads it (an untyped local of a
//! concrete sink type, a sink reached through a method's return value, a
//! closure's parameter). The behaviour that holds those is the event
//! matrix's trap pass with a passive tip open over the modal
//! (`crates/fulgurite-widgets/tests/event_matrix.rs`, M97/T97.11), which
//! this scan is paired with.

use std::collections::{BTreeMap, BTreeSet};

use fulgurite_source_index::{idents_of, line, macro_exprs, type_last, workspace_root, Index, StructDef};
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

struct Scan<'a> {
    file: &'a fulgurite_source_index::File,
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

impl Scan<'_> {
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
                let syn::Member::Named(field) = &fe.member else { return false };
                let field = field.to_string();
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

impl<'ast> Visit<'ast> for Scan<'_> {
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
            let path = self.file.resolve(&p.path);
            let n = path.len();
            let ufcs = n >= 2 && path[n - 2] == SINK && METHODS.contains(&path[n - 1].as_str());
            let qualified = p.qself.as_ref().is_some_and(|q| {
                let mut ids = BTreeSet::new();
                idents_of(q.ty.to_token_stream(), &mut ids);
                ids.contains(SINK)
            }) || (n >= 2 && path[n - 2] == SINK);
            if (ufcs || qualified) && METHODS.contains(&path[n - 1].as_str()) {
                let recv = c.args.first().map(|a| a.to_token_stream().to_string()).unwrap_or_default();
                self.push(line(p.path.segments.last().unwrap().ident.span()), &path[n - 1], recv);
            }
        }
        visit::visit_expr_call(self, c);
    }
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        for e in macro_exprs(mac) {
            self.visit_expr(&e);
        }
    }
}

#[test]
fn every_overlay_sink_reader_is_known() {
    let root = workspace_root();
    let ix = Index::workspace();
    let impls: BTreeSet<String> = ix.impls_of(SINK).into_iter().map(|i| i.self_name).collect();
    let structs: BTreeMap<String, StructDef> = ix.structs().into_iter().map(|s| (s.name.clone(), s)).collect();
    let mut readers = Vec::new();
    let mut seen = 0;
    for f in &ix.files {
        let mut s = Scan { file: f, impls: &impls, structs: &structs, impl_ctx: Vec::new(), fns: Vec::new(), out: Vec::new(), seen_methods: 0 };
        s.visit_file(&f.ast);
        seen += s.seen_methods;
        readers.extend(s.out);
    }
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
