//! **Every dispatch answer is consumed** — M98/T98.10
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-core-frame-3).
//!
//! A node that consumed an event may have changed what its layout
//! resolves, so a bounded host must mark it; a path that throws away what
//! a dispatch answered marks nothing, and paints last frame's look under
//! `Boundaries` (M96/T96.1, R-j-frame-1). The four entries
//! (`dispatch_now`, `deliver`, `dispatch_overlaid_into`,
//! `request_context_at`) are `#[must_use]`, but rustc and clippy
//! (`let_underscore_must_use`) pass `_ = f()`, `let _name = f()`, and any
//! expression that wraps the call (`let _ = !f()`, `f().then_some(())`,
//! `if f() {}`), and `scripts/check_dispatch_marks.sh` refused five
//! spellings of a discard and so passed every other one (R7's probe:
//! "calls 15, used 12", three wrappers read as used).
//!
//! **This scan lists the shapes of use, and refuses everything else**
//! (rule 2). A call to one of the four (by name, through `use` renames, by
//! method, path or UFCS, inside macro arguments too) is consumed only as:
//!
//! - an `if` or `while` condition whose branch is not empty, or an `if`
//!   with an `else` (through `!`, parentheses, and the operands of `&&` and
//!   `||`);
//! - a `match` scrutinee, or the expression of an `if let`/`while let`;
//! - the iterator of a `for` whose body is not empty and whose item is
//!   bound to a name not starting `_`;
//! - a `let` binding to a name not starting `_` that the function reads
//!   later, or an assignment to such a name or to a field;
//! - an operand of `&&`/`||`/`|`/`&` whose whole expression is consumed in
//!   one of these shapes;
//! - the argument of `assert!`/`debug_assert!`, or an operand of
//!   `assert_eq!`/`assert_ne!` and their `debug_` forms;
//! - the value a function returns (its tail or a `return`), **only when
//!   that function is itself `#[must_use]`; it then joins the scanned set**,
//!   transitively, because a function that returns the answer without
//!   `#[must_use]` lets every caller discard it in a shape rustc passes.
//!
//! Anything else is refused unless [`ALLOW`] names the function with its
//! reason (a function returning the answer unmarked: [`RETURNS`]), and there only as `#[allow(clippy::let_underscore_must_use)]
//! let _ =` (so a second, unexplained discard cannot hide behind the
//! first). And outside the pass nothing reads `.nodes().len()` of a
//! `Consumed` as a mark (R-j-frame-4: ask `Consumed::mark` and
//! `taker_since`); that half names the call chain, which is the API's.
//!
//! **`Backend::set_shaders` is held the same way**
//! ([`every_shader_refusal_is_consumed`], M99/T99.18, R-n-reload-5): its
//! answer names the shaders a backend refused, and a WGSL error builds, so
//! a discarded answer is a broken shader drawn as its fallback in silence
//! (the window's swap and install both wrote `let _refused =`). A
//! forwarding wrapper's own `set_shaders` returning it is a use, since its
//! caller is judged.
//!
//! **What it cannot see** (the index's limits): a call a macro's tokens
//! hide (a `macro_rules!` body), and a call through a function pointer or a
//! trait object, which has no name to match. The behaviour is
//! `crates/fulgurite-shell/tests/consumers_marked.rs`.

// cannot-see: call.macro_tokens -- a call inside a macro whose tokens do not
// parse as expressions (`m!(a => f(a))`): the index reads macro arguments
// only as an expression list (the crate doc, "What it cannot see").

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_shader_refusal_is_consumed() {
    scans::dispatch_answers::every_shader_refusal_is_consumed(&workspace_root());
}

#[test]
fn every_dispatch_answer_is_consumed() {
    scans::dispatch_answers::every_dispatch_answer_is_consumed(&workspace_root());
}
