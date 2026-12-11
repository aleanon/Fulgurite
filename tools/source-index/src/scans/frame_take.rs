//! The site logic of `tools/source-index/tests/frame_take.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::collections::{BTreeMap, BTreeSet};

use std::path::Path;

use super::{Role, Scan, Site, Target};
use crate::{line, macro_exprs, type_args, FnDef, Index, StructDef};
use quote::ToTokens;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

const CRATES: &[&str] = &["fulgurite", "fulgurite-shell", "fulgurite-wgpu", "fulgurite-winit"];
const BUFFERS: &[&str] = &["Vec", "VecDeque", "String"];

struct Types<'a> {
    aliases: &'a BTreeMap<String, syn::Type>,
    structs: &'a BTreeMap<String, Vec<StructDef>>,
}

impl Types<'_> {
    fn strip<'t>(&self, t: &'t syn::Type) -> &'t syn::Type {
        match t {
            syn::Type::Reference(r) => self.strip(&r.elem),
            syn::Type::Paren(p) => self.strip(&p.elem),
            syn::Type::Group(g) => self.strip(&g.elem),
            t => t,
        }
    }

    /// `t` with aliases followed, references stripped.
    fn resolved(&self, t: &syn::Type) -> syn::Type {
        let mut t = self.strip(t).clone();
        for _ in 0..8 {
            let Some(n) = crate::type_last(&t) else { break };
            match self.aliases.get(&n) {
                Some(next) if crate::type_last(next).as_deref() != Some(n.as_str()) => {
                    t = self.strip(next).clone()
                }
                _ => break,
            }
        }
        t
    }

    /// A `Vec`, `VecDeque`, `String`, an `Option` of one, or a workspace
    /// struct with a field that is one, transitively (a scratch struct of
    /// buffers, `ShadowScratch`, `GlassScratch`).
    fn is_buffer(&self, t: &syn::Type) -> bool {
        self.buffer_at(t, 0)
    }

    fn buffer_at(&self, t: &syn::Type, depth: usize) -> bool {
        let t = self.resolved(t);
        match crate::type_last(&t).as_deref() {
            Some(n) if BUFFERS.contains(&n) => true,
            Some("Option") => type_args(&t).first().is_some_and(|a| self.buffer_at(a, depth)),
            Some(n) if depth < 4 => self
                .structs
                .get(n)
                .is_some_and(|defs| defs.iter().any(|d| d.generics.params.is_empty() && d.fields.iter().any(|(_, ft)| self.buffer_at(ft, depth + 1)))),
            _ => false,
        }
    }

    fn is_option(&self, t: &syn::Type) -> bool {
        crate::type_last(&self.resolved(t)).as_deref() == Some("Option")
    }

    /// Field `f` of the struct `t` names, preferring one declared in `krate`.
    fn field(&self, t: &syn::Type, f: &str, krate: &str) -> Option<syn::Type> {
        let n = crate::type_last(&self.resolved(t))?;
        let defs = self.structs.get(&n)?;
        let mut ordered: Vec<&StructDef> = defs.iter().filter(|d| d.file.starts_with(krate)).collect();
        ordered.extend(defs.iter().filter(|d| !d.file.starts_with(krate)));
        ordered.into_iter().find_map(|d| d.fields.iter().find(|(n, _)| n == f).map(|(_, t)| t.clone()))
    }
}

/// An expression with `&`, `&mut`, `*` and parentheses taken off, as tokens.
fn norm(e: &syn::Expr) -> String {
    strip(e).to_token_stream().to_string()
}

fn strip(e: &syn::Expr) -> &syn::Expr {
    match e {
        syn::Expr::Reference(r) => strip(&r.expr),
        syn::Expr::Paren(p) => strip(&p.expr),
        syn::Expr::Group(g) => strip(&g.expr),
        syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => strip(&u.expr),
        e => e,
    }
}

