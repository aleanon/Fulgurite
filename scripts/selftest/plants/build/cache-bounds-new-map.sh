# M96/T96.11 (R-j-gpu-2), moved to the index by M98/T98.16 (tier: build):
# the family is found, not listed: a new file's map is named.
CHECK='cargo test -q -p fulgurite-source-index --test cache_bounds'
EXPECT='planted\.rs:[0-9]+ `Planted\.shaped` is a store kept across frames \(HashMap'
plant() {
    write crates/fulgurite-wgpu/src/planted.rs 'pub(crate) struct Planted {
    /// Every run shaped, by its text.
    shaped: HashMap<String, Vec<u8>>,
}'
}
