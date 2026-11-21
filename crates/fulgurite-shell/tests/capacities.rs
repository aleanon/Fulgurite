//! **Capacities are the consumer's** — M92/T92.36
//! (`docs/plan-goal-fixes-d06e7bec.md`, theme 6 of
//! `docs/results-review-d06e7bec.md`).
//!
//! The outbox, the timer table, the subscription set, the request queue
//! (M92/T92.91, R-g-close-20) and the worker pool were sized by constants
//! in the core: 32, 8, 16, 8, and 4 workers with 32 long threads. A small target paid for all of it and nothing
//! could ask for more. They are the application's and the program's
//! now, and these are the two ends a window sees:
//!
//! - what a table refuses reaches `app.diagnostics`, through the
//!   session's own agent bridge, so a drive can see a capacity chosen
//!   too small;
//! - `Program::workers` sizes the pool the window installs.
//!
//! `tests/outbox.rs` has the host's own reading (`Host::refusals`), and
//! `fixtures/embedded/tests/timer.rs` the tables without `std`.

#[path = "support/patience.rs"]
mod patience;
use std::collections::HashSet;
use std::sync::Mutex;
use std::thread::ThreadId;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};

use fulgurite::deferred::{AnyOutbox, AnySubs, AnyTimers, Descriptor, Outbox, Subs, Timers};
use fulgurite::event::App;
use fulgurite::prelude::*;
use fulgurite::spawn::JobFn;
use fulgurite::Color;
use fulgurite_shell::program::application;
use fulgurite_shell::session::{Crashing, FrameSource, Local, Screen, Session};
use fulgurite_shell::{Host, Workers};
use fulgurite_widgets::prelude::*;
use serde_json::Value;

const KIND_TICK: u64 = 1;
const KIND_WHERE: u64 = 2;
const KIND_FEED: u64 = 3;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("count")]
    count: Label<String>,
}

/// Every table at a capacity nobody could choose before: two requests,
/// one timer, one subscription.
#[derive(Default)]
struct Tight {
    ui: Ui,
    outbox: Outbox<2>,
    timers: Timers<1>,
    subs: Subs<1>,
    requests: fulgurite::request::Requests<2>,
    ticks: u32,
    landed: u32,
}

/// Which threads ran a [`place`] job. A static because a job is a
/// non-capturing `fn`; one test uses this kind.
static RAN_ON: Mutex<Vec<ThreadId>> = Mutex::new(Vec::new());
/// When set, a [`place`] job waits until two have run at once: the
/// overlap the many-worker arm needs, made an order rather than left to
/// two 30 ms sleeps happening to coincide (docs/results-load-independence.md).
static OVERLAP: AtomicBool = AtomicBool::new(false);
/// [`place`] bodies running now, and the most at once.
static RUNNING: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn place(d: Descriptor, tx: &fulgurite::inbox::Sender<u64>) {
    RAN_ON.lock().unwrap().push(std::thread::current().id());
    PEAK.fetch_max(RUNNING.fetch_add(1, SeqCst) + 1, SeqCst);
    if OVERLAP.load(SeqCst) {
        // A pool that runs one job at a time never gets here twice at
        // once; the hang ceiling then ends the job and the run fails on
        // its thread count.
        if patience::within(patience::HANG / 2, || PEAK.load(SeqCst) >= 2).is_none() {
            // Once is enough to fail the run; the rest do not wait again.
            OVERLAP.store(false, SeqCst);
        }
    }
    RUNNING.fetch_sub(1, SeqCst);
    let _ = tx.send(d.payload);
}

impl App for Tight {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self {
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
        if m == u64::MAX {
            this.ticks += 1;
        } else {
            this.landed += 1;
        }
        true
    }
    fn outbox(&mut self) -> Option<&mut AnyOutbox> {
        Some(&mut self.outbox)
    }
    fn timers(&mut self) -> Option<&mut AnyTimers> {
        Some(&mut self.timers)
    }
    fn subscriptions(&mut self) -> Option<&mut AnySubs> {
        Some(&mut self.subs)
    }
    fn requests(&mut self) -> Option<&mut fulgurite::request::AnyRequests> {
        Some(&mut self.requests)
    }
    fn now(d: Descriptor) -> Option<u64> {
        (d.kind == KIND_TICK).then_some(u64::MAX)
    }
    fn job_for(d: Descriptor) -> Option<JobFn<u64>> {
        (d.kind == KIND_WHERE).then_some(place as JobFn<u64>)
    }
}

struct Blind;

impl Screen for Blind {
    fn present(&mut self, _src: &mut dyn FrameSource, _page: Color) -> fulgurite_shell::session::FrameTimes {
        Default::default()
    }
    fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
        None
    }
    fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        None
    }
}

fn diagnostics(s: &mut Local<Tight, Crashing>) -> Value {
    let req = r#"{"jsonrpc":"2.0","id":1,"method":"app.diagnostics","params":{}}"#;
    let r: Value = serde_json::from_str(&s.agent(req, &mut Blind)).expect("the reply is JSON");
    assert!(r.get("error").is_none(), "app.diagnostics failed: {r}");
    r["result"].clone()
}

