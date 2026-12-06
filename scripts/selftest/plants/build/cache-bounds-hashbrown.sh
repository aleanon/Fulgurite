# M98/T98.16, R-m-gpu-1: R7's `hashbrown::HashMap`, a path the script's prefix list did not have (tier: build, it compiles the index).
CHECK='cargo test -q -p fulgurite-source-index --test cache_bounds'
EXPECT='glyphs\.rs:[0-9]+ `GlyphCache\.shared` is a store kept across frames \(HashMap'
plant() {
    replace crates/fulgurite-shell/src/glyphs.rs '    arena: Vec<u8>,
    stats: CacheStats,' '    arena: Vec<u8>,
    /// Masks shared with the bands.
    shared: hashbrown::HashMap<u64, Vec<u8>>,
    stats: CacheStats,'
}
