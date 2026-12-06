# M98/T98.7 (rule 11 of docs/plan-review-fixes-f0cbf519.md): the scans
# left `just static` for the parsed index, and `just scans` is held to
# plants as `static` is. A scan added there with no plant must be named.
CHECK='./scripts/check_static_plants.sh'
EXPECT='`cargo test -q -p fulgurite-source-index --test planted_nowhere` is in `just static` or `just scans` with no plant'
plant() {
    replace justfile $'scans:\n' $'scans:\n    cargo test -q -p fulgurite-source-index --test planted_nowhere # planted\n'
}
