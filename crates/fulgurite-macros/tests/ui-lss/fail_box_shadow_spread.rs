//! M63/T63.6: CSS's fourth `box-shadow` length, the spread, is refused at
//! build time by name: the renderer grows no box before blurring.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "fail_box_shadow_spread.lss");

fn main() {
    let _ = SHEET;
}
