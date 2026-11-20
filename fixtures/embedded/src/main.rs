//! The host half of the T13.3 gate: run the `#![no_std]` frame under an
//! allocator that aborts, and check it never fires.
//!
//! Two things this deliberately is not:
//!
//! - **Not a flashable artifact.** A real `thumbv7em-none-eabihf` binary needs a
//!   `#[panic_handler]`, an `#[entry]`, `panic = "abort"` and a linker
//!   script with a concrete memory map — a board, which
//!   `docs/plan-embedded.md` "What M13 is not" puts out of scope. The
//!   thumb half of this fixture is the *library* check, `just
//!   thumb`.
//! - **Not the strong half.** A panicking allocator only covers paths
//!   that execute. The static checks — this crate's lib compiling for
//!   thumb, and T13.4's `--no-default-features` build where `Vec` cannot
//!   be *named* — are what actually prove the property.
//!
//! `scripts/check_no_unsafe.sh` scans `crates/*/src`, so the
//! `unsafe impl GlobalAlloc` below is not an M0 violation. Worth saying
//! outright, because a reader will assume it is.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, Ordering};

use embedded::{frame, type_char, Checksum, Panel, NODES};
use fulgurite::{NodeState, Style};

/// The `field`'s index in `Ui`'s node table: title, badge, field. An
/// embedded app has no agent to ask, so it is a constant.
const FIELD: u32 = 3;

static ARMED: AtomicBool = AtomicBool::new(false);

struct Abort;

