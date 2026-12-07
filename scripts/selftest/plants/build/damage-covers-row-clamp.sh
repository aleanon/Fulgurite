# M99/T99.3 (tier: build, it runs the damage gate). A repeater's changed
# rows cut by its new ink rather than by its box: a row that stopped
# drawing is cut to nothing where it used to be. The defect T99.3's own
# first build had, caught by the gate's short repeater (plan §7).
CHECK='cargo test -q -p fulgurite-shell --features agent,fonts --test damage_covers properties_scale_1_c'
EXPECT='\(a\) at scale 1: box-shadow:spread on Cell: [0-9]+ of [0-9]+ changed pixels outside the damage'
plant() {
    replace crates/fulgurite-agent/src/journal.rs '                put(meet(*r, union(c.old.shown(), c.new.shown())));' '                put(meet(*r, c.new.ink()));'
}
