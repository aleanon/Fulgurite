//! **Every store a renderer keeps says what bounds its bytes, found by
//! declared type** — M98/T98.16 (`docs/plan-review-fixes-f0cbf519.md`,
//! R-m-gpu-1, R-m-gates-8).
//!
//! The GPU's placed-run cache was bounded by count while an entry was as
//! large as its run, and one changing 2,000-character run kept 186.8 MB
//! (M96/T96.11, R-j-gpu-2). `scripts/check_cache_bounds.sh` held every map
//! field to a `bound:` line by the spelling of its type, and R7 planted five
//! it could not read (a `VecDeque<Vec<u8>>`, a field typed through `type
//! Kept = HashMap<..>`, a `hashbrown::HashMap`, a `String`, a `Vec` of a
//! struct that owns a buffer), and found it read one of `RunStore`'s four
//! growing stores.
//!
//! A **store** here is a struct field in the renderers' sources
//! (`crates/fulgurite-wgpu/src`, `crates/fulgurite-shell/src`) whose
//! declared type, through `type` aliases and any wrapper (`Mutex`,
//! `RwLock`, `RefCell`, `Cell`, `Option`, `Arc`, `Rc`, `Box`), by any path,
//! is a **collection** (a map, a set, a `Vec` or a `VecDeque` of anything),
//! a `String`, or a struct declared outside these sources that holds one,
//! transitively, **however the field is declared**: its line is its `syn`
//! span's (the index's `field_lines`), so a tuple field, a field on its
//! struct's own line, one after an attribute on the same line and one
//! behind `pub(in path)` are stores too (M100/T100.16, R-o-gpu-6: a text
//! search for `name:` at a line's start skipped all four), and a field with
//! no line is counted and refused. Each
//! must carry `bound:` in the comment block above it, naming what bounds
//! its bytes: a byte budget, an atlas's texels, a key set the application
//! owns, a per-frame clear, or a size fixed at construction. **A `Vec` is a
//! store whatever its element** (R-m-gates-8): `RunStore`'s `runs` and
//! `placed` are `Vec`s of plain values and grow as its index does, and a
//! rule that read only a `Vec` of buffer owners read one of its four.
//!
//! **What it cannot see**: `static`s (held where they are fed:
//! `tests/font_sharing.rs`, `tests/lss_live.rs`), a field a macro writes,
//! and whether the `bound:` line is true. That is the churn gates'
//! (`crates/fulgurite-shell/tests/churn.rs`,
//! `crates/fulgurite-wgpu/tests/churn.rs`): the live heap's growth a frame,
//! fitted by least squares, over frames of text, images, paths, glass,
//! gradients and resizes.

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_store_a_renderer_keeps_says_its_bound() {
    scans::cache_bounds::every_store_a_renderer_keeps_says_its_bound(&workspace_root());
}
