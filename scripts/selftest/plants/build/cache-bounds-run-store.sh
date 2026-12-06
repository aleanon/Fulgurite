# M98/T98.16, R-m-gates-8 (tier: build): the script read only `heads` of
# RunStore's four growing stores. `placed`, a plain `Vec<Placement>`,
# losing its `bound:` line is named.
CHECK='cargo test -q -p fulgurite-source-index --test cache_bounds'
EXPECT='glyphs\.rs:[0-9]+ `RunStore\.placed` is a store kept across frames \(Vec'
plant() {
    sub crates/fulgurite-shell/src/glyphs.rs '^(    )// bound: the store.s bytes \(.begin., M95/T95.25\), which count every kept run.s text, key and placements\n(    pub\(crate\) placed:)' '\2'
}
