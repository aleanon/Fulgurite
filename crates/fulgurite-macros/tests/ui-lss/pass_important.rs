//! M64/T64.5 (`docs/plan-lss-parity.md`): `!important` is accepted, and
//! `include_lss!` emits the important declaration as a rule of its own in
//! the tier (`Complex::important`), sorted after the more specific
//! `#title.loud` -- which the core's `Stylesheet::new` checks at build time,
//! so the lowering's specificity and the core's agree on the tier.
use fulgurite::style::{Complex, Selector, Simple, Stylesheet};
use fulgurite::{include_lss, Rule, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    #[widget_class("loud")]
    title: Label,
}

const SHEET: &[Rule] = include_lss!(Ui, "pass_important.lss");
const CHECKED: Stylesheet = Stylesheet::new(SHEET);
const LOUD: Complex = Complex::new(&[Simple::Class("loud")], &[]).important();

fn main() {
    assert_eq!(CHECKED.len(), 3, "setup: `.loud`, `#title.loud` and the important `.loud`");
    assert_eq!(SHEET[0].selector, Selector::Class("loud"), "the unimportant half keeps a simple selector");
    assert_eq!(SHEET[2].selector, Selector::Complex(&LOUD), "the important half sorts last, in the tier");
}
