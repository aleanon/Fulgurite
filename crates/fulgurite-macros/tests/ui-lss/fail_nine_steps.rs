//! M62/T62.6 (`docs/lss-selectors-decision.md` §2.3): nine combinators are
//! refused at the selector's line and column -- the matcher recurses once
//! per step, and eight bound its stack. `pass_eight_steps.rs` is eight.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "fail_nine_steps.lss");

fn main() {
    let _ = SHEET;
}
