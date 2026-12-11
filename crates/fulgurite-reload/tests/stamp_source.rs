//! **The ABI stamp's source half outside this layout** — M99/T99.19
//! (R-n-reload-4, Q10 (a)): `stamp_source.rs`, the module `build.rs`
//! includes, run from a test target over two temporary trees.
//!
//! A registry-shaped tree (`fulgurite-0.1.0/` siblings, no lockfile above)
//! hashed nothing before T99.19: every source field read one constant and
//! the lock `none`, with no warning. The two siblings and the lock now read
//! `unhashed`, each named in a warning; this crate is hashed from its own
//! directory, which every layout has. The control, a workspace-shaped tree, hashes each
//! crate apart, warns nothing, and moves the core's hash when an enum's
//! variants are reordered (R4-F5's case: every length kept) while the
//! shell's stays.

#[path = "../stamp_source.rs"]
#[allow(dead_code)]
mod stamp_source;

use std::path::{Path, PathBuf};

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A minimal crate: a manifest and one source file.
fn krate(dir: &Path, name: &str, body: &str) {
    write(&dir.join("Cargo.toml"), &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n\n[dependencies]\n"));
    write(&dir.join("src/lib.rs"), body);
}

fn fresh(tag: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("stamp-source-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    root
}

fn field<'a>(s: &'a stamp_source::Source, env: &str) -> &'a str {
    &s.fields.iter().find(|(k, _)| *k == env).unwrap_or_else(|| panic!("no field {env}")).1
}

#[test]
fn a_registry_layout_reads_unhashed_and_warns() {
    let root = fresh("registry");
    for name in ["fulgurite", "fulgurite-shell", "fulgurite-reload"] {
        krate(&root.join(format!("{name}-0.1.0")), name, "pub enum Cmd { Rect }\n");
    }
    let s = stamp_source::source(&root.join("fulgurite-reload-0.1.0"));
    println!("registry-shaped: {:?}", s.fields);
    for w in &s.warnings {
        println!("  warning: {w}");
    }
    let unhashed: Vec<_> = s.fields.iter().filter(|(_, v)| v == stamp_source::UNHASHED).map(|(k, _)| *k).collect();
    assert_eq!(
        unhashed,
        ["FULGURITE_SRC_CORE", "FULGURITE_SRC_SHELL", "FULGURITE_SRC_LOCK"],
        "a field this layout cannot hash does not read `unhashed`, or this crate's own was not hashed from its directory"
    );
    assert_eq!(s.warnings.len(), 3, "a warning too many or too few: {:?}", s.warnings);
    for what in ["hash fulgurite:", "hash fulgurite-shell:", "hash the lockfile:"] {
        assert!(s.warnings.iter().any(|w| w.contains(what)), "no warning names `{what}`: {:?}", s.warnings);
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_workspace_layout_hashes_each_crate_and_follows_an_edit() {
    let root = fresh("workspace");
    let crates = root.join("crates");
    krate(&crates.join("fulgurite"), "fulgurite", "pub enum Cmd { Rect, Text }\n");
    krate(&crates.join("fulgurite-shell"), "fulgurite-shell", "pub struct Host;\n");
    krate(&crates.join("fulgurite-reload"), "fulgurite-reload", "pub struct Stamp;\n");
    write(&root.join("Cargo.lock"), "version = 4\n\n[[package]]\nname = \"fulgurite\"\nversion = \"0.1.0\"\n");
    let before = stamp_source::source(&crates.join("fulgurite-reload"));
    // R4-F5's case: a reordered enum, every size and length kept.
    write(&crates.join("fulgurite/src/lib.rs"), "pub enum Cmd { Text, Rect }\n");
    let after = stamp_source::source(&crates.join("fulgurite-reload"));
    println!("workspace-shaped: {:?}\n  after an edit to fulgurite: {:?}; warnings {:?}", before.fields, after.fields, after.warnings);
    assert!(before.warnings.is_empty() && after.warnings.is_empty(), "a workspace layout warned: {:?}", before.warnings);
    for (k, v) in &before.fields {
        assert_ne!(v, stamp_source::UNHASHED, "setup: {k} is unhashed in the repository's layout");
    }
    let (core, shell, reload) =
        (field(&before, "FULGURITE_SRC_CORE"), field(&before, "FULGURITE_SRC_SHELL"), field(&before, "FULGURITE_SRC_RELOAD"));
    assert!(core != shell && shell != reload && core != reload, "two crates hashed alike: {core} {shell} {reload}");
    assert_ne!(field(&after, "FULGURITE_SRC_CORE"), core, "an edit to fulgurite left its hash");
    assert_eq!(field(&after, "FULGURITE_SRC_SHELL"), shell, "an edit to fulgurite moved the shell's hash");
    let _ = std::fs::remove_dir_all(&root);
}

/// **The stamp moves with `Composition`** — M100/T100.31 (R-o-platform-2,
/// PR-F-12): `Session::compose` crosses the hot-reload boundary, and
/// T100.31 gave `Composition::Preedit` a field, so a library built before
/// it and a window built after must refuse each other. The core's real
/// `event.rs` is hashed in a workspace-shaped tree, with `Composition` as
/// it is and as it was before (one field), and the core's hash must
/// differ; the shell's, untouched, must not.
#[test]
fn the_core_hash_follows_compositions_shape() {
    const EVENT: &str = include_str!("../../fulgurite/src/event.rs");
    const NOW: &str = "Preedit(&'a str, Option<(usize, usize)>),";
    const BEFORE: &str = "Preedit(&'a str),";
    assert_eq!(EVENT.matches(NOW).count(), 1, "setup: `Composition::Preedit` is not declared as T100.31 left it");
    let root = fresh("composition");
    let crates = root.join("crates");
    krate(&crates.join("fulgurite"), "fulgurite", "pub mod event;\n");
    write(&crates.join("fulgurite/src/event.rs"), EVENT);
    krate(&crates.join("fulgurite-shell"), "fulgurite-shell", "pub struct Host;\n");
    krate(&crates.join("fulgurite-reload"), "fulgurite-reload", "pub struct Stamp;\n");
    write(&root.join("Cargo.lock"), "version = 4\n");
    let now = stamp_source::source(&crates.join("fulgurite-reload"));
    write(&crates.join("fulgurite/src/event.rs"), &EVENT.replace(NOW, BEFORE));
    let before = stamp_source::source(&crates.join("fulgurite-reload"));
    let (a, b) = (field(&now, "FULGURITE_SRC_CORE"), field(&before, "FULGURITE_SRC_CORE"));
    println!("core hash with the cursor field {a}, without it {b}");
    assert_ne!(a, stamp_source::UNHASHED, "setup: the core is unhashed in this tree");
    assert_ne!(a, b, "the core's hash did not follow `Composition::Preedit`'s shape");
    assert_eq!(field(&now, "FULGURITE_SRC_SHELL"), field(&before, "FULGURITE_SRC_SHELL"), "the shell's hash moved");
    let _ = std::fs::remove_dir_all(&root);
}
