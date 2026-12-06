# M98/T98.15 (tier: build). The arms are held to core's EventKind::ALL: an
# arm that stops delivering its kind leaves that kind with none, named.
CHECK='cargo test -q -p fulgurite-shell --test alloc_gate every_event_variant'
EXPECT='event kinds with no alloc arm: \[Touch\]'
plant() {
    replace crates/fulgurite-shell/tests/alloc_gate.rs 'kind: Some(fulgurite::event::EventKind::Touch),' 'kind: None,'
}
