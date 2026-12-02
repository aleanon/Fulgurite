# M95/T95.13 (R-i-gates-2): a gate that grows a knob -- a variable it
# reads with a default -- that `just ci` neither clears nor keeps would let
# an inherited value narrow it silently, as FULGURITE_DRIVE_LEGS did.
CHECK='./scripts/check_ci_env.sh'
EXPECT='PLANTED_NARROW .* neither cleared nor kept'
plant() {
    replace scripts/widget_drive.sh 'set -euo pipefail' $'set -euo pipefail\n: "${PLANTED_NARROW:-}"'
}
