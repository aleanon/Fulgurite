# M100/T100.17, R-o-gates-5 (tier: build, it runs the damage gate). An
# event kind decided into an existing group and never sent: `Hover`
# mapped to the pointer steps, which send no `Hover`. Family (b)'s floor
# names the kind, so a kind is sent, not only decided.
CHECK='cargo test -q -p fulgurite-shell --features agent,fonts --test damage_covers events_scale_1_a'
EXPECT='\(b\) chunk 0 at scale 1: Hover is decided into `pointer` and no step sent one'
plant() {
    replace crates/fulgurite-shell/tests/damage_covers.rs \
        '        E::Hover => Err("synthesised by dispatch from a PointerMove, which the pointer steps send"),' \
        '        E::Hover => Ok("pointer"),'
}
