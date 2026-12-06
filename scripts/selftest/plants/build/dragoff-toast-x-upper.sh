# M98/T98.3, R-m-widgets-other-1 (tier: build, it runs the matrix). A
# `Toast`'s captured release without the ×'s right bound: a press on the
# ×, a drag straight right past the toast and a release there close it.
# Red on the horizontal drag only.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix drag_off'
EXPECT='DragOff x Ev\(PointerUp\): [0-9]+ failures, first: .*toast-close #Toast .*Horizontal drag'
plant() {
    replace crates/fulgurite-widgets/src/surface.rs \
        'let inside = *x >= b[0] && *x < b[2] && *y >= b[1] && *y < b[3];' \
        'let inside = *x >= b[0] && *y >= b[1] && *y < b[3];'
}