fn ident_of(e: &syn::Expr) -> Option<String> {
    match strip(e) {
        syn::Expr::Path(p) if p.qself.is_none() && p.path.segments.len() == 1 => Some(p.path.segments[0].ident.to_string()),
        _ => None,
    }
}

#[derive(Clone, Debug)]
struct Take {
    line: usize,
    col: usize,
    place: String,
    /// The place is the function's parameter of this name, itself.
    param: Option<String>,
    how: &'static str,
    /// A put-back can excuse it (not a drain-collect or a split_off).
    restorable: bool,
}

#[derive(Clone, Debug)]
struct Pass {
    line: usize,
    place: String,
    param: Option<String>,
    callee: String,
    /// Argument index in the callee's signature (receiver counted).
    arg: usize,
}

/// One function body read: its takes, `&mut` passes, bindings and
/// put-backs.
struct Body<'a> {
    file: &'a crate::File,
    krate: String,
    ty: &'a Types<'a>,
    owner: Option<String>,
    /// Declared types of parameters and typed `let`s.
    locals: BTreeMap<String, syn::Type>,
    /// `&mut` buffer parameters, by name.
    params: BTreeSet<String>,
    takes: Vec<Take>,
    passes: Vec<Pass>,
    /// `(line, col)` of a take's call -> the binding a `let` gave it.
    bound: BTreeMap<(usize, usize), String>,
    /// `(place, binding, line, col)`: `place = binding`, or swapped or
    /// replaced back, where.
    put: BTreeSet<(String, String, usize, usize)>,
    exchanges: usize,
}

impl Body<'_> {
    fn type_of(&self, e: &syn::Expr) -> Option<syn::Type> {
        match strip(e) {
            syn::Expr::Path(p) if p.path.is_ident("self") => syn::parse_str(self.owner.as_deref()?).ok(),
            syn::Expr::Path(p) if p.path.segments.len() == 1 => self.locals.get(&p.path.segments[0].ident.to_string()).cloned(),
            syn::Expr::Field(f) => {
                // A named field or a tuple struct's position (R-o-close-1).
                let base = self.type_of(&f.base)?;
                self.ty.field(&base, &crate::member_name(&f.member), &self.krate)
            }
            _ => None,
        }
    }

    /// Whether `e` is a buffer place: a field, or a `&mut` buffer parameter.
    fn buffer_place(&self, e: &syn::Expr) -> bool {
        match strip(e) {
            syn::Expr::Field(_) => self.type_of(e).is_some_and(|t| self.ty.is_buffer(&t)),
            syn::Expr::Path(_) => ident_of(e).is_some_and(|n| self.params.contains(&n)),
            _ => false,
        }
    }

    fn take(&mut self, at: proc_macro2::Span, e: &syn::Expr, how: &'static str, restorable: bool) {
        let lc = at.start();
        let param = ident_of(e).filter(|n| self.params.contains(n));
        self.takes.push(Take { line: lc.line, col: lc.column, place: norm(e), param, how, restorable });
    }
}

fn mem_fn(path: &[String]) -> Option<&str> {
    let n = path.len();
    if n >= 2 && (path[n - 2] == "mem" || path[n - 2] == "Option") {
        let last = path[n - 1].as_str();
        if (path[n - 2] == "mem" && matches!(last, "take" | "replace" | "swap")) || (path[n - 2] == "Option" && last == "take") {
            return Some(last);
        }
    }
    None
}

