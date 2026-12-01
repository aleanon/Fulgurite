//! M64/T64.15 (`docs/lss-selectors-decision.md` §7): **a rule on a row's
//! state is accepted on a row template's root**, colours only, and lowers to
//! the rules a person writes by hand. `tree_fail_state_row` and its two
//! neighbours are the refusals.
use fulgurite::prelude::Repeat;
use fulgurite::style::{Complex, Patch, Role, Rule, Selector, Simple, StateSet, Step, Stylesheet};
use fulgurite::{include_lss, Color, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
#[widget_class("row")]
struct Row {
    cell: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
    #[widget_id("list")]
    list: Repeat<Row, ()>,
}

const SHEET: &[Rule] = include_lss!(Ui, "pass_row_states.lss");


const BY_HAND: Stylesheet = Stylesheet::new(&[
    Rule::new(Selector::Class("row"), Patch::new().background(Color(0xfa, 0xfa, 0xfa, 0xff))),
    Rule::new(
        Selector::Complex(&Complex::new(&[Simple::Class("row"), Simple::State(StateSet::HOVERED)], &[])),
        Patch::new().background(Color(0xc8, 0x1e, 0x1e, 0xff)),
    ),
    Rule::new(
        Selector::Complex(&Complex::new(
            &[Simple::Class("row"), Simple::State(StateSet::HOVERED), Simple::State(StateSet::SELECTED)],
            &[],
        )),
        Patch::new().background(Color(0, 0, 0, 0xff)),
    ),
    Rule::new(
        Selector::Complex(&Complex::new(&[Simple::Id("title"), Simple::State(StateSet::HOVERED)], &[])),
        Patch::new().width(fulgurite::style::Length::Fixed(10.0)),
    ),
    Rule::new(
        Selector::Complex(&Complex::new(
            &[Simple::Class("row"), Simple::State(StateSet::SELECTED)],
            &[Step::child(&[Simple::Id("list")])],
        )),
        Patch::new().color(Color(0x1e, 0x1e, 0xc8, 0xff)).border_color_role(Role::Accent),
    ),
]);

fn main() {
    assert_eq!(format!("{SHEET:?}"), format!("{:?}", BY_HAND.rules()));
    assert_eq!(SHEET, BY_HAND.rules());
    assert_eq!(BY_HAND.states(), StateSet::ROW, "the sheet names the two row states");
}
