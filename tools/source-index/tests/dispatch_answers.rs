//! **Every dispatch answer is consumed** — M98/T98.10
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-core-frame-3).
//!
//! A node that consumed an event may have changed what its layout
//! resolves, so a bounded host must mark it; a path that throws away what
//! a dispatch answered marks nothing, and paints last frame's look under
//! `Boundaries` (M96/T96.1, R-j-frame-1). The four entries
//! (`dispatch_now`, `deliver`, `dispatch_overlaid_into`,
//! `request_context_at`) are `#[must_use]`, but rustc and clippy
//! (`let_underscore_must_use`) pass `_ = f()`, `let _name = f()`, and any
//! expression that wraps the call (`let _ = !f()`, `f().then_some(())`,
//! `if f() {}`), and `scripts/check_dispatch_marks.sh` refused five
//! spellings of a discard and so passed every other one (R7's probe:
//! "calls 15, used 12", three wrappers read as used).
//!
//! **This scan lists the shapes of use, and refuses everything else**
//! (rule 2). A call to one of the four (by name, through `use` renames, by
//! method, path or UFCS, inside macro arguments too) is consumed only as:
//!
//! - an `if` or `while` condition whose branch is not empty, or an `if`
//!   with an `else` (through `!`, parentheses, and the operands of `&&` and
//!   `||`);
//! - a `match` scrutinee, or the expression of an `if let`/`while let`;
//! - the iterator of a `for` whose body is not empty and whose item is
//!   bound to a name not starting `_`;
//! - a `let` binding to a name not starting `_` that the function reads
//!   later, or an assignment to such a name or to a field;
//! - an operand of `&&`/`||`/`|`/`&` whose whole expression is consumed in
//!   one of these shapes;
//! - the argument of `assert!`/`debug_assert!`, or an operand of
//!   `assert_eq!`/`assert_ne!` and their `debug_` forms;
//! - the value a function returns (its tail or a `return`), **only when
//!   that function is itself `#[must_use]`; it then joins the scanned set**,
//!   transitively, because a function that returns the answer without
//!   `#[must_use]` lets every caller discard it in a shape rustc passes.
//!
//! Anything else is refused unless [`ALLOW`] names the function with its
//! reason (a function returning the answer unmarked: [`RETURNS`]), and there only as `#[allow(clippy::let_underscore_must_use)]
//! let _ =` (so a second, unexplained discard cannot hide behind the
//! first). And outside the pass nothing reads `.nodes().len()` of a
//! `Consumed` as a mark (R-j-frame-4: ask `Consumed::mark` and
//! `taker_since`); that half names the call chain, which is the API's.
//!
//! **`Backend::set_shaders` is held the same way**
//! ([`every_shader_refusal_is_consumed`], M99/T99.18, R-n-reload-5): its
//! answer names the shaders a backend refused, and a WGSL error builds, so
//! a discarded answer is a broken shader drawn as its fallback in silence
//! (the window's swap and install both wrote `let _refused =`). A
//! forwarding wrapper's own `set_shaders` returning it is a use, since its
//! caller is judged.
//!
//! **What it cannot see** (the index's limits): a call a macro's tokens
//! hide (a `macro_rules!` body), and a call through a function pointer or a
//! trait object, which has no name to match. The behaviour is
//! `crates/fulgurite-shell/tests/consumers_marked.rs`.

use std::collections::{BTreeMap, BTreeSet};

use fulgurite_source_index::{line, macro_exprs, FnDef, Index};
use quote::ToTokens;
use syn::visit::{self, Visit};

/// `path:fn` and its reason.
const ALLOW: &[(&str, &str)] = &[
    (
        "crates/fulgurite-shell/src/lib.rs:paste_as_typing",
        "the release of an Enter the paste pressed goes to the focused field that took the press, and a press \
         that landed set `handled`, so `mark_handled` marks the whole set after the loop",
    ),
    (
        "crates/fulgurite/src/pass.rs:tell_focus",
        "`Event::Focus` bubbles from the old or new holder, and both holders are marked by whoever moved focus \
         (`mark_pointer_focus`, the driver's `focus_moved`); an ancestor is on the layout walk to that mark. \
         M94's R-h-frame-2 closed not-reproduced on this",
    ),
];

