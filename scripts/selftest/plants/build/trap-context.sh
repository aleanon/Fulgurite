# M98/T98.1, R-m-critic-1 (tier: build, it runs the matrix).
# `request_context` without its bound at the modal's root: a right press
# or long press on a dialog's words opens the page's context menu behind
# the dialog.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix trap'
EXPECT='Trap x Ev\((ContextRequest|Touch)\): [0-9]+ failures, first: .*(right|long) press on the modal.s'
plant() {
    replace crates/fulgurite/src/pass.rs \
        '            consumed.push(i);
            return true;
        }
        if i == root || table[i].parent == crate::desc::NO_PARENT {
            return false;
        }' \
        '            consumed.push(i);
            return true;
        }
        if table[i].parent == crate::desc::NO_PARENT {
            return false;
        }'
}
