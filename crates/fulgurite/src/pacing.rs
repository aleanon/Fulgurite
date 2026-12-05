//! **When a host draws next, and whether it presents** — M92/T92.35
//! (`docs/seams-decision.md` §1, "Pacing is the second seam").
//!
//! [`crate::driver::Driver`] runs one frame. What a host loop does
//! between frames is here: how long to sleep, which wake asks for a
//! frame, and whether the frame just built reaches the screen. Until
//! T92.35 this policy was written on winit's `ControlFlow` and on
//! `Instant` in the window crate, so a second windowing host had to copy
//! it.
//!
//! **Functions, not a trait, and no clock type.** Every time is a
//! [`Duration`] from the start of the frame just run. A host adds it to
//! whatever clock it has (a window's `Instant`, a firmware's tick
//! counter, a test's counter of simulated milliseconds) and folds
//! several windows itself, which are the two things only it can do.
//!
//! The loop a host writes:
//!
//! 1. Run a frame, then ask [`next`] with what the frame said
//!    ([`Asked`]).
//! 2. [`Next::frame_now`]: run another at once. Otherwise sleep for
//!    [`Next::sleep`], or until input when it is `None`.
//! 3. On waking, ask [`woke`] which wake came due. [`Wake::Frame`] is a
//!    frame; [`Wake::Poll`] is a check that asks for a frame only if it
//!    found something. **Waking is not a frame**: a host that sleeps to
//!    a deadline and does not ask [`woke`] never ticks the timer the
//!    deadline belonged to.
//! 4. After the frame, [`present_needed`] says whether to present it and
//!    [`present_retry`] whether a dropped present asks again.
//!
//! Two hosts run on this: the window crate's winit loop, and the
//! headless host on a fake clock in `fixtures/driver-gate/tests/pacing.rs`,
//! which is built on the driver directly.

use core::time::Duration;

use crate::retain::Damage;

/// What a host knows after a frame: [`next`]'s question.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Asked {
    /// The application said something is still moving
    /// ([`crate::driver::Frame::animating`]).
    pub moving: bool,
    /// More deferred work is waiting than the frame took
    /// ([`crate::driver::Frame::more`], or a host's own backlog).
    pub deferred: bool,
    /// The soonest thing with a clock: [`deadline`] of
    /// [`crate::driver::Driver::deadline_ms`]. `None` for nothing pending.
    pub deadline: Option<Duration>,
    /// When to check something that is not a frame (a live stylesheet's
    /// file). `None` for no poll.
    pub poll: Option<Duration>,
    /// One refresh of the display: what a moving frame waits.
    pub interval: Duration,
    /// **Whether anyone can see the surface** — M92/T92.67 (R-g-desk-6):
    /// false while the platform says it is fully covered or minimised. A
    /// hidden surface's moving frame waits for nothing but its deadline,
    /// so an animation stops and a timer keeps firing; and
    /// [`present_needed`] presents none of its frames.
    pub visible: bool,
}

/// What the host does next: [`next`]'s answer. Both times are from the
/// start of the frame [`Asked`] described.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Next {
    /// Ask for another frame at once: a deferred backlog.
    pub frame_now: bool,
    /// When the next frame is due without input: the deadline, or one
    /// interval for a moving frame if that is sooner. `None`: no frame
    /// until input.
    pub frame_in: Option<Duration>,
    /// When the poll is due. `None`: no poll.
    pub poll_in: Option<Duration>,
}

impl Next {
    /// How long to sleep: the sooner of the two wakes. `None` sleeps
    /// until input.
    pub fn sleep(&self) -> Option<Duration> {
        sooner(self.frame_in, self.poll_in)
    }
}

/// Which wake came due: [`woke`]'s answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wake {
    /// A frame is due: its deadline passed, or a moving frame's interval.
    Frame,
    /// The poll is due and no frame is: check, and ask for a frame only
    /// if the check found something (M91/T91.43, D10).
    Poll,
}

