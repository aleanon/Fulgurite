//! M28/T28.1, the deterministic half: **posting asks the loop for a
//! wake.**
//!
//! A windowed host sleeps in `ControlFlow::Wait` until input arrives. A
//! completion posted from a worker at 3 a.m. therefore sits in the queue
//! until the user moves the mouse — and the symptom is not a crash but a
//! frame that arrives minutes late, attributed to anything but this.
//!
//! The live half of the gate needs a window and lives in
//! `scripts/wake_gate.sh`; this half needs none, because the claim
//! "sending asks for a wake" is about the seam and not about winit. That
//! split is the one this repository already uses for the agent's gates,
//! and the reason is that `cargo test` runs on every commit with no
//! display and no per-test timeout.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use fulgurite::inbox::{Inbox, Waker};

/// A proxy that records instead of waking. The whole point of the
/// [`Waker`] trait being a trait.
#[derive(Default)]
struct Counting {
    wakes: AtomicUsize,
}

impl Counting {
    fn count(&self) -> usize {
        self.wakes.load(Ordering::SeqCst)
    }
}

impl Waker for Counting {
    fn wake(&self) {
        self.wakes.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn a_send_from_a_worker_asks_for_a_wake() {
    let mut inbox: Inbox<u32> = Inbox::new();
    let proxy = Arc::new(Counting::default());
    inbox.set_waker(proxy.clone());
    assert!(inbox.has_waker(), "setup: the waker is installed");

    let tx = inbox.sender();
    assert_eq!(proxy.count(), 0, "setup: minting a sender wakes nothing");

    let worker = std::thread::spawn(move || {
        for i in 0..4u32 {
            tx.send(i).expect("the host is alive");
        }
    });
    worker.join().expect("the worker finished");

    assert_eq!(
        proxy.count(),
        4,
        "four sends asked for {} wakes, not 4 — a completion would sit in the queue \
         until unrelated input arrived",
        proxy.count()
    );

    // And the messages are actually there: a wake that arrives with an
    // empty queue is a spurious frame, and a message that arrives with
    // no wake is the bug. Assert both halves of the pair.
    let mut sum = 0u64;
    let n = inbox.drain(&mut sum, |s, m| *s += m as u64);
    assert_eq!((n, sum), (4, 6), "the four messages arrived and applied");
}

#[test]
fn post_wakes_too() {
    let mut inbox: Inbox<u32> = Inbox::new();
    let proxy = Arc::new(Counting::default());
    inbox.set_waker(proxy.clone());

    inbox.post(7);
    assert_eq!(proxy.count(), 1, "a synchronous post must wake as well");
}

/// The accepting direction, and the one that keeps this from becoming a
/// host that wakes on every frame: **a headless host installs no waker
/// and must still work.**
///
/// `Host::new` in a test, a bench, or an embedded target has no event
/// loop. Sending has to stay infallible-shaped there, not panic and not
/// require a stub.
#[test]
fn an_inbox_with_no_waker_still_delivers() {
    let inbox: Inbox<u32> = Inbox::new();
    assert!(!inbox.has_waker(), "setup: no waker, the headless shape");

    let tx = inbox.sender();
    tx.send(11).expect("delivery does not depend on a waker");
    inbox.post(31);

    let mut sum = 0u64;
    let n = inbox.drain(&mut sum, |s, m| *s += m as u64);
    assert_eq!((n, sum), (2, 42), "both messages arrived without a loop to wake");
}

/// A sender minted **before** the waker was installed wakes the loop once
/// the waker exists — R-core-data-1 (`docs/results-review-26ff183.md`).
///
/// This test used to assert the opposite, and its comment named the
/// hazard: "a host that hands out a sender in its constructor and
/// installs the waker afterwards would silently produce exactly the
/// late-frame symptom this task exists to remove". A program's boot jobs
/// are that host. `Local::from_host` installs the spawner, which starts
/// the held boot jobs, before the window calls `set_waker`. So a boot
/// job's result sat in an idle window's queue until the user moved the
/// mouse.
///
/// What still holds: a send before any waker exists wakes nothing, and
/// nothing is lost, because the message is in the queue for the next
/// pump.
#[test]
fn a_sender_minted_before_the_waker_wakes_once_it_is_installed() {
    let mut inbox: Inbox<u32> = Inbox::new();
    let early = inbox.sender();
    let worker = early.clone();

    early.send(0).unwrap();
    let proxy = Arc::new(Counting::default());
    inbox.set_waker(proxy.clone());
    assert_eq!(proxy.count(), 0, "setup: installing the waker woke something");
    let late = inbox.sender();

    early.send(1).unwrap();
    println!("early sender, after set_waker: {} wake(s) (want 1)", proxy.count());
    assert_eq!(proxy.count(), 1, "a sender minted before set_waker did not wake the loop");
    std::thread::spawn(move || worker.send(2).unwrap()).join().unwrap();
    assert_eq!(proxy.count(), 2, "a clone of the early sender, on a worker, did not wake the loop");
    late.send(3).unwrap();
    assert_eq!(proxy.count(), 3, "a sender minted after set_waker did not wake the loop");

    let mut got = Vec::new();
    inbox.drain(&mut got, |g: &mut Vec<u32>, m| g.push(m));
    assert_eq!(got, [0, 1, 2, 3], "the send from before the waker existed was lost");
}
