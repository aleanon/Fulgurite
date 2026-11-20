# Every extension point

A widget is one way to extend the framework. These are the others: each
is a trait, or a hook a program installs, with what the framework ships
for it and where one is written outside the crate that defines it. The
outside one is the evidence that the seam can be reached from a crate
like yours, because a trait implemented only beside its definition can
rest on items nobody else can see.

The rule every one of them follows is the wrapper rule from [Writing
your own widget](./custom-widget.md#the-wrapper-rule): where a method
acts on what an implementor holds, it is required, not provided, so a
wrapper that forgets to forward it does not compile.

## The frame and its passes

**The frame's order.** `fulgurite::driver::Driver` is the sequence a
frame runs (tick, input, dispatch, the deferred queues, `update`,
layout, place, paint, the overlays), written once with no allocator.
A host adds itself through `fulgurite::driver::Hooks`: eleven named
points in that order, every one required and statically dispatched,
so a host with nothing to do at a point writes an empty body and pays
nothing for it. The `std` host's hooks are `fulgurite-shell`'s; a
firmware's are `Quiet`, in `fixtures/embedded/src/lib.rs`.

**What is laid out again.** `fulgurite::Invalidation` decides which
nodes a frame lays out and paints: `Everything`, or `Boundaries<N>`,
the default. A program picks one with `Program::invalidation`. One
written outside the core is `Coarse`, in
`fixtures/renderer-seam/tests/invalidation.rs`. [Damage and
invalidation](./damage.md) says what each costs.

**What is drawn again.** `fulgurite::retain::Retention` turns the
command stream into damage: `Rebuild`, `Incremental` and `Streaming<N>`
ship in the core, and a program picks one with `Program::retention`.
`fulgurite-shell`'s tests write their own to count what a frame
observed (`Tallied` in `tests/program.rs`, `Inks` in
`tests/path_damage.rs`).

## Text

**Measuring.** `fulgurite::TextMeasure` answers how large a string is.
Layout asks it and nothing else, so the font stack is swappable: the
shell's fontdue stack implements it, and so does `fulgurite-text`'s
`ComplexText` for scripts that need shaping. [Text](./text.md) has the
rest.

**Fonts.** `fulgurite_shell::fonts::Fonts` is a font stack as one
object: a measurer per display scale, its shaping mode, a description
for the agent, and a painter. A program names its faces as data with
`Program::fonts`, which takes a `FontSource`; a driver of a session
lends it a `Fonts` object with `Session::set_fonts`. One with no font
library at all is `BakedFonts`, in `fixtures/text-paint`.

**Painting.** `fulgurite::text::TextPaint` is the two calls a renderer
makes of a font, place a run and give one glyph's coverage, and a
generation that changes when a face is replaced, so a renderer that
caches either drops what it kept. The shell's
fontdue stack implements it, `fulgurite-device` has `NoText` for a
panel with no face, and `fixtures/text-paint` has `BakedPaint`, over a
face baked into `const` data.

## Drawing

**A renderer.** `fulgurite::display::Renderer` has one method,
`render_scene`, which is handed a frame's commands with its damage, its
page colour and the resources it may draw with. A window shows one
through `fulgurite_shell::backend::Raster`, a renderer that draws into
memory it owns, installed with `Program::renderer_with`. `Flat`, in
`fixtures/renderer-seam`, is one written outside the framework, and
`fulgurite-device`'s `Band` is the panel's. [Backends](./backends.md)
walks through it.

**A backend.** `fulgurite_shell::backend::Backend` is the surface half:
ten methods, all required, installed with `Program::backend_with`.
`examples/glasswall`'s counting wrapper is one, and
`fixtures/text-paint/tests/seam.rs` has `Headless`, which presents
nothing. [Backends](./backends.md) has the example.

**Pixels on a panel.** `fulgurite_device::Pixel` is a panel's pixel
format: two required methods, `from_rgb` and `blend`.
`fulgurite-device` ships `Rgb565` and `Rgba8`; there is no third one
yet, inside the repository or out. [Embedded and
`no_std`](./embedded.md#pixels-without-a-framebuffer) shows the band
that draws through it.

**Images.** `fulgurite::display::ImageSource` lends a renderer an
image's pixels by id. A program installs one with `Program::images`;
`examples/glasswall`'s `Wallpaper` and `examples/two-windows`' `Swatch`
are written outside the framework.

## Work outside the frame

**Running a job.** `fulgurite::spawn::Spawner` runs what
`App::job_for` answers off the frame: `spawn` and `run_pending`, both
required. The core ships `Threads`, `Immediate` and `Queued`, and a
program installs its own with `Program::spawner`. [Events, focus and
keyboard navigation](./events.md) has the deferred queues it feeds.

**Waking the loop.** `fulgurite::inbox::Waker` is how a result that
arrives between frames asks for one. The window crate's is `ProxyWaker`,
over winit's event-loop proxy; a session is lent one with
`Session::set_waker`.

**A session across a hot swap.** `fulgurite_shell::session::Session` is
what a window drives and a hot library exports. Every method is
required, so `Hot`, the forwarder across the library boundary, cannot
inherit a default that acts on itself; `Local` is the in-process one,
and `fixtures/miri-reload` writes a third. [Hot reload](./hot-reload.md)
says what crosses the boundary.

## What is not a seam

Frame pacing, `fulgurite::pacing`, is plain functions and structs a host
calls with its own clock; there is nothing to implement. The count of
what the application's deferred tables refused (an outbox, timer or
subscription table that was full, a request past its capacity) is
`fulgurite::deferred::refusals`, a function answering a `Refusals`
struct.
