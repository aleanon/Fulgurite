//! M97/T97.22 (R-k-agent-reload-macros-3): a class name with whitespace in
//! it is refused: `.two words` is two selectors, so no rule can name it.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_class("two words")]
    a: Label,
}

fn main() {}
