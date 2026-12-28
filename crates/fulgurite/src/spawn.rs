//! Where deferred work runs — M28/T28.3, `docs/plan-tasks.md` §2.2.
//!
//! `docs/plan-agent-parity.md`'s appendix settled the location: a spawner
//! is `dyn` at the **shell**, never a widget field and never a new type
//! parameter on `Host`. This module is the seam, not a runtime.
//!
//! # What a job is
//!
//! A job body is code by necessity. The only form that is not *a code
//! reference in flight* is a non-capturing `fn` pointer supplied at spawn
//! from the currently loaded build:
//!
//! ```text
//! fn(Descriptor, &Sender<M>)
//! ```
//!
//! Not a boxed closure. An `fn` parameter refuses a capturing closure at
//! the call site, by type — the same guarantee the handler fields
//! already have, for the same reason: a swap rebuilds the tree through
//! the new build's boot but cannot reach into work already in flight
//! and swap the pointer it captured (`docs/events-decision.md` rule 3).
//!
//! The pointer is read out of the loaded build *at the moment of spawn*
//! and is gone by the time the result comes back. What crosses the frame
//! boundary is the [`Descriptor`] and the message: data both ways.

use crate::deferred::Descriptor;
use crate::inbox::Sender;

/// The body of a job, as the type an application's table returns.
///
/// A named alias because the bare spelling —
/// `fn(Descriptor, &Sender<M>)` inside an `Option` inside a return type
/// — trips clippy's type-complexity lint, and because naming it is where
/// the one rule about it belongs: **non-capturing, by type**. An `fn`
/// pointer refuses a capturing closure at the call site, which is what
/// keeps a code reference out of flight when the result comes back.
pub type JobFn<M> = fn(Descriptor, &Sender<M>);

/// Why a job produced no result — M28/T28.9.
///
/// The plan had no failure story and the review was right that one is
/// needed **before** anything is built on top: under the thread default
/// a panicking job unwinds, its sender drops, and a chain waiting on
/// that completion stalls forever with nothing observing it.
///
/// Both variants become a **failure result the application applies like
/// any other** — data, not a callback. That is the same answer the rest
/// of this milestone gives, for the same reason: a callback would be a
/// code reference, and a chain that stalls silently is worse than one
/// that reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The job body panicked. It was caught at the spawner, so the
    /// process lives and the chain is told.
    Panicked,
    /// The job never started — the OS refused a thread, no spawner was
    /// installed, or [`Threads`] already runs its [`Threads::long_cap`] of long
    /// jobs (M91/T91.35).
    NotStarted,
}

/// How an application turns a failure into one of its own messages.
///
/// `None` means "this application does not model that failure", and the
/// drop is counted rather than a message invented: `Host::unmodelled_failures`
/// (M47/T47.6). So is a job spawned with no `FailFn` at all. A spawn
/// refused for want of a spawner is `Host::unspawned`'s, not this one's.
pub type FailFn<M> = fn(Descriptor, Failure) -> Option<M>;

/// One unit of deferred work: a descriptor and the code that runs it.
///
/// `job` is read from the currently loaded build at spawn time, which is
/// what keeps the `fn` pointer out of flight.
pub struct Job<M: 'static> {
    /// What to do.
    pub desc: Descriptor,
    /// How, in the build that spawned it. Non-capturing by type.
    pub job: JobFn<M>,
    /// What to send if it never produces a result — M28/T28.9. Supplied
    /// by `Host::spawn` from `App::failed`, out of the same currently
    /// loaded build as `job`.
    pub on_fail: Option<FailFn<M>>,
    /// **A job that may never return** — a subscription's stream
    /// (M91/T91.35, R-core-data-3). [`Threads`] runs it on a thread of
    /// its own instead of a pool worker, because a body that runs until
    /// it is stopped would otherwise hold that worker for as long as it
    /// runs: two looping clips on a two-worker pool left no worker for a
    /// timer's job, which then never landed.
    ///
    /// **Set by the host**: for every subscription's body (`Host`'s
    /// `diff_subscriptions`), and for an application's job that
    /// [`App::long_job`](crate::event::App::long_job) marks long
    /// (M104/T104.17, GitHub #21); every other job is `false`. A field
    /// rather than a provided method on [`Spawner`], so no wrapper can
    /// inherit a default that answers wrongly. It is not part of the
    /// [`Descriptor`], which is what a reload carries across a swap: a
    /// re-issued job is asked `long_job` again in the build that re-issues
    /// it, and is never a subscription's (`Host::reissuable` leaves those
    /// out).
    pub long: bool,
}

