//! M62/T62.5 (`docs/lss-selectors-decision.md` §1.4): a compound selector
//! is accepted -- fail_compound until T62.5 -- and lowers to the rules a
//! person writes by hand, in ascending specificity: `*.value` is `.value`,
//! and `#card.wide` lands after `#card` although it is written before it.
use fulgurite::style::{Complex, Length, Patch, Rule, Selector, Simple, Stylesheet};
use fulgurite::{include_lss, Color, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("card")]
    #[widget_class("wide")]
    card: Label,
    #[widget_class("value", "pos")]
    value: Label,
}

const SHEET: &[Rule] = include_lss!(Ui, "pass_compound.lss");

const BY_HAND: Stylesheet = Stylesheet::new(&[
    Rule::new(Selector::Class("value"), Patch::new().font_weight(600.0)),
    Rule::new(
        Selector::Complex(&Complex::new(&[Simple::Kind("label"), Simple::Class("value")], &[])),
        Patch::new().font_size(15.0),
    ),
    Rule::new(
        Selector::Complex(&Complex::new(&[Simple::Class("value"), Simple::Class("pos")], &[])),
        Patch::new().color(Color(0xff, 0xff, 0xff, 0xff)),
    ),
    Rule::new(Selector::Id("card"), Patch::new().width(Length::Fixed(20.0))),
    Rule::new(
        Selector::Complex(&Complex::new(&[Simple::Id("card"), Simple::Class("wide")], &[])),
        Patch::new().width(Length::Fixed(10.0)),
    ),
]);

fn main() {
    assert_eq!(format!("{SHEET:?}"), format!("{:?}", BY_HAND.rules()));
    assert_eq!(SHEET, BY_HAND.rules());
}
