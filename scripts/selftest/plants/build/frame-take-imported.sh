# M97/T97.13 (R-k-shell-3), moved to the index by M98/T98.15 (tier: build):
# `take` imported from `core::mem`, resolved through the file's `use`.
CHECK='cargo test -q -p fulgurite-source-index --test frame_take'
EXPECT='hooks\.rs:[0-9]+ `after_dispatch` takes `self \. view_pending` \(mem::take\)'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'in self.view_pending.drain(..) {' 'in take(self.view_pending) {'
    sub crates/fulgurite-shell/src/hooks.rs '^use ' 'use core::mem::take;\nuse '
}
