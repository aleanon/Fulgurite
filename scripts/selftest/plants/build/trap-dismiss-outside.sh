# M98/T98.1, R-m-core-frame-2 (tier: build, it runs the matrix).
# `dismiss_outside` reverted to returning as soon as any overlay is hit. A
# `Veil` hits its whole box, so a menu open inside a dialog is never
# dismissed by a press elsewhere in the dialog. This fix asks no span, so
# its plant reverts the fix itself.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix trap'
EXPECT='Trap x Ev\(PointerDown\): [0-9]+ failures, first: (boundaries: )?a press elsewhere in the modal \((Over|Inner) modal, Menu\): left its menu open'
plant() {
    replace crates/fulgurite/src/pass.rs \
        '    let above = (0..ov.len()).rev().find(|&k| overlay_hit(state.tree(), st, ov.entry(k), p.x, p.y).is_some()).map_or(0, |k| k + 1);' \
        '    if (0..ov.len()).any(|k| overlay_hit(state.tree(), st, ov.entry(k), p.x, p.y).is_some()) {
        return (false, false);
    }
    let above = 0;'
}
