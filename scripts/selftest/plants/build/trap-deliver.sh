# M98/T98.1, R-m-core-frame-1 (tier: build, it runs the matrix). `deliver`
# without its bound at the modal's root: the hover-intent clock's
# `Linger` on a dialog's words reaches a page ancestor.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix trap'
EXPECT='Trap x Ev\(Linger\): [0-9]+ failures, first: .*the pointer resting on the modal.s'
plant() {
    replace crates/fulgurite/src/pass.rs \
        '        // reached a page ancestor'"'"'s `Linger`.
        if i == root || table[i].parent == crate::desc::NO_PARENT {' \
        '        // reached a page ancestor'"'"'s `Linger`.
        if table[i].parent == crate::desc::NO_PARENT {'
}
