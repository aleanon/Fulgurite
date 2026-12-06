// R7 §3 A: a child laid out by UFCS, and by `.layout (`.
impl<W: Widget> Node for Frame2<W> {
    fn layout(&mut self, cx: &mut LayoutCx, limits: Constraints, style: &[Style], st: &mut [NodeState], i: usize) -> Size {
        fulgurite::widget::Node::layout(&mut self.inner, cx, limits, style, st, i + 1)
    }
}

impl<W: Widget> Node for Frame3<W> {
    fn layout(&mut self, cx: &mut LayoutCx, limits: Constraints, style: &[Style], st: &mut [NodeState], i: usize) -> Size {
        self.inner.layout (cx, limits, style, st, i + 1)
    }
}
