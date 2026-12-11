//! **One parsed index of the workspace's source** — M98/T98.7
//! (`docs/plan-review-fixes-f0cbf519.md`, Q2).
//!
//! The structural scans that held families of sites (every `impl Node`,
//! every `arena_mut`, every dispatch call, every `Patch` setter) were
//! regexes over the source text, and each passed a member spelled another
//! way: a qualified trait path, a header rustfmt wrapped onto two lines, a
//! submodule, a `use` rename, a UFCS call (`docs/results-review-f0cbf519.md`
//! §3 A). Widening a regex one spelling at a time does not converge. This
//! crate parses every file with `syn` once, so a spelling is the syntax
//! tree's business: an impl is an impl however its header is wrapped or its
//! trait path qualified, and a call is a call through any alias.
//!
//! What it records ([`Index`]):
//!
//! - every `.rs` file under the directories asked for, **recursively and
//!   independent of the module tree** (a file nothing declares is read too);
//! - every `impl`, by its trait's last path segment (resolved through `use`
//!   renames) and its self type's last segment ([`Impl`]);
//! - every function with a body: free, inherent, trait impl and trait
//!   default ([`FnDef`]), with whether it is `#[must_use]`;
//! - every call site, by resolved path or by method name, **inside macro
//!   invocations too** where the tokens parse as expressions (`assert!`,
//!   `matches!`, `vec!`, `format!`'s arguments) ([`Call`]), a qualified
//!   self's type put in front (`<str>::len` -> `str::len`);
//! - every function **named by value** outside a call's function position
//!   (`map(char::to_lowercase)`), in a list of its own ([`Index::refs`],
//!   M100/T100.11), so a scan that reads calls without filtering on kind
//!   reads what it read;
//! - every struct and its fields' declared types, and every `type` alias,
//!   so a field typed through an alias resolves ([`Index::type_name`]);
//! - every identifier in each function, macro tokens included
//!   ([`FnDef::idents`]);
//! - the `cfg` that holds for a whole file ([`File::cfg`]): its own inner
//!   `#![cfg]`, and the `cfg` of an out-of-line `mod x;` that names it
//!   (`#[cfg(test)] mod tests;` makes `tests.rs` test code), M100/T100.11;
//! - **one reading of "test code"** for every scan, [`only_under_test`]:
//!   a `cfg` predicate evaluated, not searched for the word `test`
//!   (M100/T100.14).
//!
//! # The scans
//!
//! Every structural scan's site logic is in [`scans`], one module per
//! scan, and its test file (`tests/<name>.rs`) keeps its header and its
//! judgement. `tests/corpus.rs` holds every scan that reads a role (a call,
//! a take, a literal, a code region, a field declaration) to one corpus of
//! spellings, `tests/fixtures/spellings/corpus/`, instantiated with the
//! scan's own targets: each spelling classified, or named in the scan's
//! header as `// cannot-see: <role>.<spelling>` (M100/T100.11, rule 24). A
//! new spelling is added to the corpus, never to one scan.
//!
//! # What it cannot see
//!
//! `syn` reads syntax, not types or expansions. These limits are stated
//! here, in each scan's header, and asserted by `tests/index.rs`, which
//! holds fixtures the index must report as **unseen** ([`Index::unseen`]):
//!
//! - **a call inside macro tokens that do not parse as expressions**
//!   (`m!(a => f(a))`): a macro's arguments are read as an expression list,
//!   or one expression and the rest; the corpus's `call.macro_tokens`;
//! - **a function named by its bare name** (`map(fold)` of a function in
//!   the same module): [`Index::refs`] cannot tell it from a binding;
//! - **items a `macro_rules!` emits** with metavariable types
//!   (`stateless!`, `no_handlers!`, `leaf_common!` emitting `place` inside a
//!   `Node` impl): a macro's body is tokens, not items;
//! - **impls the derives emit through `quote!`**, for the same reason;
//! - **blanket impls on a type parameter** (`impl<T: X> Node for T`): the
//!   self type has no name to report, so [`Impl::self_name`] is the
//!   parameter's;
//! - **`include!` and `OUT_DIR` code**: not on disk where the index reads;
//! - **any receiver's type**: a method call is known by its name alone, so
//!   `OverlaySink::len` and `Vec::len` are one name. A scan may use a
//!   receiver's type only where it is declared and the index can read it (a
//!   parameter, a field, a generic bound);
//! - **what a call does at run time** (to a buffer's capacity, to a mark).
//!
//! `use` renames are file-wide: a rename inside one function is applied to
//! the whole file, which can only make a call resolve, never hide one.
//!
//! A dev tool: `publish = false`, outside `crates/`, depended on by nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};

pub mod scans;

/// The 1-based line a span starts on.
pub fn line(span: Span) -> usize {
    span.start().line
}

