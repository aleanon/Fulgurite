//! **Every store a renderer keeps says what bounds its bytes, found by
//! declared type** — M98/T98.16 (`docs/plan-review-fixes-f0cbf519.md`,
//! R-m-gpu-1, R-m-gates-8).
//!
//! The GPU's placed-run cache was bounded by count while an entry was as
//! large as its run, and one changing 2,000-character run kept 186.8 MB
//! (M96/T96.11, R-j-gpu-2). `scripts/check_cache_bounds.sh` held every map
//! field to a `bound:` line by the spelling of its type, and R7 planted five
//! it could not read (a `VecDeque<Vec<u8>>`, a field typed through `type
//! Kept = HashMap<..>`, a `hashbrown::HashMap`, a `String`, a `Vec` of a
//! struct that owns a buffer), and found it read one of `RunStore`'s four
//! growing stores.
//!
//! A **store** here is a struct field in the renderers' sources
//! (`crates/fulgurite-wgpu/src`, `crates/fulgurite-shell/src`) whose
//! declared type, through `type` aliases and any wrapper (`Mutex`,
//! `RwLock`, `RefCell`, `Cell`, `Option`, `Arc`, `Rc`, `Box`), by any path,
//! is a **collection** (a map, a set, a `VecDeque`), a `String`, a `Vec`
//! whose element owns a buffer, or a struct declared outside these sources
//! that holds one, transitively. Each
//! must carry `bound:` in the comment block above it, naming what bounds
//! its bytes: a byte budget, an atlas's texels, a key set the application
//! owns, a per-frame clear, or a size fixed at construction. A plain `Vec`
//! of values is not read: it is a frame's scratch.
//!
//! **What it cannot see**: `static`s (held where they are fed:
//! `tests/font_sharing.rs`, `tests/lss_live.rs`), a field a macro writes,
//! and whether the `bound:` line is true. That is the churn gates'
//! (`crates/fulgurite-shell/tests/churn.rs`,
//! `crates/fulgurite-wgpu/tests/churn.rs`): the live heap's growth a frame,
//! fitted by least squares, over frames of text, images, paths, glass,
//! gradients and resizes.

use std::collections::{BTreeMap, BTreeSet};

use fulgurite_source_index::{type_args, workspace_root, Index, StructDef};
use quote::ToTokens;

const DIRS: &[&str] = &["crates/fulgurite-wgpu/src/", "crates/fulgurite-shell/src/"];
const WRAPPERS: &[&str] = &["Mutex", "RwLock", "RefCell", "Cell", "OnceCell", "OnceLock", "Option", "Arc", "Rc", "Box"];
const COLLECTIONS: &[&str] = &["HashMap", "BTreeMap", "HashSet", "BTreeSet", "IndexMap", "IndexSet", "Vec", "VecDeque", "BinaryHeap", "LinkedList", "SmallVec"];

struct Types<'a> {
    aliases: &'a BTreeMap<String, syn::Type>,
    structs: &'a BTreeMap<String, Vec<StructDef>>,
}

impl Types<'_> {
    fn strip<'t>(t: &'t syn::Type) -> &'t syn::Type {
        match t {
            syn::Type::Reference(r) => Self::strip(&r.elem),
            syn::Type::Paren(p) => Self::strip(&p.elem),
            syn::Type::Group(g) => Self::strip(&g.elem),
            t => t,
        }
    }

    /// Whether `t` owns a heap buffer: any collection, `String` or `Box`,
    /// through tuples, arrays, aliases and wrappers, or a workspace struct
    /// (declared anywhere) with a field that does.
    fn owns(&self, t: &syn::Type, depth: usize) -> bool {
        if depth > 6 {
            return false;
        }
        match Self::strip(t) {
            syn::Type::Tuple(tu) => return tu.elems.iter().any(|e| self.owns(e, depth + 1)),
            syn::Type::Array(a) => return self.owns(&a.elem, depth + 1),
            _ => {}
        }
        let t = Self::strip(t);
        let Some(name) = fulgurite_source_index::type_last(t) else { return false };
        if let Some(a) = self.aliases.get(&name) {
            if fulgurite_source_index::type_last(a).as_deref() != Some(name.as_str()) {
                return self.owns(a, depth + 1);
            }
        }
        if COLLECTIONS.contains(&name.as_str()) || name == "String" || name == "Box" {
            return true;
        }
        if WRAPPERS.contains(&name.as_str()) {
            return type_args(t).iter().any(|a| self.owns(a, depth + 1));
        }
        self.structs.get(&name).is_some_and(|defs| defs.iter().any(|d| d.fields.iter().any(|(_, ft)| self.owns(ft, depth + 1))))
    }

    /// What `t` is a store of, or `None`: the kind's name, through
    /// wrappers and aliases.
    fn store(&self, t: &syn::Type, depth: usize) -> Option<String> {
        if depth > 6 {
            return None;
        }
        let t = Self::strip(t);
        if let syn::Type::Array(a) = t {
            return self.store(&a.elem, depth + 1).map(|k| format!("[{k}; _]"));
        }
        if let syn::Type::Tuple(tu) = t {
            return tu.elems.iter().find_map(|e| self.store(e, depth + 1));
        }
        let name = fulgurite_source_index::type_last(t)?;
        if let Some(a) = self.aliases.get(&name) {
            if fulgurite_source_index::type_last(a).as_deref() != Some(name.as_str()) {
                return self.store(a, depth + 1).map(|k| format!("{name} = {k}"));
            }
        }
        // A `Vec` of values is a frame's scratch, cleared and reused; a
        // `Vec` whose element owns a buffer grows as a map does.
        if name == "Vec" {
            let owns = type_args(t).first().is_some_and(|e| self.owns(e, depth + 1));
            return owns.then_some(name);
        }
        if COLLECTIONS.contains(&name.as_str()) || name == "String" {
            return Some(name);
        }
        if WRAPPERS.contains(&name.as_str()) {
            return type_args(t).iter().find_map(|a| self.store(a, depth + 1)).map(|k| format!("{name}<{k}>"));
        }
        // A struct declared in the renderers' own sources is judged by its
        // own fields; one declared elsewhere (core's `DisplayList`) is a
        // store here when it holds one.
        let defs = self.structs.get(&name)?;
        if defs.iter().any(|d| DIRS.iter().any(|dir| d.file.starts_with(dir))) {
            return None;
        }
        defs.iter()
            .find_map(|d| d.fields.iter().find_map(|(f, ft)| self.store(ft, depth + 1).map(|k| format!("{name}.{f}: {k}"))))
    }
}