/// Functions that return an answer without `#[must_use]`, each with the
/// reason its callers have nothing to mark. Refused by default (rule 2).
const RETURNS: &[(&str, &str)] = &[(
    "crates/fulgurite/src/pass.rs:dispatch_overlaid",
    "it hands `dispatch_overlaid_into` a fresh `Consumed` and drops it, so no caller can mark from its answer \
     whatever it does with the bool; a host that marks calls `dispatch_overlaid_into` (the driver) and is \
     judged there. Its callers are tests and the alloc-free firmware fixture, which run no bounded host",
)];

const ENTRIES: &[&str] = &["dispatch_now", "deliver", "dispatch_overlaid_into", "request_context_at"];

#[derive(Clone, Debug)]
enum Ctx {
    /// Consumed, and how.
    Used(&'static str),
    /// A `let` or assignment to this name: consumed if it is read later.
    Bound(String),
    /// Returned from the enclosing function.
    Returned,
    /// Anything else, named for the message.
    Other(String),
}

struct Site {
    file: String,
    line: usize,
    func: String,
    callee: String,
    ctx: Ctx,
    /// The statement carried `#[allow(clippy::let_underscore_must_use)]`.
    explicit: bool,
}

struct Walk<'a> {
    targets: &'a BTreeSet<String>,
    renames: &'a BTreeMap<String, Vec<String>>,
    file: String,
    func: String,
    ctx: Ctx,
    /// What a block's tail expression is (`Returned` for the body).
    tail: Ctx,
    explicit: bool,
    out: Vec<Site>,
}

fn callee_of(e: &syn::Expr, renames: &BTreeMap<String, Vec<String>>) -> Option<String> {
    match e {
        syn::Expr::MethodCall(m) => Some(m.method.to_string()),
        syn::Expr::Call(c) => match &*c.func {
            syn::Expr::Path(p) => {
                let first = p.path.segments.first()?.ident.to_string();
                if p.path.segments.len() == 1 {
                    if let Some(full) = renames.get(&first) {
                        return full.last().cloned();
                    }
                }
                Some(p.path.segments.last()?.ident.to_string())
            }
            _ => None,
        },
        _ => None,
    }
}

fn block_empty(b: &syn::Block) -> bool {
    b.stmts.is_empty()
}

impl Walk<'_> {
    fn with<F: FnOnce(&mut Self)>(&mut self, ctx: Ctx, f: F) {
        let saved = std::mem::replace(&mut self.ctx, ctx);
        f(self);
        self.ctx = saved;
    }

    fn block_with_tail(&mut self, b: &syn::Block, tail: Ctx) {
        let saved = std::mem::replace(&mut self.tail, tail);
        self.visit_block(b);
        self.tail = saved;
    }
}

