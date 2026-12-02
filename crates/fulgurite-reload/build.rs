//! What built this image, for the ABI stamp (M37/T37.0, M49/T49.1):
//! the compiler, the target, and **the source of every crate whose types
//! cross the boundary**.
//!
//! Two images promise each other nothing about layout unless they were
//! built by one compiler from one source. The stamp's sizes cannot see a
//! reordered enum — `Cmd::Rect` moved after `Cmd::Text` keeps every size
//! and changes every tag (R4-F5, `docs/plan-reload-hardening.md` §2.1) —
//! so the source is hashed instead: `src/` and the manifest of
//! `fulgurite`, `fulgurite-shell` and this crate, the workspace's
//! `Cargo.lock`, and the encoded rustflags. `fulgurite-widgets` is
//! deliberately **not** hashed: no widget type crosses, so editing a
//! widget while a hot window runs keeps working (`just abi-stamp` checks
//! that). The hash is computed only when one of these changes, which is
//! when the crates recompile anyway.
use std::path::{Path, PathBuf};

/// FNV-1a, 64-bit: not adversarial, only "did anything change".
struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    fn eat(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ *b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
}

/// Every file under `dir/rel`, as paths relative to `dir` — relative, so
/// a copy of the workspace elsewhere hashes the same.
fn files(dir: &Path, rel: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir.join(rel)) else { return };
    for e in rd.flatten() {
        let r = rel.join(e.file_name());
        match e.file_type() {
            Ok(t) if t.is_dir() => files(dir, &r, out),
            Ok(_) => out.push(r),
            Err(_) => {}
        }
    }
}

/// A crate's `src/` and `Cargo.toml`, hashed by relative path and content.
fn crate_hash(dir: &Path) -> String {
    let mut list = Vec::new();
    files(dir, Path::new("src"), &mut list);
    list.push(PathBuf::from("Cargo.toml"));
    list.sort();
    let mut h = Fnv::new();
    for f in &list {
        h.eat(f.to_string_lossy().as_bytes());
        h.eat(&[0]);
        if let Ok(bytes) = std::fs::read(dir.join(f)) {
            h.eat(&(bytes.len() as u64).to_le_bytes());
            h.eat(&bytes);
        }
    }
    println!("cargo:rerun-if-changed={}", dir.join("src").display());
    println!("cargo:rerun-if-changed={}", dir.join("Cargo.toml").display());
    format!("{:016x}", h.0)
}

/// One `[[package]]` of a lockfile.
struct Package {
    name: String,
    version: String,
    /// Its checksum, when it has one.
    text: String,
    /// Its `source`, when it is from a registry or git rather than a path
    /// in some workspace.
    source: Option<String>,
    /// Its `dependencies` entries as the lockfile writes them: `name`,
    /// `name version` when two versions are locked, and `name version
    /// (source)` when two sources are.
    deps: Vec<String>,
}

fn packages(text: &str) -> Vec<Package> {
    let mut out = Vec::new();
    for block in text.split("[[package]]").skip(1) {
        let mut p = Package { name: String::new(), version: String::new(), text: String::new(), source: None, deps: Vec::new() };
        let mut in_deps = false;
        for t in block.lines().map(str::trim) {
            if in_deps {
                if t.starts_with(']') {
                    in_deps = false;
                } else if let Some(d) = quoted(t) {
                    p.deps.push(d);
                }
            } else if let Some(v) = t.strip_prefix("name = ") {
                p.name = v.trim_matches('"').to_string();
            } else if let Some(v) = t.strip_prefix("version = ") {
                p.version = v.trim_matches('"').to_string();
            } else if let Some(v) = t.strip_prefix("checksum = ") {
                p.text = v.trim_matches('"').to_string();
            } else if let Some(v) = t.strip_prefix("source = ") {
                p.source = Some(v.trim_matches('"').to_string());
            } else if let Some(rest) = t.strip_prefix("dependencies = [") {
                // One entry per line is what cargo writes; an inline list
                // is read too.
                for d in rest.trim_end_matches(']').split(',').filter_map(quoted) {
                    p.deps.push(d);
                }
                in_deps = !rest.trim_end().ends_with(']');
            }
        }
        out.push(p);
    }
    out
}

