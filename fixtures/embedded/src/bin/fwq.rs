//! **The stack, measured** — M52/T52.6 (`docs/plan-embedded-footprint.md`
//! §2.6, R11-F3).
//!
//! `docs/results-embedded.md` reported `stack_bytes(DEPTH)` — depth × a
//! per-level constant — as "Measured", and `fixtures/embedded` asserted
//! that model at compile time. A 4 KB local in a widget's `layout` left the
//! assert green, because `DEPTH` did not change. This runs the fixture
//! under qemu (`-M mps2-an386`, a Cortex-M4F), paints the stack with a
//! pattern before each call, and after it scans for the deepest word the
//! call overwrote. `scripts/check_stack.sh` (`just stack`) reads the lines
//! it prints over semihosting and holds each figure of the gated profile to 4,096 B.
//!
//! **And a timer, since M92/T92.31**: `embedded::clock_session` runs one
//! 120 ms timer over 3,000 simulated milliseconds on the device's
//! arithmetic, and the `timer:` line says how many times its handler
//! ran. `scripts/check_stack.sh` holds it to 25, the count
//! `tests/timer.rs` asserts on the host.
//!
//! **And what a capacity costs, since M92/T92.36**: the same session on
//! `Clock`, whose timer table holds one slot, and on `WideClock`, whose
//! table holds eight and is otherwise the same application. Each
//! `capacity:` line is the stack the whole thing used, application and
//! arrays included, and the script holds the one-slot peak under the
//! eight-slot one by what it prints.
//!
//! **And the frame driver, since M92/T92.30**: the stack one of its
//! frames uses, as a record beside the hand-assembled cold frame, and
//! the gate's session (`embedded::deck_run`) on the device's arithmetic,
//! whose `driver: session` line the script holds equal to the one the
//! fixture's host build prints.
//!
//! **And a partial update, since M92/T92.43**: `embedded::partial_run`,
//! the device tree updated in part through `Recording` over
//! `Streaming` and the device canvas, step by step, with what each step
//! sent beside a full repaint, and the stack one update uses. The script
//! holds its lines equal to the host build's and the label change to
//! 10% of the panel.
//!
//! **And a cascade over a chain, since M62/T62.6**: the device tree styled
//! by a sheet whose rule is a selector with two descendant steps, so the
//! chain matcher's recursion is on the measured stack — before it, no
//! measured call cascaded a sheet at all, and the stack could not see the
//! cascade (`docs/lss-selectors-decision.md` §5 item 1). The `stack:
//! cascade` line is held to the budget like the others, and `landed:`
//! says whether the rule reached the buttons.
//!
//! **Calibrated first**: a function with a known 2,000 B local must
//! measure 2,000–2,100 B, so a broken painting method fails loudly
//! instead of reading 0 (or 64 KB).
//!
//! The only firmware that runs, and so the only one with a vector table,
//! a reset handler and its own memory map (`fwq.ld`, linked by
//! `build.rs`). `unsafe` is confined here: reading `sp`, the semihosting
//! trap, the FPU enable, and painting memory below the live stack, none
//! of which safe Rust can express. `scripts/check_no_unsafe.sh` covers
//! `crates/*/src`, and this is a fixture's harness.

#![no_std]
#![no_main]

use core::arch::asm;
use core::fmt::Write;
use core::hint::black_box;
use core::panic::PanicInfo;
use core::ptr::{read_volatile, write_volatile};

use embedded::{
    clock_session, frame_changed, Checksum, Clock, Device, DeviceUi, Ui, WideClock, CLOCK_NODES, DEVICE_NODES,
    TICK_MS,
};
use fulgurite::event::InputState;
use fulgurite::invalidate::{Boundaries, Changed, Invalidation};
use fulgurite::prelude::*;
use fulgurite::{partial_stack_bytes, pass, stack_bytes, wid_index, NodeState, Style};

