# M98/T98.0, R-m-critic-2 (tier: build, it needs a compile). A kind
# appended to core's list is in `ActionKind::ALL` by construction (one
# macro writes both), and the matrix's `act_row` is an exhaustive match
# on the kind with no wildcard, so the matrix cannot compile until the
# new kind's row says, rule by rule, what it is.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix --no-run'
EXPECT='error\[E0004\]: non-exhaustive patterns: `ActionKind::Planted` not covered'
plant() {
    replace crates/fulgurite/src/event.rs \
        '        ContextMenu,
        ScrollPage,
    }' \
        '        ContextMenu,
        ScrollPage,
        Planted,
    }'
}
