# M98/T98.14, R-m-gates-4 (tier: build, it runs the matrix). What the
# overlay-readers scan cannot see: a read through an untyped local
# (`let o = ov;`), whose type the index does not know -- and here inside
# `overlaid`, whose `site:` case allows its reads anyway. A trap read as
# the topmost entry of any kind, not the topmost modal, is the tip's span
# when a passive tip is open over the modal, so a typed character or a
# paste from the modal's button bubbles past the modal's root to the page;
# the matrix's trap pass (M97/T97.11), which the scan is paired with, names
# it: 12 text cases, first `'a' typed at the modal's button .. (Over modal,
# Tip)`.
#
# M100/T100.0: this plant misread the Tab rule's topmost entry until
# `dispatch_at`'s own Tab walk took the trap, after which that misreading
# had nothing left to walk out with (the plant stayed green); it misreads
# the trap itself now.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix trap'
EXPECT='Trap x Ev\(Text\): [0-9]+ failures, first: [a-z]+: .a. typed at the modal.s button.*\(Over modal, Tip\)'
plant() {
    replace crates/fulgurite/src/pass.rs '    // every walk below that starts inside it ends at its root.
    let trap = modal_span(state, st, ov);' '    // every walk below that starts inside it ends at its root.
    let o = ov;
    let trap = (0..o.len()).next_back().map(|k| crate::style::subtree_range(<S::Tree as crate::widget::Widget>::SUB_TABLE, o.entry(k).node as usize));'
}
