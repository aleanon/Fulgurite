//! M62/T62.5 gate (`docs/lss-selectors-decision.md` §1.4): every part of a
//! compound is checked -- `#title` exists, `.headline` does not, so the rule fails at its line and column.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "tree_fail_compound_class.lss");

fn main() {
    let _ = SHEET;
}
