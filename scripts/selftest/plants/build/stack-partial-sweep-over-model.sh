# M95/T95.19 (the owner's Q10): the partial path's model has a slope of
# its own, judged at depths 3-16 (M97/T97.16) by fwq_deep's "partial sweep" lines. A
# 512 B local in `embedded::update_tree` (the generic copy fwq_deep runs)
# must be named against the partial model at some depth.
CHECK='./scripts/check_stack.sh'
EXPECT='partial sweep [A-Za-z]+ children [0-9]+ depth [0-9]+ (label change|caret toggle) used [0-9]+ B, above the partial-path model'
plant() {
    replace fixtures/embedded/src/lib.rs \
        '    pass::layout_with(ui, &mut cx, sty, st, VIEW);
    inv.clear();' \
        '    pass::layout_with(ui, &mut cx, sty, st, VIEW);
    // PLANTED: a 512 B local on the generic partial path.
    let pad = core::hint::black_box([0u8; 512]);
    core::hint::black_box(&pad);
    inv.clear();'
}
