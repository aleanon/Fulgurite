# M98/T98.19, R-m-widgets-other-4 (tier: build, it compiles the widgets'
# tests). A veil that keeps its `set_label` and never publishes it: the
# role column reads the emitted tree, so the three dialogs read unnamed.
CHECK='cargo test -q -p fulgurite-widgets --features a11y --test a11y_roles every_role_that_requires_a_name_carries_one'
EXPECT='node [0-9]+ \(Some\("Modal"\)\): role Dialog, and no name'
plant() {
    replace crates/fulgurite-widgets/src/veil.rs \
        'node.set_value(if self.open { "open" } else { "closed" });
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }' \
        'node.set_value(if self.open { "open" } else { "closed" });'
}
