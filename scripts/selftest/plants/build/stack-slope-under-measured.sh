# M97/T97.16 (R-k-embedded-docs-goals-1, -3; the owner's Q3): the model's
# slope was 272 B a level while a cold frame grew 304, which the intercept
# hid at the depths M52's sweep reached. check_stack.sh fits each series'
# slope over depths 3-16; a slope the model understates must be named by
# the fit, not only by the deep lines it puts over their model. Since
# M98/T98.24 (R-m-embedded-docs-goals-2) a level's slope is its shape's
# terms, so the plant understates a row's and column's per-child term,
# 24 -> 8 B: the sixteen-child column, which grows 619 B a level, is
# priced at 416.
CHECK='./scripts/check_stack.sh'
EXPECT='sweep: cold frame, column with 16 children: fitted [0-9.]+ B a level over depths 3-16, largest step [0-9]+ B, model slope 416 B'
plant() {
    replace crates/fulgurite/src/desc.rs 'pub const LINE_CHILD_STACK_BYTES: usize = 24;' 'pub const LINE_CHILD_STACK_BYTES: usize = 8;'
}
