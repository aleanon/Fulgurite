//! **The timer firmware** — M92/T92.31 (`docs/seams-decision.md` §3,
//! R-g-critic-2).
//!
//! The four firmwares beside this one link no deferred-work code, and
//! `scripts/check_text.sh` holds them to that. This one exists to link
//! it: an application with one 120 ms timer, an outbox, and the
//! `App::now` hook that turns a firing into a message with no thread and
//! no channel. It runs `embedded::clock_session` over 3,000 simulated
//! milliseconds — sleep to the timers' deadline, fire, drain, bind,
//! paint — which is the loop `fwq` runs under qemu and
//! `tests/timer.rs` runs on the host, where the count is asserted.
//!
//! `scripts/check_text.sh` reads it two ways: its `.text` under the
//! shared ceiling, and **at least one** timer symbol in its names build,
//! where the other four must have none. Until T92.31 this file could not
//! be written: `Timers` was in a module gated on `std`.
//!
//! Like `firmware.rs`, not a board bring-up: nothing here reads a
//! hardware clock, and `fwq.rs` is the one that runs.

#![no_std]
#![no_main]

use core::hint::black_box;
use core::panic::PanicInfo;
use core::sync::atomic::{AtomicU32, Ordering};

use embedded::{clock_session, Checksum, Clock, CLOCK_NODES, TICK_MS};
use fulgurite::{pass, NodeState, Style};

#[panic_handler]
fn panicked(_: &PanicInfo) -> ! {
    loop {}
}

/// The fold of everything the run produced, so none of it is dead code.
/// `#[no_mangle] pub` for the reason `firmware.rs`'s is; the one
/// exempted symbol in `scripts/bss.allow`.
#[no_mangle]
pub static SINK: AtomicU32 = AtomicU32::new(0);

#[no_mangle]
pub extern "C" fn _start() -> ! {
    let mut clock = Clock::new();
    let mut st = [NodeState::default(); CLOCK_NODES];
    let mut sty = [Style::default(); CLOCK_NODES];
    let mut out = Checksum::default();
    pass::default_styles_into(&clock.ui, &mut sty);

    // The period and the span are opaque to the optimiser, as a device's
    // are: with both constant the whole schedule could fold away.
    let run = clock_session(&mut clock, &mut st, &sty, &mut out, black_box(TICK_MS), black_box(3000.0));

    let folded = (run.hash ^ (run.hash >> 32)) as u32 ^ run.ticks ^ run.frames << 8 ^ run.wakes << 16 ^ run.unanswered << 24;
    SINK.store(folded, Ordering::Relaxed);
    loop {}
}
