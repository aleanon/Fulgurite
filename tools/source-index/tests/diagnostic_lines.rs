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
//! test code: an item compiled only under test, by the index's one reading
//! (`fulgurite_source_index::only_under_test`: `#[test]`, or a `cfg` false
//! whenever `test` is, so `cfg(not(test))` and `cfg(any(feature = "hot",
//! test))` are read, M100/T100.14, R-o-gates-3), and a file only a test
//! `mod x;` names. Each must carry a `// stderr: <reason>` comment on its
//! line or in the four lines above it, **with no other site between them**
//! (a reason binds to the next site only, M100/T100.14): the default hook
//! itself, or a line that cannot wait for one.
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

/// A reason binds to the next site only (M100/T100.14): one `// stderr:`
/// above two prints excuses the first, and the second is refused by line;
/// with a reason each, the same file passes (both directions, rule 3).
#[test]
fn a_reason_binds_to_the_next_print_only() {
    let at = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reasons");
    scans::diagnostic_lines::every_print_in_the_window_and_shell_is_the_hook_or_says_why(&at.join("each"));
    let refused = std::panic::catch_unwind(|| scans::diagnostic_lines::every_print_in_the_window_and_shell_is_the_hook_or_says_why(&at.join("shared")));
    let msg = refused.expect_err("the second print under one reason was accepted");
    let msg = msg.downcast_ref::<String>().cloned().unwrap_or_default();
    println!("refused: {msg}");
    assert!(msg.contains("program.rs:7 `eprintln!`") && !msg.contains("program.rs:5"), "refused for another reason: {msg}");
}
