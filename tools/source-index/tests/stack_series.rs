//! **Every container's stack price is measured by a series** —
//! M100/T100.18 (`docs/plan-review-fixes-fc924cb5.md`,
//! R-o-embedded-docs-goals-1).
//!
//! `just stack` judges every series `fixtures/embedded/src/bin/fwq.rs`
//! sweeps against `tree_stack_bytes` of its own trees, at depths 3 to 16,
//! by value and by slope. But the series list was written by hand, and the
//! two containers it lacked were the two priced wrong: `Option` added 0 B a
//! level and measured about 40, `Either` 304 B and measured about 56.
//!
//! So here every hand-written `impl Widget` in the core and the widgets
//! crate that is a **container** -- its `STACK` names another type's
//! `STACK` (`W::STACK`, `<Popup<W> as Widget>::STACK`, inside any call or
//! block), so its level compounds with what it holds -- must either be
//! named by a `series!("<Type>", ..)` in `fwq.rs` or carry a
//! `// stack series: <reason>` line on or just above its `impl` (bound to
//! that impl alone, `scans::reason_above`). Both at once is refused, as is
//! a reason on an impl that is no container and a series naming neither a
//! derived shape nor a container. The containers, the series and the
//! leaves that price themselves (`Selectable`'s 400 B and the rest, which
//! are not containers: nothing flows through them) are printed.
//!
//! **What it cannot see**: an impl a macro emits (printed as unseen; the
//! derive's are its own shapes, swept by name); a container whose `STACK`
//! names no other type's (a wrapper over a fixed leaf, which cannot
//! compound); and whether a series' trees are the container nested, which
//! is `just stack`'s to read (`judge_sweeps`, 14 depths a series).

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_container_has_a_stack_series() {
    scans::stack_series::every_container_has_a_stack_series(&workspace_root());
}
