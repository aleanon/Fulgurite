//! M97/T97.22's attribute matrix: an empty `#[widget_class()]` names no class and is refused, not ignored.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_class()]
    a: Label,
}

fn main() {}
