//! **The event loop does not read the library** -- M94/T94.24,
//! R-h-close-46 (`docs/results-review-282f4ac4.md` §7).
//!
//! The window's `UserEvent::Built` arm runs on the event-loop thread, and
//! it handed the build's outcome to `Reloader::outcome`, which read the
//! whole library, hashed it a byte at a time and wrote a full copy, all
//! on that thread: a debug cdylib is over 100 MB, and the window stopped
//! responding for about 360 ms per build. Shown as a count, not a time:
//! the bytes the calling thread reads and writes across the call the
//! loop makes, from `/proc/thread-self/io`. The builder's half,
//! `hot::stage`, runs on a thread of its own here, as it does in the
//! window (`UserEvent::Built` carries a `Staged`).

#![cfg(all(feature = "window", target_os = "linux"))]

use fulgurite_reload::hot::{stage, Outcome, Reloader};
use std::path::PathBuf;

/// `(rchar, wchar)`: bytes this thread has read and written through
/// syscalls. Reading the file itself counts a few hundred bytes.
fn io() -> (u64, u64) {
    let s = std::fs::read_to_string("/proc/thread-self/io").unwrap();
    let field = |k: &str| s.lines().find_map(|l| l.strip_prefix(k)).unwrap().trim().parse::<u64>().unwrap();
    (field("rchar:"), field("wchar:"))
}

/// A library's size: 4 MiB, against which a few hundred bytes of
/// `/proc` reading is noise.
const SIZE: usize = 4 << 20;
/// What the loop's call may read or write: the `/proc` reads around it.
const BOUND: u64 = 64 << 10;

#[test]
fn the_event_loops_call_reads_and_writes_no_library() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("loop-thread-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let lib = dir.join("libapp.so");
    std::fs::write(&lib, vec![7u8; SIZE]).unwrap();

    // The builder thread's half, as the window's `hot::builder` runs it.
    let built = lib.clone();
    let staged = std::thread::spawn(move || stage(Outcome::Built(built))).join().unwrap();

    // The loop's half, as the window's `UserEvent::Built` arm runs it.
    let mut r = Reloader::new();
    let (r0, w0) = io();
    r.outcome(staged);
    let (r1, w1) = io();
    let (read, wrote) = (r1 - r0, w1 - w0);
    println!("the loop's call on a {SIZE} B library: read {read} B, wrote {wrote} B on the loop thread (bound {BOUND} each)");
    assert!(r.pending().is_some(), "setup: the build was not queued: {:?}", r.error);
    assert!(read <= BOUND, "the event loop read {read} B of the library");
    assert!(wrote <= BOUND, "the event loop wrote {wrote} B of the library's copy");
    let _ = std::fs::remove_dir_all(&dir);
}
