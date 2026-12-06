# M98/T98.9, R-m-gates-7 (tier: build). R7's plant: a new wrapper that
# lays its child out by UFCS, in a file no `mod` declares, left the old
# scan at "containers 31". It takes a widget slot, and must be named for
# want of a forwards case (its missing catalogue row is catalogue_rows'
# business).
CHECK='cargo test -q -p fulgurite-source-index --test containers'
EXPECT='`PlantedFrame` takes a widget slot and has no `forwards: PlantedFrame` case'
plant() {
    write crates/fulgurite-widgets/src/planted_frame.rs 'pub struct PlantedFrame<W: Widget> {
    inner: W,
}

impl<W: Widget> Node for PlantedFrame<W> {
    fn layout(&mut self, cx: &mut LayoutCx, limits: Constraints, style: &[Style], st: &mut [NodeState], i: usize) -> Size {
        fulgurite::widget::Node::layout(&mut self.inner, cx, limits, style, st, i + 1)
    }
}'
}
