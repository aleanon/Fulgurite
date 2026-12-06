// R7 §3 A: a call through a `use` rename, and a renamed trait.
use crate::caret::spans as tint;
use fulgurite::widget::Node as N;

impl N for Renamed {}

fn paint_line(cl: &Line, sel: &Sel, f: &mut Painter) {
    tint(cl, sel, &[], 0, f);
}
