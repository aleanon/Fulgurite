# M92/T92.97 (R-g-api-13): a dependency on a workspace crate by path alone
# (which `cargo publish` refuses) is named.
CHECK='./scripts/check_manifests.sh'
EXPECT='fulgurite-text: depends on fulgurite by path with no version'
plant() {
    sub crates/fulgurite-text/Cargo.toml '^(fulgurite = \{ path = "\.\./fulgurite"), version = "0\.1\.0"' '\1'
}
