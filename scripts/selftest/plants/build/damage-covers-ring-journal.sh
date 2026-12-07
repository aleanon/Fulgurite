# M99/T99.2, R-n-agent-2 (tier: build, it runs the damage gate). The
# journal handed the ring and recording no change of it.
CHECK='cargo test -q -p fulgurite-shell --features agent,fonts --test damage_covers chain_scale_1'
EXPECT='\(b\)/\(c\) chain at scale 1: Key:Tab:chain on Ui: [0-9]+ of [0-9]+ changed pixels outside the damage'
plant() {
    replace crates/fulgurite-agent/src/journal.rs '        if ring != self.ring {' '        if false && ring != self.ring {'
}
