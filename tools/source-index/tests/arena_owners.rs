//! **Every arena owner is in the empty-and-filled sweep** — M98/T98.8
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-core-style-lss-1).
//!
//! An owner that answers `arena_count` or `arena_mut` from what it holds
//! hides its row template from the sheet lint while it is empty
//! (R-j-style-2, R-k-core-style-lss-5). The behaviour is
//! `crates/fulgurite-widgets/tests/arena_owners.rs`, which builds every
//! owner in its `OWNERS` table empty and filled and requires the two to
//! agree. What that sweep cannot know is who is missing from its table:
//! its line scan (`impl` + ` Node for `) and `scripts/check_arena_mut.sh`
//! (content reads by spelling: `.first(`, not `.first_mut(`; a `None` not
//! after `::`) both passed an owner written `impl fulgurite::widget::Node
//! for X` whose `arena_mut` read `.first_mut()` and answered
//! `Option::None` (R7 probe: 7 owners counted, nothing flagged).
//!
//! Here the owners come from the index: every `impl Node` under
//! `crates/*/src` that writes an `arena_mut` with a body, however its
//! header is spelled. Each must have a row in `OWNERS` (read from its
//! initializer), and every row must name an owner. **With every owner in
//! the sweep, the sweep is the rule**: `check_arena_mut.sh`'s spelling
//! rules retired with it, and its plants became edits to real owners that
//! the sweep refuses.
//!
//! **What it cannot see** (the index's limits): an `arena_mut` a macro
//! emits (the index reports `macro_rules!` and `quote!` impls unseen, and
//! this test prints them), and one inherited from a blanket impl.

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_arena_owner_in_the_source_has_a_row_in_the_sweep() {
    scans::arena_owners::every_arena_owner_in_the_source_has_a_row_in_the_sweep(&workspace_root());
}
