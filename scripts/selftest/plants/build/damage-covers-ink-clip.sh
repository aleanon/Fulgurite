# M99/T99.3 (tier: build, it runs the damage gate). A node's ink taken
# without the clips it pushes around its own commands: a long repeater,
# which materialises rows past its box and clips them, reports its whole
# window when its own paint changes (the live widget drive read a dragged
# DataGrid's thumb at 8.06x its box). T99.0's over-report control.
CHECK='cargo test -q -p fulgurite-shell --features agent,fonts --test damage_covers a_scrolled_repeater_damages_only_its_box'
EXPECT='a scrolled repeater reported [0-9.]+ px² of damage outside its own box'
plant() {
    replace crates/fulgurite-agent/src/journal.rs '                    let r = if depth == 0 { r } else { meet(r, stack[(depth - 1).min(7)]) };' '                    let r = r;'
}
