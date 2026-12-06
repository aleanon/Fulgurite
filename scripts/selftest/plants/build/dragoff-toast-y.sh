# M98/T98.3, R-m-widgets-other-1 (tier: build, it runs the matrix). A
# `Toast`'s captured release judged on x alone: a press on the ×, a drag
# straight down off the toast and a release there close it. Red on the
# vertical drag only.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix drag_off'
EXPECT='DragOff x Ev\(PointerUp\): [0-9]+ failures, first: .*toast-close #Toast .*Vertical drag'
plant() {
    replace crates/fulgurite-widgets/src/surface.rs \
        'let inside = *x >= b[0] && *x < b[2] && *y >= b[1] && *y < b[3];' \
        'let inside = *x >= b[0] && *x < b[2] && *y == *y;'
}
