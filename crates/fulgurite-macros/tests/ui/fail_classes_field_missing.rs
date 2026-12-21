//! M104/T104.6: `#[widget(classes = field)]` must name a field of the
//! struct; a misspelt one is refused at the name, not silently ignored.
use fulgurite::prelude::*;
use fulgurite::style::Classes;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, classes = bitz)]
#[widget_class("card", dynamic("open"))]
struct Card {
    bits: Classes,
    a: Label,
}

fn main() {}
