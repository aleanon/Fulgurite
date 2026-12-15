# M99/T99.17, R-n-reload-2 (tier: build, it compiles the window crate's
# tests under `hot`). The watcher's filter as it was before T99.17: only a
# `.rs` file under the crate's `src/` asks for a build, so a shader read
# through `include_str!`, `build.rs`, `Cargo.toml`, a path dependency and a
# file the dep-info names never reach the window.
CHECK='./scripts/tests_ran.sh --passed 5 cargo test -q -p fulgurite-winit --features hot --lib hot_tests'
EXPECT='these writes asked for no build: \["src/shader\.wgsl", "build\.rs", "Cargo\.toml"'
plant() {
    replace crates/fulgurite-winit/src/lib.rs \
        '        for p in paths {
            if set.files.contains(p) {' \
        '        for p in paths {
            if p.extension().is_none_or(|e| e != "rs") || !set.roots.first().is_some_and(|r| p.starts_with(r.join("src"))) {
                continue;
            }
            if set.files.contains(p) {'
}
