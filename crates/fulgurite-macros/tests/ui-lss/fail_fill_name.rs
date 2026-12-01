//! M64/T64.4 (`docs/plan-lss-parity.md`): `background-fill` names an entry the
//! file's `@fills` lacks, refused at build time naming the table's entries.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "fail_fill_name.lss");

fn main() {
    let _ = SHEET;
}
