//! M61/T61.0 gate 2 (`docs/plan-lss.md`): `fail_state.lss` is refused, and the
//! message names the file, line and column. Since M62/T62.7a the refused
//! state is one v1 defers, not `:hovered`, which `pass_state` accepts:
//! `:disabled` until M64/T64.6 accepted it, `:busy` since.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "fail_state.lss");

fn main() {
    let _ = SHEET;
}
