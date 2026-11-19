# M92/T92.25 (R-g-deps-6): the leg that runs the shell's tests with its
# debug assertions on, with the profile key misspelt. Cargo ignores a
# `--config` key it does not know, so the suite then runs exactly as it
# does everywhere else and passes: a gate that never ran. The leg's setup
# test reads the shell's own `DEBUG_ASSERTIONS` and must refuse.
CHECK='./scripts/shell_debug_assertions.sh'
EXPECT='the assertions were not on, so this run tested nothing it claims to'
plant() {
    replace scripts/shell_debug_assertions.sh \
        'profile.dev.package.fulgurite-shell.debug-assertions=true profile' \
        'profile.dev.package.fulgurite-shell.debug-assertion=true profile'
}
