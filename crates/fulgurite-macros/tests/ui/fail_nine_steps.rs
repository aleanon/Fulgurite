//! M62/T62.6 (`docs/lss-selectors-decision.md` §2.3): a hand-written
//! selector of nine steps fails to compile in its `const` -- the matcher
//! recurses once per step. Eight compile (`pass_sorted_sheet.rs` holds one).
use fulgurite::style::{Complex, Selector, Simple, Step};

const ANY: Step = Step::child(&[Simple::Any]);
const NINE: Selector = Selector::Complex(&Complex::new(&[Simple::Kind("label")], &[ANY, ANY, ANY, ANY, ANY, ANY, ANY, ANY, ANY]));

fn main() {
    let _ = NINE;
}
