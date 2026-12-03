# M95/T95.19 (R-i-gates-6, Q9): an alone-allowance naming no binary its
# crate builds alone excuses nothing, and is refused for that crate.
CHECK='./scripts/check_test_counts.sh --alone fulgurite-widgets'
EXPECT='fulgurite-widgets/no_such_binary is allowed in scripts/zero-tests-alone.allow and no such test binary is in the selection'
plant() {
    append scripts/zero-tests-alone.allow 'fulgurite-widgets/no_such_binary: `cfg(feature = "a11y")`, planted'
}
