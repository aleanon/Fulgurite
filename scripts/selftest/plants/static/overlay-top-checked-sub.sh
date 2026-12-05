# M97/T97.11 (R-k-gates-5): the review's own plant. A new focus rule in a
# new function, reading the last entry through `checked_sub(1)` on a
# receiver chain, adds a site rather than removing one, so the old scan's
# floor never saw it. It must be refused by name.
CHECK='./scripts/check_overlay_top.sh'
EXPECT='driver\.rs:[0-9]+: `planted_focus_rule` reads the last overlay entry \(checked_sub\(1\)\)'
plant() {
    append crates/fulgurite/src/driver.rs 'pub fn planted_focus_rule<O: crate::overlay::OverlaySink>(d: &Driver<(), (), O, ()>) -> Option<u32> {
    d.overlays
        .len()
        .checked_sub(1)
        .map(|k| d.overlays.entry(k))
}'
}
