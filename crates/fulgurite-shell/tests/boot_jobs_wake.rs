//! **A boot job's result wakes an idle window** — R-core-data-1
//! (`docs/results-review-26ff183.md`).
//!
//! `Local::from_program` installs the thread spawner, which starts the
//! jobs a program's boot returned. The window calls `Session::set_waker`
//! afterwards. A `Sender` copied the inbox's waker when it was minted, so
//! a boot job's sender had none. Its result sat in the queue of a window
//! idling in `ControlFlow::Wait` until the user moved the mouse.
//!
//! This builds the session the way the window does, installs a counting
//! waker after it, and only then lets the job send. The job waits on a
//! flag, so its send cannot race ahead of `set_waker`. That ordering is
//! asserted as setup, because a send made before any waker existed is
//! drained by the window's first frame and proves nothing here.
#![cfg(feature = "truetype")]

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use fulgurite::event::App;
use fulgurite::inbox::Waker;
use fulgurite::prelude::*;
use fulgurite::deferred::Descriptor;
use fulgurite::spawn::Job;
use fulgurite_shell::program::application;
use fulgurite_shell::session::{Crashing, Local, Session};
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    panel: Fixed,
}

#[derive(Default)]
struct Loaded {
    ui: Ui,
    landed: Vec<u64>,
}

impl App for Loaded {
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
}

/// Set once the waker is installed; the job sends only after it.
static RELEASED: AtomicBool = AtomicBool::new(false);
/// Set when the job has started, so the test knows the spawner ran it.
static STARTED: AtomicBool = AtomicBool::new(false);
/// Set by the job just before it sends.
static SENDING: AtomicBool = AtomicBool::new(false);

fn load(d: Descriptor, tx: &fulgurite::inbox::Sender<u64>) {
    STARTED.store(true, Ordering::SeqCst);
    let until = Instant::now() + Duration::from_secs(10);
    while !RELEASED.load(Ordering::SeqCst) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(1));
    }
    SENDING.store(true, Ordering::SeqCst);
    let _ = tx.send(d.payload);
}

#[derive(Default)]
struct Counting(AtomicUsize);

impl Waker for Counting {
    fn wake(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

fn wait_for(what: impl Fn() -> bool) -> bool {
    let until = Instant::now() + Duration::from_secs(10);
    while !what() {
        if Instant::now() > until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    true
}

#[test]
fn a_boot_jobs_result_wakes_the_window() {
    const JOB: Job<u64> = Job { desc: Descriptor { kind: 7, step: 0, payload: 500 }, job: load, on_fail: None, long: false };
    let program = application(|| (Loaded::default(), vec![JOB]));
    let mut session = Local::from_program(program, Crashing);
    fulgurite_shell::fonts::lend(&mut session);
    assert!(wait_for(|| STARTED.load(Ordering::SeqCst)), "setup: the boot's job never started");

    let proxy = Arc::new(Counting::default());
    session.set_waker(proxy.clone());
    assert!(!SENDING.load(Ordering::SeqCst), "setup: the job sent before the waker was installed");
    RELEASED.store(true, Ordering::SeqCst);

    let woke = wait_for(|| proxy.0.load(Ordering::SeqCst) > 0);
    println!(
        "boot job started before set_waker, sent after it: {} wake(s) (want >= 1)",
        proxy.0.load(Ordering::SeqCst)
    );
    assert!(SENDING.load(Ordering::SeqCst), "setup: the job never reached its send");
    assert!(woke, "a boot job's result did not wake the window");
}
