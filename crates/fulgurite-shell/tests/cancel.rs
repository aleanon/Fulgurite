//! **M28/T28.8: cancellation by epoch.**
//!
//! `docs/plan-tasks.md` §2.3. Every sender is minted at an epoch; a
//! result carrying any other epoch is dropped at the drain and counted.
//!
//! # What "cancel" honestly means
//!
//! The result is dropped; the work is not stopped. A thread already
//! running runs to completion and its output is discarded. Stopping work
//! needs cooperation from the job body, which this milestone does not
//! design — and saying so is better than a `cancel` that implies more
//! than it does.
//!
//! # A reload does not bump the epoch
//!
//! The plan's first draft had it do so, and that made T28.7's chain
//! **unpassable by construction**: the pre-swap result would be
//! discarded before the new build's step could interpret it. It also
//! voided §2.1's own argument, which is precisely that a result is data
//! and therefore safe for the new build to read. So the epoch is
//! explicit cancellation, driven by the application, and nothing else
//! touches it — asserted below.

use fulgurite::event::App;
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;
use fulgurite::deferred::{AnyOutbox, Descriptor, Outbox};
use fulgurite::spawn::{JobFn, Immediate, Queued};
use fulgurite::Rebuild;
use fulgurite_shell::Host;

const KIND: u64 = 1;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    a: Fixed,
}

#[derive(Default)]
struct Work {
    ui: Ui,
    outbox: Outbox<32>,
    landed: Vec<u64>,
}

fn echo(d: Descriptor, tx: &fulgurite::inbox::Sender<u64>) {
    let _ = tx.send(d.payload);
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
        true
    }
    fn outbox(&mut self) -> Option<&mut AnyOutbox> {
        Some(&mut self.outbox)
    }
    fn job_for(d: Descriptor) -> Option<JobFn<u64>> {
        (d.kind == KIND && d.step == 0).then_some(echo as JobFn<u64>)
    }
}

fn host() -> Host<Work, Rebuild> {
    let mut h: Host<Work, Rebuild> = Host::new(Work::default(), 100, 50);
    h.pump();
    h
}

/// The cancelled direction: a result already in the queue never reaches
/// the app.
#[test]
fn a_cancelled_tasks_result_never_reaches_the_app() {
    let mut h = host();
    h.set_spawner(Box::new(Queued::<u64>::default()));

    h.app.outbox.push(Descriptor::new(KIND, 7));
    h.pump();
    // The job runs and its result is now sitting in the queue, carrying
    // the epoch it was spawned at.
    assert_eq!(h.run_pending_jobs(), 1, "setup: the job ran and sent");

    let e = h.inbox.cancel();
    println!("cancelled: epoch now {e}");
    h.pump();

    assert!(h.app.landed.is_empty(), "a cancelled result reached the app: {:?}", h.app.landed);
    assert_eq!(h.inbox.stale(), 1, "and the drop was counted, not silent");
}

/// The accepting direction, which is what keeps this from being a
/// cancel that drops everything.
#[test]
fn an_uncancelled_result_still_arrives() {
    let mut h = host();
    h.set_spawner(Box::new(Queued::<u64>::default()));

    h.app.outbox.push(Descriptor::new(KIND, 7));
    h.pump();
    h.run_pending_jobs();
    h.pump();

    assert_eq!(h.app.landed, vec![7], "nothing was cancelled, so it arrived");
    assert_eq!(h.inbox.stale(), 0, "and nothing was dropped");
}

/// Cancel is not permanent: work spawned **after** it carries the new
/// epoch and arrives.
///
/// Without this the type could pass the two tests above by dropping
/// everything after the first cancel, which is the "gate that refuses
/// everything" shape.
#[test]
fn work_spawned_after_a_cancel_arrives() {
    let mut h = host();
    h.set_spawner(Box::new(Immediate));

    h.app.outbox.push(Descriptor::new(KIND, 1));
    h.pump();
    assert_eq!(h.app.landed, vec![1], "setup: the first result arrived");

    h.inbox.cancel();
    h.app.outbox.push(Descriptor::new(KIND, 2));
    h.pump();

    assert_eq!(h.app.landed, vec![1, 2], "work spawned after the cancel must still arrive");
    assert_eq!(h.inbox.stale(), 0, "nothing was in flight when the cancel happened");
}

