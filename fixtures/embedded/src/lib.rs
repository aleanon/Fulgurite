//! **Gate: the alloc-free static path (`docs/plan-embedded.md` T13.3).**
//!
//! A `#![no_std]` tree of the alloc-free widget set, laid out and
//! painted into a checksumming [`Painter`] — no display list, no arena,
//! no `Vec` of styles or states. Everything this frame touches is either
//! a `const` or a caller-owned array.
//!
//! This is the library half. It compiles for `thumbv7em-none-eabihf`
//! (`just thumb`), which is the *static* proof and the strong
//! one: the dynamic check in `src/main.rs` only covers paths that run.
//! T13.4's `--no-default-features` build, where `Vec` cannot be named at
//! all, is stronger still.
//!
//! **And the source of six linked firmwares** (four from M52/T52.1):
//! `src/bin/firmware.rs` paints one frame of [`Panel`]; the
//! `firmware_*.rs` binaries beside it dispatch, bind and cascade over
//! [`Device`] and [`Panel`], because a gate that reads only the paint-only binary cannot
//! see input, binding or the cascade grow (R11-F4,
//! `docs/plan-embedded-footprint.md`). The fifth,
//! `src/bin/firmware_timer.rs`, runs [`Clock`]'s timer (M92/T92.31). The
//! sixth, `src/bin/firmware_partial.rs`, updates a panel in part through
//! [`Partial`] (M92/T92.43). `scripts/check_text.sh` and
//! `scripts/check_bss.sh` judge all six.
//!
//! **And the frame driver's fixture half** (M92/T92.30,
//! `docs/seams-decision.md` §1): [`Quiet`], a host's hooks with nothing
//! in them; the twin sessions [`device_session_by_hand`] and
//! [`device_session_on_driver`], linked by two record binaries whose
//! `.text` difference is why no gated firmware runs on the driver
//! (`docs/results-embedded.md`, "The frame driver, on a firmware"); and
//! [`Deck`] with [`deck_session`], the gate's session, which
//! `tests/driver.rs`, `fixtures/driver-gate`, `fwq` and the host binary
//! all run.

#![no_std]

pub mod face;

/// The allocator an `alloc`-tier firmware links, and never calls
/// successfully — M52/T52.4. A `no_std` binary with `alloc` in its graph
/// must name a global allocator to link at all; this one refuses every
/// request, because the firmwares measure what the `alloc` tier *links*
/// and nothing in their frames allocates. Only with `alloc-tier`, which
/// only thumb record builds turn on.
#[cfg(feature = "alloc-tier")]
mod refuse {
    use core::alloc::{GlobalAlloc, Layout};

    struct Refuse;

    unsafe impl GlobalAlloc for Refuse {
        unsafe fn alloc(&self, _: Layout) -> *mut u8 {
            core::ptr::null_mut()
        }
        unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
    }

    #[global_allocator]
    static A: Refuse = Refuse;
}

use fulgurite::display::{Color, Painter, Rect};
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;
use fulgurite::cx::LayoutCx;
use fulgurite::font::BakedFace;
use fulgurite::{pass, Constraints, InlineText, NodeState, Style};

// ---- the tree: alloc-free widgets only -------------------------------

/// The state a handler mutates. Beside the tree, not inside it —
/// `docs/layout-and-storage-decisions.md` §1.
#[derive(DeriveApp, Default)]
pub struct Panel {
    #[tree]
    pub ui: Ui,
    pub clicks: u32,
}

