# M96/T96.0 (R-j-frame-2): the focus ring read the topmost overlay of any
# kind, so a tooltip shown on focus hid the ring beside it. Putting that
# read back must be refused by name.
CHECK='./scripts/check_overlay_top.sh'
EXPECT='driver\.rs:[0-9]+: `paint_focus_ring` reads the last overlay entry'
plant() {
    replace crates/fulgurite/src/driver.rs 'if let Some(top) = pass::top_active(tree, states, overlays) {' 'if let Some(top) = (!overlays.is_empty()).then(|| overlays.entry(overlays.len() - 1)) {'
}
