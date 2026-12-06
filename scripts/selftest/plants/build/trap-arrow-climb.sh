# M98/T98.1, R-m-core-frame-1 (tier: build, it runs the matrix). The arrow
# group's wrapper climb without its bound at the modal's root: a dialog
# with one button climbs to the page, whose group holds the control beside
# the modal, and Right moves focus behind it.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix trap'
EXPECT='Trap x Ev\(Key\): [0-9]+ failures, first: .*key (Left|Right|Up|Down) \(mods 0\)'
plant() {
    replace crates/fulgurite/src/pass.rs \
        '                    while p != root
                        && table[p].parent != crate::desc::NO_PARENT' \
        '                    while table[p].parent != crate::desc::NO_PARENT'
}
