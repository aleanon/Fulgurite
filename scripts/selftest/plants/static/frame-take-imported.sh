# M97/T97.13 (R-k-shell-3): R-j-shell-2's take, with `take` imported from
# `core::mem` and called bare, a spelling the M96 scan passed. Refused by
# name.
CHECK='./scripts/check_frame_take.sh'
EXPECT='hooks\.rs:[0-9]+ takes `self\.view_pending` and never puts it back \(take \(imported\)\)'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'in self.view_pending.drain(..) {' 'in take(self.view_pending) {'
    sub crates/fulgurite-shell/src/hooks.rs '^use ' 'use core::mem::take;\nuse '
}
