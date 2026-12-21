//! M104/T104.6: a container that keeps its own class bits declares at most
//! four dynamic classes, as a field does (`fail_dynamic_class_five.rs`):
//! four bits of `StateSet::DYNAMIC`.
use fulgurite::prelude::*;
use fulgurite::style::Classes;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, classes = bits)]
#[widget_class("card", dynamic("a", "b", "c", "d", "e"))]
struct Card {
    bits: Classes,
    a: Label,
}

fn main() {}
