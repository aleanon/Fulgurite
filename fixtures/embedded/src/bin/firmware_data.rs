//! **The data widgets, linked for the target** — M92/T92.44
//! (R-g-widgets-5; `docs/results-embedded.md`, "What a small tree pays
//! for").
//!
//! One frame of `embedded::DataUi` (a `Tree`, a `Pagination` and a
//! `RangeSlider`) on the leaf tier. Until T92.44 the three were behind the
//! widgets crate's `alloc`, so this did not compile. A record, not a gated
//! binary: `just thumb` builds it, and its `.text` is in the results doc.

#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::sync::atomic::{AtomicU32, Ordering};

use embedded::{data_fill, data_frame, Checksum, DataUi, DATA_NODES};
use fulgurite::{NodeState, Style};

#[panic_handler]
fn panicked(_: &PanicInfo) -> ! {
    loop {}
}

/// The frame's checksum, so it is not dead code; `firmware.rs` says why
/// it is `#[no_mangle] pub`.
#[no_mangle]
pub static SINK: AtomicU32 = AtomicU32::new(0);

#[no_mangle]
pub extern "C" fn _start() -> ! {
    let mut ui = DataUi::default();
    data_fill(&mut ui);
    let mut st = [NodeState::default(); DATA_NODES];
    let mut sty = [Style::default(); DATA_NODES];
    let mut out = Checksum::default();
    data_frame(&mut ui, &mut st, &mut sty, &mut out);
    SINK.store((out.hash ^ (out.hash >> 32)) as u32 ^ out.cmds, Ordering::Relaxed);
    loop {}
}
