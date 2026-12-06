# M98/T98.12, R-m-widgets-text-4 (tier: build). A caller in a subdirectory
# of the widgets crate's src (the old scan read its top level only), with
# the ends `[].as_slice()`.
CHECK='cargo test -q -p fulgurite-source-index --test caret_spans'
EXPECT='sub/planted\.rs:[0-9]+ `paint_sel` passes no line ends to caret::spans: an empty array'
plant() {
    write crates/fulgurite-widgets/src/sub/planted.rs 'impl Planted {
    fn paint_sel(&self, cl: &[fulgurite::Cluster], sel: core::ops::Range<usize>, mut f: impl FnMut(f32, f32, u32)) {
        crate::caret::spans(cl, sel, [].as_slice(), 0, &mut f);
    }
}'
}
