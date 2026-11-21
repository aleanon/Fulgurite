//! **A second windowing host, headless, on a fake clock** — M92/T92.35
//! (R-g-trait-6; `docs/seams-decision.md` §1, "Pacing is the second
//! seam").
//!
//! The window crate's winit loop was the only host of the pacing policy,
//! which was written on winit's `ControlFlow` and on `Instant`. The
//! policy is `fulgurite::pacing` now, on plain durations, and this is
//! its second host: a loop with no window system and no real clock,
//! built on `fulgurite::driver::Driver` directly, with the fixture's
//! host parts (`embedded::Quiet`, the baked face, a checksum sink). It
//! is also the driver's second host beside the `std` `Host`, which
//! `tests/session.rs` holds to the same stream (plan §1 rule 4; T92.30's
//! kill fired, so no firmware is one).
//!
//! The loop is the one the module's rustdoc describes: run a frame, ask
//! `pacing::next`, sleep for `Next::sleep`, ask `pacing::woke` which
//! wake came due, and draw a frame only for `Wake::Frame`. The clock is
//! a `Duration` that the sleep advances by exactly what was asked, so
//! the counts are arithmetic.

use core::time::Duration;

use embedded::{Checksum, Clock, Fresh, Quiet, CLOCK_NODES, KIND_TICK, SURFACE, TICK_MS};
use fulgurite::driver::{Digest, Driver, Parts};
use fulgurite::event::InputState;
use fulgurite::pacing::{self, Asked, Next, Wake};
use fulgurite::style::Palette;
use fulgurite::{pass, App, Boundaries, NoOverlays, NodeState, Style};

/// One refresh of the display this host pretends to have.
const INTERVAL: Duration = Duration::from_micros(16_667);

/// What a run of the loop did.
#[derive(Debug, Default, PartialEq, Eq)]
struct Run {
    /// Frames drawn because a deadline came due. The first frame, drawn
    /// at 0 to have something to pace from, is not one of them.
    deadline_frames: u32,
    /// Of those, the ones whose painted stream differed from the frame
    /// before: the timer's handler reached the screen in it.
    changed_frames: u32,
    /// Polls that came due with no frame due.
    polls: u32,
    /// Times the loop slept.
    sleeps: u32,
    /// Wakes that asked for nothing.
    idle_wakes: u32,
    /// How many times the application's handler ran.
    ticks: u32,
}

/// The host: a driver, the fixture's parts, and a clock that only the
/// sleep moves.
struct Headless {
    clock: Clock,
    states: [NodeState; CLOCK_NODES],
    styles: [Style; CLOCK_NODES],
    input: InputState,
    palette: Palette,
    driver: Driver<Digest, Boundaries<16>, NoOverlays, [fulgurite::Event; 8]>,
    hooks: Quiet<Checksum>,
    sink: Checksum,
    /// Simulated time since the loop started.
    now: Duration,
    /// When the last frame started, and the two times `pacing::next`
    /// answered for it, on this host's clock. Adding a duration to its
    /// own clock is the host's half of the pacing.
    frame_start: Duration,
    frame_at: Option<Duration>,
    poll_at: Option<Duration>,
}

impl Headless {
    fn new() -> Self {
        let mut clock = Clock::fresh();
        clock.timers().expect("the clock has a timer table").every(KIND_TICK, 0, TICK_MS);
        let mut styles = [Style::default(); CLOCK_NODES];
        pass::default_styles_into(clock.tree(), &mut styles);
        Headless {
            clock,
            states: [NodeState::default(); CLOCK_NODES],
            styles,
            input: InputState::default(),
            palette: Palette::LIGHT,
            driver: Driver::default(),
            hooks: Quiet::default(),
            sink: Checksum::default(),
            now: Duration::ZERO,
            frame_start: Duration::ZERO,
            frame_at: None,
            poll_at: None,
        }
    }

    /// One frame at `self.now`, through the driver, and the pacing's
    /// answer armed on this clock. Answers the frame's fold.
    fn frame(&mut self, poll: Option<Duration>) -> (u64, Next) {
        let dt = pacing::elapsed_ms(self.now - self.frame_start);
        self.frame_start = self.now;
        let mut face = embedded::face::FACE;
        let f = self.driver.frame(
            Parts {
                app: &mut self.clock,
                styles: &mut self.styles,
                states: &mut self.states,
                input: &mut self.input,
                palette: &mut self.palette,
                size: SURFACE,
                scale: 1.0,
                insets: [0; 4],
            },
            &mut self.hooks,
            dt,
            &mut face,
            &mut self.sink,
        );
        let next = pacing::next(Asked {
            moving: f.animating,
            deferred: f.more,
            deadline: pacing::deadline(self.driver.deadline_ms(&mut self.clock, None)),
            poll,
            interval: INTERVAL,
            visible: true,
        });
        self.frame_at = next.frame_in.map(|d| self.frame_start + d);
        self.poll_at = next.poll_in.map(|d| self.frame_start + d);
        (self.driver.retain.last().0, next)
    }

