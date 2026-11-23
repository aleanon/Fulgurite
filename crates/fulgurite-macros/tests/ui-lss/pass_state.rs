//! M62/T62.7a and T62.7b (`docs/lss-selectors-decision.md` §3.3): a `:state` is
//! accepted -- `fail_state` refused `:hovered` until T62.7a -- and lowers
//! to the rules a person writes by hand, a state counting as a class:
//! `#card:hovered .title` lands after `#card`-free rules of one class.
use fulgurite::style::{Complex, Patch, Rule, Selector, Simple, StateSet, Step, Stylesheet};
use fulgurite::{include_lss, Color, StaticTree};
use fulgurite_widgets::ops::{Button, Label};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Card {
    #[widget_class("title")]
    title: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("card")]
    card: Card,
    #[widget_id("go")]
    go: Button<()>,
}

const SHEET: &[Rule] = include_lss!(Ui, "pass_state.lss");

const BY_HAND: Stylesheet = Stylesheet::new(&[
    Rule::new(Selector::Class("title"), Patch::new().color(Color(0, 0, 0, 0xff))),
    Rule::new(
        Selector::Complex(&Complex::new(&[Simple::State(StateSet::FOCUS_VISIBLE)], &[])),
        Patch::new().border_width(2),
    ),
    Rule::new(
        Selector::Complex(&Complex::new(&[Simple::Kind("button"), Simple::State(StateSet::PRESSED)], &[])),
        Patch::new().background(Color(0, 0xff, 0, 0xff)),
    ),
    Rule::new(
        Selector::Complex(&Complex::new(&[Simple::Id("go"), Simple::State(StateSet::FOCUSED)], &[])),
        Patch::new().font_weight(600.0),
    ),
    // T62.7b: a widget state, in the subject and in a step.
    Rule::new(
        Selector::Complex(&Complex::new(&[Simple::Id("go"), Simple::State(StateSet::CHECKED)], &[])),
        Patch::new().color(Color(0, 0, 0xff, 0xff)),
    ),
    Rule::new(
        Selector::Complex(&Complex::new(
            &[Simple::Class("title")],
            &[Step::descendant(&[Simple::Id("card"), Simple::State(StateSet::HOVERED)])],
        )),
        Patch::new().color(Color(0xff, 0, 0, 0xff)),
    ),
    Rule::new(
        Selector::Complex(&Complex::new(
            &[Simple::Class("title")],
            &[Step::descendant(&[Simple::Id("card"), Simple::State(StateSet::EXPANDED)])],
        )),
        Patch::new().font_size(20.0),
    ),
]);

fn main() {
    assert_eq!(format!("{SHEET:?}"), format!("{:?}", BY_HAND.rules()));
    assert_eq!(SHEET, BY_HAND.rules());
    assert_eq!(
        BY_HAND.states(),
        StateSet::INPUT.union(StateSet::CHECKED).union(StateSet::EXPANDED),
        "the sheet names all four input states and two widget states"
    );
}