/// One parsed file.
pub struct File {
    /// Relative to [`Index::root`], with `/` separators.
    pub path: String,
    pub ast: syn::File,
    /// Every `use` in the file, alias to full path (`tint` ->
    /// `crate::caret::spans`; a plain `use a::b` maps `b` to `a::b`).
    pub renames: BTreeMap<String, Vec<String>>,
    /// The `cfg` attributes that hold for the whole file (M100/T100.11):
    /// its own inner `#![cfg(..)]`, and the outer `cfg` of every `mod x;`
    /// that names it, transitively (`#[cfg(test)] mod tests;` makes
    /// `tests.rs` test code). Empty for a file no indexed `mod` names.
    pub cfg: Vec<syn::Attribute>,
}

/// An `impl` block.
#[derive(Clone)]
pub struct Impl {
    pub file: String,
    pub line: usize,
    /// The trait's last path segment, through `use` renames; `None` for an
    /// inherent impl.
    pub trait_name: Option<String>,
    /// The self type's last path segment (`Option<W>` -> `Option`).
    pub self_name: String,
    pub item: syn::ItemImpl,
}

impl Impl {
    /// The functions this impl writes out (not the ones a macro inside it
    /// emits: see the crate's "What it cannot see").
    pub fn methods(&self) -> impl Iterator<Item = &syn::ImplItemFn> {
        self.item.items.iter().filter_map(|i| if let syn::ImplItem::Fn(f) = i { Some(f) } else { None })
    }

    pub fn method(&self, name: &str) -> Option<&syn::ImplItemFn> {
        self.methods().find(|f| f.sig.ident == name)
    }

    /// The macro invocations at item level inside the impl
    /// (`fulgurite::leaf_common!(..)`), by last path segment.
    pub fn item_macros(&self) -> Vec<String> {
        self.item
            .items
            .iter()
            .filter_map(|i| if let syn::ImplItem::Macro(m) = i { last_segment(&m.mac.path) } else { None })
            .collect()
    }
}

/// A function with a body.
#[derive(Clone)]
pub struct FnDef {
    pub file: String,
    pub line: usize,
    pub name: String,
    /// The enclosing impl's self type (`None` for a free function).
    pub owner: Option<String>,
    /// The enclosing impl's or trait's trait name.
    pub trait_name: Option<String>,
    pub must_use: bool,
    pub sig: syn::Signature,
    pub block: syn::Block,
    pub attrs: Vec<syn::Attribute>,
}

impl FnDef {
    /// `file:line` and `Owner::name`, for messages.
    pub fn at(&self) -> String {
        format!("{}:{} `{}`", self.file, self.line, self.qualified())
    }

    pub fn qualified(&self) -> String {
        match &self.owner {
            Some(o) => format!("{o}::{}", self.name),
            None => self.name.clone(),
        }
    }

    /// Every identifier in the body, macro tokens included.
    pub fn idents(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        idents_of(self.block.to_token_stream(), &mut out);
        out
    }

    /// Whether the signature's receiver is `self` by value (`self`,
    /// `mut self`), not `&self` or `&mut self`.
    pub fn takes_self_by_value(&self) -> bool {
        matches!(self.sig.inputs.first(), Some(syn::FnArg::Receiver(r)) if r.reference.is_none())
    }

    /// The return type's last path segment (`Self`, `Patch`, `bool`).
    pub fn returns(&self) -> Option<String> {
        match &self.sig.output {
            syn::ReturnType::Default => None,
            syn::ReturnType::Type(_, t) => type_last(t),
        }
    }
}

/// How a call names what it calls.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CallKind {
    /// `recv.name(..)`: by name only (no receiver type, see the crate doc).
    Method,
    /// `a::b::name(..)`, `name(..)`, `Trait::name(&mut x, ..)` (UFCS).
    Path,
    /// `a::b::name` named by value, not called ([`Index::refs`]).
    Ref,
}

/// A call site.
#[derive(Clone, Debug)]
pub struct Call {
    pub file: String,
    pub line: usize,
    /// The enclosing function, `Owner::name` or `name`.
    pub in_fn: Option<String>,
    /// The callee's last segment, through `use` renames.
    pub callee: String,
    /// The resolved path for a path call (`["crate", "caret", "spans"]`);
    /// the method name alone for a method call.
    pub path: Vec<String>,
    pub kind: CallKind,
    /// The macro the call was found inside, if any (`assert`).
    pub in_macro: Option<String>,
}

/// Something the index knows it did not read as items.
#[derive(Clone, Debug)]
pub struct Unseen {
    pub file: String,
    pub line: usize,
    pub what: String,
}

