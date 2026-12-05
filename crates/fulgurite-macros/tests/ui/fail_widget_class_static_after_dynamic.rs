//! M97/T97.22 (R-k-agent-reload-macros-3): a static class after a dynamic
//! one of the same name is refused, as the reverse order already was: the
//! static copy always matches, so the toggle would do nothing.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_class(dynamic("pos"), "pos")]
    a: Label,
}

fn main() {}
