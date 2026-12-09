//! **Every caller of `caret::spans` passes line ends** — M98/T98.12
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-widgets-text-4).
//!
//! `caret::spans` gives a line-final cluster its trailing edge from its
//! `ends` argument; a caller passing none leaves the last glyph of every
//! line untinted (R-j-text-2). M96's scan read the top level of the
//! widgets crate's `src/` for the text `caret::spans(` and judged the ends
//! by whether the third comma-split argument was the text `&[]`, so an
//! alias (`use crate::caret::spans as tint`), a bare import, a file in a
//! subdirectory and an empty slice spelled otherwise all passed (R7's
//! probe: `planted.rs found: False`).
//!
//! **The behaviour is `crates/fulgurite-shell/tests/selection_tint_sweep.rs`**:
//! every catalogue node that Ctrl+A leaves holding selected text, painted
//! wrapped under the pinned face and judged by its pixels. This scan is
//! kept for what that sweep cannot reach, and it says which:
//!
//! - **every call**, found by the index (through `use` renames, in any
//!   directory under `crates/*/src`, inside macro arguments), passes ends
//!   in one of the shapes of correct use (rule 2): a field (`&self.line_ends`,
//!   through `&`, parentheses, `[..]`, `.as_slice()` or `.as_ref()`), a
//!   non-empty array literal (`&[self.shaped_size.0]`), or a local binding
//!   (a lower-case name that is not a `const` or `static` in the index).
//!   Everything else is refused: `&[]`, `&[][..]`, `[].as_slice()`, a
//!   zero-length repeat, `Default::default()`, a `const`;
//! - **a caller outside the catalogue** (a function whose `impl` is not of a
//!   type with an `impl Node` in `fulgurite-widgets/src`, which
//!   `catalogue_rows.rs` holds to the catalogue's rows) needs a behaviour
//!   case in [`CASES`], since the sweep cannot paint it;
//! - **`caret::spans` named other than in a call** (taken as a value) is
//!   refused, since its ends cannot be read.
//!
//! **What it cannot see** (the index's limits): a call a `macro_rules!`
//! body or a `quote!` writes, and a call through a function pointer stored
//! elsewhere than where `spans` is named. The sweep holds those for every
//! catalogue widget; a local whose value is an empty slice is accepted by
//! name, and the sweep is what judges it.

// cannot-see: call.macro_tokens -- a call inside a macro whose tokens do not
// parse as expressions (`m!(a => f(a))`): the index reads macro arguments
// only as an expression list (the crate doc, "What it cannot see").

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_caller_of_caret_spans_passes_ends() {
    scans::caret_spans::every_caller_of_caret_spans_passes_ends(&workspace_root());
}
