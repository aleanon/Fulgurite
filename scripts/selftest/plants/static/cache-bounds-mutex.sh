# M97/T97.12 (R-k-shell-2): the scan read `HashMap<` and `BTreeMap<` alone,
# so a store spelled another way grew unread. Planted in `GlyphCache` as
# `Mutex<HashMap<u64, Vec<u8>>>`, with no `bound:` line: the scan before T97.12
# printed `7 maps (7 say their bound)` and exited 0. The behaviour is the churn gate, tests/churn.rs in the
# shell and the GPU crate.
CHECK='./scripts/check_cache_bounds.sh'
EXPECT='glyphs\.rs:[0-9]+ `shared` is a map kept across frames'
plant() {
    replace crates/fulgurite-shell/src/glyphs.rs \
        '    arena: Vec<u8>,
    stats: CacheStats,' \
        '    arena: Vec<u8>,
    /// Masks shared with the bands, by the hash of their key.
    shared: std::sync::Mutex<std::collections::HashMap<u64, Vec<u8>>>,
    stats: CacheStats,'
}
