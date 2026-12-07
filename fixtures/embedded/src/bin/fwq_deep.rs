//! **The partial path's stack, at depths 3 to 16** — M95/T95.19 (the
//! owner's Q10), swept to 16 with its first frame measured by M97/T97.16
//! (R-k-embedded-docs-goals-2).
//!
//! The partial path's model was fitted at one depth, the device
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
use fulgurite::{partial_tree_stack_bytes, pass, NodeState, Style};
use fulgurite_widgets::Label;

#[path = "../qemu.rs"]
mod qemu;
use qemu::{calibrate, exit, measure, say};

// ---- the partial path, deeper, by shape ---------------------------------
//
// M95/T95.19 (the owner's Q10) nested one shape, a single-child column;
// since M98/T98.24 (R-m-embedded-docs-goals-1) the column also holds its
// nested child between 2 and 7 labels, and a row between two, because a
// level's frame grows with its children on this path as on a cold frame.

/// `$n` levels of `$attr`, each holding the one below as `inner` between
/// `$pre` and `$post` labels, from the device tree up.
macro_rules! chain {
    ($m:ident, $attr:meta, [$($pre:ident),*], [$($post:ident),*]) => {
        mod $m {
            use super::*;
            chain!(@level $attr, [$($pre),*], [$($post),*];
                T4: DeviceUi, T5: T4, T6: T5, T7: T6, T8: T7, T9: T8, T10: T9, T11: T10, T12: T11, T13: T12,
                T14: T13, T15: T14, T16: T15);
        }
    };
    (@level $attr:meta, $pre:tt, $post:tt; $($n:ident : $inner:ty),*) => {
        $( chain!(@one $attr, $pre, $post, $n, $inner); )*
    };
    (@one $attr:meta, [$($pre:ident),*], [$($post:ident),*], $n:ident, $inner:ty) => {
        #[derive(StaticTree, Default)]
        #[$attr]
        pub struct $n {
            $($pre: Label,)*
            pub inner: $inner,
            $($post: Label,)*
        }
    };
}

chain!(col1, widget(column, spacing = 0.0), [], []);
chain!(col3, widget(column, spacing = 0.0), [a], [b]);
chain!(col8, widget(column, spacing = 0.0), [a, b, c, d], [e, f, g]);
chain!(row3, widget(row, spacing = 0.0), [a], [b]);

/// The most nodes a swept tree has: `col8` at depth 16, 12 + 13 × 8.
const SWEEP_NODES: usize = 116;

#[inline(never)]
fn partial_sweep<W: fulgurite::Widget + Default>(dev: fn(&mut W) -> &mut DeviceUi) -> (usize, usize, usize, usize, usize) {
    use fulgurite::style::{index_of_wid, subtree_range};
    let n = W::NODE_COUNT;
    let mut w = W::default();
    let mut st = [NodeState::default(); SWEEP_NODES];
    let mut sty = [Style::default(); SWEEP_NODES];
    let mut inv: Boundaries<16> = Boundaries::default();
    let mut retain = embedded::PartialRetain::default();
    let mut input = InputState::default();
    let mut line = [fulgurite_device::Rgb565(0); (embedded::SURFACE.0 * embedded::BAND_ROWS) as usize];
    let mut fold = 0u64;
    let (Some(readout), Some(field)) = (index_of_wid(W::SUB_TABLE, "readout"), index_of_wid(W::SUB_TABLE, "field")) else {
        return (W::DEPTH, partial_tree_stack_bytes::<W>(), 0, 0, 0);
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
        return (W::DEPTH, partial_tree_stack_bytes::<W>(), 0, 0, 0);
    }
    (W::DEPTH, partial_tree_stack_bytes::<W>(), first, label, caret)
}

#[inline(never)]
fn run() -> ! {
    let profile = if cfg!(debug_assertions) { "dev" } else { "optimised" };
    say(format_args!("fwq_deep: profile {profile}"));
    let cal = measure(&mut || calibrate());
    say(format_args!("calibrate: {cal} B (known local 2000 B)"));
    macro_rules! series {
        ($shape:literal, $children:literal, $m:ident) => {
            [
                partial_sweep::<DeviceUi>(|w| w),
                partial_sweep::<$m::T4>(|w| &mut w.inner),
                partial_sweep::<$m::T5>(|w| &mut w.inner.inner),
                partial_sweep::<$m::T6>(|w| &mut w.inner.inner.inner),
                partial_sweep::<$m::T7>(|w| &mut w.inner.inner.inner.inner),
                partial_sweep::<$m::T8>(|w| &mut w.inner.inner.inner.inner.inner),
                partial_sweep::<$m::T9>(|w| &mut w.inner.inner.inner.inner.inner.inner),
                partial_sweep::<$m::T10>(|w| &mut w.inner.inner.inner.inner.inner.inner.inner),
                partial_sweep::<$m::T11>(|w| &mut w.inner.inner.inner.inner.inner.inner.inner.inner),
                partial_sweep::<$m::T12>(|w| &mut w.inner.inner.inner.inner.inner.inner.inner.inner.inner),
                partial_sweep::<$m::T13>(|w| &mut w.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner),
                partial_sweep::<$m::T14>(|w| &mut w.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner),
                partial_sweep::<$m::T15>(|w| &mut w.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner),
                partial_sweep::<$m::T16>(
                    |w| &mut w.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner.inner,
                ),
            ]
            .map(|r| ($shape, $children, r))
        };
    }
    let mut landed = true;
    for series in [series!("column", 1, col1), series!("column", 3, col3), series!("column", 8, col8), series!("row", 3, row3)] {
        for (shape, children, (depth, model, first, label, caret)) in series {
            let s = "stack: partial sweep";
            say(format_args!("{s} {shape} children {children} depth {depth} first frame {first} B / 4096 (partial model {model})"));
            say(format_args!("{s} {shape} children {children} depth {depth} label change {label} B / 4096 (partial model {model})"));
            say(format_args!("{s} {shape} children {children} depth {depth} caret toggle {caret} B / 4096 (partial model {model})"));
            landed &= first > 0 && label > 0 && caret > 0;
        }
    }
    say(format_args!("fwq_deep: done"));
    exit(landed)
}
