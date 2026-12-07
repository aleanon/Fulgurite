# M99/T99.3, R-n-agent-3 (tier: build, it runs the damage gate). A node's
# damage taken from its box again, not from what its commands ink, so a
# shadow's spread past the box is never reported. T99.0's gate names the
# step and the kind.
CHECK='cargo test -q -p fulgurite-shell --features agent,fonts --test damage_covers properties_scale_1_c'
EXPECT='\(a\) at scale 1: box-shadow:spread on card: [0-9]+ of [0-9]+ changed pixels outside the damage'
plant() {
    replace crates/fulgurite-agent/src/journal.rs '        meet(self.ink, self.clip)' '        meet(self.rect(), self.clip)'
}
