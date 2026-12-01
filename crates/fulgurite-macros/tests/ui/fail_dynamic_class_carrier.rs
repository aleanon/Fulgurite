//! M64/T64.8: `dynamic(..)` on a field whose widget cannot carry the bits
//! is a build error naming the trait that would: a `Spacer` holds no
//! `Classes`.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_class(dynamic("wide"))]
    gap: Spacer,
}

fn main() {}
