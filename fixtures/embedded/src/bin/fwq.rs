//! **The stack, measured** — M52/T52.6 (`docs/plan-embedded-footprint.md`
//! §2.6, R11-F3).
//!
//! `docs/results-embedded.md` reported a stack model — depth × a
//! per-level constant, until M98/T98.24 — as "Measured", and `fixtures/embedded` asserted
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

use core::hint::black_box;
use core::mem::MaybeUninit;

use embedded::{
    clock_session, frame_changed, Checksum, Clock, Device, DeviceUi, Ui, WideClock, CLOCK_NODES, DEVICE_NODES,
    TICK_MS,
};
use fulgurite::event::InputState;
use fulgurite::invalidate::{Boundaries, Changed, Invalidation};
use fulgurite::prelude::*;
use fulgurite::{partial_tree_stack_bytes, pass, tree_stack_bytes, wid_index, NodeState, Style};
use fulgurite_widgets::{Card, Label, ScrollView};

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

#[path = "../qemu.rs"]
mod qemu;
use qemu::{bottom, calibrate, exit, measure, say, sp};

// ---- the shape sweep: the same tree, nested deeper, by shape ------------
//
// Depths 3 to 16 since M97/T97.16 (R-k-embedded-docs-goals-1), and since
// M98/T98.24 (R-m-embedded-docs-goals-1, -2) over every shape the model
// prices: a column with its nested child alone and between 1, 3, 7 and 15
// labels, a row and a `stack`, `wrap` and `grid` with siblings, a derived
// enum, and the hand-written `Card` and `ScrollView`; since M100/T100.18
// (R-o-embedded-docs-goals-1) `Option`, `Either` and every other
// hand-written container the leaf tier can build, which
// `tools/source-index/tests/stack_series.rs` holds to the source. The sweep had nested
// one shape, a single-child column, which costs exactly the slope it was
// fitted to, so no other shape could turn it red. `scripts/check_stack.sh`
// judges every line against `tree_stack_bytes` of its own tree, fits each
// series' slope against its model's, and prints the shapes it swept.

