//! **M28/T28.10: subscriptions — start, stop, and identity.**
//!
//! iced hashes a *recipe* to decide which streams keep running. Here
//! identity is `(kind, key)` — values — and the host diffs the
//! application's declared set each frame against what it already
//! started.
//!
//! Hashing code would put a stream's identity in the code that produces
//! it, which is the same coupling `docs/events-decision.md` rule 3
//! removes from chains: two builds that format a URL differently would
//! restart every subscription on reload, and two that format it the same
//! would silently share one.
//!
//! **M84/T84.7: a stopped subscription stops** — its job is told through
//! `JobTrack::stop`, returns on `Sender::is_stopped`, and the drain drops
//! what it sent (`Host::stopped_dropped`). T84.5 pinned the gap green;
//! T84.7 flipped it (`docs/plan-images-in-motion.md`).

#[path = "support/patience.rs"]
mod patience;
use fulgurite::event::App;
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;
use fulgurite::deferred::{AnyOutbox, AnySubs, AnyTimers, Descriptor, Outbox, Subs, Timers};
use fulgurite::spawn::{Immediate, JobFn, Threads};
use fulgurite::Rebuild;
use fulgurite_shell::Host;
use std::sync::atomic::{AtomicUsize, Ordering};

const KIND: u64 = 5;
/// T84.5/T84.7's subscription: a job that keeps sending until it is
/// told to stop.
const TICKER: u64 = 6;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    a: Fixed,
}

#[derive(Default)]
struct Work {
    ui: Ui,
    outbox: Outbox<32>,
    subs: Subs<16>,
    landed: Vec<u64>,
    /// M91/T91.35: a timer beside two subscriptions that never return.
    timers: Timers<8>,
    /// T84.5: the application un-declares its subscriptions once the
    /// first message has landed.
    stop_after_first: bool,
    /// T84.7's re-key: once the first message has landed, the
    /// application declares the ticker under this key instead.
    rekey_after_first: Option<u64>,
}

fn stream(d: Descriptor, tx: &fulgurite::inbox::Sender<u64>) {
    // One message per start, carrying the key — so "started twice" is
    // visible in the app's own state as well as in the host's counter.
    let _ = tx.send(d.payload);
}

/// The ticker's iterations, counted on the worker **per key**: each test
/// that starts a `TICKER` uses its own keys, so tests running in parallel
/// do not share a counter.
static TICKS: [AtomicUsize; 8] = [const { AtomicUsize::new(0) }; 8];
/// The most iterations a ticker runs, so a worker nobody stops still
/// ends: 500 ms at 10 ms, and the 50 the accept direction counts.
const TICKER_LIMIT: u64 = 50;

fn ticks(key: u64) -> usize {
    TICKS[key as usize].load(Ordering::SeqCst)
}

