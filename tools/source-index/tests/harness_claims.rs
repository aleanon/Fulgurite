//! **Every public method of `TestApp` is classed as a claim or not** —
//! M100/T100.19 (`docs/plan-review-fixes-fc924cb5.md`,
//! R-o-agent-reload-macros-3).
//!
//! `crates/fulgurite-agent/tests/expect_reach.rs` runs every `TestApp`
//! method whose success says a node is on screen or can be acted on
//! against a node its scroller clipped and one outside its parent, and
//! holds each to failing there. Its `CLAIMS` table says which methods those
//! are; here that table is held to the methods `impl TestApp` declares, so
//! a new `expect_*` is classed before it ships.
//!
//! **What it cannot see**: a method a macro emits, one on another type the
//! harness hands out, and whether a row's class is right, which is the
//! behaviour test's (a claim it cannot refuse on both fixtures fails there).

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_test_app_method_is_classed() {
    scans::harness_claims::every_test_app_method_is_classed(&workspace_root());
}
