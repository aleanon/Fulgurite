//! **A refused library does not stay mapped** -- M94/T94.24,
//! R-h-close-48 (`docs/results-review-282f4ac4.md` §7).
//!
//! `Build::open` leaked the `Library` before it read the stamp, so a
//! library refused for its stamp or a missing entry point was never
//! closed: after an edit to a hashed framework crate every later build is
//! refused until the window restarts, and each one stayed mapped (about
//! 420 KB of RSS per refusal in the review's probe). Shown as a count:
//! the `/proc/self/maps` lines naming each refused copy, after N opens.
//!
//! The library is built here, a `cdylib` with no dependencies, once with
//! a stamp no loader agrees with and once with none at all.

#![cfg(all(feature = "window", target_os = "linux"))]

use fulgurite_reload::hot::{Build, Refused};
use std::path::{Path, PathBuf};

const N: usize = 4;

const LIB_RS: &str = r#"
#[cfg(feature = "stamp")]
#[no_mangle]
pub unsafe extern "C" fn fulgurite_abi_stamp(buf: *mut u8, cap: usize) -> usize {
    let s = b"abi=not-this-one\n";
    if !buf.is_null() && cap >= s.len() {
        unsafe { core::ptr::copy_nonoverlapping(s.as_ptr(), buf, s.len()) };
    }
    s.len()
}
#[no_mangle]
pub extern "C" fn present() {}
"#;

/// Build the stand-in library, with or without its stamp.
fn build(dir: &Path, stamp: bool) -> PathBuf {
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"refused\"\nversion = \"0.0.0\"\nedition = \"2021\"\n[workspace]\n[lib]\ncrate-type = [\"cdylib\"]\n[features]\nstamp = []\n",
    )
    .unwrap();
    std::fs::write(src.join("lib.rs"), LIB_RS).unwrap();
    let target = dir.join(if stamp { "target-stamp" } else { "target-bare" });
    let mut cmd = std::process::Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cmd.args(["build", "-q", "--manifest-path"]).arg(dir.join("Cargo.toml")).arg("--target-dir").arg(&target);
    if stamp {
        cmd.args(["--features", "stamp"]);
    }
    let out = cmd.output().expect("cargo");
    assert!(out.status.success(), "setup: the stand-in did not build: {}", String::from_utf8_lossy(&out.stderr));
    target.join("debug").join(format!("{}refused{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX))
}

/// Mappings of files under `dir`.
fn mapped_under(dir: &Path) -> usize {
    let dir = dir.to_string_lossy();
    std::fs::read_to_string("/proc/self/maps").unwrap().lines().filter(|l| l.contains(&*dir)).count()
}

/// Open `N` fresh copies of `lib`, each refused, and count what stays
/// mapped of them.
fn refuse(tag: &str, lib: &Path, refused: impl Fn(&Refused) -> bool) -> usize {
    let copies = lib.parent().unwrap().join(format!("copies-{tag}"));
    std::fs::create_dir_all(&copies).unwrap();
    for i in 0..N {
        let c = copies.join(format!("librefused-{i}.so"));
        std::fs::copy(lib, &c).unwrap();
        match Build::open(&c) {
            Err(e) => assert!(refused(&e), "setup: {tag} was refused for another reason: {e}"),
            Ok(_) => panic!("setup: {tag} was accepted"),
        }
    }
    let n = mapped_under(&copies);
    println!("{tag}: {N} refused opens, {n} mappings of the copies left (bound 0)");
    n
}

#[test]
fn a_refused_library_is_unmapped() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("refused-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let stamped = build(&dir, true);
    let bare = build(&dir, false);
    let stamp = refuse("stamp", &stamped, |e| matches!(e, Refused::Stamp(_)));
    let missing = refuse("missing", &bare, |e| matches!(e, Refused::Missing(_)));
    assert_eq!(stamp, 0, "a library refused for its stamp stayed mapped");
    assert_eq!(missing, 0, "a library refused for a missing entry point stayed mapped");
    let _ = std::fs::remove_dir_all(&dir);
}
