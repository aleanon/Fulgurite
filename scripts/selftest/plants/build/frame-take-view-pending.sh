# M96/T96.12 (R-j-shell-2), moved to the index by M98/T98.15 (tier:
# build): after_dispatch drained view_pending with mem::take, freeing its
# buffer, so every visibility change allocated.
CHECK='cargo test -q -p fulgurite-source-index --test frame_take'
EXPECT='hooks\.rs:[0-9]+ `after_dispatch` takes `self \. view_pending` \(mem::take\)'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'in self.view_pending.drain(..) {' 'in core::mem::take(self.view_pending) {'
}
