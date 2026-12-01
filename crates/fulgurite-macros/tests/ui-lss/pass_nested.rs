//! M64/T64.2 (`docs/plan-lss-parity.md`): a nested rule is accepted --
//! `fail_nested` refused one until T64.2, and refuses only a top-level
//! `&` now -- and lowers to exactly the rules of the same sheet written
//! out, `pass_nested_flat.lss`, in the top-level rules and in an `@sheet`
//! block, the same rules in the same order.
use fulgurite::{include_lss, Rule, StaticTree};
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

const NESTED: &[Rule] = include_lss!(Ui, "pass_nested.lss");
const FLAT: &[Rule] = include_lss!(Ui, "pass_nested_flat.lss");
const NESTED_LOUD: &[Rule] = include_lss!(Ui, "pass_nested.lss", loud);
const FLAT_LOUD: &[Rule] = include_lss!(Ui, "pass_nested_flat.lss", loud);

fn main() {
    assert_eq!(NESTED.len(), 5, "setup: the written-out sheet has five top-level rules");
    assert_eq!(NESTED, FLAT);
    assert_eq!(NESTED_LOUD.len(), 6);
    assert_eq!(NESTED_LOUD, FLAT_LOUD);
}
