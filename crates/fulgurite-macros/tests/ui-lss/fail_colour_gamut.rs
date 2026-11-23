//! M62/T62.2: a colour outside sRGB is refused, naming the nearest one in it;
//! a proc macro on stable cannot warn, so the clamp is an error, not silent.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "fail_colour_gamut.lss");

fn main() {
    let _ = SHEET;
}