impl<M: 'static> Clone for Job<M> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<M: 'static> Copy for Job<M> {}

/// Somewhere to run jobs — the `dyn` seam.
///
/// Three implementations ship, and the third exists because a test needs
/// **deterministic *and* deferred** at once:
///
/// | spawner | for |
/// |---|---|
/// | [`Threads`] | the default: a small pool of long-lived workers, no dependency (a thread per job until M47/T47.3), and a thread of its own for each [long](Job::long) job |
/// | [`Immediate`] | runs the job synchronously at spawn — tests that do not care when |
/// | [`Queued`] | records the job and runs nothing until asked. The only one that can assert "*not* the frame that spawned it" without a sleep |
///
/// [`Immediate`] and [`Queued`] run a [long](Job::long) job as they run
/// any other, on the thread that asks: a body that never returns hangs
/// that thread, which is the same answer either gives for any job that
/// never returns.
///
/// A real async runtime would be a fourth, opt-in behind a feature, if
/// anything ever needs one. `docs/plan-tasks.md` §0.3's crate budget
/// applies and **no figure exists for it**, which is why the default
/// takes no dependency at all.
pub trait Spawner<M: 'static>: Send {
    /// Start `job`, or arrange for it to start. Results come back
    /// through `tx`.
    fn spawn(&mut self, job: Job<M>, tx: Sender<M>);

    /// Run whatever this spawner is holding, and say how many.
    ///
    /// Only [`Queued`] holds anything; a spawner that has already
    /// started everything it was given answers zero. It is on the trait
    /// rather than on `Queued` because a spawner lives behind `dyn` at
    /// the shell — a test that had to downcast to reach it would be
    /// testing the box, and a harness driving a queued spawner
    /// generically is the shape a deterministic test needs.
    ///
    /// **Required** since M92/T92.32. It was provided, answering zero,
    /// on the reasoning that nothing wraps a spawner. A program's own
    /// spawner (`Program::spawner` in the shell) is a wrapper as often
    /// as not, one that counts or traces and hands the job to
    /// [`Threads`] or [`Queued`], and under the provided body a wrapper
    /// around `Queued` held its jobs forever while answering that it
    /// held none.
    fn run_pending(&mut self) -> usize;
}