/// **When an animating host draws next** — the M56 merge, and
/// M91/T91.41 (R-winit-5, D7).
///
/// **Every moving frame waits one display interval from its start**,
/// presented or not and on every backend, unless an earlier deadline
/// wins. Only a deferred backlog asks at once: it is drained a capped
/// amount per frame (M28/T28.2) and is not display-bound.
///
/// - A frame that presented nothing ([`present_needed`], M53/T53.4)
///   costs almost nothing, so asking at once spins the loop at the CPU's
///   rate for as long as the application says it is moving without
///   changing a pixel. A toast's countdown (M57/B34) is exactly that.
/// - A frame that presented is not paced by its present on any backend
///   a window can rely on: a software surface is not vsynced, and a GPU
///   swapchain's FIFO waits only for vblanks the display server
///   delivers. `docs/results-frame-cost.md` has the two rates measured
///   before the deadline applied everywhere (R-winit-5, R-close-7).
///
/// Nothing moving and nothing deferred leaves the deadline as the next
/// frame. **Nor does a hidden surface's motion** (M92/T92.67,
/// R-g-desk-6): until then an animating window covered by another, or
/// minimised, ticked, rastered and presented at the display's rate for
/// nobody. Its timers still wake it, through the deadline.
pub fn next(a: Asked) -> Next {
    let paced = a.moving && !a.deferred && a.visible;
    let frame_in = if paced { sooner(a.deadline, Some(a.interval)) } else { a.deadline };
    Next { frame_now: a.deferred, frame_in, poll_in: a.poll }
}

/// **When a frame input asked for is drawn** — M92/T92.67 (R-g-desk-7).
///
/// `since_present` is how long ago the surface last presented, `None`
/// for never. Input that comes within one `interval` of a present waits
/// for the rest of it; anything later draws at once (`None`). So a drag
/// or a hover sweep presents at most once an interval, as an animation
/// does ([`next`]), and an isolated click, which follows no recent
/// present, is not delayed at all. The events themselves are posted when
/// they come: only the frame waits. Until T92.67 every motion's frame was
/// drawn and presented, and a 1 kHz drag presented 928 times a second on
/// a 60 Hz display (`docs/results-frame-cost.md`, "A drag at 1 kHz").
pub fn input_wait(since_present: Option<Duration>, interval: Duration) -> Option<Duration> {
    match since_present {
        Some(s) if s < interval => Some(interval - s),
        _ => None,
    }
}

/// **One display interval, as a moving frame waits it** — M92/T92.56
/// (R-g-mob-11).
///
/// `rate` is one refresh of the display, when the platform reports one:
/// that is the interval, on every backend ([`next`]). With no rate,
/// [`FALLBACK_INTERVAL`], 60 Hz's, **on every backend** (M92/T92.80's
/// close, R-g-close-66): T92.56 let a backend that said its present waits
/// for the refresh pace itself (`ZERO`), and on a server that sends no
/// vblank (Xephyr) the GPU's FIFO did not wait, so a moving frame
/// presented 208.5 times a second against a bound of 75. A backend's
/// claim to wait for vblank is not trusted for pacing, as M91's
/// R-close-7 ruled for the deadline.
pub fn interval(rate: Option<Duration>) -> Duration {
    rate.unwrap_or(FALLBACK_INTERVAL)
}

/// The interval a moving frame waits when the platform reports no rate:
/// 60 Hz's.
pub const FALLBACK_INTERVAL: Duration = Duration::from_micros(16_667);

/// A deadline in milliseconds, as a [`Duration`]: the frame clocks'
/// unit ([`crate::driver::Driver::deadline_ms`]) into the pacing's.
///
/// **Fallible, because a timer accepts any finite positive period**
/// (R7-F10): a panicking float-to-`Duration` conversion took the window
/// loop down on a period above about 1.8e22 ms. A deadline too far away
/// to count in nanoseconds (about 584 years) is `None`, which is what a
/// timer that far away means in practice. A negative one is due now.
///
/// **Whole milliseconds as an integer, not through seconds.**
/// `ms / 1000` is inexact in `f32` for almost every period (0.12 s is
/// not 120 ms), and a host on a fake clock that slept a hair short of a
/// timer's period would draw a frame in which the timer was not yet
/// due. A whole number of milliseconds converts exactly, and
/// [`elapsed_ms`] takes it back exactly below 2^24 ms (about 4.6
/// hours), where `f32` still counts every one. No `f64`, which the
/// firmware gate holds at zero.
pub fn deadline(ms: Option<f32>) -> Option<Duration> {
    let ms = ms?.max(0.0);
    // The cast saturates, so an infinite or enormous period fails the
    // multiplication and is no deadline.
    let whole = ms as u64;
    let ns = whole.checked_mul(1_000_000)?;
    let part = ((ms - whole as f32) * 1_000_000.0) as u64;
    Some(Duration::from_nanos(ns.saturating_add(part)))
}

