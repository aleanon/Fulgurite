//! **Every redraw the window asks is its own frame, or says why it is not**
//! — M100/T100.35 (`docs/plan-review-fixes-fc924cb5.md`, R-o-platform-4).
//!
//! A frame of the window's own presents only when it changed something
//! (`fulgurite::pacing::present_needed`, M53/T53.4); a platform redraw
//! (an Expose, a resize, an uncover) presents whatever the damage. The
//! assistive-technology arm asked a bare `Window::request_redraw`, so every
//! screen-reader action presented and none was timed as input. Here a
//! **site** is every call of `request_redraw` in
//! `crates/fulgurite-winit/src`, however it is called: a method, a path
//! call (`Window::request_redraw(w)`, `<Window>::f`, `<Window as Tr>::f`)
//! and one named by value. Each must be inside `Slot::ask_redraw` (the
//! window's own frame, which input reaches through `ask_input_redraw`) or
//! carry a `// redraw: <reason>` comment on its line or in the four lines
//! above it naming the platform request it answers or why it must present.
//! `just a11y-drive`'s `--input` leg is the behaviour.
//!
//! **What it cannot see** (the index's limits): a redraw asked through a
//! method of another name (winit's `Window` has none today), and a call a
//! macro emits. Whether a reason is true is the reader's.

// cannot-see: call.macro_tokens -- a call inside a macro whose tokens do not
// parse as expressions (`m!(a => f(a))`): the index reads macro arguments
// only as an expression list (the crate doc, "What it cannot see").

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_redraw_request_is_the_slots_own_or_says_why() {
    scans::redraw_reasons::every_redraw_request_is_the_slots_own_or_says_why(&workspace_root());
}
