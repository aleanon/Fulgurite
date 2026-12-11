//! **Every method a router answers has a row in `METHODS`, and every row
//! is routed** — M99/T99.6 (`docs/plan-review-fixes-a78486f0.md`,
//! R-n-agent-6).
//!
//! A recording kept a method by its prefix (`input.*`), so `app.setPalette`
//! and `app.retry` were dropped. `fulgurite_agent::METHODS` classes each
//! method (query, step, the window's), and a `match` over `&str` always has
//! a `_` arm, so the compiler cannot hold the routers to it. This scan
//! does: it reads the string patterns of every `match` arm, and every
//! `method == "…"` comparison, in the agent's routers (`Agent::handle`,
//! `Agent::handle_input`, `Agent::dispatch_input`) and the window's
//! (`answer_agent` in `fulgurite-winit`), and holds the set equal to the
//! table's rows, both ways. A name the window's `match` answers must be
//! classed as the window's, and one the agent's answer must not.
//!
//! **A method that sends text is marked** (M100/T100.9,
//! R-o-agent-reload-macros-2): an agent router arm whose body reads a
//! `text` parameter (`.get("text")`, `["text"]`) names a method that must
//! be in `fulgurite_agent::TEXT_METHODS`, and every name there must be such
//! an arm. `crates/fulgurite-shell/tests/text_methods.rs` sends each marked
//! method every line break into a single-line and a multi-line field.
//!
//! **What it cannot see** (the index's limits): a name routed by a
//! function the routers call with a computed string, or inside a macro's
//! tokens (`matches!`): the routers use neither for routing, and a name
//! only a macro routes would read as a row nobody routes, which fails.

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_routed_method_has_a_row_and_every_row_is_routed() {
    scans::methods::every_routed_method_has_a_row_and_every_row_is_routed(&workspace_root());
}