/// A [`Duration`] a host slept, in the milliseconds
/// [`crate::driver::Driver::tick`] and [`crate::driver::Driver::frame`]
/// take: [`deadline`]'s inverse.
pub fn elapsed_ms(d: Duration) -> f32 {
    d.as_secs() as f32 * 1000.0 + d.subsec_nanos() as f32 / 1_000_000.0
}

/// The sooner of two times, where `None` is never. Generic so a host
/// folds its windows' instants with the same rule [`Next::sleep`] folds
/// durations with.
pub fn sooner<T: Ord>(a: Option<T>, b: Option<T>) -> Option<T> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, None) => a,
        (None, b) => b,
    }
}

/// **Which wake is due at `now`** — M47/T47.1: a deadline that has
/// passed asks for a frame.
///
/// `frame_at` and `poll_at` are [`Next`]'s two times on the host's own
/// clock, and `now` a reading of it; any ordered type serves (a
/// `Duration` since the frame's start, an `Instant`).
///
/// **A frame wins over a poll due with it**: the frame re-arms the poll
/// from its own start. A host consumes the wake it acted on (clears the
/// time it stored), because a past time left armed spins the loop
/// wherever the platform holds the frame back.
pub fn woke<T: Ord + Copy>(frame_at: Option<T>, poll_at: Option<T>, now: T) -> Option<Wake> {
    if frame_at.is_some_and(|t| now >= t) {
        Some(Wake::Frame)
    } else if poll_at.is_some_and(|t| now >= t) {
        Some(Wake::Poll)
    } else {
        None
    }
}

/// How many dropped presents in a row [`present_retry`] asks again for.
pub const MAX_PRESENT_RETRIES: u32 = 3;

/// **Whether a dropped present asks for another frame** — M47/T47.4
/// (R7-F7).
///
/// An idle host asks for no frame of its own, so a present the surface
/// refused (outdated, lost, timed out) would leave it unpainted until
/// input arrived. On a drop this asks again, up to
/// [`MAX_PRESENT_RETRIES`] in a row, so a surface that never comes back
/// cannot spin the loop; a present that lands resets the count. `streak`
/// is the host's, one per surface. It reads `MAX_PRESENT_RETRIES + 1` on
/// the drop that is first left alone, which is when a host says so.
pub fn present_retry(dropped: bool, streak: &mut u32) -> bool {
    if !dropped {
        *streak = 0;
        return false;
    }
    *streak = streak.saturating_add(1);
    *streak <= MAX_PRESENT_RETRIES
}

/// **Whether a frame is presented** — M53/T53.4
/// (`docs/plan-frame-cost.md` §2.3(b)).
///
/// `own` is whether the host asked for this frame itself (input, a wake,
/// a deadline) and nothing forced a present: a resize, or the retry of a
/// dropped one. `forced` is pixels the frame's damage does not see (a
/// panic screen, a reload bar). Only an own, unforced frame whose
/// `damage` is `None` is skipped; every frame the platform asked for
/// presents, because it may be an expose, and an expose means the
/// server lost the pixels.
///
/// **A hidden surface presents nothing** (M92/T92.67, R-g-desk-6), forced
/// or not: its damage stays pending, and the host presents the whole
/// surface on the frame it is seen again.
pub fn present_needed(own: bool, forced: bool, damage: Damage, visible: bool) -> bool {
    visible && (!own || forced || damage != Damage::None)
}

