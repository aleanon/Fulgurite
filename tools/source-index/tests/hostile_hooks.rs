//! **The hostile widget implements every `Node` hook a widget author
//! writes** — M98/T98.4's index half (`docs/plan-review-fixes-f0cbf519.md`,
//! R-m-shell-1, rule 13).
//!
//! `crates/fulgurite-shell/tests/session_guard.rs` runs every `Session`
//! entry against a session whose application and widget hooks panic when
//! armed, and classes each entry by whether it reached one. That proves
//! only what its hooks cover: a `Node` method the hostile widget leaves to
//! its provided body runs nothing that can panic, so an entry reaching it
//! unguarded would read "unreached" and pass.
//!
//! So here every method of `trait Node` (read from the core's source, not
//! listed) must be either
//!
//! - **overridden in `impl Node for Hostile`** with a body that calls
//!   `fire("<its own name>")`, or
//! - **written by `leaf_common!`** (the framework's macro every leaf uses,
//!   read with the macros it invokes), which is framework code: a widget
//!   author does not write it. Its `observe_walk` calls `Node::observe`,
//!   which is the hostile's.
//!
//! **What it cannot see**: a hook reached through another trait (the
//! application's hooks are `App`'s, listed in the test by hand), and
//! whether an entry's setup puts the session where a hook is reachable,
//! which is the behaviour test's.

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn the_hostile_widget_overrides_every_node_hook() {
    scans::hostile_hooks::the_hostile_widget_overrides_every_node_hook(&workspace_root());
}