/// **The tree, written once for two applications** — M52/T52.1.
///
/// `Button<A>` and the toggles are typed on the application whose state
/// their handlers take, so the interactive firmware's [`Device`] cannot
/// hold a `Ui` built for [`Panel`]. The template is one macro, so "the
/// same tree plus one bound label" is true by construction: [`Ui`] and
/// [`DeviceUi`] expand from the same text, and the paint-only firmware's
/// `.text` does not move (`docs/results-embedded.md`, "Re-measured
/// 2026-09-27").
macro_rules! panel_tree {
    ($app:ident, $ui:ident, $controls:ident $(, $(#[$m:meta])* $extra:ident : $ety:ty)?) => {
        #[derive(StaticTree, Default)]
        #[widget(row, spacing = 4.0)]
        pub struct $controls {
            #[widget_id("dec")]
            dec: Button<$app>,
            gap: Spacer,
            #[widget_id("inc")]
            inc: Button<$app>,
        }

        /// `Label` and `Button` both default their text storage to
        /// `&'static str`, so neither needs an allocator. A `Label<String>`
        /// would, which is why this fixture uses the defaults rather than
        /// spelling them out — the defaults *are* the alloc-free set.
        #[derive(StaticTree, Default)]
        #[widget(column, spacing = 6.0)]
        pub struct $ui {
            #[widget_id("title")]
            title: Label,
            #[widget_id("badge")]
            badge: Fixed,
            /// T13.5's gate: an editable field with no allocator behind it.
            /// `InlineText<64>` pairs with `InlineClusters<64>` through
            /// `TextBuffer::Clusters`, which is what B9 built the associated
            /// type for and what nothing inhabited until M13.
            #[widget_id("field")]
            pub field: TextInput<InlineText<64>>,
            controls: $controls,
            /// One of each toggle shape — M25/T25.1.
            ///
            /// Here so the firmware **links** them. `Toggle<S, SHAPE>` is generic,
            /// and each `SHAPE` is its own instantiation, so a tree that does not
            /// hold all three measures a `.text` none of them can reach. M25's
            /// pilot migrates `Toggle` and is stopped by a flash threshold, which
            /// before this was measured on a firmware with zero Toggle symbols in
            /// it (`docs/plan-appearance.md` §5). `scripts/check_text.sh` fails if
            /// they stop being linked.
            #[widget_id("check")]
            check: CheckBox<$app>,
            #[widget_id("radio")]
            radio: Radio<$app>,
            #[widget_id("switch")]
            switch: Switch<$app>,
            $($(#[$m])* pub $extra: $ety,)?
        }

        impl $app {
            fn on_inc(p: &mut $app, _: &EventCtx) {
                p.clicks += 1;
            }

            fn on_dec(p: &mut $app, _: &EventCtx) {
                p.clicks = p.clicks.saturating_sub(1);
            }

            pub fn new() -> Self {
                let mut p = $app::default();
                p.ui.title.set("embedded");
                p.ui.badge.w = 24.0;
                p.ui.badge.h = 8.0;
                p.ui.controls.dec.label = "-";
                p.ui.controls.dec.on_click = Some($app::on_dec);
                p.ui.controls.inc.label = "+";
                p.ui.controls.inc.on_click = Some($app::on_inc);
                p
            }
        }
    };
}

panel_tree!(Panel, Ui, Controls);

/// **The interactive firmware's application** — M52/T52.1
/// (`docs/plan-embedded-footprint.md`, R11-F4).
///
/// [`Panel`]'s tree plus one bound label. The paint-only firmware has no
/// `#[bind]` and never dispatches, and M29 and M33 grew binding and
/// dispatch with every embedded gate green; `src/bin/firmware_interactive.rs`
/// and `src/bin/firmware_bind.rs` link this so the gates can see them.
/// Non-generic on purpose: a generic application gets no per-site
/// `BindSite` static, and that static is one of the things priced.
#[derive(DeriveApp, Default)]
pub struct Device {
    #[tree]
    pub ui: DeviceUi,
    #[bind(ui.readout, "{}")]
    pub clicks: u32,
}

panel_tree!(Device, DeviceUi, DeviceControls,
    /// The bound label: `clicks`, formatted into inline storage.
    #[widget_id("readout")]
    readout: Label<InlineText<12>>
);

// ---- a hundred nodes, for the RAM row (M95/T95.29) ---------------------

/// **The RAM row's tree** — M95/T95.29 (R-h-embedded-1, the owner's D3:
/// the 24 KB per 100 nodes includes the widget structs, judged on a
/// 100-node tree as the row states it, not scaled from [`Ui`]'s eleven).
///
/// A form screen of the alloc-free set: nine rows of ten controls under
/// one column, so 100 nodes, one of them the editable field [`Ui`] holds
/// (its 64 inline bytes and clusters are most of a row). Never run: only
/// its size is read, by [`sizes::RAM_100`], so it links nothing into a
/// firmware.
#[derive(DeriveApp, Default)]
pub struct Form {
    #[tree]
    pub ui: FormUi,
}

/// A row of ten: what a settings screen repeats.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 4.0)]
pub struct FormRow {
    name: Label,
    check: CheckBox<Form>,
    radio: Radio<Form>,
    switch: Switch<Form>,
    gap: Spacer,
    ok: Button<Form>,
    cancel: Button<Form>,
    note: Label,
    swatch: Fixed,
    hint: Label,
}

/// The row that edits: a label, the field, and eight more controls.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 4.0)]
pub struct FieldRow {
    name: Label,
    field: TextInput<InlineText<64>>,
    check: CheckBox<Form>,
    radio: Radio<Form>,
    switch: Switch<Form>,
    gap: Spacer,
    ok: Button<Form>,
    cancel: Button<Form>,
    swatch: Fixed,
    hint: Label,
}

/// One column of nine rows: 1 + 9 x 11 = 100 nodes ([`sizes::RAM_100`]
/// asserts it).
#[derive(StaticTree, Default)]
#[widget(column, spacing = 6.0)]
pub struct FormUi {
    field: FieldRow,
    r1: FormRow,
    r2: FormRow,
    r3: FormRow,
    r4: FormRow,
    r5: FormRow,
    r6: FormRow,
    r7: FormRow,
    r8: FormRow,
}

// ---- a timer, below std (M92/T92.31) -----------------------------------

/// The descriptor kind [`Clock`]'s timer fires.
pub const KIND_TICK: u64 = 1;

/// The period of [`Clock`]'s timer.
pub const TICK_MS: f32 = 120.0;

/// What a firing becomes: [`Clock`]'s only message.
pub enum ClockMsg {
    Tick,
}

/// One clock application: [`Device`]'s tree, a timer table of `$timers`
/// slots, an outbox of `$outbox`, and the `App::now` hook. Two are made
/// from it, differing only in the timer table's size, so what a slot
/// costs is a difference between two measurements (M92/T92.36).
macro_rules! clock_app {
    ($(#[$doc:meta])* $app:ident, $ui:ident, $controls:ident, timers = $timers:literal, outbox = $outbox:literal) => {
        $(#[$doc])*
        #[derive(Default, DeriveApp)]
        #[app(msg = ClockMsg, apply = $app::tick)]
        // The sized tables go out with their lengths erased: the trait
        // names no capacity (M92/T92.36), and neither does the derive.
        #[app(timers = $app::timer_table, outbox = $app::queue, now = clock_now)]
        // The readout is written by a hook, not a `#[bind]`: a binding
        // marks the node it wrote, which reads the tree's table at run
        // time and keeps it in the image (+164 B of `.text` and +416 B
        // of `.rodata` on the timer firmware, measured).
        // `src/bin/firmware_bind.rs` is the fixture that pays for that;
        // this one measures a timer.
        #[app(after_update = $app::show)]
        pub struct $app {
            #[tree]
            pub ui: $ui,
            /// The tree template's: its buttons bump it.
            pub clicks: u32,
            /// How many times [`ClockMsg::Tick`] was applied.
            pub ticks: u32,
            pub timers: fulgurite::deferred::Timers<$timers>,
            pub outbox: fulgurite::deferred::Outbox<$outbox>,
        }

        panel_tree!($app, $ui, $controls,
            /// The tick count, written by `update`.
            #[widget_id("readout")]
            readout: Label<InlineText<12>>
        );

        impl $app {
            fn tick(c: &mut Self, m: ClockMsg) -> bool {
                match m {
                    ClockMsg::Tick => c.ticks += 1,
                }
                true
            }
            fn show(&mut self) -> bool {
                fulgurite::bind::format_into(&mut self.ui.readout, format_args!("{}", self.ticks))
            }
            fn timer_table(&mut self) -> Option<&mut fulgurite::deferred::AnyTimers> {
                Some(&mut self.timers)
            }
            fn queue(&mut self) -> Option<&mut fulgurite::deferred::AnyOutbox> {
                Some(&mut self.outbox)
            }
        }

        impl Fresh for $app {
            fn fresh() -> Self {
                $app::new()
            }
        }
    };
}

/// What [`Clock`]'s timer becomes at once: `App::now`, through
/// `#[app(now = ..)]`.
fn clock_now(d: fulgurite::deferred::Descriptor) -> Option<ClockMsg> {
    (d.kind == KIND_TICK).then_some(ClockMsg::Tick)
}

/// An application [`clock_session`] can be handed fresh: the tree
/// template's `new`, behind a name a generic caller can use.
pub trait Fresh {
    fn fresh() -> Self;
}

clock_app!(
    /// **An application with a timer, on the leaf tier** — M92/T92.31
    /// (`docs/seams-decision.md` §3, R-g-critic-2).
    ///
    /// [`Device`]'s tree, a timer table and an outbox, and the hook that
    /// makes them reach the application with no thread and no channel:
    /// [`App::now`] answers the timer's descriptor
    /// with [`ClockMsg::Tick`], and the drain applies it in the frame
    /// that found it due. Until T92.31 none of this resolved without
    /// `std`.
    ///
    /// **One timer slot and four requests**, because that is what it
    /// uses (M92/T92.36): the tables were 8 and 32 for every
    /// application. `docs/results-embedded.md` ("Capacities are the
    /// application's") has what that was in RAM and stack.
    ///
    /// Derived, hooks and all, since M92/T92.99 (R-g-close-21): the
    /// derive's `timers`, `outbox` and `now` keys. It was a hand-written
    /// `impl App` for want of them.
    Clock, ClockUi, ClockControls, timers = 1, outbox = 4
);

clock_app!(
    /// [`Clock`] with **eight** timer slots where it has one, and
    /// nothing else changed — M92/T92.36. `fwq` runs the same session on
    /// both and prints the difference in stack, which is what seven
    /// unused slots cost. No firmware links it.
    WideClock, WideClockUi, WideClockControls, timers = 8, outbox = 4
);

/// [`ClockUi`]'s node count.
pub const CLOCK_NODES: usize = ClockUi::NODE_COUNT;

/// What [`clock_session`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClockRun {
    /// Messages the drain applied: how many times the handler ran.
    pub ticks: u32,
    /// Frames laid out and painted: the first, and one per wake that
    /// changed something.
    pub frames: u32,
    /// Wakes: how many times the loop slept to a deadline.
    pub wakes: u32,
    /// Descriptors nothing answered.
    pub unanswered: u32,
    /// What the application's tables refused (M92/T92.36).
    pub refused: fulgurite::deferred::Refusals,
    /// The fold of everything painted.
    pub hash: u64,
}

/// **A host loop on a fake clock, with no allocator** — M92/T92.31.
///
/// Starts the application's timer at `period_ms` and runs for `total_ms`
/// of simulated time: sleep to the timers' own deadline
/// (`AnyTimers::earliest`), advance by exactly that
/// ([`fulgurite::deferred::fire`]), drain
/// ([`fulgurite::deferred::drain`]), run the bindings and paint a frame
/// when something changed. No real clock is read; the deadline *is* the
/// clock, which is what makes the count exact: `total_ms / period_ms`
/// firings, 25 for 3,000 ms at 120.
///
/// A deadline that never moves reads 0, not a hang: the loop is bounded
/// by simulated time, and a timer that is never due fires nothing.
///
/// **Generic over the application, and it names no capacity**
/// (M92/T92.36): everything here goes through the `App` hooks, which
/// hand out the tables with their lengths erased. That is the shape the
/// frame driver is written against.
///
/// The host test (`tests/timer.rs`), `fwq` under qemu and
/// `src/bin/firmware_timer.rs` all call this one function.
pub fn clock_session<C: fulgurite::App>(
    c: &mut C,
    st: &mut [NodeState],
    sty: &[Style],
    out: &mut Checksum,
    period_ms: f32,
    total_ms: f32,
) -> ClockRun {
    use fulgurite::invalidate::Changed;
    let mut run = ClockRun::default();
    if let Some(t) = c.timers() {
        t.every(KIND_TICK, 0, period_ms);
    }
    frame_changed(c.tree_mut(), st, sty, Changed::ALL, out);
    run.frames += 1;
    let mut clock = 0.0f32;
    while let Some(wait) = c.timers().and_then(|t| t.earliest()) {
        if clock + wait > total_ms {
            break;
        }
        clock += wait;
        run.wakes += 1;
        fulgurite::deferred::fire(c, wait);
        let drained = fulgurite::deferred::drain(c, |_, _| {});
        run.ticks += drained.answered as u32;
        run.unanswered += drained.handed as u32;
        if drained.changed && c.update() {
            frame_changed(c.tree_mut(), st, sty, Changed::ALL, out);
            run.frames += 1;
        }
    }
    run.refused = fulgurite::deferred::refusals(c);
    run.hash = out.hash;
    run
}

/// Type one character into the focused field, through the real
/// dispatch path rather than by calling a method on the widget — which
/// is the whole point of T13.5's gate: the editable widget has to work,
/// not merely exist.
///
/// `focus` and `capture` are the caller's, as they are on a real host:
/// dispatch holds `&mut Panel` for the duration, so they cannot live
/// inside it.
pub fn type_char(
    p: &mut Panel,
    st: &mut [NodeState],
    sty: &[Style],
    input: &mut fulgurite::event::InputState,
    ch: char,
) -> bool {
    pass::dispatch(p, sty, st, input, &Event::Text { ch })
}

/// The tree's node count, so a caller can size its arrays as a `const`.
pub const NODES: usize = Ui::NODE_COUNT;

/// The M13 device's panel: 320x240 (T13.0).
pub const VIEW: Constraints =
    Constraints { min_w: 0.0, max_w: 320.0, min_h: 0.0, max_h: 240.0 };

// ---- a Painter that keeps nothing --------------------------------------

/// Folds every drawing command into a checksum and forgets it.
///
/// The point of the M10a `Painter` seam, exercised: paint reaches a sink
/// without a `DisplayList` (the core's, behind `alloc`) existing anywhere. On the real
/// device this is where SPI writes would go — the M13 panel has its own
/// GRAM and no framebuffer, because one would be 150 KB on a 128 KB part.
#[derive(Default)]
pub struct Checksum {
    pub hash: u64,
    pub cmds: u32,
    /// Glyphs resolved through the baked face and folded (T13.7).
    pub glyphs: u32,
    /// Characters the face has no glyph for.
    pub missing: u32,
}

impl Checksum {
    /// FNV-1a, so the digest is order-sensitive: two frames that draw the
    /// same shapes in a different order must not agree.
    fn fold(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.hash ^= b as u64;
            self.hash = self.hash.wrapping_mul(0x0100_0000_01b3);
        }
    }

    fn f32s(&mut self, tag: u8, vs: &[f32]) {
        self.cmds += 1;
        self.fold(&[tag]);
        for v in vs {
            self.fold(&v.to_bits().to_le_bytes());
        }
    }

    /// `Rect` is `[f32; 4]`, so this folds it whole.
    fn r(&mut self, tag: u8, rect: Rect, extra: &[f32]) {
        self.f32s(tag, &rect);
        for v in extra {
            self.fold(&v.to_bits().to_le_bytes());
        }
    }

    fn color(&mut self, c: Color) {
        self.fold(&[c.0, c.1, c.2, c.3]);
    }
}

impl Painter for Checksum {
    fn rect(&mut self, rect: Rect, color: Color) {
        self.r(1, rect, &[]);
        self.color(color);
    }

    /// Resolves each character to a baked glyph and folds its
    /// **coverage**, which is what an SPI driver would push to the
    /// panel's GRAM. Folding the `&str` alone would have proved the
    /// text reached paint but not that anything could draw it — and
    /// "nothing can draw it" was exactly M13's missing piece before
    /// T13.7 (`docs/plan-embedded.md`).
    ///
    /// The line pitch is folded beside the size (M80/T80.1): this is the
    /// one required text body, so `text_weighted` and `text` arrive here
    /// with `0`. The pen walk below is one line and does not re-place
    /// lines at the pitch; the checksum proves the byte reached paint.
    /// So is the alignment (M63/T63.3), beside it in one fold: a fold of
    /// its own, only where it was not `Start`, cost the paint-only firmware
    /// 32 B more.
    fn text_run(&mut self, rect: Rect, s: &str, size: f32, weight: f32, line_height: u8, look: fulgurite::style::TextLook, color: Color) {
        self.r(2, rect, &[size, weight]);
        self.fold(&[line_height, look.bits()]);
        self.color(color);
        let mut pen = rect[0];
        for ch in s.chars() {
            match face::FACE.glyph(ch) {
                Some(g) => {
                    self.glyphs += 1;
                    self.fold(&[g.w, g.h]);
                    self.fold(face::FACE.coverage(g));
                    pen += g.advance;
                }
                // Counted, not skipped silently: a face is a fixed set,
                // and a run full of characters it lacks should be
                // visible as a number rather than as a blank line.
                None => self.missing += 1,
            }
            self.fold(&pen.to_bits().to_le_bytes());
        }
    }
    fn rounded_rect(&mut self, rect: Rect, color: Color, radius: f32) {
        self.r(3, rect, &[radius]);
        self.color(color);
    }
    fn shadow(&mut self, rect: Rect, radius: f32, spread: f32, offset: Option<fulgurite::desc::Point>, color: Color) {
        // M63/T63.6: the offset in the one fold, the drop as a NaN `y`
        // (no offset the style can give is one), so the checksum sees both.
        self.r(4, rect, &[radius, spread]);
        // M63/T63.6: the colour as every method folds one, and the
        // offset where the build can hand one over at all: without
        // `rich-style` (`ops::HONOURS_SHADOW_LOOK`) every shadow arrives
        // with the drop, and folding a `None` cost the paint-only firmware
        // 70 B of `.text` for nothing.
        if fulgurite::ops::HONOURS_SHADOW_LOOK {
            if let Some(o) = offset {
                self.fold(&o.x.to_bits().to_le_bytes());
                self.fold(&o.y.to_bits().to_le_bytes());
            }
        }
        self.color(color);
    }
    fn stroked_rect(&mut self, rect: Rect, color: Color, radius: f32, width: f32) {
        self.r(7, rect, &[radius, width]);
        self.color(color);
    }
    fn push_clip(&mut self, rect: Rect) {
        self.r(5, rect, &[]);
    }
    /// No fill table — M82/T82.3: a firmware has no `Program::fills`, so
    /// `ops::fill` finds nothing and every node paints its flat `bg`.
    fn fills(&self) -> &[fulgurite::style::Fill] {
        &[]
    }
    fn pop_clip(&mut self) {
        self.f32s(6, &[]);
    }
    /// The translation, the paint and the element count — M82/T82.5.
    /// Required, so the firmware's vtable carries a slot for it (D3
    /// accepts the growth); no firmware widget paints a path, so this folds
    /// what reached paint rather than rasterising it.
    ///
    /// **One call to the out-of-line `r`, shaped like `shadow`'s**, the
    /// colours as their bits: the first version folded every field with
    /// inlined `fold`s and linked **956 B** for a method nothing in the
    /// firmware calls; a ten-value `f32s` linked 964 B, unrolled
    /// (`docs/results-embedded.md` M82/T82.5).
    fn path(&mut self, els: &[fulgurite::display::PathEl], xf: fulgurite::display::Affine, paint: fulgurite::display::PathPaint) {
        let bits = |c: Color| f32::from_bits(u32::from_be_bytes([c.0, c.1, c.2, c.3]));
        self.r(8, [xf[4], xf[5], paint.width, els.len() as f32], &[bits(paint.fill), bits(paint.stroke)]);
    }
}

// ---- one frame, over caller-owned storage ------------------------------

/// Lay out and paint one frame into `out`, using only the arrays the
/// caller supplies.
///
/// Both arrays are `&mut [_]` rather than `Vec`: the whole task is that
/// nothing here can reach an allocator. `default_styles_into` (T13.3) is
/// what makes the style array possible — `pass::default_styles` returns a
/// `Vec` and was, until this task, the only way to build one.
pub fn frame(p: &mut Panel, st: &mut [NodeState], sty: &mut [Style], out: &mut Checksum) {
    pass::default_styles_into(&p.ui, sty);
    // `pass::layout` would use `BlockMetrics`, the half-em-per-byte
    // stand-in. The baked face is the real measurer on this target, so
    // the fixture goes through `layout_with` to supply it (T13.7).
    let mut face: BakedFace = face::FACE;
    let mut cx = LayoutCx::new(&mut face);
    pass::layout_with(&mut p.ui, &mut cx, sty, st, VIEW);
    pass::paint(&p.ui, st, out);
}

// ---- wrapper tables (M92/T92.91) ----------------------------------------

/// **The paint-only firmware's tree, with a wrapper in it and under one**
/// — M92/T92.91 (R-g-trait-1; `docs/results-embedded.md`, "Wrapper
/// tables").
///
/// A hand-written wrapper builds its node table and its seed table from
/// its content's, in a generic impl, where an array cannot be sized from
/// the content's `NODE_COUNT`. No firmware held a wrapper, so no gate saw
/// what that costs. `scripts/wrapper_tables.sh` links four trees and
/// holds what each adds to the flash image over the first:
///
/// - [`WrapNone`], the control: [`Ui`] and two bare labels;
/// - [`WrapField`]: those labels in a `ScrollView` and on a `Card`, as
///   fields of a derived struct, whose own table is exact;
/// - [`WrapRootScroll`] and [`WrapRootCard`]: the control *inside* a
///   wrapper that is the tree's root, where the wrapper's own tables are
///   what the passes read.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 6.0)]
pub struct WrapNone {
    pub panel: Ui,
    pub a: Label,
    pub b: Label,
}

/// [`Ui`], one `ScrollView<Label>` and one `Card<Label>`.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 6.0)]
pub struct WrapField {
    pub panel: Ui,
    pub a: fulgurite_widgets::ScrollView<Label>,
    pub b: fulgurite_widgets::Card<Label>,
}

/// The control in a `ScrollView`, as the tree.
pub type WrapRootScroll = fulgurite_widgets::ScrollView<WrapNone>;
/// The control on a `Card`, as the tree.
pub type WrapRootCard = fulgurite_widgets::Card<WrapNone>;

/// **The control, generic in its panel** — M92/T92.98 (R-g-api-2). The
/// same three fields as [`WrapNone`], so `WrapGeneric<Ui>` is the
/// control's tree node for node; what differs is how its tables are
/// built. A generic struct's cannot be exact arrays, so the derive builds
/// them padded and publishes them through `fulgurite::widget::Fitted`.
/// As the tree's root its own tables are what the passes read, which is
/// where padding would show: `scripts/wrapper_tables.sh` holds what this
/// adds over the control.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 6.0)]
pub struct WrapGeneric<P> {
    pub panel: P,
    pub a: Label,
    pub b: Label,
}

/// The control as a generic derived struct, as the tree.
pub type WrapRootGeneric = WrapGeneric<Ui>;

impl Wrapping for WrapRootGeneric {
    fn around(panel: Ui) -> Self {
        WrapGeneric { panel, ..Default::default() }
    }
}

const _: () = assert!(
    WrapRootGeneric::NODE_COUNT == WrapNone::NODE_COUNT,
    "the generic control is no longer the control's tree: scripts/wrapper_tables.sh compares the two"
);

/// A tree `scripts/wrapper_tables.sh` links: built around the firmware's
/// own panel.
pub trait Wrapping: fulgurite::Widget {
    fn around(panel: Ui) -> Self;
}

impl Wrapping for WrapNone {
    fn around(panel: Ui) -> Self {
        WrapNone { panel, ..Default::default() }
    }
}

impl Wrapping for WrapField {
    fn around(panel: Ui) -> Self {
        WrapField { panel, ..Default::default() }
    }
}

impl Wrapping for WrapRootScroll {
    fn around(panel: Ui) -> Self {
        fulgurite_widgets::ScrollView::new(WrapNone::around(panel))
    }
}

impl Wrapping for WrapRootCard {
    fn around(panel: Ui) -> Self {
        fulgurite_widgets::Card::new(WrapNone::around(panel))
    }
}

/// The most nodes any of the four trees has.
pub const WRAP_NODES: usize = WrapField::NODE_COUNT;

/// One table entry of each kind, in bytes on this target: a node's
/// descriptor and its seed. `scripts/wrapper_tables.sh` multiplies it by
/// the entries a wrapper's tables hold.
pub const WRAP_ENTRY_BYTES: usize =
    core::mem::size_of::<fulgurite::NodeDesc>() + core::mem::size_of::<fulgurite::style::Seed>();

/// The entries a root wrapper's tables hold: itself and the control.
pub const WRAP_ROOT_ENTRIES: usize = WrapRootScroll::NODE_COUNT;

// The script quotes both figures, so the target's build holds them.
#[cfg(target_pointer_width = "32")]
const _: () = assert!(
    WRAP_ENTRY_BYTES == 52 && WRAP_ROOT_ENTRIES == 15,
    "a table entry is no longer 52 B on the target, or a root wrapper no longer 15 entries: \
     re-read scripts/wrapper_tables.sh's bound"
);
const _: () = assert!(
    WrapRootCard::NODE_COUNT == WRAP_ROOT_ENTRIES
        && WrapRootScroll::NODE_COUNT <= WRAP_NODES
        && WrapNone::NODE_COUNT + 2 == WRAP_NODES
);

/// One frame of a wrapper tree, cascaded: both of the root's tables are
/// read, its seeds for the defaults and its node table for the rules'
/// selectors, as a styled device's are.
pub fn frame_of<W: Wrapping>(ui: &mut W, st: &mut [NodeState], sty: &mut [Style], out: &mut Checksum) {
    fulgurite::style::cascade_deep_with(ui, SHEET, &fulgurite::style::Palette::LIGHT, &fulgurite::style::Interaction::NONE, sty);
    let mut face: BakedFace = face::FACE;
    let mut cx = LayoutCx::new(&mut face);
    pass::layout_with(ui, &mut cx, sty, st, VIEW);
    pass::paint(ui, st, out);
}

/// [`Device`]'s node count, for the interactive firmwares' arrays.
pub const DEVICE_NODES: usize = DeviceUi::NODE_COUNT;

/// A three-rule sheet — an id, a kind and a class-free `Any` — for the
/// firmwares that cascade (M52/T52.1). Three specificity levels, in
/// ascending order as a [`Stylesheet`] must be; the
/// order is checked in the `const`, at build time (M62/T62.5), so the
/// firmware links no check.
///
/// **Written twice, on purpose** (M61/T61.0, kill rule K1 of
/// `docs/plan-lss.md`): by hand here, and as `sheet.lss` under
/// `cfg(fulgurite_lss_sheet)` below (`FULGURITE_SHEET=lss`; `build.rs` says why it
/// is not a feature). `scripts/check_lss_parity.sh` links the firmwares both
/// ways and requires their `.text` and `.rodata` to be byte-identical.
#[cfg(not(fulgurite_lss_sheet))]
pub const SHEET: fulgurite::Stylesheet<'static> = fulgurite::Stylesheet::new(&[
    fulgurite::Rule::new(
        fulgurite::Selector::Any,
        fulgurite::Patch::new().spacing(5.0),
    ),
    fulgurite::Rule::new(
        fulgurite::Selector::Kind("button"),
        fulgurite::Patch::new().radius(3.0),
    ),
    fulgurite::Rule::new(
        fulgurite::Selector::Id("title"),
        fulgurite::Patch::new().font_size(18.0),
    ),
]);

/// [`SHEET`], authored as `.lss` and parsed while this crate compiles —
/// the other side of K1's comparison (`docs/plan-lss.md` §5).
#[cfg(fulgurite_lss_sheet)]
pub const SHEET: fulgurite::Stylesheet<'static> = fulgurite::Stylesheet::new(fulgurite::include_lss!(Ui, "sheet.lss"));

/// Lay out and paint over styles the caller already has — the cascade's
/// output, which [`frame`] would overwrite with the defaults — laying out
/// only what `changed` says moved (M52/T52.1).
pub fn frame_changed<W: fulgurite::Widget>(
    ui: &mut W,
    st: &mut [NodeState],
    sty: &[Style],
    changed: fulgurite::invalidate::Changed<'_>,
    out: &mut Checksum,
) {
    let mut face: BakedFace = face::FACE;
    let mut cx = LayoutCx::with_changed(&mut face, changed);
    pass::layout_with(ui, &mut cx, sty, st, VIEW);
    pass::paint(ui, st, out);
}

// ---- the frame driver's host parts (M92/T92.30) -------------------------

/// **A host's hooks with nothing in them** — M92/T92.30
/// (`docs/seams-decision.md` §1): what a device with no inbox, no menus
/// and no visibility watch hands [`fulgurite::driver::Driver`]. Every
/// body is empty but two: `sheet` answers [`SHEET`], and `spawn` counts
/// the descriptor nothing answered, since below `std` there is no job to
/// make of it. `S` is the sink its frames go to.
///
/// The second implementation of the hooks, outside the crate that
/// defines them (the `std` host's is the other).
pub struct Quiet<S> {
    /// Descriptors `App::now` declined.
    pub unanswered: u32,
    /// Frames that reached `finished`, skipped ones included.
    pub frames: u32,
    sink: core::marker::PhantomData<S>,
}

impl<S> Default for Quiet<S> {
    fn default() -> Self {
        Quiet { unanswered: 0, frames: 0, sink: core::marker::PhantomData }
    }
}

impl<A: fulgurite::App, I: fulgurite::Invalidation, S: Painter> fulgurite::driver::Hooks<A, I> for Quiet<S> {
    type Sink = S;
    fn app_event(&mut self, _: &mut fulgurite::driver::Cx<'_, A, I>, _: &Event) -> bool {
        false
    }
    fn claimed(&mut self, _: &mut fulgurite::driver::Cx<'_, A, I>, _: &pass::Consumed) -> bool {
        false
    }
    fn unclaimed(&mut self, _: &mut fulgurite::driver::Cx<'_, A, I>, _: &Event) -> bool {
        false
    }
    fn after_dispatch(&mut self, _: &mut fulgurite::driver::Cx<'_, A, I>, _: &mut pass::Consumed) -> bool {
        false
    }
    fn spawn(&mut self, _: &mut fulgurite::driver::Cx<'_, A, I>, _: fulgurite::deferred::Descriptor) {
        self.unanswered += 1;
    }
    fn deferred_in(&mut self, _: &mut fulgurite::driver::Cx<'_, A, I>) -> fulgurite::driver::Applied {
        fulgurite::driver::Applied::default()
    }
    fn after_update(&mut self, _: &mut fulgurite::driver::Cx<'_, A, I>) {}
    fn sheet(&self) -> fulgurite::Stylesheet<'_> {
        SHEET
    }
    fn placed(&mut self, _: &mut fulgurite::driver::Cx<'_, A, I>, _: Rect, _: &mut S) {}
    fn finished(
        &mut self,
        _: &mut fulgurite::driver::Cx<'_, A, I>,
        _: &fulgurite::driver::Frame,
        _: &mut dyn fulgurite::TextMeasure,
        _: &mut S,
    ) {
        self.frames += 1;
    }
    fn stage(&mut self, _: fulgurite::driver::Stage) {}
}

/// The M13 panel in physical pixels: [`VIEW`] at a scale of 1.
pub const SURFACE: (u32, u32) = (320, 240);

/// The interactive firmware's driver: nothing retained, sixteen marks,
/// no overlays (its tree has no popup) and room for eight events.
pub type DeviceDriver = fulgurite::driver::Driver<
    fulgurite::Rebuild,
    fulgurite::Boundaries<16>,
    fulgurite::NoOverlays,
    [fulgurite::Event; 8],
>;

/// What the interactive firmware's session came to, folded by both
/// twins the same way.
fn device_fold(out: &Checksum, dev: &Device, marks: fulgurite::invalidate::Marks, handled: bool, moving: bool) -> u32 {
    (out.hash ^ (out.hash >> 32)) as u32
        ^ dev.clicks
        ^ ((marks.ranges as u32) << 8)
        ^ ((marks.all as u32) << 12)
        ^ ((handled as u32) << 16)
        ^ ((moving as u32) << 17)
}

/// The interactive firmware's input: a press and release on `inc`, a
/// press and release on `field`, which focuses it, and a character.
fn device_script(st: &[NodeState], inc: usize, field: usize) -> [Event; 5] {
    let press = |i| {
        let (x, y) = centre(st, i);
        (
            Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 },
            Event::PointerUp { x, y, button: PointerButton::Left },
        )
    };
    let ((d0, u0), (d1, u1)) = (press(inc), press(field));
    [d0, u0, d1, u1, Event::Text { ch: '7' }]
}

/// **The interactive firmware's session, on the driver** — M92/T92.30.
///
/// Cascade [`SHEET`], a first frame, then a second that presses and
/// releases `inc`, focuses `field` with a press, types a character into
/// it and runs the bound update. Everything between the two `frame` calls is input; the order
/// of every pass is [`fulgurite::driver::Driver`]'s.
/// `src/bin/firmware_twin_driver.rs` links this, and [`device_session_by_hand`]
/// is the same session with the order written out.
pub fn device_session_on_driver(
    dev: &mut Device,
    st: &mut [NodeState],
    sty: &mut [Style],
    out: &mut Checksum,
    inc: usize,
    field: usize,
) -> u32 {
    use fulgurite::driver::Parts;
    let mut drv = DeviceDriver::default();
    let mut input = fulgurite::event::InputState::default();
    let mut hooks: Quiet<Checksum> = Quiet::default();
    let mut face: BakedFace = face::FACE;
    let mut palette = fulgurite::style::Palette::LIGHT;
    fulgurite::style::cascade_deep_with(&mut dev.ui, SHEET, &palette, &fulgurite::style::Interaction::NONE, sty);
    macro_rules! parts {
        () => {
            Parts { app: &mut *dev, styles: &mut *sty, states: &mut *st, input: &mut input, palette: &mut palette, size: SURFACE, scale: 1.0, insets: [0; 4] }
        };
    }
    drv.frame(parts!(), &mut hooks, 0.0, &mut face, out);

    for ev in device_script(st, inc, field) {
        drv.post(ev);
    }
    let f = drv.frame(parts!(), &mut hooks, 16.0, &mut face, out);
    device_fold(out, dev, drv.last_marks(), f.handled, f.animating)
}

/// **The same session with the frame's order written out by hand** —
/// the hand-assembled twin (M92/T92.30): `src/bin/firmware_interactive.rs`'s
/// loop completed so the two do the same work. That one never ticks,
/// sets focus by writing the field and not by a press that publishes
/// it, and paints with no overlay phase to settle, no scale wrapper and
/// no focus ring.
///
/// Step for step what the driver does for this tree and this script,
/// and nothing the script cannot reach: no touch, no wheel and no hover
/// clock, which is what hand assembly is for.
/// `tests/driver.rs` holds its fold equal to [`device_session_on_driver`]'s.
pub fn device_session_by_hand(
    dev: &mut Device,
    st: &mut [NodeState],
    sty: &mut [Style],
    out: &mut Checksum,
    inc: usize,
    field: usize,
) -> u32 {
    use fulgurite::invalidate::{Boundaries, Invalidation};
    use fulgurite::{NoOverlays, Scaled};
    let mut inv: Boundaries<16> = Boundaries::default();
    let mut input = fulgurite::event::InputState::default();
    let palette = fulgurite::style::Palette::LIGHT;
    let table = DeviceUi::SUB_TABLE;
    fulgurite::style::cascade_deep_with(&mut dev.ui, SHEET, &palette, &fulgurite::style::Interaction::NONE, sty);

    // One frame's tail: layout over what is marked, paint through the
    // scale wrapper with the focus ring, clear the marks, settle.
    fn paint_frame(
        dev: &mut Device,
        st: &mut [NodeState],
        sty: &[Style],
        inv: &mut Boundaries<16>,
        input: &mut fulgurite::event::InputState,
        palette: &fulgurite::style::Palette,
        out: &mut Checksum,
    ) -> fulgurite::invalidate::Marks {
        let mut face: BakedFace = face::FACE;
        let mut cx = LayoutCx::with_changed(&mut face, inv.view())
            .with_palette(palette)
            .with_scale(1.0)
            .with_viewport(fulgurite::Point::default(), fulgurite::Size { w: VIEW.max_w, h: VIEW.max_h });
        pass::layout_with(&mut dev.ui, &mut cx, sty, st, VIEW);
        {
            let mut scaled = Scaled::new(out, 1.0);
            pass::paint_overlaid(&dev.ui, st, &mut scaled, &mut NoOverlays);
            fulgurite::driver::paint_focus_ring::<Device>(&dev.ui, input, st, &NoOverlays, palette, &mut scaled);
        }
        let marks = inv.marks();
        inv.clear();
        if pass::overlays_unsettled(input, &NoOverlays) {
            pass::settle_overlays(&*dev, sty, st, input, &NoOverlays);
        }
        marks
    }

    // A fresh `Boundaries` is "everything", so the first frame is whole.
    dev.tick(0.0);
    pass::settle_overlays(&*dev, sty, st, &mut input, &NoOverlays);
    dev.update_marked(&mut |r| inv.mark(r));
    paint_frame(dev, st, sty, &mut inv, &mut input, &palette, out);
    dev.tick(0.0);

    // The second frame. Tick first, and a tick that changed something
    // marks the tree.
    if dev.tick(16.0) {
        inv.mark_all();
    }
    pass::settle_overlays(&*dev, sty, st, &mut input, &NoOverlays);
    let before = (input.hovered, input.pressed, input.focus, input.focus_visible);
    let mut handled = false;
    for ev in device_script(st, inc, field) {
        // Dispatch publishes focus and tells both nodes it moved.
        handled |= pass::dispatch_overlaid(dev, sty, st, &mut input, &NoOverlays, &ev);
    }
    // An unsplit application's handler may have written any widget.
    if handled {
        inv.mark_all();
    }
    let after = (input.hovered, input.pressed, input.focus, input.focus_visible);
    for (was, is) in [(before.0, after.0), (before.1, after.1), (before.2, after.2)] {
        if was != is {
            for n in [was, is].into_iter().flatten() {
                inv.mark(fulgurite::style::subtree_range(table, n as usize));
            }
        }
    }
    if let fulgurite::event::Wrote::Everything = dev.update_marked(&mut |r| inv.mark(r)) {
        inv.mark_all();
    }
    let marks = paint_frame(dev, st, sty, &mut inv, &mut input, &palette, out);
    let moving = dev.tick(0.0);
    device_fold(out, dev, marks, handled, moving)
}

// ---- the driver's gate: one session every step shows in (M92/T92.30) -----

/// What [`Deck`]'s popup holds: one button, so the popup has something
/// focus can move into.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 2.0)]
pub struct DeckMenu {
    #[widget_id("pick")]
    pick: Button<Deck>,
}

/// [`Deck`]'s tree: a bound label, an editable field, a switch, two
/// buttons and a popup. Two focusables outside the popup (`field`,
/// `inc`) and one inside it.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 6.0)]
pub struct DeckUi {
    /// Clicks and timer firings, written by `update`.
    #[widget_id("readout")]
    pub readout: Label<InlineText<24>>,
    #[widget_id("field")]
    pub field: TextInput<InlineText<32>>,
    #[widget_id("switch")]
    switch: Switch<Deck>,
    /// Declared **before** the buttons it is painted after: painted
    /// inline, in tree order, its commands would come before theirs, so
    /// a paint that skips the overlay phase is a different stream.
    #[widget_id("menu")]
    pub menu: Popup<DeckMenu>,
    #[widget_id("inc")]
    inc: Button<Deck>,
    #[widget_id("open")]
    open: Button<Deck>,
}

/// **The application the frame driver's gate runs** — M92/T92.30
/// (`docs/plan-goal-fixes-d06e7bec.md`, T92.30's gate).
///
/// Built so that **every step of the frame's order shows in what is
/// painted**: a switch a press flips, a field a character lands in, a
/// label the bindings write from a click count, the same label written
/// from a timer that fires in the tick, a popup a handler opens and
/// Escape dismisses, and focus that moves into the popup and must come
/// back. An order with a step missing or misplaced paints a different
/// frame, or leaves focus somewhere else, and [`deck_session`]'s callers
/// assert both.
///
/// Hand-written, as [`Clock`] is and for its reason: the derive has no
/// key for `timers`, `outbox` or `now`.
#[derive(Default)]
pub struct Deck {
    pub ui: DeckUi,
    pub clicks: u32,
    /// How many times the timer's message was applied.
    pub ticks: u32,
    /// What the switch shows.
    pub armed: bool,
    pub timers: fulgurite::deferred::Timers<1>,
    pub outbox: fulgurite::deferred::Outbox<4>,
}

impl Deck {
    /// Fill in a default-built application in place: labels, handlers
    /// and the one timer. In place, because a by-value constructor
    /// leaves a second copy of the application on the stack.
    pub fn arm(&mut self) {
        self.ui.inc.label = "+";
        self.ui.inc.on_click = Some(|d: &mut Deck, _: &EventCtx| d.clicks += 1);
        self.ui.open.label = "menu";
        self.ui.open.on_click = Some(|d: &mut Deck, _: &EventCtx| d.ui.menu.open = true);
        self.ui.switch.on_toggle = Some(|d: &mut Deck, _: &EventCtx| d.armed = !d.armed);
        self.ui.menu.content.pick.label = "pick";
        // A dialog: Tab stays inside it. A menu would be dismissed by
        // Tab, and the script's Escape would find nothing to close.
        self.ui.menu.modal = true;
        self.timers.every(KIND_TICK, 0, TICK_MS);
    }
}

impl fulgurite::App for Deck {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self {
        self
    }
    type Tree = DeckUi;
    fn tree(&self) -> &DeckUi {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut DeckUi {
        &mut self.ui
    }
    type Msg = ClockMsg;
    fn apply(d: &mut Self, m: ClockMsg) -> bool {
        match m {
            ClockMsg::Tick => d.ticks += 1,
        }
        true
    }
    fn timers(&mut self) -> Option<&mut fulgurite::deferred::AnyTimers> {
        Some(&mut self.timers)
    }
    fn outbox(&mut self) -> Option<&mut fulgurite::deferred::AnyOutbox> {
        Some(&mut self.outbox)
    }
    fn now(d: fulgurite::deferred::Descriptor) -> Option<ClockMsg> {
        (d.kind == KIND_TICK).then_some(ClockMsg::Tick)
    }
    fn update(&mut self) -> bool {
        let wrote = fulgurite::bind::format_into(
            &mut self.ui.readout,
            format_args!("{} clicks {} ticks", self.clicks, self.ticks),
        );
        let flipped = self.ui.switch.on != self.armed;
        self.ui.switch.on = self.armed;
        wrote | flipped
    }
}

/// [`DeckUi`]'s node count.
pub const DECK_NODES: usize = DeckUi::NODE_COUNT;

/// How many steps [`deck_step`] has.
pub const DECK_STEPS: usize = 8;

/// **The gate's script, one step at a time**: the milliseconds that
/// passed and the input that arrived before frame `k`, or `None` past
/// the last. The presses are aimed at where the last frame put each
/// node, which is why this takes the state array.
///
/// | step | input | what must show |
/// |---|---|---|
/// | 0 | none | the first frame |
/// | 1 | press and release on the switch | the switch flips (dispatch, then `update`) |
/// | 2 | press and release on the field, then `q` | the field holds `q` |
/// | 3 | press and release on `inc` | the label reads one click (the bindings) |
/// | 4 | 120 ms | the label reads one tick (the tick, the outbox drain, `App::now`) |
/// | 5 | press and release on `open` | the popup is painted (the overlay phase) |
/// | 6 | Tab | focus moves inside the popup, and the ring is drawn |
/// | 7 | Escape | the popup is gone and focus is back on `open` (the settle) |
///
/// A data table and not a loop, so two hosts can be handed the same
/// input: the fixture's driver here, and the `std` host in
/// `fixtures/driver-gate`.
pub fn deck_step(k: usize, st: &[NodeState]) -> Option<(f32, [Option<Event>; 3])> {
    use fulgurite::Key;
    let wid = |w: &str| fulgurite::style::index_of_wid(DeckUi::SUB_TABLE, w).unwrap_or(0);
    let press = |w: &str| {
        let (x, y) = centre(st, wid(w));
        (
            Some(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 }),
            Some(Event::PointerUp { x, y, button: PointerButton::Left }),
        )
    };
    let key = |key| Some(Event::Key { key, down: true });
    Some(match k {
        0 => (0.0, [None, None, None]),
        1 => {
            let (d, u) = press("switch");
            (0.0, [d, u, None])
        }
        2 => {
            let (d, u) = press("field");
            (0.0, [d, u, Some(Event::Text { ch: 'q' })])
        }
        3 => {
            let (d, u) = press("inc");
            (0.0, [d, u, None])
        }
        4 => (TICK_MS, [None, None, None]),
        5 => {
            let (d, u) = press("open");
            (0.0, [d, u, None])
        }
        6 => (0.0, [key(Key::Tab), None, None]),
        7 => (0.0, [key(Key::Escape), None, None]),
        _ => return None,
    })
}

/// The gate's driver: the stream folded per frame
/// ([`fulgurite::driver::Digest`]), sixteen marks, four overlays and
/// room for eight events.
pub type DeckDriver = fulgurite::driver::Driver<
    fulgurite::driver::Digest,
    fulgurite::Boundaries<16>,
    fulgurite::Overlays<4>,
    [fulgurite::Event; 8],
>;

/// One step of [`deck_session`], as its last frame left it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeckStep {
    /// The stream of the step's last painted frame, folded.
    pub fold: u64,
    /// How many commands that frame had.
    pub commands: u32,
    /// Where focus was when the step's frames were done.
    pub focus: Option<u32>,
    /// The stream of the **echo**: one more frame with everything marked
    /// and no input. Equal to `fold` when the step's frame showed
    /// everything the step changed; different when something was a frame
    /// late.
    pub echo: u64,
}

/// What [`deck_session`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeckRun {
    /// Frames the driver ran: one per step, plus each one it asked for.
    /// The echoes are not counted.
    pub frames: u32,
    /// Of those, frames the idle skip took.
    pub skipped: u32,
    /// Commands observed, over every painted frame.
    pub commands: u32,
    /// Events posted.
    pub events: u32,
    /// Frames that reported an event handled.
    pub handled_frames: u32,
    /// Steps that carried input.
    pub input_steps: u32,
    /// Each step's last painted frame, folded in order.
    pub fold: u64,
    /// Steps whose stream differed from the step before.
    pub changed_steps: u32,
    /// Steps whose echo painted something else: a change that reached
    /// the screen a frame late.
    pub late_steps: u32,
    /// Where focus was after the last step.
    pub focus: Option<u32>,
    /// Descriptors nothing answered.
    pub unanswered: u32,
}

