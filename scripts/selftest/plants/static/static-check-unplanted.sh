# M91/T91.53 (R-scripts-gates-9): AGENT.md says every check in `just
# static` has a planted self-test, and eight had none. A check added to
# the recipe with no plant must be named.
CHECK='./scripts/check_static_plants.sh'
EXPECT='`./scripts/check_planted_nowhere.sh` is in `just static` or `just scans` with no plant'
plant() {
    replace justfile $'static:\n' $'static:\n    ./scripts/check_planted_nowhere.sh  # planted\n'
}
