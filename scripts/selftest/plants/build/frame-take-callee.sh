# M98/T98.15 (tier: build): a `&mut` buffer handed to a workspace function
# that takes its parameter is a take, found by scanning the callee's body.
CHECK='cargo test -q -p fulgurite-source-index --test frame_take'
EXPECT='hooks\.rs:[0-9]+ `after_dispatch` hands `self \. view_pending` to `planted_flush`, which takes it: .*`planted_flush` \(mem::take\)'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'in self.view_pending.drain(..) {' 'in planted_flush(&mut *self.view_pending) {'
    append crates/fulgurite-shell/src/hooks.rs 'fn planted_flush(v: &mut Vec<(u32, bool)>) -> Vec<(u32, bool)> {
    core::mem::take(v)
}'
}
