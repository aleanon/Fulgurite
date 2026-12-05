# M97/T97.22: an attribute the table calls a bare flag must be one in the
# derive: its unknown case's .stderr says it takes no arguments. A case
# that refuses for another reason must be refused by name.
CHECK='python3 scripts/check_derive_attr_cases.py'
EXPECT='derive-attr-cases: `#\[state\]` is listed as a bare flag, but fail_state_with_args\.stderr does not say'
plant() {
    replace crates/fulgurite-macros/tests/ui/fail_state_with_args.stderr '`#[state]` takes no arguments' '`#[state]` is malformed'
}
