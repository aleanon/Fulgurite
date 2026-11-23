//! M62/T62.5 (`docs/lss-selectors-decision.md` §1.3): a compound of more than
//! 31 parts of one class is refused, at its line and column.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "fail_compound_count.lss");

fn main() {
    let _ = SHEET;
}