impl core::fmt::Display for DeckRun {
    /// The line `fwq` prints under qemu and the host binary prints on
    /// the host, which `scripts/check_stack.sh` compares whole.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "driver: session fold {:#018x}, frames {}, commands {}, handled {} of {} (bound {})",
            self.fold, self.frames, self.commands, self.handled_frames, self.input_steps, self.input_steps
        )
    }
}

/// **What the session must show, checked in one place**: the first claim
/// that does not hold, by name, or `None`. `steps` is every
/// [`DeckStep`] in order. The setup first, so a session in which nothing
/// happened is not read as a pass; then one claim per step of the
/// frame's order the script makes visible.
///
/// Three faults in `fulgurite::driver` each fail a different claim:
/// `update` run before dispatch fails the "a frame late" one (3 steps
/// late), a skipped tick the timer's (0 firings for 1), and a skipped
/// overlay settle the popup's focus.
pub fn deck_fault(run: &DeckRun, steps: &[DeckStep], deck: &Deck) -> Option<&'static str> {
    let wid = |w: &str| fulgurite::style::index_of_wid(DeckUi::SUB_TABLE, w).map(|i| i as u32);
    if steps.len() != DECK_STEPS {
        return Some("setup: the session did not run every step");
    }
    if run.handled_frames != run.input_steps {
        return Some("setup: a step's input was not handled");
    }
    if run.unanswered != 0 {
        return Some("setup: a descriptor went unanswered");
    }
    if !deck.armed {
        return Some("setup: the press did not flip the switch");
    }
    if deck.ui.field.as_str() != "q" {
        return Some("setup: the character was not typed into the field");
    }
    if deck.clicks != 1 {
        return Some("setup: the press on `inc` did not land");
    }
    // The tick: one firing in 120 ms, and its drain.
    if deck.ticks != 1 {
        return Some("the 120 ms timer did not fire once in 120 ms: the tick did not run, or its drain did not");
    }
    if run.changed_steps as usize != DECK_STEPS {
        return Some("a step painted the stream of the step before it");
    }
    // Dispatch, the drains and the tick all before `update`, and
    // `update` before layout: the frame that takes a change shows it, so
    // a frame with no input paints the same stream again.
    if run.late_steps != 0 {
        return Some("a step painted something else on a frame with no input: a change reached the screen a frame late");
    }
    // The overlay phase, and the settle on both sides of it.
    if steps[5].commands <= steps[4].commands {
        return Some("the popup added no commands when it opened");
    }
    if steps[5].focus != wid("pick") {
        return Some("the popup opened and focus did not move into it: the overlay settle was skipped");
    }
    if deck.ui.menu.open {
        return Some("Escape did not close the popup");
    }
    if steps[7].commands + 2 != steps[6].commands {
        return Some("the popup's two commands are still painted after Escape");
    }
    if steps[7].focus != wid("open") {
        return Some("focus is not back on `open` after the popup closed");
    }
    None
}