/// A struct and its fields' declared types.
#[derive(Clone)]
pub struct StructDef {
    pub file: String,
    pub line: usize,
    pub name: String,
    pub generics: syn::Generics,
    /// `(name, type)`; a tuple field's name is its position.
    pub fields: Vec<(String, syn::Type)>,
    /// Each field's line, beside [`StructDef::fields`]: its name's, or a
    /// tuple field's type's, from the `syn` span (M100/T100.16), so a
    /// field on its struct's line, after an attribute or behind
    /// `pub(in path)` has one. 0 where the span carries no line.
    pub field_lines: Vec<usize>,
}

/// The index over a set of files.
pub struct Index {
    pub root: PathBuf,
    pub files: Vec<File>,
}

/// The workspace root: two levels above this crate's manifest.
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().expect("the workspace root")
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

impl File {
    /// A path as this file's `use` renames resolve it (`tint` ->
    /// `["crate", "caret", "spans"]`); unchanged when its first segment is
    /// not a rename.
    pub fn resolve(&self, path: &syn::Path) -> Vec<String> {
        resolve(self, path)
    }
}

impl Index {
    /// Every `.rs` under every `crates/*/src`, recursively.
    pub fn workspace() -> Index {
        Index::workspace_at(&workspace_root())
    }

    /// Every `.rs` under every `crates/*/src` of the tree at `root`.
    pub fn workspace_at(root: &Path) -> Index {
        let mut dirs: Vec<String> = Vec::new();
        let mut crates: Vec<PathBuf> =
            std::fs::read_dir(root.join("crates")).expect("crates/").flatten().map(|e| e.path()).collect();
        crates.sort();
        for c in crates {
            if c.join("src").is_dir() {
                dirs.push(format!("{}/src", c.strip_prefix(root).unwrap().display()));
            }
        }
        let dirs: Vec<&str> = dirs.iter().map(String::as_str).collect();
        Index::of_dirs(root, &dirs)
    }

    /// Every `.rs` under each of `dirs` (relative to `root`), recursively.
    pub fn of_dirs(root: &Path, dirs: &[&str]) -> Index {
        let mut paths = Vec::new();
        for d in dirs {
            let at = root.join(d);
            assert!(at.is_dir(), "source-index: no directory {}", at.display());
            rs_files(&at, &mut paths);
        }
        Index::of_paths(root, paths)
    }

    /// The named files (relative to `root`).
    pub fn of_files(root: &Path, files: &[&str]) -> Index {
        Index::of_paths(root, files.iter().map(|f| root.join(f)).collect())
    }