/// **A sender minted before the cancel cannot un-cancel itself.**
///
/// The epoch is fixed at mint time rather than read at send time. Read
/// at send time, a long-running job would quietly rejoin the current
/// epoch and deliver a result the application asked to be rid of —
/// which is the failure the whole mechanism is for.
///
/// A job's sender, as a host's spawner is handed one
/// (`Inbox::tracked_sender`). It was `Host::sender` until the owner's D6
/// (pending): a sender the application holds itself is not cancelled.
#[test]
fn a_sender_minted_before_the_cancel_stays_cancelled() {
    let mut h = host();
    let (old, _old_job) = h.inbox.tracked_sender();

    h.inbox.cancel();
    let (fresh, _fresh_job) = h.inbox.tracked_sender();

    old.send(10).expect("capacity");
    fresh.send(20).expect("capacity");
    h.pump();

    println!("after cancel: landed {:?}, stale {}", h.app.landed, h.inbox.stale());
    assert_eq!(h.app.landed, vec![20], "only the sender minted after the cancel delivers");
    assert_eq!(h.inbox.stale(), 1, "the old sender's result was dropped and counted");
}

/// **A reload does not cancel.** T28.7's assertion, seen from this side.
///
/// `fresh()` replaces the application object with one built by the new
/// code. If that bumped the epoch, every result in flight would be
/// discarded before the new build could interpret it — which is exactly
/// what the plan's first draft specified, and what made T28.7's chain
/// unpassable by construction.
///
/// Modelled here by replacing `host.app` wholesale, which is what a
/// reload does to it, and asserting the in-flight result still lands.
/// The end-to-end version is `just hot-demo`, across a real dylib swap.
#[test]
fn replacing_the_app_does_not_cancel_work_in_flight() {
    let mut h = host();
    let tx = h.sender();
    let before = h.inbox.epoch();

    tx.send(99).expect("capacity");

    // The reload's shape: a brand-new application object, built by
    // "the new code", grafted in under the same host.
    h.app = Work::default();

    assert_eq!(h.inbox.epoch(), before, "a reload must not touch the epoch");
    h.pump();
    assert_eq!(
        h.app.landed,
        vec![99],
        "a result in flight across a reload must be applied by the new build — \
         discarding it is what the plan's first draft specified, and it made the \
         cross-swap chain unpassable"
    );
    assert_eq!(h.inbox.stale(), 0);
}

// ---------------------------------------------------------------------
// **M94/T94.0, R-h-shell-2: a cancel ends jobs, not subscriptions** (D1,
// `docs/plan-review-fixes-282f4ac4.md` §4).
//
// A subscription is still declared after the application cancels some
// unrelated task, so the diff keeps it running and never restarts it.
// Its sender had been minted at the old epoch, and every message it sent
// from then on was dropped as stale while `subscriptions_running()` went
// on saying 1: the review's probe read 0 ticks applied and 146 dropped.
//
// **No clock.** The spawner keeps each job's sender instead of running
// the body, so the test is the body: it sends a counted number of ticks
// on that sender, in an order it sets up, and counts what the drain
// applied and dropped.
// ---------------------------------------------------------------------

use fulgurite::deferred::{AnySubs, Subs};
use fulgurite::spawn::{Job, Spawner};
use std::sync::{Arc, Mutex};

const SUB: u64 = 2;

/// Every sender a job was spawned with, by its descriptor's kind.
type Kept = Arc<Mutex<Vec<(u64, fulgurite::inbox::Sender<u64>)>>>;

/// A spawner that runs nothing and keeps each job's sender.
struct Keep(Kept);

impl Spawner<u64> for Keep {
    fn spawn(&mut self, job: Job<u64>, tx: fulgurite::inbox::Sender<u64>) {
        self.0.lock().unwrap().push((job.desc.kind, tx));
    }
    fn run_pending(&mut self) -> usize {
        0
    }
}

#[derive(Default)]
struct Subscribed {
    ui: Ui,
    outbox: Outbox<8>,
    subs: Subs<4>,
    landed: Vec<u64>,
    cancel: bool,
}

fn never(_d: Descriptor, _tx: &fulgurite::inbox::Sender<u64>) {}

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
    fn take_cancel(&mut self) -> bool {
        core::mem::take(&mut self.cancel)
    }
    fn job_for(_d: Descriptor) -> Option<JobFn<u64>> {
        Some(never as JobFn<u64>)
    }
}

