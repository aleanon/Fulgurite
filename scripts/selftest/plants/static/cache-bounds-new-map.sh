# M96/T96.11 (R-j-gpu-2): the family is found, not listed. A new map a
# renderer keeps, with no line saying what bounds its bytes, must be named.
CHECK='./scripts/check_cache_bounds.sh'
EXPECT='planted\.rs:[0-9]+ `shaped` is a map kept across frames'
plant() {
    write crates/fulgurite-wgpu/src/planted.rs 'pub(crate) struct Planted {
    /// Every run shaped, by its text.
    shaped: HashMap<String, Vec<u8>>,
}'
}
