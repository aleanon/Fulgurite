//! **The paint-only firmware as a generic derived struct** — M92/T92.98 (R-g-api-2). One of
//! five binaries `scripts/wrapper_tables.sh` links to read what a
//! generic derive's tables cost a flash image; `embedded::WrapRootGeneric` says which.
//! See `src/bin/firmware.rs` for why the binary has this shape.

#![no_std]
#![no_main]

use core::panic::PanicInfo;

use embedded::{frame_of, Checksum, Panel, Wrapping, WrapRootGeneric, WRAP_NODES};
use fulgurite::{NodeState, Style};

#[panic_handler]
fn panicked(_: &PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub static SINK: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

#[no_mangle]
pub extern "C" fn _start() -> ! {
    let mut ui = WrapRootGeneric::around(Panel::new().ui);
    let mut st = [NodeState::default(); WRAP_NODES];
    let mut sty = [Style::default(); WRAP_NODES];
    let mut out = Checksum::default();

    frame_of(&mut ui, &mut st, &mut sty, &mut out);
    let folded = (out.hash ^ (out.hash >> 32)) as u32 ^ out.glyphs;
    SINK.store(folded, core::sync::atomic::Ordering::Relaxed);

    loop {}
}
