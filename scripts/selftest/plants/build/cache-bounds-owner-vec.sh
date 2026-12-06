# M98/T98.16, R-m-gpu-1: R7's `Vec` of a struct that owns a buffer (tier: build, it compiles the index).
CHECK='cargo test -q -p fulgurite-source-index --test cache_bounds'
EXPECT='glyphs\.rs:[0-9]+ `GlyphCache\.entries` is a store kept across frames \(Vec'
plant() {
    replace crates/fulgurite-shell/src/glyphs.rs '    arena: Vec<u8>,
    stats: CacheStats,' '    arena: Vec<u8>,
    /// Every mask with its pixels.
    entries: Vec<PlantedMask>,
    stats: CacheStats,'
    append crates/fulgurite-shell/src/glyphs.rs 'pub(crate) struct PlantedMask {
    // bound: one mask of pixels.
    px: Vec<u8>,
}'
}
