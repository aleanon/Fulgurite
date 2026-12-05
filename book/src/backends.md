# Backends

The same tree renders three ways, and the application does not change
between them. That is the property this chapter is about.

## Headless: `Host` and `Canvas`

The smallest thing that produces pixels:

```text
let mut host: Host<Counter> = program().host();   // boot, palette, sheet
host.pump();

let mut canvas = Canvas::new(320, 200);
canvas.clear(CLEAR);
host.render(&mut canvas);
```

No window, no event loop, no display. `program()` is the application's
description — how to build it and how it is styled — and `host()` is the
same function a window calls to build the host it drives, so a headless
frame is the window's frame and not a second construction that could
drift from it (`docs/plan-program.md`). `examples/counter` does exactly
this, clicks its own buttons through the agent protocol, asserts the
result and writes a PPM — and `just fixtures` runs it in CI, which is
what makes its assertions mean anything.

This is the mode to reach for in tests. It is also the mode an embedded
target uses, with a different `Painter` on the other end.

## Windowed: `program().run()`

```text
application(boot)          // a function that builds the application
    .title("minimal")      // a constant, or a function of the state
    .size(320, 160)
    .style(stylesheet)     // likewise
    .run()
```

`run` returns when the window closes, and what it returns is a `Result`.
The error is a window that could not be opened: no backend (see "A
window with no fallback", below), or the platform refusing
(`RunError::Platform`, M92/T92.54) — with no display server,
`examples/minimal` prints why and exits 1 instead of panicking. A
software surface that fails while the window runs (a buffer it cannot
acquire, a present that does not land) drops that frame and draws the
next one whole; `app.presents` counts the drops. A GPU device lost while the
window runs (a driver reset, a GPU switched or unplugged) moves every
window on it to the software canvas, and a build without `software`
returns `RunError::DeviceLost` (`docs/results-gpu.md` §6, M92/T92.80).

A program that must know when the platform takes its window away adds
`Program::on_lifecycle(hook)`: the hook gets the state and a
`Lifecycle` — `Suspended`, `Resumed` (after a suspend, never at launch)
or `LowMemory` — at once, in the window's handler, because a suspended
phone process may be killed with no frame to come.

What the window has to say — no display, a backend that fell back, a
present that kept failing, a reload — is one line each through
`Program::on_diagnostic(hook)`, stderr unless a program sets it
(M92/T92.68). A program embedded in another's process, or with a log of
its own, hands the lines there instead.

The shape is iced's `application()`. `boot` may be a closure that
captures: `examples/showcase` opens on an entry read from its arguments.

`examples/minimal` is the whole application in about twenty lines. What
the windowing crate adds to the headless case is exactly two things:
window events into the host's queue, and canvas pixels blitted to the
surface. Before that crate existed the same file would have been several
hundred lines, because there was nowhere else for the scale factor, the
buffer age, the damage and the font to live.

`.page(..)` is worth noticing: it is the colour cleared behind every
*damaged region* before redraw, not a background you paint once.

## A screen reader: the `a11y` feature

A window built with the windowing crate's `a11y` feature hands the
platform an accessibility tree — AT-SPI on Linux, UI Automation on
Windows, NSAccessibility on macOS, through `accesskit_winit` — so a
screen reader can see and read it. The tree is the one the agent reads
(`ui.getTree`), with bounds in physical pixels, and it is built only
while an assistive technology is attached.

**It is off by default, and asked for.** The rule that decided that was
written before the adapter was built, and the adapter broke it: the
binary grew past its bound (`docs/results-a11y-platform.md`). So an
application that wants a screen reader says so in its manifest, as the
showcase does, and `.accessible` turns it off at run time:

```text
{{#include ../../examples/showcase/src/main.rs:accessible}}
```

## GPU: a feature on the windowing crate

```text
cargo run -p minimal --features gpu
```

**Not one line of the application changes.** That is a gate rather than a
claim — `examples/minimal` is built both ways and the difference is
measured (`docs/results-gpu.md`). The comparison with other toolkits
(`docs/results-competitive.md`, whose §8 names the commit and the date
it measured) stops before any pixel is drawn, so it is the same on
either backend; its size and idle-memory rows are the software build's.

`Prefer::Auto` uses the GPU when the crate was built with the feature and
a GPU adapter exists, and the software canvas otherwise. A CPU rasteriser
such as Mesa's llvmpipe, which is all a machine with no working driver
may offer, does not count: the software canvas is faster there
(`docs/results-gpu.md` §6). Vulkan is asked first, alone, and when all it
lists is such a rasteriser the other graphics APIs are not started, since
what a refused one loads stays resident (§5 of the same file has the
figures, and what this gives up: a GPU only GL can drive, on a machine
that also has lavapipe). `Prefer::Gpu` takes it anyway. And there is an
escape hatch for the person *running* the program rather than the person
who wrote it:

```text
FULGURITE_BACKEND=software   # or =gpu
```

A driver bug on one machine should not need a rebuild to work around. An
unrecognised value is ignored rather than fatal.

How the GPU backend opens its device is the program's too:
`Program::gpu(GpuOptions { .. })` names the graphics APIs an adapter may
come from, the power preference, the allocator's memory hints, the
present mode and how many frames a surface may queue, which is 1 by
default. The memory hint defaults to `MemoryUsage`, which holds less of
the card's memory for the same frame. A program with a wgpu scene of its own builds the renderer on
its device instead (`GpuContext::from_device`, `Gpu::on_context`) and
draws the frame into its own texture (`Gpu::blit_to`); an sRGB texture
must allow its non-sRGB view format, which is what the frame is written
through, or the call refuses, as it does a texture that is not a float
colour format, has more than one sample, or is not one 2D image.
`docs/results-gpu.md` §5 has what the options were measured to save.

## Choosing what is linked

A window needs a display server to talk to and a way to put pixels on
it, and a GPU build needs a graphics API. Each of those is a feature of
the windowing crate, so the application's manifest decides which are
compiled in. The crate's default is the clipboard, its bundled font
support, the software presenter, X11, Wayland and Wayland's Adwaita
decorations — the crate doc's "The default features are" sentence is
the list, held to the manifest (M95/T95.19); `examples/minimal` takes the crate without
its defaults and turns them back on from features of its own, which is
what lets the same application be built for one display server, or for
the GPU alone:

```toml
{{#include ../../examples/minimal/Cargo.toml:dependency}}

[features]
{{#include ../../examples/minimal/Cargo.toml:backends}}
```

```text
cargo build -p minimal --no-default-features --features x11,software       # an X11 kiosk
cargo build -p minimal --no-default-features --features wayland,software   # a Wayland device
cargo build -p minimal --features gpu-vulkan                               # one GPU back end
cargo build -p minimal --no-default-features --features desktop,gpu        # the GPU alone
```

| feature of the windowing crate | what it links | in the default |
|---|---|---|
| `x11`, `x11-dlopen` | a window on an X server; the second loads libX11 at start instead of linking it | yes |
| `wayland`, `wayland-dlopen` | a window on a Wayland compositor, likewise | yes |
| `wayland-csd-adwaita` | a title bar and frame drawn by the window itself | yes |
| `kms` | softbuffer's DRM presenter, which no window of this crate uses | no |
| `clipboard` | the system clipboard | yes |
| `software` | softbuffer, and the software canvas put on screen through it | yes |
| `gpu` | the GPU renderer with every native back end | no |
| `gpu-vulkan`, `gpu-gles`, `gpu-metal`, `gpu-dx12` | the GPU renderer with that one | no |

Four things are worth knowing before trimming.

**A Linux build needs `x11` or `wayland`.** With neither there is no
window to open, and the build is refused with a message naming the two
features. On Windows, macOS and Android there is one back end and no
feature for it.

**A Wayland window has no title bar unless the compositor draws one.**
Some do, and GNOME's does not, so `wayland-csd-adwaita` is in the
default set and the window draws its own frame there. It links a second
rasteriser and a second font stack to do it, so a build for a compositor
that draws its own frames, or for X11 alone, names the window crate's
features without it; `docs/results-consumers.md` ("The windowing sets")
has what that saves beside every other set in this table.

**The dlopen forms are what make one binary run on both.** Without
them the display server's libraries are linked, so a binary built for
X11 and Wayland would refuse to start on a machine with only one of
them installed. A build for one display server can leave its dlopen
feature off.

**A window with no font library.** `fonts` is the shell's fontdue
stack, which a window lends its sessions and backends unless the program
names a lender of its own (`Program::fonts_with`). It is in the default
set. A build that leaves it out links no font library at all, and draws
text with what its lender returns, such as a baked face or a platform's
text API, or with the block stand-in if it has none. `fixtures/
baked-window` is such a window, and `scripts/check_backend_sets.sh` holds
its graph to no font crate.

**A window with no fallback.** `software` is what a window draws with
when it has no GPU feature, and what it falls back to when it has one
and no adapter opens. A build that names a GPU feature and leaves
`software` out links no softbuffer, and has nothing to fall back to: a
window whose GPU does not start is not opened, `run` returns
`RunError::NoBackend`, and the application decides what to tell the
person. `FULGURITE_BACKEND=software` gets the same answer there. A build
with neither feature still compiles, because a program can bring a
backend of its own (`Program::backend_with`); without one, every window
is that error. `docs/results-consumers.md` ("Without the software
presenter") has what leaving it out saves.

Two back ends still reach across. The clipboard is X11's, so
`clipboard` brings an X11 library into a Wayland-only build, and finds
no clipboard there. And `gpu`, being every back end, brings a Wayland
library into an X11-only build through GLES, which `gpu-vulkan` does
not. Both are counted by the same gate that holds an X11-only build to
no Wayland crate at all (`scripts/check_backend_sets.sh`).

## On Android: `run_android`

The same program runs on Android, started on an emulator by `just
mobile-drive` (`docs/mobile-decision.md` has what that proves and what
it does not). An Android application is a library the system loads,
entered through `android_main`, which receives the activity. winit
cannot build its event loop there without it, so the program is run with
`run_android` and the activity it was given:

```text
{{#include ../../examples/mobile/src/lib.rs:android_main}}
```

`run` on Android opens nothing and returns `RunError::NoActivity`. Which
activity winit is built for is the application's choice; the windowing
crate's `android-native-activity` needs no Java, and a target-specific
dependency names it for Android alone:

```toml
{{#include ../../examples/mobile/Cargo.toml:android}}
```

`cargo apk build --lib` packages it, from this metadata:

```toml
{{#include ../../examples/mobile/Cargo.toml:package}}
```

Three things differ from a desktop window.

**Text arrives as keys.** winit's Android back end sends no input-method
composition, so each character comes as a key event with its text: a
hardware keyboard and `adb shell input text` type into a `TextInput`,
and delete works. **Composed input, such as CJK entry, does not reach the
field**: it waits on winit's input-method support on Android or a text
bridge through GameActivity. **The soft keyboard follows focus**
(M92/T92.52): the window asks for it when a field takes focus and puts it
away when focus leaves, and not at launch.

**The surface runs under the status bar, and the layout does not**
(M92/T92.53). A NativeActivity's surface covers the whole screen; the
window reads the part the platform leaves it (winit's `content_rect`)
before each frame and hands the rest to the session as insets
(`Session::set_insets`, physical pixels). The root is laid out inside them
and placed at their corner, so a pointer, a caret, the agent and a popup
all see the moved positions, and the page colour fills under the bars.
`examples/mobile` names a theme without an action bar, because a bar
under the surface is never drawn and the content rect would start below
it anyway.

**The agent's switch is a system property named for the package.** An
APK has no environment, so `FULGURITE_AGENT_ADDR` cannot be set for it;
the window reads `debug.fulgurite.agent.` followed by its own package
name in its place (`adb shell setprop
debug.fulgurite.agent.dev.fulgurite.mobile default`), so one property
switches on one application's endpoint, never every one on the device.
Clear it when the drive ends (`setprop ... "''"`); a `debug.` property
does not survive a reboot. The manifest needs INTERNET for the socket,
even on loopback. [The agent protocol](./agent.md) says what is exposed
while it is set.

**Which backend on a phone.** The software canvas works, and since
M92/T92.66 it rasterises only what changed; but softbuffer hands every
buffer back on Android holding nothing (age 0), so every frame is copied
and converted whole, one pixel at a time, inside softbuffer
(`docs/results-frame-cost.md`, "Raster follows the frame's damage"). The
GPU renderer has no such copy, so `gpu-gles` or `gpu-vulkan` on the
windowing crate is the backend for a phone. It needs fragment-stage
storage buffers: a GLES 3.0 or WebGL2-class device has none, and is
refused before a device is made, so the program draws with the software
canvas instead of failing (M92/T92.55, `docs/results-gpu.md` §6). The
emulator's GLES translator is such a device, so on the emulator a `gpu`
build draws with the software canvas, and one with `gpu-vulkan` too draws
with the GPU renderer on the emulator's Vulkan (M92/T92.82).

**Rows a finger can hit** (M92/T92.56). A tree's rows, an option list's
and a menu's, a date picker's cells and a data grid's header are fixed
metrics a mouse can hit and a finger cannot; `Program::density` (or
`Host::set_density`) lays them out larger, and `TOUCH_DENSITY` takes
every one past 44 px. A row also never gets shorter than a line of its
face, at any density. With no refresh rate from the platform, as on
Android, a vsynced GPU backend's present paces an animation, and the
software one is paced at 60 Hz.

**HOME and back is a suspend and a resume** (M92/T92.54): the surface
goes and comes back, the window remakes its backend, and the program's
`on_lifecycle` hook is told both; the emulator leg drives it.

**An activity relaunch hangs the window.** Android destroys and
recreates an activity for some configuration changes, and waits in
`onDestroy` for `android_main` to return. winit 0.30 does not tell the
application about the destroy, so the loop never ends and the activity
stops responding. The emulator leg starts the package after the system
has settled, and fails by name if a relaunch happens during it.

## Your own backend: `.backend_with`

A program can build its window's backend itself. The factory is handed a
`BackendTarget` — the window as raw handles, its physical size, the face
the session measures with, and whether a CPU adapter is acceptable — and
answers `Some(backend)`, or `None` to fall through to the built-in
GPU-then-software choice. It is asked on every `resumed`, before that
choice, in a build with or without the `gpu` feature;
`FULGURITE_BACKEND=software` skips it, so the escape hatch still works.

`examples/glasswall`'s `custom-backend` feature is the smallest real one:
the software backend inside a counter whose name says which backend of
the run it is. It forwards every method, because the trait makes each one
that acts on what a backend holds required — a wrapper that inherited a
default `set_images` would drop every image without a word.

```text
{{#include ../../examples/glasswall/src/main.rs:factory}}
```

It is read once, from the program the binary started with, and never
across a hot reload: a hot library's factory is ignored, and changing it
needs a restart (`docs/plan-gpu-extension.md`). `just resume-drive`'s
`custom-resume` leg counts the factory's backends across a suspend and
resume, and checks the second one kept the wallpaper.

## Your own renderer: `.renderer_with`

A backend is two things: something that draws a frame, and a surface it
is shown on. A program that only wants to draw differently supplies the
first and keeps the window's surface. `Program::renderer_with` takes a
factory that answers a `Raster`: a `Renderer` that draws into memory it
owns, and can resize it and lend it.

```text
{{#include ../../fixtures/renderer-seam/src/lib.rs:program}}
```

The renderer is handed each frame as one `Scene`: the display list, the
size of the target, the damage to redraw, the page to clear it to, the
session's image store, and a painter of the session's fonts. It redraws
the damage and nothing else, and the window copies those rows to the
screen. `Renderer::render_scene` is the one method it must write for
that, and it is required, so a renderer that wraps another cannot
inherit a body that ignores the damage.

```text
{{#include ../../fixtures/renderer-seam/src/lib.rs:raster}}
```

It is asked where `.backend_with` is and under the same rules: on every
`resumed`, after that factory and before the built-in choice, skipped by
`FULGURITE_BACKEND=software`, and never across a hot reload. It needs
the window crate's `software` feature, which is the surface it is shown
through. The destination is opaque: the alpha a renderer leaves in its
pixels is not presented. `just renderer-seam` opens that window and
compares its frame with the same renderer's headless one
(`fixtures/renderer-seam`).

## A custom shader: `ShaderView`

A program registers WGSL as data — `Program::shaders`, a table of
`ShaderDesc`s, each a name, a fragment entry `fs_main` and the size of its
uniform block — and a `ShaderView` names one by its index. Everything is
behind default-off `shader` features (the widgets', the shell's, the
window's), so a build that does not ask links none of it.

The widget never draws pixels of its own. Its `paint` is a bracket: the
shader over its box with its uniform bytes, its *fallback* drawn with
ordinary `Painter` calls, then the end.

```text
{{#include ../../crates/fulgurite-widgets/src/shader.rs:bracket}}
```

The GPU backend runs the shader and skips the fallback. Everything that
cannot — the software canvas, SVG, `--shot`, every headless host, or a
GPU handed an unknown id, WGSL that did not compile, or the wrong number of
bytes — draws the fallback clipped to the box. One display list serves
both, so the change journal and damage do not depend on the backend. The
showcase's `shader` feature adds a `ShaderView` demo whose fallback is the
shader's own blend as a gradient, so the default software window shows
what the GPU would.

`examples/shader` is the whole thing in one window: an animated plasma
behind a frosted glass card. The table is data on the program — a name,
the WGSL and the size of its uniform block:

```text
{{#include ../../examples/shader/src/main.rs:table}}
```

The time is ordinary state that `App::tick` advances, and the value form
of `#[bind]` writes it into the view's uniform bytes, so the binding —
not the tick — is what marks the view:

```text
{{#include ../../examples/shader/src/main.rs:bind}}
```

Its fallback is four discs orbiting on the view's edge, half of each
outside the box, which only the bracket's clip keeps in. `just
shader-drive` drives it live under both strategies: the fallback on the
software canvas, the plasma on the GPU, no pixel outside the view and the
card changing between frames, the plasma kept across a suspend and
resume, and a shader that fails to compile drawing its fallback with the
window still up. A ticking shader re-lays the whole tree out every frame,
because a tick that answers `true` marks everything; the price is in
`docs/results-shader.md` T83.7.

`set_uniforms` compares before it stores and says whether anything
changed, as every binding target does, so `#[bind(ui.view, bytes)]` marks
the view and nothing else; the uniforms are hashed by content, never by
their place in the list, so a view whose block grew does not report the
views after it (`docs/results-shader.md` T83.6).

## What the GPU backend does and does not do

It keeps a persistent target texture that damage is scissored into, so a
partial frame is a few quads over a retained image. There is **no layer
tree** — no per-subtree texture, no transform-only frame, and raster is
still on the UI thread. [The retained-mode baseline](./baseline.md)
covers what that leaves on the table.

## Why the backend never appears in a widget signature

`paint` takes `&mut dyn Painter`. A widget describes *what* to draw and
never names where it goes: a desktop host collects into a `DisplayList`
and a renderer consumes it afterwards; a host with no allocator
implements `Painter` directly on a rasteriser and no list is ever built.

That is why "the same tree renders three ways" is structural rather than
a compatibility effort.