/// **Whose frame this is** — a surface's two flags, taken at the start
/// of its frame (M53/T53.4). `own_redraw`: the host asked for it itself.
/// `must_present`: something forced a present. Answers whether the
/// frame is the host's own and unforced, the `own` [`present_needed`]
/// reads.
///
/// **Both are taken on every frame** (M91/T91.41, R-winit-6). It was
/// `take(own) && !take(must)`, whose `&&` skipped the second take on a
/// platform redraw, so the `must_present` a resize set survived the
/// frame that presented for it and forced one extra present later.
pub fn take_own(own_redraw: &mut bool, must_present: &mut bool) -> bool {
    // take: two flags, read and cleared; they own no buffer
    let own = core::mem::take(own_redraw);
    let forced = core::mem::take(must_present);
    own && !forced
}

#[cfg(test)]
mod tests {
    use super::*;

    const IV: Duration = Duration::from_micros(16_667);

    fn asked(moving: bool, deferred: bool, deadline: Option<Duration>) -> Asked {
        Asked { moving, deferred, deadline, poll: None, interval: IV, visible: true }
    }

    /// **A hidden surface stops its animation and keeps its timers** —
    /// M92/T92.67 (R-g-desk-6). Covered or minimised, a moving frame with
    /// no deadline asks for nothing, one with a timer waits for the timer
    /// (not for the interval, which is sooner), a backlog still drains,
    /// and no frame presents, whatever forced it. Seen again, the same
    /// frames are paced and presented as before. The injection is
    /// `visible` ignored: the hidden spinner waits one interval.
    #[test]
    fn a_hidden_surface_stops_its_animation_and_keeps_its_timers() {
        let hidden = |deadline, deferred| next(Asked { visible: false, ..asked(true, deferred, deadline) });
        let timer = Duration::from_millis(120);
        let spin = hidden(None, false);
        println!("hidden, moving, no timer: next frame in {:?} (want None)", spin.frame_in);
        assert_eq!(spin.frame_in, None, "a hidden animation still asked for a frame each interval");
        let t = hidden(Some(timer), false);
        println!("hidden, moving, a 120 ms timer: next frame in {:?} (want 120 ms)", t.frame_in);
        assert_eq!(t.frame_in, Some(timer), "a hidden window lost its timer, or kept its interval");
        let backlog = hidden(None, true);
        assert!(backlog.frame_now, "a hidden window's deferred backlog must still drain");
        for (own, forced, damage) in [(true, false, Damage::All), (false, false, Damage::None), (true, true, Damage::None)] {
            assert!(!present_needed(own, forced, damage, false), "a hidden frame presented: own {own} forced {forced} {damage:?}");
        }
        assert_eq!(next(asked(true, false, None)).frame_in, Some(IV), "a visible animation is paced as before");
    }

    /// **The display's rate paces a moving frame, and 60 Hz's without
    /// one** — M92/T92.56 (R-g-mob-11), revised by R-g-close-66. A moving
    /// frame with no deadline waits 8.3 ms on a display that reports
    /// 120 Hz, and with no rate 60 Hz's, whatever the backend. T92.56's
    /// rule asked a vsynced backend's frame at once with no rate, and a
    /// GPU window on Xephyr presented 208.5 times a second; that rule is
    /// the injection (`interval` answering `ZERO` with no rate): "a moving
    /// frame waited Some(0ns)".
    #[test]
    fn with_no_rate_a_moving_frame_waits_sixty_hertz() {
        let hz120 = Duration::from_micros(8_333);
        for (rate, want) in [(Some(hz120), hz120), (None, FALLBACK_INTERVAL)] {
            let iv = interval(rate);
            let n = next(Asked { moving: true, deferred: false, deadline: None, poll: None, interval: iv, visible: true });
            println!("rate {rate:?}: interval {iv:?}, the next frame in {:?} (want {want:?})", n.frame_in);
            assert_eq!(n.frame_in, Some(want), "rate {rate:?}: a moving frame waited {:?}", n.frame_in);
        }
    }

