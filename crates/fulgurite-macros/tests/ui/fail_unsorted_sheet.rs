//! M62/T62.5 (`docs/lss-selectors-decision.md` §1.3): a hand-written sheet
//! out of specificity order fails to compile at the `const` that builds it,
//! naming both rules. `pass_sorted_sheet.rs` is the same rules in order.
use fulgurite::style::{Patch, Rule, Selector, Stylesheet};

const SHEET: Stylesheet = Stylesheet::new(&[
    Rule::new(Selector::Kind("label"), Patch::new().font_size(12.0)),
    Rule::new(Selector::Id("title"), Patch::new().font_size(18.0)),
    Rule::new(Selector::Class("note"), Patch::new().font_size(14.0)),
]);

fn main() {
    let _ = SHEET;
}