/// A small pool of long-lived workers — the default, and no dependency.
///
/// `docs/plan-tasks.md` §0.3: no figure in this repository says what an
/// async runtime would cost, because nobody has measured one, so the
/// default takes no crate at all.
///
/// **A pool since M47/T47.3** (R7-F5, `docs/plan-timers-wake.md` §2.3).
/// It was one `std::thread` per job, and a timer firing is a job, so a
/// window with a 120 ms timer created a thread per tick: strace counted
/// 28 clones for 28 ticks of `tasks-demo`. Now jobs go through a channel
/// to at most [`Threads::cap`] workers, started **lazily** — one when a
/// job arrives and no worker is free — so a window that never spawns
/// creates no thread, and one that spawns only timer ticks creates one.
///
/// **What it costs**: a job that blocks occupies a worker, and with every
/// worker busy the next job waits in the channel — timer jobs included.
/// A cap of at least two is what keeps one slow job from holding a tick
/// back (T47.3's accepting check runs a 400 ms job beside a 120 ms
/// timer). **Both caps are the caller's** (M92/T92.36): [`Threads::new`]
/// takes them, and there is no default here. A window's pool is sized by
/// its `Program`.
/// `docs/results-tasks.md` T47.3 has the spawn-to-apply figure the kill
/// rule judged it on.
///
/// **A [long](Job::long) job — a subscription, or an application's job
/// marked long (M104/T104.17) — gets a thread of its own** (M91/T91.35,
/// R-core-data-3), named `fulgurite-sub-N`, and never a worker. A subscription's body runs until it is stopped, so on the
/// pool it held a worker for its whole life: two looping clips on a
/// two-worker pool and no timer, task or chain step ran again
/// (`tests/subscriptions.rs`, 0 timer firings in 400 ms). **Live** long
/// threads are bounded at [`Threads::long_cap`], not declared ones: a
/// body that never asks `Sender::is_stopped` keeps its thread after its
/// subscription is stopped, and a declare/undeclare cycle would
/// otherwise add a thread per cycle. A long job past the bound is not
/// started and reported as [`Failure::NotStarted`].
///
/// **What it does not track**: whether a job is in flight. That is the
/// host's ledger (`Host::in_flight`), built on the sender the host hands
/// every job ([`crate::inbox::Inbox::tracked_sender`]), so it holds under
/// any spawner, not only this one.
///
/// Dropping it closes the channel: workers finish what is queued and
/// exit. They are not joined, so a drop never waits on a slow job.
pub struct Threads {
    queue: std::sync::mpsc::Sender<PoolTask>,
    rx: std::sync::Arc<std::sync::Mutex<std::sync::mpsc::Receiver<PoolTask>>>,
    /// Workers waiting on the channel right now.
    idle: std::sync::Arc<core::sync::atomic::AtomicUsize>,
    /// Jobs sent and not yet taken by a worker.
    waiting: std::sync::Arc<core::sync::atomic::AtomicUsize>,
    started: usize,
    cap: usize,
    /// The most [long](Job::long) jobs' threads alive at once.
    long_cap: usize,
    /// [Long](Job::long) jobs' threads alive right now: incremented
    /// before the thread starts, decremented when its body ends (a drop
    /// guard, so a panic counts too).
    long_live: std::sync::Arc<core::sync::atomic::AtomicUsize>,
    /// Long jobs' threads ever started.
    long_started: usize,
}

/// One job as a worker sees it: its body, its sender and its failure
/// report, already paired.
type PoolTask = Box<dyn FnOnce() + Send>;

impl Threads {
    /// A pool of at most `workers` workers (at least one), and at most
    /// `long` threads for [long](Job::long) jobs alive at once. Starts
    /// no thread until the first job.
    ///
    /// **Both are the caller's to choose** (M92/T92.36). They were a
    /// module constant each, 4 and 32, whatever the application: a
    /// kiosk with one timer could not ask for one worker, and a
    /// dashboard with forty feeds could not ask for forty threads.
    ///
    /// `long` bounds *live* threads, not declared subscriptions: past it
    /// a long job is refused ([`Failure::NotStarted`]). A body that
    /// ignores `Sender::is_stopped` keeps its thread after its
    /// subscription is stopped, so twice the application's subscription
    /// capacity leaves room for as many stopped bodies still finishing
    /// their last iteration (M91/T91.35), and is what a `Program` picks
    /// when its application does not say.
    pub fn new(workers: usize, long: usize) -> Threads {
        let (queue, rx) = std::sync::mpsc::channel();
        Threads {
            queue,
            rx: std::sync::Arc::new(std::sync::Mutex::new(rx)),
            idle: Default::default(),
            waiting: Default::default(),
            started: 0,
            cap: workers.max(1),
            long_cap: long,
            long_live: Default::default(),
            long_started: 0,
        }
    }

    /// The most [long](Job::long) jobs' threads alive at once.
    pub fn long_cap(&self) -> usize {
        self.long_cap
    }