    /// Run for `total` of simulated time. `poll` is how often this host
    /// checks something that is not a frame; the check never finds
    /// anything, so a poll is a wake and no frame (M91's D10).
    fn run(&mut self, total: Duration, poll: Option<Duration>) -> Run {
        let mut run = Run::default();
        let (mut last, mut next) = self.frame(poll);
        // A backlog asks at once; bounded, so a driver that always asks
        // is a failure and not a hang.
        let mut at_once = 0;
        loop {
            if next.frame_now {
                at_once += 1;
                assert!(at_once < 64, "the loop was asked for a frame at once 64 times running");
                (last, next) = self.frame(poll);
                continue;
            }
            at_once = 0;
            // Sleep to the sooner wake, or stop: nothing armed sleeps
            // until input, and this host has none.
            let Some(wake) = pacing::sooner(self.frame_at, self.poll_at) else { break };
            if wake > total {
                break;
            }
            self.now = wake;
            run.sleeps += 1;
            match pacing::woke(self.frame_at, self.poll_at, self.now) {
                Some(Wake::Frame) => {
                    let fold;
                    (fold, next) = self.frame(poll);
                    run.deadline_frames += 1;
                    run.changed_frames += (fold != last) as u32;
                    last = fold;
                }
                Some(Wake::Poll) => {
                    run.polls += 1;
                    // The check found nothing: re-arm from now.
                    self.poll_at = poll.map(|p| self.now + p);
                }
                None => {
                    // A wake nothing claimed. Consume what was slept to,
                    // so the run ends; a real loop left with a past time
                    // armed spins, which is what `just idle-count` counts.
                    run.idle_wakes += 1;
                    if self.frame_at.is_some_and(|t| t <= self.now) {
                        self.frame_at = None;
                    }
                    if self.poll_at.is_some_and(|t| t <= self.now) {
                        self.poll_at = None;
                    }
                }
            }
        }
        run.ticks = self.clock.ticks;
        run
    }
}

/// **Over 3,000 simulated ms, one 120 ms timer is 25 frames** — the
/// task's Show.
///
/// Shown red by making `pacing::woke` never answer `Wake::Frame` ("never
/// ask for a frame on a deadline wake"): "25 frames" reads 0, with one
/// sleep and one idle wake, and the handler never runs.
#[test]
fn a_120_ms_timer_is_25_frames_in_3000_ms() {
    let mut host = Headless::new();
    let run = host.run(Duration::from_millis(3000), None);
    println!(
        "headless host, 3000 ms, one {TICK_MS} ms timer: {} frames on a deadline (bound 25), {} of them changed the \
         stream, handler ran {} times; {} sleeps, {} idle wakes (bound 0), {} unanswered",
        run.deadline_frames, run.changed_frames, run.ticks, run.sleeps, run.idle_wakes, host.hooks.unanswered
    );
    assert_eq!(run.deadline_frames, 25, "{} frames over 3000 ms (bound 25)", run.deadline_frames);
    // How it got there: the loop slept to a deadline 25 times, and each
    // time it woke the wake was claimed.
    assert_eq!(run.sleeps, 25, "the loop slept to the timer's deadline 25 times");
    assert_eq!(run.idle_wakes, 0, "a wake on a deadline asked for nothing");
    // Each of those frames ran the handler and drew what it changed.
    assert_eq!(run.ticks, 25, "the handler ran once per frame");
    assert_eq!(run.changed_frames, 25, "every deadline's frame drew the new count");
    assert_eq!(host.clock.ui.readout.text.get().as_str(), "25");
    assert_eq!(host.hooks.unanswered, 0);
    assert_eq!(host.now, Duration::from_millis(3000), "the clock stopped where the last deadline was");
}

/// **A poll is a wake, not a frame** (M91/T91.43, D10), on the second
/// host as on the window: a 50 ms poll beside the 120 ms timer wakes the
/// loop twice in every period and adds no frame. A frame re-arms the
/// poll from its own start, so the polls fall 50 and 100 ms after each.
///
/// Shown red by making `pacing::woke` answer `Wake::Frame` for a poll
/// that is due: 75 frames against a bound of 25, 0 polls.
#[test]
fn a_poll_wakes_the_loop_and_draws_nothing() {
    let mut host = Headless::new();
    let run = host.run(Duration::from_millis(3000), Some(Duration::from_millis(50)));
    println!(
        "with a 50 ms poll: {} frames on a deadline (bound 25), {} polls (want 50), {} sleeps (want 75), handler ran {} times",
        run.deadline_frames, run.polls, run.sleeps, run.ticks
    );
    assert_eq!(run.polls, 50, "two polls a period for 25 periods");
    assert_eq!(run.deadline_frames, 25, "a poll drew a frame, or cost one");
    assert_eq!(run.sleeps, 75);
    assert_eq!((run.ticks, run.changed_frames), (25, 25), "the timer was not disturbed by the polls");
}
