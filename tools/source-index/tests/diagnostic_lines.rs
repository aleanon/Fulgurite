//! **A window's lines go through the program's hook** — M98/T98.34
//! (`docs/plan-review-fixes-f0cbf519.md`, R-m-platform-3; its shell
//! siblings R-m-close-8).
//!
//! `Program::on_diagnostic` says the window's diagnostics go to the hook,
//! and three lines of the window crate (the tray that did not start, a
//! dropped software present, the GPU's path-mask line) and three of the
//! shell (a live `.lss` that did not read, a `FULGURITE_FONT` naming no
//! face, a source with no face) went to stderr behind it. The behaviour is
//! `crates/fulgurite-winit/src/tray.rs`'s unit test and
//! `crates/fulgurite-shell/tests/window_diagnostics.rs`.
//!
//! Here a **site** is any `eprintln!`, `eprint!`, `println!`, `print!` or
//! `dbg!` (matched by the macro path's last segment, so `std::eprintln!`
//! is one), and any path call ending in `stderr` or `stdout`
//! (`std::io::stderr()`, a `use`d alias resolved), in
//! `crates/fulgurite-winit/src` and `crates/fulgurite-shell/src`, outside
//! `#[cfg(test)]` modules and functions (a `cfg` naming the `test`
//! predicate, not a feature such as `test-hooks`). Each must carry a
//! `// stderr: <reason>` comment on its line or in the four lines above it:
//! the default hook itself, or a line that cannot wait for one.
//! `crates/fulgurite-shell/src/profile.rs` is excluded: a measurement
//! tool run by a recipe, which prints its table by design.
//!
//! **What it cannot see** (the index's limits): a print a macro emits
//! (`say!` is the hook, so its body is not a site), a write through a
//! handle obtained elsewhere (`std::fs::File` on fd 2), and a library the
//! crates call that prints. Whether a reason is true is the reader's.

// cannot-see: call.macro_tokens -- a call inside a macro whose tokens do not
// parse as expressions (`m!(a => f(a))`): the index reads macro arguments
// only as an expression list (the crate doc, "What it cannot see").

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_print_in_the_window_and_shell_is_the_hook_or_says_why() {
    scans::diagnostic_lines::every_print_in_the_window_and_shell_is_the_hook_or_says_why(&workspace_root());
}
