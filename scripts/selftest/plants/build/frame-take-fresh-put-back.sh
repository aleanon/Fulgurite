# M98/T98.15, R-m-gates-5 (tier: build). R7's put-back of a fresh value:
# the script counted any assignment to the place as "put back", and a
# fresh `Vec` frees the taken one all the same. Only the binding the
# take produced is a put-back.
CHECK='cargo test -q -p fulgurite-source-index --test frame_take'
EXPECT='hooks\.rs:[0-9]+ `after_dispatch` takes `self \. view_pending` \(mem::take\) and never puts back'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'in self.view_pending.drain(..) {' 'in { let taken = core::mem::take(self.view_pending); *self.view_pending = Vec::new(); taken } {'
}
