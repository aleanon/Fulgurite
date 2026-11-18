# D15 (docs/plan-goal-fixes-d06e7bec.md §4, 2026-11-18): the ceiling is
# 46 KB on the `size` profile and is compared with the GATED binary's
# `.text`. Until this plant the ceiling comparison itself had only ever
# been shown by lowering the bound (FULGURITE_TEXT_CEILING), which cannot
# say the bytes compared are the linked firmware's. 2,048 statements the
# optimiser cannot fold (each reads a `black_box` and the exported SINK)
# grow the interactive firmware by 16,458 B, to 53,450 B, under fat LTO,
# where a kept static or an unused function would have been dropped. The
# other three binaries do not contain the edit, so the red names
# `firmware_interactive` and no other.
CHECK='./scripts/check_text.sh'
EXPECT='firmware_interactive: \.text is [0-9]+ B, over the 47104 B ceiling by [0-9]+ B'
plant() {
    replace fixtures/embedded/src/bin/firmware_interactive.rs \
        '    SINK.store(folded, Ordering::Relaxed);' \
        '    let mut folded = folded;
    macro_rules! b0 { () => { folded = core::hint::black_box(folded).wrapping_mul(0x9E37_79B1).rotate_left(5) ^ SINK.load(Ordering::Relaxed); }; }
    macro_rules! b2 { () => { b0!(); b0!(); b0!(); b0!(); }; }
    macro_rules! b4 { () => { b2!(); b2!(); b2!(); b2!(); }; }
    macro_rules! b6 { () => { b4!(); b4!(); b4!(); b4!(); }; }
    macro_rules! b8 { () => { b6!(); b6!(); b6!(); b6!(); }; }
    macro_rules! b10 { () => { b8!(); b8!(); b8!(); b8!(); }; }
    b10!();
    b10!();
    SINK.store(folded, Ordering::Relaxed);'
}