    /// [Long](Job::long) jobs' threads alive right now — at most
    /// [`Threads::long_cap`].
    pub fn long_live(&self) -> usize {
        self.long_live.load(core::sync::atomic::Ordering::SeqCst)
    }

    /// Long jobs' threads ever started.
    pub fn long_started(&self) -> usize {
        self.long_started
    }

    /// Run a [long](Job::long) job on a thread of its own — M91/T91.35.
    fn spawn_long<M: Send + 'static>(&mut self, job: Job<M>, tx: Sender<M>) {
        use core::sync::atomic::Ordering::SeqCst;
        // Reserve a slot before the thread exists, so two spawns cannot
        // both see room for one. Refused past the bound: the job never
        // started, and the application is told so.
        if self.long_live.fetch_add(1, SeqCst) >= self.long_cap {
            self.long_live.fetch_sub(1, SeqCst);
            report(&job, &tx, Failure::NotStarted);
            return;
        }
        /// Gives the slot back when the body ends, however it ends.
        struct Slot(std::sync::Arc<core::sync::atomic::AtomicUsize>);
        impl Drop for Slot {
            fn drop(&mut self) {
                self.0.fetch_sub(1, core::sync::atomic::Ordering::SeqCst);
            }
        }
        let slot = Slot(self.long_live.clone());
        // The sender and the job go into the thread through a shared
        // cell, so a refused thread hands them back for the report.
        let cell = std::sync::Arc::new(std::sync::Mutex::new(Some((job, tx))));
        let theirs = cell.clone();
        let spawned = std::thread::Builder::new()
            .name(format!("fulgurite-sub-{}", self.long_started))
            .spawn(move || {
                let _slot = slot;
                let taken = theirs.lock().ok().and_then(|mut g| g.take());
                if let Some((job, tx)) = taken {
                    // Caught, as on a worker (M28/T28.9).
                    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        (job.job)(job.desc, &tx)
                    }));
                    if out.is_err() {
                        report(&job, &tx, Failure::Panicked);
                    }
                }
            });
        match spawned {
            Ok(_) => self.long_started += 1,
            // The OS refused the thread; its closure, and the slot with
            // it, were dropped. The job is still in the cell.
            Err(_) => {
                if let Some((job, tx)) = cell.lock().ok().and_then(|mut g| g.take()) {
                    report(&job, &tx, Failure::NotStarted);
                }
            }
        }
    }

    /// The most workers this pool will start.
    pub fn cap(&self) -> usize {
        self.cap
    }

    /// How many workers it has started — threads created, since a
    /// worker never exits while the pool lives.
    pub fn started(&self) -> usize {
        self.started
    }

    /// Start one worker. `false` if the OS refused the thread.
    fn start_worker(&mut self) -> bool {
        use core::sync::atomic::Ordering::SeqCst;
        let rx = self.rx.clone();
        let idle = self.idle.clone();
        let waiting = self.waiting.clone();
        let spawned = std::thread::Builder::new()
            .name(format!("fulgurite-job-{}", self.started))
            .spawn(move || loop {
                idle.fetch_add(1, SeqCst);
                // The lock is held only while waiting for the next task;
                // a panicking job cannot poison it, because the task runs
                // after the guard is gone and is caught inside it anyway.
                let next = match rx.lock() {
                    Ok(guard) => guard.recv(),
                    Err(_) => return,
                };
                idle.fetch_sub(1, SeqCst);
                match next {
                    Ok(task) => {
                        waiting.fetch_sub(1, SeqCst);
                        task();
                    }
                    // The pool was dropped and the queue is empty.
                    Err(_) => return,
                }
            });
        if spawned.is_ok() {
            self.started += 1;
        }
        spawned.is_ok()
    }
}

