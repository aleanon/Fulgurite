# M98/T98.7 (tier: build, it compiles the index). The index's walk stops
# at a directory's top level, as `a11y_roles.rs`'s `node_impls` did
# (R-m-gates-2): the self-test's submodule fixture, an `impl Node` that no
# `mod` declares, must be named as missed.
CHECK='cargo test -q -p fulgurite-source-index --test index'
EXPECT='`impl Node for Inner` not found'
plant() {
    replace tools/source-index/src/lib.rs '            rs_files(&p, out);' '            let _ = &p; // not recursive'
}
