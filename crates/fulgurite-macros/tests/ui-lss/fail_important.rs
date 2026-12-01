//! M61/T61.0 gate 2 (`docs/plan-lss.md`): `fail_important.lss` is refused, and the
//! message names the file, line and column. Until M64/T64.5 it refused
//! `!important` itself; since then `!important` ends a declaration
//! (`pass_important`), and the refusal is of a misspelling of it.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "fail_important.lss");

fn main() {
    let _ = SHEET;
}
