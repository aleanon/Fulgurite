# M98/T98.14, R-m-gates-4 (tier: build, it runs the matrix). What the
# overlay-readers scan cannot see: a read through an untyped local
# (`let o = ov;`), whose type the index does not know -- and here inside
# `overlaid`, whose `site:` case allows its reads anyway. The Tab rule
# reading the topmost entry of any kind walks out of a modal with a
# passive tip open over it, and the matrix's trap pass (M97/T97.11), which
# the scan is paired with, names it: 16 key cases, first `key Tab .. (Over
# modal, Tip)`.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix trap'
EXPECT='Trap x Ev\(Key\): [0-9]+ failures, first: [a-z]+: key Tab .*\(Over modal, Tip\)'
plant() {
    replace crates/fulgurite/src/pass.rs '    let active = if matches!(ev, Event::Key { key: Key::Tab, down: true }) {
        top_active(state.tree(), st, ov)
    } else {' '    let active = if matches!(ev, Event::Key { key: Key::Tab, down: true }) {
        let o = ov;
        (0..o.len()).rev().next().map(|k| o.entry(k))
    } else {'
}
