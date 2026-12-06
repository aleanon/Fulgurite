# M61/T61.2 (docs/plan-lss.md), moved to the index by M98/T98.11 (tier:
# build): a `Patch` setter with no `.lss` declaration. The lss crate
# cannot depend on the core, so the compiler cannot see the table fall
# behind. Drop `hover-dim` from the table.
CHECK='cargo test -q -p fulgurite-source-index --test lss_setters'
EXPECT='Patch setters with no \.lss declaration: \["hover_dim"\]'
plant() {
    drop_lines crates/fulgurite-lss/src/lower.rs 'name: "hover-dim"'
}
