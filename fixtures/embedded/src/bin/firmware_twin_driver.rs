//! **The interactive session on the frame driver** — M92/T92.30
//! (`docs/seams-decision.md` §1, R-g-emb-5). **A record, not a firmware
//! the gates judge.**
//!
//! One of two twins. Both run `Device`'s session: a first frame, then a
//! press on `inc`, a press that focuses `field`, a typed character and
//! the bound update. This one calls every pass through
//! `fulgurite::driver::Driver`, in the order it fixes
//! (`embedded::device_session_on_driver`); `firmware_twin_hand.rs` writes
//! that order out (`embedded::device_session_by_hand`). `tests/driver.rs`
//! holds their folds equal, so the difference between the two binaries'
//! `.text` is what a firmware pays for not assembling its own loop.
//!
//! **That difference is why no gated firmware runs on the driver**:
//! T92.30's kill rule bounded it at K4 and it measured several times
//! that (`docs/results-embedded.md`, "The frame driver, on a firmware").
//! `just driver-twins` re-measures it.

#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::sync::atomic::{AtomicU32, Ordering};

use embedded::{device_session_on_driver, Checksum, Device, DeviceUi, DEVICE_NODES};
use fulgurite::{wid_index, NodeState, Style};

#[panic_handler]
fn panicked(_: &PanicInfo) -> ! {
    loop {}
}

/// The fold of everything the run produced, so none of it is dead code.
#[no_mangle]
pub static SINK: AtomicU32 = AtomicU32::new(0);

const INC: usize = wid_index!(DeviceUi, "inc");
const FIELD: usize = wid_index!(DeviceUi, "field");

#[no_mangle]
pub extern "C" fn _start() -> ! {
    let mut dev = Device::new();
    let mut st = [NodeState::default(); DEVICE_NODES];
    let mut sty = [Style::default(); DEVICE_NODES];
    let mut out = Checksum::default();
    let folded = device_session_on_driver(&mut dev, &mut st, &mut sty, &mut out, INC, FIELD);
    SINK.store(folded, Ordering::Relaxed);
    loop {}
}
