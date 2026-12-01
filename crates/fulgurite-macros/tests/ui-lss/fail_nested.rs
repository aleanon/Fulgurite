//! M61/T61.0 gate 2 (`docs/plan-lss.md`): `fail_nested.lss` is refused, and the
//! message names the file, line and column. Since M64/T64.2 a nested rule
//! is accepted (`pass_nested`), so what is refused is an `&` at the top
//! level, where it has no rule to stand for.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "fail_nested.lss");

fn main() {
    let _ = SHEET;
}
