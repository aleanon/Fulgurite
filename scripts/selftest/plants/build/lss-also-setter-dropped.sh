# M63/T63.6 (docs/plan-style-capabilities.md), moved to the index by
# M98/T98.11 (tier: build): `box-shadow`'s full form calls setters beside
# its row's own (`ALSO`). Drop the colour's row, and `shadow_color` must be
# named as a setter with no declaration.
CHECK='cargo test -q -p fulgurite-source-index --test lss_setters'
EXPECT='Patch setters with no \.lss declaration: \["shadow_color"\]'
plant() {
    drop_lines crates/fulgurite-lss/src/lower.rs 'also_setter: "shadow_color"'
}