// Abort, not `panic!`: std's panic machinery boxes its payload, which
// allocates, which re-enters the allocator we are standing in.
// `crates/fulgurite-shell/tests/alloc_gate.rs` counts instead and
// says why; here the frame under test is a single call, so aborting at
// the exact allocation is both simpler and a sharper signal than a count
// read afterwards. `process::abort` allocates nothing.
unsafe impl GlobalAlloc for Abort {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if ARMED.load(Ordering::Relaxed) {
            std::process::abort();
        }
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static A: Abort = Abort;

/// `embedded --panel PATH`: the partial-update session with the panel's
/// memory kept, written as a PPM after its last step, and the face's size
/// printed — what `benches-competitive/lvgl/run.sh` compares the LVGL
/// arm's frame and flash with (M92/T92.49). Each RGB565 channel is
/// widened as `host.c` there widens it, so equal pixels are equal bytes.
fn panel_ppm(path: &str) {
    use embedded::{partial_session, Partial, BAND_ROWS, SURFACE};
    use fulgurite_device::Rgb565;
    let (w, h) = (SURFACE.0 as usize, SURFACE.1 as usize);
    let mut gram = vec![Rgb565(0); w * h];
    let mut p = Partial::default();
    let mut line = vec![Rgb565(0); w * BAND_ROWS as usize];
    partial_session(&mut p, &mut line, &mut |x, y, px| {
        let at = y as usize * w + x as usize;
        gram[at..at + px.len()].copy_from_slice(px);
    });
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    for Rgb565(v) in gram {
        let (r, g, b) = (u32::from(v >> 11) & 31, u32::from(v >> 5) & 63, u32::from(v) & 31);
        out.extend([(r * 255 / 31) as u8, (g * 255 / 63) as u8, (b * 255 / 31) as u8]);
    }
    std::fs::write(path, out).expect("write the panel's PPM");
    let face = embedded::face::FACE;
    println!(
        "face: {} glyphs of {} B, {} B of coverage, {} B in all",
        face.glyphs.len(),
        std::mem::size_of::<fulgurite::font::Glyph>(),
        face.cov.len(),
        std::mem::size_of_val(face.glyphs) + face.cov.len()
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let [_, flag, path] = args.as_slice() {
        if flag == "--panel" {
            return panel_ppm(path);
        }
    }
    let mut panel = Panel::new();
    let mut st = [NodeState::default(); NODES];
    let mut sty = [Style::default(); NODES];
    let mut out = Checksum::default();

    // Warm frame outside the window: `Measured` memos and any one-time
    // setup are steady-state concerns, not first-frame ones, and the
    // property M13 needs is about the steady state (§3, §8).
    frame(&mut panel, &mut st, &mut sty, &mut out);
    let warm = (out.hash, out.cmds);

    println!(
        "embedded: {NODES} nodes, depth {} = {} B of stack by the model (budget 4096; `just stack` measures)",
        <embedded::Ui as fulgurite::Widget>::DEPTH,
        embedded::sizes::STACK
    );
    println!("embedded: arming the allocator for 100 frames");
    ARMED.store(true, Ordering::Relaxed);
    for _ in 0..100 {
        out = Checksum::default();
        frame(&mut panel, &mut st, &mut sty, &mut out);
    }

    assert_eq!(
        (out.hash, out.cmds),
        warm,
        "a still tree painted a different frame the second time"
    );
    assert!(out.cmds > 0, "the frame drew nothing, so it proved nothing");

    // T13.5's gate: type into a TextInput<InlineText<64>> through the
    // real dispatch path, still with the allocator armed. `Label` and
    // `Button` never allocate because they never change; an editable
    // field is the widget that would.
    let mut input = fulgurite::event::InputState { focus: Some(FIELD), ..Default::default() };
    for ch in "hello embedded".chars() {
        assert!(type_char(&mut panel, &mut st, &sty, &mut input, ch), "the field took it");
    }
    frame(&mut panel, &mut st, &mut sty, &mut out);

    // Past capacity the buffer refuses rather than growing — the whole
    // difference between a fixed storage and a String.
    for _ in 0..200 {
        type_char(&mut panel, &mut st, &sty, &mut input, 'x');
    }
    frame(&mut panel, &mut st, &mut sty, &mut out);
    ARMED.store(false, Ordering::Relaxed);

    let typed = panel.ui.field.as_str();
    assert!(typed.starts_with("hello embedded"), "typed text landed: {typed:?}");
    assert_eq!(typed.len(), 64, "filled to InlineText<64>'s capacity and stopped");

    // T13.7: the run reached real glyphs, not just a &str that nothing
    // could draw. `missing` is zero because the baked face covers
    // printable ASCII and nothing here types outside it.
    assert!(out.glyphs > 0, "no glyph resolved through the baked face");
    assert_eq!(out.missing, 0, "the face lacked a character the app used");

    println!(
        "embedded: {} cmds, {} glyphs ({} bytes of face), checksum {:#018x}, \
         {} bytes typed, zero allocations",
        out.cmds,
        out.glyphs,
        embedded::face::FACE.cov.len(),
        out.hash,
        typed.len()
    );

    // The frame driver's session (M92/T92.30), with the allocator armed:
    // eight steps through `fulgurite::driver::Driver` with this
    // fixture's host parts. The line is the one `fwq` prints under qemu,
    // and `scripts/check_stack.sh` holds the two equal -- this build is
    // the `no_std` core on the host, so its square root is the device's.
    ARMED.store(true, Ordering::Relaxed);
    let (deck, fault) = embedded::deck_run();
    ARMED.store(false, Ordering::Relaxed);
    assert_eq!(fault, None, "the driver's session: {deck:?}");
    println!("{deck}");

    // The device canvas (M92/T92.41), with the allocator armed: the
    // interactive tree painted into an 8-row line buffer of RGB565,
    // thirty times. The line is the one `fwq` prints under qemu, and
    // `scripts/check_stack.sh` holds the two equal.
    ARMED.store(true, Ordering::Relaxed);
    let bands = embedded::band_run();
    ARMED.store(false, Ordering::Relaxed);
    assert!(bands.inked > 0, "the device canvas drew nothing: {bands:?}");
    println!("{bands}");

    // A partial update (M92/T92.43), with the allocator armed: the
    // device tree's session through `Recording` over `Streaming` and the
    // device canvas. The first five lines are the ones `fwq` prints under
    // qemu, which `scripts/check_stack.sh` holds equal; the sixth is the
    // RAM on this host, whose pointers are twice the target's.
    ARMED.store(true, Ordering::Relaxed);
    let partial = embedded::partial_run();
    ARMED.store(false, Ordering::Relaxed);
    assert!(partial.steps[1].px > 0, "the label change sent nothing: {partial:?}");
    for k in 0..6 {
        println!("{}", partial.line(k));
    }
}
