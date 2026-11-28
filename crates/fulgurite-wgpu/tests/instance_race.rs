//! **Instances made and dropped on several threads at once do not crash
//! the process** — R-g-close-82 (2026-11-28).
//!
//! On NVIDIA's Linux driver, two threads creating Vulkan instances
//! together *after an instance in the process has been destroyed* crash
//! it: one is inside the driver's ICD negotiation (an X round trip), and
//! the other calls a null pointer in the loader's `vkCreateInstance`.
//! `tests/downlevel.rs`, whose three tests each make and drop a `Gpu` and
//! then make another, died that way about once in 30 runs. Creation alone
//! on a process's first instances did not crash in 150 processes, so the
//! trigger is destroy-then-create, and each child here loops: four
//! threads, released together by a barrier, each open an instance through
//! the crate ([`fulgurite_wgpu::adapters_on`], the look `Prefer::Auto`
//! takes) and drop it, six times over.
//!
//! A crash ends the process, so every trial is a fresh child: this test
//! runs its own binary again with `INSTANCE_RACE_CHILD` set. Every child
//! must exit 0, and must have opened every instance it was asked to (the
//! crate's own count, `instances_with`), or the race was not run. With
//! the crate's creation lock removed, every child crashed (see
//! `docs/results-gpu.md`, "Instances are created one at a time").
//!
//! Nothing here is judged on time: the barrier sets the overlap up, and
//! a child that the race does not reach is a pass the setup check refuses.
//!
//! Skips without a Vulkan adapter under a plain `cargo test`; `just gpu`
//! sets FULGURITE_REQUIRE_GPU=1, under which a missing one fails.

use std::process::Command;
use std::sync::{Arc, Barrier};

use fulgurite_shell::program::GpuApis;

const THREADS: usize = 4;
const ROUNDS: usize = 6;
const TRIALS: usize = 20;
const NAME: &str = "instances_made_and_dropped_on_four_threads_do_not_crash";

/// One child process: `THREADS` threads, each opening and dropping a
/// Vulkan instance `ROUNDS` times, all released together.
fn child() {
    let before = fulgurite_wgpu::instances_with(GpuApis::VULKAN);
    let gate = Arc::new(Barrier::new(THREADS));
    let workers: Vec<_> = (0..THREADS)
        .map(|_| {
            let gate = gate.clone();
            std::thread::spawn(move || {
                gate.wait();
                (0..ROUNDS).filter(|_| !fulgurite_wgpu::adapters_on(GpuApis::VULKAN).is_empty()).count()
            })
        })
        .collect();
    let listed: usize = workers.into_iter().map(|w| w.join().expect("a worker panicked")).sum();
    let opened = fulgurite_wgpu::instances_with(GpuApis::VULKAN) - before;
    println!("child: opened {opened}, listed an adapter {listed} of {}", THREADS * ROUNDS);
}

#[test]
fn instances_made_and_dropped_on_four_threads_do_not_crash() {
    if std::env::var_os("INSTANCE_RACE_CHILD").is_some() {
        child();
        return;
    }
    let vulkan = !fulgurite_wgpu::adapters_on(GpuApis::VULKAN).is_empty();
    if !vulkan {
        assert!(
            !std::env::var("FULGURITE_REQUIRE_GPU").is_ok_and(|v| v == "1"),
            "FULGURITE_REQUIRE_GPU=1 but no Vulkan adapter (FULGURITE_ALLOW_SKIP=1 on the recipe to skip)"
        );
        eprintln!("gpu: no Vulkan adapter — skipping (this is a supported configuration)");
        return;
    }
    let exe = std::env::current_exe().expect("the test binary's own path");
    let whole = format!("child: opened {n}, listed an adapter {n} of {n}", n = THREADS * ROUNDS);
    let mut crashed = Vec::new();
    let mut ran = 0;
    for trial in 0..TRIALS {
        let out = Command::new(&exe)
            .args(["--exact", NAME, "--nocapture", "--test-threads=1"])
            .env("INSTANCE_RACE_CHILD", "1")
            .output()
            .expect("setup: the child ran");
        if String::from_utf8_lossy(&out.stdout).contains(&whole) {
            ran += 1;
        }
        if !out.status.success() {
            crashed.push((trial, out.status));
        }
    }
    println!(
        "{TRIALS} child processes, {THREADS} threads x {ROUNDS} instances each: {} crashed, {ran} opened and listed all {}",
        crashed.len(),
        THREADS * ROUNDS
    );
    assert!(
        crashed.is_empty(),
        "instances made and dropped on {THREADS} threads crashed {} of {TRIALS} processes: {crashed:?}",
        crashed.len()
    );
    // Setup: every child really opened every instance, so the race was run.
    assert_eq!(ran, TRIALS, "setup: a child did not open and list all {} instances", THREADS * ROUNDS);
}
