# M98/T98.24 (R-m-embedded-docs-goals-1, -2): a frame that grew on the
# sibling-bearing level only. A 64 B local in a derived row's or column's
# layout, kept where the level has more than one child and folded away
# where it has one, so the single-child column -- the one shape M97's
# sweep nested -- measures what it did, and only a sweep over levels with
# siblings can see it. check_stack.sh judges each shape's series against
# its own model and must name a sibling-bearing one.
# M99/R-n-close-3: the array is made inside the branch. Made before it, as
# it was, a single-child level kept it too (fitted 302.4 -> 366.4 B a
# level), so M97's single-child sweep alone saw the plant.
CHECK='./scripts/check_stack.sh'
# M99/T99.24 (R-n-close-2): the EXPECT names the failing wording only.
# Its `fitted [0-9.]+ B a level` alternative matched the line check_stack.sh
# prints for every series, green or red.
EXPECT='sweep: cold frame, (column|row) with ([2-9]|1[0-9]) children: (depth [0-9]+ used [0-9]+ B, above the model|fitted [0-9.]+ B a level.* -- raise the term)'
plant() {
    replace crates/fulgurite-macros/src/lib.rs \
        '                    let axis = #axis_expr;
                    let inner = inner_limits(limits, me.padding);' \
        '                    let axis = #axis_expr;
                    // PLANTED: 64 B more on a level with siblings only.
                    if #stack_children > 1 {
                        let pad = ::core::hint::black_box([0u8; 64]);
                        ::core::hint::black_box(&pad);
                    }
                    let inner = inner_limits(limits, me.padding);'
}
