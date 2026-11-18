//! **A timer reaches an application with no `std`** — M92/T92.31
//! (`docs/seams-decision.md` §3, R-g-critic-2).
//!
//! `fixtures/embedded` depends on the core with `default-features =
//! false`, so `cargo test -p embedded` builds `fulgurite::deferred`
//! without `std` and without `alloc` (`just thumb` runs it under
//! `FULGURITE_REQUIRE_NOSTD=1`). The session is the fixture library's
//! own, and `fwq` runs the same function under qemu
//! (`scripts/check_stack.sh` reads its `timer:` line).
//!
//! No real clock: the loop sleeps to the timers' own deadline and
//! advances by exactly that, so the count is arithmetic.

use embedded::{clock_session, Checksum, Clock, Fresh, WideClock, CLOCK_NODES, KIND_TICK, TICK_MS};
use fulgurite::{pass, App, NodeState, Style};

fn session(period_ms: f32, total_ms: f32) -> (embedded::ClockRun, Clock) {
    session_of::<Clock>(period_ms, total_ms)
}

/// The session over either clock: `clock_session` is generic and names
/// no capacity, so the one-slot and the eight-slot application run the
/// same code.
fn session_of<C: App + Fresh>(period_ms: f32, total_ms: f32) -> (embedded::ClockRun, C) {
    let mut clock = C::fresh();
    let mut st = [NodeState::default(); CLOCK_NODES];
    let mut sty = [Style::default(); CLOCK_NODES];
    let mut out = Checksum::default();
    pass::default_styles_into(clock.tree(), &mut sty);
    let run = clock_session(&mut clock, &mut st, &sty, &mut out, period_ms, total_ms);
    (run, clock)
}

/// Over 3,000 simulated ms one 120 ms timer runs its handler 25 times.
///
/// Shown red by making `deferred::fire` advance the timers by nothing
/// (the deadline never moves): "handler ran 0 times over 3000 ms (bound
/// 25)", with the 25 wakes still counted. And by making
/// `deferred::drain` skip `App::now`: 0 ticks, 25 unanswered.
#[test]
fn a_120_ms_timer_runs_its_handler_25_times_in_3000_ms() {
    let (run, clock) = session(TICK_MS, 3000.0);
    println!(
        "timer: handler ran {} times over 3000 ms (bound 25); {} wakes, {} frames, {} unanswered",
        run.ticks, run.wakes, run.frames, run.unanswered
    );
    // The setup: the loop did wake on the timer's deadline, 25 times.
    assert_eq!(run.wakes, 25, "the loop slept to the deadline 25 times");
    assert_eq!(run.ticks, 25, "handler ran {} times over 3000 ms (bound 25)", run.ticks);
    assert_eq!(run.unanswered, 0, "every firing was answered by `App::now`");
    // Each firing reached the screen in the frame that drained it: the
    // first frame, then one per tick, and the label says the count.
    assert_eq!(run.frames, 26, "one frame per firing, after the first");
    assert_eq!(clock.ticks, 25, "and the application counted them");
    assert_eq!(clock.ui.readout.text.get().as_str(), "25");
    assert!(clock.outbox.is_empty() && clock.outbox.refused() == 0);
    assert_eq!(run.refused, fulgurite::deferred::Refusals::default(), "nothing was turned away");
}

/// **The table is as large as the application made it, and a full one
/// says so** — M92/T92.36. `Clock` holds one timer slot; `WideClock`
/// eight. A second timer is refused by the first and taken by the
/// second, and the refusal is a count the host reads, not a timer that
/// silently never fires.
///
/// Shown red by having `AnyTimers::every` overwrite the last slot when
/// full instead of refusing: "refused 0 (bound 1)".
#[test]
fn a_one_slot_table_refuses_the_second_timer_and_counts_it() {
    let (_, mut one) = session(TICK_MS, 0.0);
    let (_, mut eight) = session_of::<WideClock>(TICK_MS, 0.0);
    println!(
        "timer tables: Clock {} slot(s), {} B; WideClock {} slots, {} B (the difference is {} B, seven slots)",
        one.timers.capacity(),
        core::mem::size_of_val(&one.timers),
        eight.timers.capacity(),
        core::mem::size_of_val(&eight.timers),
        core::mem::size_of_val(&eight.timers) - core::mem::size_of_val(&one.timers),
    );
    assert_eq!((one.timers.capacity(), eight.timers.capacity()), (1, 8), "setup: the two tables differ");
    assert_eq!((one.timers.len(), eight.timers.len()), (1, 1), "setup: the session started one timer in each");

    let (took_one, took_eight) = (one.timers.every(KIND_TICK, 99, 50.0), eight.timers.every(KIND_TICK, 99, 50.0));
    let refused = fulgurite::deferred::refusals(&mut one).timers;
    println!("a second timer: one slot took it {took_one}, refused {refused} (bound 1); eight slots took it {took_eight}");
    assert!(!took_one, "a full table refuses");
    assert_eq!(refused, 1, "refused {refused} (bound 1)");
    assert_eq!(one.timers.len(), 1, "and the timer that was running still is");
    assert_eq!(one.timers.earliest(), Some(TICK_MS), "at its own period");
    assert!(took_eight, "eight slots have room");
    assert_eq!(fulgurite::deferred::refusals(&mut eight).timers, 0);
}

/// The same session on eight slots runs the handler the same 25 times:
/// the capacity changes what is refused, not what fires.
#[test]
fn eight_slots_tick_like_one() {
    let (run, clock) = session_of::<WideClock>(TICK_MS, 3000.0);
    assert_eq!((run.ticks, clock.ticks, run.wakes), (25, 25, 25));
}

/// The count follows the period and the span, so 25 is not a constant
/// the session happens to return.
#[test]
fn the_count_is_the_span_over_the_period() {
    for (period, total, want) in [(120.0, 3000.0, 25), (120.0, 119.0, 0), (1000.0, 3000.0, 3), (16.0, 3000.0, 187)] {
        let (run, _) = session(period, total);
        assert_eq!(run.ticks, want, "{period} ms over {total} ms");
    }
}
