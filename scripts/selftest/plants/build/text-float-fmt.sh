# R11-F1 (M52/T52.2): one `f32::clamp` once linked 26.5 KB of float
# formatting, and nothing counted the symbols -- only the ceiling, which a
# paint-only firmware stays under. The review's `2189c21`: the count must
# fire by name in the cascade-only binary.
#
# Since D15 the ceiling is judged on the `size` profile, and there this
# edit is INVISIBLE: 0 float-formatting symbols and -14 B of .text,
# because the fixture's panic handler ignores its argument and LTO with
# `panic = "abort"` drops every panic message. On `release` it is 18
# symbols and +22,842 B. So the count must fire from the names build
# (scripts/lib/firmware.sh), with the gated .text still under its
# ceiling; a check_text.sh that read names from the gated binary alone
# would leave this plant green.
CHECK='./scripts/check_text.sh'
EXPECT='firmware_cascade: float-fmt symbols [1-9][0-9]* \(bound 0\)'
plant() {
    replace crates/fulgurite/src/desc.rs \
        'w: crate::num::clamp(s.w, self.min_w, self.max_w),' \
        'w: s.w.clamp(self.min_w, self.max_w),'
}