/// The locked packages one `dependencies` entry names: the one package
/// of that name, or of that name, version and source where the entry
/// carries them.
fn resolve<'a>(all: &'a [Package], entry: &str) -> impl Iterator<Item = &'a Package> + 'a {
    let (head, source) = match entry.split_once(" (") {
        Some((h, s)) => (h, Some(s.trim_end_matches(')').to_string())),
        None => (entry, None),
    };
    let mut words = head.split(' ');
    let name = words.next().unwrap_or("").to_string();
    let version = words.next().map(str::to_string);
    all.iter().filter(move |p| {
        p.name == name
            && version.as_ref().is_none_or(|v| *v == p.version)
            && source.as_ref().is_none_or(|s| p.source.as_ref() == Some(s))
    })
}

/// A manifest's `[package] name`.
fn package_name(manifest: &str) -> Option<String> {
    let mut in_package = false;
    for t in manifest.lines().map(str::trim) {
        if t.starts_with('[') {
            in_package = t == "[package]";
        } else if in_package && t.starts_with("name") && t[4..].trim_start().starts_with('=') {
            return quoted(t);
        }
    }
    None
}

/// The normal dependencies a manifest names (`[dependencies]` and its
/// `[target.….dependencies]` forms, never dev- or build-): external ones
/// by package name, and path ones by directory, which are followed.
fn manifest_deps(dir: &Path, external: &mut Vec<String>, seen: &mut Vec<PathBuf>) {
    let Ok(dir) = dir.canonicalize() else { return };
    if seen.contains(&dir) {
        return;
    }
    seen.push(dir.clone());
    let Ok(text) = std::fs::read_to_string(dir.join("Cargo.toml")) else { return };
    let mut normal = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            normal = t == "[dependencies]" || (t.starts_with("[target.") && t.ends_with(".dependencies]"));
            continue;
        }
        if !normal || t.starts_with('#') {
            continue;
        }
        let Some((key, rest)) = t.split_once('=') else { continue };
        let name = match rest.find("package =").map(|i| &rest[i..]).and_then(quoted) {
            Some(renamed) => renamed,
            None => key.trim().to_string(),
        };
        match rest.find("path =").map(|i| &rest[i..]).and_then(quoted) {
            Some(path) => manifest_deps(&dir.join(path), external, seen),
            None => external.push(name),
        }
    }
}

fn quoted(line: &str) -> Option<String> {
    let a = line.find('"')?;
    let b = line[a + 1..].find('"')?;
    Some(line[a + 1..a + 1 + b].to_string())
}