impl<M: Send + 'static> Spawner<M> for Threads {
    fn spawn(&mut self, job: Job<M>, tx: Sender<M>) {
        use core::sync::atomic::Ordering::SeqCst;
        // **A job that may never return never takes a worker**
        // (M91/T91.35): it would hold it for as long as it runs.
        if job.long {
            self.spawn_long(job, tx);
            return;
        }
        // **A worker when none is free**, up to the cap. `waiting` counts
        // jobs already queued ahead of this one, so a burst of N starts
        // up to N workers rather than piling onto the one that happened
        // to be idle when the burst began.
        let ahead = self.waiting.load(SeqCst);
        if self.started < self.cap && self.idle.load(SeqCst) <= ahead {
            // `Builder::spawn` rather than `thread::spawn`, because the
            // latter panics when the OS refuses and this is the one
            // place that refusal has somewhere to go. A refusal with
            // workers already running only means the job waits; with
            // none, nothing would ever take it.
            if !self.start_worker() && self.started == 0 {
                report(&job, &tx, Failure::NotStarted);
                return;
            }
        }
        // **The panic is caught here, at the seam** — M28/T28.9.
        //
        // Left to unwind, the worker dies, the `Sender` drops, and a
        // chain waiting on that completion stalls forever with nothing
        // observing it. `catch_unwind` turns that into a value the
        // application applies like any other result, and keeps the
        // worker for the next job.
        //
        // The default hook still prints the panic to stderr, which is
        // wanted: this reports the failure, it does not hide it.
        let task: PoolTask = Box::new(move || {
            let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                (job.job)(job.desc, &tx)
            }));
            if out.is_err() {
                report(&job, &tx, Failure::Panicked);
            }
            // `tx` drops here, after the body and any failure report:
            // that is what ends the job in the host's ledger.
        });
        self.waiting.fetch_add(1, SeqCst);
        // Cannot fail: `self.rx` keeps the receiving end alive for as
        // long as `self` can be called.
        let _ = self.queue.send(task);
    }

    /// A pool starts every job as it is given: it holds nothing.
    fn run_pending(&mut self) -> usize {
        0
    }
}

/// Every job a host has spawned and not yet seen land — M47/T47.3.
///
/// **Its length is the in-flight count.** A descriptor goes in when the
/// host hands its job to a spawner, and comes out once the job's body
/// has returned *and* every result it sent has been drained
/// ([`JobTrack::settled`](crate::inbox::JobTrack::settled)). So a job
/// whose result is still sitting in the inbox is listed, and one whose
/// body is still running is listed, and nothing else is.
///
/// It is one structure for three readers, on purpose, so they cannot
/// disagree: `Host::in_flight` answers from its length (and M48/T48.2's
/// "is anything pending" is that answer); a window's hot swap re-issues
/// its [unsettled](Ledger::unsettled) descriptors to the new build
/// (M49/T49.10, `Host::reissuable`); and a test asks it where it would
/// otherwise have to sleep.
///
/// **What it cannot see**: a clone of a job's sender that outlives the
/// body. Its later results are still applied, untracked — the entry ends
/// with the body, which is the only end a spawner can observe. And a
/// subscription whose job never returns stays listed for as long as it
/// runs, which is the truth about it — until it is **stopped**: since
/// M88/T88.1 a stopped job counts as finished once what it sent and its
/// progress slot are drained ([`JobTrack::settled`](crate::inbox::JobTrack::settled)),
/// so a body that never asks `Sender::is_stopped` is not in flight for
/// ever.
///
/// **And a job whose progress slot is fresh stays listed** (M88/T88.1):
/// its last `Sender::progress` value has not been applied yet.
///
/// Costs one `Arc` and one `Vec` slot per spawn, both off the frame
/// path; pruning is a walk of what is listed, which is what is in flight.
///
/// **Generic over the message since M88/T88.1**, because each entry's
/// [`JobTrack`](crate::inbox::JobTrack) holds the job's progress slot —
/// a value of the application's `Msg` — and the host's pump reads the
/// slots through this list ([`Inbox::drain_progress`](crate::inbox::Inbox::drain_progress)).
pub struct Ledger<M> {
    entries: Vec<(Descriptor, std::sync::Arc<crate::inbox::JobTrack<M>>)>,
}

