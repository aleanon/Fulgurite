# M92/T92.24 (R-g-close-5), row 21: the file pickers' crate a dependency
# of Android again. `rfd` has no Android back end, so `dialogs` then
# fails to type-check there inside `rfd`, which `just cross-check` would
# say minutes later; the graph says it without compiling.
CHECK='./scripts/check_backend_sets.sh'
EXPECT='21 Android, dialogs: [1-9][0-9]* rfd crates in fulgurite-winit .*bound 0'
plant() {
    replace crates/fulgurite-winit/Cargo.toml \
        "[target.'cfg(not(any(target_os = \"android\", target_os = \"ios\")))'.dependencies]" \
        "[target.'cfg(not(target_os = \"ios\"))'.dependencies]"
}
