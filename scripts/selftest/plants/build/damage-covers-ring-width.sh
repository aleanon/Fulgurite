# M99/T99.2 (tier: build). The control's other direction: a node whose
# `focus-ring` is 0 draws no ring, so it must report none; `ring_of`
# answering one anyway is a change reported where nothing was drawn.
CHECK='cargo test -q -p fulgurite-shell --features agent,fonts --test damage_covers a_ring_is_reported_only_when_drawn'
EXPECT='a ring drawn at width 0 was reported as a change'
plant() {
    replace crates/fulgurite/src/ops.rs '    if s.focus_ring == 0 || s.size.w <= 0.0' '    if s.size.w <= 0.0'
}
