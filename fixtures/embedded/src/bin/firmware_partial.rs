//! **The partial-update firmware** — M92/T92.43 (R-g-emb-4,
//! R-g-close-16; `docs/results-embedded.md`, "Partial update,
//! assembled").
//!
//! The paint-only firmware's tree plus one bound label, whose field is
//! the caret, sent to a panel with no framebuffer only where it changed:
//! laid out by the baked face, walked once into nothing under
//! `Scaled(Recording(_, Streaming))` to learn the damage, and once per
//! band of it into an 8-row line buffer of RGB565 through
//! `fulgurite-device`. It runs `embedded::partial_session`: the first
//! frame, the label changed, the caret shown, a frame in which nothing
//! changed.
//!
//! No other gated firmware links `Recording`, `Streaming` or the device
//! canvas, which is what R-g-emb-4 found: the mechanism a bus-limited
//! panel needs was in no gate. `scripts/check_text.sh` refuses to read
//! this one's `.text` unless all three are linked, and prints the
//! canvas's share. Like `firmware.rs`, not a board bring-up: `fwq.rs`
//! runs the same session under qemu.

#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::sync::atomic::{AtomicU32, Ordering};

use embedded::{fold_row, partial_session, Partial, BAND_ROWS, SURFACE};
use fulgurite_device::Rgb565;

#[panic_handler]
fn panicked(_: &PanicInfo) -> ! {
    loop {}
}

/// The fold of every pixel the session sent, so none of it is dead
/// code. `#[no_mangle] pub` for the reason `firmware.rs`'s is; the one
/// exempted symbol in `scripts/bss.allow`.
#[no_mangle]
pub static SINK: AtomicU32 = AtomicU32::new(0);

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Filled in place: a by-value constructor leaves a second copy of the
    // application on the stack.
    let mut p = Partial::default();
    let mut line = [Rgb565(0); (SURFACE.0 * BAND_ROWS) as usize];
    let mut sent = 0u64;
    let run = partial_session(&mut p, &mut line, &mut |x, y, px| fold_row(&mut sent, x, y, px));
    let folded = (sent ^ (sent >> 32)) as u32 ^ run.steps[1].px ^ (run.steps[2].px << 8);
    SINK.store(folded, Ordering::Relaxed);
    loop {}
}