impl<'ast> Visit<'ast> for Walk<'_> {
    fn visit_block(&mut self, b: &'ast syn::Block) {
        let n = b.stmts.len();
        for (k, s) in b.stmts.iter().enumerate() {
            match s {
                syn::Stmt::Local(l) => {
                    let explicit = l.attrs.iter().any(|a| a.to_token_stream().to_string().contains("let_underscore_must_use"));
                    let ctx = match &l.pat {
                        syn::Pat::Ident(i) if !i.ident.to_string().starts_with('_') => Ctx::Bound(i.ident.to_string()),
                        syn::Pat::Type(t) => match &*t.pat {
                            syn::Pat::Ident(i) if !i.ident.to_string().starts_with('_') => Ctx::Bound(i.ident.to_string()),
                            _ => Ctx::Other(format!("`let {}`", l.pat.to_token_stream())),
                        },
                        p => Ctx::Other(format!("`let {}`", p.to_token_stream())),
                    };
                    if let Some(init) = &l.init {
                        let saved = std::mem::replace(&mut self.explicit, explicit);
                        self.with(ctx, |w| w.visit_expr(&init.expr));
                        self.explicit = saved;
                        if let Some((_, d)) = &init.diverge {
                            self.with(Ctx::Other("a `let .. else`'s else".into()), |w| w.visit_expr(d));
                        }
                    }
                }
                syn::Stmt::Expr(e, semi) => {
                    let ctx = if semi.is_none() && k + 1 == n { self.tail.clone() } else { Ctx::Other("a statement".into()) };
                    self.with(ctx, |w| w.visit_expr(e));
                }
                syn::Stmt::Macro(m) => {
                    let ctx = Ctx::Other("a statement".into());
                    self.with(ctx, |w| w.macro_args(&m.mac));
                }
                syn::Stmt::Item(_) => {}
            }
        }
    }

    fn visit_expr(&mut self, e: &'ast syn::Expr) {
        if let Some(c) = callee_of(e, self.renames) {
            if self.targets.contains(&c) {
                let at = match e {
                    syn::Expr::MethodCall(m) => line(m.method.span()),
                    syn::Expr::Call(c) => line(c.func.to_token_stream().into_iter().last().unwrap().span()),
                    _ => 0,
                };
                self.out.push(Site {
                    file: self.file.clone(),
                    line: at,
                    func: self.func.clone(),
                    callee: c,
                    ctx: self.ctx.clone(),
                    explicit: self.explicit,
                });
            }
        }
        let inherit = self.ctx.clone();
        match e {
            syn::Expr::If(i) => {
                let live = !block_empty(&i.then_branch) || i.else_branch.is_some();
                let cond = if live { Ctx::Used("an `if` condition") } else { Ctx::Other("an `if` with an empty branch".into()) };
                self.with(cond, |w| w.visit_expr(&i.cond));
                let tail = inherit.clone();
                self.block_with_tail(&i.then_branch, tail.clone());
                if let Some((_, el)) = &i.else_branch {
                    self.with(tail, |w| w.visit_expr(el));
                }
            }
            syn::Expr::While(wh) => {
                let cond = if !block_empty(&wh.body) { Ctx::Used("a `while` condition") } else { Ctx::Other("a `while` with an empty body".into()) };
                self.with(cond, |w| w.visit_expr(&wh.cond));
                self.block_with_tail(&wh.body, Ctx::Other("a loop body".into()));
            }
            syn::Expr::Let(l) => {
                // `if let P = call` / `while let`: the answer is matched.
                self.with(Ctx::Used("an `if let` scrutinee"), |w| w.visit_expr(&l.expr));
            }
            syn::Expr::Match(m) => {
                self.with(Ctx::Used("a `match` scrutinee"), |w| w.visit_expr(&m.expr));
                for arm in &m.arms {
                    if let Some((_, g)) = &arm.guard {
                        self.with(Ctx::Used("a match guard"), |w| w.visit_expr(g));
                    }
                    self.with(inherit.clone(), |w| w.visit_expr(&arm.body));
                }
            }
            syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Not(_)) => self.with(inherit, |w| w.visit_expr(&u.expr)),
            syn::Expr::Paren(p) => self.with(inherit, |w| w.visit_expr(&p.expr)),
            syn::Expr::Group(g) => self.with(inherit, |w| w.visit_expr(&g.expr)),
            syn::Expr::Binary(b)
                if matches!(b.op, syn::BinOp::And(_) | syn::BinOp::Or(_) | syn::BinOp::BitOr(_) | syn::BinOp::BitAnd(_)) =>
            {
                self.with(inherit.clone(), |w| w.visit_expr(&b.left));
                self.with(inherit, |w| w.visit_expr(&b.right));
            }
            syn::Expr::Binary(b) if matches!(b.op, syn::BinOp::BitOrAssign(_) | syn::BinOp::BitAndAssign(_)) => {
                let ctx = match &*b.left {
                    syn::Expr::Path(p) if p.path.get_ident().is_some() => Ctx::Bound(p.path.get_ident().unwrap().to_string()),
                    syn::Expr::Field(_) => Ctx::Used("stored in a field"),
                    _ => Ctx::Other("a compound assignment".into()),
                };
                self.with(Ctx::Other("an assigned place".into()), |w| w.visit_expr(&b.left));
                self.with(ctx, |w| w.visit_expr(&b.right));
            }
            syn::Expr::Assign(a) => {
                let ctx = match &*a.left {
                    syn::Expr::Path(p) if p.path.get_ident().is_some_and(|i| !i.to_string().starts_with('_')) => {
                        Ctx::Bound(p.path.get_ident().unwrap().to_string())
                    }
                    syn::Expr::Field(_) => Ctx::Used("stored in a field"),
                    l => Ctx::Other(format!("`{} =`", l.to_token_stream())),
                };
                self.with(ctx, |w| w.visit_expr(&a.right));
            }
            syn::Expr::Return(r) => {
                if let Some(v) = &r.expr {
                    self.with(Ctx::Returned, |w| w.visit_expr(v));
                }
            }
            syn::Expr::Block(b) => self.block_with_tail(&b.block, inherit),
            syn::Expr::Unsafe(b) => self.block_with_tail(&b.block, inherit),
            syn::Expr::Loop(l) => self.block_with_tail(&l.body, Ctx::Other("a loop body".into())),
            syn::Expr::ForLoop(f) => {
                // Iterated with a body: each item is read (an empty body
                // reads none, as an `if` with an empty branch).
                let bound = !matches!(&*f.pat, syn::Pat::Wild(_)) && !matches!(&*f.pat, syn::Pat::Ident(i) if i.ident.to_string().starts_with('_'));
                let it = if !block_empty(&f.body) && bound {
                    Ctx::Used("a `for` iterator")
                } else {
                    Ctx::Other("a `for` with an empty body or an unbound item".into())
                };
                self.with(it, |w| w.visit_expr(&f.expr));
                self.block_with_tail(&f.body, Ctx::Other("a loop body".into()));
            }
            syn::Expr::Closure(c) => {
                let saved = std::mem::replace(&mut self.tail, Ctx::Other("a closure's value".into()));
                self.with(Ctx::Other("a closure's value".into()), |w| w.visit_expr(&c.body));
                self.tail = saved;
            }
            syn::Expr::Macro(m) => self.macro_args(&m.mac),
            _ => {
                // Every other place a call can sit (a receiver, an argument,
                // an operand, a field): not a use.
                let what = format!("inside `{}`", short(e));
                self.with(Ctx::Other(what), |w| visit::visit_expr(w, e));
            }
        }
    }
}

