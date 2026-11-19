//! **The shell knows whether it was built with debug assertions, and this
//! workspace builds it without** — M92/T92.25 (R-g-feat-5, R-g-deps-6).
//!
//! The root manifest's `[profile.dev.package.fulgurite-shell]` turns them
//! off, which is what makes a debug build's frames usable
//! (`docs/results-frame-cost.md`, "A consumer's dev build"). Two things
//! follow, and this one test holds both:
//!
//! - **By default it expects `false`.** Delete the override and every
//!   dev build here is tens of times slower with nothing saying so; this
//!   fails instead.
//! - **`just shell-debug-assertions` expects `true`**, by
//!   `FULGURITE_EXPECT_SHELL_DEBUG_ASSERTIONS=1`. That leg runs the whole
//!   suite in the configuration a consumer's `cargo test` gets and no
//!   other gate builds. Its `--config` line is a setup that could
//!   silently not happen (a misspelt profile key is ignored), so the leg
//!   is only a leg if this test ran and saw the assertions on.

#[test]
fn the_shell_is_built_with_the_debug_assertions_the_run_asked_for() {
    let asked = std::env::var("FULGURITE_EXPECT_SHELL_DEBUG_ASSERTIONS").ok();
    let want = asked.as_deref() == Some("1");
    println!(
        "fulgurite_shell::DEBUG_ASSERTIONS = {} (FULGURITE_EXPECT_SHELL_DEBUG_ASSERTIONS = {asked:?}, so want {want})",
        fulgurite_shell::DEBUG_ASSERTIONS
    );
    assert_eq!(
        fulgurite_shell::DEBUG_ASSERTIONS, want,
        "the shell's debug assertions are {} and this run wants them {}: without the variable, the root \
         manifest's dev-profile override is what turns them off; with it set to 1, the leg's --config is \
         what turns them on",
        if fulgurite_shell::DEBUG_ASSERTIONS { "on" } else { "off" },
        if want { "on" } else { "off" },
    );
}
