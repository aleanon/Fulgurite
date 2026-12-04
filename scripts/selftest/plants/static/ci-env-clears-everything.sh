# M96/T96.8: the other direction. A clearing that unsets every variable
# would pass the tool check vacuously; the control variable no list names
# must survive it.
CHECK='./scripts/check_ci_env.sh'
EXPECT='the clearing removed CI_ENV_CONTROL_KEPT'
plant() {
    replace scripts/ci.sh '    [ "$hit" = 1 ] || continue' '    [ "$v" = PATH ] && continue'
}
