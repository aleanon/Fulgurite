# M94/T94.16 (R-h-gates-5): an allowance that names no test binary of the
# dev-shape selection (renamed, or deleted) excuses nothing and is stale.
CHECK='./scripts/check_test_counts.sh'
EXPECT='fulgurite-shell/no_such_binary is allowed in scripts/zero-tests.allow and no such test binary is in the selection'
plant() {
    append scripts/zero-tests.allow 'fulgurite-shell/no_such_binary: justfile'
}
