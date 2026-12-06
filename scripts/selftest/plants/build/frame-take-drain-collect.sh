# M97/T97.13 (R-k-shell-3), moved to the index by M98/T98.15 (tier: build).
CHECK='cargo test -q -p fulgurite-source-index --test frame_take'
EXPECT='hooks\.rs:[0-9]+ `after_dispatch` takes `self \. view_pending` \(drain\(\.\.\)\.collect\(\)\)'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'in self.view_pending.drain(..) {' 'in self.view_pending.drain(..).collect::<Vec<_>>() {'
}
