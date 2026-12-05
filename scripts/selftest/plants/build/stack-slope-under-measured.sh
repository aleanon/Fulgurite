# M97/T97.16 (R-k-embedded-docs-goals-1, -3; the owner's Q3): the model's
# slope was 272 B a level while a cold frame grew 304, which the intercept
# hid at the depths M52's sweep reached. check_stack.sh fits each series'
# slope over depths 3-16; the slope set back to 272 must be named by the
# fit, not only by the deep lines it puts over their model.
CHECK='./scripts/check_stack.sh'
EXPECT='slope: cold frame: fitted [0-9.]+ B a level over depths 3-16, largest step [0-9]+ B, model slope 272 B -- the measured slope exceeds'
plant() {
    replace crates/fulgurite/src/desc.rs 'pub const STACK_BYTES_PER_LEVEL: usize = 304;' 'pub const STACK_BYTES_PER_LEVEL: usize = 272;'
}