    /// **A moving frame waits an interval** (the M56 merge): a deferred
    /// backlog asks at once, a still host asks for nothing, and a moving
    /// frame waits one interval from its start, or for an earlier timer,
    /// which must still win. Presented or not: until M91/T91.41 the
    /// window crate's version of this test asserted that any presented
    /// frame asks at once (R-winit-5), and until T91.85 that one
    /// presented on a "vsynced" backend does (R-close-7).
    #[test]
    fn a_moving_frame_waits_an_interval() {
        let n = next(asked(true, false, None));
        println!("moving: frame now {}, in {:?} (want {IV:?})", n.frame_now, n.frame_in);
        assert!(!n.frame_now, "a moving frame asked for the next one at once: the loop spins");
        assert_eq!(n.frame_in, Some(IV), "a moving frame did not wait one interval");

        let early = Duration::from_millis(5);
        assert_eq!(next(asked(true, false, Some(early))).frame_in, Some(early), "an earlier timer lost to the pacing");
        let late = Duration::from_millis(120);
        assert_eq!(next(asked(true, false, Some(late))).frame_in, Some(IV), "a later timer delayed a moving frame");
        let backlog = next(asked(false, true, None));
        assert_eq!((backlog.frame_now, backlog.frame_in), (true, None), "a deferred backlog must ask at once");
        let both = next(asked(true, true, Some(late)));
        assert_eq!((both.frame_now, both.frame_in), (true, Some(late)), "a backlog on a moving frame asks at once and keeps the deadline");
        let still = next(asked(false, false, None));
        assert_eq!((still.frame_now, still.sleep()), (false, None), "a still host asked for a frame");
        assert_eq!(next(asked(false, false, Some(late))).frame_in, Some(late), "a still host lost its deadline");
    }

    /// The sleep is the sooner wake, and [`woke`] names it. A frame due
    /// with a poll wins.
    #[test]
    fn the_sooner_wake_is_slept_to_and_named() {
        let ms = Duration::from_millis;
        let n = next(Asked { moving: false, deferred: false, deadline: Some(ms(120)), poll: Some(ms(50)), interval: IV, visible: true });
        println!("deadline 120 ms, poll 50 ms: sleep {:?} (want 50 ms)", n.sleep());
        assert_eq!(n.sleep(), Some(ms(50)));
        assert_eq!(woke(n.frame_in, n.poll_in, ms(49)), None, "a wake before either time asked for something");
        assert_eq!(woke(n.frame_in, n.poll_in, ms(50)), Some(Wake::Poll));
        assert_eq!(woke(n.frame_in, n.poll_in, ms(119)), Some(Wake::Poll));
        assert_eq!(woke(n.frame_in, n.poll_in, ms(120)), Some(Wake::Frame), "a deadline that passed asked for no frame");
        assert_eq!(woke(n.frame_in, None, ms(119)), None);
        assert_eq!(woke::<Duration>(None, None, ms(1_000_000)), None, "a host with nothing armed woke for something");
    }

    /// R7-F10: every period a timer accepts gives a deadline or none,
    /// never a panic, and an ordinary one gives its duration.
    #[test]
    fn every_accepted_deadline_converts() {
        for ms in [f32::MAX, f32::INFINITY, 1e30, 1e22, 1e20, 1.9e13, 1.8e13] {
            println!("deadline {ms:e} ms -> {:?}", deadline(Some(ms)));
        }
        assert_eq!(deadline(Some(f32::MAX)), None, "a deadline no Duration holds must be none");
        assert_eq!(deadline(Some(f32::INFINITY)), None);
        assert!(deadline(Some(1.8e13)).is_some(), "570 years is still a deadline");
        assert_eq!(deadline(Some(f32::NAN)), Some(Duration::ZERO), "a deadline that is not a number is due now, not a panic");
        // Exact both ways for the periods a timer is given: a host on a
        // fake clock that sleeps to a deadline hands the tick the same
        // number back.
        for ms in [1.0f32, 16.0, 120.0, 250.0, 500.0, 1000.0, 1075.0, 3000.0, 16_777_215.0] {
            let d = deadline(Some(ms)).expect("a deadline");
            println!("{ms} ms -> {d:?} -> {} ms (want {ms})", elapsed_ms(d));
            assert_eq!(d, Duration::from_millis(ms as u64), "{ms} ms is not {ms} ms as a Duration");
            assert_eq!(elapsed_ms(d), ms, "{ms} ms did not come back");
        }
        let part = deadline(Some(16.5)).expect("a deadline");
        println!("16.5 ms -> {part:?} (want 16.5ms)");
        assert_eq!(part, Duration::from_micros(16_500), "a fraction of a millisecond was lost");
        assert_eq!(deadline(Some(-5.0)), Some(Duration::ZERO), "an overdue deadline is due now");
        assert_eq!(deadline(None), None, "no timer must wait without a deadline");
    }