    fn of_paths(root: &Path, paths: Vec<PathBuf>) -> Index {
        let files = paths
            .into_iter()
            .map(|p| {
                let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("source-index: {}: {e}", p.display()));
                let ast = syn::parse_file(&text)
                    .unwrap_or_else(|e| panic!("source-index: {} does not parse: {e} (line {})", p.display(), line(e.span())));
                let path = p.strip_prefix(root).unwrap_or(&p).display().to_string().replace('\\', "/");
                let mut renames = BTreeMap::new();
                let mut u = Uses(&mut renames);
                u.visit_file(&ast);
                let cfg = ast.attrs.iter().filter(|a| a.path().is_ident("cfg")).cloned().collect();
                File { path, ast, renames, cfg }
            })
            .collect();
        let mut ix = Index { root: root.to_path_buf(), files };
        ix.inherit_mod_cfg();
        ix
    }

    /// Carries each out-of-line `mod x;`'s `cfg` into the file it names
    /// (`x.rs` or `x/mod.rs` beside the declaring module, or its
    /// `#[path]`), to a fixed point, so a file reached through
    /// `#[cfg(test)] mod tests;` is known as test code.
    fn inherit_mod_cfg(&mut self) {
        fn decls(items: &[syn::Item], dir: &str, out: &mut Vec<(String, Vec<syn::Attribute>)>) {
            for it in items {
                let syn::Item::Mod(m) = it else { continue };
                let cfg: Vec<syn::Attribute> = m.attrs.iter().filter(|a| a.path().is_ident("cfg")).cloned().collect();
                let name = m.ident.to_string();
                match &m.content {
                    Some((_, inner)) => decls(inner, &format!("{dir}/{name}"), out),
                    None => {
                        let path = m.attrs.iter().find(|a| a.path().is_ident("path")).and_then(|a| match &a.meta {
                            syn::Meta::NameValue(nv) => match &nv.value {
                                syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) => Some(s.value()),
                                _ => None,
                            },
                            _ => None,
                        });
                        match path {
                            Some(p) => out.push((format!("{dir}/{p}"), cfg)),
                            None => {
                                out.push((format!("{dir}/{name}.rs"), cfg.clone()));
                                out.push((format!("{dir}/{name}/mod.rs"), cfg));
                            }
                        }
                    }
                }
            }
        }
        for _ in 0..16 {
            let mut give: Vec<(String, Vec<syn::Attribute>)> = Vec::new();
            for f in &self.files {
                let (dir, stem) = match f.path.rsplit_once('/') {
                    Some((d, n)) => (d.to_string(), n.trim_end_matches(".rs").to_string()),
                    None => (String::new(), f.path.trim_end_matches(".rs").to_string()),
                };
                let dir = if matches!(stem.as_str(), "lib" | "main" | "mod") { dir } else { format!("{dir}/{stem}") };
                let mut out = Vec::new();
                decls(&f.ast.items, &dir, &mut out);
                for (child, mut cfg) in out {
                    cfg.extend(f.cfg.iter().cloned());
                    give.push((child.trim_start_matches('/').to_string(), cfg));
                }
            }
            let mut changed = false;
            for (child, cfg) in give {
                let Some(c) = self.files.iter_mut().find(|f| f.path == child) else { continue };
                for a in cfg {
                    let t = a.to_token_stream().to_string();
                    if !c.cfg.iter().any(|b| b.to_token_stream().to_string() == t) {
                        c.cfg.push(a);
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }

    /// The file at `path`, if indexed.
    pub fn file(&self, path: &str) -> Option<&File> {
        self.files.iter().find(|f| f.path == path)
    }

    /// Every `impl` block, in every module and function body.
    pub fn impls(&self) -> Vec<Impl> {
        let mut out = Vec::new();
        for f in &self.files {
            let mut v = Impls { file: f, out: &mut out };
            v.visit_file(&f.ast);
        }
        out
    }

    /// The impls of trait `name` (last segment, through renames).
    pub fn impls_of(&self, name: &str) -> Vec<Impl> {
        self.impls().into_iter().filter(|i| i.trait_name.as_deref() == Some(name)).collect()
    }

    /// Every function with a body.
    pub fn fns(&self) -> Vec<FnDef> {
        let mut out = Vec::new();
        for f in &self.files {
            let mut v = Fns { file: f, out: &mut out, owner: None, trait_name: None };
            v.visit_file(&f.ast);
        }
        out
    }

    /// Every call site, macro arguments included.
    pub fn calls(&self) -> Vec<Call> {
        let mut out = Vec::new();
        for f in &self.files {
            let mut v = Calls { file: f, out: &mut out, in_fn: Vec::new(), owner: Vec::new(), in_macro: Vec::new() };
            v.visit_file(&f.ast);
        }
        out
    }

    /// Every function or item **named by value** outside a call's function
    /// position, macro arguments included: `map(char::to_lowercase)`,
    /// `let h = io::stderr;`, `<str>::len` (M100/T100.11). Kept apart from
    /// [`Index::calls`], so a scan that reads calls without filtering on
    /// [`CallKind`] reads what it read; a scan that reads the call role
    /// reads both. A path is reported when it has two or more segments, a
    /// qualified self, or a first segment a `use` names; a bare local name
    /// (`map(fold)` of a function in the same module) is not, since the
    /// index cannot tell it from a binding.
    pub fn refs(&self) -> Vec<Call> {
        let mut out = Vec::new();
        for f in &self.files {
            let mut v = Calls { file: f, out: &mut Vec::new(), in_fn: Vec::new(), owner: Vec::new(), in_macro: Vec::new() };
            let mut r = Refs { calls: &mut v, refs: &mut out };
            r.visit_file(&f.ast);
        }
        out
    }

    /// Every struct, with its fields' declared types.
    pub fn structs(&self) -> Vec<StructDef> {
        let mut out = Vec::new();
        for f in &self.files {
            let mut v = Structs { file: f, out: &mut out };
            v.visit_file(&f.ast);
        }
        out
    }

    /// Every `type` alias, name to its type.
    pub fn type_aliases(&self) -> BTreeMap<String, syn::Type> {
        let mut out = BTreeMap::new();
        for f in &self.files {
            let mut v = Aliases(&mut out);
            v.visit_file(&f.ast);
        }
        out
    }

    /// A type's last path segment, following `type` aliases declared in the
    /// index (`type Cache = hashbrown::HashMap<..>` -> `HashMap`).
    pub fn type_name(&self, t: &syn::Type) -> Option<String> {
        let aliases = self.type_aliases();
        let mut name = type_last(t)?;
        for _ in 0..8 {
            match aliases.get(&name).and_then(type_last) {
                Some(next) if next != name => name = next,
                _ => break,
            }
        }
        Some(name)
    }

    /// What the index knows it did not read as items: `macro_rules!` bodies
    /// that write an `impl`, `quote!` invocations that do, and `include!`.
    pub fn unseen(&self) -> Vec<Unseen> {
        let mut out = Vec::new();
        for f in &self.files {
            let mut v = Unseens { file: f, out: &mut out };
            v.visit_file(&f.ast);
        }
        out
    }
}

/// A `cfg` predicate, as [`only_under_test`] evaluates it.
#[derive(Debug)]
enum Pred {
    /// An atom: `test`, `unix`, `feature = "hot"`, by its text.
    Atom(String),
    All(Vec<Pred>),
    Any(Vec<Pred>),
    Not(Box<Pred>),
}

fn pred_of(m: &syn::Meta) -> Option<Pred> {
    match m {
        syn::Meta::Path(p) => Some(Pred::Atom(p.to_token_stream().to_string())),
        syn::Meta::NameValue(nv) => Some(Pred::Atom(nv.to_token_stream().to_string())),
        syn::Meta::List(l) => {
            let args = l.parse_args_with(Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated).ok()?;
            let mut v = Vec::new();
            for a in &args {
                v.push(pred_of(a)?);
            }
            if l.path.is_ident("all") {
                Some(Pred::All(v))
            } else if l.path.is_ident("any") {
                Some(Pred::Any(v))
            } else if l.path.is_ident("not") && v.len() == 1 {
                Some(Pred::Not(Box::new(v.pop()?)))
            } else {
                None
            }
        }
    }
}

impl Pred {
    fn atoms(&self, out: &mut BTreeSet<String>) {
        match self {
            Pred::Atom(a) => {
                out.insert(a.clone());
            }
            Pred::All(v) | Pred::Any(v) => v.iter().for_each(|p| p.atoms(out)),
            Pred::Not(p) => p.atoms(out),
        }
    }

    fn eval(&self, on: &BTreeSet<String>) -> bool {
        match self {
            Pred::Atom(a) => on.contains(a),
            Pred::All(v) => v.iter().all(|p| p.eval(on)),
            Pred::Any(v) => v.iter().any(|p| p.eval(on)),
            Pred::Not(p) => !p.eval(on),
        }
    }
}

/// **Whether code under `attrs` is compiled only under test** — the one
/// reading of "test code" every scan asks (M100/T100.14, R-o-gates-3).
///
/// `#[test]` is test code. Otherwise the item's `cfg` attributes are one
/// conjunction, and it is test code when that predicate is false with
/// `test` false **for every assignment of its other atoms**: so `test`,
/// `all(test, ..)` and `not(not(test))` are test code, and `not(test)`,
/// `any(feature = "hot", test)`, `feature = "test-hooks"` and an item with
/// no `cfg` are not. A predicate it cannot parse (an unknown operator) is
/// not test code, so the scan still reads what it holds. Past 16 other
/// atoms it answers by the same rule over the first 16 alone.
pub fn only_under_test(attrs: &[syn::Attribute]) -> bool {
    if attrs.iter().any(|a| a.path().is_ident("test")) {
        return true;
    }
    let mut parts = Vec::new();
    for a in attrs.iter().filter(|a| a.path().is_ident("cfg")) {
        let Ok(m) = a.parse_args::<syn::Meta>() else { return false };
        let Some(p) = pred_of(&m) else { return false };
        parts.push(p);
    }
    if parts.is_empty() {
        return false;
    }
    let pred = Pred::All(parts);
    let mut atoms = BTreeSet::new();
    pred.atoms(&mut atoms);
    atoms.remove("test");
    let atoms: Vec<String> = atoms.into_iter().take(16).collect();
    (0u32..1 << atoms.len()).all(|bits| {
        let on: BTreeSet<String> = atoms.iter().enumerate().filter(|(i, _)| bits & (1 << i) != 0).map(|(_, a)| a.clone()).collect();
        !pred.eval(&on)
    })
}

/// Whether the whole of file `f` is test code ([`File::cfg`], read by
/// [`only_under_test`]).
pub fn file_only_under_test(f: &File) -> bool {
    only_under_test(&f.cfg)
}

/// A field access's member as [`StructDef::fields`] names it: an
/// identifier, or a tuple field's position (`self.0` -> `"0"`).
pub fn member_name(m: &syn::Member) -> String {
    match m {
        syn::Member::Named(n) => n.to_string(),
        syn::Member::Unnamed(i) => i.index.to_string(),
    }
}

/// The last segment of a path.
pub fn last_segment(p: &syn::Path) -> Option<String> {
    p.segments.last().map(|s| s.ident.to_string())
}

/// A type's last path segment, through references and parentheses.
pub fn type_last(t: &syn::Type) -> Option<String> {
    match t {
        syn::Type::Path(p) => last_segment(&p.path),
        syn::Type::Reference(r) => type_last(&r.elem),
        syn::Type::Paren(p) => type_last(&p.elem),
        syn::Type::Group(g) => type_last(&g.elem),
        _ => None,
    }
}

/// The generic arguments of a type's last segment (`Option<Vec<u8>>` ->
/// `[Vec<u8>]`).
pub fn type_args(t: &syn::Type) -> Vec<syn::Type> {
    let syn::Type::Path(p) = t else { return Vec::new() };
    let Some(seg) = p.path.segments.last() else { return Vec::new() };
    let syn::PathArguments::AngleBracketed(a) = &seg.arguments else { return Vec::new() };
    a.args.iter().filter_map(|g| if let syn::GenericArgument::Type(t) = g { Some(t.clone()) } else { None }).collect()
}

/// Every identifier in a token stream, recursively.
pub fn idents_of(ts: TokenStream, out: &mut BTreeSet<String>) {
    for t in ts {
        match t {
            TokenTree::Ident(i) => {
                out.insert(i.to_string());
            }
            TokenTree::Group(g) => idents_of(g.stream(), out),
            _ => {}
        }
    }
}

/// A macro's arguments, parsed as expressions where they are: a comma list
/// (`assert!`, `vec!`, `format!`), or `matches!`'s expression and pattern
/// (the pattern is returned as nothing: patterns hold no calls). Empty when
/// the tokens are not expressions (`macro_rules!`, `quote!`).
pub fn macro_exprs(mac: &syn::Macro) -> Vec<syn::Expr> {
    use syn::parse::Parser;
    let comma = Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated;
    if let Ok(list) = comma.parse2(mac.tokens.clone()) {
        return list.into_iter().collect();
    }
    // `matches!(expr, pat)`, `assert!(matches!(..), "..")`'s inner form,
    // and `write!(f, "..", args)`'s: an expression, then anything.
    let first = |input: syn::parse::ParseStream| -> syn::Result<syn::Expr> {
        let e: syn::Expr = input.parse()?;
        let _: TokenStream = input.parse()?;
        Ok(e)
    };
    first.parse2(mac.tokens.clone()).map(|e| vec![e]).unwrap_or_default()
}

fn resolve(file: &File, path: &syn::Path) -> Vec<String> {
    let segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    if let Some(first) = segs.first() {
        if let Some(full) = file.renames.get(first) {
            let mut out = full.clone();
            out.extend(segs[1..].iter().cloned());
            return out;
        }
    }
    segs
}

struct Uses<'a>(&'a mut BTreeMap<String, Vec<String>>);

impl Uses<'_> {
    fn tree(&mut self, prefix: &[String], t: &syn::UseTree) {
        match t {
            syn::UseTree::Path(p) => {
                let mut pre = prefix.to_vec();
                pre.push(p.ident.to_string());
                self.tree(&pre, &p.tree);
            }
            syn::UseTree::Name(n) => {
                let name = n.ident.to_string();
                if name == "self" {
                    if let Some(last) = prefix.last() {
                        self.0.insert(last.clone(), prefix.to_vec());
                    }
                } else {
                    let mut full = prefix.to_vec();
                    full.push(name.clone());
                    self.0.insert(name, full);
                }
            }
            syn::UseTree::Rename(r) => {
                let mut full = prefix.to_vec();
                if r.ident != "self" {
                    full.push(r.ident.to_string());
                }
                self.0.insert(r.rename.to_string(), full);
            }
            syn::UseTree::Glob(_) => {}
            syn::UseTree::Group(g) => {
                for t in &g.items {
                    self.tree(prefix, t);
                }
            }
        }
    }
}

