# Embedded and `no_std`

The design's constraints come from this target, and the chapter is
short because most of the work shows up elsewhere: the escape hatches
being explicit, `Style` being budgeted per byte, animation having no
clock, images carrying an id rather than pixels. All of that is this
chapter's constraint, spent early. What has been *shown* on a device is
narrower than what the design was shaped for, and the last section says
exactly what: read it before choosing the framework for a product.

## Three tiers, all additive

```text
default = ["std", "derive"]
std     = ["alloc", "rich-style"]
alloc   = []
```

An embedded consumer writes `default-features = false`, or
`features = ["alloc"]` for the middle tier, and names `derive` back if it
derives its tree (`fixtures/embedded` does). `scripts/check_book_tiers.sh`
holds this block to `crates/fulgurite/Cargo.toml` in `just static`.

## There is deliberately no `no_std` feature

This is the part worth understanding, because it looks like an omission
and is a decision.

Cargo features are **additive and unified across a build**. A subtractive
feature — one that *removes* `std` — would let a single dependent strip
`std` from every other crate in the graph that never asked for it, in a
build that still compiles. The failure would surface deep inside someone
else's crate rather than at the point of the mistake.

So the polarity runs the other way: `std` is a feature you have by
default and turn *off* for yourself, never one another crate can take
away from you. `docs/plan-embedded.md` T13.1 has the argument.

The same reasoning appears twice more in the framework: `observe` and
`reload` both *require* `std` explicitly, because they pull crates that
are not `no_std` — and without the requirement,
`--no-default-features --features alloc,observe` would resolve cleanly
and then fail deep inside a dependency.

## What is available at each tier

| tier | you get | you lose |
|---|---|---|
| `core` | the tree, layout, paint, events, `Either`, `BakedFace`, animation, a translation table | `List`, `Dyn`, `Repeat`, `String` storage; what `rich-style` applies |
| `alloc` | the escape hatches, owned text | what `rich-style` applies |
| `std` | `observe`, `reload`, the shell, the windowing crate, and `rich-style` | — |

`derive` is not a tier: it is on by default and dropped with it, and
costs nothing at run time.

**`rich-style` is what `std` adds to the style, and a firmware has none of
it.** Below `std` a node's size limits and aspect ratio, a shadow's colour
and offset, `text-align`, `justify-content`, a flow's `row-gap`,
`overflow`, `text-decoration` and a row's looks are stored or parsed and
not applied, and nothing says so: a `.lss` or `Patch` that sets them
builds, and `W1010`, which would report the rule, is a run-time lint of
the `std` tier. The `ops::HONOURS_*` constants answer, per property,
whether a build applies it; a firmware that needs one turns on
`rich-style` and pays its bytes.

`Either` being in the bottom tier is not an accident. It is the hatch
that keeps both branches resident, which costs storage and buys freedom
from the allocator — see [Containers and escape
hatches](./containers.md).

**On the `alloc` tier, running out of heap ends the program.** Every
growth there is an infallible allocation (a repeater's rows and their
states, owned text), so a frame that asks for more than the heap holds
calls Rust's allocation-error handler, which on a `no_std` firmware is
your panic handler. Nothing degrades to fewer rows; that is the policy,
and degrading instead was measured and decided against. What you get is
a bound: cap each repeater's window with `Repeat::with_window_cap`, and
`Repeat::heap_bound` states, to the byte, the heap the repeater's own
buffers can hold at that cap. Budget the rows' own text beside it.
`docs/results-embedded.md` ("When the heap runs out") has one frame that
a 64 KB heap refused uncapped and completed capped. The leaf tier
allocates nothing, so it cannot reach this.

## The gate that keeps it true

`just thumb` builds both bare-metal tiers after every task, and it is not
ceremonial: over M15 it caught three module-gate mistakes and one
`std`-only `f32::sqrt` that review did not.

That is the general shape of every `no_std` claim here — a build in CI
rather than a promise in a comment. `docs/results-embedded.md` measures
the footprint, and `just firmware-size` reproduces it.

