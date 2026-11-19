//! M92/T92.25 (R-g-trait-13): `crate =` takes a path, not serde's string.
use fulgurite::StaticTree;
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, crate = "fulgurite")]
struct Ui {
    a: Label,
}

fn main() {}
