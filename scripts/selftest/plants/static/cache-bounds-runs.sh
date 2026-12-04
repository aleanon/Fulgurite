# M96/T96.11 (R-j-gpu-2): the GPU's placed-run cache was bounded by count,
# and one long changing run kept 186.8 MB. Its bound line dropped must be
# refused by name.
CHECK='./scripts/check_cache_bounds.sh'
EXPECT='runs\.rs:[0-9]+ `map` is a map kept across frames with no `bound:` line'
plant() {
    replace crates/fulgurite-wgpu/src/runs.rs '// bound: [`BUDGET`] bytes' '// [`BUDGET`] bytes'
}
