# M104/T104.7: a key dropped from the derive's needs-`msg` list (so
# `#[app(failed = f)]` without `msg` reaches the impl) while its case
# still stands must be refused by name.
CHECK='python3 scripts/check_derive_attr_cases.py'
EXPECT='derive-attr-cases: fail_app_failed_without_msg\.rs names `failed`, which the derive no longer refuses without `msg`: a stale case'
plant() {
    replace crates/fulgurite-macros/src/lib.rs \
        '("answered", &answered), ("failed", &failed)]' \
        '("answered", &answered)]'
}
