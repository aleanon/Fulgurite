# M96/T96.11 (R-j-gpu-2), moved to the index by M98/T98.16 (tier: build):
# the GPU's placed-run map losing its `bound:` line is named.
CHECK='cargo test -q -p fulgurite-source-index --test cache_bounds'
EXPECT='runs\.rs:[0-9]+ `Runs\.map` is a store kept across frames \(HashMap'
plant() {
    replace crates/fulgurite-wgpu/src/runs.rs '// bound: [`BUDGET`] bytes' '// [`BUDGET`] bytes'
}
