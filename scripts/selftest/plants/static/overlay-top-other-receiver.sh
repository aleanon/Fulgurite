# M97/T97.11 (R-k-gates-5): `p.overlays.entry(p.overlays.len() - 1)`, two
# receivers the old scan required to be one name once `self.` was stripped.
CHECK='./scripts/check_overlay_top.sh'
EXPECT='driver\.rs:[0-9]+: `planted_entry` reads the last overlay entry \(len\(\) - 1\)'
plant() {
    append crates/fulgurite/src/driver.rs 'pub fn planted_entry<O: crate::overlay::OverlaySink>(p: &Driver<(), (), O, ()>) -> u32 {
    p.overlays.entry(p.overlays.len() - 1)
}'
}
