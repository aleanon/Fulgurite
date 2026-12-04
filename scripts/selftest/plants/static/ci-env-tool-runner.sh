# M96/T96.8 (R-j-gates-2): ci.sh's clearing loses the CARGO_TARGET_ family,
# so an inherited CARGO_TARGET_<triple>_RUNNER=true runs every test binary
# as `true`.
CHECK='./scripts/check_ci_env.sh'
EXPECT='CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER survives scripts/ci.sh'
plant() {
    sub scripts/ci.sh '^    CARGO_TARGET_\n' ''
}
