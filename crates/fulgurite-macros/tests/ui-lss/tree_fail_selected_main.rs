//! M64/T64.15 (`docs/lss-selectors-decision.md` §7): **a `:selected` rule
//! whose subject names no row template's root is refused**, at the rule's
//! `file:line:col`: no main-table node is ever selected, so it would style
//! nothing.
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

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "tree_fail_selected_main.lss");

fn main() {
    let _ = SHEET;
}
