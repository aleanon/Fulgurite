//! **The interactive session with its order written by hand** —
//! M92/T92.30. **A record, not a firmware the gates judge.**
//!
//! `firmware_twin_driver.rs`'s twin, and its module docs say what the
//! pair is for. This is `firmware_interactive.rs`'s loop completed with
//! the steps a correct frame has and that one omits (a tick, focus moved
//! by a press and published, the overlay settle, the scale wrapper and
//! the focus ring), so that it does the same work as the driver:
//! `embedded::device_session_by_hand`.

#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::sync::atomic::{AtomicU32, Ordering};

use embedded::{device_session_by_hand, Checksum, Device, DeviceUi, DEVICE_NODES};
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
    let folded = device_session_by_hand(&mut dev, &mut st, &mut sty, &mut out, INC, FIELD);
    SINK.store(folded, Ordering::Relaxed);
    loop {}
}
