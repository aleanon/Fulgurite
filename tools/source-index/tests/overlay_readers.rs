//! **Every reader of an overlay sink is a known one, where the index can
//! tell** — M98/T98.14 (`docs/plan-review-fixes-f0cbf519.md`, R-m-gates-4).
//!
//! Overlay rules about focus must ask for the topmost **non-passive**
//! overlay (`pass::top_active`): a tooltip opens whenever its control has
//! keyboard focus, so the topmost entry of any kind is often passive
//! (R-j-frame-2, -3). `scripts/check_overlay_top.sh` refused the shapes of
//! a last-entry read it knew (`<ov>.len() - 1`, `saturating_sub(1)`, ..)
//! on receivers named like a sink (`ov`, `*overlay*`), so
//! `sink.entry(sink.len() - 1)`, `ov.entry(ov.len() - 1usize)` and
//! `(0..ov.len()).map(|k| ov.entry(k)).last()` all passed (R7's probe:
//! "last-entry reads 1 (Escape 1)" before and after). Matching sink
//! methods by name alone cannot replace it: `len` and `entry` are also
//! `Vec::len` and `HashMap::entry`, and the index has no receiver types.
//!
//! So this scan **enumerates readers, not shapes of misuse** (rule 2),
//! where the receiver's type is declared: every call of an
//! [`OverlaySink`](../../crates/fulgurite/src/overlay.rs) method (`len`,
//! `entry`, `at`, `is_empty`, `defer`, `clear`, `refused`) whose receiver is
//!
//! - a parameter or typed `let` whose type holds `dyn OverlaySink`, `impl
//!   OverlaySink`, a type that implements it (`Overlays`, `NoOverlays`), a
//!   `type` alias of one, through chains (R-o-close-2), or
//!   a generic parameter bounded by it (on the function or its `impl`);
//! - a field (`self.f`, `p.f` for a parameter `p` of a workspace struct,
//!   or a tuple struct's `self.0`, R-o-close-1)
//!   whose declared type is one of those, the struct's own generic bounds
//!   read;
//! - or a UFCS `OverlaySink::m(..)` call,
//!
//! is in a function that [`ALLOWED`] names with its reason (`top_active`,
//! the trap routine `modal_span`, the overlay machinery that paints, hits
//! and dismisses every entry), or in one with a `site: <fn>` case in
//! `crates/fulgurite-shell/tests/overlay_passive_tip.rs`, which runs its
//! rule with a passive overlay open. The members are printed.
//!
//! **What it cannot see, and what holds the rule there**: a receiver whose
//! type is not declared where the index reads it (an untyped local of a
//! concrete sink type, a sink reached through a method's return value, a
//! closure's parameter). The behaviour that holds those is the event
//! matrix's trap pass with a passive tip open over the modal
//! (`crates/fulgurite-widgets/tests/event_matrix.rs`, M97/T97.11), which
//! this scan is paired with.

// cannot-see: call.macro_tokens -- a call inside a macro whose tokens do not
// parse as expressions (`m!(a => f(a))`): the index reads macro arguments
// only as an expression list (the crate doc, "What it cannot see").

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_overlay_sink_reader_is_known() {
    scans::overlay_readers::every_overlay_sink_reader_is_known(&workspace_root());
}
