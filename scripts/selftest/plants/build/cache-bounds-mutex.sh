# M97/T97.12 (R-k-shell-2), moved to the index by M98/T98.16 (tier: build, it compiles the index).
CHECK='cargo test -q -p fulgurite-source-index --test cache_bounds'
EXPECT='glyphs\.rs:[0-9]+ `GlyphCache\.shared` is a store kept across frames \(Mutex<HashMap'
plant() {
    replace crates/fulgurite-shell/src/glyphs.rs '    arena: Vec<u8>,
    stats: CacheStats,' '    arena: Vec<u8>,
    /// Masks shared with the bands, by the hash of their key.
    shared: std::sync::Mutex<std::collections::HashMap<u64, Vec<u8>>>,
    stats: CacheStats,'
}
