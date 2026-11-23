//! M62/T62.5: `fail_unsorted_sheet.rs`'s rules in ascending specificity
//! compile -- the check refuses disorder, not sheets. And (T62.6) a
//! selector of eight steps, the most `Complex::new` takes, compiles where
//! `fail_nine_steps.rs`'s nine do not.
use fulgurite::style::{Complex, Patch, Rule, Selector, Simple, Step, Stylesheet};

const ANY: Step = Step::child(&[Simple::Any]);
const EIGHT: Selector = Selector::Complex(&Complex::new(&[Simple::Kind("label")], &[ANY, ANY, ANY, ANY, ANY, ANY, ANY, ANY]));

const SHEET: Stylesheet = Stylesheet::new(&[
    Rule::new(Selector::Kind("label"), Patch::new().font_size(12.0)),
    Rule::new(Selector::Class("note"), Patch::new().font_size(14.0)),
    Rule::new(Selector::Id("title"), Patch::new().font_size(18.0)),
]);

fn main() {
    assert_eq!(SHEET.len(), 3);
    let Selector::Complex(c) = EIGHT else { unreachable!() };
    assert_eq!(c.ancestors().len(), 8);
}
