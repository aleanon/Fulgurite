//! M61/T61.0 gate 2 (`docs/plan-lss.md`): `fail_media.lss` is refused, and the
//! message names the file, line and column. `@media` itself parses since
//! M64/T64.7 (`docs/plan-lss-parity.md`); CSS's range syntax does not, and
//! is refused at the operator.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "fail_media.lss");

fn main() {
    let _ = SHEET;
}
