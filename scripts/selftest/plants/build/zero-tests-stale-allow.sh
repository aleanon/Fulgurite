# M94/T94.16 (R-h-gates-5): an allowance for a binary that lists tests in
# this selection excuses nothing today and would excuse its loss tomorrow.
# `fulgurite-shell/subpixel_phase` sat in the file so, on a false reason,
# until T94.16; planted back as it stood.
CHECK='./scripts/check_test_counts.sh'
EXPECT='fulgurite-shell/subpixel_phase is allowed in scripts/zero-tests.allow to list zero tests and lists tests here'
plant() {
    append scripts/zero-tests.allow 'fulgurite-shell/subpixel_phase: justfile'
}
