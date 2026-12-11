# M100/T100.18 (R-o-embedded-docs-goals-1): `Option<W>` declared `W::STACK`,
# 0 B a level of its own, and a column holding its child as `Some` grew
# 400 B a level against the column's 360. fwq sweeps that series since
# T100.18; reverting `Option`'s term must be named by the series' fit.
CHECK='./scripts/check_stack.sh'
EXPECT='sweep: cold frame, Option with 3 children: fitted [0-9.]+ B a level over depths 3-16, largest step [0-9]+ B, model slope 360 B'
plant() {
    replace crates/fulgurite/src/hatch.rs 'const STACK: usize = crate::desc::OPTION_STACK_BYTES + W::STACK;' 'const STACK: usize = W::STACK;'
}
