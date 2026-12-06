# M97/T97.5 (R-k-core-frame-2), moved to the index by M98/T98.9 (tier:
# build): core's hand-written containers are held too. `Dyn` lays out
# through a destructured binding, which the old scan learnt late; the
# index needs no spelling: every core `impl Node` is a container unless
# listed with its reason. Dropping Dyn's case marker must be named.
CHECK='cargo test -q -p fulgurite-source-index --test containers'
EXPECT="core's \`Dyn\` is a container and has no \`own-size: Dyn\` case"
plant() {
    replace crates/fulgurite-shell/tests/wrapper_contract.rs '// own-size: Dyn' '// Dyn'
}
