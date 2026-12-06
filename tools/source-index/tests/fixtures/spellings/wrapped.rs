// R7 §3 A: an impl header rustfmt wrapped onto two lines.
impl<const N: usize, W: Widget + Default, S: TextStorage>
    Node for Wrapped<N, W, S>
where
    W: Clone,
{
    fn layout(&mut self) {}
}