impl<M> Default for Ledger<M> {
    /// Hand-written: a derive would demand `M: Default`.
    fn default() -> Self {
        Ledger::new()
    }
}

impl<M> Ledger<M> {
    pub const fn new() -> Ledger<M> {
        Ledger { entries: Vec::new() }
    }

    /// List a job the host has just handed to a spawner.
    pub fn record(&mut self, desc: Descriptor, track: std::sync::Arc<crate::inbox::JobTrack<M>>) {
        self.entries.push((desc, track));
    }

    /// Every listed job's track, oldest first — the progress slots the
    /// pump reads (M88/T88.1).
    pub(crate) fn tracks(&self) -> impl Iterator<Item = &crate::inbox::JobTrack<M>> + '_ {
        self.entries.iter().map(|(_, t)| &**t)
    }

    /// Drop every entry that has settled, oldest order kept. Returns how
    /// many went.
    pub fn prune(&mut self) -> usize {
        let before = self.entries.len();
        self.entries.retain(|(_, t)| !t.settled());
        before - self.entries.len()
    }

    /// How many jobs were in flight at the last [`Ledger::prune`].
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// What is listed, oldest first, as of the last [`Ledger::prune`].
    pub fn descriptors(&self) -> impl Iterator<Item = Descriptor> + '_ {
        self.entries.iter().map(|(d, _)| *d)
    }

    /// What is listed **and not settled as of this call**, oldest first:
    /// the data a reload re-issues (M49/T49.10). [`Ledger::descriptors`]
    /// without a prune, for a caller that holds only `&self` — a session
    /// saving itself for a swap. An entry that settled since the last
    /// prune has had its result applied, and re-issuing it would apply
    /// it twice.
    ///
    /// **A stopped job is not listed** (M84/T84.7): its results are
    /// dropped at the drain and the application asked for it to end, so
    /// re-issuing it to a new build would restart a stream the
    /// application had stopped.
    ///
    /// **Nor is a cancelled one** (M91/T91.36, R-core-data-5): `epoch` is
    /// the inbox's current epoch, and a job spawned at another was
    /// cancelled by [`Inbox::cancel`](crate::inbox::Inbox::cancel). Its
    /// results are dropped at the drain as stale; re-issued, the new
    /// build would run it again and apply them, undoing the cancel.
    pub fn unsettled(&self, epoch: u64) -> impl Iterator<Item = Descriptor> + '_ {
        self.entries
            .iter()
            .filter(move |(_, t)| !t.settled() && !t.is_stopped() && t.epoch() == epoch)
            .map(|(d, _)| *d)
    }

    /// Tell every listed job to stop -- M94/T94.24, R-h-close-39. What a
    /// dropped host does: its inbox goes with it, so nothing any job
    /// sends will be applied, and a body that asks `Sender::is_stopped`
    /// between units of work returns instead of running on for ever.
    /// Returns how many were told.
    pub fn stop_all(&self) -> usize {
        let mut n = 0;
        for (_, t) in &self.entries {
            if !t.settled() {
                t.stop();
                n += 1;
            }
        }
        n
    }

    /// Whether a listed job described by `desc` may still deliver
    /// ([`JobTrack::is_running`](crate::inbox::JobTrack::is_running)) --
    /// M94/T94.24, R-h-close-40. A job a spawner refused, or whose body
    /// returned, is listed until its last result is drained and is not
    /// running.
    pub fn is_running(&self, desc: Descriptor) -> bool {
        self.entries.iter().any(|(d, t)| *d == desc && t.is_running())
    }

    /// Tell every listed job described by `desc` to stop
    /// ([`JobTrack::stop`](crate::inbox::JobTrack::stop)) — M84/T84.7.
    /// Returns how many were told.
    ///
    /// The host calls this when a subscription is no longer declared,
    /// with its `(kind, key)` at step 0. Every match is stopped, not the
    /// first: a stream stopped and declared again before its old job
    /// returned has two entries, and the old one is already stopped,
    /// which a second store leaves as it was. The new one is spawned
    /// after this call, so it is never among them. A one-shot job pushed
    /// with the very same descriptor cannot be told apart from the
    /// subscription's and is stopped with it — the ambiguity the host's
    /// "a subscription's job is its `(kind, key)` at step 0" already has.
    pub fn stop(&self, desc: Descriptor) -> usize {
        let mut n = 0;
        for (d, t) in &self.entries {
            if *d == desc && !t.settled() {
                t.stop();
                n += 1;
            }
        }
        n
    }
}

