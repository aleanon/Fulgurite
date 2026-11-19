# M92/T92.99 (R-g-close-30): a wrapper that publishes the slice it cut off
# its padded array keeps the whole array in any binary that reads it
# (12,600 B at a tree's root before M92/T92.91). `Glass` is the plant
# because no firmware links it: `scripts/wrapper_tables.sh` stays green
# with this edit, which is the gap the check closes.
CHECK='./scripts/check_fitted_tables.sh'
EXPECT='padded table published: crates/fulgurite-widgets/src/glass.rs:[0-9]+: `SLICE`'
plant() {
    replace crates/fulgurite-widgets/src/glass.rs \
        'pub const SLICE: &'"'"'static [NodeDesc] = fulgurite::widget::Fitted::<Self>::NODES;' \
        'pub const SLICE: &'"'"'static [NodeDesc] = Self::ARRAY.split_at(1 + W::NODE_COUNT).0;'
}
