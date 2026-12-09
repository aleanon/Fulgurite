//! **Every `Patch` setter has a `.lss` spelling, and every mirrored enum
//! matches the core's** — M98/T98.11 (`docs/plan-review-fixes-f0cbf519.md`,
//! R-m-core-style-lss-2); the claim is M61/T61.2's.
//!
//! The `.lss` property table (`crates/fulgurite-lss/src/lower.rs`,
//! `PROPERTIES`, and `ALSO`'s `also_setter:` rows) cannot be checked against
//! the core by the compiler: the lss crate cannot depend on fulgurite, so a
//! setter added to `Patch` later would have no `.lss` spelling and nothing
//! would say so. `scripts/check_lss_setters.sh` read the setters with a
//! regex, `pub const fn (\w+)\(mut self`, over the first of `style.rs`'s
//! three `impl Patch {` blocks, so a setter in a later block, a non-`const`
//! one, or one that rebinds `self` was never asked for a declaration (R7:
//! "49 setters ... []" with two planted).
//!
//! Here both sides are parsed. **A setter** is a `pub` method in any
//! inherent `impl Patch` (any file under `crates/fulgurite/src`) that takes
//! `self` by value, `mut` or not, `const` or not, and returns `Self` or
//! `Patch`. **A declaration** is the string in any `setter:`,
//! `also_setter:` or `role_setter: Some(..)` field of a struct literal in
//! a module-level `const` of `lower.rs`. The two sets must be equal, and the counts are printed
//! beside the verdict.
//!
//! **The mirrors**: every `mirror!(Name { Var = "kw", .. })` in `lower.rs`
//! must name an enum in `crates/fulgurite/src` whose variants are the
//! mirror's, in order (a `.lss` keyword lowers to the variant by name).
//! The invocations are found, not listed: the script held nine named ones.
//!
//! **What it cannot see** (the index's limits): a setter a macro emits
//! (printed unseen) and a declaration built at run time.

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_patch_setter_has_a_declaration_and_every_mirror_matches() {
    scans::lss_setters::every_patch_setter_has_a_declaration_and_every_mirror_matches(&workspace_root());
}
