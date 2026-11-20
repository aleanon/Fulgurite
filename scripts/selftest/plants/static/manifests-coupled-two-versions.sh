# M92/T92.97 (R-g-deps-11): a coupled crate resolved at two versions (an
# adapter built against another accesskit than the core's) is named.
CHECK='./scripts/check_manifests.sh'
EXPECT='manifests: accesskit: 2 versions in Cargo.lock'
plant() {
    append Cargo.lock '
[[package]]
name = "accesskit"
version = "0.24.0"
source = "registry+https://github.com/rust-lang/crates.io-index"'
}
