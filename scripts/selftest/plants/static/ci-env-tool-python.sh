# M96/T96.8 (R-j-gates-2): ci.sh's clearing loses the PYTHON family, so an
# inherited PYTHONOPTIMIZE=1 strips the 137 asserts the drive gates judge
# by, and the record calls those legs passes.
CHECK='./scripts/check_ci_env.sh'
EXPECT='PYTHONOPTIMIZE survives scripts/ci.sh'
plant() {
    sub scripts/ci.sh '^    PYTHON\n' ''
}
