//! M62/T62.6: eight combinators, the most a selector takes, compile;
//! `fail_nine_steps.rs` is nine.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "pass_eight_steps.lss");

fn main() {
    let _ = SHEET;
}
