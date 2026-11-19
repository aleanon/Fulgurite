# M92/T92.23 (R-g-feat-9, R-g-api-7): a widget's `observe` back behind a
# feature of its own crate, which the graph leaves off -- the shape every
# widget in fulgurite-widgets had, and the showcase's sidebar got wrong.
# The crate still builds and its widget says nothing.
CHECK='./scripts/check_feature_seam.sh'
EXPECT='a widget is silent in a graph with the core.s a11y on'
plant() {
    replace fixtures/widget-ext/Cargo.toml \
        'omit-node-count = []' \
        'omit-node-count = []
a11y = []'
    replace fixtures/widget-ext/src/lib.rs \
        '    fulgurite::a11y_items! {
        fn observe(' \
        '    #[cfg(feature = "a11y")]
    fulgurite::a11y_items! {
        fn observe('
}
