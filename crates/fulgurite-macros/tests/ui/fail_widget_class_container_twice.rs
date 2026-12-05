//! M97/T97.22 (R-k-agent-reload-macros-3's sibling): a container's own
//! class declared twice is refused, as a field's is; it was kept twice.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column)]
#[widget_class("card", "card")]
struct Ui {
    a: Label,
}

fn main() {}
