//! **Every widget has a row in the catalogue's table** — M98/T98.8
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-gates-2).
//!
//! `crates/fulgurite-widgets/tests/a11y_roles.rs`'s `ROWS` is what forces a
//! widget into the shared catalogue, and every catalogue-wide behavioural
//! gate (the role table, the contrast harness, the event matrix's columns,
//! the container sweep) judges only what the catalogue holds. Its old
//! completeness check, `node_impls`, read the top level of `src/` line by
//! line for ` Node for `, so a qualified `fulgurite::widget::Node for X`, a
//! rustfmt-wrapped header and a widget in a submodule were never asked to
//! join (R7 probe: `{Card}` found of four planted impls).
//!
//! Here both sides are parsed: every `impl Node` under
//! `crates/fulgurite-widgets/src`, by the index, against every row's
//! `impl_name`, which is read from `ROWS`'s initializer by evaluating each
//! row's constructor (`row(wid, impl_name, ..)`, `toggle(..)`) against the
//! struct literal its body builds, so a new helper needs no change here. A
//! row behind a `cfg` is read too (the index sees source, not a build), so
//! a feature-gated widget is held in every build.
//!
//! **What it cannot see** (the index's limits): an `impl Node` a macro
//! emits (`stateless!`, `wraps!`, `no_handlers!` in this crate, which the
//! index reports unseen and this test prints) and a blanket impl, whose
//! self is a type parameter.

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_node_impl_in_the_widgets_crate_has_a_catalogue_row() {
    scans::catalogue_rows::every_node_impl_in_the_widgets_crate_has_a_catalogue_row(&workspace_root());
}
