# M98/T98.1, R-m-close-1 (tier: build, it runs the matrix). `reveal`
# without its bound at the modal's root: Enter on a dialog's button sends
# `Event::Reveal` past the dialog to the page's ancestors.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix trap'
EXPECT='Trap x Ev\(Key\): [0-9]+ failures, first: .*key (Enter|Space) \(mods 0\) from the modal.s button.*the catch-all took'
plant() {
    replace crates/fulgurite/src/pass.rs \
        '        if i == root || table[i].parent == crate::desc::NO_PARENT {
            return any;
        }' \
        '        if table[i].parent == crate::desc::NO_PARENT {
            return any;
        }'
}
