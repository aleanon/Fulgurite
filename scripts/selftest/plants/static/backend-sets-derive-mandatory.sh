# M92/T92.25, row 23 (R-g-trait-13): the proc-macro crate a mandatory
# dependency of the core again, as it was. A consumer who derives nothing
# then compiles syn, quote and proc-macro2 to be told so, and nothing a
# build or a test prints changes: only the graph moves.
CHECK='./scripts/check_backend_sets.sh'
EXPECT='23 the core without derive: [1-9][0-9]* macros crates in fulgurite .*bound 0'
plant() {
    replace crates/fulgurite/Cargo.toml \
        'fulgurite-macros = { path = "../fulgurite-macros", version = "0.1.0", optional = true }' \
        'fulgurite-macros = { path = "../fulgurite-macros", version = "0.1.0" }'
    replace crates/fulgurite/Cargo.toml 'derive = ["dep:fulgurite-macros"]' 'derive = []'
    replace crates/fulgurite/Cargo.toml 'rdyn_opaque = ["derive", "fulgurite-macros/rdyn_opaque"]' 'rdyn_opaque = ["fulgurite-macros/rdyn_opaque"]'
}
