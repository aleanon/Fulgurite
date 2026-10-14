# M91/T91.59 (R-scripts-gates-4): drop20 had only an upper bound, so a
# drop switch that dropped nothing logged 0 presents and passed. With the
# floor removed, the selftest's 0-drop case must be accepted -- and named.
CHECK='./scripts/gpu_parity.sh --selftest'
EXPECT='drops_in_bounds 0 -> ok \(want refused\)'
plant() {
    replace scripts/gpu_parity.sh '    if [ "$1" -lt 4 ]; then' '    if false; then'
}
