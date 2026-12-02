//! **What a host reports running, and what outlives it** -- M94/T94.24
//! (`docs/results-review-282f4ac4.md` §7, M94d's review round).
//!
//! `Host::subscriptions_running` says "every one counted here delivers"
//! (M94/T94.0). Each test here is a subscription that cannot deliver and
//! was counted anyway, or a body that ran on after the host that started
//! it was gone. No test waits on wall-clock time: a spawner that keeps
//! the sender, or a body the test steps one unit at a time, sets the
//! order up.

use fulgurite::event::App;
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;
use fulgurite::deferred::{AnyOutbox, AnySubs, Descriptor, Outbox, Subs};
use fulgurite::spawn::{Failure, Job, JobFn, Spawner};
use fulgurite::Rebuild;
use fulgurite_shell::Host;
use std::sync::{Arc, Mutex};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    a: Fixed,
}

/// A subscription whose body a spawner may run.
const SUB: u64 = 2;
/// A kind `job_for` has no job for.
const NOJOB: u64 = 9;
/// A subscription whose body ignores its stop until the test lets it go.
const HELD: u64 = 3;
/// A subscription the test steps one unit of work at a time.
const STEPPED: u64 = 4;
/// The `failed` message for `NotStarted`.
const NOT_STARTED: u64 = 1000;

/// Keeps every sender it is handed and runs nothing, so the test holds
/// the job's sender and decides what it does.
type Kept = Arc<Mutex<Vec<(u64, fulgurite::inbox::Sender<u64>)>>>;
struct Keep(Kept);
impl Spawner<u64> for Keep {
    fn spawn(&mut self, job: Job<u64>, tx: fulgurite::inbox::Sender<u64>) {
        self.0.lock().unwrap().push((job.desc.kind, tx));
    }
    fn run_pending(&mut self) -> usize {
        0
    }
}

fn idle(_d: Descriptor, _tx: &fulgurite::inbox::Sender<u64>) {}

/// `HELD`'s gate: its body waits on this receiver, ignoring its stop,
/// until the test drops the sender. Only the one test that declares
/// `HELD` installs it.
static GATE: Mutex<Option<std::sync::mpsc::Receiver<()>>> = Mutex::new(None);

fn held(_d: Descriptor, _tx: &fulgurite::inbox::Sender<u64>) {
    let rx = GATE.lock().unwrap().take();
    if let Some(rx) = rx {
        while rx.recv().is_ok() {}
    }
}

/// `STEPPED`'s two channels: the test sends a step, and the body answers
/// whether it did a unit of work (`true`) or saw its stop and returned
/// (`false`). A body written to the book's contract
/// (`book/src/events.md`: it asks `Sender::is_stopped` between units of
/// work and reports with `progress`, never touching the channel).
static STEPS: Mutex<Option<(std::sync::mpsc::Receiver<()>, std::sync::mpsc::Sender<bool>)>> = Mutex::new(None);

fn stepped(_d: Descriptor, tx: &fulgurite::inbox::Sender<u64>) {
    let Some((step, report)) = STEPS.lock().unwrap().take() else { return };
    let mut i = 0;
    while step.recv().is_ok() {
        if tx.is_stopped() {
            let _ = report.send(false);
            return;
        }
        tx.progress(i);
        i += 1;
        let _ = report.send(true);
    }
}

#[derive(Default)]
struct Subscribed {
    ui: Ui,
    outbox: Outbox<8>,
    subs: Subs<4>,
    landed: Vec<u64>,
}

impl App for Subscribed {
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
        true
    }
    fn outbox(&mut self) -> Option<&mut AnyOutbox> {
        Some(&mut self.outbox)
    }
    fn subscriptions(&mut self) -> Option<&mut AnySubs> {
        Some(&mut self.subs)
    }
    fn job_for(d: Descriptor) -> Option<JobFn<u64>> {
        match d.kind {
            SUB => Some(idle as JobFn<u64>),
            HELD => Some(held as JobFn<u64>),
            STEPPED => Some(stepped as JobFn<u64>),
            _ => None,
        }
    }
    fn failed(_d: Descriptor, why: Failure) -> Option<u64> {
        Some(match why {
            Failure::NotStarted => NOT_STARTED,
            Failure::Panicked => NOT_STARTED + 1,
        })
    }
}

