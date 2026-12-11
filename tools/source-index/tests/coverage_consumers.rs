//! **Every consumer of a `TextPaint::coverage` slice runs the hostile
//! seam** — M100/T100.24 (`docs/plan-review-fixes-fc924cb5.md`,
//! R-o-gpu-3, rule 22's index half).
//!
//! `TextPaint::coverage` lends `f(w, h, coverage)`, and a third party's
//! painter may lend a slice shorter than `w` x `h`: the contract says such
//! a slice draws the rows and columns it holds. The GPU and the canvas
//! indexed past it and panicked; the device's `Band` did not. So every
//! **site** — a call of `coverage` anywhere under `crates/*/src`, however
//! it is spelled (a method call, `TextPaint::coverage(p, ..)`, a qualified
//! path, a function named by value), found by the index — must sit in a
//! function [`CONSUMERS`](fulgurite_source_index::scans::coverage_consumers::CONSUMERS)
//! names, with the test that hands that consumer a short slice
//! (`fulgurite-wgpu`'s `tests/hostile_seams.rs` for the canvas, its glyph
//! cache and the GPU; `fulgurite-device`'s `tests/parity.rs` for the
//! `Band`). The behaviour is those tests' ink parity; this holds the list
//! to the program, both ways.
//!
//! **What it cannot see** (the index's limits): the functions a consumer's
//! closure hands the slice to (`blit_glyph`, `glyph_tiles`,
//! `write_texture`), which are the consumer's own hostile case to reach;
//! a call a `macro_rules!` body writes; and a call through a function
//! pointer stored away from where `coverage` is named.

// cannot-see: call.macro_tokens -- a call inside a macro whose tokens do not
// parse as expressions (`m!(a => f(a))`): the index reads macro arguments
// only as an expression list (the crate doc, "What it cannot see").

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_coverage_consumer_runs_the_hostile_seam() {
    scans::coverage_consumers::every_coverage_consumer_runs_the_hostile_seam(&workspace_root());
}
