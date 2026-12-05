//! M97/T97.22's attribute matrix: `#[widget_id]` takes a string literal, not a key.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_id(name = "save")]
    a: Label,
}

fn main() {}