impl Walk<'_> {
    fn macro_args(&mut self, mac: &syn::Macro) {
        let name = mac.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
        // How many leading arguments the macro reads as values: an
        // `assert!`'s condition, an `assert_eq!`'s two operands.
        let read = match name.as_str() {
            "assert" | "debug_assert" => 1,
            "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne" => 2,
            _ => 0,
        };
        for (k, e) in macro_exprs(mac).iter().enumerate() {
            let c = if k < read { Ctx::Used("an `assert!`") } else { Ctx::Other(format!("an argument of `{name}!`")) };
            self.with(c, |w| w.visit_expr(e));
        }
    }
}

/// What an expression is, for messages (`.then_some(..)`, `f(..)`).
fn short(e: &syn::Expr) -> String {
    match e {
        syn::Expr::MethodCall(m) => format!(".{}(..)", m.method),
        syn::Expr::Call(c) => format!("{}(..)", c.func.to_token_stream()),
        syn::Expr::Binary(b) => format!("a `{}` operand", b.op.to_token_stream()),
        syn::Expr::Reference(_) => "a reference".into(),
        syn::Expr::Field(_) => "a field access".into(),
        syn::Expr::Try(_) => "`?`".into(),
        other => other.to_token_stream().to_string().chars().take(30).collect(),
    }
}

