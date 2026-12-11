//! **One case fold for every search in the widgets** — M98/T98.36
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-widgets-other-3, Q13).
//!
//! The combobox filter folded ASCII only while type-ahead folded each
//! character by `char::to_lowercase`, so `"öl"` found nothing in
//! `"Ölberg"` that `'ö'` found. Both call `choose::same_fold` now
//! (`crates/fulgurite-widgets/tests/choose.rs` is the behaviour).
//!
//! Here a **site** is every call of `eq_ignore_ascii_case`,
//! `to_ascii_lowercase`, `to_ascii_uppercase`, `to_lowercase` or
//! `to_uppercase` in `crates/fulgurite-widgets/src`, however it is called:
//! a method on any receiver (the index reads method calls by name; `str`'s
//! and `char`'s are both sites), a path call (`str::to_ascii_lowercase(x)`,
//! `<str>::f`, `<str as Tr>::f`), and a fold named by value
//! (`flat_map(char::to_lowercase)`). Until M100/T100.12 (R-o-gates-1) it
//! read method calls only, so the last three spellings were in no list.
//! Each must be inside `same_fold`, the shared fold, or carry a
//! `// fold: <reason>` comment on its line or in the four lines above it
//! saying why it is not a search's comparison (a label shown in capitals)
//! or why ASCII is its contract.
//!
//! **What it cannot see** (the index's limits): a fold spelled without
//! these methods (a hand-written `b | 0x20`, a lookup table), and a call
//! a macro emits. Whether a reason is true is the reader's.

// cannot-see: call.macro_tokens -- a call inside a macro whose tokens do not
// parse as expressions (`m!(a => f(a))`): the index reads macro arguments
// only as an expression list (the crate doc, "What it cannot see").

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_case_fold_in_the_widgets_is_the_shared_one_or_says_why() {
    scans::case_fold::every_case_fold_in_the_widgets_is_the_shared_one_or_says_why(&workspace_root());
}
