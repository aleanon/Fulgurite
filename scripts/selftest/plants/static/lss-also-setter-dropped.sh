# M63/T63.6 (docs/plan-style-capabilities.md): `box-shadow`'s full form
# calls setters beside its row's own (`ALSO` in lower.rs), which
# scripts/check_lss_setters.sh reads by their `also_setter:` strings. Planted
# as the task's injection: drop the colour's row, and the check must name
# `shadow_color` as a setter with no declaration.
CHECK='./scripts/check_lss_setters.sh'
EXPECT="Patch setters with no .lss declaration: \['shadow_color'\]"
plant() {
    drop_lines crates/fulgurite-lss/src/lower.rs 'also_setter: "shadow_color"'
}
