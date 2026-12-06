# M98/T98.15, R-m-platform-4 (tier: build, it compiles the index). R7's
# `mem::swap(pending, &mut Vec::new())`: the kept buffer leaves for a fresh
# one, which check_frame_take.sh did not know as a take.
CHECK='cargo test -q -p fulgurite-source-index --test frame_take'
EXPECT='hooks\.rs:[0-9]+ `after_dispatch` takes `self \. view_pending` \(mem::swap\) and never puts back'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'in self.view_pending.drain(..) {' 'in { let mut out = Vec::new(); core::mem::swap(self.view_pending, &mut out); out } {'
}
