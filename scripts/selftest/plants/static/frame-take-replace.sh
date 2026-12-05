# M97/T97.13 (R-k-shell-3): R-j-shell-2's defect -- view_pending moved out
# and freed on each frame a visibility change crossed -- written as
# `core::mem::replace(self.view_pending, Vec::new())`, a spelling the M96 scan (`mem::take` alone) passed.
# Refused by name.
CHECK='./scripts/check_frame_take.sh'
EXPECT='hooks\.rs:[0-9]+ takes `self\.view_pending` and never puts it back \(mem::replace\)'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'in self.view_pending.drain(..) {' 'in core::mem::replace(self.view_pending, Vec::new()) {'
}
