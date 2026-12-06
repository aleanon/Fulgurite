# M98/T98.1, the plan's B3 (tier: build, it runs the matrix). The span
# computed as the first draft had it: `top_active`, and the trap only if
# that overlay is modal. A menu open inside the dialog is the topmost
# non-passive overlay and is not modal, so the trap is off while it shows:
# red only in the matrix's menu pass.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix trap'
EXPECT='Trap x [A-Za-z(]+\): [0-9]+ failures, first: .*\((Over|Inner) modal, Menu\)'
plant() {
    replace crates/fulgurite/src/pass.rs \
        '    (0..ov.len())
        .rev()
        .map(|k| ov.entry(k))
        .find(|&at| overlay_node(state.tree(), st, at).is_some_and(|(n, _, _)| n.is_modal()))
        .map(|at| crate::style::subtree_range(table, at.node as usize))' \
        '    top_active(state.tree(), st, ov)
        .filter(|&at| overlay_node(state.tree(), st, at).is_some_and(|(n, _, _)| n.is_modal()))
        .map(|at| crate::style::subtree_range(table, at.node as usize))'
}