/// Send a failure result, if the application models this one — and
/// count it where the host can read it if not.
///
/// A free function because three spawners need it and none of them owns
/// it. A failure that cannot be expressed is not invented; it is
/// **counted** on the sender's shared counter, which the host reads as
/// `Host::unmodelled_failures` (M47/T47.6, R7-F9). A spawner has no host,
/// but its sender shares a counter with the host's inbox, the way the
/// inbox's refusals already are. Until T47.6 this dropped the failure and
/// its comment said so; `FailFn`'s rustdoc said the host counted it, and
/// nothing did.
fn report<M: Send + 'static>(job: &Job<M>, tx: &Sender<M>, why: Failure) {
    match job.on_fail.and_then(|f| f(job.desc, why)) {
        Some(m) => {
            let _ = tx.send(m);
        }
        None => tx.count_unmodelled(),
    }
}

/// Runs the job synchronously, on the spawning thread, before returning.
///
/// For tests that care *that* a result arrives and not *when*. It cannot
/// assert "not this frame", because under it the answer is always "this
/// frame" — which is what [`Queued`] is for.
#[derive(Default)]
pub struct Immediate;

impl<M: Send + 'static> Spawner<M> for Immediate {
    fn spawn(&mut self, job: Job<M>, tx: Sender<M>) {
        // Caught here too, so a test that uses this spawner sees the
        // same failure shape a threaded one would. A spawner that let
        // the panic through would make the deterministic arm disagree
        // with the shipping one about the thing under test.
        let out =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (job.job)(job.desc, &tx)));
        if out.is_err() {
            report(&job, &tx, Failure::Panicked);
        }
    }

    /// Run at spawn, so nothing is held.
    fn run_pending(&mut self) -> usize {
        0
    }
}

/// Records jobs and runs nothing until [`Queued::run_pending`] is called.
///
/// **Deterministic and deferred at once**, which is the combination an
/// assertion like "the result did not arrive on the frame that spawned
/// it" needs. Under [`Threads`] that assertion is a race; under
/// [`Immediate`] it is false by construction. A review of this plan's
/// first draft found T28.5 asking for exactly this property with neither
/// spawner able to give it, which is why this type exists.
#[derive(Default)]
pub struct Queued<M: 'static> {
    pending: Vec<(Job<M>, Sender<M>)>,
}

impl<M: Send + 'static> Queued<M> {
    /// How many jobs are waiting.
    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    /// Run everything recorded so far, oldest first, and return how many.
    ///
    /// Drains before running, so a job that spawns another leaves the
    /// new one for the *next* call rather than extending this one — an
    /// unbounded loop here would be the same defect the inbox's
    /// per-frame cap removes.
    pub fn run_pending(&mut self) -> usize {
        // take: runs only when spawns are pending, each of which allocated its job; one batch `Vec` per call with any, none when empty
        let batch: Vec<_> = self.pending.drain(..).collect();
        let n = batch.len();
        for (job, tx) in batch {
            let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                (job.job)(job.desc, &tx)
            }));
            if out.is_err() {
                report(&job, &tx, Failure::Panicked);
            }
        }
        n
    }
}

impl<M: Send + 'static> Spawner<M> for Queued<M> {
    fn spawn(&mut self, job: Job<M>, tx: Sender<M>) {
        self.pending.push((job, tx));
    }

    fn run_pending(&mut self) -> usize {
        Queued::run_pending(self)
    }
}