    /// **Input waits out the interval of the last present, and no more**
    /// — M92/T92.67 (R-g-desk-7). Input 5 ms after a present waits the
    /// other 11.667; input a whole interval or more after one, or on a
    /// surface that never presented, draws at once; and with no interval
    /// nothing waits (no window asks for one since R-g-close-66; the case
    /// stays, for the function's own contract). The injection is the
    /// window before T92.67: always at once.
    #[test]
    fn input_waits_out_the_interval_of_the_last_present() {
        let ms = Duration::from_millis;
        let cases = [
            (Some(ms(5)), IV, Some(IV - ms(5))),
            (Some(Duration::ZERO), IV, Some(IV)),
            (Some(IV), IV, None),
            (Some(ms(400)), IV, None),
            (None, IV, None),
            (Some(ms(5)), Duration::ZERO, None),
        ];
        for (since, iv, want) in cases {
            let got = input_wait(since, iv);
            println!("last present {since:?} ago, interval {iv:?}: input's frame waits {got:?} (want {want:?})");
            assert_eq!(got, want, "input {since:?} after a present, interval {iv:?}");
        }
    }

    /// **The present decision** (M53/T53.4).
    #[test]
    fn only_an_own_unforced_frame_with_no_damage_skips_its_present() {
        let cases = [
            (true, false, Damage::None, false),
            (true, false, Damage::All, true),
            (false, false, Damage::None, true), // the platform's: maybe an expose
            (true, true, Damage::None, true),   // a panic screen or reload bar
        ];
        for (own, forced, damage, want) in cases {
            println!("own {own}, forced {forced}, damage {damage:?} -> present {want}");
            assert_eq!(present_needed(own, forced, damage, true), want, "own {own} forced {forced} {damage:?}");
        }
    }

    /// **Every frame takes both flags** (M91/T91.41, R-winit-6). A
    /// platform redraw (`own_redraw` false) after a resize
    /// (`must_present` true) presents, as it must; the flag it presented
    /// for must be spent with it, or the host's next own frame is forced
    /// to present too, whatever its damage says.
    #[test]
    fn a_redraw_spends_the_forced_present() {
        for (own0, must0) in [(false, false), (false, true), (true, false), (true, true)] {
            let (mut own, mut must) = (own0, must0);
            let got = take_own(&mut own, &mut must);
            println!("own_redraw {own0}, must_present {must0}: own frame {got}; flags after ({own}, {must}) (want (false, false))");
            assert_eq!(got, own0 && !must0, "own {own0} must {must0}");
            assert!(!own, "own_redraw survived its frame");
            assert!(!must, "must_present survived the frame it forced (own_redraw {own0}): one extra present");
        }
    }

    /// **The retry decision** (M47/T47.4): a drop asks again, up to the
    /// bound in a row; a present that lands resets the count.
    #[test]
    fn a_dropped_present_asks_again_a_bounded_number_of_times() {
        let mut streak = 0;
        let asks: [bool; 6] = core::array::from_fn(|_| present_retry(true, &mut streak));
        println!("six drops in a row ask again: {asks:?} (bound {MAX_PRESENT_RETRIES} in a row)");
        assert_eq!(asks, [true, true, true, false, false, false], "retry on a drop, stop after the bound");
        assert!(!present_retry(false, &mut streak), "a present that landed asks for nothing");
        assert_eq!(streak, 0, "and resets the count");
        assert!(present_retry(true, &mut streak), "so the next drop is retried again");
    }
}
