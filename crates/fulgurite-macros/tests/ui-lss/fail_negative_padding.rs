//! M91/T91.44 (R-lss-5): negative padding is refused at build time, as the
//! core's `ok_edge` defines it invalid; it compiled and was repaired at run time.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "fail_negative_padding.lss");

fn main() {
    let _ = SHEET;
}
