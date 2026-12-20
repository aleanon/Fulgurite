# M104/T104.7: an `#[app]` key that answers with the application's message
# and has no refusal case for a missing `msg` must be refused by name.
CHECK='python3 scripts/check_derive_attr_cases.py'
EXPECT='derive-attr-cases: `#\[app\(failed = \.\.\)\]` needs `msg`, and fail_app_failed_without_msg\.rs or its \.stderr is missing'
plant() {
    remove crates/fulgurite-macros/tests/ui/fail_app_failed_without_msg.stderr
}