/// **A subscription with no job is not running** (R-h-close-41): the
/// diff counted it before asking `job_for`, so `subscriptions_running`
/// said 1, `ui.waitSettled` reported it, and `subscription_counts`
/// counted it started, with nothing spawned. Accept: a kind with a job,
/// declared beside it, is counted.
#[test]
fn a_subscription_with_no_job_is_not_running() {
    let k: Kept = Arc::default();
    let mut h: Host<Subscribed, Rebuild> = Host::new(Subscribed::default(), 100, 50);
    h.set_spawner(Box::new(Keep(k.clone())));
    h.app.subs.declare(NOJOB, 0);
    h.pump();
    h.pump();
    let spawned = k.lock().unwrap().len();
    println!(
        "no job: unknown_kind {}, spawned {spawned}, subscriptions_running {}, started/stopped {:?} (want 0, (0, 0))",
        h.unknown_kind(),
        h.subscriptions_running(),
        h.subscription_counts()
    );
    assert_eq!(h.unknown_kind(), 1, "setup: job_for answered None once, and is not asked every frame");
    assert_eq!(spawned, 0, "setup: nothing was spawned");
    assert_eq!(h.subscriptions_running(), 0, "a subscription that has no job is reported running");
    assert_eq!(h.subscription_counts(), (0, 0), "a subscription that has no job is counted started");

    // Accept: one with a job is running, beside it.
    h.app.subs.declare(SUB, 0);
    h.pump();
    println!("with SUB beside it: subscriptions_running {} (want 1)", h.subscriptions_running());
    assert_eq!(h.subscriptions_running(), 1, "a subscription with a job is not counted");
    // And un-declaring the jobless one stops nothing that started.
    h.app.subs.clear();
    h.app.subs.declare(SUB, 0);
    h.pump();
    assert_eq!(h.subscription_counts(), (1, 0), "un-declaring a subscription that never started counted a stop");
}

/// **A subscription declared before a spawner starts once one is
/// installed** (R-h-close-41): with no spawner the start is refused and
/// reported (`NotStarted`), but the diff had already listed it as
/// running, so it was never spawned on a later frame -- installing a
/// spawner started nothing, and the host said 1 throughout.
#[test]
fn a_subscription_declared_before_a_spawner_starts_once_one_is_installed() {
    let k: Kept = Arc::default();
    let mut h: Host<Subscribed, Rebuild> = Host::new(Subscribed::default(), 100, 50);
    h.app.subs.declare(SUB, 0);
    h.pump();
    h.pump();
    let before = h.subscriptions_running();
    let failures = h.app.landed.iter().filter(|m| **m == NOT_STARTED).count();
    println!("no spawner: subscriptions_running {before} (want 0), NotStarted reported {failures} time(s) (want 1)");
    assert_eq!(failures, 1, "setup: the refusal was reported once, not once a frame");
    assert_eq!(before, 0, "a subscription that no spawner started is reported running");

    h.set_spawner(Box::new(Keep(k.clone())));
    h.pump();
    let spawned = k.lock().unwrap().iter().filter(|(kind, _)| *kind == SUB).count();
    println!(
        "spawner installed: spawned {spawned} (want 1), subscriptions_running {}, started/stopped {:?}",
        h.subscriptions_running(),
        h.subscription_counts()
    );
    assert_eq!(spawned, 1, "a subscription declared before the spawner was never started once one was installed");
    assert_eq!(h.subscriptions_running(), 1);
    assert_eq!(h.subscription_counts(), (1, 0));
}

