//! M104/T104.6: the field `#[widget(classes = ..)]` names must be a
//! `fulgurite::style::Classes`; another type is reported at the field.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, classes = bits)]
#[widget_class("card", dynamic("open"))]
struct Card {
    bits: u8,
    a: Label,
}

fn main() {}