/// The chain [`run`] cascades (M62/T62.6): `DeviceUi * button`, a kind
/// two descendant steps below the root.
const CHAIN_RADIUS: f32 = 7.25;
const CHAIN_SHEET: fulgurite::Stylesheet<'static> = fulgurite::Stylesheet::new(&[fulgurite::Rule::new(
    fulgurite::Selector::Complex(&fulgurite::Complex::new(
        &[fulgurite::Simple::Kind("button")],
        &[
            fulgurite::Step::descendant(&[fulgurite::Simple::Any]),
            fulgurite::Step::descendant(&[fulgurite::Simple::Kind("DeviceUi")]),
        ],
    )),
    fulgurite::Patch::new().radius(CHAIN_RADIUS),
)]);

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
    run()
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
fn exit(ok: bool) -> ! {
    semihost(0x18, if ok { 0x2_0026 } else { 0x2_0023 });
    loop {}
}

/// One line over semihosting's write-a-string call, formatted into a
/// fixed buffer.
fn say(args: core::fmt::Arguments<'_>) {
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
fn sp() -> usize {
    let sp: usize;
    unsafe { asm!("mov {}, sp", out(reg) sp, options(nomem, nostack)) };
    sp
}

fn bottom() -> usize {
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
fn measure(f: &mut dyn FnMut()) -> usize {
    let top = paint();
    let at = sp();
    f();
    at - low_water(top)
}

/// The calibration: a 2,000 B local, every byte written, kept alive.
#[inline(never)]
fn calibrate() {
    let mut buf = [0u8; 2000];
    for (i, b) in buf.iter_mut().enumerate() {
        *b = i as u8;
    }
    black_box(&mut buf);
}

// ---- the depth sweep: the same tree, nested deeper ----------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct D4 {
    inner: Ui,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct D5 {
    inner: D4,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct D6 {
    inner: D5,
}

/// A cold frame of `W`, measured. Arrays are sized for the deepest.
#[inline(never)]
fn sweep<W: fulgurite::Widget + Default>() -> (usize, usize) {
    let mut w = W::default();
    let mut st = [NodeState::default(); 32];
    let mut sty = [Style::default(); 32];
    let n = W::NODE_COUNT;
    pass::default_styles_into(&w, &mut sty[..n]);
    let mut out = Checksum::default();
    let used = measure(&mut || frame_changed(&mut w, &mut st[..n], &sty[..n], Changed::ALL, &mut out));
    black_box(out.hash);
    (W::DEPTH, used)
}

// ---- a timer, below std -------------------------------------------------

/// One 120 ms timer over 3,000 simulated ms: how many times the
/// application's handler ran, and the stack the session's calls used
/// below this frame. The application and its arrays are this frame's,
/// as the device's are `run`'s for the lines above.
#[inline(never)]
fn timer_session() -> (u32, usize) {
    let mut clock = Clock::new();
    let mut st = [NodeState::default(); CLOCK_NODES];
    let mut sty = [Style::default(); CLOCK_NODES];
    let mut out = Checksum::default();
    pass::default_styles_into(&clock.ui, &mut sty);
    let mut ticks = 0;
    let used = measure(&mut || {
        let run = clock_session(&mut clock, &mut st, &sty, &mut out, black_box(TICK_MS), black_box(3000.0));
        ticks = run.ticks;
    });
    black_box(out.hash);
    (ticks, used)
}

/// The whole of a clock application on the stack: the application, its
/// state and style arrays, and the session. `C` is the only thing that
/// differs between the two calls, and the timer table is the only thing
/// that differs between the two `C`s (M92/T92.36).
#[inline(never)]
fn whole<C: fulgurite::App + Default>() -> u32 {
    // `Default`, not the template's `new`: that returns the application
    // by value through a temporary, and a second copy of it on the stack
    // is larger than the tables being compared.
    let mut clock = C::default();
    let mut st = [NodeState::default(); CLOCK_NODES];
    let mut sty = [Style::default(); CLOCK_NODES];
    let mut out = Checksum::default();
    pass::default_styles_into(clock.tree(), &mut sty);
    let run = clock_session(&mut clock, &mut st, &sty, &mut out, black_box(TICK_MS), black_box(3000.0));
    black_box(&mut clock);
    black_box(run.hash);
    run.ticks
}

/// The peak of [`whole`] for `C`, with its handler's count.
#[inline(never)]
fn capacity_peak<C: fulgurite::App + Default>() -> (u32, usize) {
    let mut ticks = 0;
    let used = measure(&mut || ticks = whole::<C>());
    (ticks, used)
}

// ---- the frame driver ---------------------------------------------------

/// A cold frame of [`Device`] through `fulgurite::driver::Driver`,
/// measured as the hand-assembled cold frame is: the application, its
/// arrays and the driver are this frame's, and what is measured is the
/// one `frame` call. Built in place (`Default`), for the reason
/// [`whole`] gives.
#[inline(never)]
fn driver_frame() -> usize {
    use fulgurite::driver::Parts;
    let mut dev = Device::default();
    let mut st = [NodeState::default(); DEVICE_NODES];
    let mut sty = [Style::default(); DEVICE_NODES];
    let mut out = Checksum::default();
    let mut input = InputState::default();
    let mut drv = embedded::DeviceDriver::default();
    let mut hooks: embedded::Quiet<Checksum> = Default::default();
    let mut face = embedded::face::FACE;
    let mut palette = fulgurite::style::Palette::LIGHT;
    pass::default_styles_into(&dev.ui, &mut sty);
    let used = measure(&mut || {
        drv.frame(
            Parts {
                app: &mut dev,
                styles: &mut sty,
                states: &mut st,
                input: &mut input,
                palette: &mut palette,
                size: embedded::SURFACE,
                scale: 1.0,
                insets: [0; 4],
            },
            &mut hooks,
            0.0,
            &mut face,
            &mut out,
        );
    });
    black_box(out.hash);
    used
}

// ---- the run ------------------------------------------------------------

/// The stack one band's paint walk uses through the device canvas
/// (M92/T92.41): `pass::paint` into a `Band` over a line buffer that is
/// this function's, outside the measured call.
#[inline(never)]
fn band_walk_stack(dev: &Device, st: &[NodeState]) -> usize {
    let mut line = [fulgurite_device::Rgb565(0); (embedded::SURFACE.0 * embedded::BAND_ROWS) as usize];
    let mut run = embedded::BandRun::default();
    let used = measure(&mut || embedded::band_walk(&dev.ui, st, &mut line, 16, true, &mut run));
    black_box(run.fold);
    used
}

const FIELD: usize = wid_index!(DeviceUi, "field");

/// The stack one partial update uses (M92/T92.43): the label change, a
/// set of regions, and the caret shown, which `Streaming` answers with
/// the whole panel. The application, its retention and the line buffer
/// are this function's, outside the measured calls, and filled in place.
#[inline(never)]
fn partial_stack() -> (usize, usize) {
    let mut p = embedded::Partial::default();
    let mut line = [fulgurite_device::Rgb565(0); (embedded::SURFACE.0 * embedded::BAND_ROWS) as usize];
    let mut fold = 0u64;
    p.start();
    p.update(&mut line, &mut |x, y, px| embedded::fold_row(&mut fold, x, y, px));
    p.count(1);
    let label = measure(&mut || {
        p.update(&mut line, &mut |x, y, px| embedded::fold_row(&mut fold, x, y, px));
    });
    p.caret(true);
    let caret = measure(&mut || {
        p.update(&mut line, &mut |x, y, px| embedded::fold_row(&mut fold, x, y, px));
    });
    black_box(fold);
    (label, caret)
}

#[inline(never)]
fn run() -> ! {
    // Which Cargo profile built this is the script's to say (it chose);
    // all the binary knows is whether its debug assertions are on.
    let profile = if cfg!(debug_assertions) { "dev" } else { "optimised" };
    let model = stack_bytes(<DeviceUi as fulgurite::Widget>::DEPTH);
    say(format_args!("fwq: profile {profile}, depth {}, stack region {} B", <DeviceUi as fulgurite::Widget>::DEPTH, sp() - bottom()));

    let cal = measure(&mut || calibrate());
    say(format_args!("calibrate: {cal} B (known local 2000 B)"));

    let mut dev = Device::new();
    let mut st = [NodeState::default(); DEVICE_NODES];
    let mut sty = [Style::default(); DEVICE_NODES];
    let mut out = Checksum::default();
    let mut input = InputState::default();
    let mut inv: Boundaries<16> = Boundaries::default();
    pass::default_styles_into(&dev.ui, &mut sty);

    let cold = measure(&mut || frame_changed(&mut dev.ui, &mut st, &sty, Changed::ALL, &mut out));
    say(format_args!("stack: cold frame {cold} B / 4096 (model {model})"));
    let warm = measure(&mut || frame_changed(&mut dev.ui, &mut st, &sty, Changed::ALL, &mut out));
    say(format_args!("stack: warm frame {warm} B / 4096 (model {model})"));

    input.focus = Some(FIELD as u32);
    let mut typed = false;
    let key = measure(&mut || typed = pass::dispatch(&mut dev, &sty, &mut st, &mut input, &Event::Text { ch: 'q' }));
    say(format_args!("stack: typed char {key} B / 4096 (model {model})"));

    dev.clicks = 7;
    inv.clear();
    let mut wrote = fulgurite::event::Wrote::Nothing;
    let bind = measure(&mut || wrote = dev.update_marked(&mut |r| inv.mark(r)));
    say(format_args!("stack: bound update {bind} B / 4096 (model {model})"));

    // The cascade over a chain (M62/T62.6): `DeviceUi * button`, two
    // descendant steps, which the matcher places by recursion.
    let mut csty = [Style::default(); DEVICE_NODES];
    let chained = measure(&mut || {
        fulgurite::style::cascade_deep_with(&mut dev.ui, black_box(CHAIN_SHEET), &fulgurite::style::Palette::LIGHT, &fulgurite::style::Interaction::NONE, &mut csty)
    });
    say(format_args!("stack: cascade, a chain sheet {chained} B / 4096 (model {model})"));
    let chain_hit = csty.iter().filter(|s| s.radius == CHAIN_RADIUS).count();
    // What it should reach: every `button` with a grandparent.
    let table = <DeviceUi as fulgurite::Widget>::SUB_TABLE;
    let seeds = <DeviceUi as fulgurite::Widget>::SEEDS;
    let chain_want = (0..DEVICE_NODES)
        .filter(|&i| {
            let p = table[i].parent;
            seeds[i].kind == "button" && p != fulgurite::desc::NO_PARENT && table[p as usize].parent != fulgurite::desc::NO_PARENT
        })
        .count();

    // The setup must have happened, or the figures above priced no-ops.
    let landed =
        typed && dev.ui.field.as_str() == "q" && matches!(wrote, fulgurite::event::Wrote::Marked) && chain_want > 0 && chain_hit == chain_want;
    say(format_args!(
        "landed: typed {typed} (field {:?}), bind wrote {wrote:?} ({} ranges marked), {} cmds painted, the chain \
         rule styled {chain_hit} nodes (want the {chain_want} buttons below the root's children)",
        dev.ui.field.as_str(),
        inv.marks().ranges,
        out.cmds
    ));

    for (depth, used) in [sweep::<Ui>(), sweep::<D4>(), sweep::<D5>(), sweep::<D6>()] {
        say(format_args!("sweep: depth {depth} cold frame {used} B (model {})", stack_bytes(depth)));
    }

    // A timer below std (M92/T92.31): the fixture's own session, on a
    // fake clock, with the period and the span opaque to the optimiser.
    let (ticks, timer_stack) = timer_session();
    say(format_args!("stack: timer session {timer_stack} B / 4096 (model {model})"));
    say(format_args!("timer: handler ran {ticks} times over 3000 ms (bound 25)"));

    // What a capacity costs (M92/T92.36): the same application with one
    // timer slot and with eight, each whole on the stack.
    let (one_ticks, one) = capacity_peak::<Clock>();
    let (eight_ticks, eight) = capacity_peak::<WideClock>();
    let (app_one, app_eight) = (core::mem::size_of::<Clock>(), core::mem::size_of::<WideClock>());
    say(format_args!("capacity: Timers<1> application {app_one} B, whole session peak {one} B, handler ran {one_ticks}"));
    say(format_args!("capacity: Timers<8> application {app_eight} B, whole session peak {eight} B, handler ran {eight_ticks}"));
    // The tables themselves, on the target: the sizes an application
    // chooses between, and the two every application held until T92.36.
    {
        use core::mem::size_of;
        use fulgurite::deferred::{Outbox, Timers};
        say(format_args!(
            "capacity: tables Timers<1> {} B, Timers<8> {} B, Outbox<4> {} B, Outbox<32> {} B",
            size_of::<Timers<1>>(),
            size_of::<Timers<8>>(),
            size_of::<Outbox<4>>(),
            size_of::<Outbox<32>>()
        ));
    }

    // The frame driver (M92/T92.30). What one of its frames costs in
    // stack, beside the hand-assembled cold frame above: a record, since
    // no gated firmware runs on the driver.
    let driven = driver_frame();
    say(format_args!("driver: cold frame {driven} B on the driver, {cold} B by hand (model {model}; a record)"));
    // And the gate's session, on the device's arithmetic: the same line
    // the fixture's host build prints, which the script compares.
    let (deck, deck_fault) = embedded::deck_run();
    say(format_args!("{deck}"));
    if let Some(why) = deck_fault {
        say(format_args!("driver: FAULT -- {why}"));
    }

    // The device canvas (M92/T92.41): the interactive tree as pixels, an
    // 8-row band of RGB565 at a time. The same line the host build
    // prints, which the script compares; and the stack one band's walk
    // uses, with the line buffer the caller's and outside the measure.
    let bands = embedded::band_run();
    say(format_args!("{bands}"));
    let band_stack = band_walk_stack(&dev, &st);
    say(format_args!("stack: band walk {band_stack} B / 4096 (model {model})"));

    // A partial update (M92/T92.43): the device tree's session, step by
    // step, with what each step sent and a full repaint beside it. The
    // first five lines are the host build's too, which the script
    // compares; the sixth is the RAM on this target.
    let partial = embedded::partial_run();
    for k in 0..6 {
        say(format_args!("{}", partial.line(k)));
    }
    // Judged against the partial path's own model (M95/T95.16), which
    // `just stack` reads from the `partial model` these lines name.
    let (label_stack, caret_stack) = partial_stack();
    let pmodel = partial_stack_bytes(<DeviceUi as fulgurite::Widget>::DEPTH);
    say(format_args!("stack: partial update, label change {label_stack} B / 4096 (partial model {pmodel})"));
    say(format_args!("stack: partial update, caret toggle {caret_stack} B / 4096 (partial model {pmodel})"));

    // The RAM row on a 100-node tree, structs included (M95/T95.29,
    // R-h-embedded-1): `embedded::sizes` asserts it on this target at
    // compile time, and a `const` cannot print, so the figure is said
    // here beside its bound, for `just stack` to read and judge.
    {
        use embedded::sizes::{FORM_NODES, FORM_UI, PER_NODE_RAM, RAM_100, RAM_BUDGET};
        say(format_args!(
            "ram: a {FORM_NODES}-node tree, structs {FORM_UI} B + {FORM_NODES} x {PER_NODE_RAM} B = {RAM_100} B (bound {RAM_BUDGET})"
        ));
    }

    say(format_args!("fwq: done"));
    exit(landed && deck_fault.is_none() && ticks == 25 && one_ticks == 25 && eight_ticks == 25 && bands.inked > 0 && bands.text > 0 && partial.steps[1].px > 0)
}
