# M98/T98.12, R-m-widgets-text-4 (tier: build). A bare `spans(..)` after
# `use crate::caret::spans`, with the empty slice spelled `&[][..]`: the
# old scan matched the text `caret::spans(` and the argument text `&[]`.
CHECK='cargo test -q -p fulgurite-source-index --test caret_spans'
EXPECT='planted\.rs:[0-9]+ `paint_sel` passes no line ends to caret::spans: an empty array'
plant() {
    write crates/fulgurite-widgets/src/planted.rs 'use crate::caret::spans;
impl Planted {
    fn paint_sel(&self, cl: &[fulgurite::Cluster], sel: core::ops::Range<usize>, mut f: impl FnMut(f32, f32, u32)) {
        spans(cl, sel, &[][..], 0, &mut f);
    }
}'
}
