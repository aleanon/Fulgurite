//! The generated shims, exported and called **in-process** — M49/T49.0
//! (`docs/plan-reload-hardening.md`, R4-F6 and R4-F8).
//!
//! Every other exercise of `export_reloadable_app!` goes through
//! dlopen, which miri cannot run, so the crate's `unsafe` was reached
//! by nothing that checks for undefined behaviour. Exporting the shims
//! into this test binary and calling them as ordinary `extern "C"`
//! functions reaches the same code with no dynamic loader. `cargo test
//! -p fulgurite-reload` runs it in a debug build, whose standard library
//! checks `slice::from_raw_parts`'s preconditions.
//!
//! **Nothing runs this module under miri.** `just miri-reload` runs
//! `fixtures/miri-reload`, which includes `raw.rs` and `panic.rs` by path
//! and exercises each pointer call shape a shim makes (M49/T49.3); the
//! macro-generated shims themselves, which only this module calls, are
//! not reached by it. `cargo +nightly miri test -p fulgurite-reload
//! --lib` would reach them, and no recipe or CI step runs it
//! (`docs/plan-reload-hardening.md` T49.3).
//!
//! **What is counted.** Each call goes through [`call`], which records
//! the shim's name; the round trip asserts the set it reached against
//! [`EXPECTED`] and prints both, so a shim dropped from the exercise is
//! visible in the output rather than silently unexercised.

use std::sync::Mutex;

use fulgurite::reload::{json, log_fallback, Reloadable, Value};

/// A tiny application: one kept number.
struct Probe {
    n: u32,
}

impl Reloadable for Probe {
    fn save(&self) -> Value {
        json!({ "n": self.n })
    }
    fn restore(&mut self, saved: &Value) {
        match saved.get("n").and_then(Value::as_u64) {
            Some(n) => self.n = n as u32,
            None => log_fallback("Probe", "n", "missing"),
        }
    }
}

fn boot() -> Probe {
    Probe { n: 7 }
}

crate::export_reloadable_app!(Probe, boot);
crate::export_abi_stamp!();

/// The shims this module must reach, by name.
const EXPECTED: &[&str] = &[
    "hot_new",
    "hot_save(null, 0)",
    "hot_save",
    "hot_restore",
    "hot_drop",
    "hot_take_panic(null, 0)",
    "hot_take_panic",
    "fulgurite_abi_stamp(null, 0)",
    "fulgurite_abi_stamp",
];

static REACHED: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

fn call<R>(name: &'static str, f: impl FnOnce() -> R) -> R {
    REACHED.lock().unwrap().push(name);
    f()
}

