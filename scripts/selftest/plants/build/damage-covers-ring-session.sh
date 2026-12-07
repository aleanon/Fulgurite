# M99/T99.2, R-n-agent-2 (tier: build, it runs the damage gate). The
# session hands the journal no ring, so a Tab that moves the host's focus
# ring reports nothing over it. T99.0's chain names the step.
CHECK='cargo test -q -p fulgurite-shell --features agent,fonts --test damage_covers chain_scale_1'
EXPECT='\(b\)/\(c\) chain at scale 1: Key:Tab:chain on Ui: [0-9]+ of [0-9]+ changed pixels outside the damage'
plant() {
    replace crates/fulgurite-shell/src/session.rs 'let ring = fulgurite::driver::focus_ring_of::<A>(h.app.tree(), &h.input, &h.states, &h.driver.overlays, h.palette());' 'let ring: Option<fulgurite::driver::FocusRing> = None;'
}