/// [`deck_session`] on an application built in place, with its arrays:
/// what `fwq` runs on the device and the host binary on the host. The
/// second answer is [`deck_fault`]'s.
pub fn deck_run() -> (DeckRun, Option<&'static str>) {
    let mut deck = Deck::default();
    deck.arm();
    let mut st = [NodeState::default(); DECK_NODES];
    let mut sty = [Style::default(); DECK_NODES];
    let mut out = Checksum::default();
    let mut steps = [DeckStep::default(); DECK_STEPS];
    let mut n = 0;
    let run = deck_session(&mut deck, &mut st, &mut sty, &mut out, &mut |k, step| {
        if let Some(slot) = steps.get_mut(k) {
            *slot = step;
            n += 1;
        }
    });
    let fault = deck_fault(&run, &steps[..n], &deck);
    (run, fault)
}

/// **The gate's session, through the driver with this fixture's host
/// parts** — M92/T92.30: [`Quiet`] hooks, the baked face, a
/// [`Checksum`] sink, no allocator. Runs every [`deck_step`], and after
/// each step every further frame the driver asks for
/// ([`fulgurite::driver::Driver::more`]: focus owed to a popup that
/// opened, an overlay that settled), then the step's echo. `each` is
/// told every step: its index and its [`DeckStep`].
///
/// Called by `tests/driver.rs`, by `fwq` under qemu and by the host
/// binary, whose folds `scripts/check_stack.sh` holds equal.
pub fn deck_session(
    deck: &mut Deck,
    st: &mut [NodeState],
    sty: &mut [Style],
    out: &mut Checksum,
    each: &mut dyn FnMut(usize, DeckStep),
) -> DeckRun {
    use fulgurite::driver::Parts;
    let mut drv = DeckDriver::default();
    let mut input = fulgurite::event::InputState::default();
    let mut hooks: Quiet<Checksum> = Quiet::default();
    let mut face: BakedFace = face::FACE;
    let mut palette = fulgurite::style::Palette::LIGHT;
    fulgurite::style::cascade_deep_with(&mut deck.ui, SHEET, &palette, &fulgurite::style::Interaction::NONE, sty);
    let mut run = DeckRun::default();
    let mut last = 0u64;
    let mut k = 0;
    while let Some((dt, events)) = deck_step(k, st) {
        let posted = events.iter().flatten().count() as u32;
        for ev in events.into_iter().flatten() {
            drv.post(ev);
        }
        run.events += posted;
        run.input_steps += (posted > 0) as u32;
        let mut dt = dt;
        let mut handled = false;
        // The step's frame, then every frame the driver asks for.
        for _ in 0..4 {
            let f = drv.frame(
                Parts {
                    app: &mut *deck,
                    styles: &mut *sty,
                    states: &mut *st,
                    input: &mut input,
                    palette: &mut palette,
                    size: SURFACE,
                    scale: 1.0,
                    insets: [0; 4],
                },
                &mut hooks,
                dt,
                &mut face,
                out,
            );
            dt = 0.0;
            run.frames += 1;
            run.skipped += f.skipped as u32;
            handled |= f.handled;
            if !f.skipped {
                run.commands += drv.retain.last().1;
            }
            if !f.more {
                break;
            }
        }
        run.handled_frames += handled as u32;
        let (fold, cmds) = drv.retain.last();
        let focus = input.focus;
        // The echo: everything marked, no input, no time. A frame that
        // was final paints the same stream again.
        drv.invalidate_all();
        drv.frame(
            Parts {
                app: &mut *deck,
                styles: &mut *sty,
                states: &mut *st,
                input: &mut input,
                palette: &mut palette,
                size: SURFACE,
                scale: 1.0,
                insets: [0; 4],
            },
            &mut hooks,
            0.0,
            &mut face,
            out,
        );
        let echo = drv.retain.last().0;
        run.late_steps += (echo != fold) as u32;
        each(k, DeckStep { fold, commands: cmds, focus, echo });
        run.changed_steps += (fold != last) as u32;
        last = fold;
        run.fold = (run.fold ^ fold).wrapping_mul(0x0100_0000_01b3);
        k += 1;
    }
    run.focus = input.focus;
    run.unanswered = hooks.unanswered;
    run
}

