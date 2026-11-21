//! **The window's diagnostics go through the program's hook** —
//! M92/T92.68 (R-g-desk-13).
//!
//! `Program::on_diagnostic` replaces stderr for every line the window
//! prints. This is its implementation outside the crate that defines it
//! (the plan's rule 4): a hook that writes each line to stdout behind a
//! marker. The line it is shown with is the one every run without a
//! display says: the event loop cannot open. The test runs itself again
//! as a child with no display (`DISPLAY` and `WAYLAND_DISPLAY` removed),
//! and reads what went where:
//!
//!   the hook's lines N (bound >= 1), the refusal on stderr: present/absent (bound absent)
//!
//! So a window that printed straight to stderr fails both ways at once.
//!
//! `harness = false`, because winit opens its event loop on the main
//! thread only; `--list` answers in libtest's terse format, as
//! `agent_transport.rs` does, so `scripts/check_test_counts.sh` counts it.

use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;
use fulgurite_winit::{application, Run};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    shown: Label,
}

#[derive(Default, fulgurite::Reloadable)]
struct Quiet {
    #[reload(fresh)]
    ui: Ui,
}

impl App for Quiet {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self {
        self
    }
    type Tree = Ui;
    type Msg = ();
    fn tree(&self) -> &Ui {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut Ui {
        &mut self.ui
    }
    fn apply(_: &mut Self, _: ()) -> bool {
        false
    }
}

fn hook(line: &str) {
    println!("HOOK: {line}");
}

const CHILD: &str = "FULGURITE_DIAGNOSTIC_HOOK_CHILD";

fn main() {
    // nextest lists twice, the second time with `--ignored`: the test is
    // not an ignored one, so that list is empty, or nextest skips it.
    if std::env::args().any(|a| a == "--list") {
        if !std::env::args().any(|a| a == "--ignored") {
            println!("a_program_s_hook_takes_the_window_s_diagnostics: test");
        }
        return;
    }
    if std::env::var(CHILD).is_ok() {
        let ran = application(Quiet::default).title("quiet").on_diagnostic(hook).run();
        println!("RAN: {}", if ran.is_err() { "error" } else { "ok" });
        return;
    }
    let me = std::env::current_exe().expect("the test binary");
    let out = std::process::Command::new(me)
        .env(CHILD, "1")
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("FULGURITE_AGENT_ADDR")
        .output()
        .expect("the child ran");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let hooked: Vec<&str> = stdout.lines().filter_map(|l| l.strip_prefix("HOOK: ")).collect();
    let on_stderr = stderr.lines().any(|l| l.starts_with("fulgurite: "));
    let ran = stdout.lines().find_map(|l| l.strip_prefix("RAN: ")).unwrap_or("absent");
    println!(
        "the hook's lines {} (bound >= 1): {hooked:?}; a `fulgurite: ` line on stderr: {on_stderr} (bound false); \
         run answered {ran} (want error)",
        hooked.len()
    );
    assert_eq!(ran, "error", "setup: with no display the run did not fail, so nothing was said");
    assert!(!hooked.is_empty(), "the window's refusal did not reach the program's diagnostic hook");
    assert!(hooked.iter().all(|l| l.starts_with("fulgurite: ")), "a hooked line lost its prefix: {hooked:?}");
    assert!(!on_stderr, "the window printed to stderr past the hook: {stderr}");
    println!("diagnostic_hook: ok");
}
