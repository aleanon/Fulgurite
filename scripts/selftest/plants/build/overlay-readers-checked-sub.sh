# M97/T97.11 (R-k-gates-5), moved to the index by M98/T98.14 (tier: build).
# A new focus rule reading the last entry through `checked_sub(1)` on a
# field of a parameter (`d.overlays`, `Driver`'s sink-bounded field).
CHECK='cargo test -q -p fulgurite-source-index --test overlay_readers'
EXPECT='driver\.rs:[0-9]+ `planted_focus_rule` reads an overlay sink \(`d \. overlays\.(entry|len)\(\.\.\)`\)'
plant() {
    append crates/fulgurite/src/driver.rs 'pub fn planted_focus_rule<O: crate::overlay::OverlaySink>(d: &Driver<(), (), O, ()>) -> Option<u32> {
    d.overlays
        .len()
        .checked_sub(1)
        .map(|k| d.overlays.entry(k).node)
}'
}
