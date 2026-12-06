# M97/T97.11 (R-k-gates-5), moved to the index by M98/T98.14 (tier: build).
# The last index as the first of a reversed range, by UFCS.
CHECK='cargo test -q -p fulgurite-source-index --test overlay_readers'
EXPECT='pass\.rs:[0-9]+ `planted_last` reads an overlay sink \(`ov\.(entry|len)\(\.\.\)`\)'
plant() {
    append crates/fulgurite/src/pass.rs 'pub fn planted_last<O: crate::overlay::OverlaySink>(ov: &O) -> Option<u32> {
    (0..crate::overlay::OverlaySink::len(ov)).rev().next().map(|k| ov.entry(k).node)
}'
}
