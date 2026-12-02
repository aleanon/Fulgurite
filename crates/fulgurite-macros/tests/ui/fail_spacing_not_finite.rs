//! M95/T95.7 (R-i-agent-5): a `spacing` too large for an `f32` is refused
//! at its literal. `LitFloat::base10_parse::<f32>` turns `1e39` into
//! infinity without an error, and the expansion then hit proc_macro2's
//! `assert!(f.is_finite())` emitting it: "proc-macro derive panicked" on
//! the derive, followed by errors about the type that was never derived.
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 1e39)]
struct Ui {
    a: Label,
}

fn main() {}