impl<'ast> Visit<'ast> for Uses<'_> {
    fn visit_item_use(&mut self, u: &'ast syn::ItemUse) {
        self.tree(&[], &u.tree);
    }
}

struct Impls<'a> {
    file: &'a File,
    out: &'a mut Vec<Impl>,
}

impl<'ast> Visit<'ast> for Impls<'_> {
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        let trait_name = i.trait_.as_ref().and_then(|(_, p, _)| resolve(self.file, p).last().cloned());
        let self_name = type_last(&i.self_ty).unwrap_or_else(|| i.self_ty.to_token_stream().to_string());
        self.out.push(Impl {
            file: self.file.path.clone(),
            line: line(i.impl_token.span),
            trait_name,
            self_name,
            item: i.clone(),
        });
        visit::visit_item_impl(self, i);
    }
}

struct Fns<'a> {
    file: &'a File,
    out: &'a mut Vec<FnDef>,
    owner: Option<String>,
    trait_name: Option<String>,
}

fn is_must_use(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| a.path().is_ident("must_use"))
}

impl<'ast> Visit<'ast> for Fns<'_> {
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        let saved = (self.owner.take(), self.trait_name.take());
        self.owner = type_last(&i.self_ty);
        self.trait_name = i.trait_.as_ref().and_then(|(_, p, _)| resolve(self.file, p).last().cloned());
        visit::visit_item_impl(self, i);
        (self.owner, self.trait_name) = saved;
    }

    fn visit_item_trait(&mut self, t: &'ast syn::ItemTrait) {
        let saved = (self.owner.take(), self.trait_name.take());
        self.trait_name = Some(t.ident.to_string());
        visit::visit_item_trait(self, t);
        (self.owner, self.trait_name) = saved;
    }

    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.out.push(FnDef {
            file: self.file.path.clone(),
            line: line(f.sig.ident.span()),
            name: f.sig.ident.to_string(),
            owner: None,
            trait_name: None,
            must_use: is_must_use(&f.attrs),
            sig: f.sig.clone(),
            block: (*f.block).clone(),
            attrs: f.attrs.clone(),
        });
        // A function inside a function is its own function.
        let saved = (self.owner.take(), self.trait_name.take());
        visit::visit_item_fn(self, f);
        (self.owner, self.trait_name) = saved;
    }

    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.out.push(FnDef {
            file: self.file.path.clone(),
            line: line(f.sig.ident.span()),
            name: f.sig.ident.to_string(),
            owner: self.owner.clone(),
            trait_name: self.trait_name.clone(),
            must_use: is_must_use(&f.attrs),
            sig: f.sig.clone(),
            block: f.block.clone(),
            attrs: f.attrs.clone(),
        });
        visit::visit_impl_item_fn(self, f);
    }

    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        if let Some(b) = &f.default {
            self.out.push(FnDef {
                file: self.file.path.clone(),
                line: line(f.sig.ident.span()),
                name: f.sig.ident.to_string(),
                owner: None,
                trait_name: self.trait_name.clone(),
                must_use: is_must_use(&f.attrs),
                sig: f.sig.clone(),
                block: b.clone(),
                attrs: f.attrs.clone(),
            });
        }
        visit::visit_trait_item_fn(self, f);
    }
}