/// The centre of node `i`'s laid-out box: where a press lands on it.
pub fn centre(st: &[NodeState], i: usize) -> (f32, f32) {
    let r = fulgurite::ops::rect_of(&st[i]);
    ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5)
}

/// Target-measured type sizes — `docs/plan-embedded.md` T13.9.
///
/// These are `const` on the **target**, not the host: `NodeDesc` holds
/// two pointers, so it is smaller on 32-bit, and carrying a host figure
/// over would be exactly the mistake `docs/results-embedded.md` records
/// having made once already.
///
/// They are asserted, not merely computed. A `const` assertion fails the
/// `thumbv7em-none-eabihf` build if a field is added to `NodeState`, which
/// is how the RAM budget in `docs/results-embedded.md` stays true rather than
/// becoming a number someone measured in 2026 — the same drift that doc
/// exists to record.
pub mod sizes {
    use core::mem::size_of;
    use fulgurite::{NodeDesc, NodeState, Style};

    pub const NODE_STATE: usize = size_of::<NodeState>();
    pub const STYLE: usize = size_of::<Style>();
    pub const NODE_DESC: usize = size_of::<NodeDesc>();
    pub const UI: usize = size_of::<super::Ui>();
    pub const PANEL: usize = size_of::<super::Panel>();

    /// State + style per node, which is what a tree costs before its
    /// widget structs. `NodeDesc` is `const` data in flash, not RAM.
    pub const PER_NODE_RAM: usize = NODE_STATE + STYLE;

