# M92/T92.97 (R-g-deps-8): a package that states no MSRV is named.
CHECK='./scripts/check_manifests.sh'
EXPECT='manifests: fulgurite-lss: rust-version None, the pin is 1\.94'
plant() {
    drop_lines crates/fulgurite-lss/Cargo.toml 'rust-version.workspace = true'
}
