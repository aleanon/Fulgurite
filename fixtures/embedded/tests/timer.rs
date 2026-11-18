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

use embedded::{clock_session, Checksum, Clock, CLOCK_NODES, TICK_MS};
use fulgurite::{pass, NodeState, Style};

fn session(period_ms: f32, total_ms: f32) -> (embedded::ClockRun, Clock) {
    let mut clock = Clock::new();
    let mut st = [NodeState::default(); CLOCK_NODES];
    let mut sty = [Style::default(); CLOCK_NODES];
    let mut out = Checksum::default();
    pass::default_styles_into(&clock.ui, &mut sty);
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
    assert_eq!(clock.ui.readout.text.get().as_str(), "25");
    assert!(clock.outbox.is_empty() && clock.outbox.refused() == 0);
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