    // Measured on `thumbv7em-none-eabihf`, 2026-09-05, and asserted so
    // the build fails rather than the budget silently drifting — which
    // is exactly what happened to this figure once already
    // (`docs/results-embedded.md`, the 72/64 correction). `NodeDesc` is
    // 32 B here against 48 on the host: it holds two pointers.
    // **84 since M27/T27.1.** The border has to reach `paint`, which has
    // no `&[Style]`, so it travels through `NodeState` the way `bg` and
    // `radius` do — and this struct's tail was full too: three `bool`s
    // and `focus_ring` in one 4-byte slot. So the border costs eight
    // bytes here as well as eight in `Style`.
    //
    // **88 since M86/T86.1** — `paint_mix`, the level a running
    // transition writes for `ops::shaded`. M82 had taken the last spare
    // byte (84/84), so it grew the struct by four. A `u32` and not a
    // `u16`, so the four bytes carry no padding: with two, this fixture's
    // `[NodeState::default(); N]` stopped clearing in one call (+142 B).
    // The firmware never writes it and does not enable `transitions`, but
    // the field is unconditional so every build sizes the same
    // (`docs/results-transitions.md` K86d, `docs/results-embedded.md`).
    //
    // **96 since M63/T63.6** — the shadow's colour and offset, copied for
    // paint as `Style`'s are (`docs/plan-style-capabilities.md` T63.6):
    // 94 of 96 used, under §8.6 Q2's 96 B; 95 since M63/T63.3's
    // `text_align` byte, which took one of the two left.
    const _: () = assert!(NODE_STATE == 96, "NodeState grew; re-budget docs/results-embedded.md");
    // **80, not 72, since M27/T27.1** — `Style` gained `border_width: u8`
    // and `border_color: Color`. It had *no* spare tail padding: `align`,
    // `focus_ring`, `cursor` and `visible` fill one 4-byte slot exactly,
    // so even the lone `u8` cost four. Re-budgeted with a measurement
    // rather than by editing the number: `docs/results-embedded.md`.
    //
    // **84 since M82/T82.3** — `Style` gained `background_fill: u8`, the
    // fill table index. M80 had taken both spare tail bytes
    // (`line_height`, `overflow`), so the lone byte cost a 4-byte slot:
    // 81 of 84 bytes used (`tests/cursor.rs` prints the used-bytes
    // mirror). `docs/plan-iced-roadmap.md` §2.1 budgeted it;
    // `docs/results-embedded.md` M82/T82.3 records it. `NodeState`'s copy
    // took its last spare byte and did not grow (84/84).
    //
    // **96 since M63/T63.1** — `Style::limits`, the four size limits as
    // whole-px `u16`s, the aspect ratio as two bytes and a one-byte mask of
    // which are present (12 B with its pad), under K63.1's 108 B
    // (`docs/plan-style-capabilities.md` T63.1). 94 of the 96 are used.
    //
    // **100 since M63/T63.2** — `Style::margin`, four whole-px `u8`s
    // (`docs/plan-style-capabilities.md` T63.2). 98 of the 100 are used.
    // The firmware stores a margin and applies none (`rich-style` is off).
    //
    // **104 since M63/T63.6** — `Style::shadow_color` and
    // `Style::shadow_offset` (6 B; `docs/plan-style-capabilities.md`
    // T63.6). All 104 are used.
    //
    // **M63/T63.3's alignment is not stored on the firmware**
    // (`style::TextFlow`, `ops::HONOURS_TEXT_ALIGN`): a byte of its own grew
    // `Style` to 108 and the paint-only firmware past K63.2's 1%
    // (`docs/plan-style-capabilities.md` T63.3), so the target's `Style` is
    // still 104 B. A host build of this fixture, whose `fulgurite` has
    // `rich-style` by feature unification, keeps the byte: 108 there.
    const STYLE_HERE: usize = if fulgurite::ops::HONOURS_TEXT_ALIGN { 108 } else { 104 };
    const _: () = assert!(STYLE == STYLE_HERE, "Style grew; re-budget docs/results-embedded.md");
    // **200 since M63/T63.6** (104 + 96) on the target: 19.5 KB per 100
    // nodes against 24 KB (204 with `rich-style`). It was 188 at T63.2, 184
    // at T63.1, and 172 since M86/T86.1 (84 + 88).
    const _: () = assert!(PER_NODE_RAM == STYLE_HERE + 96, "per-node RAM changed");
    // 32 on a 32-bit target, 48 on a 64-bit host: this one is
    // deliberately checked only where the budget applies.
    #[cfg(target_pointer_width = "32")]
    const _: () = assert!(NODE_DESC == 32, "NodeDesc changed on the target");
    // **The third resident array**, asserted — M25/T25.1. The per-node
    // budget is state + style + widget struct (`docs/results-embedded.md`),
    // and `PER_NODE_RAM` above counts only the first two. A change that
    // moves bytes out of `Style` and onto widgets — M25's — shrinks
    // `PER_NODE_RAM` whatever it costs, so the struct term has to be held
    // too or the saving cannot be told from a transfer. 1,104 B for 11
    // nodes, measured on the target 2026-09-15; a `const` panic cannot
    // print a value, so the expected one is in the message.
    //
    // **Re-budgeted 1,152 -> 1,168 on 2026-09-20** (M26/T26.17 finding
    // 12): `MeasureKey` gained the display scale, because the measurer's
    // answer depends on it and the memo did not key on it — a stale box
    // after an ordinary monitor-to-monitor drag. Four bytes on each of
    // the four memo-holding widgets in this eleven-node tree, attributed
    // by removing the field and watching the number return to 1,152.
    // `docs/results-embedded.md` carries the argument for paying it.
    //
    // **Re-budgeted 1,168 -> 1,176 on 2026-09-26** (M45/T45.2): the key
    // gained the measurer's generation, so one stack's box is not served
    // to another's frame. Attributed the same way: without the field, 1,168.
    // `docs/results-embedded.md` has the argument.
    //
    // **Re-budgeted 1,176 -> 1,192 on 2026-09-29** (the M56 merge): all
    // sixteen bytes are `TextInput`'s (932 -> 948), the fields M57 gave it
    // -- `read_only`, `submitted`, `presses`, `placeholder_w`. The branch
    // asserted 1,168 and never checked it here: its thumb build did not
    // compile. `docs/results-embedded.md` has the measurement.
    //
    // **Re-budgeted 1,192 -> 1,216 on 2026-10-04** (M80/T80.2): the key
    // gained `flow`, the line height, so a restyle that changes only the
    // pitch is not served the old box. Four bytes of key on each of the
    // four memo-holding widgets, which alignment makes 24: the title
    // `Label`'s `Measured` +4, the field `TextInput`'s shaped key +4, and
    // each `Button`'s `FoldedText` +8 (its `u64` fold rounds the tuple up
    // to eight). Attributed by removing the field: 1,192 again.
    // `docs/results-embedded.md` M80/T80.2.
    //
    // **Unchanged at 1,216 by M80/T80.3** in the leaf tier: `Label.fit`
    // (+8 B, which made this 1,224 on the first build) is compiled out of
    // it with the cut itself, K80b's fallback. The `alloc-tier` record
    // build keeps the cut, so there the title `Label` is 8 B larger and the
    // tree **1,224** (`docs/results-embedded.md` M80/T80.3).
    //
    // **Back to 1,216 (alloc tier 1,224) the same day** (M92/T92.96,
    // R-g-close-49): `TextInput`'s kind, briefly a `&'static str` that made
    // this 1,224 (`docs/results-embedded.md`, "`Ui` re-budgeted"), is a
    // zero-sized type parameter (`InputKind`) now, so it costs no byte.
    //
    // **Re-budgeted 1,216 -> 1,184 (alloc tier 1,224 -> 1,192) on
    // 2026-11-21** (M92/T92.60): `MeasureKey` holds a wrap width and a
    // height in place of the four limits, 36 -> 28 B, on each of the four
    // memo-holding widgets (`docs/results-embedded.md`, "`Ui` re-budgeted").
    //
    // **The alloc tier re-budgeted 1,192 -> 1,448 on 2026-11-21**
    // (M92/T92.70, R-g-mem-10): a cluster's line index is a `u32` where
    // the core has `alloc`, so `Cluster` is 16 B there, and the field's 64
    // inline clusters are 256 B more. The leaf tier keeps the `u16`, and
    // 1,184 (`docs/results-embedded.md`, "M92 group 8's firmware cost").
    //
    // **The alloc tier re-budgeted 1,448 -> 1,456 on 2026-12-21**
    // (M104/T104.8, #12): a `TextInput` holds its mask behind one boxed
    // pointer where there is an allocator, so a field never masked pays
    // the pointer and its padding (unboxed, the same fields made this
    // 1,480; `docs/results-embedded.md`, "A masked `TextInput`'s RAM").
    #[cfg(all(target_pointer_width = "32", not(feature = "alloc-tier")))]
    const _: () = assert!(UI == 1184, "Ui is no longer 1184 B on the target; re-budget docs/results-frame-and-types.md");
    #[cfg(all(target_pointer_width = "32", feature = "alloc-tier"))]
    const _: () = assert!(UI == 1456, "the alloc-tier Ui is no longer 1456 B on the target; re-budget docs/results-embedded.md");

    // **A model of the tree's levels, not the stack budget's measurement**
    // — M52/T52.6, per derived type since M98/T98.24.
    //
    // `docs/results-embedded.md` has budgeted 4 KB of stack since T13.9.
    // This asserts the *model* `tree_stack_bytes` against it at compile
    // time, so a tree that got deeper or wider fails the build. It cannot
    // see a widget whose own frame grew — a 4 KB local in
    // `TextInput::layout` leaves the consts, and so this, unchanged
    // (R11-F3) — which is what
    // `just stack` is for: `src/bin/fwq.rs` runs under qemu and measures
    // the real stack of a frame, a keystroke and a bound update, on the
    // gated profile (`size`, `scripts/lib/firmware.sh`), against the same
    // 4 KB.
    //
    // Against the tree's *actual* levels, not `MAX_DEPTH` — those are
    // different numbers and conflating them was the bug this closed on
    // 2026-09-07. `MAX_DEPTH` is 64 and would want ~20 KB, which is why
    // it is a runaway-recursion backstop and not this.
    // **The RAM row, structs included, on a 100-node tree** — M95/T95.29
    // (R-h-embedded-1, D3). `PER_NODE_RAM` counts a node's state and
    // style; the widget structs are the tree's own size, which `UI` holds
    // for the eleven-node screen and nothing held against the budget. The
    // row is "24 KB for a 100-node tree", so a real tree of a hundred
    // nodes is what it is judged on: [`super::FormUi`]. Asserted on the
    // 32-bit target, where the budget applies (a host's pointers are
    // wider); `fwq` prints the figure beside the bound under qemu, and
    // `just stack` judges that line too, since a `const` panic cannot
    // print a value.
    pub const FORM_UI: usize = size_of::<super::FormUi>();
    pub const FORM_NODES: usize = <super::FormUi as fulgurite::Widget>::NODE_COUNT;
    /// The bytes a 100-node tree holds resident: its structs, and each
    /// node's state and style.
    pub const RAM_100: usize = FORM_UI + FORM_NODES * PER_NODE_RAM;
    /// The row: 24 KB for a 100-node tree (`docs/results-embedded.md`).
    pub const RAM_BUDGET: usize = 24 * 1024;
    const _: () = assert!(FORM_NODES == 100, "the RAM row's tree is not 100 nodes");
    #[cfg(target_pointer_width = "32")]
    const _: () = assert!(
        RAM_100 <= RAM_BUDGET,
        "a 100-node tree, structs included, is over docs/results-embedded.md's 24 KB RAM row"
    );

    pub const STACK: usize = fulgurite::tree_stack_bytes::<super::Ui>();
    const _: () = assert!(
        STACK <= 4096,
        "the tree is deeper than docs/results-embedded.md's 4 KB stack budget allows by the model (a depth backstop; `just stack` measures)"
    );
}


// ---- pixels: the device canvas (M92/T92.41) ------------------------------

/// Rows in [`band_run`]'s line buffer: 8 of the panel's 240, so a frame
/// is thirty bands and the buffer is 5,120 B of RGB565.
pub const BAND_ROWS: u32 = 8;

/// The page [`band_run`] clears each band to.
pub const BAND_PAGE: Color = Color(255, 255, 255, 255);

/// What [`band_run`] drew.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BandRun {
    /// FNV-1a over every pixel sent, in the order a panel would get them.
    pub fold: u64,
    pub bands: u32,
    /// Rows in a band: the line buffer's.
    pub rows: u32,
    /// Pixels sent: every band's, whole.
    pub px: u32,
    /// Pixels that are not the page's colour.
    pub inked: u32,
    /// How many of them only the labels inked: `inked` less what the
    /// same frame inks with no text painter (M92/T92.42). A label over a
    /// control's own fill is not in it, so it is a floor.
    pub text: u32,
    /// Commands the canvas does not carry in this build, in one walk.
    pub uncarried: u32,
}

impl core::fmt::Display for BandRun {
    /// The line `fwq` prints under qemu and the host binary prints on
    /// the host, which `scripts/check_stack.sh` compares whole.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "band: frame fold {:#018x}, {} bands of {} rows, {} px sent, {} inked, {} of them text, {} uncarried",
            self.fold, self.bands, self.rows, self.px, self.inked, self.text, self.uncarried
        )
    }
}

/// One band of an already laid-out tree, painted into `line` and folded
/// into `run`: rows `y0..` of the panel, as many as `line` holds.
///
/// **Text is the baked face's** (M92/T92.42): `Band::baked` places each
/// run with the face's own placer and blends it from the face's coverage,
/// with no buffer between. `labels` false paints the same band with no
/// text painter, which is how [`band_frame`] counts what the labels
/// inked.
pub fn band_walk<W: fulgurite::Widget>(
    ui: &W,
    st: &[NodeState],
    line: &mut [fulgurite_device::Rgb565],
    y0: u32,
    labels: bool,
    run: &mut BandRun,
) {
    use fulgurite_device::{Band, NoText, Pixel, Rgb565};
    let mut none = NoText;
    let mut band =
        if labels { Band::baked(line, SURFACE.0, y0, face::FACE) } else { Band::new(line, SURFACE.0, y0, &mut none) };
    band.clear(BAND_PAGE);
    pass::paint(ui, st, &mut band);
    run.uncarried = run.uncarried.max(band.uncarried());
    run.bands += 1;
    let page = Rgb565::from_rgb(BAND_PAGE.0, BAND_PAGE.1, BAND_PAGE.2);
    for p in line.iter() {
        for b in p.0.to_le_bytes() {
            run.fold = (run.fold ^ b as u64).wrapping_mul(0x0000_0100_0000_01B3);
        }
        run.px += 1;
        run.inked += u32::from(*p != page);
    }
}

