# M96/T96.8 (R-j-gates-2): ci.sh's clearing loses RUSTC_WRAPPER, so an
# inherited one replaces the compiler under every step.
CHECK='./scripts/check_ci_env.sh'
EXPECT='RUSTC_WRAPPER survives scripts/ci.sh'
plant() {
    sub scripts/ci.sh '^    RUSTC_WRAPPER\n' ''
}
