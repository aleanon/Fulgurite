//! **The ABI stamp's source half**, computed for `build.rs` (M37/T37.0,
//! M49/T49.1) and kept in a module of its own so a test target can run it
//! (M99/T99.19, R-n-reload-4): `tests/stamp_source.rs` and
//! `tests/lock_hash.rs` include it by `#[path]`, as `build.rs` does.
//!
//! [`source`] hashes `src/` and the manifest of this crate and of
//! `fulgurite` and `fulgurite-shell`, the two found as **siblings by those
//! names** under this crate's parent directory, and the direct
//! dependencies' locked versions from the parent's parent's `Cargo.lock`.
//! **That is this repository's layout, and only it.** From a registry the
//! directories carry their version (`fulgurite-0.1.0/`) and the lockfile
//! is the consumer's, so before T99.19 each source field hashed nothing
//! but the string `Cargo.toml` -- one constant, d33862ee25aae9a5, for all
//! three, whatever they held -- and the lock read `none`, in silence. This
//! crate is now hashed from its own directory, which every layout has; a
//! sibling or lock not found reads [`UNHASHED`] and adds a warning, which
//! `build.rs` prints as `cargo:warning`: the stamp still compares the
//! compiler, the target, the sizes and the version (a version bump is
//! refused), but **an edit to a crate it could not hash does not refuse a
//! library built before it**. Publishing is out of scope (M92's D10), so
//! the limit is named rather than lifted (Q10 (a)).

use std::path::{Path, PathBuf};

/// FNV-1a, 64-bit: not adversarial, only "did anything change".
pub struct Fnv(pub u64);

impl Fnv {
    pub fn new() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    pub fn eat(&mut self, bytes: &[u8]) {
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

/// The value a source field reads when its crate or lockfile could not be
/// found (M99/T99.19, R-n-reload-4): distinct from every hash, so the
/// stamp's report shows it, and the build warns.
pub const UNHASHED: &str = "unhashed";

/// A crate's `src/` and `Cargo.toml`, hashed by relative path and content;
/// `None` when `src/` is not a directory, which is a layout this cannot
/// read (a registry's `name-version/` siblings), not an empty crate.
fn crate_hash(dir: &Path, rerun: &mut Vec<PathBuf>) -> Option<String> {
    if !dir.join("src").is_dir() {
        return None;
    }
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
    rerun.push(dir.join("src"));
    rerun.push(dir.join("Cargo.toml"));
    Some(format!("{:016x}", h.0))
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
pub fn direct_lock_hash(text: &str, roots: &[String], direct: &[String]) -> String {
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

/// The stamp's source fields, the warnings to print, and the paths whose
/// change re-runs the build script.
pub struct Source {
    /// `(env var, value)`: `FULGURITE_SRC_CORE`, `FULGURITE_SRC_SHELL`,
    /// `FULGURITE_SRC_RELOAD`, `FULGURITE_SRC_LOCK`.
    pub fields: Vec<(&'static str, String)>,
    pub warnings: Vec<String>,
    pub rerun: Vec<PathBuf>,
}

/// The source half for the reload crate at `here` (its manifest directory).
pub fn source(here: &Path) -> Source {
    let mut out = Source { fields: Vec::new(), warnings: Vec::new(), rerun: Vec::new() };
    let crates = here.parent().unwrap_or(here).to_path_buf();
    // This crate is `here` in any layout; the other two are found as
    // siblings by name.
    for (env, name, dir) in [
        ("FULGURITE_SRC_CORE", "fulgurite", crates.join("fulgurite")),
        ("FULGURITE_SRC_SHELL", "fulgurite-shell", crates.join("fulgurite-shell")),
        ("FULGURITE_SRC_RELOAD", "fulgurite-reload", here.to_path_buf()),
    ] {
        let v = crate_hash(&dir, &mut out.rerun).unwrap_or_else(|| {
            out.warnings.push(format!(
                "the ABI stamp cannot hash {name}: {} is not a directory (not this repository's layout), so an \
                 edit to {name} will not refuse a library built before it; the version field still refuses a version bump",
                dir.join("src").display()
            ));
            UNHASHED.to_string()
        });
        out.fields.push((env, v));
    }
    // The lockfile pins the dependencies a crossing type could hold; only
    // the direct ones are hashed (see `direct_lock_hash`).
    let lock = crates.parent().map(|w| w.join("Cargo.lock"));
    let lock_hash = match lock.as_deref().map(std::fs::read_to_string) {
        Some(Ok(text)) => {
            if let Some(l) = &lock {
                out.rerun.push(l.clone());
            }
            let (mut ext, mut seen) = (Vec::new(), Vec::new());
            for dir in [crates.join("fulgurite"), crates.join("fulgurite-shell"), here.to_path_buf()] {
                manifest_deps(&dir, &mut ext, &mut seen);
            }
            let mut roots = Vec::new();
            for dir in &seen {
                out.rerun.push(dir.join("Cargo.toml"));
                if let Some(name) = std::fs::read_to_string(dir.join("Cargo.toml")).ok().as_deref().and_then(package_name) {
                    roots.push(name);
                }
            }
            direct_lock_hash(&text, &roots, &ext)
        }
        _ => {
            out.warnings.push(format!(
                "the ABI stamp cannot hash the lockfile: {} was not found (not this repository's layout), so a \
                 bump of a crossing type's dependency (accesskit) will not refuse a library",
                lock.as_deref().map_or_else(|| String::from("(no parent directory)"), |l| l.display().to_string())
            ));
            UNHASHED.to_string()
        }
    };
    out.fields.push(("FULGURITE_SRC_LOCK", lock_hash));
    out
}
