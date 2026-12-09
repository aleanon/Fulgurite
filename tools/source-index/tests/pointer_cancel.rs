//! **Every release receiver names its cancel** — M98/T98.13
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-gates-3).
//!
//! `Event::PointerCancel` ends a gesture and activates nothing (M44/T44.4):
//! the pass clears the press and tells the capture holder, which may keep
//! drag state of its own (R5 found `Drag` and `PullToRefresh` keeping
//! theirs). `scripts/check_pointer_cancel.sh` found a release by the shape
//! of its pattern (`PointerUp { .. }`, or one followed by `=>`, `|`, a
//! guard or an `if let`'s `=`), so a pattern naming every field inside a
//! tuple, an `Option` or `matches!` was no release at all (R7's probe: 21
//! sites before and after the plant).
//!
//! Here a **receiver** is a function that is handed an event: an
//! `on_event`, a `feed`, any function with a parameter whose type holds an
//! `Event` (`&Event`, `Option<&Event>`, any path, `use` renames), or a
//! method of `Event` itself taking `self`. It is a **release
//! receiver** when its tokens, macro bodies included, name `PointerUp`
//! (or a `use` rename of it), whatever pattern surrounds the name. It must
//! name `PointerCancel` too, or carry a `// pointer-cancel: <reason>`
//! comment in its body saying why a cancel leaves it nothing to undo.
//! Senders (the translation layer, the driver, the agent) build events and
//! take none, so they are not receivers and need no entries.
//!
//! **The claim is "names it", not "handles it"**: an arm
//! `Event::PointerCancel { .. } => false` passes. The behaviour is the
//! event matrix's `cancel` sweep (`crates/fulgurite-widgets/tests/event_matrix.rs`)
//! for every catalogue receiver it reaches; this scan stays for the ones
//! it cannot (M97 Q9: `fulgurite::drag::Drag`, `gesture.rs`). And a
//! receiver of a type that names a cancel must have a behaviour case, a
//! `// cancel: <Type>` marker in a test under `crates/*/tests`.
//!
//! **What it cannot see** (the index's limits): a receiver a macro emits,
//! and an event reached through a parameter typed otherwise (a generic
//! `T` that is an `Event`, a field of a struct handed in).

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_release_receiver_names_its_cancel() {
    scans::pointer_cancel::every_release_receiver_names_its_cancel(&workspace_root());
}
