// R7 §3 A: an impl written with its trait's path qualified.
impl<W: Widget> fulgurite::widget::Node for Qualified<W> {
    fn layout(&mut self) {}
}
