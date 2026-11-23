//! M62/T62.1: a padding longhand is refused below zero as the shorthand is
//! (M91/T91.44, R-lss-5): the core repairs a negative edge (`ok_edge`).
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "fail_negative_padding_longhand.lss");

fn main() {
    let _ = SHEET;
}
