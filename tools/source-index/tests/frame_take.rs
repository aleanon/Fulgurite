//! **A buffer the frame path keeps is never taken, by declared type** —
//! M98/T98.15 (`docs/plan-review-fixes-f0cbf519.md`, R-m-platform-4,
//! R-m-gates-5).
//!
//! `after_dispatch` delivered visibility changes with
//! `mem::take(self.view_pending)`, which moved the `Vec` out and freed it,
//! so the next change allocated again (M96/T96.12). M97/T97.13 widened
//! `scripts/check_frame_take.sh` to five spellings, and R7 found three more
//! it passed (`mem::swap(pending, &mut Vec::new())`, `.take()` on an
//! `Option<Vec<_>>` field, `drain(0..).collect()`) and a put-back it
//! accepted that frees all the same (`self.pending = Vec::new()`). Widening
//! a regex one spelling at a time does not converge, so this scan reads the
//! **declared types** instead.
//!
//! A **buffer place** is a field whose declared type (through references
//! and `type` aliases) is a `Vec`, a `VecDeque`, a `String`, an `Option`
//! of one, or a workspace struct (not generic) with a field that is one,
//! transitively (`ShadowScratch`, a GPU frame's scratch), reached as `self.f`, `p.f`, a tuple struct's `self.0` (R-o-close-1) or deeper (each step's struct read
//! from the index), or a parameter declared `&mut` one. In the frame's
//! four crates (`fulgurite`, `fulgurite-shell`, `fulgurite-wgpu`,
//! `fulgurite-winit`), a **take** of one is
//!
//! - `mem::take`, `mem::replace` or `Option::take` on it, by any path or
//!   import (`File::resolve`), or `.take()` on an `Option` of a buffer;
//! - `mem::swap` of it with anything that is not another buffer place (two
//!   kept buffers exchanged is double-buffering, and frees nothing);
//! - `.drain(<any range>)` on it whose chain ends in a `collect`, called
//!   as a method or by path (`Vec::drain(&mut self.f, ..).collect()`,
//!   M100/T100.13), or `.split_off(..)` on it (both allocate whatever
//!   happens after);
//! - a **reassignment** of it (`self.pending = Vec::new();`) with no take
//!   of the same place before it in the function: the kept allocation is
//!   dropped, and nothing can put it back (M100/T100.13, R-o-gates-2; a
//!   reassignment after a take is that take's put-back, judged below);
//! - and `&mut` it handed to a **workspace** function that takes its
//!   parameter, judged by scanning that callee's body, transitively: an
//!   `_into` function that clears and refills is in-place reuse, not a take.
//!
//! A take passes when the binding it produced (`let v = mem::take(..)`, or
//! the local it was swapped with) is put back into the same place in that
//! function (`place = v`, or swapped or replaced back); **a fresh value put
//! back (`self.pending = Vec::new()`) is not the binding, and fails**. A
//! drain-collect, a `split_off` and a reassignment pass only with a reason. Any take may
//! carry `// take: <reason>` on its line or the two above, saying why it
//! keeps no buffer a frame reuses.
//!
//! **What it cannot see**: a place whose type is not declared where it is
//! read (an untyped `let r = &mut self.f;`), a method of an external type
//! (`Vec::truncate` frees nothing; `shrink_to_fit` frees, and is not a
//! take), a callee reached through a trait object or a function pointer,
//! and what a callee does to capacity beyond these shapes. The behaviour
//! is `crates/fulgurite-shell/tests/alloc_gate.rs`, and it stays the
//! backstop (M100's Q2): one arm per event kind and per host entry, at
//! zero allocations and frees in steady state.

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn the_frame_path_takes_no_kept_buffer() {
    scans::frame_take::the_frame_path_takes_no_kept_buffer(&workspace_root());
}