/// Whether `name` is read in `f` after `line` (an identifier on a later
/// line), which is how a binding's later read is told from none.
fn read_after(f: &FnDef, name: &str, after: usize) -> bool {
    struct R<'a>(&'a str, usize, bool);
    impl<'ast> Visit<'ast> for R<'_> {
        fn visit_ident(&mut self, i: &'ast proc_macro2::Ident) {
            if i == self.0 && line(i.span()) > self.1 {
                self.2 = true;
            }
        }
        fn visit_macro(&mut self, m: &'ast syn::Macro) {
            let mut ids = BTreeSet::new();
            for t in m.tokens.clone() {
                collect(t, self.0, self.1, &mut ids);
            }
            if !ids.is_empty() {
                self.2 = true;
            }
        }
    }
    fn collect(t: proc_macro2::TokenTree, name: &str, after: usize, out: &mut BTreeSet<usize>) {
        match t {
            proc_macro2::TokenTree::Ident(i) if i == name && line(i.span()) > after => {
                out.insert(line(i.span()));
            }
            proc_macro2::TokenTree::Group(g) => g.stream().into_iter().for_each(|t| collect(t, name, after, out)),
            _ => {}
        }
    }
    let mut r = R(name, after, false);
    r.visit_block(&f.block);
    r.2
}

/// `path:fn` calling a `set_shaders` that is not `Backend`'s, with the
/// reason. The index matches by name, and `Host::set_shaders` shares it.
const SHADER_ALLOW: &[(&str, &str)] = &[(
    "crates/fulgurite-shell/src/program.rs:host_unspawned",
    "`Host::set_shaders` answers nothing: it keeps the program's table for `Session::shaders` to hand the backend",
)];

/// **Every `set_shaders` answer is consumed** — M99/T99.18 (R-n-reload-5).
/// The same shapes of use as the dispatch entries; a call returned by a
/// function itself named `set_shaders` (a wrapper forwarding it) is a use.
#[test]
fn every_shader_refusal_is_consumed() {
    let ix = Index::workspace();
    let targets: BTreeSet<String> = ["set_shaders".to_string()].into();
    let found = sites(&ix, &targets);
    let mut bad = Vec::new();
    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    let mut allowed = 0;
    for (s, f) in &found {
        let key = format!("{}:{}", s.file, s.func);
        let verdict: Result<String, String> = match &s.ctx {
            Ctx::Used(how) => Ok(how.to_string()),
            Ctx::Bound(n) if read_after(f, n, s.line) => Ok("a binding read later".into()),
            Ctx::Bound(n) => Err(format!("bound to `{n}`, which is never read after")),
            Ctx::Returned if f.name == "set_shaders" => Ok("forwarded by a wrapper's own `set_shaders`".into()),
            Ctx::Returned => Err(format!("returned by `{}`, which is not a `set_shaders`", f.qualified())),
            Ctx::Other(w) if w == "a statement" && SHADER_ALLOW.iter().any(|(k, _)| *k == key) => {
                allowed += 1;
                continue;
            }
            Ctx::Other(w) => Err(w.clone()),
        };
        match verdict {
            Ok(how) => *used.entry(how).or_default() += 1,
            Err(why) => bad.push(format!(
                "{}:{}: `{}` discards what `set_shaders` answered ({why}); report the refused shaders",
                s.file, s.line, s.func
            )),
        }
    }
    println!("set_shaders answers: {} calls; consumed as {used:?}; allowed {allowed}; refused {}", found.len(), bad.len());
    for (s, _) in &found {
        println!("  {}:{} `{}` ({:?})", s.file, s.line, s.func, s.ctx);
    }
    let window = found.iter().filter(|(s, _)| s.file == "crates/fulgurite-winit/src/lib.rs").count();
    assert!(window >= 2, "setup: found {window} `set_shaders` calls in the window crate, expected the install and the swap -- the index is blind");
    assert!(bad.is_empty(), "{} refused:\n{}", bad.len(), bad.join("\n"));
}

fn sites(ix: &Index, targets: &BTreeSet<String>) -> Vec<(Site, FnDef)> {
    let mut all = Vec::new();
    for f in ix.fns() {
        let file = ix.file(&f.file).expect("indexed");
        let mut w = Walk {
            targets,
            renames: &file.renames,
            file: f.file.clone(),
            func: f.name.clone(),
            ctx: Ctx::Other("?".into()),
            tail: Ctx::Returned,
            explicit: false,
            out: Vec::new(),
        };
        w.visit_block(&f.block);
        for s in w.out {
            all.push((s, f.clone()));
        }
    }
    all
}

