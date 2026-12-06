# M98/T98.12, R-m-widgets-text-4 (tier: build, it compiles the index). R7's
# plant: a caller through `use crate::caret::spans as tint` passing `&[]`,
# which M96's text scan never found (`planted.rs found: False`). The index
# resolves the rename and refuses the empty ends by name.
CHECK='cargo test -q -p fulgurite-source-index --test caret_spans'
EXPECT='planted\.rs:[0-9]+ `paint_sel` passes no line ends to caret::spans: an empty array'
plant() {
    write crates/fulgurite-widgets/src/planted.rs 'use crate::caret::spans as tint;
impl Planted {
    fn paint_sel(&self, cl: &[fulgurite::Cluster], sel: core::ops::Range<usize>, mut f: impl FnMut(f32, f32, u32)) {
        tint(cl, sel, &[], 0, &mut f);
    }
}'
}
