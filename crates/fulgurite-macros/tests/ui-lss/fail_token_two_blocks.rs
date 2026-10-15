//! M91/T91.44 (R-lss-6): a token defined in two `@tokens` blocks is refused,
//! as one defined twice in one block is; the second silently won.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "fail_token_two_blocks.lss");

fn main() {
    let _ = SHEET;
}
