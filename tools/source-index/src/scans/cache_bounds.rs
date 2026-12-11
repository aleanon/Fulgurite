//! The site logic of `tools/source-index/tests/cache_bounds.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::collections::{BTreeMap, BTreeSet};

use std::path::Path;

use super::{Role, Scan, Site, Target};
use crate::{type_args, Index, StructDef};
use quote::ToTokens;

const DIRS: &[&str] = &["crates/fulgurite-wgpu/src/", "crates/fulgurite-shell/src/"];
const WRAPPERS: &[&str] = &["Mutex", "RwLock", "RefCell", "Cell", "OnceCell", "OnceLock", "Option", "Arc", "Rc", "Box"];
const COLLECTIONS: &[&str] = &["HashMap", "BTreeMap", "HashSet", "BTreeSet", "IndexMap", "IndexSet", "Vec", "VecDeque", "BinaryHeap", "LinkedList", "SmallVec"];

struct Types<'a> {
    aliases: &'a BTreeMap<String, syn::Type>,
    structs: &'a BTreeMap<String, Vec<StructDef>>,
}

impl Types<'_> {
    fn strip(t: &syn::Type) -> &syn::Type {
        match t {
            syn::Type::Reference(r) => Self::strip(&r.elem),
            syn::Type::Paren(p) => Self::strip(&p.elem),
            syn::Type::Group(g) => Self::strip(&g.elem),
            t => t,
        }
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
        let name = crate::type_last(t)?;
        if let Some(a) = self.aliases.get(&name) {
            if crate::type_last(a).as_deref() != Some(name.as_str()) {
                return self.store(a, depth + 1).map(|k| format!("{name} = {k}"));
            }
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

/// The corpus's view: the field role, with every collection and `String`.
pub fn scan() -> Scan {
    Scan {
        name: "cache_bounds",
        roles: &[Role::Field],
        dir: "crates/fulgurite-shell/src",
        targets: |_| {
            ["Vec<u8>", "VecDeque<u8>", "String", "HashMap<u64, u8>", "BTreeMap<u64, u8>", "HashSet<u64>", "BTreeSet<u64>", "BinaryHeap<u64>", "LinkedList<u8>"]
                .iter()
                .map(|t| Target::typed(t, "grow", &["field"]))
                .collect()
        },
        site: "",
        field_use: "",
        sites: Some(sites),
    }
}

/// A store found: where, what, and whether its comment block says its bound.
pub struct Store {
    pub file: String,
    pub line: usize,
    pub owner: String,
    pub field: String,
    pub ty: String,
    pub kind: String,
    pub said: bool,
}

/// Every store a struct under `dirs` keeps.
pub fn stores(root: &Path, ix: &Index, dirs: &[&str]) -> Vec<Store> {
    let aliases = ix.type_aliases();
    let mut structs: BTreeMap<String, Vec<StructDef>> = BTreeMap::new();
    for s in ix.structs() {
        structs.entry(s.name.clone()).or_default().push(s);
    }
    let ty = Types { aliases: &aliases, structs: &structs };
    let mut lines: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for s in ix.structs().into_iter().filter(|s| dirs.iter().any(|d| s.file.starts_with(d))) {
        let src = lines
            .entry(s.file.clone())
            .or_insert_with(|| std::fs::read_to_string(root.join(&s.file)).unwrap_or_default().lines().map(str::to_owned).collect());
        for ((id, fty), &ln) in s.fields.iter().zip(&s.field_lines) {
            // A borrowed store is its owner's, judged where it is declared.
            if matches!(fty, syn::Type::Reference(_)) {
                continue;
            }
            let Some(kind) = ty.store(fty, 0) else { continue };
            // The field's line is its `syn` span's (M100/T100.16,
            // R-o-gpu-6): a text search for `name:` at a line's start
            // skipped a tuple field, a field on its struct's line, one
            // after an attribute and one behind `pub(in path)`. A field
            // with no line is counted and refused, never skipped.
            if ln == 0 || ln > src.len() {
                out.push(Store { file: s.file.clone(), line: ln, owner: s.name.clone(), field: id.clone(), ty: fty.to_token_stream().to_string(), kind, said: false });
                continue;
            }
            if !seen.insert((s.file.clone(), s.name.clone(), id.clone(), ln)) {
                continue;
            }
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
            out.push(Store { file: s.file.clone(), line: ln, owner: s.name.clone(), field: id.clone(), ty: fty.to_token_stream().to_string(), kind, said: ok });
        }
    }
    out
}

pub fn sites(root: &Path, dirs: &[&str], _targets: &[Target]) -> Vec<Site> {
    let ix = Index::of_dirs(root, dirs);
    stores(root, &ix, dirs).into_iter().map(|s| Site { file: s.file, line: s.line, what: format!("{}.{}", s.owner, s.field) }).collect()
}

pub fn every_store_a_renderer_keeps_says_its_bound(root: &std::path::Path) {
    let root = root.to_path_buf();
    let ix = Index::workspace_at(&root);
    let (mut n, mut said) = (0, 0);
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = Vec::new();
    for st in stores(&root, &ix, DIRS) {
        n += 1;
        *kinds.entry(st.kind.split(['<', '.', ' ', '[']).next().unwrap_or("").to_string()).or_default() += 1;
        let ok = st.said;
        println!("store: {}:{} `{}.{}`: {} ({}){}", st.file, st.line, st.owner, st.field, st.ty, st.kind, if ok { "" } else { " -- NO BOUND" });
        if ok {
            said += 1;
        } else {
            bad.push(format!(
                "{}:{} `{}.{}` is a store kept across frames ({}) with no `bound:` line saying what bounds its bytes",
                st.file, st.line, st.owner, st.field, st.kind
            ));
        }
    }
    println!("cache-bounds: {n} stores ({said} say their bound); by kind {kinds:?}");
    assert!(n >= 20 && kinds.contains_key("Vec") && kinds.contains_key("HashMap"), "setup: {n} stores ({kinds:?}) -- the scan is blind");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
