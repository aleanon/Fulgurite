# M99/T99.1, R-n-agent-1 (tier: build, it runs the damage gate). The
# journal's container signed by nothing it paints: the elided paint call
# removed, so a container's own border, fill and shadow change no
# signature. T99.0's gate names the step and the kind.
CHECK='cargo test -q -p fulgurite-shell --features agent,fonts --test damage_covers properties_scale_1_c'
EXPECT='\(a\) at scale 1: border-width on card: [0-9]+ of [0-9]+ changed pixels outside the damage'
plant() {
    replace crates/fulgurite-agent/src/journal.rs '        list.set_elide_children(true);
        tree.root.node(i).paint(tree.states, i, list);
        list.set_elide_children(false);' '        list.set_elide_children(true);
        list.set_elide_children(false);'
}