impl<'ast> Visit<'ast> for Body<'_> {
    fn visit_local(&mut self, l: &'ast syn::Local) {
        let (pat, ty) = match &l.pat {
            syn::Pat::Type(pt) => (&*pt.pat, Some(&*pt.ty)),
            p => (p, None),
        };
        if let syn::Pat::Ident(pi) = pat {
            let name = pi.ident.to_string();
            if let Some(t) = ty {
                self.locals.insert(name.clone(), t.clone());
                // A typed `&mut` buffer binding is a place like a parameter.
                if matches!(t, syn::Type::Reference(r) if r.mutability.is_some()) && self.ty.is_buffer(t) {
                    self.params.insert(name.clone());
                }
            }
            if let Some(init) = &l.init {
                if let syn::Expr::Call(c) = strip(&init.expr) {
                    let s = c.func.span().start();
                    self.bound.insert((s.line, s.column), name.clone());
                }
                if let syn::Expr::MethodCall(m) = strip(&init.expr) {
                    let s = m.method.span().start();
                    self.bound.insert((s.line, s.column), name);
                }
            }
        }
        visit::visit_local(self, l);
    }

    fn visit_expr_assign(&mut self, a: &'ast syn::ExprAssign) {
        let at = a.eq_token.span.start();
        // A reassignment of a buffer place that nothing took first drops
        // the kept allocation (`self.pending = Vec::new();`): a take that
        // nothing can put back (M100/T100.13, R-o-gates-2). After a take of
        // the same place it is the put-back, judged below.
        let place = norm(&a.left);
        if self.buffer_place(&a.left) && !self.takes.iter().any(|t| t.place == place) {
            self.take(a.eq_token.span, &a.left, "reassignment", false);
        }
        // Any value assigned to the place, recorded for the count; only a
        // binding the take produced is a put-back.
        self.put.insert((norm(&a.left), String::from("<any value>"), at.line, at.column));
        if let Some(b) = ident_of(&a.right) {
            self.put.insert((norm(&a.left), b, at.line, at.column));
        }
        if let syn::Expr::Call(c) = &*a.right {
            // `place = Some(binding)`, for an `Option` field taken.
            if c.args.len() == 1 && matches!(&*c.func, syn::Expr::Path(p) if p.path.is_ident("Some")) {
                if let Some(b) = ident_of(&c.args[0]) {
                    self.put.insert((norm(&a.left), b, at.line, at.column));
                }
            }
        }
        visit::visit_expr_assign(self, a);
    }

    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*c.func {
            let path = self.file.resolve(&p.path);
            let args: Vec<&syn::Expr> = c.args.iter().collect();
            match mem_fn(&path) {
                Some("take") if !args.is_empty() && self.buffer_place(args[0]) => self.take(c.func.span(), args[0], "mem::take", true),
                Some("replace") if args.len() == 2 && self.buffer_place(args[0]) => {
                    // Putting a binding back by replace is a put-back.
                    if let Some(b) = ident_of(args[1]) {
                        let s = c.func.span().start();
                        self.put.insert((norm(args[0]), b, s.line, s.column));
                    }
                    self.take(c.func.span(), args[0], "mem::replace", true)
                }
                Some("swap") if args.len() == 2 => {
                    let (a, b) = (self.buffer_place(args[0]), self.buffer_place(args[1]));
                    if a && b {
                        self.exchanges += 1;
                    } else if a || b {
                        let (place, other) = if a { (args[0], args[1]) } else { (args[1], args[0]) };
                        let s = c.func.span().start();
                        if let Some(o) = ident_of(other) {
                            // Swapped with a local: that local is the binding,
                            // and swapping it back is the put-back.
                            self.bound.insert((s.line, s.column), o.clone());
                            self.put.insert((norm(place), o, s.line, s.column));
                        }
                        self.take(c.func.span(), place, "mem::swap", true)
                    }
                }
                _ => {}
            }
            // A `&mut` buffer handed to a function.
            for (i, a) in args.iter().enumerate() {
                if let syn::Expr::Reference(r) = a {
                    if r.mutability.is_some() && self.buffer_place(&r.expr) && mem_fn(&path).is_none() {
                        self.passes.push(Pass {
                            line: line(c.func.span()),
                            place: norm(a),
                            param: ident_of(&r.expr).filter(|n| self.params.contains(n)),
                            callee: path.last().cloned().unwrap_or_default(),
                            arg: i,
                        });
                    }
                } else if let Some(n) = ident_of(a).filter(|n| self.params.contains(n)) {
                    // A `&mut` parameter handed on as itself.
                    if mem_fn(&path).is_none() {
                        self.passes.push(Pass { line: line(c.func.span()), place: n.clone(), param: Some(n), callee: path.last().cloned().unwrap_or_default(), arg: i });
                    }
                }
            }
        }
        visit::visit_expr_call(self, c);
    }

    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        let name = m.method.to_string();
        let recv = &*m.receiver;
        if name == "take" && m.args.is_empty() && self.buffer_place(recv) && self.type_of(recv).is_some_and(|t| self.ty.is_option(&t)) {
            self.take(m.method.span(), recv, "Option::take", true);
        }
        if name == "split_off" && self.buffer_place(recv) {
            self.take(m.method.span(), recv, "split_off", false);
        }
        if name == "collect" {
            // Down the chain to a `drain` on a buffer place, called as a
            // method or by path (`Vec::drain(&mut self.x, ..)`, the
            // receiver its first argument; M100/T100.13, R-o-gates-2).
            let mut r = recv;
            loop {
                match strip(r) {
                    syn::Expr::MethodCall(inner) => {
                        if inner.method == "drain" && self.buffer_place(&inner.receiver) {
                            self.take(inner.method.span(), &inner.receiver, "drain(..).collect()", false);
                            break;
                        }
                        r = &inner.receiver;
                    }
                    syn::Expr::Call(c) => {
                        if let (syn::Expr::Path(p), Some(first)) = (&*c.func, c.args.first()) {
                            if crate::last_segment(&p.path).as_deref() == Some("drain") && self.buffer_place(first) {
                                self.take(c.func.span(), first, "drain(..).collect()", false);
                            }
                        }
                        break;
                    }
                    _ => break,
                }
            }
        }
        for (i, a) in m.args.iter().enumerate() {
            let p = match a {
                syn::Expr::Reference(r) if r.mutability.is_some() && self.buffer_place(&r.expr) => Some((norm(a), ident_of(&r.expr).filter(|n| self.params.contains(n)))),
                _ => ident_of(a).filter(|n| self.params.contains(n)).map(|n| (n.clone(), Some(n))),
            };
            if let Some((place, param)) = p {
                self.passes.push(Pass { line: line(m.method.span()), place, param, callee: name.clone(), arg: i + 1 });
            }
        }
        visit::visit_expr_method_call(self, m);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        for e in macro_exprs(mac) {
            self.visit_expr(&e);
        }
    }

    // Nested items are their own functions.
    fn visit_item(&mut self, _: &'ast syn::Item) {}
}

