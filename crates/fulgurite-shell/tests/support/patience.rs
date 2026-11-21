//! **Waiting and timing on a machine that is not idle** — the helpers
//! the pre-commit tests use so that none of them depends on an idle
//! machine (`docs/results-load-independence.md`).
//!
//! The reference machine is a desktop in use, and CI runs on it beside
//! whatever its owner is doing. Two rules follow, and these helpers are
//! how a test keeps them:
//!
//! * **A wait is for a condition, with a ceiling that only catches a
//!   hang.** [`until`] polls the state the test is about and gives up
//!   only past [`HANG`], printing how long the wait actually took. A
//!   fixed sleep followed by a check is a race the load decides.
//! * **A complexity claim is judged on CPU time, interleaved.** [`cpu`]
//!   is the calling thread's own CPU time, which a preempted thread does
//!   not accrue; the two sizes are timed alternately, so a burst of load
//!   lands on both and not on one.
//!
//! Included by `#[path]` from each test that needs it, in this crate and
//! beside it.
#![allow(dead_code)]

use std::time::{Duration, Instant};

/// How long a wait may take before it is called a hang. It decides only
/// a test that would otherwise wait for ever, so it is generous: a
/// loaded machine takes milliseconds where an idle one takes
/// microseconds, never a minute.
pub const HANG: Duration = Duration::from_secs(60);

/// Poll `ready` every millisecond until it holds, and answer how long it
/// took; past [`HANG`], panic naming `what`.
pub fn until(what: &str, ready: impl FnMut() -> bool) -> Duration {
    match within(HANG, ready) {
        Some(took) => took,
        None => panic!("{what}: not reached within {} s (a hang, not a slow machine)", HANG.as_secs()),
    }
}

/// Poll `ready` every millisecond for at most `ceiling`: how long it
/// took, or `None` if it never held.
pub fn within(ceiling: Duration, mut ready: impl FnMut() -> bool) -> Option<Duration> {
    let t = Instant::now();
    loop {
        if ready() {
            return Some(t.elapsed());
        }
        if t.elapsed() > ceiling {
            return None;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The calling thread's CPU time (`CLOCK_THREAD_CPUTIME_ID`): what it
/// ran, not how long it waited to run. Preemption, which is most of what
/// load does to a single-threaded measurement, does not move it.
#[cfg(unix)]
pub fn cpu() -> Duration {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `ts` is a valid, writable timespec, and the clock id is a
    // constant the C library defines.
    let rc = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) };
    assert_eq!(rc, 0, "clock_gettime(CLOCK_THREAD_CPUTIME_ID) failed");
    Duration::new(ts.tv_sec as u64, ts.tv_nsec as u32)
}

/// Elsewhere, a monotonic stand-in: no thread clock, so load can move it.
#[cfg(not(unix))]
pub fn cpu() -> Duration {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed()
}

/// The 1-minute load average, printed beside a timing so a reader can
/// see what the machine was doing.
pub fn load() -> String {
    std::fs::read_to_string("/proc/loadavg").map_or_else(|_| "?".into(), |s| s.split(' ').next().unwrap_or("?").to_owned())
}
