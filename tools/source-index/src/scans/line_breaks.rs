//! The site logic of `tools/source-index/tests/line_breaks.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::collections::BTreeSet;

use std::path::Path;

use super::{Role, Scan, Target};
use crate::{line, Index};
use proc_macro2::{TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::Visit;

const DIR: &str = "crates/fulgurite-widgets/src";
const PREDICATE_FILE: &str = "crates/fulgurite/src/text.rs";

/// The predicate's characters, from the char literals in its body.
fn predicate_set(ix: &Index) -> BTreeSet<char> {
    let f = ix.file(PREDICATE_FILE).expect("text.rs");
    let def = f
        .ast
        .items
        .iter()
        .find_map(|i| if let syn::Item::Fn(f) = i { (f.sig.ident == "ends_line").then_some(f) } else { None })
        .expect("setup: no `fn ends_line` in core's text.rs");
    let mut set = BTreeSet::new();
    fn chars(ts: TokenStream, set: &mut BTreeSet<char>) {
        for t in ts {
            match t {
                TokenTree::Literal(l) => {
                    if let Ok(syn::Lit::Char(c)) = syn::parse_str::<syn::Lit>(&l.to_string()) {
                        set.insert(c.value());
                    }
                }
                TokenTree::Group(g) => chars(g.stream(), set),
                _ => {}
            }
        }
    }
    chars(quote::ToTokens::to_token_stream(&def.block), &mut set);
    set
}

struct Site {
    line: usize,
    what: String,
    /// The enclosing function's first line, or 0 outside one.
    fn_line: usize,
    fn_name: String,
}

struct Sites<'a> {
    set: &'a BTreeSet<char>,
    fns: Vec<(usize, String)>,
    out: Vec<Site>,
}

/// **Whether literal `l` holds a character of `set`**, and how to show it:
/// a char or string literal by its characters, and a byte or byte-string
/// literal by its ASCII bytes (`b'\n'`, `b"a\rb"`; a byte at or past 0x80
/// is not a character, M100/T100.15, R-o-gates-4: byte literals were read
/// by no arm until then). One function for every walk this scan makes.
fn lit_holds(set: &BTreeSet<char>, l: &syn::Lit) -> Option<String> {
    let ascii = |b: u8| b.is_ascii() && set.contains(&(b as char));
    match l {
        syn::Lit::Char(c) if set.contains(&c.value()) => Some(format!("{:?}", c.value())),
        syn::Lit::Str(s) if s.value().chars().any(|c| set.contains(&c)) => Some(format!("{:?}", s.value())),
        syn::Lit::Byte(b) if ascii(b.value()) => Some(format!("b{:?}", b.value() as char)),
        syn::Lit::ByteStr(b) if b.value().into_iter().any(ascii) => Some(format!("b{:?}", String::from_utf8_lossy(&b.value()))),
        _ => None,
    }
}

impl Sites<'_> {
    fn holds(&self, l: &syn::Lit) -> Option<String> {
        lit_holds(self.set, l)
    }

    fn push(&mut self, at: proc_macro2::Span, what: String) {
        let (fn_line, fn_name) = self.fns.last().cloned().unwrap_or((0, String::new()));
        self.out.push(Site { line: line(at), what, fn_line, fn_name });
    }

    fn tokens(&mut self, ts: TokenStream) {
        for t in ts {
            match t {
                TokenTree::Literal(l) => {
                    if let Ok(lit) = syn::parse_str::<syn::Lit>(&l.to_string()) {
                        if let Some(w) = self.holds(&lit) {
                            self.push(l.span(), format!("{w} in a macro"));
                        }
                    }
                }
                TokenTree::Group(g) => self.tokens(g.stream()),
                _ => {}
            }
        }
    }
}

/// Test code, by the index's one reading (M100/T100.14, R-o-gates-3): a
/// substring match for `test` read `cfg(not(test))`, `cfg(any(.., test))`
/// and `feature = "test-hooks"` as test code, and `#[test]` as not, until
/// then.
fn is_test(attrs: &[syn::Attribute]) -> bool {
    crate::only_under_test(attrs)
}