#[test]
fn every_store_a_renderer_keeps_says_its_bound() {
    let root = workspace_root();
    let ix = Index::workspace();
    let aliases = ix.type_aliases();
    let mut structs: BTreeMap<String, Vec<StructDef>> = BTreeMap::new();
    for s in ix.structs() {
        structs.entry(s.name.clone()).or_default().push(s);
    }
    let ty = Types { aliases: &aliases, structs: &structs };
    let mut lines: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let (mut n, mut said) = (0, 0);
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = Vec::new();
    let mut seen = BTreeSet::new();
    for s in ix.structs().into_iter().filter(|s| DIRS.iter().any(|d| s.file.starts_with(d))) {
        let src = lines
            .entry(s.file.clone())
            .or_insert_with(|| std::fs::read_to_string(root.join(&s.file)).unwrap_or_default().lines().map(str::to_owned).collect());
        for (id, fty) in &s.fields {
            // A borrowed store is its owner's, judged where it is declared.
            if matches!(fty, syn::Type::Reference(_)) {
                continue;
            }
            let Some(kind) = ty.store(fty, 0) else { continue };
            // The field's line: the first after the struct's that declares it.
            let decl = |l: &str| {
                let l = l.trim_start();
                let l = l.strip_prefix("pub(crate) ").or_else(|| l.strip_prefix("pub(super) ")).or_else(|| l.strip_prefix("pub ")).unwrap_or(l);
                l.strip_prefix(id.as_str()).is_some_and(|r| r.trim_start().starts_with(':'))
            };
            let Some(ln) = (s.line..src.len()).find(|&k| decl(&src[k - 1])) else { continue };
            if !seen.insert((s.file.clone(), ln)) {
                continue;
            }
            n += 1;
            *kinds.entry(kind.split(['<', '.', ' ', '[']).next().unwrap_or("").to_string()).or_default() += 1;
            // The comment block above the field: `//` and `///` lines and
            // attributes, up to the previous item.
            let mut k = ln.saturating_sub(1);
            let mut block = Vec::new();
            while k > 0 {
                let l = src[k - 1].trim_start();
                if l.starts_with("//") || l.starts_with("#[") {
                    block.push(l.to_string());
                    k -= 1;
                } else {
                    break;
                }
            }
            // Or the struct's own comment block, for every field of it at
            // once (a scratch struct cleared whole, a value made once): the
            // lines above its `struct` line.
            let head = format!("struct {}", s.name);
            let at = (s.line..=src.len()).find(|&k| src[k - 1].contains(&head)).unwrap_or(s.line);
            let mut k = at.saturating_sub(1);
            while k > 0 {
                let l = src[k - 1].trim_start();
                if l.starts_with("//") || l.starts_with("#[") {
                    block.push(l.to_string());
                    k -= 1;
                } else {
                    break;
                }
            }
            let ok = block.iter().any(|b| b.split_once("bound:").is_some_and(|(_, r)| !r.trim().is_empty()));
            println!("store: {}:{ln} `{}.{id}`: {} ({kind}){}", s.file, s.name, fty.to_token_stream(), if ok { "" } else { " -- NO BOUND" });
            if ok {
                said += 1;
            } else {
                bad.push(format!(
                    "{}:{ln} `{}.{id}` is a store kept across frames ({kind}) with no `bound:` line saying what bounds its bytes",
                    s.file, s.name
                ));
            }
        }
    }
    println!("cache-bounds: {n} stores ({said} say their bound); by kind {kinds:?}");
    assert!(n >= 20 && kinds.contains_key("HashMap"), "setup: {n} stores ({kinds:?}) -- the scan is blind");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
