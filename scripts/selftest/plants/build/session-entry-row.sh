# M98/T98.4, R-m-shell-1 (tier: build, it needs a compile). A name added to
# the session's entry list is a variant of `SessionEntry` by construction
# (one macro writes the enum from the list), and the event matrix's
# `entry_rows` is an exhaustive match with no wildcard: the matrix does not
# compile until the entry drives a host row or says why it does not.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix --no-run'
EXPECT='error\[E0004\]: non-exhaustive patterns: `SessionEntry::planted` not covered'
plant() {
    replace crates/fulgurite-shell/tests/support/session_entries.rs \
        '                start_carried [mut] () -> ();' \
        '                start_carried [mut] () -> ();
                planted [ref] () -> bool;'
}