impl<'ast> Visit<'ast> for Sites<'_> {
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if !is_test(&m.attrs) {
            syn::visit::visit_item_mod(self, m);
        }
    }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        if is_test(&f.attrs) {
            return;
        }
        self.fns.push((line(f.span()), f.sig.ident.to_string()));
        syn::visit::visit_item_fn(self, f);
        self.fns.pop();
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        if is_test(&f.attrs) {
            return;
        }
        self.fns.push((line(f.span()), f.sig.ident.to_string()));
        syn::visit::visit_impl_item_fn(self, f);
        self.fns.pop();
    }
    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        self.fns.push((line(f.span()), f.sig.ident.to_string()));
        syn::visit::visit_trait_item_fn(self, f);
        self.fns.pop();
    }
    fn visit_expr_closure(&mut self, c: &'ast syn::ExprClosure) {
        // A closure is its enclosing function's: its reason is there.
        syn::visit::visit_expr_closure(self, c);
    }
    fn visit_attribute(&mut self, _: &'ast syn::Attribute) {
        // A doc comment is an attribute; prose is not a site.
    }
    fn visit_lit(&mut self, l: &'ast syn::Lit) {
        if let Some(w) = self.holds(l) {
            self.push(l.span(), w);
        }
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        self.tokens(m.tokens.clone());
    }
    fn visit_expr_method_call(&mut self, c: &'ast syn::ExprMethodCall) {
        if c.method == "lines" && c.args.is_empty() {
            self.push(c.method.span(), "`.lines()`".into());
        }
        syn::visit::visit_expr_method_call(self, c);
    }
}

/// **Outside the widgets crate** (M100/T100.8): what reads text. The
/// methods whose literal argument tests, splits or searches the receiver's
/// text (`str`'s and `char`'s; a method of another type by the same name is
/// read the same way, which over-counts and never misses).
const SEARCHES: &[&str] = &[
    "split", "rsplit", "splitn", "rsplitn", "split_terminator", "rsplit_terminator", "split_inclusive",
    "split_once", "rsplit_once", "find", "rfind", "contains", "starts_with", "ends_with", "strip_prefix",
    "strip_suffix", "trim_matches", "trim_start_matches", "trim_end_matches", "matches", "rmatches",
    "match_indices", "rmatch_indices", "replace", "replacen", "eq", "ne",
];

/// The macros whose literals are output (a message, a line written), set
/// aside rather than judged.
const OUTPUT_MACROS: &[&str] = &[
    "format", "format_args", "write", "writeln", "print", "println", "eprint", "eprintln", "panic",
    "assert", "assert_eq", "assert_ne", "debug_assert", "debug_assert_eq", "debug_assert_ne",
    "unreachable", "todo", "unimplemented", "concat", "say", "log", "warn", "error", "info", "debug",
    "trace",
];

/// A literal-holding visitor over an expression or pattern: every literal
/// in it that holds a break, by span.
struct Lits<'a> {
    set: &'a BTreeSet<char>,
    out: Vec<(proc_macro2::Span, String)>,
}

impl<'ast> Visit<'ast> for Lits<'_> {
    fn visit_lit(&mut self, l: &'ast syn::Lit) {
        let w = lit_holds(self.set, l);
        if let Some(w) = w {
            self.out.push((l.span(), w));
        }
    }
    fn visit_expr_closure(&mut self, _: &'ast syn::ExprClosure) {
        // A closure's body is read where it compares (`|c| c == '\n'`).
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        collect_token_lits(self.set, m.tokens.clone(), &mut self.out);
    }
}

fn lits_of<'a, T: ?Sized>(set: &'a BTreeSet<char>, node: &T, walk: impl FnOnce(&mut Lits<'a>, &T)) -> Vec<(proc_macro2::Span, String)> {
    let mut l = Lits { set, out: Vec::new() };
    walk(&mut l, node);
    l.out
}

