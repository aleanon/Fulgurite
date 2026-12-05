//! M97/T97.22's attribute matrix: an empty `#[widget()]` names no container mode and is refused.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget()]
struct Ui {
    
    a: Label,
}

fn main() {}
