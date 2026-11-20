# M92/T92.97 (R-g-api-13): a library crate with no description is named.
CHECK='./scripts/check_manifests.sh'
EXPECT='manifests: fulgurite-device: no description'
plant() {
    drop_lines crates/fulgurite-device/Cargo.toml 'description = '
}