#[test]
fn every_dispatch_answer_is_consumed() {
    let ix = Index::workspace();
    let fns = ix.fns();
    let mut targets: BTreeSet<String> = ENTRIES.iter().map(|s| s.to_string()).collect();
    // The entries are #[must_use] themselves.
    for e in ENTRIES {
        let defs: Vec<_> = fns.iter().filter(|f| f.name == *e).collect();
        assert!(!defs.is_empty() && defs.iter().all(|f| f.must_use), "setup: `{e}` is not defined, or not #[must_use] everywhere it is");
    }
    // Transitively: a #[must_use] function that returns an answer joins.
    let mut found;
    loop {
        found = sites(&ix, &targets);
        let joining: BTreeSet<String> = found
            .iter()
            .filter(|(s, f)| matches!(s.ctx, Ctx::Returned) && f.must_use && !targets.contains(&f.name))
            .map(|(_, f)| f.name.clone())
            .collect();
        if joining.is_empty() {
            break;
        }
        targets.extend(joining);
    }
    let mut bad = Vec::new();
    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    let mut allowed = 0;
    for (s, f) in &found {
        // The definitions' own recursion (none today) and a call in a
        // `#[must_use]` function's tail are uses.
        let verdict: Result<String, String> = match &s.ctx {
            Ctx::Used(how) => Ok(how.to_string()),
            Ctx::Bound(n) if read_after(f, n, s.line) => Ok("a binding read later".into()),
            Ctx::Bound(n) => Err(format!("bound to `{n}`, which is never read after")),
            Ctx::Returned if f.must_use => Ok("returned by a #[must_use] function, which joins the set".into()),
            Ctx::Returned if RETURNS.iter().any(|(k, _)| *k == format!("{}:{}", s.file, f.name)) => {
                Ok("returned by a function RETURNS names with its reason".into())
            }
            Ctx::Returned => Err(format!("returned by `{}`, which is not #[must_use], so its callers may discard it", f.qualified())),
            Ctx::Other(w) => Err(w.clone()),
        };
        match verdict {
            Ok(how) => *used.entry(how).or_default() += 1,
            Err(why) => {
                let key = format!("{}:{}", s.file, s.func);
                if ALLOW.iter().any(|(k, _)| *k == key) && s.explicit && matches!(&s.ctx, Ctx::Other(w) if w == "`let _`") {
                    allowed += 1;
                } else {
                    bad.push(format!("{}:{}: `{}` discards what `{}` answered ({why}); mark what it consumed", s.file, s.line, s.func, s.callee));
                }
            }
        }
    }
    let joined: Vec<_> = targets.iter().filter(|t| !ENTRIES.contains(&t.as_str())).collect();
    println!("dispatch answers: {} calls of {:?} (joined by #[must_use] returns: {joined:?})", found.len(), targets);
    println!("  consumed as: {used:?}; allowed {allowed}; refused {}", bad.len());
    for (s, _) in &found {
        println!("  {}:{} `{}` -> {} ({:?})", s.file, s.line, s.func, s.callee, s.ctx);
    }

    // R-j-frame-4: nothing outside the pass reads the consumed set's
    // length as a mark.
    let mut lens = 0;
    for f in &fns {
        if f.file == "crates/fulgurite/src/pass.rs" {
            continue;
        }
        struct L(Vec<usize>);
        impl<'ast> Visit<'ast> for L {
            fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
                if m.method == "len" && m.args.is_empty() {
                    if let syn::Expr::MethodCall(r) = &*m.receiver {
                        if r.method == "nodes" && r.args.is_empty() {
                            self.0.push(line(m.method.span()));
                        }
                    }
                }
                visit::visit_expr_method_call(self, m);
            }
        }
        let mut l = L(Vec::new());
        l.visit_block(&f.block);
        for at in l.0 {
            lens += 1;
            bad.push(format!("{}:{at}: `{}` reads the consumed set's length as a mark; ask `Consumed::mark` and `taker_since`", f.file, f.name));
        }
    }
    println!("  length reads outside the pass: {lens}");
    assert!(found.len() >= 8, "setup: found {} dispatch calls, expected at least 8 -- the index is blind", found.len());
    assert!(bad.is_empty(), "{} refused:\n{}", bad.len(), bad.join("\n"));
}