/// Hash the locked versions of the external packages the crates'
/// manifests name, in sorted order, prefixed with how many.
///
/// **Direct dependencies only, and by version, not by what the lockfile
/// says they depend on.** Both wider forms were built first and refused
/// an unchanged copy of the workspace (`just abi-stamp`): a lockfile
/// lists a workspace member's dev-dependencies beside its normal ones,
/// and it resolves a registry crate's optional dependencies only where
/// some member turns them on — so the same source, in a workspace with
/// other members, locks a different transitive graph. A transitive bump
/// is therefore not seen. **One crossing type holds a third-party type**:
/// `A11yTree` holds accesskit's `TreeUpdate` under `a11y`, and accesskit
/// is the core's direct dependency, so its own version is hashed here; a
/// bump of a crate accesskit depends on is not (M91/T91.40, R-reload-2,
/// corrected the claim that none did; `docs/step4-hot-reload.md`, the
/// stamp). The reload crate's `every_type_the_session_seam_names_is_classified`
/// keeps that list from the seam's own source.
///
/// **The versions the crates depend on, found through the lockfile's
/// own edges** (M94/T94.24, R-h-close-57). `roots` are the path
/// packages `manifest_deps` followed, by package name; each of their
/// `dependencies` entries is resolved to the one locked package it names,
/// and kept when it is external and `direct` names it. Matching `direct`
/// against every locked package's *name* hashed each version of a name
/// the lock holds twice, the one some other crate pulls in included, so
/// a pruned copy of the lock that holds one of them hashed differently
/// from a library built from the same source (`toml`, locked at 1.1.5
/// and 0.8.23, refused `just abi-stamp`'s copy, 19 entries against 18).
/// A path package's entries list its dev-dependencies too, in every
/// lockfile alike, so a name `direct` holds that is also a
/// dev-dependency at a second version hashes both, here and in a copy.
/// A direct name no edge reaches, though the lock holds it, is hashed at
/// every version it is locked at: too much refuses a library, too little
/// would load one.
pub(crate) fn direct_lock_hash(text: &str, roots: &[String], direct: &[String]) -> String {
    let all = packages(text);
    let mut lines: Vec<String> = Vec::new();
    for root in all.iter().filter(|p| p.source.is_none() && roots.contains(&p.name)) {
        for entry in &root.deps {
            for p in resolve(&all, entry) {
                if p.source.is_some() && direct.contains(&p.name) {
                    lines.push(format!("{} {} {}", p.name, p.version, p.text));
                }
            }
        }
    }
    // A name the edges reached no package for, though the lock holds it:
    // every version of it, so a lockfile this cannot read is refused
    // rather than hashed as nothing.
    for name in direct {
        if !lines.iter().any(|l| l.split(' ').next() == Some(name.as_str())) {
            for p in all.iter().filter(|p| p.source.is_some() && p.name == *name) {
                lines.push(format!("{} {} {}", p.name, p.version, p.text));
            }
        }
    }
    lines.sort_unstable();
    lines.dedup();
    let mut h = Fnv::new();
    for l in &lines {
        h.eat(l.as_bytes());
        h.eat(b"\n");
    }
    format!("{}:{:016x}", lines.len(), h.0)
}

fn main() {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let version = std::process::Command::new(rustc)
        .arg("-V")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "unknown".into());
    println!("cargo:rustc-env=FULGURITE_RUSTC={version}");
    println!("cargo:rustc-env=FULGURITE_TARGET={}", std::env::var("TARGET").unwrap_or_default());
    println!("cargo:rerun-if-env-changed=RUSTC");

    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    let crates = here.parent().expect("the crate lives in crates/").to_path_buf();
    for (env, name) in [
        ("FULGURITE_SRC_CORE", "fulgurite"),
        ("FULGURITE_SRC_SHELL", "fulgurite-shell"),
        ("FULGURITE_SRC_RELOAD", "fulgurite-reload"),
    ] {
        println!("cargo:rustc-env={env}={}", crate_hash(&crates.join(name)));
    }
    // The lockfile pins the dependencies a crossing type could hold; only
    // the direct ones are hashed (see `direct_lock_hash`). Absent when the
    // crate is built outside a workspace.
    let lock = crates.parent().map(|w| w.join("Cargo.lock"));
    let lock_hash = match lock.as_deref().map(std::fs::read_to_string) {
        Some(Ok(text)) => {
            if let Some(l) = &lock {
                println!("cargo:rerun-if-changed={}", l.display());
            }
            let (mut ext, mut seen) = (Vec::new(), Vec::new());
            for name in ["fulgurite", "fulgurite-shell", "fulgurite-reload"] {
                manifest_deps(&crates.join(name), &mut ext, &mut seen);
            }
            let mut roots = Vec::new();
            for dir in &seen {
                println!("cargo:rerun-if-changed={}", dir.join("Cargo.toml").display());
                if let Some(name) = std::fs::read_to_string(dir.join("Cargo.toml")).ok().as_deref().and_then(package_name) {
                    roots.push(name);
                }
            }
            direct_lock_hash(&text, &roots, &ext)
        }
        _ => "none".into(),
    };
    println!("cargo:rustc-env=FULGURITE_SRC_LOCK={lock_hash}");
    let mut h = Fnv::new();
    h.eat(std::env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default().as_bytes());
    println!("cargo:rustc-env=FULGURITE_RUSTFLAGS={:016x}", h.0);
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");
}