/// **The interactive tree, as pixels a panel would be sent** —
/// M92/T92.41: laid out once, then painted through
/// `fulgurite_device::Band` into an 8-row line buffer of RGB565, thirty
/// times, top to bottom. No framebuffer, no list, no allocator. Its
/// labels are drawn from the baked face (M92/T92.42).
///
/// Called by `tests/band.rs`, by the host binary and by `fwq` under
/// qemu. The canvas takes the core's own square root on a host as on the
/// device, so the two folds are equal, and `scripts/check_stack.sh` holds
/// them so.
pub fn band_run() -> BandRun {
    let mut line = [fulgurite_device::Rgb565(0); (SURFACE.0 * BAND_ROWS) as usize];
    band_frame(&mut line)
}

/// [`band_run`] over a line buffer of the caller's: as many whole rows a
/// band as `line` holds. A host test lends the whole panel, which is one
/// band, to hold thirty against.
pub fn band_frame(line: &mut [fulgurite_device::Rgb565]) -> BandRun {
    // Filled in place, as `Device::new` fills it: a by-value constructor
    // leaves a second copy of the application on the stack.
    let mut dev = Device::default();
    dev.ui.title.set("embedded");
    dev.ui.badge.w = 24.0;
    dev.ui.badge.h = 8.0;
    dev.ui.controls.dec.label = "-";
    dev.ui.controls.inc.label = "+";
    let mut st = [NodeState::default(); DEVICE_NODES];
    let mut sty = [Style::default(); DEVICE_NODES];
    pass::default_styles_into(&dev.ui, &mut sty);
    let mut face: BakedFace = face::FACE;
    let mut cx = LayoutCx::new(&mut face);
    pass::layout_with(&mut dev.ui, &mut cx, &sty, &mut st, VIEW);
    let rows = (line.len() as u32 / SURFACE.0).max(1);
    // The frame with no labels first, for its count alone; then the
    // frame, whose fold and pixels are the ones reported.
    let mut shapes = BandRun::default();
    let mut run = BandRun { fold: 0xCBF2_9CE4_8422_2325, rows, ..BandRun::default() };
    for (labels, into) in [(false, &mut shapes), (true, &mut run)] {
        let mut y0 = 0;
        while y0 < SURFACE.1 {
            band_walk(&dev.ui, &st, line, y0, labels, into);
            y0 += rows;
        }
    }
    run.text = run.inked.saturating_sub(shapes.inked);
    run
}

// ---- partial update on the device (M92/T92.43) ---------------------------

/// **A painter that draws nothing and counts what reached it** — the
/// first of a partial update's two walks (M92/T92.43, R-g-emb-4).
///
/// Damage is known only when [`fulgurite::Retention::finish`] closes a
/// frame, and `pass::paint` takes no region, so a host with no
/// framebuffer walks its tree twice: once through
/// `Scaled(Recording(Unseen, retain))`, which tells retention what
/// changed and sends nothing, and once per band of the damage, clipped
/// to it. Every command [`fulgurite::Recording`] observes reaches this
/// painter, so [`Unseen::cmds`] is the frame's length in retention's
/// slots: what `Streaming<N>`'s `N` has to hold.
///
/// It answers the empty fill table a [`fulgurite_device::Band`] answers,
/// so the two walks paint the same stream.
#[derive(Default)]
pub struct Unseen {
    pub cmds: u32,
}

impl Painter for Unseen {
    fn rect(&mut self, _: Rect, _: Color) {
        self.cmds += 1;
    }
    fn text_run(&mut self, _: Rect, _: &str, _: f32, _: f32, _: u8, _: fulgurite::style::TextLook, _: Color) {
        self.cmds += 1;
    }
    fn rounded_rect(&mut self, _: Rect, _: Color, _: f32) {
        self.cmds += 1;
    }
    fn shadow(&mut self, _: Rect, _: f32, _: f32, _: Option<fulgurite::desc::Point>, _: Color) {
        self.cmds += 1;
    }
    fn stroked_rect(&mut self, _: Rect, _: Color, _: f32, _: f32) {
        self.cmds += 1;
    }
    fn line(&mut self, _: fulgurite::desc::Point, _: fulgurite::desc::Point, _: f32, _: Color) {
        self.cmds += 1;
    }
    fn gradient(&mut self, _: Rect, _: fulgurite::display::Stops, _: fulgurite::display::GradShape, _: f32) {
        self.cmds += 1;
    }
    fn image(&mut self, _: Rect, _: fulgurite::display::ImageId, _: Color, _: u32) {
        self.cmds += 1;
    }
    fn glass(&mut self, _: Rect, _: f32, _: fulgurite::display::Material) {
        self.cmds += 1;
    }
    fn push_clip(&mut self, _: Rect) {
        self.cmds += 1;
    }
    fn pop_clip(&mut self) {
        self.cmds += 1;
    }
    fn fills(&self) -> &[fulgurite::style::Fill] {
        &[]
    }
    fn path(&mut self, _: &[fulgurite::display::PathEl], _: fulgurite::display::Affine, _: fulgurite::display::PathPaint) {
        self.cmds += 1;
    }
}

/// Retention's slots for [`Partial`]: the busiest frame of
/// [`partial_run`]'s session, the focused field's, which
/// `tests/partial.rs` holds this to. `Streaming` answers a frame longer
/// than its slots with `Damage::All`, so the number is sized to the
/// busiest frame and not the typical one.
pub const PARTIAL_SLOTS: usize = 18;

/// The retention a partial update keeps: one `(hash, ink)` per command,
/// in a fixed array.
pub type PartialRetain = fulgurite::Streaming<PARTIAL_SLOTS>;

/// The scale both walks paint under. The panel's pixels are the tree's
/// logical ones, and `Scaled` is still the wrapper between the tree and
/// both sinks, because it is where edges are snapped to whole pixels and
/// where a desktop host's stream is taken (`docs/seams-decision.md` §2):
/// a device that skipped it would compare a different stream.
pub const PARTIAL_SCALE: f32 = 1.0;

/// What one partial update did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sent {
    /// 0 nothing changed, 1 regions, 2 everything.
    pub damage: u8,
    /// Regions of the damage that meet the panel.
    pub regions: u32,
    /// Band walks: one per line buffer of each region's rows.
    pub bands: u32,
    /// Pixels sent to the panel: each band's area, cut to its region.
    pub px: u32,
    /// Commands in the frame: retention's slots it used.
    pub cmds: u32,
}

impl Sent {
    fn kind(&self) -> &'static str {
        match self.damage {
            0 => "none",
            1 => "regions",
            _ => "all",
        }
    }
}

/// **The interactive tree, updated in part on a panel with no
/// framebuffer** — M92/T92.43 (R-g-emb-4, R-g-close-16).
///
/// [`Device`]: the paint-only firmware's tree plus one bound label, whose
/// field is the caret. Laid out by the baked face, painted under the
/// scale wrapper, observed by `Streaming` through `Recording`, and drawn
/// into a line buffer by `fulgurite_device::Band`, only where the frame
/// changed. Filled in place ([`Partial::start`]) rather than built by
/// value: a by-value constructor leaves a second copy on the stack, which
/// inverts what `fwq` measures.
pub struct Partial {
    pub dev: Device,
    pub st: [NodeState; DEVICE_NODES],
    pub sty: [Style; DEVICE_NODES],
    pub input: fulgurite::event::InputState,
    pub inv: fulgurite::invalidate::Boundaries<16>,
    pub retain: PartialRetain,
}

impl Default for Partial {
    fn default() -> Self {
        Partial {
            dev: Device::default(),
            st: [NodeState::default(); DEVICE_NODES],
            sty: [Style::default(); DEVICE_NODES],
            input: Default::default(),
            inv: Default::default(),
            retain: Default::default(),
        }
    }
}

/// The field whose caret [`Partial::caret`] shows and hides.
pub const PARTIAL_FIELD: usize = fulgurite::wid_index!(DeviceUi, "field");

/// The RAM a partial update holds, by part, in bytes on the target.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PartialRam {
    /// The application and its state and style arrays.
    pub tree: u32,
    /// What the session keeps beside the tree: its `InputState` and its
    /// `Boundaries<16>`, which every update reads and writes (M96/T96.18,
    /// R-j-embedded-4: left out until then, 304 B on the target).
    pub session: u32,
    /// `Streaming<PARTIAL_SLOTS>`.
    pub retain: u32,
    /// The line buffer: `BAND_ROWS` rows of RGB565.
    pub line: u32,
}

impl PartialRam {
    pub const fn total(&self) -> u32 {
        self.tree + self.session + self.retain + self.line
    }
}

// **Every byte `Partial` holds is counted** -- M96/T96.18 (R-j-embedded-4).
// The family is `Partial`'s fields: `partial_ram()` named the tree and the
// retention and left out the `InputState` and the `Boundaries<16>` beside
// them, so a figure called the RAM the session holds was 304 B short on
// the target. A field added to `Partial` and not to `partial_ram()` fails
// here, on the host and on the target.
const _: () = assert!(
    core::mem::size_of::<Partial>() as u32 == partial_ram().total() - partial_ram().line,
    "partial_ram() does not count every byte Partial holds"
);

/// **The partial session's own RAM row** — M96/T96.18 (R-j-embedded-6;
/// the owner's Q6): `docs/results-embedded.md`'s "RAM, a partial update of
/// the N-node device tree", stated for [`Device`]'s tree, which is what
/// [`Partial`] updates. Until then the session was judged against the
/// 100-node tree's 24 KB row, which that tree alone fills (23,992 B), so
/// one budget was counted twice. The bound is the one T92.43 judged the
/// session against, written before it was measured; a 100-node screen
/// updated in part is under neither row. `scripts/check_stack.sh` judges
/// the target's figure against the doc's row, and asserts the row names
/// this tree's node count.
pub const PARTIAL_RAM_BUDGET: u32 = 24 * 1024;
#[cfg(target_pointer_width = "32")]
const _: () = assert!(
    partial_ram().total() <= PARTIAL_RAM_BUDGET,
    "the partial session is over its own RAM row in docs/results-embedded.md"
);

/// [`PartialRam`] for [`Partial`] and a line buffer of `BAND_ROWS`.
pub const fn partial_ram() -> PartialRam {
    use core::mem::size_of;
    PartialRam {
        tree: (size_of::<Device>() + DEVICE_NODES * (size_of::<NodeState>() + size_of::<Style>())) as u32,
        session: (size_of::<fulgurite::event::InputState>() + size_of::<fulgurite::invalidate::Boundaries<16>>())
            as u32,
        retain: size_of::<PartialRetain>() as u32,
        line: SURFACE.0 * BAND_ROWS * size_of::<fulgurite_device::Rgb565>() as u32,
    }
}

impl Partial {
    /// The labels and styles, set where the application already is, and
    /// the bound label written once, so the first frame draws it.
    pub fn start(&mut self) {
        use fulgurite::Invalidation;
        let ui = &mut self.dev.ui;
        ui.title.set("embedded");
        ui.badge.w = 24.0;
        ui.badge.h = 8.0;
        ui.controls.dec.label = "-";
        ui.controls.inc.label = "+";
        pass::default_styles_into(&self.dev.ui, &mut self.sty);
        let inv = &mut self.inv;
        let _ = self.dev.update_marked(&mut |r| inv.mark(r));
    }

    /// The bound label shows `n`: a label that changes.
    pub fn count(&mut self, n: u32) {
        use fulgurite::Invalidation;
        self.dev.clicks = n;
        let inv = &mut self.inv;
        let _ = self.dev.update_marked(&mut |r| inv.mark(r));
    }

    /// The caret shown (`true`) or hidden: focus on the field or off it,
    /// published to the state its paint reads. The framework has no
    /// blink, so a device that blinks a caret does this.
    pub fn caret(&mut self, on: bool) {
        use fulgurite::Invalidation;
        self.input.focus = on.then_some(PARTIAL_FIELD as u32);
        pass::publish_focus(&mut self.st, &mut self.input);
        self.inv.mark(fulgurite::style::subtree_range(DeviceUi::SUB_TABLE, PARTIAL_FIELD));
    }

