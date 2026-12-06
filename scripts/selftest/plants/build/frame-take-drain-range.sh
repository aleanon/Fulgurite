# M98/T98.15, R-m-platform-4 (tier: build). R7's `drain(0..).collect()`:
# the script knew only `drain(..)`.
CHECK='cargo test -q -p fulgurite-source-index --test frame_take'
EXPECT='hooks\.rs:[0-9]+ `after_dispatch` takes `self \. view_pending` \(drain\(\.\.\)\.collect\(\)\)'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'in self.view_pending.drain(..) {' 'in self.view_pending.drain(0..).collect::<Vec<_>>() {'
}
