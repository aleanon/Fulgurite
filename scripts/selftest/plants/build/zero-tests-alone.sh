# M95/T95.19 (R-i-gates-6, the owner's Q9): a test binary a crate built
# alone empties must be allowed by name with its reason. Before it
# `test-crates` counted passes and failures only, and fulgurite-shell
# alone listed 25 of 191 binaries empty unremarked. One entry dropped.
CHECK='./scripts/check_test_counts.sh --alone fulgurite-widgets'
EXPECT='fulgurite-widgets/a11y_roles lists ZERO tests -- a cfg compiled it out in this selection'
plant() {
    drop_lines scripts/zero-tests-alone.allow 'fulgurite-widgets/a11y_roles:'
}
