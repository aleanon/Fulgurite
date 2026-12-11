//! **Every line-break literal in the widgets crate, and every one that
//! reads text elsewhere, asks the predicate or says why it need not** — M98/T98.6's index half
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-widgets-text-1, rule 13).
//!
//! `fulgurite::text::ends_line` names the characters every measurer breaks
//! a line at (`crates/fulgurite-shell/tests/line_ends.rs` reads the set
//! from the measurers). A widget that splits, searches or compares by one
//! of them alone, `'\n'` most often, reads a different set of lines than
//! the measurer lays out: U+2028 reached single-line fields that way.
//!
//! So here a **site** is any literal in `crates/fulgurite-widgets/src`,
//! outside test code (the index's one reading, `only_under_test`: a
//! `#[test]`, a `cfg` false whenever `test` is, or a file only a test `mod
//! x;` names; a substring match for `test` read `cfg(not(test))` and
//! `feature = "test-hooks"` as test code until M100/T100.14), that is or holds an `ends_line`
//! character (the set read from the predicate's own body, not listed): a
//! char literal or a string literal, or a byte or byte-string literal
//! holding one of the set's ASCII members (`b'\n'`, `b"\r\n"`;
//! M100/T100.15, R-o-gates-4), in an expression, a pattern or a
//! macro's tokens, whatever method it is handed to (`split`, `find`,
//! `rfind`, `matches`, `rsplit`, `push`, `==`, ..); and every call of a
//! method named `lines`, whose breaks are `str::lines`' own. Each site must
//! sit in a function with a `// line-break: <reason>` comment above it in
//! that function: why the text it reads can hold only that break (a
//! filter's guarantee), or why it writes one (a filter's output). A site
//! that should ask the predicate is rewritten to.
//!
//! **Outside the widgets crate** (M100/T100.8, R-o-agent-reload-macros-1):
//! every other `crates/*/src` is read too, and there a **site** is a
//! literal that *reads* text a user can type or a program can set: one
//! compared (`==`, `!=`, either side however wrapped), matched (a pattern;
//! a macro's tokens other than an output macro's, so `matches!`), or handed
//! to a method or path that tests, splits or searches (`split`, `find`,
//! `contains`, `starts_with`, `replace`, ..), and every `.lines()` or
//! `str::lines(..)`. A literal anywhere else, an output macro's
//! (`format!`, `write!`, `println!`, `assert!`, ..) or one pushed or
//! joined, *writes* a break and is set aside: the scan prints each, and
//! the sites and set-aside literals per crate, so the narrowing is visible
//! beside its count. The predicate's own body (`ends_line` in core's
//! `text.rs`) is the set and is not read. The same `// line-break:` reason
//! covers a whole function. The corpus (`tests/corpus.rs`) instantiates
//! this scan in the widgets crate, so it holds the widgets' reading; the
//! outside reading is held by its printed counts.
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