## The profile you ship

Cargo's default release profile optimises for speed, without link-time
optimisation, across sixteen codegen units. A device ships none of that,
and a library cannot change it for you: Cargo reads profiles from the
top-level workspace only, so these lines go in *your* application's
`Cargo.toml`. They are included here from this repository's own
manifest, where the measurements build with them:

```toml
{{#include ../../Cargo.toml:ship_profiles}}
```

Build with `cargo build --profile size`, or copy the keys into your own
`[profile.release]`. On the interactive firmware the `size` profile
links under two thirds of the default release's `.text`, and the
stack a frame uses falls with it; `docs/results-embedded.md` has both
columns for every binary, held to the build by `scripts/check_text.sh`
(the binaries table under its headline), and "The profile a consumer
ships" has them under all three profiles, the desktop
window included. The gates that hold the firmware to its ceiling, its
per-task growth and its stack judge the `size` profile, since it is the
one a device ships; the same document ("The size profile is the gated
one") states the budget and keeps the default release figures beside
it as a record.

`panic = "abort"` is part of both. Besides the unwinding tables, it is
what lets the linker drop a panic message's formatting when your panic
handler ignores its argument. The panic screen of
[Hot reload](./hot-reload.md) catches an unwind, and is compiled only
into debug and `reload` builds, so a shipped window does not lose it.
What a desktop application does lose is the failure result of
[Failure is a result too](./events.md#failure-is-a-result-too): under
`abort` a background job that panics ends the process and no failure
message is delivered. An application that relies on that message drops
the `panic` line and keeps the rest.

## Pixels, without a framebuffer

A 320 by 240 panel at 16 bits a pixel is 150 KB, which is more RAM than
the part has. So a device does not keep a frame. It keeps a few rows,
paints into them, sends them to the panel's own memory, and paints the
next few.

`fulgurite-device` is the canvas for that, in a crate of its own. Its
`Band` is a `Painter` over a slice of pixels the firmware lends, in the
firmware's own format: RGB565 ships, and one small trait adds another.
The tree is painted into each band unchanged, in the screen's
coordinates, and the band answers the question containers ask to skip
what cannot reach its rows. It draws rects, rounded rects, borders,
clips and text. Text is a baked face's: `Band::baked` takes the face,
places each run with the face's own line breaking and blends it from the
face's coverage in flash, with no buffer between. A shadow, a line and
an image are a feature each, so a
firmware that draws none links none; and a gradient, a path or a glass
panel draws nothing and is counted, so a frame that is missing something
says so.

Its arithmetic is the desktop canvas's, shared in the core, and its
pixels are the desktop's to the byte on everything both draw
(`docs/seams-decision.md` §6 has the one function that could differ and
the measurement that it does not). The fixture's interactive tree is
painted this way under qemu by `just stack`, labels included, which
holds the pixels equal to a host's, and `docs/results-embedded.md` ("The
device canvas", "The baked face draws") has what a band's walk costs in
stack.

## What the device cannot do

`docs/plan-embedded.md` T13.0 states the target's limits up front rather
than discovering them later, which is worth reading before planning an
embedded application. The frame interval comes from the bus rather than
the CPU, and the stack budget is a hard constraint the design had to be
shaped around. **A tree deeper than the device's stack compiles unless
the firmware asks**: the derive refuses only a runaway tree, past
`MAX_DEPTH`'s 64 levels, about 20 KB by the model and more than twice the device's
whole stack, so a 40-deep tree builds for thumb. The asking is one line,
`fulgurite::assert_stack_budget!(Ui, 8 * 1024)`, which fails the build
when the model of `Ui`'s levels is over the budget (M94/T94.23; it is one
of the two things [Topology in the type](./topology.md) said the static
shape buys). The model is a **cold frame's**, painted whole: a firmware
that updates its panel in bands uses more, about 1.8x on the fixture's
device tree, and holds `fulgurite::partial_tree_stack_bytes` to its
budget too (M95/T95.16; `docs/results-embedded.md`, "The partial path's
model"). Both price a level by its shape and number of children — a
column grows with each child it holds, a wrapper does not — measured to
depth 16 over twenty-one series under qemu (M98/T98.24, M100/T100.18;
`docs/results-embedded.md`, "The stack model per derived type").
Both models hold on the `size` profile, the one a firmware
ships and `just stack` gates; Cargo's `release` profile is measured and
runs over them (M96/T96.18). That check is on the tree's *levels*, through a model; a widget
with a large local of its own overflows at any depth, so the stack a
frame really uses is measured under qemu by `just stack`, and
`docs/results-embedded.md` has the figures.

## What you must bring, and what has been proven

The device every figure here is measured for is `docs/plan-embedded.md`
T13.0's: a Cortex-M4F (`thumbv7em-none-eabihf`) with 128 KB of RAM,
512 KB of flash and a 320 by 240 panel with its own memory. Against that:

- **What runs is a fixture under an emulator.** `fwq` runs under qemu's
  `mps2-an386` board, the only firmware that runs at all. No board has
  been brought up and no panel driven: there is no vector table for a
  real part, no peripheral, no bus timing. Every stack and pixel figure is
  qemu's, and none is a time.
- **One target is gated.** The flash ceiling, the per-task budget and the
  stack budget judge `thumbv7em-none-eabihf` at the leaf tier, on the
  `size` profile. A Cortex-M0 class part without an FPU
  (`thumbv6m-none-eabi`) and a RISC-V one (`riscv32imc-unknown-none-elf`)
  build and link with no change, and nothing has run on either;
  `docs/results-review-d06e7bec.md` §7 (R-g-close-1 and R-g-close-2) has
  what each costs and why neither is a claim.
- **The FPU is not required to build, and is assumed by the figures.**
  The framework is `f32` throughout, so on a part without one every
  coordinate goes through soft-float; the M0 build above is larger for
  it, and no M0 figure is gated.
- **The frame loop is yours.** A firmware calls the passes in order
  itself (`pass::dispatch`, the bindings, `pass::layout_with`,
  `pass::paint`), as `fixtures/embedded` does. The frame driver the
  desktop host runs on (`fulgurite::driver`) is in the core and builds
  for the target, but no firmware runs on it: carrying it cost the
  interactive firmware 4,040 bytes over the hand-assembled loop, against
  a per-task budget of 550, and 1,052 of them are its touch and gesture
  steps, which are in the sequence whether a device has a touch panel or
  not (`docs/results-embedded.md`, "The frame driver, on a firmware").
- **You bring the panel, the input and the clock.** The framework hands
  you rows of pixels to send (through `fulgurite-device`'s `Band`, in
  RGB565 or a format of yours) and the region that changed; the bus
  write, the panel's command set and flushing are the firmware's. Input
  arrives as events you construct from your keypad or touch controller.
  A timer needs a clock you read (`App::now`). A face is baked ahead of
  time (`fixtures/bake-font`) and lives in flash.
- **What it supplies, shown under qemu:** the tree, layout and events
  with no allocator, bindings, retention over a fixed array, and a
  partial update that sends only what changed: a label change sends a
  fraction of a percent of the panel and a caret appearing about a tenth
  of it, within a RAM row of its own, stated for the fixture's 12-node
  device tree (the 100-node row is a different tree's, and a 100-node
  screen updated in part is not measured). `docs/results-embedded.md`, "Partial update, assembled",
  owns the pixels and the bytes, and `just stack` prints them beside
  their bounds; this chapter quoted them once and went stale twice.
- **One other framework has been measured beside it, on the same
  emulated device.** LVGL draws the same scene in the same face, and
  `docs/results-competitive.md` §9 has flash, RAM, stack and pixels sent
  for each step, with what differs between the two builds. It has no
  time: an emulator's would be the emulator's.

