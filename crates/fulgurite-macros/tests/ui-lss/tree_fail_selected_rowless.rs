//! M94/T94.4 (R-h-style-1, `docs/lss-selectors-decision.md` §7): **a
//! `:selected` rule whose subject is a kind is refused in a tree with no
//! row template**, at the rule's `file:line:col`: its subject has no id or
//! class to check against a template's root, and no main-table node is
//! ever selected, so it could only style a main-table node by mistake.
//! `pass_selected_kind` is the same rule accepted beside a `Repeat`.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "tree_fail_selected_rowless.lss");

fn main() {
    let _ = SHEET;
}