/// **What each table refused is in `app.diagnostics`.** One overrun of
/// each: a third request into two slots, a second timer into one, a
/// second subscription into one, and a 100 ms frame of a 10 ms timer
/// into an outbox with room for two firings.
///
/// Through `Session::agent`, which is the bridge a window's agent uses:
/// the counts are read by `Host` at the drain, kept, and forwarded by
/// the session's `AgentHost`. Shown red by removing that forward (the
/// trait's provided `None`): "deferred" is `null`.
#[test]
fn the_agent_publishes_what_each_table_refused() {
    let host: Host<Tight, _, _> = Host::new(Tight::default(), 200, 100);
    let mut s = Local::from_host(host, "capacities", Color(255, 255, 255, 255), Crashing);
    s.frame(0.0, 200, 100);

    let before = diagnostics(&mut s)["deferred"].clone();
    println!("before: {before}");
    assert_eq!(
        before,
        serde_json::json!({
            "outbox_refused": 0, "timers_refused": 0, "subscriptions_refused": 0, "timer_firings_coalesced": 0,
            "requests_refused": 0
        }),
        "setup: a fresh application has refused nothing, and the block is there to say so"
    );

    let app = &mut s.host.app;
    // An unknown kind, so the three requests are only counted.
    let pushed: Vec<bool> = (0..3).map(|i| app.outbox.push(Descriptor::new(999, i))).collect();
    let timers = [app.timers.every(KIND_TICK, 0, 10.0), app.timers.every(KIND_TICK, 1, 10.0)];
    let subs = [app.subs.declare(KIND_FEED, 0), app.subs.declare(KIND_FEED, 1)];
    assert_eq!(pushed, [true, true, false], "setup: the third request did not fit");
    assert_eq!(timers, [true, false], "setup: the second timer did not fit");
    assert_eq!(subs, [true, false], "setup: the second subscription did not fit");
    // A third platform request into a queue of two (T92.91): unanswerable
    // window ids, so the two that fit do nothing when they are taken.
    let asked: Vec<bool> =
        (0..3).map(|i| app.requests.push(fulgurite::request::Request::CloseWindow { window: 9_000 + i })).collect();
    assert_eq!(asked, [true, true, false], "setup: the third platform request did not fit in a queue of two");
    s.frame(0.0, 200, 100);
    // Ten periods in one frame, and room for two firings.
    s.frame(100.0, 200, 100);

    let d = diagnostics(&mut s)["deferred"].clone();
    println!("after one overrun of each: {d} (handler ran {} times)", s.host.app.ticks);
    assert_eq!(s.host.app.ticks, 2, "setup: the two firings that fit were applied");
    assert_eq!(d["outbox_refused"], 1, "{d}");
    assert_eq!(d["timers_refused"], 1, "{d}");
    assert_eq!(d["subscriptions_refused"], 1, "{d}");
    assert_eq!(d["timer_firings_coalesced"], 8, "{d}");
    assert_eq!(d["requests_refused"], 1, "{d}");

    // M92/T92.96 (R-g-robust-10): the layout's measurer repairs travel the
    // same bridge. This tree's measurer is honest, so the count is 0, and
    // a `null` would be the trait's provided answer: the forward missing.
    let repairs = diagnostics(&mut s)["layout_repairs"].clone();
    println!("layout_repairs: {repairs} (want 0, not null)");
    assert_eq!(repairs, serde_json::json!(0), "the session does not forward `layout_repairs`");
}

/// **`Program::workers` sizes the window's pool.** Six jobs asked for
/// two a frame run on one thread under `workers(1, 0)`, and on more than
/// one under `workers(3, 0)`, where each job waits until two have run at
/// once (so the overlap is set up, not a race of 30 ms sleeps); the pool was "the machine's parallelism,
/// between 2 and 4" for every program, so one worker could not be asked
/// for.
///
/// Shown red by having `Host::pool` ignore the program's setting: "ran
/// on 2 thread(s) (bound 1)" or more, by the machine.
#[test]
fn a_programs_workers_are_the_pool_its_window_installs() {
    let mut seen = Vec::new();
    for cap in [1usize, 3] {
        RAN_ON.lock().unwrap().clear();
        PEAK.store(0, SeqCst);
        OVERLAP.store(cap > 1, SeqCst);
        let program = application(Tight::default).size(200, 100).workers(cap, 0);
        let mut s = Local::from_program(program, Crashing);
        s.frame(0.0, 200, 100);
        for round in 0..3 {
            for i in 0..2 {
                assert!(s.host.app.outbox.push(Descriptor::new(KIND_WHERE, round * 2 + i)), "setup: the request fit");
            }
            s.frame(0.0, 200, 100);
        }
        let landed = patience::within(patience::HANG, || {
            s.frame(5.0, 200, 100);
            s.host.app.landed >= 6
        });
        assert!(landed.is_some(), "setup: only {} of 6 jobs landed", s.host.app.landed);
        let ran: HashSet<ThreadId> = RAN_ON.lock().unwrap().iter().copied().collect();
        println!("workers({cap}, 0): 6 jobs ran on {} thread(s) (bound {cap})", ran.len());
        seen.push(ran.len());
        assert!(ran.len() <= cap, "6 jobs ran on {} thread(s) (bound {cap})", ran.len());
    }
    assert_eq!(seen[0], 1, "one worker is one thread");
    assert!(seen[1] > 1, "setup: with room for three, six overlapping jobs used more than one ({})", seen[1]);
}

/// A program that does not say gets a pool sized from the machine and
/// **from its application's own subscription table**: twice the
/// capacity, which was twice a constant 16.
#[test]
fn an_unset_pool_follows_the_applications_subscription_capacity() {
    let mut h: Host<Tight, fulgurite::Rebuild> = Host::new(Tight::default(), 200, 100);
    let pool = h.pool();
    println!("unset: {} workers (2 to 4), {} long threads (bound 2: twice Subs<1>)", pool.cap(), pool.long_cap());
    assert_eq!(pool.long_cap(), 2, "twice the application's one subscription slot");
    assert!((2..=4).contains(&pool.cap()), "{} workers", pool.cap());
    assert_eq!(Workers::for_machine(1).long, 2);

    h.set_workers(Workers { pool: 7, long: 40 });
    let pool = h.pool();
    assert_eq!((pool.cap(), pool.long_cap()), (7, 40), "and a program that says is taken at its word");
}
