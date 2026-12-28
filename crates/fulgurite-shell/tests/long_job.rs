//! **An application's job marked long runs on a thread of its own** —
//! M104/T104.17 (GitHub #21).
//!
//! A job ran on the shared pool whatever it did, and only the host's
//! subscription diff could set `Job::long`, so a few jobs that block for
//! minutes (a command-line agent's turn) took every worker and short
//! reads queued behind them. `App::long_job` marks a descriptor's job
//! long, and `Threads` runs it as it runs a subscription's body.
//!
//! On a one-worker pool: a held job that records its thread's name and
//! then waits to be released, and a short job sent while it holds. The
//! name is the deterministic check (`fulgurite-sub-N` is a long job's
//! thread, `fulgurite-job-N` a worker); the short job's result arriving
//! while the held one still holds is the issue's own symptom, waited for
//! with a hang ceiling (`docs/results-load-independence.md`).

#[path = "support/patience.rs"]
mod patience;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use fulgurite::deferred::{AnyOutbox, Descriptor, Outbox};
use fulgurite::event::App;
use fulgurite::prelude::*;
use fulgurite::spawn::{JobFn, Threads};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

const HELD: u64 = 1;
const SHORT: u64 = 2;
/// A long job that only records its thread: `Host::reissue`'s case.
const NAMED: u64 = 3;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    a: Fixed,
}

#[derive(Default)]
struct Work {
    ui: Ui,
    outbox: Outbox<8>,
    seen: Vec<u64>,
}

/// The held job's thread name, once it has started.
static HELD_ON: Mutex<Option<String>> = Mutex::new(None);
/// Whether the held job is holding its thread right now.
static HOLDING: AtomicBool = AtomicBool::new(false);
/// Set by the test to let the held job end.
static RELEASE: AtomicBool = AtomicBool::new(false);

fn held(_d: Descriptor, tx: &fulgurite::inbox::Sender<u64>) {
    *HELD_ON.lock().unwrap() = std::thread::current().name().map(str::to_owned);
    HOLDING.store(true, Ordering::SeqCst);
    // A ceiling, so a run whose test failed still ends: 2 min.
    for _ in 0..60_000 {
        if RELEASE.load(Ordering::SeqCst) || tx.is_stopped() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    HOLDING.store(false, Ordering::SeqCst);
    let _ = tx.send(HELD);
}

/// The `NAMED` job's thread name.
static NAMED_ON: Mutex<Option<String>> = Mutex::new(None);

fn named(_d: Descriptor, tx: &fulgurite::inbox::Sender<u64>) {
    *NAMED_ON.lock().unwrap() = std::thread::current().name().map(str::to_owned);
    let _ = tx.send(NAMED);
}

fn short(_d: Descriptor, tx: &fulgurite::inbox::Sender<u64>) {
    let _ = tx.send(SHORT);
}

impl App for Work {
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
        this.seen.push(m);
        true
    }
    fn outbox(&mut self) -> Option<&mut AnyOutbox> {
        Some(&mut self.outbox)
    }
    fn job_for(d: Descriptor) -> Option<JobFn<u64>> {
        match d.kind {
            HELD => Some(held),
            SHORT => Some(short),
            NAMED => Some(named),
            _ => None,
        }
    }
    fn long_job(d: Descriptor) -> bool {
        d.kind == HELD || d.kind == NAMED
    }
}

#[test]
fn a_job_marked_long_takes_no_worker_and_a_short_job_lands_while_it_holds() {
    let mut h: Host<Work> = Host::new(Work::default(), 100, 40);
    // One worker, room for one long thread: the shape where a held job on
    // the pool leaves nothing for the short one.
    h.set_spawner(Box::new(Threads::new(1, 1)));
    h.pump();

    h.app.outbox.push(Descriptor::new(HELD, 0));
    h.pump();
    patience::until("the held job started", || HOLDING.load(Ordering::SeqCst));
    let name = HELD_ON.lock().unwrap().clone().unwrap_or_default();
    println!("held job ran on thread {name:?} (want fulgurite-sub-*, not the pool's fulgurite-job-*)");
    assert!(name.starts_with("fulgurite-sub-"), "a job marked long ran on {name:?}: it took a pool worker");

    h.app.outbox.push(Descriptor::new(SHORT, 0));
    let took = patience::until("the short job's result", || {
        h.pump();
        h.app.seen.contains(&SHORT)
    });
    let still = HOLDING.load(Ordering::SeqCst);
    println!("short job landed after {took:?}, the held job still holding: {still} (want true); seen {:?}", h.app.seen);
    assert!(still, "setup: the held job ended before the short one landed, so nothing was shown");
    assert_eq!(h.app.seen, vec![SHORT], "only the short job's result is in");

    RELEASE.store(true, Ordering::SeqCst);
    patience::until("the held job's own result", || {
        h.pump();
        h.app.seen.contains(&HELD)
    });
    assert_eq!(h.app.seen, vec![SHORT, HELD]);
}

/// **A re-issued job is asked again** — `Host::reissue`, the other site
/// that builds an application's job (a hot library's boot re-issues what
/// the old build had in flight).
#[test]
fn a_reissued_job_marked_long_runs_on_a_thread_of_its_own() {
    let mut h: Host<Work> = Host::new(Work::default(), 100, 40);
    h.set_spawner(Box::new(Threads::new(1, 1)));
    h.pump();
    let r = h.reissue(&[Descriptor::new(NAMED, 0)]);
    assert_eq!(r.spawned, 1, "setup: the re-issued job was not spawned: {r:?}");
    patience::until("the re-issued job's result", || {
        h.pump();
        h.app.seen.contains(&NAMED)
    });
    let name = NAMED_ON.lock().unwrap().clone().unwrap_or_default();
    println!("re-issued long job ran on thread {name:?} (want fulgurite-sub-*)");
    assert!(name.starts_with("fulgurite-sub-"), "a re-issued job marked long ran on {name:?}: it took a pool worker");
}
