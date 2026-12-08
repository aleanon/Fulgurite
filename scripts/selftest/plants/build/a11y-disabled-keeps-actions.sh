# M99/T99.8, R-n-shell-3 (tier: build). A disabled node keeps the actions
# its widget's `observe` added, though dispatch refuses every one of them:
# `inherit_disabled` cleared only its descendants' (and only Focus until
# M99). With the node's own clearing deleted, a button disabled by its
# own rule under an enabled row still offers Click, by name.
CHECK='cargo test -q -p fulgurite-shell --features a11y --test disabled a_disabled_control_advertises_no_action'
EXPECT='a disabled #press advertises \[Click\]'
plant() {
    replace crates/fulgurite/src/observe.rs '    for &k in &stack {
        nodes[k].1.clear_actions();
    }' ''
}
