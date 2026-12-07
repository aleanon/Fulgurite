# M98/T98.21, R-m-widgets-other-5 (tier: build, it compiles the widgets'
# tests). A toast that answers its x with the x's node and a `local`
# measured from the toast's origin, as before the fix: the hit column
# finds the answer framed at the wrong node.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix -- --exact hit'
EXPECT='over toast #Toast answered toast-close # .*local \([0-9.]+, [0-9.]+\), its own frame says'
plant() {
    replace crates/fulgurite-widgets/src/surface.rs \
        'let local = Point { x: x - st[node].pos.x, y: y - st[node].pos.y };' \
        'let local = Point { x: x - st[i].pos.x, y: y - st[i].pos.y };'
}
