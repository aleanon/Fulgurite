# M96/T96.12 (R-j-shell-2), moved to the index by M98/T98.15 (tier: build):
# the family is found, not listed. A new take of a kept buffer, elsewhere
# in the frame path, neither put back nor explained.
CHECK='cargo test -q -p fulgurite-source-index --test frame_take'
EXPECT='hooks\.rs:[0-9]+ `[a-z_]+` takes `self \. view_pending` \(mem::take\)'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'if core::mem::take(&mut self.refill) {' 'for _x in core::mem::take(self.view_pending) {}
        if core::mem::take(&mut self.refill) {'
}
