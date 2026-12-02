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
