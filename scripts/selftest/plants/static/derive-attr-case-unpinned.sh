# M97/T97.22: a matrix cell whose case has no .stderr (so trybuild never
# compared it) must be refused by name.
CHECK='python3 scripts/check_derive_attr_cases.py'
EXPECT='derive-attr-cases: `#\[app\]` empty: fail_app_empty_list\.rs or its \.stderr is missing'
plant() {
    remove crates/fulgurite-macros/tests/ui/fail_app_empty_list.stderr
}
