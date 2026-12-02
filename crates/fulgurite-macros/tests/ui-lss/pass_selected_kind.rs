//! M94/T94.4 (R-h-style-1): **a `:selected` rule whose subject is a kind
//! is accepted in a tree with a row template**, and lowers to the rule a
//! person writes by hand. `tree_fail_selected_rowless` is the refusal.
use fulgurite::prelude::Repeat;
use fulgurite::style::{Complex, Patch, Rule, Selector, Simple, StateSet};
use fulgurite::{include_lss, Color, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
    rows: Repeat<Label, ()>,
}

const SHEET: &[Rule] = include_lss!(Ui, "pass_selected_kind.lss");

const BY_HAND: &[Rule] = &[Rule::new(
    Selector::Complex(&Complex::new(&[Simple::Kind("label"), Simple::State(StateSet::SELECTED)], &[])),
    Patch::new().color(Color(0, 0xff, 0, 0xff)),
)];

fn main() {
    assert_eq!(SHEET, BY_HAND);
}