/// The sender the spawner kept for the job of `kind`.
fn kept(k: &Kept, kind: u64) -> fulgurite::inbox::Sender<u64> {
    let v = k.lock().unwrap();
    let mut it = v.iter().filter(|(c, _)| *c == kind);
    let (_, tx) = it.next().unwrap_or_else(|| panic!("setup: no job of kind {kind} was spawned"));
    assert!(it.next().is_none(), "setup: the job of kind {kind} was spawned twice");
    tx.clone()
}

/// **Both directions in one session**: after an application cancel, a
/// still-declared subscription keeps delivering every tick it sends, and
/// a task spawned before the cancel is still dropped.
#[test]
fn an_application_cancel_ends_jobs_and_leaves_subscriptions_running() {
    const N: u64 = 5;
    let k: Kept = Arc::default();
    let mut h: Host<Subscribed, Rebuild> = Host::new(Subscribed::default(), 100, 50);
    h.set_spawner(Box::new(Keep(k.clone())));
    h.app.subs.declare(SUB, 0);
    h.app.outbox.push(Descriptor::new(KIND, 0));
    h.pump();
    let sub = kept(&k, SUB);
    let task = kept(&k, KIND);

    for n in 0..N {
        sub.send(n).expect("capacity");
    }
    h.pump();
    assert_eq!(h.app.landed.len() as u64, N, "setup: the subscription's ticks land before the cancel");

    // The application cancels its task.
    h.app.cancel = true;
    h.pump();
    let (at, stale0) = (h.app.landed.len(), h.inbox.stale());

    for n in 0..N {
        sub.send(100 + n).expect("capacity");
    }
    task.send(999).expect("capacity");
    h.pump();
    let applied = h.app.landed.len() - at;
    let dropped = h.inbox.stale() - stale0;
    println!(
        "after cancel: {N} ticks sent, {applied} applied, {dropped} dropped as stale, \
         subscriptions running {}, started/stopped {:?}",
        h.subscriptions_running(),
        h.subscription_counts()
    );
    assert_eq!(applied as u64, N, "a cancel silenced a running subscription: {N} sent, {applied} applied");
    assert!(!h.app.landed.contains(&999), "the cancelled task's result reached the app");
    assert_eq!(dropped, 1, "only the cancelled task's result is stale");
    assert_eq!(h.subscription_counts(), (1, 0), "the subscription was neither stopped nor restarted");
}

/// **A sender the application holds itself survives a cancel** — the
/// owner's recommended answer to T94.0's question (D6,
/// `docs/plan-review-fixes-282f4ac4.md` §4; no finding id). `Host::sender`
/// is neither a job nor a subscription: an application keeps it as long
/// as it likes, as `examples/wake-gate` does for a worker it started
/// itself. Minted at the epoch, it went silent for good the first time
/// the application cancelled some unrelated task, with nothing to restart
/// it. Counted, not timed: the test is the worker, and sends in an order
/// it sets up.
///
/// Both directions in one session: the held sender delivers every message
/// it sends after the cancel, and a job spawned before the cancel is still
/// dropped.
#[test]
fn an_application_held_sender_survives_a_cancel() {
    const N: u64 = 5;
    let k: Kept = Arc::default();
    let mut h: Host<Subscribed, Rebuild> = Host::new(Subscribed::default(), 100, 50);
    h.set_spawner(Box::new(Keep(k.clone())));
    h.app.outbox.push(Descriptor::new(KIND, 0));
    h.pump();
    let held = h.sender();
    let task = kept(&k, KIND);

    held.send(1).expect("capacity");
    h.pump();
    assert_eq!(h.app.landed, vec![1], "setup: the held sender delivers before the cancel");

    h.app.cancel = true;
    h.pump();
    let (at, stale0) = (h.app.landed.len(), h.inbox.stale());
    for n in 0..N {
        held.send(100 + n).expect("capacity");
    }
    task.send(999).expect("capacity");
    h.pump();
    let applied = h.app.landed.len() - at;
    let dropped = h.inbox.stale() - stale0;
    println!("after cancel: {N} sent on Host::sender, {applied} applied, {dropped} dropped as stale (want {N}, 1)");
    assert_eq!(applied as u64, N, "a cancel silenced an application-held sender: {N} sent, {applied} applied");
    assert!(!h.app.landed.contains(&999), "the cancelled task's result reached the app");
    assert_eq!(dropped, 1, "only the cancelled task's result is stale");
}
