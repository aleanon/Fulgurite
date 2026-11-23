//! M62/T62.5: `fail_unsorted_sheet.rs`'s rules in ascending specificity
//! compile -- the check refuses disorder, not sheets.
use fulgurite::style::{Patch, Rule, Selector, Stylesheet};

const SHEET: Stylesheet = Stylesheet::new(&[
    Rule::new(Selector::Kind("label"), Patch::new().font_size(12.0)),
    Rule::new(Selector::Class("note"), Patch::new().font_size(14.0)),
    Rule::new(Selector::Id("title"), Patch::new().font_size(18.0)),
]);

fn main() {
    assert_eq!(SHEET.len(), 3);
}
