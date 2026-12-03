# M95/T95.19 (R-i-gates-6, Q9): an alone-allowance for a binary that lists
# tests when its crate is built alone is stale, as M94/T94.16's are.
CHECK='./scripts/check_test_counts.sh --alone fulgurite-widgets'
EXPECT='fulgurite-widgets/caret_rect is allowed in scripts/zero-tests-alone.allow to list zero tests and lists tests here'
plant() {
    append scripts/zero-tests-alone.allow 'fulgurite-widgets/caret_rect: `cfg(feature = "a11y")`, planted'
}
