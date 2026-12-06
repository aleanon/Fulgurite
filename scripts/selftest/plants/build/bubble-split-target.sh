# M98/T98.2 (tier: build, it runs the matrix). `SplitPane` without its
# target guard (M57/A4): a value action aimed at what a pane holds, which
# declines it, bubbles to the split and moves its divider. A receiver
# written the way `Collapsible`'s disclosure arms were before T98.2.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix bubble'
EXPECT='Bubble x Act\((Increment|Decrement|SetValue)[^)]*\): [0-9]+ failures, first: .* was taken by its ancestor splitpane'
plant() {
    replace crates/fulgurite-widgets/src/split.rs \
        '        if cx.target != cx.node {
            return false;
        }
        let span = (self.length - Self::BAR).max(1.0);' \
        '        let span = (self.length - Self::BAR).max(1.0);'
}
