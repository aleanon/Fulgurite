//! M64/T64.8 (`docs/plan-lss-parity.md`): `dynamic(..)` on a derived
//! container is refused. The derive adds no field, so a container has
//! nowhere to keep the bits; the declaration goes on a field whose widget
//! carries them.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column)]
#[widget_class("card", dynamic("open"))]
struct Card {
    a: Label,
}

fn main() {}
