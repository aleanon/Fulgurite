# M96/T96.12 (R-j-shell-2): the family is found, not listed. A new take of a
# kept buffer in the frame path, neither put back nor explained, must be
# named.
CHECK='./scripts/check_frame_take.sh'
EXPECT='driver\.rs:[0-9]+ takes `self\.planted` and never puts it back'
plant() {
    replace crates/fulgurite/src/driver.rs 'if core::mem::take(&mut self.rehover)' 'for _x in core::mem::take(&mut self.planted) {}
        if core::mem::take(&mut self.rehover)'
}
