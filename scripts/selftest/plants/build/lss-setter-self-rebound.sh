# M98/T98.11, R-m-core-style-lss-2 (tier: build): a setter that rebinds `self` instead of taking `mut self`, returning `Patch`, which
# check_lss_setters.sh's `pub const fn (\w+)\(mut self` over the first
# `impl Patch {` block never read ("49 setters ... []"). A setter is any
# `pub` by-value method of any `impl Patch` returning `Self` or `Patch`.
CHECK='cargo test -q -p fulgurite-source-index --test lss_setters'
EXPECT='Patch setters with no \.lss declaration: \["tab_gap"\]'
plant() {
    replace crates/fulgurite/src/style.rs 'impl Patch {
    /// The fields this patch sets' 'impl Patch {
    pub const fn tab_gap(self, v: f32) -> Patch {
        let mut p = self;
        p.spacing = Some(v);
        p
    }
    /// The fields this patch sets'
}
