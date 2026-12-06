# M98/T98.3, R-m-close-2 (tier: build, it runs the matrix). The ×'s box
# the 20 px column alone again, while `hit` answers the × across the
# right padding: the × pressed at its own right edge and dragged 8 px
# past its box lands in the padding, and the release there closes.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix drag_off'
EXPECT='DragOff x Ev\(PointerUp\): [0-9]+ failures, first: .*toast-close # \(node [0-9]+, pressed at node [0-9]+, Horizontal drag .* over toast-close\)'
plant() {
    replace crates/fulgurite-widgets/src/surface.rs \
        'Size { w: Self::CLOSE_W + self.pad_right, h: s.h }' \
        'Size { w: Self::CLOSE_W, h: s.h }'
}