struct Read {
    /// Every take, excused or not.
    all: Vec<Take>,
    /// The takes nothing excuses.
    takes: Vec<Take>,
    passes: Vec<Pass>,
    exchanges: usize,
}

fn src_lines(root: &std::path::Path, file: &str, cache: &mut BTreeMap<String, Vec<String>>) -> Vec<String> {
    cache.entry(file.to_string()).or_insert_with(|| std::fs::read_to_string(root.join(file)).unwrap_or_default().lines().map(str::to_owned).collect()).clone()
}

/// Read `f`'s body: its unexcused takes and its `&mut` passes.
fn read(ix: &Index, ty: &Types, f: &FnDef, lines: &[String]) -> Read {
    let file = ix.file(&f.file).expect("the fn's file");
    let krate = f.file.split('/').take(2).collect::<Vec<_>>().join("/");
    let mut b = Body {
        file,
        krate,
        ty,
        owner: f.owner.clone(),
        locals: BTreeMap::new(),
        params: BTreeSet::new(),
        takes: Vec::new(),
        passes: Vec::new(),
        bound: BTreeMap::new(),
        put: BTreeSet::new(),
        exchanges: 0,
    };
    for a in &f.sig.inputs {
        let syn::FnArg::Typed(t) = a else { continue };
        let syn::Pat::Ident(pi) = &*t.pat else { continue };
        let n = pi.ident.to_string();
        b.locals.insert(n.clone(), (*t.ty).clone());
        if matches!(&*t.ty, syn::Type::Reference(r) if r.mutability.is_some()) && ty.is_buffer(&t.ty) {
            b.params.insert(n);
        }
    }
    b.visit_block(&f.block);
    // A reason binds to the next take only (M100/T100.14's sibling).
    let text: Vec<&str> = lines.iter().map(String::as_str).collect();
    let at: Vec<usize> = b.takes.iter().map(|t| t.line).collect();
    let reasoned = |ln: usize| super::reason_above(&text, ln, "// take:", 2, &at).is_some();
    let takes = b
        .takes
        .iter()
        .filter(|t| {
            if reasoned(t.line) {
                return false;
            }
            let binding = b.bound.get(&(t.line, t.col));
            // Put back somewhere other than the take itself (a swap with a
            // local records both at the one call).
            let back = |v: &String| b.put.iter().any(|(p, w, l, c)| *p == t.place && w == v && (*l, *c) != (t.line, t.col));
            !(t.restorable && binding.is_some_and(back))
        })
        .cloned()
        .collect();
    Read { all: b.takes, takes, passes: b.passes, exchanges: b.exchanges }
}