struct Calls<'a> {
    file: &'a File,
    out: &'a mut Vec<Call>,
    in_fn: Vec<String>,
    owner: Vec<Option<String>>,
    in_macro: Vec<String>,
}

impl Calls<'_> {
    fn here(&self) -> Option<String> {
        self.in_fn.last().cloned()
    }
}

impl<'ast> Visit<'ast> for Calls<'_> {
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        self.owner.push(type_last(&i.self_ty));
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
        let name = match self.owner.last().cloned().flatten() {
            Some(o) => format!("{o}::{}", f.sig.ident),
            None => f.sig.ident.to_string(),
        };
        self.in_fn.push(name);
        visit::visit_impl_item_fn(self, f);
        self.in_fn.pop();
    }

    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        self.in_fn.push(f.sig.ident.to_string());
        visit::visit_trait_item_fn(self, f);
        self.in_fn.pop();
    }

    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*c.func {
            let path = qualified_path(self.file, p.qself.as_ref(), &p.path);
            if let Some(callee) = path.last().cloned() {
                self.out.push(Call {
                    file: self.file.path.clone(),
                    line: line(p.path.segments.last().unwrap().ident.span()),
                    in_fn: self.here(),
                    callee,
                    path,
                    kind: CallKind::Path,
                    in_macro: self.in_macro.last().cloned(),
                });
            }
        }
        visit::visit_expr_call(self, c);
    }

    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        self.out.push(Call {
            file: self.file.path.clone(),
            line: line(m.method.span()),
            in_fn: self.here(),
            callee: m.method.to_string(),
            path: vec![m.method.to_string()],
            kind: CallKind::Method,
            in_macro: self.in_macro.last().cloned(),
        });
        visit::visit_expr_method_call(self, m);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let name = last_segment(&mac.path).unwrap_or_default();
        self.in_macro.push(name);
        for e in macro_exprs(mac) {
            <Self as Visit<'_>>::visit_expr(self, &e);
        }
        self.in_macro.pop();
    }
}

