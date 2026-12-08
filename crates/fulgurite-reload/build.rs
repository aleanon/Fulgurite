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
//!
//! The source half is `stamp_source.rs`, a module of its own so a test
//! target runs it (M99/T99.19): it reads this repository's layout only,
//! and outside it says so with a `cargo:warning` and an `unhashed` field.
use std::path::PathBuf;

#[path = "stamp_source.rs"]
mod stamp_source;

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

    // The source half (`stamp_source.rs`): the three crates and the lock,
    // or `unhashed` and a warning where this layout is not the
    // repository's (M99/T99.19, R-n-reload-4).
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    let source = stamp_source::source(&here);
    for (env, v) in &source.fields {
        println!("cargo:rustc-env={env}={v}");
    }
    for w in &source.warnings {
        println!("cargo:warning={w}");
    }
    for p in &source.rerun {
        println!("cargo:rerun-if-changed={}", p.display());
    }
    let mut h = stamp_source::Fnv::new();
    h.eat(std::env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default().as_bytes());
    println!("cargo:rustc-env=FULGURITE_RUSTFLAGS={:016x}", h.0);
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");
}