/// The sites outside the widgets crate: a literal holding a break that is
/// compared (`==`, `!=`), matched (a pattern, `matches!`), or handed to a
/// [`SEARCHES`] method or function, and every `.lines()`. Every other
/// literal holding one is **set aside** as output (counted, printed per
/// crate): a line written, a message, a framing byte.
struct Searches<'a> {
    set: &'a BTreeSet<char>,
    fns: Vec<(usize, String)>,
    out: Vec<Site>,
    /// The spans of the literals already counted as sites, so a literal is
    /// one site however many contexts hold it.
    seen: BTreeSet<(usize, usize)>,
    /// Every literal holding a break, by span (sites and set-aside alike).
    all: BTreeSet<(usize, usize)>,
    /// This file is the predicate's, whose `ends_line` is not read.
    predicate: bool,
}

impl Searches<'_> {
    fn site(&mut self, at: proc_macro2::Span, what: String) {
        let k = (at.start().line, at.start().column);
        if self.seen.insert(k) {
            let (fn_line, fn_name) = self.fns.last().cloned().unwrap_or((0, String::new()));
            self.out.push(Site { line: line(at), what, fn_line, fn_name });
        }
    }
    fn sites_in(&mut self, found: Vec<(proc_macro2::Span, String)>, how: &str) {
        for (sp, w) in found {
            self.site(sp, format!("{w} {how}"));
        }
    }
}

fn last_ident(p: &syn::Path) -> String {
    p.segments.last().map(|s| s.ident.to_string()).unwrap_or_default()
}

impl<'ast> Visit<'ast> for Searches<'_> {
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if !is_test(&m.attrs) {
            syn::visit::visit_item_mod(self, m);
        }
    }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        // The predicate's own body is the set, which the scan reads from it.
        if is_test(&f.attrs) || (self.predicate && f.sig.ident == "ends_line") {
            return;
        }
        self.fns.push((line(f.span()), f.sig.ident.to_string()));
        syn::visit::visit_item_fn(self, f);
        self.fns.pop();
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        if is_test(&f.attrs) {
            return;
        }
        self.fns.push((line(f.span()), f.sig.ident.to_string()));
        syn::visit::visit_impl_item_fn(self, f);
        self.fns.pop();
    }
    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        self.fns.push((line(f.span()), f.sig.ident.to_string()));
        syn::visit::visit_trait_item_fn(self, f);
        self.fns.pop();
    }
    fn visit_attribute(&mut self, _: &'ast syn::Attribute) {}
    fn visit_lit(&mut self, l: &'ast syn::Lit) {
        let set = self.set;
        for (sp, _) in lits_of(set, l, |v, n| v.visit_lit(n)) {
            self.all.insert((sp.start().line, sp.start().column));
        }
    }
    fn visit_expr_binary(&mut self, b: &'ast syn::ExprBinary) {
        if matches!(b.op, syn::BinOp::Eq(_) | syn::BinOp::Ne(_)) {
            let set = self.set;
            // Either side, however wrapped (`== Some(&'\n')`), closures
            // aside: a closure compares in its own body.
            for side in [&*b.left, &*b.right] {
                let f = lits_of(set, side, |v, n| v.visit_expr(n));
                self.sites_in(f, "compared");
            }
        }
        syn::visit::visit_expr_binary(self, b);
    }
    fn visit_pat(&mut self, p: &'ast syn::Pat) {
        let set = self.set;
        let f = lits_of(set, p, |v, n| v.visit_pat(n));
        self.sites_in(f, "matched");
        syn::visit::visit_pat(self, p);
    }
    fn visit_expr_method_call(&mut self, c: &'ast syn::ExprMethodCall) {
        let m = c.method.to_string();
        if m == "lines" && c.args.is_empty() {
            self.site(c.method.span(), "`.lines()`".into());
        }
        if SEARCHES.contains(&m.as_str()) {
            let set = self.set;
            for a in &c.args {
                let f = lits_of(set, a, |v, n| v.visit_expr(n));
                self.sites_in(f, &format!("handed to `.{m}`"));
            }
        }
        syn::visit::visit_expr_method_call(self, c);
    }
    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*c.func {
            let m = last_ident(&p.path);
            // `str::lines(s)`: a path of two or more segments. A bare
            // `lines(r)` is a function of the crate's own (`str::lines`
            // cannot be imported as one).
            let path_lines = m == "lines" && p.path.segments.len() >= 2;
            if SEARCHES.contains(&m.as_str()) || path_lines {
                let set = self.set;
                for a in &c.args {
                    let f = lits_of(set, a, |v, n| v.visit_expr(n));
                    self.sites_in(f, &format!("handed to `{m}`"));
                }
                if path_lines {
                    self.site(p.path.span(), "`lines` (a path)".into());
                }
            }
        }
        syn::visit::visit_expr_call(self, c);
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        let name = last_ident(&m.path);
        // A macro's tokens are not expressions the visitor can read, so its
        // literals are judged by the macro: output macros' are set aside,
        // every other macro's (`matches!`, an application's own) are sites.
        let mut lits = Vec::new();
        collect_token_lits(self.set, m.tokens.clone(), &mut lits);
        for (sp, w) in lits {
            self.all.insert((sp.start().line, sp.start().column));
            if !OUTPUT_MACROS.contains(&name.as_str()) {
                self.site(sp, format!("{w} in `{name}!`"));
            }
        }
    }
}

