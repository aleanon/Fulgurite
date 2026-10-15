# M91, R-l-7: a helper attribute nobody writes as an attribute. USE's
# second alternative counted any `value =` or `value(` in code -- a `let`,
# a call, a struct field -- as a use, so a declared `#[value]` with no
# user anywhere printed `value 27 uses` and passed.
CHECK='./scripts/check_derive_attrs.sh'
EXPECT='helper attribute `value` is declared but used by no'
plant() {
    replace crates/fulgurite-macros/src/lib.rs \
        'attributes(reload))]' 'attributes(reload, value))]'
}
applied() {
    # The plant is only a finding while nothing writes `#[value]`.
    ! grep -rqE '#\s*\[\s*value\b' crates/*/tests examples fixtures benches --include='*.rs'
}