/// [`Index::refs`]'s walk: [`Calls`]'s scopes, recording path expressions
/// outside a call's function position.
struct Refs<'a, 'b> {
    calls: &'a mut Calls<'b>,
    refs: &'a mut Vec<Call>,
}

impl<'ast> Visit<'ast> for Refs<'_, '_> {
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        self.calls.owner.push(type_last(&i.self_ty));
        visit::visit_item_impl(self, i);
        self.calls.owner.pop();
    }

    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.calls.in_fn.push(f.sig.ident.to_string());
        self.calls.owner.push(None);
        visit::visit_item_fn(self, f);
        self.calls.owner.pop();
        self.calls.in_fn.pop();
    }

    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        let name = match self.calls.owner.last().cloned().flatten() {
            Some(o) => format!("{o}::{}", f.sig.ident),
            None => f.sig.ident.to_string(),
        };
        self.calls.in_fn.push(name);
        visit::visit_impl_item_fn(self, f);
        self.calls.in_fn.pop();
    }

    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        self.calls.in_fn.push(f.sig.ident.to_string());
        visit::visit_trait_item_fn(self, f);
        self.calls.in_fn.pop();
    }

    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        // The function position is a call, not a reference.
        if !matches!(&*c.func, syn::Expr::Path(_)) {
            self.visit_expr(&c.func);
        }
        for a in &c.args {
            self.visit_expr(a);
        }
    }

    fn visit_expr_path(&mut self, p: &'ast syn::ExprPath) {
        let file = self.calls.file;
        let path = qualified_path(file, p.qself.as_ref(), &p.path);
        let named = p.qself.is_some() || p.path.segments.len() > 1 || p.path.segments.first().is_some_and(|s| file.renames.contains_key(&s.ident.to_string()));
        if let (true, Some(callee)) = (named, path.last().cloned()) {
            self.refs.push(Call {
                file: file.path.clone(),
                line: line(p.path.segments.last().map_or_else(Span::call_site, |s| s.ident.span())),
                in_fn: self.calls.here(),
                callee,
                path,
                kind: CallKind::Ref,
                in_macro: self.calls.in_macro.last().cloned(),
            });
        }
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let name = last_segment(&mac.path).unwrap_or_default();
        self.calls.in_macro.push(name);
        for e in macro_exprs(mac) {
            <Self as Visit<'_>>::visit_expr(self, &e);
        }
        self.calls.in_macro.pop();
    }
}

