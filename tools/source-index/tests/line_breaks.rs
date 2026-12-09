//! **Every line-break literal in the widgets crate asks the predicate or
//! says why it need not** — M98/T98.6's index half
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-widgets-text-1, rule 13).
//!
//! `fulgurite::text::ends_line` names the characters every measurer breaks
//! a line at (`crates/fulgurite-shell/tests/line_ends.rs` reads the set
//! from the measurers). A widget that splits, searches or compares by one
//! of them alone, `'\n'` most often, reads a different set of lines than
//! the measurer lays out: U+2028 reached single-line fields that way.
//!
//! So here a **site** is any literal in `crates/fulgurite-widgets/src`,
//! outside `#[cfg(test)]` modules, that is or holds an `ends_line`
//! character (the set read from the predicate's own body, not listed): a
//! char literal or a string literal, in an expression, a pattern or a
//! macro's tokens, whatever method it is handed to (`split`, `find`,
//! `rfind`, `matches`, `rsplit`, `push`, `==`, ..); and every call of a
//! method named `lines`, whose breaks are `str::lines`' own. Each site must
//! sit in a function with a `// line-break: <reason>` comment above it in
//! that function: why the text it reads can hold only that break (a
//! filter's guarantee), or why it writes one (a filter's output). A site
//! that should ask the predicate is rewritten to.
//!
//! **What it cannot see**: a line break computed at run time
//! (`char::from_u32(10)`), and whether the reason is true; the behaviour
//! for the reasons the fields give is
//! `crates/fulgurite-widgets/tests/set_line_ends.rs` and the event
//! matrix's line-break column.

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_line_break_literal_in_the_widgets_asks_the_predicate_or_says_why() {
    scans::line_breaks::every_line_break_literal_in_the_widgets_asks_the_predicate_or_says_why(&workspace_root());
}
