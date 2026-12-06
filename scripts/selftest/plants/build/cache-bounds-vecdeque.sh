# M98/T98.16, R-m-gpu-1: R7's `VecDeque<Vec<u8>>`, which the script's KIND did not name (tier: build, it compiles the index).
CHECK='cargo test -q -p fulgurite-source-index --test cache_bounds'
EXPECT='glyphs\.rs:[0-9]+ `GlyphCache\.recent` is a store kept across frames \(VecDeque'
plant() {
    replace crates/fulgurite-shell/src/glyphs.rs '    arena: Vec<u8>,
    stats: CacheStats,' '    arena: Vec<u8>,
    /// Masks drawn lately, newest last.
    recent: std::collections::VecDeque<Vec<u8>>,
    stats: CacheStats,'
}
