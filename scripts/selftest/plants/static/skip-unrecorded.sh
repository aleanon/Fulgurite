# M94/T94.14 (R-h-gates-2): the shape that hid two skips. A gate that reads
# FULGURITE_ALLOW_SKIP itself and drops its font requirement writes nothing
# to the step's skip record, so `just ci` records it as a pass. Planted as
# it stood in scripts/shell_debug_assertions.sh before the fix.
CHECK='./scripts/check_skip_records.sh'
EXPECT='scripts/shell_debug_assertions.sh:[0-9]+ reads FULGURITE_ALLOW_SKIP itself'
plant() {
    replace scripts/shell_debug_assertions.sh \
        'FULGURITE_REQUIRE_FONTS=$(./scripts/requirement.sh shell-debug-assertions "the system-face tests") \' \
        'FULGURITE_REQUIRE_FONTS=$([ "${FULGURITE_ALLOW_SKIP:-}" = 1 ] && echo 0 || echo 1) \'
}
