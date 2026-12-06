# M98/T98.16, R-m-gpu-1: R7's `String` field, which grows as a map does (tier: build, it compiles the index).
CHECK='cargo test -q -p fulgurite-source-index --test cache_bounds'
EXPECT='glyphs\.rs:[0-9]+ `GlyphCache\.names` is a store kept across frames \(String'
plant() {
    replace crates/fulgurite-shell/src/glyphs.rs '    arena: Vec<u8>,
    stats: CacheStats,' '    arena: Vec<u8>,
    /// Every face name seen, joined.
    names: String,
    stats: CacheStats,'
}
