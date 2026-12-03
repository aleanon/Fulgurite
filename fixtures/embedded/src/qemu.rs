//! **The qemu harness both stack binaries share** — M52/T52.6's machine
//! and method, moved out of `fwq.rs` by M95/T95.19 so `fwq_deep` runs
//! the same paint, call and scan without being linked into `fwq`: under
//! the `size` profile (fat LTO, one codegen unit) any code added to a
//! binary moves the inlining of what it already held, and adding the
//! partial path's depth sweep to `fwq` moved its cold frame from 1,328 B
//! to 1,336 B and its partial updates by 264 B
//! (`docs/results-embedded.md`, "The partial path's model").
//!
//! Each binary includes it with `#[path]` and supplies `run`.

use core::arch::asm;
use core::fmt::Write;
use core::hint::black_box;
use core::panic::PanicInfo;
use core::ptr::{read_volatile, write_volatile};

// ---- the machine: vector table, reset, semihosting ----------------------

extern "C" {
    /// Bottom of the painted region (`fwq.ld`): the stack grows down to it.
    static _stack_bottom: u32;
}

/// The reset vector. The initial SP is the table's first word, which
/// `fwq.ld` writes from the top of RAM.
#[link_section = ".vector_table.reset"]
#[no_mangle]
pub static RESET: unsafe extern "C" fn() -> ! = reset;

/// NMI through SysTick, every one a fault: nothing here enables an
/// interrupt, so any exception is a harness failure and must end the run
/// rather than hang qemu.
#[link_section = ".vector_table.exceptions"]
#[no_mangle]
pub static EXCEPTIONS: [unsafe extern "C" fn() -> !; 14] = [fault; 14];

#[no_mangle]
pub unsafe extern "C" fn reset() -> ! {
    // The FPU is off at reset, and this is a hard-float target: CP10 and
    // CP11 get full access before any code that may use an FP register.
    unsafe {
        let cpacr = 0xE000_ED88 as *mut u32;
        write_volatile(cpacr, read_volatile(cpacr) | (0xF << 20));
        asm!("dsb", "isb");
    }
    crate::run()
}

unsafe extern "C" fn fault() -> ! {
    say(format_args!("fwq: fault -- an exception was taken"));
    exit(false)
}

#[panic_handler]
fn panicked(_: &PanicInfo) -> ! {
    say(format_args!("fwq: panic"));
    exit(false)
}

/// Semihosting: `op` in r0, its argument in r1, `bkpt 0xab`.
fn semihost(op: u32, arg: usize) -> u32 {
    let r: u32;
    unsafe { asm!("bkpt #0xab", inout("r0") op => r, in("r1") arg, options(nostack)) };
    r
}

/// Semihosting's exit call, with the application-exit reason (qemu exits
/// 0) or a run-time error (qemu exits 1).
pub(crate) fn exit(ok: bool) -> ! {
    semihost(0x18, if ok { 0x2_0026 } else { 0x2_0023 });
    loop {}
}

/// One line over semihosting's write-a-string call, formatted into a
/// fixed buffer.
pub(crate) fn say(args: core::fmt::Arguments<'_>) {
    struct Line {
        buf: [u8; 160],
        len: usize,
    }
    impl Write for Line {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            for &b in s.as_bytes() {
                if self.len < self.buf.len() - 2 {
                    self.buf[self.len] = b;
                    self.len += 1;
                }
            }
            Ok(())
        }
    }
    let mut l = Line { buf: [0; 160], len: 0 };
    let _ = l.write_fmt(args);
    l.buf[l.len] = b'\n';
    l.buf[l.len + 1] = 0;
    semihost(0x04, l.buf.as_ptr() as usize);
}

// ---- the method: paint, call, scan --------------------------------------

const PAINT: u32 = 0xC5C5_C5C5;

#[inline(always)]
pub(crate) fn sp() -> usize {
    let sp: usize;
    unsafe { asm!("mov {}, sp", out(reg) sp, options(nomem, nostack)) };
    sp
}

pub(crate) fn bottom() -> usize {
    &raw const _stack_bottom as usize
}

/// Paint every word from the stack's bottom to a margin below this
/// function's own frame. Returns the top of what was painted.
#[inline(never)]
fn paint() -> usize {
    let top = sp() - 64;
    let mut p = bottom();
    while p < top {
        unsafe { write_volatile(p as *mut u32, PAINT) };
        p += 4;
    }
    top
}

/// The lowest address a call overwrote: the first word, scanning up from
/// the bottom, that no longer holds the paint.
#[inline(never)]
fn low_water(top: usize) -> usize {
    let mut p = bottom();
    while p < top && unsafe { read_volatile(p as *const u32) } == PAINT {
        p += 4;
    }
    p
}

/// Bytes of stack `f` used below the caller's `sp`, the call included.
#[inline(never)]
pub(crate) fn measure(f: &mut dyn FnMut()) -> usize {
    let top = paint();
    let at = sp();
    f();
    at - low_water(top)
}

/// The calibration: a 2,000 B local, every byte written, kept alive.
#[inline(never)]
pub(crate) fn calibrate() {
    let mut buf = [0u8; 2000];
    for (i, b) in buf.iter_mut().enumerate() {
        *b = i as u8;
    }
    black_box(&mut buf);
}