fn collect_token_lits(set: &BTreeSet<char>, ts: TokenStream, out: &mut Vec<(proc_macro2::Span, String)>) {
    for t in ts {
        match t {
            TokenTree::Literal(l) => {
                if let Ok(lit) = syn::parse_str::<syn::Lit>(&l.to_string()) {
                    let w = lit_holds(set, &lit);
                    if let Some(w) = w {
                        out.push((l.span(), w));
                    }
                }
            }
            TokenTree::Group(g) => collect_token_lits(set, g.stream(), out),
            _ => {}
        }
    }
}

/// The corpus's view: the literal role, with the predicate's characters
/// (read from the workspace), and the region role (a `'\n'` compared).
pub fn scan() -> Scan {
    Scan {
        name: "line_breaks",
        roles: &[Role::Literal, Role::Region],
        dir: DIR,
        targets: |root| predicate_set(&Index::of_files(root, &[PREDICATE_FILE])).into_iter().map(Target::character).collect(),
        site: "s.contains('\\n')",
        field_use: "",
        sites: Some(sites),
    }
}

/// Every file's sites, for the characters in `set`.
fn found<'a>(ix: &'a Index, set: &BTreeSet<char>) -> Vec<(&'a crate::File, Vec<Site>)> {
    let mut all = Vec::new();
    for f in ix.files.iter().filter(|f| !crate::file_only_under_test(f)) {
        let mut v = Sites { set, fns: Vec::new(), out: Vec::new() };
        v.visit_file(&f.ast);
        if !v.out.is_empty() {
            all.push((f, v.out));
        }
    }
    all
}

/// Every file's sites outside the widgets crate ([`Searches`]), and per
/// crate the sites and the literals set aside.
/// Per crate: (sites, literals set aside).
type PerCrate = std::collections::BTreeMap<String, (usize, usize)>;

