//! The ABI stamp's lock hash (`stamp_source.rs`, `direct_lock_hash`) over canned
//! lockfiles (M94/T94.24, R-h-close-57).
//!
//! The hash covers the locked version of each external crate the three
//! hashed crates name as a normal dependency. Two directions: a copy of the
//! lock pruned to what one library needs hashes the same when the version
//! the crates depend on is the same, though the full lock holds a second
//! version of that name for some other crate; and a different version of a
//! real direct dependency hashes differently.

#[path = "../stamp_source.rs"]
#[allow(dead_code)]
mod build;

/// A workspace lock: `fulgurite-reload` (a path package) depends on toml
/// 1.1.5, and `system-deps` pulls toml 0.8.23 for someone else.
const FULL: &str = r#"
version = 4

[[package]]
name = "fulgurite-reload"
version = "0.1.0"
dependencies = [
 "libloading",
 "toml 1.1.5+spec-1.1.0",
]

[[package]]
name = "libloading"
version = "0.8.8"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "aaaa"

[[package]]
name = "system-deps"
version = "7.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "bbbb"
dependencies = [
 "toml 0.8.23",
]

[[package]]
name = "toml"
version = "0.8.23"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cccc"

[[package]]
name = "toml"
version = "1.1.5+spec-1.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "dddd"
"#;

/// The same lock as cargo prunes it in a workspace whose only member needs
/// `fulgurite-reload`: one toml, so its entry carries no version.
const COPY: &str = r#"
version = 4

[[package]]
name = "fulgurite-reload"
version = "0.1.0"
dependencies = [
 "libloading",
 "toml",
]

[[package]]
name = "libloading"
version = "0.8.8"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "aaaa"

[[package]]
name = "toml"
version = "1.1.5+spec-1.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "dddd"
"#;

fn hash(lock: &str) -> String {
    let roots = ["fulgurite-reload".to_string()];
    let direct = ["libloading".to_string(), "toml".to_string()];
    let h = build::direct_lock_hash(lock, &roots, &direct);
    println!("{h}");
    h
}

#[test]
fn a_pruned_copy_hashes_as_the_full_lock() {
    let (full, copy) = (hash(FULL), hash(COPY));
    assert_eq!(full, copy, "the full lock and its pruned copy disagree: {full} here, {copy} in the copy");
    assert!(full.starts_with("2:"), "two direct dependencies, one version each: {full}");
}

#[test]
fn another_version_of_a_direct_dependency_is_refused() {
    let bumped = FULL.replace("version = \"0.8.8\"", "version = \"0.8.9\"").replace("\"aaaa\"", "\"eeee\"");
    assert_ne!(hash(FULL), hash(&bumped), "libloading 0.8.8 and 0.8.9 hash the same");
    // And the version the crate depends on, where two are locked.
    let toml = FULL.replace("1.1.5+spec-1.1.0", "1.1.6+spec-1.1.0").replace("\"dddd\"", "\"ffff\"");
    assert_ne!(hash(FULL), hash(&toml), "toml 1.1.5 and 1.1.6 hash the same");
}

#[test]
fn a_version_only_another_crate_uses_is_not_hashed() {
    let other = FULL.replace("0.8.23", "0.8.24").replace("\"cccc\"", "\"gggg\"");
    assert_eq!(hash(FULL), hash(&other), "a toml only system-deps uses moved the hash");
}

#[test]
fn a_lock_whose_edges_cannot_be_read_still_hashes_the_versions() {
    // No `dependencies` lists at all: nothing is reached through an edge.
    let bare: String = FULL.replace(" \"libloading\",\n", "").replace(" \"toml 1.1.5+spec-1.1.0\",\n", "");
    let bumped = bare.replace("version = \"0.8.8\"", "version = \"0.8.9\"").replace("\"aaaa\"", "\"eeee\"");
    assert_ne!(hash(&bare), hash(&bumped), "with no edges read, libloading 0.8.8 and 0.8.9 hash the same");
}
