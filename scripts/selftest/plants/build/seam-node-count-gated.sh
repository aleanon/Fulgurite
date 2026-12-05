# M92/T92.23 (R-g-feat-4): `Node::node_count` back behind the core's
# `observe`, as it was. A hand-written impl that omits `node_count!()`
# then builds in a default graph and fails only where something turned
# the agent on, which is the feature reshaping the trait.
#
# Every impl that writes the method by hand rather than through the macro
# is gated too, as it would have been then: M97/T97.7's `ToastClose` is a
# part node and not a `Widget`, so it has no `NODE_COUNT` for the macro to
# read, and left ungated it failed this plant with E0407 before the check
# could name the omission (`just ci fdc8f049`, R-k-close-13).
CHECK='./scripts/check_feature_seam.sh'
EXPECT='an impl Node without node_count!\(\) built without fulgurite/observe'
plant() {
    replace crates/fulgurite/src/widget.rs \
        '    fn node_count(&self) -> usize;' \
        '    #[cfg(feature = "observe")]
    fn node_count(&self) -> usize;'
    replace crates/fulgurite/src/ops.rs \
        '        fn node_count(&self) -> usize {
            <Self as $crate::widget::Widget>::NODE_COUNT
        }' \
        '        $crate::observe_items! {
            fn node_count(&self) -> usize {
                <Self as $crate::widget::Widget>::NODE_COUNT
            }
        }'
    replace crates/fulgurite-widgets/src/surface.rs \
        '    fn node_count(&self) -> usize {
        1
    }' \
        '    fulgurite::observe_items! {
    fn node_count(&self) -> usize {
        1
    }
    }'
}
