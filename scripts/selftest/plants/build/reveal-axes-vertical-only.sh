# M99/T99.5, R-n-agent-5 (tier: build, it runs the reveal sweep). The
# agent hands the reveal only the node's vertical extent, its horizontal
# collapsed to the window's left edge: a horizontal scroller sees the rect
# in view and never moves. The sweep names the member and its axis.
CHECK='cargo test -q -p fulgurite-shell --features agent,session --test reveal_axes'
EXPECT='fixture: node [0-9]+ in [0-9]+ \(horizontal\): .*"reachable":false'
plant() {
    replace crates/fulgurite-agent/src/lib.rs '                        (Some(i), _) => (i, None),' '                        (Some(i), _) => (i, Some({ let b = entry_rect(&tree, e); [0.0, b[1], 0.0, b[3]] })),'
}