fn ticker(d: Descriptor, tx: &fulgurite::inbox::Sender<u64>) {
    for n in 0..TICKER_LIMIT {
        // **The cooperative half** (T84.7): asked before each unit of
        // work, so a stop costs at most the iteration already under way.
        if tx.is_stopped() {
            return;
        }
        TICKS[d.payload as usize].fetch_add(1, Ordering::SeqCst);
        if let Err(fulgurite::inbox::SendError::Disconnected(_)) = tx.send(d.payload * 1000 + n) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// M91/T91.35's subscription: a stream that never returns until it is
/// stopped, like `video_job` or `GifFeed`. It sends nothing; what it
/// holds is the thread it runs on.
const HOLD: u64 = 7;
/// M91/T91.35's misbehaving subscription: it never asks
/// `Sender::is_stopped`, so stopping it does not end it. It runs until
/// [`STUBBORN_RELEASE`] is set.
const STUBBORN: u64 = 8;
/// M91/T91.35's timer, beside the two `HOLD`s.
const TICK: u64 = 9;
/// A `TICK` result, told apart from every other message by this offset.
const TICK_MARK: u64 = 9_000;

/// `HOLD` bodies running right now.
static HOLDING: AtomicUsize = AtomicUsize::new(0);
/// `STUBBORN` bodies running right now, the most ever at once, and how
/// many ever started.
static STUBBORN_LIVE: AtomicUsize = AtomicUsize::new(0);
static STUBBORN_PEAK: AtomicUsize = AtomicUsize::new(0);
static STUBBORN_STARTED: AtomicUsize = AtomicUsize::new(0);
static STUBBORN_RELEASE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn hold(_d: Descriptor, tx: &fulgurite::inbox::Sender<u64>) {
    HOLDING.fetch_add(1, Ordering::SeqCst);
    // A ceiling, so a worker nobody stops still ends: 2 min, past any
    // wait in this file (docs/results-load-independence.md).
    for _ in 0..60_000 {
        if tx.is_stopped() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    HOLDING.fetch_sub(1, Ordering::SeqCst);
}

fn stubborn(_d: Descriptor, _tx: &fulgurite::inbox::Sender<u64>) {
    STUBBORN_STARTED.fetch_add(1, Ordering::SeqCst);
    let now = STUBBORN_LIVE.fetch_add(1, Ordering::SeqCst) + 1;
    STUBBORN_PEAK.fetch_max(now, Ordering::SeqCst);
    // Never asks `is_stopped`. A 2 min ceiling so a failed run still ends.
    for _ in 0..60_000 {
        if STUBBORN_RELEASE.load(Ordering::SeqCst) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    STUBBORN_LIVE.fetch_sub(1, Ordering::SeqCst);
}

fn tick(d: Descriptor, tx: &fulgurite::inbox::Sender<u64>) {
    let _ = tx.send(TICK_MARK + d.payload);
}

impl App for Work {
    // M33: this app keeps handlers on the whole of itself.
    type State = Self;
    fn state_mut(&mut self) -> &mut Self::State {
        self
    }
    type Tree = Ui;
    type Msg = u64;
    fn tree(&self) -> &Ui {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut Ui {
        &mut self.ui
    }
    fn apply(this: &mut Self, m: u64) -> bool {
        this.landed.push(m);
        if this.stop_after_first && this.landed.len() == 1 {
            this.subs.clear();
        }
        if let (Some(k), 1) = (this.rekey_after_first, this.landed.len()) {
            this.subs.clear();
            this.subs.declare(TICKER, k);
        }
        true
    }
    fn outbox(&mut self) -> Option<&mut AnyOutbox> {
        Some(&mut self.outbox)
    }
    fn subscriptions(&mut self) -> Option<&mut AnySubs> {
        Some(&mut self.subs)
    }
    fn timers(&mut self) -> Option<&mut AnyTimers> {
        Some(&mut self.timers)
    }
    fn job_for(d: Descriptor) -> Option<JobFn<u64>> {
        match d.kind {
            KIND => Some(stream),
            TICKER => Some(ticker),
            HOLD => Some(hold),
            STUBBORN => Some(stubborn),
            TICK => Some(tick),
            _ => None,
        }
    }
}

fn host() -> Host<Work, Rebuild> {
    let mut h: Host<Work, Rebuild> = Host::new(Work::default(), 100, 50);
    h.set_spawner(Box::new(Immediate));
    h.pump();
    h
}

#[test]
fn a_subscription_that_appears_starts_once_and_is_not_restarted() {
    let mut h = host();
    h.app.subs.declare(KIND, 1);

    for _ in 0..5 {
        h.pump();
    }

    let (started, stopped) = h.subscription_counts();
    println!("one subscription over five frames: started {started}, stopped {stopped}");
    assert_eq!(started, 1, "a subscription must start once, not once per frame");
    assert_eq!(stopped, 0, "and it was never stopped");
    assert_eq!(h.app.landed, vec![1], "one start, one message");
}

#[test]
fn a_subscription_that_vanishes_stops() {
    let mut h = host();
    h.app.subs.declare(KIND, 1);
    h.pump();
    assert_eq!(h.subscription_counts(), (1, 0), "setup: it started");

    h.app.subs.clear();
    h.pump();

    assert_eq!(h.subscription_counts(), (1, 1), "declaring nothing stops it");
    // And it stays stopped rather than being stopped again every frame.
    h.pump();
    h.pump();
    assert_eq!(h.subscription_counts(), (1, 1), "stopped once, not once per frame");
}

/// **The key is part of the identity.** A subscription whose key changes
/// is a different subscription: stop the old, start the new.
///
/// This is the case the injection fires on, and it is the one that
/// matters in practice — a stream keyed on "which document is open"
/// changes key far more often than it appears or vanishes.
#[test]
fn a_subscription_whose_key_changes_is_stopped_and_restarted() {
    let mut h = host();
    h.app.subs.declare(KIND, 1);
    h.pump();
    assert_eq!(h.subscription_counts(), (1, 0), "setup: key 1 started");

    h.app.subs.clear();
    h.app.subs.declare(KIND, 2);
    h.pump();

    let (started, stopped) = h.subscription_counts();
    println!("after the key changed 1 -> 2: started {started}, stopped {stopped}");
    assert_eq!(
        (started, stopped),
        (2, 1),
        "a changed key must stop the old stream and start a new one; diffing by kind \
         alone leaves the old one running and starts nothing"
    );
    assert_eq!(h.app.landed, vec![1, 2], "and the new key's stream ran");
}

/// Declaring the same `(kind, key)` twice is **one** subscription.
///
/// Without this an application declaring from a loop would start N
/// copies of one stream, and the diff would never settle.
#[test]
fn declaring_the_same_identity_twice_is_one_subscription() {
    let mut h = host();
    h.app.subs.declare(KIND, 7);
    h.app.subs.declare(KIND, 7);
    assert_eq!(h.app.subs.len(), 1, "the set is a set");

    h.pump();
    assert_eq!(h.subscription_counts(), (1, 0));
    assert_eq!(h.app.landed, vec![7]);
}

#[test]
fn the_set_refuses_past_capacity_and_counts() {
    // The capacity is the application's (M92/T92.36): three here, where
    // it was 16 for everyone.
    const CAP: usize = 3;
    let mut s: Subs<CAP> = Subs::new();
    assert_eq!(s.capacity(), CAP, "setup: the table is the size it was asked for");
    for k in 0..CAP as u64 {
        assert!(s.declare(KIND, k), "within capacity");
    }
    let mut refused = 0;
    for k in 100..103u64 {
        if !s.declare(KIND, k) {
            refused += 1;
        }
    }
    println!(
        "capacity {}: declared {}, refused {}, counter {}",
        s.capacity(),
        s.len(),
        refused,
        s.refused()
    );
    assert_eq!(refused, 3);
    assert_eq!(s.refused(), 3, "counted where a test can read it");
    assert_eq!(s.len(), CAP, "a refusal must not evict");
}

/// A host on real workers, with the ticker declared under `key`, pumped
/// until its first message lands. Whatever the application does in that
/// first `apply` (stop, re-key) has been decided, and the diff that acts
/// on it is the next pump's.
fn ticking(app: Work, key: u64) -> Host<Work, Rebuild> {
    let mut h: Host<Work, Rebuild> = Host::new(app, 100, 50);
    h.set_spawner(Box::new(Threads::new(4, 32)));
    h.pump();
    h.app.subs.declare(TICKER, key);
    patience::until("setup: the ticker's first message landing", || {
        h.pump();
        !h.app.landed.is_empty()
    });
    h
}

/// **M84/T84.7: a stopped subscription stops.** A ticker sends every
/// 10 ms; the application un-declares it when the first message lands,
/// and the next frame's diff stops it. T84.5 pinned the opposite green
/// (a_stopped_subscription_keeps_delivering_today: 20 messages applied
/// and 20 iterations after the stop); T84.7 flipped it.
///
/// "After the stop" is from the frame whose diff stops it: that frame's
/// drain runs after its diff (`Host::pump_with`), so a message it applies
/// was applied after the stop, and the drain sees the flag the diff just
/// set. **The test waits before that frame until the ticker has sent
/// into the inbox again**, so the drain's drop has something to drop —
/// without the wait the stopping frame finds the queue empty and a drain
/// that ignored the flag would pass. It was a 35 ms sleep, which a loaded
/// machine can spend without running the ticker at all
/// (docs/results-load-independence.md). That something was waiting
/// (iterations before the stop exceed what landed) is asserted as setup
/// for that reason, and `stopped_dropped` must account for it.
#[test]
fn a_stopped_subscription_stops() {
    const KEY: u64 = 1;
    let mut h = ticking(Work { stop_after_first: true, ..Work::default() }, KEY);
    assert!(h.app.subs.as_slice().is_empty(), "setup: the application did not un-declare its subscription");
    assert_eq!(h.subscription_counts(), (1, 0), "setup: stopped before the next frame's diff");

    let landed0 = h.app.landed.len();
    patience::until("setup: the ticker sending again before the stop", || ticks(KEY) > landed0);
    // The frame that stops it, and everything from it on.
    let landed_at_stop = h.app.landed.len();
    let ticks_at_stop = ticks(KEY);
    let dropped_at_stop = h.stopped_dropped();
    h.pump();
    assert_eq!(h.subscription_counts(), (1, 1), "setup: the diff did not stop the subscription");
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.pump();
    }
    let after = h.app.landed.len() - landed_at_stop;
    let ticks_after = ticks(KEY) - ticks_at_stop;
    let dropped = h.stopped_dropped() - dropped_at_stop;
    // Sent before the stop and not yet applied: what the stopping frame's
    // drain has to drop. One message per iteration, so it is the
    // iterations less what landed, read without the mechanism under test.
    let pending = ticks_at_stop - landed_at_stop;
    println!(
        "first message landed {:?}; {} iterations before the stop; after it, over 200 ms: \
         {after} messages applied (bound 0), {ticks_after} job iterations (bound <= 1), \
         {dropped} dropped at the drain ({pending} were waiting)",
        &h.app.landed[..landed_at_stop],
        ticks_at_stop,
    );
    assert!(
        pending > 0,
        "setup: nothing was waiting in the inbox at the stop, so the drain's drop could not be seen \
         ({ticks_at_stop} iterations, {landed_at_stop} landed)"
    );
    // The job first, so each half of the stop fails under its own name:
    // a host that never sets the flag leaves the job iterating (and its
    // messages applied), a drain that ignores it leaves only the
    // messages.
    assert!(
        ticks_after <= 1,
        "a stopped subscription's job must return within one iteration -- it ran {ticks_after}"
    );
    assert_eq!(
        after, 0,
        "a stopped subscription's messages must not be applied after the stop -- {after} were"
    );
    assert!(
        dropped >= pending,
        "the drain dropped {dropped} of the {pending} messages waiting at the stop"
    );
}

/// **Accept direction** (T84.7): a subscription still declared keeps
/// delivering — every message its job sends is applied, 50 of 50, and
/// nothing is dropped as stopped.
#[test]
fn a_declared_subscription_keeps_delivering() {
    const KEY: u64 = 2;
    let mut h = ticking(Work::default(), KEY);
    let all = patience::within(patience::HANG, || {
        h.pump();
        h.app.landed.len() >= TICKER_LIMIT as usize
    });
    assert!(all.is_some(), "a declared subscription stopped delivering at {} of {TICKER_LIMIT}", h.app.landed.len());
    println!(
        "declared throughout: {} of {TICKER_LIMIT} messages applied, {} iterations, {} dropped as stopped",
        h.app.landed.len(),
        ticks(KEY),
        h.stopped_dropped()
    );
    assert_eq!(h.app.landed.len(), TICKER_LIMIT as usize);
    assert_eq!(ticks(KEY), TICKER_LIMIT as usize, "the job ran every iteration");
    assert_eq!(h.stopped_dropped(), 0, "nothing of a declared subscription is dropped");
    assert_eq!(h.subscription_counts(), (1, 0), "and it was never stopped");
}

/// **Re-key** (T84.7): the same kind under a new key is a new
/// subscription. After the change only the new key's messages are
/// applied; the old key's job is told to stop like any other.
#[test]
fn a_rekeyed_subscription_delivers_only_the_new_key() {
    const OLD: u64 = 3;
    const NEW: u64 = 4;
    let mut h = ticking(Work { rekey_after_first: Some(NEW), ..Work::default() }, OLD);
    assert_eq!(h.app.subs.as_slice(), &[(TICKER, NEW)], "setup: the application did not re-key");

    let landed0 = h.app.landed.len();
    patience::until("setup: the old key's ticker sending again before the change", || ticks(OLD) > landed0);
    let landed_at_change = h.app.landed.len();
    let old_ticks_at_change = ticks(OLD);
    h.pump();
    assert_eq!(h.subscription_counts(), (2, 1), "setup: the diff did not stop the old key and start the new");
    // The new key delivers when its job runs, which a loaded machine
    // may take a while to do: waited for, not assumed within 200 ms.
    let _ = patience::within(patience::HANG, || {
        h.pump();
        h.app.landed[landed_at_change..].iter().any(|m| *m / 1000 == NEW)
    });
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.pump();
    }
    let after = &h.app.landed[landed_at_change..];
    let old_after = after.iter().filter(|m| **m / 1000 == OLD).count();
    let new_after = after.iter().filter(|m| **m / 1000 == NEW).count();
    let old_ticks_after = ticks(OLD) - old_ticks_at_change;
    println!(
        "after the change {OLD} -> {NEW}: key {OLD} applied {old_after} (bound 0), key {NEW} applied \
         {new_after} (want > 0); key {OLD}'s job iterated {old_ticks_after} more (bound <= 1), \
         {} dropped as stopped",
        h.stopped_dropped()
    );
    assert_eq!(old_after, 0, "the old key's messages were applied after the change");
    assert!(new_after > 0, "the new key delivered nothing after the change");
    assert!(old_ticks_after <= 1, "the old key's job ran on: {old_ticks_after} iterations");
}

/// **M91/T91.35 (R-core-data-3): two subscriptions that never return
/// must not hold a two-worker pool.**
///
/// `video_job` and `GifFeed` are subscriptions whose bodies run until
/// stopped. Until T91.35 each one took a `Threads` worker for as long as
/// it ran, and the pool caps at 2..=4 workers, so on a two-core machine
/// two looping clips took every worker: a timer's job waited in the
/// channel for ever, its result never landed, and `ui.waitSettled`
/// (`Host::in_flight_unsubscribed`) never reached zero.
/// `ledger.rs`'s `a_slow_job_does_not_hold_a_quick_one_back` is the
/// pool's own check, and it could not see this: its one slow job
/// returns, and it never fills every worker.
///
/// Setup asserted: both `HOLD` bodies are running before the timer is
/// set, and the pool is the two-worker one the finding names.
#[test]
fn two_endless_subscriptions_leave_a_timer_room_on_a_two_worker_pool() {
    let pool = Threads::new(2, 32);
    assert_eq!(pool.cap(), 2, "setup: a two-worker pool");
    let mut h: Host<Work, Rebuild> = Host::new(Work::default(), 100, 50);
    h.set_spawner(Box::new(pool));
    h.pump();
    h.app.subs.declare(HOLD, 1);
    h.app.subs.declare(HOLD, 2);
    h.pump();
    patience::until("setup: both subscriptions starting", || HOLDING.load(Ordering::SeqCst) >= 2);
    assert_eq!(h.subscriptions_running(), 2, "setup: two subscriptions running");

    // A 20 ms timer over twenty stepped periods, each pumped until its
    // result lands: a pool the subscriptions hold never lands one, and
    // the period's wait gives up. It was 400 ms of wall clock with a
    // bound of 5 landings (docs/results-load-independence.md).
    const PERIODS: usize = 20;
    assert!(h.app.timers.every(TICK, 1, 20.0), "setup: the timer was accepted");
    let tick_count = |h: &Host<Work, Rebuild>| h.app.landed.iter().filter(|m| **m >= TICK_MARK).count();
    for k in 1..=PERIODS {
        h.tick(20.0);
        let landed = patience::within(patience::HANG / 4, || {
            h.pump();
            tick_count(&h) >= k
        });
        if landed.is_none() {
            break;
        }
    }
    let fired = tick_count(&h);

    // Then stop the timer: what is in flight must settle.
    h.app.timers.cancel(TICK, 1);
    let mut unsettled = h.in_flight_unsubscribed();
    let _ = patience::within(patience::HANG, || {
        h.pump();
        unsettled = h.in_flight_unsubscribed();
        unsettled == 0
    });
    println!(
        "two endless subscriptions on a 2-worker pool, holding {}: a 20 ms timer landed {fired} \
         of {PERIODS} stepped periods (want all); in flight less subscriptions after the wait: {unsettled} (want 0)",
        HOLDING.load(Ordering::SeqCst)
    );

    // Stop both, so their bodies return and the threads end.
    h.app.subs.clear();
    h.pump();

    assert_eq!(
        fired, PERIODS,
        "a timer landed {fired} of {PERIODS} periods beside two endless subscriptions: \
         the subscriptions hold every worker (R-core-data-3)"
    );
    assert_eq!(unsettled, 0, "waitSettled never settles: {unsettled} jobs still in flight");
}

/// **M91/T91.35: live subscription threads are bounded, not declared
/// ones.** A subscription now runs on a thread of its own, and `Subs`
/// bounds only what is declared at once (its capacity). A body that
/// never asks `Sender::is_stopped` keeps its thread after its
/// subscription is stopped, so declaring and un-declaring one over and
/// over would add a thread a cycle. The bound is on live threads
/// (`Threads::long_cap`, which the caller chooses since M92/T92.36: 6
/// here, where it was 32 for everyone); past it a subscription is refused and the
/// refusal counted (`Host::unmodelled_failures`, since this application
/// models no failure).
///
/// Accept direction, in the same test: once the stubborn bodies end,
/// their threads are given back and a new subscription starts.
#[test]
fn a_stop_ignoring_subscription_cannot_grow_threads_past_the_bound() {
    use std::time::Duration;
    const MAX_LONG: usize = 6;
    const CYCLES: usize = MAX_LONG + 8;
    let mut h: Host<Work, Rebuild> = Host::new(Work::default(), 100, 50);
    h.set_spawner(Box::new(Threads::new(4, MAX_LONG)));
    h.pump();
    for k in 0..CYCLES as u64 {
        h.app.subs.declare(STUBBORN, k);
        h.pump();
        h.app.subs.clear();
        h.pump();
    }
    // Let every thread that was started reach its body.
    let _ = patience::within(patience::HANG, || STUBBORN_STARTED.load(Ordering::SeqCst) >= MAX_LONG.min(CYCLES));
    // Room for a thread past the bound to show itself. Only the red
    // direction leans on this; a correct pool starts no more.
    std::thread::sleep(Duration::from_millis(50));
    let (started_subs, stopped_subs) = h.subscription_counts();
    let started = STUBBORN_STARTED.load(Ordering::SeqCst);
    let peak = STUBBORN_PEAK.load(Ordering::SeqCst);
    let refused = h.unmodelled_failures();
    println!(
        "{CYCLES} declare/undeclare cycles of a stop-ignoring subscription (started {started_subs}, \
         stopped {stopped_subs}): bodies started {started}, most alive at once {peak} \
         (bound {}), refused {refused} (want {})",
        MAX_LONG,
        CYCLES - MAX_LONG
    );
    assert_eq!((started_subs, stopped_subs), (CYCLES, CYCLES), "setup: every cycle started and stopped one");
    assert!(
        peak <= MAX_LONG,
        "{peak} stop-ignoring subscription threads alive at once, past the bound of {}",
        MAX_LONG
    );
    assert_eq!(refused, CYCLES - MAX_LONG, "every refusal past the bound is counted");

    // Accept: release them, and a new subscription gets a thread.
    STUBBORN_RELEASE.store(true, Ordering::SeqCst);
    let _ = patience::within(patience::HANG, || STUBBORN_LIVE.load(Ordering::SeqCst) == 0);
    assert_eq!(STUBBORN_LIVE.load(Ordering::SeqCst), 0, "setup: the released bodies ended");
    // A slot is given back after its body returns, on that thread, so a
    // declaration made too soon is refused: retried until one starts,
    // where a 20 ms sleep guessed at it (docs/results-load-independence.md).
    let before = STUBBORN_STARTED.load(Ordering::SeqCst);
    let mut key = 999;
    let mut tries = 0;
    let started_one = patience::within(patience::HANG, || {
        let refused = h.unmodelled_failures();
        h.app.subs.declare(STUBBORN, key);
        h.pump();
        if h.unmodelled_failures() > refused {
            h.app.subs.clear();
            h.pump();
            key += 1;
            tries += 1;
            return false;
        }
        patience::within(patience::HANG, || STUBBORN_STARTED.load(Ordering::SeqCst) > before).is_some()
    });
    let after = STUBBORN_STARTED.load(Ordering::SeqCst) - before;
    println!("after the release: a new subscription started {after} body (want 1) after {tries} refused tries, {started_one:?}");
    assert_eq!(after, 1, "a freed bound must let a new subscription start");
    h.app.subs.clear();
    h.pump();
}
