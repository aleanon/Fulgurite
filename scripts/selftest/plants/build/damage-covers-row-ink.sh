# M99/T99.3, R-n-agent-3 (tier: build, it runs the damage gate). A
# repeater row's damage cut to its band again: a row's shadow past the
# last row, inside the repeater's box and in no row's band, is never
# reported. T99.0's gate's short repeater of `Cell`s shows it.
CHECK='cargo test -q -p fulgurite-shell --features agent,fonts --test damage_covers properties_scale_1_d'
EXPECT='\(a\) at scale 1: box-shadow:offset on Cell: [0-9]+ of [0-9]+ changed pixels outside the damage'
plant() {
    replace crates/fulgurite-agent/src/journal.rs '                        s.rect = union(s.rect, ink);
' ''
    replace crates/fulgurite-agent/src/journal.rs 'rect: union([st.pos.x, y, st.pos.x + st.size.w, y + e], ink), hash' 'rect: [st.pos.x, y, st.pos.x + st.size.w, y + e], hash'
}
