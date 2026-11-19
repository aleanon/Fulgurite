# M92/T92.99 (R-g-close-30): a wrapper that implements `Padded` and then
# publishes something other than `Fitted`'s tables -- here the trait's own
# padded slice, by name -- is the same defect in a form the first rule
# cannot see: no `split_at` sits outside the `Padded` impl.
CHECK='./scripts/check_fitted_tables.sh'
EXPECT='padded table unread: crates/fulgurite-widgets/src/scroll.rs: 1 `Padded` impls and 0 `Fitted::<..>::SEEDS` reads'
plant() {
    replace crates/fulgurite-widgets/src/scroll.rs \
        'pub const SEED_SLICE: &'"'"'static [Seed] = fulgurite::widget::Fitted::<Self>::SEEDS;' \
        'pub const SEED_SLICE: &'"'"'static [Seed] = <Self as fulgurite::widget::Padded>::SEEDS;'
}
