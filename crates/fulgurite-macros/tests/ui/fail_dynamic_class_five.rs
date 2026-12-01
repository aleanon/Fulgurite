//! M64/T64.8: a field declares at most four dynamic classes, the bits
//! `StateSet::DYNAMIC` has.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_class(dynamic("a", "b", "c"), dynamic("d", "e"))]
    a: Label,
}

fn main() {}
