# M98/T98.8 (tier: build). The other direction: a row in the sweep that
# names no owner (a renamed type) must be named, or the sweep would carry
# a case that judges a type nobody wrote.
CHECK='cargo test -q -p fulgurite-source-index --test arena_owners'
EXPECT='rows in .*OWNERS naming no `arena_mut` owner: \["Selects"\]'
plant() {
    replace crates/fulgurite-widgets/tests/arena_owners.rs '("Select", ||' '("Selects", ||'
}
