# M92/T92.97 (R-g-deps-11): a version two manifests write by hand, rather
# than once in [workspace.dependencies], is named.
CHECK='./scripts/check_manifests.sh'
EXPECT='manifests: serde: its version is written in 2 manifests'
plant() {
    replace fixtures/chain-app/Cargo.toml 'serde = { workspace = true, features = ["derive"] }' 'serde = { version = "1", features = ["derive"] }'
    replace fixtures/hot-app/Cargo.toml 'serde = { workspace = true, features = ["derive"] }' 'serde = { version = "1", features = ["derive"] }'
}
