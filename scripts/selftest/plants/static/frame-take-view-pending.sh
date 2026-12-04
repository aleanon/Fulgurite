# M96/T96.12 (R-j-shell-2): after_dispatch drained view_pending with
# mem::take, freeing its buffer, so every visibility change allocated.
# Restoring the take must be refused by name.
CHECK='./scripts/check_frame_take.sh'
EXPECT='hooks\.rs:[0-9]+ takes `self\.view_pending` and never puts it back'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'in self.view_pending.drain(..) {' 'in core::mem::take(self.view_pending) {'
}
