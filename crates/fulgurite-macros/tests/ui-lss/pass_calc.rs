//! M64/T64.3 (`docs/plan-lss-parity.md`): `calc(..)` over numbers, px,
//! durations and `$tokens`, with CSS's precedence, and `s` beside `ms`,
//! are evaluated while the sheet compiles: `pass_calc.lss` lowers to
//! exactly the rules of `pass_calc_flat.lss`, which writes the answers.
use fulgurite::{include_lss, Rule, StaticTree};
use fulgurite_widgets::ops::{Fixed, Label};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
    #[widget_id("badge")]
    badge: Fixed,
    #[widget_class("note")]
    note: Label,
}

const CALC: &[Rule] = include_lss!(Ui, "pass_calc.lss");
const FLAT: &[Rule] = include_lss!(Ui, "pass_calc_flat.lss");

fn main() {
    assert_eq!(CALC.len(), 3, "setup: three rules");
    assert_eq!(CALC, FLAT);
}
