//! M62/T62.7a (`docs/lss-selectors-decision.md` §3.3, §4 Q3): **a state rule
//! naming only a row template is refused**, at the rule's `file:line:col`.
//! The same name in a rule without a state is accepted (the first rule
//! here, and `pass_arena_names`), and the same state rule on a main-table
//! name is accepted (`pass_state`). Since M64/T64.15 a `:hovered` rule may
//! name a row template's *root* (`pass_row_states`), and `#cell` is not one:
//! the two refusals here are a row-state rule's and any other state rule's.
use fulgurite::prelude::Repeat;
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Row {
    #[widget_id("cell")]
    cell: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
    rows: Repeat<Row, ()>,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "tree_fail_state_row.lss");

fn main() {
    let _ = SHEET;
}
