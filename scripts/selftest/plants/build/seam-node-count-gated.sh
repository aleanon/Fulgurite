# M92/T92.23 (R-g-feat-4): `Node::node_count` back behind the core's
# `observe`, as it was. A hand-written impl that omits `node_count!()`
# then builds in a default graph and fails only where something turned
# the agent on, which is the feature reshaping the trait.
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
}
