//! M61/T61.0 gate 2 (`docs/plan-lss.md`): `fail_theme.lss` is refused, and the
//! message names the file, line and column. Since M62/T62.3 `@theme` parses,
//! and this one is refused because `ink` is not a palette role.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "fail_theme.lss");

fn main() {
    let _ = SHEET;
}
