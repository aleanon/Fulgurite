//! M97/T97.22 (R-k-agent-reload-macros-3): an empty class name is refused,
//! as an empty `#[widget_id("")]` is: no selector can name it.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_class("")]
    a: Label,
}

fn main() {}
