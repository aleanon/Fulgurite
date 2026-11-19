//! M92/T92.25 (R-g-trait-13): `crate = path` names the core once for a
//! type. Any of `#[widget]`, `#[app]` and `#[reload]` may carry it and
//! every derive on the type reads it, so two of them is a contradiction
//! waiting to happen, and is refused like any other repeated key.
use fulgurite::{Reloadable, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default, Reloadable)]
#[widget(column, crate = ::fulgurite)]
#[reload(crate = ::fulgurite)]
struct Ui {
    a: Label,
}

fn main() {}
