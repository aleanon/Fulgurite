//! **`:disabled` is two-phase** — M64/T64.6 (`docs/plan-lss-parity.md`,
//! Q7 answered (a)).
//!
//! A `:disabled` part matches a node whose own `disabled` was resolved
//! true by the rules that name no `:disabled`; then the `:disabled` rules
//! apply, each at its place in the sheet's order. The cases are the ones a
//! single walk gets wrong:
//!
//! - **the disabling rule is more specific** than the `:disabled` rule, so
//!   it comes later in the sheet: a walk that matched `:disabled` against
//!   what it had resolved so far would meet `disabled: false` there;
//! - **the `:disabled` rule is overridden** by a later, more specific rule
//!   setting the same field — the second phase keeps the sheet's order;
//! - a node the rules do not disable meets no `:disabled` rule, and an
//!   ancestor's `:disabled` (a hand-built selector; the `.lss` lowering
//!   refuses it) is unmet;
//! - a scoped re-cascade agrees with a full one (the debug witness inside
//!   `cascade_subtree_with` would panic otherwise);
//! - a sheet whose `:disabled` rule sets `disabled` is refused by
//!   `Stylesheet::new`, naming why.

use fulgurite::display::Color;
use fulgurite::style::{cascade, Complex, Patch, Rule, Selector, Simple, StateSet, Step, Style, Stylesheet};
use fulgurite::{StaticTree, Widget};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Inner {
    #[widget_class("go")]
    deep: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("go")]
    #[widget_class("go")]
    go: Label,
    #[widget_class("go")]
    other: Label,
    #[widget_id("card")]
    card: Inner,
}

const RED: Color = Color(200, 0, 0, 255);
const BLUE: Color = Color(0, 0, 200, 255);

const GO_DISABLED: Selector = Selector::Complex(&Complex::new(&[Simple::Class("go"), Simple::State(StateSet::DISABLED)], &[]));
const ID_GO_DISABLED: Selector =
    Selector::Complex(&Complex::new(&[Simple::Id("go"), Simple::State(StateSet::DISABLED)], &[]));
/// `#card:disabled .go`, which the lowering refuses: an ancestor's
/// `:disabled` is unmet.
const CARD_DISABLED_GO: Selector = Selector::Complex(&Complex::new(
    &[Simple::Class("go")],
    &[Step::descendant(&[Simple::Id("card"), Simple::State(StateSet::DISABLED)])],
));

fn at(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).unwrap_or_else(|| panic!("no #{wid}"))
}

fn styled(rules: &[Rule]) -> Vec<Style> {
    let mut sorted = rules.to_vec();
    let mut out = vec![Style::default(); Ui::NODE_COUNT];
    cascade(<Ui as Widget>::SUB_TABLE, <Ui as Widget>::SEEDS, Stylesheet::sort(&mut sorted), &mut out);
    out
}

#[test]
fn a_disabled_rule_applies_to_what_the_other_rules_disabled() {
    let (go, other) = (at("go"), at("go") + 1);
    let card = at("card");
    let deep = card + 1;
    let rules = [
        // `.go:disabled` (two classes' worth) sorts before `#go`, which
        // disables: a single walk meets `disabled: false` at `.go:disabled`.
        Rule::new(GO_DISABLED, Patch::new().background(RED).font_size(30.0)),
        Rule::new(Selector::Id("go"), Patch::new().disabled(true)),
        // More specific than `.go:disabled`: its font size wins it back.
        Rule::new(ID_GO_DISABLED, Patch::new().font_size(40.0)),
        Rule::new(Selector::Id("card"), Patch::new().disabled(true)),
        Rule::new(CARD_DISABLED_GO, Patch::new().background(BLUE)),
    ];
    let s = styled(&rules);
    println!(
        "#go: disabled {} background {:?} font {}; .go (not disabled): {} {:?}; #card .go: {} {:?}",
        s[go].disabled, s[go].background, s[go].font_size, s[other].disabled, s[other].background, s[deep].disabled, s[deep].background
    );
    assert!(s[go].disabled, "setup: `#go` did not resolve disabled");
    assert_eq!(s[go].background, RED, "`.go:disabled` did not apply to the node `#go` disabled, though `#go` sorts after it");
    assert_eq!(s[go].font_size, 40.0, "the second phase lost the sheet's order: `#go:disabled`'s 40 should beat `.go:disabled`'s 30");
    assert!(!s[other].disabled, "setup: the second `.go` was disabled");
    assert_ne!(s[other].background, RED, "`.go:disabled` matched a node no rule disabled");
    // The child is disabled by its ancestor (M97/T97.6: the cascade
    // carries the flag down, so it paints faded), and still meets no
    // `:disabled` rule: neither its own `.go:disabled`, since the flag is
    // carried after the walk, nor the ancestor step (Q5 keeps T64.6's limit).
    assert!(s[card].disabled && s[deep].disabled, "`#card` disabled, and its child by it");
    assert_ne!(s[deep].background, BLUE, "an ancestor's `:disabled` matched: only the subject's is resolved");
    assert_ne!(s[deep].background, RED, "`.go:disabled` matched a node disabled only by its ancestor");

    // A sheet without the state cascades as before: no second walk.
    let plain = styled(&rules[1..2]);
    assert!(plain[go].disabled && plain[go].background != RED);

    // A scoped re-cascade of `#go` agrees with the full one (the witness
    // inside panics otherwise), and so does one of the root.
    let mut sorted = rules.to_vec();
    let sheet = Stylesheet::sort(&mut sorted);
    for root in [go, 0] {
        let mut out = s.clone();
        out[go] = Style::default();
        let mut ui = Ui::default();
        fulgurite::style::cascade_subtree_with(&mut ui, sheet, &fulgurite::style::Palette::LIGHT, &fulgurite::style::Interaction::NONE, &mut out, root);
        assert_eq!(out, s, "a scoped re-cascade of node {root} differs from the full cascade");
    }
}

#[test]
#[should_panic(expected = "a `:disabled` rule sets `disabled`")]
fn a_disabled_rule_that_sets_disabled_is_refused() {
    let rules = [Rule::new(GO_DISABLED, Patch::new().disabled(false))];
    let _ = Stylesheet::new(&rules);
}

#[test]
fn a_disabled_rule_that_sets_anything_else_is_taken() {
    let rules = [Rule::new(GO_DISABLED, Patch::new().background(RED))];
    let s = Stylesheet::new(&rules);
    assert!(s.states().contains(StateSet::DISABLED));
}
