//! **A crate's manifest is read as TOML writes it** -- M94/T94.24, R-h-close-45
//! (`docs/results-review-282f4ac4.md` §7).
//!
//! `Crate::at` took the first `name =` line after `[package]` and
//! stripped only `"`, so a literal string (`'app'`) or a trailing
//! comment gave cargo a package name it refused, and every build
//! failed; and `Crate::output` named the library after the package, so
//! a crate whose `[lib]` is renamed built and was answered `Built` for a
//! file cargo never wrote.

#![cfg(feature = "window")]

use fulgurite_reload::hot::{Crate, Outcome};
use std::path::{Path, PathBuf};

fn package(tag: &str, manifest: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("manifest-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("src")).unwrap();
    std::fs::write(d.join("Cargo.toml"), manifest).unwrap();
    std::fs::write(d.join("src/lib.rs"), "#[no_mangle]\npub extern \"C\" fn f() {}\n").unwrap();
    d
}

fn file_name(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}

const LIB: (&str, &str) = (std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);

#[test]
fn a_literal_string_and_a_trailing_comment_name_the_package() {
    let mut wrong = Vec::new();
    for (tag, manifest, want) in [
        ("single-quoted", "[package]\nname = 'appq'\nversion = \"0.0.0\"\nedition = \"2021\"\n[workspace]\n", "appq"),
        ("trailing-comment", "[package]\nname = \"appc\" # the app\nversion = \"0.0.0\"\nedition = \"2021\"\n[workspace]\n", "appc"),
        // Accept: the ordinary spelling, and a table that is not `[package]`
        // first, whose own `name` must not be taken.
        ("plain", "[lib]\nname = \"plain_core\"\n[package]\nname = \"plain\"\nversion = \"0.0.0\"\n", "plain"),
        // A spaced header with a comment, a `[[bin]]` before it whose
        // `name` is not the package's, and a `[package.metadata]` after.
        (
            "headers",
            "[[bin]]\nname = \"tool\"\n[ package ] # the crate\nname = \"apph\"\n[package.metadata]\nname = \"x\"\n",
            "apph",
        ),
        ("escaped", "[package]\nname = \"app\\\"e\" # a quote, escaped\n", "app\"e"),
    ] {
        let d = package(tag, manifest);
        let c = Crate::at(&d, "", "dev", d.join("target")).unwrap();
        println!("{tag}: name {:?} (want {want:?})", c.name);
        wrong.extend((c.name != want).then(|| format!("{tag}: {:?}", c.name)));
    }
    assert!(wrong.is_empty(), "package names read wrong: {wrong:?}");
}

#[test]
fn a_manifest_that_is_not_toml_is_refused_by_name() {
    let d = package("broken", "[package\nname = \"x\"\n");
    let e = Crate::at(&d, "", "dev", d.join("target")).unwrap_err();
    println!("broken: {e}");
    assert!(e.contains("Cargo.toml"), "the refusal names the manifest: {e}");
}

#[test]
fn a_renamed_lib_is_the_file_cargo_writes() {
    let d = package(
        "lib-renamed",
        "[package]\nname = \"appr\"\nversion = \"0.0.0\"\nedition = \"2021\"\n[workspace]\n[lib]\nname = \"appr_core\"\n",
    );
    let c = Crate::at(&d, "", "dev", d.join("target")).unwrap();
    let want = format!("{}appr_core{}", LIB.0, LIB.1);
    println!("lib-renamed: output {} (want {want})", file_name(&c.output()));
    assert_eq!(file_name(&c.output()), want, "the output was named after the package, not the [lib]");
    match c.build() {
        Outcome::Built(p) => {
            println!("lib-renamed: Built({}) exists={}", p.display(), p.exists());
            assert!(p.exists(), "Built names a file cargo did not write: {}", p.display());
        }
        Outcome::Failed { log, .. } => panic!("setup: the crate did not build: {log}"),
    }
}

/// **A library builds in the crate's profile** (M102/T102.16,
/// `docs/plan-reload-hardening.md` T49.12): a custom `[profile.hot]` is
/// passed to cargo as `--profile hot` and its library looked for under
/// `hot/`, where cargo writes it. A `release: bool` could name only `dev`
/// or `release`, so a window built in `hot` would have rebuilt its library
/// in `release`.
#[test]
fn a_custom_profile_builds_where_cargo_writes_it() {
    let d = package(
        "profile-hot",
        "[package]\nname = \"apph2\"\nversion = \"0.0.0\"\nedition = \"2021\"\n[workspace]\n\
         [profile.hot]\ninherits = \"release\"\ncodegen-units = 256\nincremental = true\n",
    );
    let c = Crate::at(&d, "", "hot", d.join("target")).unwrap();
    println!("profile-hot: output {}", c.output().display());
    assert_eq!(c.output().parent().unwrap().file_name().unwrap(), "hot", "the output is not under the profile's directory");
    match c.build() {
        Outcome::Built(p) => {
            println!("profile-hot: Built({}) exists={}", p.display(), p.exists());
            assert!(p.exists(), "Built names a file cargo did not write: {}", p.display());
        }
        Outcome::Failed { log, .. } => panic!("the crate did not build in `hot`: {log}"),
    }
}

/// **`Built` names a file that exists** (R-h-close-45's sibling): a
/// successful cargo run whose library is not where the crate says is a
/// failure the error bar can explain, not a `Built` the swap then fails
/// to open with only "No such file or directory".
#[test]
fn a_build_whose_library_is_missing_is_a_failure() {
    let d = package("missing", "[package]\nname = \"appm\"\nversion = \"0.0.0\"\nedition = \"2021\"\n[workspace]\n");
    let mut c = Crate::at(&d, "", "dev", d.join("target")).unwrap();
    c.lib = "not_the_lib".into();
    match c.build() {
        Outcome::Failed { log, output } => {
            println!("missing: Failed: {log}");
            assert!(log.contains(&file_name(&output)), "the failure names the file it looked for: {log}");
        }
        Outcome::Built(p) => panic!("a build whose library is missing was answered Built({})", p.display()),
    }
}