#[test]
fn a_real_round_trip_reaches_every_shim() {
    let p = call("hot_new", || unsafe { hot_new() });
    assert!(!p.is_null(), "hot_new returned null");
    let need = call("hot_save(null, 0)", || unsafe { hot_save(p, core::ptr::null_mut(), 0) });
    let mut buf = vec![0u8; need];
    let wrote = call("hot_save", || unsafe { hot_save(p, buf.as_mut_ptr(), buf.len()) });
    assert_eq!(wrote, need, "the sizing call and the writing call disagree");
    assert_eq!(&buf, br#"{"n":7}"#);

    let saved = br#"{"n":42}"#;
    let rc = call("hot_restore", || unsafe { hot_restore(p, saved.as_ptr(), saved.len()) });
    assert_eq!(rc, 0, "a real (ptr, len) restore must return 0");
    assert_eq!(unsafe { &*(p as *const Probe) }.n, 42, "the restore did not land");

    // Nothing panicked, so there is no report: both calls answer zero.
    let size = call("hot_take_panic(null, 0)", || unsafe { hot_take_panic(core::ptr::null_mut(), 0) });
    let mut small = [0u8; 4];
    let drained = call("hot_take_panic", || unsafe { hot_take_panic(small.as_mut_ptr(), small.len()) });
    assert_eq!((size, drained), (0, 0), "a report exists though nothing panicked");

    let stamp = crate::abi::stamp(&[]);
    let len = call("fulgurite_abi_stamp(null, 0)", || unsafe { fulgurite_abi_stamp(core::ptr::null_mut(), 0) });
    assert_eq!(len, stamp.len(), "the sizing call does not give the stamp's length");
    let read = call("fulgurite_abi_stamp", || unsafe { crate::abi::read(fulgurite_abi_stamp) }).expect("a stamp under the cap");
    assert_eq!(read, stamp, "the exported stamp is not this image's");

    call("hot_drop", || unsafe { hot_drop(p) });

    let mut reached = REACHED.lock().unwrap().clone();
    reached.sort_unstable();
    reached.dedup();
    let mut want = EXPECTED.to_vec();
    want.sort_unstable();
    println!("shims exercised: {} / expected {}", reached.len(), want.len());
    assert_eq!(reached, want, "the exercise did not reach every shim it names");
}

/// R4-F6: `(null, 0)` is how the two-call protocol spells "nothing", and
/// `SAVE` and the stamp accept it. `hot_restore` handed it straight to
/// `slice::from_raw_parts`, which requires a non-null pointer even for an
/// empty slice.
#[test]
fn restore_accepts_null_and_zero() {
    let p = unsafe { hot_new() };
    let rc = unsafe { hot_restore(p, core::ptr::null(), 0) };
    println!("hot_restore(p, null, 0) = {rc} (1: not a saved state)");
    assert_eq!(rc, 1, "an empty state is not a readable one");
    assert_eq!(unsafe { &*(p as *const Probe) }.n, 7, "a refused restore changed the value");
    unsafe { hot_drop(p) };
}

/// R4-F6: a drop of null returns without touching it.
#[test]
fn drop_accepts_null() {
    unsafe { hot_drop(core::ptr::null_mut()) };
}

/// R4-F6: a save through a null application is refused, not read.
#[test]
fn save_refuses_a_null_application() {
    let n = unsafe { hot_save(core::ptr::null_mut(), core::ptr::null_mut(), 0) };
    assert_eq!(n, usize::MAX, "a null application has nothing to save");
}

/// **A library cannot make the loader allocate what it likes** —
/// M92/T92.96, R-g-robust-8. The stamp is read before the stamp is
/// checked, so its sizing answer comes from a library nobody has vetted
/// yet. A sizing call that answers 1 GiB is refused without the writing
/// call, which is the only place a buffer that size could be handed over:
/// the test records the largest buffer the writing call was given.
#[test]
fn an_oversized_report_is_refused_before_anything_is_allocated() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static HANDED: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "C" fn huge(buf: *mut u8, cap: usize) -> usize {
        if !buf.is_null() {
            HANDED.fetch_max(cap, Ordering::SeqCst);
        }
        1 << 30
    }
    let read = unsafe { crate::raw::read(huge) };
    let handed = HANDED.load(Ordering::SeqCst);
    println!("a 1 GiB sizing answer: the writing call was handed {handed} B (cap {} B)", crate::raw::READ_CAP);
    assert_eq!(handed, 0, "the loader allocated what an unchecked library asked for");
    assert_eq!(read, Err(crate::raw::ReadError::Oversized(1 << 30)), "an oversized answer must be refused with its size");
    let under = unsafe { crate::raw::read(fulgurite_abi_stamp) }.expect("a real stamp is under the cap");
    assert_eq!(under, crate::abi::stamp(&[]).into_bytes(), "the cap refused a real stamp");
}

/// R-h-agent-3 (M94/T94.21): an answer that grows between the sizing
/// call and the writing call. `copy_out` writes nothing into a buffer
/// too small, and keeps the answer, so the reading half must size again
/// rather than keep `need` bytes nobody wrote -- a panic report replaced
/// between the two calls (`hot_take_panic` locks once per call) read as
/// NULs. One that never settles is refused.
#[test]
fn an_answer_that_grows_between_the_two_calls_is_read_again() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "C" fn growing(buf: *mut u8, cap: usize) -> usize {
        let s: &[u8] = if CALLS.fetch_add(1, Ordering::SeqCst) == 0 { b"short" } else { b"a longer report" };
        unsafe { crate::raw::copy_out(s, buf, cap) }
    }
    let got = unsafe { crate::raw::read(growing) };
    println!("sized 5 B, answered 15 B: {got:?} after {} calls", CALLS.load(Ordering::SeqCst));
    assert_eq!(got.ok(), Some(b"a longer report".to_vec()), "kept bytes nobody wrote");

    static EVER: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "C" fn never_settles(_buf: *mut u8, _cap: usize) -> usize {
        8 + EVER.fetch_add(1, Ordering::SeqCst)
    }
    let got = unsafe { crate::raw::read(never_settles) };
    println!("an answer that grows on every call: {got:?} after {} calls", EVER.load(Ordering::SeqCst));
    assert!(got.is_err(), "an answer that never settles must be refused: {got:?}");
    // The accepting direction: a stable answer reads whole, in two calls.
    let stamp = unsafe { crate::raw::read(fulgurite_abi_stamp) }.ok();
    assert_eq!(stamp, Some(crate::abi::stamp(&[]).into_bytes()));
}
