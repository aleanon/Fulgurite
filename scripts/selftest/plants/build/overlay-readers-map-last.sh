# M98/T98.14, R-m-gates-4 (tier: build). R7's
# `(0..ov.len()).map(|k| ov.entry(k)).last()` on a generic sink: the
# script knew `last()` only directly on the range.
CHECK='cargo test -q -p fulgurite-source-index --test overlay_readers'
EXPECT='drag\.rs:[0-9]+ `plant_c` reads an overlay sink \(`ov\.(entry|len)\(\.\.\)`\)'
plant() {
    append crates/fulgurite/src/drag.rs 'pub fn plant_c<O: crate::overlay::OverlaySink>(ov: &O) -> Option<u32> {
    (0..ov.len()).map(|k| ov.entry(k)).last().map(|d| d.node)
}'
}
