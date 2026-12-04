# M96/T96.8 (R-j-gates-2): ci.sh's clearing loses the NEXTEST_ family, so
# an inherited NEXTEST_RETRIES passes a failing test on a retry, and
# NEXTEST_NO_TESTS=pass a nextest line that ran nothing.
CHECK='./scripts/check_ci_env.sh'
EXPECT='NEXTEST_RETRIES survives scripts/ci.sh'
plant() {
    sub scripts/ci.sh '^    NEXTEST_\n' ''
}
