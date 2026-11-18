//! M91/T91.42 (`docs/plan-lss.md` §2.3): **a name in a row template's own
//! row template is refused.** The arena cascade styles a `Repeat`'s rows
//! from their template and does not descend into an arena inside that
//! template, so a rule naming `#deep` would style nothing.
//! `Repeat::ARENA_NAMES` is the template's table only, and the build says so.
use fulgurite::prelude::Repeat;
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Inner {
    #[widget_id("deep")]
    deep: Label,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Outer {
    #[widget_id("cell")]
    cell: Label,
    inner: Repeat<Inner, ()>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    rows: Repeat<Outer, ()>,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "tree_fail_nested_arena.lss");

fn main() {
    let _ = SHEET;
}
