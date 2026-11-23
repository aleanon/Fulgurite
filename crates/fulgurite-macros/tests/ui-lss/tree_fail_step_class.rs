//! M62/T62.6 gate: every step of a chain is checked -- `#title` exists,
//! `.missing` (an ancestor step) does not, so the rule fails at its line and column.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "tree_fail_step_class.lss");

fn main() {
    let _ = SHEET;
}
