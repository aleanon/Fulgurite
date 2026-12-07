# M96/T96.0 (R-j-frame-2), moved to the index by M98/T98.14 (tier: build).
# The focus ring read the topmost overlay of any kind, so a tooltip shown on
# focus hid the ring beside it. Putting that read back, in place of the
# `top_active` call, leaves focus_ring_of (M99/T99.2: the ring as data,
# which paint_focus_ring draws) with no `top_active` call;
# its read is held by its `site:` case, and the asker list loses it. The
# read is named in a helper with no case.
CHECK='cargo test -q -p fulgurite-source-index --test overlay_readers'
EXPECT='driver\.rs:[0-9]+ `ring_top` reads an overlay sink \(`overlays\.(entry|len|is_empty)\(\.\.\)`\)'
plant() {
    replace crates/fulgurite/src/driver.rs 'if let Some(top) = pass::top_active(tree, states, overlays) {' 'if let Some(top) = ring_top(overlays) {'
    append crates/fulgurite/src/driver.rs 'fn ring_top(overlays: &impl OverlaySink) -> Option<crate::overlay::Deferred> {
    (!overlays.is_empty()).then(|| overlays.entry(overlays.len() - 1))
}'
}