/// A path as `use` renames resolve it, with a qualified self's type put in
/// front (`<str>::len` -> `["str", "len"]`; `<T as Tr>::f` keeps `Tr::f`,
/// which `syn` already spells).
fn qualified_path(file: &File, qself: Option<&syn::QSelf>, path: &syn::Path) -> Vec<String> {
    let mut out = resolve(file, path);
    if let Some(q) = qself {
        if q.position == 0 {
            if let syn::Type::Path(tp) = &*q.ty {
                let mut front = resolve(file, &tp.path);
                front.extend(out);
                out = front;
            } else if let Some(n) = type_last(&q.ty) {
                out.insert(0, n);
            } else if let syn::Type::Slice(_) | syn::Type::Array(_) = &*q.ty {
                out.insert(0, "[]".into());
            }
        }
    }
    out
}

struct Structs<'a> {
    file: &'a File,
    out: &'a mut Vec<StructDef>,
}

impl<'ast> Visit<'ast> for Structs<'_> {
    fn visit_item_struct(&mut self, s: &'ast syn::ItemStruct) {
        let fields = s
            .fields
            .iter()
            .enumerate()
            .map(|(k, f)| (f.ident.as_ref().map_or_else(|| k.to_string(), |i| i.to_string()), f.ty.clone()))
            .collect();
        let field_lines = s.fields.iter().map(|f| f.ident.as_ref().map_or_else(|| line(syn::spanned::Spanned::span(&f.ty)), |i| line(i.span()))).collect();
        self.out.push(StructDef {
            file: self.file.path.clone(),
            line: line(s.ident.span()),
            name: s.ident.to_string(),
            generics: s.generics.clone(),
            fields,
            field_lines,
        });
        visit::visit_item_struct(self, s);
    }
}

struct Aliases<'a>(&'a mut BTreeMap<String, syn::Type>);

impl<'ast> Visit<'ast> for Aliases<'_> {
    fn visit_item_type(&mut self, t: &'ast syn::ItemType) {
        self.0.insert(t.ident.to_string(), (*t.ty).clone());
    }
}

struct Unseens<'a> {
    file: &'a File,
    out: &'a mut Vec<Unseen>,
}

/// Whether a token stream writes `impl ... for` at any depth.
fn writes_impl(ts: &TokenStream) -> bool {
    let toks: Vec<TokenTree> = ts.clone().into_iter().collect();
    let mut saw_impl = false;
    for t in &toks {
        match t {
            TokenTree::Ident(i) if i == "impl" => saw_impl = true,
            TokenTree::Ident(i) if i == "for" && saw_impl => return true,
            TokenTree::Group(g) if writes_impl(&g.stream()) => return true,
            _ => {}
        }
    }
    false
}

impl<'ast> Visit<'ast> for Unseens<'_> {
    fn visit_item_macro(&mut self, m: &'ast syn::ItemMacro) {
        let name = last_segment(&m.mac.path).unwrap_or_default();
        if name == "macro_rules" && writes_impl(&m.mac.tokens) {
            let what = m.ident.as_ref().map_or_else(String::new, |i| i.to_string());
            self.out.push(Unseen {
                file: self.file.path.clone(),
                line: line(m.mac.path.segments[0].ident.span()),
                what: format!("macro_rules! {what} writes an impl the index cannot read"),
            });
        }
        visit::visit_item_macro(self, m);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let name = last_segment(&mac.path).unwrap_or_default();
        let at = line(mac.path.segments[0].ident.span());
        if (name == "quote" || name == "quote_spanned") && writes_impl(&mac.tokens) {
            self.out.push(Unseen {
                file: self.file.path.clone(),
                line: at,
                what: "quote! writes an impl the index cannot read".into(),
            });
        }
        if name == "include" {
            self.out.push(Unseen { file: self.file.path.clone(), line: at, what: "include! of code not read".into() });
        }
        visit::visit_macro(self, mac);
    }
}
