//! M97/T97.22's attribute matrix: a class that is neither a name nor `dynamic(..)` is refused.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_class(statik("pos"))]
    a: Label,
}

fn main() {}
