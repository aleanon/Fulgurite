//! M64/T64.15 (`docs/lss-selectors-decision.md` §7): **a `:selected` rule
//! that sets anything but a colour is refused by the lowering**, which both
//! readers share, at the declaration's `file:line:col`.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "fail_selected_width.lss");

fn main() {
    let _ = SHEET;
}
