# M98/T98.14, R-m-gates-4 (tier: build). R7's `ov.entry(ov.len() - 1usize)`:
# the script's `-\s*1\b` had no word boundary between `1` and `usize`.
CHECK='cargo test -q -p fulgurite-source-index --test overlay_readers'
EXPECT='drag\.rs:[0-9]+ `plant_b` reads an overlay sink \(`ov\.(entry|len)\(\.\.\)`\)'
plant() {
    append crates/fulgurite/src/drag.rs 'pub fn plant_b(ov: &impl crate::overlay::OverlaySink) -> u32 {
    ov.entry(ov.len() - 1usize).node
}'
}
