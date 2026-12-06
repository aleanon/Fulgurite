# M98/T98.11, R-m-core-style-lss-2 (tier: build): a `const` setter in a later `impl Patch` block, which
# check_lss_setters.sh's `pub const fn (\w+)\(mut self` over the first
# `impl Patch {` block never read ("49 setters ... []"). A setter is any
# `pub` by-value method of any `impl Patch` returning `Self` or `Patch`.
CHECK='cargo test -q -p fulgurite-source-index --test lss_setters'
EXPECT='Patch setters with no \.lss declaration: \["letter_spacing"\]'
plant() {
    replace crates/fulgurite/src/style.rs 'impl Patch {
    /// The fields this patch sets' 'impl Patch {
    pub const fn letter_spacing(mut self, v: f32) -> Self {
        self.spacing = Some(v);
        self
    }
    /// The fields this patch sets'
}
