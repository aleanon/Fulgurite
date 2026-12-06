# M97/T97.11 (R-k-gates-5), moved to the index by M98/T98.14 (tier: build).
# `p.overlays.entry(p.overlays.len() - 1)`.
CHECK='cargo test -q -p fulgurite-source-index --test overlay_readers'
EXPECT='driver\.rs:[0-9]+ `planted_entry` reads an overlay sink \(`p \. overlays\.(entry|len)\(\.\.\)`\)'
plant() {
    append crates/fulgurite/src/driver.rs 'pub fn planted_entry<O: crate::overlay::OverlaySink>(p: &Driver<(), (), O, ()>) -> u32 {
    p.overlays.entry(p.overlays.len() - 1).node
}'
}
