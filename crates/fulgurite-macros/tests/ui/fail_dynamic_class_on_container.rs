//! M64/T64.8 (`docs/plan-lss-parity.md`): `dynamic(..)` on a derived
//! container that names no field to keep its bits is refused. Since
//! M104/T104.6 a container may name one, `#[widget(classes = field)]`
//! (`fail_classes_field_missing.rs`, `tests/repeat_classes.rs` in the
//! shell); without it the declaration goes on a field whose widget
//! carries the bits.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column)]
#[widget_class("card", dynamic("open"))]
struct Card {
    a: Label,
}

fn main() {}
