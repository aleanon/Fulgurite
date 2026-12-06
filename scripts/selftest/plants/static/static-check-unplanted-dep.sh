# M98/T98.7 (a hole the targeted round over R7 §5's unread list found):
# the check read the `static:` recipe's own lines and not its
# dependencies', so `static: dep` whose `dep` runs an unplanted check
# passed while `just --dry-run static` ran it. A check run by a dependency
# must be named.
CHECK='./scripts/check_static_plants.sh'
EXPECT='`./scripts/check_planted_in_a_dep.sh` is in `just static` or `just scans` with no plant'
plant() {
    replace justfile $'\nstatic:\n' $'\nstatic: planted-dep\n'
    append justfile $'\nplanted-dep:\n    ./scripts/check_planted_in_a_dep.sh'
}
