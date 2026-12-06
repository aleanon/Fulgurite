# M98/T98.15, R-m-gates-5 (tier: build, it runs the alloc gate). A
# take-and-free on PointerCancel's own path, which T97.13's arms never
# delivered: a buffer allocated and dropped as the press is released. The
# per-kind arm for PointerCancel names it, under both strategies.
CHECK='cargo test -q -p fulgurite-shell --test alloc_gate every_event_variant'
EXPECT='boundaries: PointerCancel: allocs [1-9][0-9]* frees [1-9]'
plant() {
    replace crates/fulgurite/src/pass.rs '    if let Event::PointerCancel { x, y } = *ev {
        release_press(st, &mut input.pressed, &mut input.state_writes);' '    if let Event::PointerCancel { x, y } = *ev {
        core::hint::black_box(alloc::vec::Vec::<u8>::with_capacity(8));
        release_press(st, &mut input.pressed, &mut input.state_writes);'
}
