//! M104/T104.6: the field `#[widget(classes = ..)]` names keeps bits and
//! is not a node, so a node attribute on it is refused rather than
//! ignored.
use fulgurite::prelude::*;
use fulgurite::style::Classes;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, classes = bits)]
#[widget_class("card", dynamic("open"))]
struct Card {
    #[widget_id("bits")]
    bits: Classes,
    a: Label,
}

fn main() {}
