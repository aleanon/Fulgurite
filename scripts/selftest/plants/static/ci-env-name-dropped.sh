# M95/T95.13 (R-i-gates-2): ci.sh's clear list loses SELFTEST_ONLY, so an
# exported one would run one self-test plant and the record call it a pass.
CHECK='./scripts/check_ci_env.sh'
EXPECT='SELFTEST_ONLY .* neither cleared nor kept'
plant() {
    drop_lines scripts/ci.sh '    SELFTEST_ONLY'
}
