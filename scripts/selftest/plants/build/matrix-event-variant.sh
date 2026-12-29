# M98/T98.0, R-m-critic-2 (tier: build, it needs a compile). A variant
# added to `Event`, with the arms the two exhaustive matches that predate
# the kinds ask for, compiled the matrix green: its rows were a hand list
# and a match outside core needs a wildcard. Now core's `Event::kind()`
# is exhaustive, so the variant cannot compile until it has a kind.
CHECK='cargo check -q -p fulgurite'
EXPECT='Event::Navigate \{ \.\. \} => EventKind::Navigate,'
plant() {
    replace crates/fulgurite/src/event.rs \
        '    Navigate { forward: bool },
}' \
        '    Navigate { forward: bool },
    /// PLANTED: a new event, with no kind.
    Planted,
}'
    replace crates/fulgurite/src/event.rs \
        '            | Event::Navigate { .. } => false,' \
        '            | Event::Navigate { .. }
            | Event::Planted => false,'
    replace crates/fulgurite/src/event.rs \
        '            | Event::Navigate { .. } => None,' \
        '            | Event::Navigate { .. }
            | Event::Planted => None,'
}