/// `$n` levels of `$attr`, each holding the one below as `inner` between
/// `$pre` and `$post` labels, from the fixture's `Ui` up.
macro_rules! chain {
    ($m:ident, $attr:meta, [$($pre:ident),*], [$($post:ident),*]) => {
        mod $m {
            use super::*;
            chain!(@level $attr, [$($pre),*], [$($post),*];
                T4: Ui, T5: T4, T6: T5, T7: T6, T8: T7, T9: T8, T10: T9, T11: T10, T12: T11, T13: T12,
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
            inner: $inner,
            $($post: Label,)*
        }
    };
}

/// The same, for a hand-written container `$w<_>`.
macro_rules! wrapped {
    ($m:ident, $w:ident) => {
        pub mod $m {
            use super::*;
            pub type T4 = $w<Ui>;
            pub type T5 = $w<T4>;
            pub type T6 = $w<T5>;
            pub type T7 = $w<T6>;
            pub type T8 = $w<T7>;
            pub type T9 = $w<T8>;
            pub type T10 = $w<T9>;
            pub type T11 = $w<T10>;
            pub type T12 = $w<T11>;
            pub type T13 = $w<T12>;
            pub type T14 = $w<T13>;
            pub type T15 = $w<T14>;
            pub type T16 = $w<T15>;
        }
    };
}

chain!(col1, widget(column, spacing = 0.0), [], []);
chain!(col2, widget(column, spacing = 0.0), [a], []);
chain!(col4, widget(column, spacing = 0.0), [a, b], [c]);
chain!(col8, widget(column, spacing = 0.0), [a, b, c, d], [e, f, g]);
chain!(col16, widget(column, spacing = 0.0), [a, b, c, d, e, f, g, h], [i, j, k, l, m, n, o]);
chain!(row3, widget(row, spacing = 0.0), [a], [b]);
chain!(stack3, widget(stack), [a], [b]);
chain!(wrap3, widget(wrap, spacing = 0.0), [a], [b]);
chain!(grid3, widget(grid, columns = 2, spacing = 0.0), [a], [b]);
wrapped!(card, Card);
wrapped!(scroll, ScrollView);
/// Every other hand-written container the leaf tier can build, since
/// M100/T100.18: `tools/source-index/tests/stack_series.rs` asks for a
/// series or a reason for each, and M98 had measured these once, by a
/// probe outside the tree. Optimised builds only: with them the dev
/// build's code overflows the 4 MB the harness links into (`fwq.ld`), and
/// the dev figures are a record `just stack` does not judge.
#[cfg(not(debug_assertions))]
mod hand {
    use super::Ui;
    use fulgurite_widgets::{Glass, Labelled, Pin, PullToRefresh, Tooltip};
    /// `Pop` with no application state to tell, as a one-slot wrapper.
    type PopOf<W> = fulgurite_widgets::Pop<(), W>;
    /// `AppBar` holding the tree below as its leading slot.
    type AppBarOf<W> = fulgurite_widgets::AppBar<&'static str, W>;
    wrapped!(glass, Glass);
    wrapped!(labelled, Labelled);
    wrapped!(pin, Pin);
    wrapped!(pop, PopOf);
    wrapped!(pull, PullToRefresh);
    wrapped!(tooltip, Tooltip);
    wrapped!(appbar, AppBarOf);
}

/// A derived enum over the chain: one level whose active variant is the
/// tree below and whose other is a label.
mod enum2 {
    use super::*;
    macro_rules! levels {
        ($($n:ident : $inner:ty),*) => {
            $(
                #[derive(StaticTree)]
                #[allow(dead_code)] // `B` is never built: the deep variant is the one measured.
                pub enum $n {
                    A($inner),
                    B(Label),
                }
                impl Default for $n {
                    fn default() -> Self {
                        $n::A(<$inner>::default())
                    }
                }
            )*
        };
    }
    levels!(T4: Ui, T5: T4, T6: T5, T7: T6, T8: T7, T9: T8, T10: T9, T11: T10, T12: T11, T13: T12, T14: T13,
        T15: T14, T16: T15);
}

/// `Option` over the chain (M100/T100.18, R-o-embedded-docs-goals-1): a
/// column holding the tree below as `Some` between two labels, so each
/// level is a column level and an `Option` around its child. `Option`
/// adds no node and no depth, so a bare `Option` nest has no slope to fit.
mod opt {
    use super::*;
    macro_rules! levels {
        ($($n:ident : $inner:ty),*) => {
            $(
                #[derive(StaticTree)]
                #[widget(column, spacing = 0.0)]
                pub struct $n {
                    a: Label,
                    inner: Option<$inner>,
                    b: Label,
                }
                impl Default for $n {
                    fn default() -> Self {
                        $n { a: Label::default(), inner: Some(<$inner>::default()), b: Label::default() }
                    }
                }
            )*
        };
    }
    levels!(T4: Ui, T5: T4, T6: T5, T7: T6, T8: T7, T9: T8, T10: T9, T11: T10, T12: T11, T13: T12, T14: T13,
        T15: T14, T16: T15);
}

/// `Either` over the chain (M100/T100.18): each level an `Either` whose
/// shown branch is the tree below and whose other is a label.
mod either {
    use super::*;
    pub type T4 = fulgurite::Either<Ui, Label>;
    pub type T5 = fulgurite::Either<T4, Label>;
    pub type T6 = fulgurite::Either<T5, Label>;
    pub type T7 = fulgurite::Either<T6, Label>;
    pub type T8 = fulgurite::Either<T7, Label>;
    pub type T9 = fulgurite::Either<T8, Label>;
    pub type T10 = fulgurite::Either<T9, Label>;
    pub type T11 = fulgurite::Either<T10, Label>;
    pub type T12 = fulgurite::Either<T11, Label>;
    pub type T13 = fulgurite::Either<T12, Label>;
    pub type T14 = fulgurite::Either<T13, Label>;
    pub type T15 = fulgurite::Either<T14, Label>;
    pub type T16 = fulgurite::Either<T15, Label>;
}

/// The most nodes a swept tree has: `col16` at depth 16, 11 + 13 × 16.
const SWEEP_NODES: usize = 219;

/// The sweep's state and styles, in `.bss` and not on the measured stack:
/// 219 nodes of both are about 43 KB, more than the stack has below a
/// 16-deep frame.
static mut SWEEP_STATES: [MaybeUninit<NodeState>; SWEEP_NODES] = [const { MaybeUninit::uninit() }; SWEEP_NODES];
static mut SWEEP_STYLES: [MaybeUninit<Style>; SWEEP_NODES] = [const { MaybeUninit::uninit() }; SWEEP_NODES];

/// `n` fresh states and styles from the statics. Only [`sweep`] calls it,
/// once per tree and one at a time, so no two borrows of them overlap.
fn sweep_buffers(n: usize) -> (&'static mut [NodeState], &'static mut [Style]) {
    assert!(n <= SWEEP_NODES, "a swept tree has {n} nodes, over SWEEP_NODES");
    // SAFETY: the statics are only reached here, the harness is one
    // thread, and the previous borrow ended with the previous `sweep`.
    // Every element handed out is written first.
    unsafe {
        let st = &mut *core::ptr::addr_of_mut!(SWEEP_STATES);
        let sty = &mut *core::ptr::addr_of_mut!(SWEEP_STYLES);
        for k in 0..n {
            st[k].write(NodeState::default());
            sty[k].write(Style::default());
        }
        (
            core::slice::from_raw_parts_mut(st.as_mut_ptr().cast::<NodeState>(), n),
            core::slice::from_raw_parts_mut(sty.as_mut_ptr().cast::<Style>(), n),
        )
    }
}

#[inline(never)]
fn sweep<W: fulgurite::Widget + Default>(shape: &str, children: usize) {
    let mut w = W::default();
    let n = W::NODE_COUNT;
    let (st, sty) = sweep_buffers(n);
    pass::default_styles_into(&w, sty);
    let mut out = Checksum::default();
    let used = measure(&mut || frame_changed(&mut w, st, sty, Changed::ALL, &mut out));
    black_box(out.hash);
    say(format_args!(
        "sweep: {shape} children {children} depth {} cold frame {used} B (model {})",
        W::DEPTH,
        tree_stack_bytes::<W>()
    ));
}

/// Every depth of one series, from the fixture's own tree up.
macro_rules! series {
    ($shape:literal, $children:literal, $m:ident) => {
        sweep::<Ui>($shape, $children);
        sweep::<$m::T4>($shape, $children);
        sweep::<$m::T5>($shape, $children);
        sweep::<$m::T6>($shape, $children);
        sweep::<$m::T7>($shape, $children);
        sweep::<$m::T8>($shape, $children);
        sweep::<$m::T9>($shape, $children);
        sweep::<$m::T10>($shape, $children);
        sweep::<$m::T11>($shape, $children);
        sweep::<$m::T12>($shape, $children);
        sweep::<$m::T13>($shape, $children);
        sweep::<$m::T14>($shape, $children);
        sweep::<$m::T15>($shape, $children);
        sweep::<$m::T16>($shape, $children);
    };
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

/// The stack one partial update uses (M92/T92.43): the first frame (since
/// M95/T95.19), the label change, a
/// set of regions, and the caret shown, which `Streaming` answers with
/// the whole panel. The application, its retention and the line buffer
/// are this function's, outside the measured calls, and filled in place.
#[inline(never)]
fn partial_stack() -> (usize, usize, usize) {
    let mut p = embedded::Partial::default();
    let mut line = [fulgurite_device::Rgb565(0); (embedded::SURFACE.0 * embedded::BAND_ROWS) as usize];
    let mut fold = 0u64;
    p.start();
    // The first frame, through the same path (M95/T95.19, R-i-embedded-3):
    // the quantity LVGL's "first frame" is, where the cold frame above is
    // a layout and a hash into a `Checksum`.
    let first = measure(&mut || {
        p.update(&mut line, &mut |x, y, px| embedded::fold_row(&mut fold, x, y, px));
    });
    p.count(1);
    let label = measure(&mut || {
        p.update(&mut line, &mut |x, y, px| embedded::fold_row(&mut fold, x, y, px));
    });
    p.caret(true);
    let caret = measure(&mut || {
        p.update(&mut line, &mut |x, y, px| embedded::fold_row(&mut fold, x, y, px));
    });
    black_box(fold);
    (first, label, caret)
}

#[inline(never)]
fn run() -> ! {
    // Which Cargo profile built this is the script's to say (it chose);
    // all the binary knows is whether its debug assertions are on.
    let profile = if cfg!(debug_assertions) { "dev" } else { "optimised" };
    let model = tree_stack_bytes::<DeviceUi>();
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
    say(format_args!("stack: typed char {key} B / 4096 (budget only)"));

    dev.clicks = 7;
    inv.clear();
    let mut wrote = fulgurite::event::Wrote::Nothing;
    let bind = measure(&mut || wrote = dev.update_marked(&mut |r| inv.mark(r)));
    say(format_args!("stack: bound update {bind} B / 4096 (budget only)"));

    // The cascade over a chain (M62/T62.6): `DeviceUi * button`, two
    // descendant steps, which the matcher places by recursion.
    let mut csty = [Style::default(); DEVICE_NODES];
    let chained = measure(&mut || {
        fulgurite::style::cascade_deep_with(&mut dev.ui, black_box(CHAIN_SHEET), &fulgurite::style::Palette::LIGHT, &fulgurite::style::Interaction::NONE, &mut csty)
    });
    say(format_args!("stack: cascade, a chain sheet {chained} B / 4096 (budget only)"));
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

    series!("column", 1, col1);
    series!("column", 2, col2);
    series!("column", 4, col4);
    series!("column", 8, col8);
    series!("column", 16, col16);
    series!("row", 3, row3);
    series!("stack", 3, stack3);
    series!("wrap", 3, wrap3);
    series!("grid", 3, grid3);
    series!("enum", 2, enum2);
    series!("Card", 1, card);
    series!("ScrollView", 1, scroll);
    // Optimised builds only (`hand`).
    #[cfg(not(debug_assertions))]
    {
        use hand::*;
        series!("Glass", 1, glass);
        series!("Labelled", 1, labelled);
        series!("Pin", 1, pin);
        series!("Pop", 1, pop);
        series!("PullToRefresh", 1, pull);
        series!("Tooltip", 1, tooltip);
        series!("AppBar", 1, appbar);
    }
    series!("Option", 3, opt);
    series!("Either", 2, either);

    // A timer below std (M92/T92.31): the fixture's own session, on a
    // fake clock, with the period and the span opaque to the optimiser.
    let (ticks, timer_stack) = timer_session();
    say(format_args!("stack: timer session {timer_stack} B / 4096 (budget only)"));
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
    say(format_args!("stack: band walk {band_stack} B / 4096 (budget only)"));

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
    let (first_stack, label_stack, caret_stack) = partial_stack();
    let pmodel = partial_tree_stack_bytes::<DeviceUi>();
    say(format_args!("stack: partial update, first frame {first_stack} B / 4096 (partial model {pmodel})"));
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
