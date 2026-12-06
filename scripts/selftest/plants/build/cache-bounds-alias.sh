# M98/T98.16, R-m-gpu-1: R7's field typed through `type Kept = HashMap<..>`, followed through the alias (tier: build, it compiles the index).
CHECK='cargo test -q -p fulgurite-source-index --test cache_bounds'
EXPECT='glyphs\.rs:[0-9]+ `GlyphCache\.kept` is a store kept across frames \(Kept = HashMap'
plant() {
    replace crates/fulgurite-shell/src/glyphs.rs '    arena: Vec<u8>,
    stats: CacheStats,' '    arena: Vec<u8>,
    /// Masks kept, by the hash of their key.
    kept: Kept,
    stats: CacheStats,'
    append crates/fulgurite-shell/src/glyphs.rs 'type Kept = std::collections::HashMap<u64, Vec<u8>>;'
}
