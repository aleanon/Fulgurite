//! **Every identifier the macros build from a string says why the string
//! is one** — M98/T98.23 (`docs/plan-review-fixes-f0cbf519.md`,
//! R-m-agent-reload-macros-2).
//!
//! `syn::Ident::new` panics on a string that is not an identifier, and
//! `"r#type"`, what a raw field's `to_string()` gives, is not one: the
//! `StaticTree` derive rebuilt each field's name that way and panicked on
//! `struct Ui { r#type: Label }`. The expansion keeps the field's own
//! `syn::Ident` now (`crates/fulgurite-macros/tests/ui/pass_raw_ident.rs`
//! is the behaviour, for every derive).
//!
//! Here a **site** is every call of `Ident::new` (any path that resolves
//! to one: `syn::Ident::new`, `proc_macro2::Ident::new`, a `use` rename)
//! and every `format_ident!` in `crates/fulgurite-macros/src`. Each must
//! carry a `// ident: <reason>` comment on its line or in the four lines
//! above it: where the string comes from, and why it is always an
//! identifier (a name the derive chooses, a table of the core's names). A
//! string that can come from the user's source (a field's or a variant's
//! name) is not a reason: keep the token.
//!
//! **What it cannot see** (the index's limits): an identifier a `quote!`
//! spells from a string some other way, and `Ident::new_raw`, which is
//! deliberately not a site (it accepts what a raw name prints as). Whether
//! the reason is true is the reader's; the pass case is the behaviour.

// cannot-see: call.macro_tokens -- a call inside a macro whose tokens do not
// parse as expressions (`m!(a => f(a))`): the index reads macro arguments
// only as an expression list (the crate doc, "What it cannot see").

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_ident_built_from_a_string_says_why_the_string_is_one() {
    scans::ident_from_string::every_ident_built_from_a_string_says_why_the_string_is_one(&workspace_root());
}
