//! M64/T64.15 (`docs/lss-selectors-decision.md` §7): **a `:hovered` rule on a
//! row template's root that sets anything but a colour is refused** by the
//! tree check, which alone knows `.row` is a row (the run-time reader leaves
//! it to `W1010`), at the rule's `file:line:col`, naming the property.
use fulgurite::prelude::Repeat;
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
#[widget_class("row")]
struct Row {
    cell: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
    rows: Repeat<Row, ()>,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "tree_fail_row_width.lss");

fn main() {
    let _ = SHEET;
}