struct Callees<'a> {
    ix: &'a Index,
    ty: &'a Types<'a>,
    by_name: BTreeMap<String, Vec<FnDef>>,
    memo: BTreeMap<(String, usize), Option<String>>,
    lines: BTreeMap<String, Vec<String>>,
    root: std::path::PathBuf,
}

impl Callees<'_> {
    /// Whether some workspace function named `name` takes its argument
    /// `arg`: where, if so.
    fn takes(&mut self, name: &str, arg: usize, depth: usize) -> Option<String> {
        let key = (name.to_string(), arg);
        if let Some(m) = self.memo.get(&key) {
            return m.clone();
        }
        if depth > 8 {
            return None;
        }
        self.memo.insert(key.clone(), None);
        let cands = self.by_name.get(name).cloned().unwrap_or_default();
        let mut out = None;
        for f in cands {
            let Some(syn::FnArg::Typed(p)) = f.sig.inputs.iter().nth(arg) else { continue };
            let syn::Pat::Ident(pi) = &*p.pat else { continue };
            let pname = pi.ident.to_string();
            let lines = src_lines(&self.root, &f.file, &mut self.lines);
            let r = read(self.ix, self.ty, &f, &lines);
            if let Some(t) = r.takes.iter().find(|t| t.param.as_deref() == Some(pname.as_str())) {
                out = Some(format!("{}:{} `{}` ({})", f.file, t.line, f.name, t.how));
                break;
            }
            for p in r.passes.iter().filter(|p| p.param.as_deref() == Some(pname.as_str())) {
                if let Some(w) = self.takes(&p.callee, p.arg, depth + 1) {
                    out = Some(format!("{}:{} `{}`, through {w}", f.file, p.line, f.name));
                    break;
                }
            }
            if out.is_some() {
                break;
            }
        }
        self.memo.insert(key, out.clone());
        out
    }
}

/// The corpus's view: the take role, and the field role (a buffer declared
/// each way, then taken), with the three buffer types.
pub fn scan() -> Scan {
    Scan {
        name: "frame_take",
        roles: &[Role::Take, Role::Field],
        dir: "crates/fulgurite/src",
        targets: |_| ["Vec<u8>", "VecDeque<u8>", "String"].iter().map(|t| Target::typed(t, "pending", &["buffer", "field"])).collect(),
        site: "",
        field_use: "impl Probe {\n    fn probe(&mut self) {\n        let _v = core::mem::take(&mut self.__ACCESS__);\n    }\n}",
        sites: Some(sites),
    }
}

