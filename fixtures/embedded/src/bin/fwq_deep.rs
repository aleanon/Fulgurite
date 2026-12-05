//! **The partial path's stack, at depths 3 to 16** — M95/T95.19 (the
//! owner's Q10), swept to 16 with its first frame measured by M97/T97.16
//! (R-k-embedded-docs-goals-2).
//!
//! `fulgurite::partial_stack_bytes` was fitted at one depth, the device
//! tree's 3, by `fwq`'s two partial updates, with the cold frame's slope
//! assumed. This runs the same update (`embedded::update_tree`, the body
//! of `Partial::update` generic over the tree) on the device tree and on
//! it nested one to thirteen levels deeper, and prints the stack the
//! label change and the caret shown each use, beside the model.
//! `scripts/check_stack.sh` holds every line to the model and to the
//! 4 KB budget, and refuses a line that read 0 B (an update that sent
//! nothing priced a no-op).
//!
//! **A binary of its own, not more lines of `fwq`**: under the `size`
//! profile (fat LTO, one codegen unit) code added to `fwq` moved the
//! inlining of what it already measured, its cold frame from 1,328 B to
//! 1,336 B and its partial updates by 264 B. The qemu harness is shared
//! (`src/qemu.rs`), so both measure the same way.

#![no_std]
#![no_main]

use core::hint::black_box;

use embedded::DeviceUi;
use fulgurite::event::InputState;
use fulgurite::invalidate::{Boundaries, Invalidation};
use fulgurite::prelude::*;
use fulgurite::{partial_stack_bytes, pass, NodeState, Style};

#[path = "../qemu.rs"]
mod qemu;
use qemu::{calibrate, exit, measure, say};

// ---- the partial path, deeper (M95/T95.19, the owner's Q10) -------------

/// The device tree one level down.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct P4 {
    inner: DeviceUi,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct P5 {
    inner: P4,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct P6 {
    inner: P5,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct P7 {
    inner: P6,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct P8 {
    inner: P7,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct P9 {
    inner: P8,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct P10 {
    inner: P9,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct P11 {
    inner: P10,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct P12 {
    inner: P11,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct P13 {
    inner: P12,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct P14 {
    inner: P13,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct P15 {
    inner: P14,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct P16 {
    inner: P15,
}

/// One partial update of `W`, which holds the device tree at `dev`, by
/// [`embedded::update_tree`]: the label change and the caret shown, each
/// measured after a first frame, as [`partial_stack`] measures the device
/// tree's own. The arrays are sized for the deepest; everything but the
/// update is this function's, outside the measured call.
#[inline(never)]
fn partial_sweep<W: fulgurite::Widget + Default>(dev: fn(&mut W) -> &mut DeviceUi) -> (usize, usize, usize, usize) {
    use fulgurite::style::{index_of_wid, subtree_range};
    let n = W::NODE_COUNT;
    let mut w = W::default();
    let mut st = [NodeState::default(); 48];
    let mut sty = [Style::default(); 48];
    let mut inv: Boundaries<16> = Boundaries::default();
    let mut retain = embedded::PartialRetain::default();
    let mut input = InputState::default();
    let mut line = [fulgurite_device::Rgb565(0); (embedded::SURFACE.0 * embedded::BAND_ROWS) as usize];
    let mut fold = 0u64;
    let (Some(readout), Some(field)) = (index_of_wid(W::SUB_TABLE, "readout"), index_of_wid(W::SUB_TABLE, "field")) else {
        return (W::DEPTH, 0, 0, 0);
    };
    embedded::dress(dev(&mut w));
    pass::default_styles_into(&w, &mut sty[..n]);
    fulgurite::bind::format_into(&mut dev(&mut w).readout, format_args!("{}", 0));
    inv.mark(0..n);
    let mut send = |x: u32, y: u32, px: &[fulgurite_device::Rgb565]| embedded::fold_row(&mut fold, x, y, px);
    // The first frame, measured since M97/T97.16 (R-k-embedded-docs-goals-2):
    // at depth 6 it read 2,896 B against a model of 2,736, and only the
    // two updates after it were judged.
    let mut sent_first = 0;
    let first = measure(&mut || {
        sent_first = embedded::update_tree(&mut w, &mut st[..n], &sty[..n], &mut inv, &mut retain, &mut line, &mut send).px;
    });
    fulgurite::bind::format_into(&mut dev(&mut w).readout, format_args!("{}", 1));
    inv.mark(subtree_range(W::SUB_TABLE, readout));
    let mut sent_label = 0;
    let label = measure(&mut || {
        sent_label = embedded::update_tree(&mut w, &mut st[..n], &sty[..n], &mut inv, &mut retain, &mut line, &mut send).px;
    });
    input.focus = Some(field as u32);
    pass::publish_focus(&mut st[..n], &mut input);
    inv.mark(subtree_range(W::SUB_TABLE, field));
    let mut sent_caret = 0;
    let caret = measure(&mut || {
        sent_caret = embedded::update_tree(&mut w, &mut st[..n], &sty[..n], &mut inv, &mut retain, &mut line, &mut send).px;
    });
    black_box(fold);
    // The setup happened, or the figures priced a frame that sent nothing.
    if sent_first == 0 || sent_label == 0 || sent_caret == 0 {
        return (W::DEPTH, 0, 0, 0);
    }
    (W::DEPTH, first, label, caret)
}

#[inline(never)]
fn run() -> ! {
    let profile = if cfg!(debug_assertions) { "dev" } else { "optimised" };
    say(format_args!("fwq_deep: profile {profile}"));
    let cal = measure(&mut || calibrate());
    say(format_args!("calibrate: {cal} B (known local 2000 B)"));
    let mut landed = true;
    for (depth, first, label, caret) in [
        partial_sweep::<DeviceUi>(|w| w),
        partial_sweep::<P4>(|w| &mut w.inner),
        partial_sweep::<P5>(|w| &mut w.inner.inner),
        partial_sweep::<P6>(|w| &mut w.inner.inner.inner),
        partial_sweep::<P7>(|w| &mut w.inner.inner.inner.inner),
        partial_sweep::<P8>(|w| &mut w.inner.inner.inner.inner.inner),
        partial_sweep::<P9>(|w| &mut w.inner.inner.inner.inner.inner.inner),
        partial_sweep::<P10>(|w| &mut w.inner.inner.inner.inner.inner.inner.inner),
        partial_sweep::<P11>(|w| &mut w.inner.inner.inner.inner.inner.inner.inner.inner),
        partial_sweep::<P12>(|w| &mut w.inner.inner.inner.inner.inner.inner.inner.inner.inner),
        partial_sweep::<P13>(|w| &mut w.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner),
        partial_sweep::<P14>(|w| &mut w.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner),
        partial_sweep::<P15>(|w| &mut w.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner),
        partial_sweep::<P16>(|w| &mut w.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner),
    ] {
        let m = partial_stack_bytes(depth);
        say(format_args!("stack: partial sweep depth {depth} first frame {first} B / 4096 (partial model {m})"));
        say(format_args!("stack: partial sweep depth {depth} label change {label} B / 4096 (partial model {m})"));
        say(format_args!("stack: partial sweep depth {depth} caret toggle {caret} B / 4096 (partial model {m})"));
        landed &= first > 0 && label > 0 && caret > 0;
    }
    say(format_args!("fwq_deep: done"));
    exit(landed)
}