    /// One frame: lay out what changed, walk the tree once into nothing
    /// to learn the damage, then once per band of each damaged region,
    /// clipped to it, sending each band's rows to `send` as
    /// `(x, y, pixels)`: what a panel driver sets a window for and
    /// streams.
    pub fn update(&mut self, line: &mut [fulgurite_device::Rgb565], send: &mut dyn FnMut(u32, u32, &[fulgurite_device::Rgb565])) -> Sent {
        use fulgurite::{Invalidation, Retention};
        let mut face: BakedFace = face::FACE;
        let mut cx = LayoutCx::with_changed(&mut face, self.inv.view());
        pass::layout_with(&mut self.dev.ui, &mut cx, &self.sty, &mut self.st, VIEW);
        self.inv.clear();
        // Walk one: the stream, observed, drawn nowhere.
        let mut unseen = Unseen::default();
        {
            let mut rec = fulgurite::Recording::new(&mut unseen, &mut self.retain);
            let mut out = fulgurite::Scaled::new(&mut rec, PARTIAL_SCALE);
            pass::paint(&self.dev.ui, &self.st, &mut out);
        }
        let _ = self.retain.finish();
        // The panel's memory is its own and keeps every pixel it was
        // sent: a buffer one present old, always.
        let damage = self.retain.take_damage_for_age(1);
        let mut sent = Sent {
            damage: match damage {
                fulgurite::Damage::None => 0,
                fulgurite::Damage::Regions(_) => 1,
                fulgurite::Damage::All => 2,
            },
            cmds: unseen.cmds,
            ..Sent::default()
        };
        for region in damage.regions([0.0, 0.0, SURFACE.0 as f32, SURFACE.1 as f32]) {
            sent.regions += 1;
            paint_region(&self.dev.ui, &self.st, region, line, send, &mut sent);
        }
        sent
    }

    /// The whole panel, with no retention: what [`Partial::update`]'s
    /// result must equal, and what every frame costs without it.
    pub fn repaint(&self, line: &mut [fulgurite_device::Rgb565], send: &mut dyn FnMut(u32, u32, &[fulgurite_device::Rgb565])) -> Sent {
        let mut sent = Sent { damage: 2, regions: 1, ..Sent::default() };
        paint_region(&self.dev.ui, &self.st, [0.0, 0.0, SURFACE.0 as f32, SURFACE.1 as f32], line, send, &mut sent);
        sent
    }
}

/// The labels and sizes [`Partial::start`] sets on the device tree, for a
/// tree that holds one somewhere below its root (M95/T95.19, Q10): its
/// fields are this module's.
pub fn dress(ui: &mut DeviceUi) {
    ui.title.set("embedded");
    ui.badge.w = 24.0;
    ui.badge.h = 8.0;
    ui.controls.dec.label = "-";
    ui.controls.inc.label = "+";
}

/// [`Partial::update`]'s frame, for any tree — M95/T95.19 (the owner's
/// Q10): what `fwq` measures at depths 3 to 6, so the partial path's
/// per-level slope is read rather than assumed (its `partial sweep`
/// lines). A copy of the method's body, generic over the tree, rather
/// than the method calling it: routing [`Partial::update`] through it
/// moved the device's own figures by 48 B, and those are the ones its
/// model was fitted to. `fwq` measures the device tree through both, so
/// the two are compared on every run.
pub fn update_tree<W: fulgurite::Widget>(
    ui: &mut W,
    st: &mut [NodeState],
    sty: &[Style],
    inv: &mut fulgurite::invalidate::Boundaries<16>,
    retain: &mut PartialRetain,
    line: &mut [fulgurite_device::Rgb565],
    send: &mut dyn FnMut(u32, u32, &[fulgurite_device::Rgb565]),
) -> Sent {
    use fulgurite::{Invalidation, Retention};
    let mut face: BakedFace = face::FACE;
    let mut cx = LayoutCx::with_changed(&mut face, inv.view());
    pass::layout_with(ui, &mut cx, sty, st, VIEW);
    inv.clear();
    // Walk one: the stream, observed, drawn nowhere.
    let mut unseen = Unseen::default();
    {
        let mut rec = fulgurite::Recording::new(&mut unseen, retain);
        let mut out = fulgurite::Scaled::new(&mut rec, PARTIAL_SCALE);
        pass::paint(&*ui, st, &mut out);
    }
    let _ = retain.finish();
    // The panel's memory is its own and keeps every pixel it was
    // sent: a buffer one present old, always.
    let damage = retain.take_damage_for_age(1);
    let mut sent = Sent {
        damage: match damage {
            fulgurite::Damage::None => 0,
            fulgurite::Damage::Regions(_) => 1,
            fulgurite::Damage::All => 2,
        },
        cmds: unseen.cmds,
        ..Sent::default()
    };
    for region in damage.regions([0.0, 0.0, SURFACE.0 as f32, SURFACE.1 as f32]) {
        sent.regions += 1;
        paint_region(&*ui, st, region, line, send, &mut sent);
    }
    sent
}

/// Walk two, for one region: a band of `line`'s rows at a time from the
/// region's top, each limited to the region, cleared to the page, painted
/// under the scale wrapper and sent.
fn paint_region<W: fulgurite::Widget>(
    ui: &W,
    st: &[NodeState],
    region: Rect,
    line: &mut [fulgurite_device::Rgb565],
    send: &mut dyn FnMut(u32, u32, &[fulgurite_device::Rgb565]),
    sent: &mut Sent,
) {
    use fulgurite_device::Band;
    let w = SURFACE.0;
    let rows = (line.len() as u32 / w).max(1);
    let mut y0 = fulgurite::num::floor(region[1]).max(0.0) as u32;
    while (y0 as f32) < region[3] && y0 < SURFACE.1 {
        let area = {
            let mut band = Band::baked(line, w, y0, face::FACE).within(region);
            if band.is_empty() {
                y0 += rows;
                continue;
            }
            band.clear(BAND_PAGE);
            pass::paint(ui, st, &mut fulgurite::Scaled::new(&mut band, PARTIAL_SCALE));
            band.area()
        };
        sent.bands += 1;
        let (x0, x1) = (area[0] as u32, area[2] as u32);
        for y in area[1] as u32..area[3] as u32 {
            let at = ((y - y0) * w) as usize;
            send(x0, y, &line[at + x0 as usize..at + x1 as usize]);
            sent.px += x1 - x0;
        }
        y0 += rows;
    }
}

/// What [`partial_run`]'s session sent, step by step, beside a full
/// repaint of the frame it ended on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PartialRun {
    /// The first frame (everything), the label changed, the caret shown,
    /// and a frame in which nothing changed.
    pub steps: [Sent; 4],
    /// FNV-1a over every pixel sent, with each row's place, in order.
    pub fold: u64,
    /// The last frame painted whole, with its own fold.
    pub full: Sent,
    pub full_fold: u64,
    pub ram: PartialRam,
}

/// The names of [`PartialRun::steps`], in order.
pub const PARTIAL_STEPS: [&str; 4] = ["first frame", "label change", "caret toggle", "still"];

impl PartialRun {
    /// One line per step, then the repaint and the RAM: the lines `fwq`
    /// prints under qemu and the host binary prints on the host, which
    /// `scripts/check_stack.sh` compares whole. Short enough for `fwq`'s
    /// 160-byte line.
    pub fn line(&self, k: usize) -> PartialLine<'_> {
        PartialLine(self, k)
    }
}

/// One of [`PartialRun`]'s printed lines: `0..4` the steps, `4` the full
/// repaint, `5` the RAM.
pub struct PartialLine<'a>(&'a PartialRun, usize);

impl core::fmt::Display for PartialLine<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let PartialLine(r, k) = *self;
        let panel = SURFACE.0 * SURFACE.1;
        match k {
            0..=3 => {
                let s = r.steps[k];
                write!(
                    f,
                    "partial: {}: damage {}, {} regions, {} bands, {} px sent of {}, {} cmds",
                    PARTIAL_STEPS[k],
                    s.kind(),
                    s.regions,
                    s.bands,
                    s.px,
                    panel,
                    s.cmds
                )
            }
            4 => write!(
                f,
                "partial: fold {:#018x}; full repaint {} bands, {} px, fold {:#018x}",
                r.fold, r.full.bands, r.full.px, r.full_fold
            ),
            _ => write!(
                f,
                "partial: RAM tree {} B + session {} B + Streaming<{}> {} B + line {} B = {} B, a {}-node tree (bound {})",
                r.ram.tree,
                r.ram.session,
                PARTIAL_SLOTS,
                r.ram.retain,
                r.ram.line,
                r.ram.total(),
                DEVICE_NODES,
                PARTIAL_RAM_BUDGET
            ),
        }
    }
}

/// Fold one sent row into an FNV-1a: its place, then its pixels.
pub fn fold_row(h: &mut u64, x: u32, y: u32, px: &[fulgurite_device::Rgb565]) {
    let mut eat = |b: u8| *h = (*h ^ b as u64).wrapping_mul(0x0000_0100_0000_01B3);
    for b in x.to_le_bytes().into_iter().chain(y.to_le_bytes()) {
        eat(b);
    }
    for p in px {
        for b in p.0.to_le_bytes() {
            eat(b);
        }
    }
}

/// **The session a partial update is measured on** — M92/T92.43: the
/// first frame, the bound label changed from 0 to 1, the field's caret
/// shown, and a frame in which nothing changed; then the frame it ended on
/// painted whole, for comparison. Every row sent is passed to `panel` as
/// well as folded, so a host can keep the panel's memory and hold it to
/// the repaint.
pub fn partial_session(
    p: &mut Partial,
    line: &mut [fulgurite_device::Rgb565],
    panel: &mut dyn FnMut(u32, u32, &[fulgurite_device::Rgb565]),
) -> PartialRun {
    let mut run = PartialRun { fold: 0xCBF2_9CE4_8422_2325, full_fold: 0xCBF2_9CE4_8422_2325, ram: partial_ram(), ..PartialRun::default() };
    p.start();
    for k in 0..4 {
        match k {
            1 => p.count(1),
            2 => p.caret(true),
            _ => {}
        }
        let fold = &mut run.fold;
        run.steps[k] = p.update(line, &mut |x, y, px| {
            fold_row(fold, x, y, px);
            panel(x, y, px);
        });
    }
    let full_fold = &mut run.full_fold;
    run.full = p.repaint(line, &mut |x, y, px| fold_row(full_fold, x, y, px));
    run
}

/// [`partial_session`] on a fresh [`Partial`] and a line buffer of
/// `BAND_ROWS`, with no panel memory: what `fwq` and the host binary run.
pub fn partial_run() -> PartialRun {
    let mut p = Partial::default();
    let mut line = [fulgurite_device::Rgb565(0); (SURFACE.0 * BAND_ROWS) as usize];
    partial_session(&mut p, &mut line, &mut |_, _, _| {})
}

// ---- the data widgets, on the leaf tier (M92/T92.44) -----------------------

/// **Three widgets that needed `alloc` only by where they were written** —
/// M92/T92.44 (R-g-widgets-5): a `Tree`, a `Pagination` and a
/// `RangeSlider`, none of which allocates in layout, paint or events. They
/// were behind the widgets crate's `alloc` because `DataGrid`, `NumberInput`
/// and `SearchField` shared their modules, so this tree did not compile for
/// a leaf build ("unresolved import"). `src/bin/firmware_data.rs` links it
/// for the target, and `just thumb` builds that binary.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
pub struct DataUi {
    #[widget_id("tree")]
    pub tree: fulgurite_widgets::Tree<4>,
    #[widget_id("pages")]
    pub pages: fulgurite_widgets::Pagination,
    #[widget_id("range")]
    pub range: fulgurite_widgets::RangeSlider,
}

/// [`DataUi`]'s node count.
pub const DATA_NODES: usize = DataUi::NODE_COUNT;

/// Fill [`DataUi`] in place: four rows, two of them nested, seven pages,
/// a range of a fifth to three fifths.
pub fn data_fill(ui: &mut DataUi) {
    use fulgurite_widgets::Branch;
    ui.tree = fulgurite_widgets::Tree::new([
        Branch::new("device", 0),
        Branch::new("panel", 1),
        Branch::new("bus", 1),
        Branch::new("power", 0),
    ]);
    ui.pages = fulgurite_widgets::Pagination::new(7);
    ui.range = fulgurite_widgets::RangeSlider::new(0.2, 0.6);
}

/// One frame of [`DataUi`] into `out`, laid out by the baked face, over
/// the caller's arrays.
pub fn data_frame(ui: &mut DataUi, st: &mut [NodeState], sty: &mut [Style], out: &mut Checksum) {
    pass::default_styles_into(ui, sty);
    let mut face: BakedFace = face::FACE;
    let mut cx = LayoutCx::new(&mut face);
    pass::layout_with(ui, &mut cx, sty, st, VIEW);
    pass::paint(ui, st, out);
}
