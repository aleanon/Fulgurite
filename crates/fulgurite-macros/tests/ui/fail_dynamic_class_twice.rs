//! M64/T64.8: a class declared twice on one field, dynamic or not, is
//! refused: the second would be a slot no one could tell from the first.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_class("value", dynamic("value"))]
    a: Label,
}

fn main() {}