/// **A subscription refused at the long cap is not running**
/// (R-h-close-40). `Threads` refuses a long job past `long_cap` and says
/// so (`NotStarted`); a body that ignores its stop keeps its slot after
/// it is un-declared, so the next subscription is refused. The diff had
/// already listed it, so the host reported it running for as long as it
/// was declared while nothing delivered. The order is set up, not timed:
/// `Threads` reserves the slot inside `spawn`, so the refusal is
/// synchronous whether or not `HELD`'s thread has begun.
///
/// And its sibling: a subscription whose body returned delivers nothing
/// more, and is not running either.
#[test]
fn a_subscription_refused_at_the_long_cap_is_not_running() {
    let (gate, rx) = std::sync::mpsc::channel::<()>();
    *GATE.lock().unwrap() = Some(rx);
    let mut h: Host<Subscribed, Rebuild> = Host::new(Subscribed::default(), 100, 50);
    h.set_spawner(Box::new(fulgurite::spawn::Threads::new(1, 1)));
    h.app.subs.declare(HELD, 0);
    h.pump();
    println!("HELD 0 declared: subscriptions_running {} (want 1)", h.subscriptions_running());
    assert_eq!(h.subscriptions_running(), 1, "accept: a subscription whose body runs is running");

    // Un-declare it (its body ignores the stop, so it keeps the one
    // slot) and declare another: refused at the cap.
    h.app.subs.clear();
    h.app.subs.declare(SUB, 1);
    h.pump();
    h.pump();
    let refused = h.app.landed.iter().filter(|m| **m == NOT_STARTED).count();
    println!(
        "SUB 1 declared at the cap: NotStarted {refused} (want 1), subscriptions_running {} (want 0), started/stopped {:?}",
        h.subscriptions_running(),
        h.subscription_counts()
    );
    assert_eq!(refused, 1, "setup: the second subscription was refused at the long cap");
    assert_eq!(h.subscriptions_running(), 0, "a subscription refused at the long cap is reported running");
    drop(gate);

    // The sibling: a body that returned. `Keep` holds the sender; dropping
    // it is the body returning.
    let k: Kept = Arc::default();
    let mut h: Host<Subscribed, Rebuild> = Host::new(Subscribed::default(), 100, 50);
    h.set_spawner(Box::new(Keep(k.clone())));
    h.app.subs.declare(SUB, 0);
    h.pump();
    assert_eq!(h.subscriptions_running(), 1, "accept: a subscription whose sender is live is running");
    k.lock().unwrap().clear();
    h.pump();
    println!("SUB 0's body returned: subscriptions_running {} (want 0)", h.subscriptions_running());
    assert_eq!(h.subscriptions_running(), 0, "a subscription whose body returned is reported running");
}

/// **A dropped host tells its subscriptions to stop** (R-h-close-39). A
/// window's hot swap drops the old session, and with it the old `Host`;
/// nothing stopped the ledger, so a body that asks `Sender::is_stopped`
/// between units of work -- the book's contract -- ran on for ever, one
/// leaked thread per subscription per swap, outside the new pool's
/// `long_cap`. Two legs: a spawner that keeps the sender asks it
/// directly; under `Threads`, the body is stepped by the test, so the
/// count of units it does after the drop is the leak, with no clock.
#[test]
fn a_dropped_host_stops_what_it_started() {
    let k: Kept = Arc::default();
    let mut h: Host<Subscribed, Rebuild> = Host::new(Subscribed::default(), 100, 50);
    h.set_spawner(Box::new(Keep(k.clone())));
    h.app.subs.declare(SUB, 0);
    h.pump();
    let tx = k.lock().unwrap()[0].1.clone();
    assert!(!tx.is_stopped(), "setup: a running subscription is not stopped");
    drop(h);
    println!("Keep: after the host dropped, is_stopped = {} (want true)", tx.is_stopped());
    assert!(tx.is_stopped(), "the host was dropped and its subscription was never told to stop");

    // Under `Threads`, stepped.
    let (step, steps) = std::sync::mpsc::channel::<()>();
    let (reports, report) = std::sync::mpsc::channel::<bool>();
    *STEPS.lock().unwrap() = Some((steps, reports));
    let mut h: Host<Subscribed, Rebuild> = Host::new(Subscribed::default(), 100, 50);
    h.set_spawner(Box::new(fulgurite::spawn::Threads::new(1, 2)));
    h.app.subs.declare(STEPPED, 0);
    h.pump();
    step.send(()).unwrap();
    let before = report.recv().unwrap();
    assert!(before, "accept: the body does a unit of work while its host lives");
    drop(h);
    const STEPS_AFTER: usize = 3;
    let mut after = 0;
    for _ in 0..STEPS_AFTER {
        step.send(()).unwrap();
        // `recv` errors once the body returned and dropped its reporter.
        match report.recv() {
            Ok(true) => after += 1,
            Ok(false) | Err(_) => break,
        }
    }
    println!("Threads: units of work after the host dropped: {after} of {STEPS_AFTER} steps (want 0)");
    drop(step);
    assert_eq!(after, 0, "a subscription body ran on after its host was dropped");
}