fn searched<'a>(ix: &'a Index, set: &BTreeSet<char>) -> (Vec<(&'a crate::File, Vec<Site>)>, PerCrate) {
    let mut all = Vec::new();
    let mut per = std::collections::BTreeMap::new();
    for f in ix.files.iter().filter(|f| !crate::file_only_under_test(f)) {
        let predicate = f.path == PREDICATE_FILE;
        let mut v = Searches { set, fns: Vec::new(), out: Vec::new(), seen: BTreeSet::new(), all: BTreeSet::new(), predicate };
        v.visit_file(&f.ast);
        let krate = f.path.split('/').take(2).collect::<Vec<_>>().join("/");
        let e = per.entry(krate).or_insert((0, 0));
        e.0 += v.out.len();
        for (l, c) in v.all.difference(&v.seen) {
            println!("aside: {}:{l}:{c} (a literal that writes a break, not one that reads text)", f.path);
            e.1 += 1;
        }
        if !v.out.is_empty() {
            all.push((f, v.out));
        }
    }
    (all, per)
}

pub fn sites(root: &Path, dirs: &[&str], targets: &[Target]) -> Vec<super::Site> {
    let set: BTreeSet<char> = targets
        .iter()
        .filter_map(|t| t.subs.iter().find(|(k, _)| *k == "__RAW__").and_then(|(_, v)| v.chars().next()))
        .collect();
    let ix = Index::of_dirs(root, dirs);
    found(&ix, &set)
        .into_iter()
        .flat_map(|(f, out)| out.into_iter().map(|s| super::Site { file: f.path.clone(), line: s.line, what: format!("{} in `{}`", s.what, s.fn_name) }))
        .collect()
}

pub fn every_line_break_literal_in_the_widgets_asks_the_predicate_or_says_why(root: &std::path::Path) {
    let root = root.to_path_buf();
    let pred = Index::of_files(&root, &[PREDICATE_FILE]);
    let set = predicate_set(&pred);
    assert!(set.len() >= 7 && set.contains(&'\n') && set.contains(&'\u{2028}'), "setup: the predicate's set read as {set:?}");

    let ix = Index::of_dirs(&root, &[DIR]);
    let (mut n, mut fns, mut bad) = (0, BTreeSet::new(), Vec::new());
    let mut judged: Vec<(&crate::File, Vec<Site>)> = found(&ix, &set);

    // Outside the widgets crate (M100/T100.8): every other `crates/*/src`,
    // where a site is a literal that reads text (`Searches`), not one that
    // writes it.
    let mut others: Vec<String> = std::fs::read_dir(root.join("crates"))
        .expect("crates/")
        .flatten()
        .map(|e| e.path())
        .filter(|c| c.join("src").is_dir())
        .map(|c| format!("{}/src", c.strip_prefix(&root).unwrap().display()))
        .filter(|d| d != DIR)
        .collect();
    others.sort();
    let others: Vec<&str> = others.iter().map(String::as_str).collect();
    let wide = Index::of_dirs(&root, &others);
    let (outside, per_crate) = searched(&wide, &set);
    println!("line-breaks: directories read: {DIR} (every literal), and {others:?} (literals that read text)");
    for (krate, (sites, aside)) in &per_crate {
        println!("line-breaks: {krate}: {sites} site(s), {aside} literal(s) set aside as output");
    }
    judged.extend(outside);
    for (f, out) in judged {
        let src: Vec<String> = std::fs::read_to_string(root.join(&f.path)).unwrap().lines().map(str::to_owned).collect();
        for s in out {
            n += 1;
            // Outside a function (a site in a macro's tokens), the three
            // lines above it.
            let lo = if s.fn_line == 0 { s.line.saturating_sub(3).max(1) } else { s.fn_line };
            let said = (lo..=s.line).any(|k| {
                src.get(k - 1)
                    .and_then(|l| l.trim_start().strip_prefix("// line-break:"))
                    .is_some_and(|r| !r.trim().is_empty())
            });
            println!("site: {}:{} {} in `{}`{}", f.path, s.line, s.what, s.fn_name, if said { "" } else { " -- NO REASON" });
            if said {
                fns.insert(format!("{}:{}", f.path, s.fn_name));
            } else {
                bad.push(format!(
                    "{}:{} {} in `{}` reads or writes a line break by itself: ask `fulgurite::text::ends_line`, or say why it need not in a `// line-break:` comment above it in the function",
                    f.path, s.line, s.what, s.fn_name
                ));
            }
        }
    }
    println!("line-breaks: {n} sites in all (predicate {set:?}), {} functions say why", fns.len());
    assert!(n >= 10, "setup: {n} sites -- the scan is blind");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
