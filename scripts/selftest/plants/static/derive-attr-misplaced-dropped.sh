# M98/T98.22 (R-m-agent-reload-macros-1): a refusal dropped from a derive
# (a position added to the list it reads, so a field-level `#[widget]`
# compiles again) while the misplaced cell still names its case must be
# refused by name.
CHECK='python3 scripts/check_derive_attr_cases.py'
EXPECT='derive-attr-cases: `#\[widget\]` on field: StaticTree reads it there, and MISPLACED names fail_misplaced_static_tree'
plant() {
    replace crates/fulgurite-macros/src/lib.rs \
        '("widget", &[At::Type], "it goes on the container struct")' \
        '("widget", &[At::Type, At::Field], "it goes on the container struct")'
}