/// Every take of a declared buffer in a function under `dirs` in the
/// frame's crates, excused or not.
pub fn sites(root: &Path, dirs: &[&str], _targets: &[Target]) -> Vec<Site> {
    let ix = Index::of_dirs(root, dirs);
    let aliases = ix.type_aliases();
    let mut structs: BTreeMap<String, Vec<StructDef>> = BTreeMap::new();
    for s in ix.structs() {
        structs.entry(s.name.clone()).or_default().push(s);
    }
    let ty = Types { aliases: &aliases, structs: &structs };
    let in_scope = |p: &str| CRATES.iter().any(|c| p.starts_with(&format!("crates/{c}/src/")));
    let mut lines_cache = BTreeMap::new();
    let mut out = Vec::new();
    for f in ix.fns().iter().filter(|f| in_scope(&f.file)) {
        let lines = src_lines(root, &f.file, &mut lines_cache);
        for t in read(&ix, &ty, f, &lines).all {
            out.push(Site { file: f.file.clone(), line: t.line, what: format!("{} `{}` in `{}`", t.how, t.place, f.name) });
        }
    }
    out
}

pub fn the_frame_path_takes_no_kept_buffer(root: &std::path::Path) {
    let root = root.to_path_buf();
    let ix = Index::workspace_at(&root);
    let aliases = ix.type_aliases();
    let mut structs: BTreeMap<String, Vec<StructDef>> = BTreeMap::new();
    for s in ix.structs() {
        structs.entry(s.name.clone()).or_default().push(s);
    }
    let ty = Types { aliases: &aliases, structs: &structs };
    let fns = ix.fns();
    let mut by_name: BTreeMap<String, Vec<FnDef>> = BTreeMap::new();
    for f in &fns {
        by_name.entry(f.name.clone()).or_default().push(f.clone());
    }
    let in_scope = |p: &str| CRATES.iter().any(|c| p.starts_with(&format!("crates/{c}/src/")));
    let mut callees = Callees { ix: &ix, ty: &ty, by_name, memo: BTreeMap::new(), lines: BTreeMap::new(), root: root.clone() };
    let mut bad = Vec::new();
    let (mut takes_all, mut excused, mut passes, mut reuse, mut external, mut exchanges) = (0, 0, 0, 0, 0, 0);
    let mut lines_cache = BTreeMap::new();
    for f in fns.iter().filter(|f| in_scope(&f.file)) {
        let lines = src_lines(&root, &f.file, &mut lines_cache);
        let r = read(&ix, &ty, f, &lines);
        exchanges += r.exchanges;
        let all = &r.all;
        takes_all += all.len();
        excused += all.len() - r.takes.len();
        for t in all {
            let kept = !r.takes.iter().any(|u| u.line == t.line && u.col == t.col);
            println!("take: {}:{} `{}` {} `{}`{}", f.file, t.line, f.name, t.how, t.place, if kept { " (put back or said why)" } else { "" });
        }
        for t in &r.takes {
            bad.push(format!(
                "{}:{} `{}` takes `{}` ({}) and never puts back what it took: drain it in place (`.drain(..)`), put the taken binding back, or say why with `// take: <reason>`",
                f.file, t.line, f.name, t.place, t.how
            ));
        }
        for p in &r.passes {
            if p.param.is_some() && p.place == p.param.clone().unwrap_or_default() && !p.place.contains('.') {
                // A parameter handed on: judged at the caller.
                continue;
            }
            passes += 1;
            if !callees.by_name.contains_key(&p.callee) {
                external += 1;
                continue;
            }
            match callees.takes(&p.callee, p.arg, 0) {
                Some(w) => bad.push(format!(
                    "{}:{} `{}` hands `{}` to `{}`, which takes it: {w}",
                    f.file, p.line, f.name, p.place, p.callee
                )),
                None => reuse += 1,
            }
        }
    }
    println!(
        "frame-take: {takes_all} takes of a declared buffer ({excused} put back or said why), {exchanges} exchanges of two kept buffers; \
         {passes} `&mut` buffers handed to a function ({reuse} to workspace functions that reuse them in place, {external} to external ones, unseen)"
    );
    assert!(takes_all >= 6 && reuse >= 10, "setup: {takes_all} takes, {reuse} in-place passes -- the scan is blind");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
