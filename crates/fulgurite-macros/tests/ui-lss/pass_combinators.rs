//! M62/T62.6 (`docs/lss-selectors-decision.md` §2.4): combinators are
//! accepted -- fail_child and fail_descendant until T62.6 -- and lower to
//! the rules a person writes by hand, steps nearest first, in ascending
//! specificity: `Ui > * > label` (0, 0, 2) first, then `#card .row` and
//! `#card > .row` (1, 1, 0) in the order written, `.x > .y .z` (0, 3, 0)
//! between them by its key.
use fulgurite::style::{Complex, Length, Patch, Rule, Selector, Simple, Step, Stylesheet};
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Inner {
    #[widget_class("z")]
    z: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("card")]
    #[widget_class("x")]
    card: Inner2,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Inner2 {
    #[widget_class("row", "y")]
    row: Inner,
}

const SHEET: &[Rule] = include_lss!(Ui, "pass_combinators.lss");

const BY_HAND: Stylesheet = Stylesheet::new(&[
    Rule::new(
        Selector::Complex(&Complex::new(&[Simple::Kind("label")], &[Step::child(&[Simple::Any]), Step::child(&[Simple::Kind("Ui")])])),
        Patch::new().font_weight(600.0),
    ),
    Rule::new(
        Selector::Complex(&Complex::new(&[Simple::Class("z")], &[Step::descendant(&[Simple::Class("y")]), Step::child(&[Simple::Class("x")])])),
        Patch::new().font_size(15.0),
    ),
    Rule::new(
        Selector::Complex(&Complex::new(&[Simple::Class("row")], &[Step::descendant(&[Simple::Id("card")])])),
        Patch::new().width(Length::Fixed(10.0)),
    ),
    Rule::new(
        Selector::Complex(&Complex::new(&[Simple::Class("row")], &[Step::child(&[Simple::Id("card")])])),
        Patch::new().height(Length::Fixed(20.0)),
    ),
]);

fn main() {
    assert_eq!(format!("{SHEET:?}"), format!("{:?}", BY_HAND.rules()));
    assert_eq!(SHEET, BY_HAND.rules());
}
