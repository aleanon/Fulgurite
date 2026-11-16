# M92 — closing the gap to the goals (T92.0–T92.97)

> **Status: written 2026-11-16. Not started. Reviewed 2026-11-16 and
> NOT YET REVISED: 14 blocking findings stand (§6).** The
> plan for what `docs/results-review-d06e7bec.md` found: 146 findings
> against the owner's goals, no S0 or S1, 23 S2. Of §4's twelve
> decisions the owner took five on 2026-11-16 (D1, D2, D3, D4, D5);
> seven are **open**, each with a recommendation, and the tasks that
> wait on one say so.

## 0. Where it stands

The review judged the code against two sentences: to be "the/or among
the fastest/most resource efficient GUI frameworks that works for
embedded, mobile and desktop", and to be "highly modular, through traits
and feature flags, so that it can be tailored to its intended use by the
consumer".

- **Its verdicts** (results §2): speed, resource efficiency, embedded and
  both kinds of modularity are partly met. Desktop is met on Linux/X11
  and unproven elsewhere. Mobile is not met.
- **Its findings are readings.** A CI run was in progress, so no
  reviewer built or measured anything. Every quantity in the results doc
  is quoted from another doc or is an expectation.
- **Many findings are one defect seen from several areas.** The font
  findings appear in five. So this plan is built around the review's
  root causes (results §3), and one task usually closes several ids.
- **`main` is at `68036dd3`.** M91 is closed with nothing open.

## 1. The protocol every task follows

M91's protocol (`docs/plan-review-fixes-26ff183.md` §1) holds here
unchanged: name the test that should have caught it, show it red, fix it
in the framework, show it green, one finding per commit, docs in the
same commit. Four things are added, because this plan is mostly about
cost and reach rather than wrong behaviour.

1. **A cost finding is shown by an arm, and the arm is built first.**
   Most S2s here claim a cost nobody has measured. The task's first
   commit adds the bench arm or the probe, proves it moves under its own
   injection, and records the baseline, eight runs a side. Only then is
   the fix built. If the baseline shows the cost is inside the arm's
   spread, the finding closes as `measured`.
2. **Every optimisation has its kill rule written here, before the
   build.** Where a task says *Kill*, that is the stop. A fired kill
   rule is recorded in the task and in the results doc that owns the
   number, and the code is not shipped.
3. **A reach finding is shown on the target.** "Cannot start on Android"
   is shown by starting on Android. Where this machine cannot run the
   target, the task builds for it, and the finding closes as
   `fixed-unshown` with the reason, never as `fixed`.
4. **A seam is not done with one implementation.** A new trait or hook
   ships with a second implementation outside the crate that defines it,
   in a test or a fixture, and an injection showing that a wrapper which
   fails to forward it goes red (AGENT.md, "a provided method is right
   for a leaf and wrong for a wrapper").

**Budgets are stops**, as in M91: `Style` 84 B and `NodeState` 88 B (D4
of the iced roadmap), the 80 KB firmware ceiling, K4's 1,000 B per task
on `firmware_interactive` (`just firmware-delta <parent>`), and `just
stack` for emitted layout code. The frame arm and K91d's rect arm
(`docs/results-gpu.md` §2a) must not move outside their spread for any
task that touches the paint or layout path.

**API breaks cost nothing here (D4, decided).** A fix that changes a
public signature lands with its task, in its own phase, and is taken
even for a slight improvement. No break is deferred or batched, and no
compatibility alias is kept. The book and every example move in the
same commit, as doc currency already requires.

## 2. The tasks

Ids are `R-g-<area>-<n>` in `docs/results-review-d06e7bec.md` §4 and §5.
The appendix maps every id to its task.

### Phase 0 — measure, before anything is fixed

**T92.0 — the ledger and the gate this plan stands on.**
- `scripts/check_review_ledger.py` names one plan and one results doc.
  Give it both as arguments, run it for M91's pair and this pair in
  `just static`, and extend its plant.
- Fix `idle-count`: it counts the loop thread's involuntary context
  switches as wakes, so its bound moves with load. It failed two CI runs
  at 64 against 63 beside this review's agents and read 62 standalone.
  Count voluntary switches only, and print both.
  - Show: run the leg beside a CPU-bound process pinned to the same
    core. Red before (wakes over the bound), green after, and the
    injection that adds a real 10 Hz wake still fires.

**T92.1 — the comparison with other frameworks** (R-g-critic-1).
`docs/results-competitive.md` was last measured 2026-09-22, 611 commits
ago, from a harness that needs a checkout outside this repository, and
every arm is an x86-64 desktop arm.
- Make the harness run from this repository (D5), re-measure, and
  correct every figure the book and AGENT.md cite from it.
- Add one embedded arm and say what it is compared with (D5).
- This is first because the goal is a comparative one, and no later
  task's "faster" means anything against a stale table.

**T92.2 — the profile a consumer ships** (R-g-mem-5, R-g-emb-9,
R-g-deps-2, R-g-mem-11, R-g-deps-3). Every recorded size, the 80 KB
ceiling and the stack figure are at opt-level 3, without LTO, at 16
codegen units.
- Add a size profile and a speed profile to the workspace (D9), build
  the four firmwares and `fixtures/binsize` under each, and record all
  three columns in `docs/results-embedded.md`.
- Gate the desktop binary size (R-g-mem-11): a ceiling with the quantity
  printed beside it, and a plant.
- `docs/results-simd.md` calls SSE2 ratios AVX2 ratios (R-g-deps-3).
  Re-measure under both and state which a default build gets.
- The ceiling stays judged on the profile it was set on. A second
  ceiling for the size profile is the owner's to set once the numbers
  exist.

**Close group 0: Phase 0.**

### Phase A — fonts

The largest item in the framework's own memory, and the first thing a
consumer on any new platform hits. Root cause: `FontStack::system()` is
called from four places and nothing accepts a stack.

**T92.10 — a font source a consumer supplies** (R-g-mem-3, R-g-trait-2,
R-g-text-1, R-g-mob-3).
- `Program` gains a way to hand over a font stack, and the session and
  every window take theirs from it. `FontStack::system()` stays the
  default.
- The candidate list gains Android and iOS paths and an environment
  override. A bundled fallback face ships behind a feature that is off
  by default (D2, decided); its licence must allow redistribution, and
  its size is recorded in `docs/results-embedded.md`'s desktop table.
- Show: a headless `Program` host given a stack built from the pinned
  test face measures and paints with it (a width that differs from the
  system face's, asserted against the pinned face's own advance). Red
  today, because no entry point exists. Second: with the system paths
  masked (`just fonts`' mechanism) and no stack supplied, the window
  reports the block fallback through the agent instead of doing it
  silently.
- Protocol rule 4: the second implementation is the test's own stack.

**T92.11 — one stack per process** (R-g-mem-1, R-g-desk-2, R-g-text-3).
The session and the window slot each build a stack, and windows share
nothing.
- Arm first: resident memory of a one-window and a two-window app, read
  by `windows-rss`'s method, with the font heap separated from pixels.
- Fix: the session's stack is the window's (one `Arc`), and a second
  window clones it.
- Kill: if a second window's font cost does not fall to under 10% of the
  first's, the sharing is not doing what this says and the task stops
  for a profile.
- Gate: `windows-rss` gains the per-window font figure with a bound.

**T92.12 — a fallback question does not parse a face** (R-g-mem-2,
R-g-text-2). `fallback_for` fully parses each face in list order to
answer one coverage question.
- Arm first: heap and time for a label holding one CJK character, one
  emoji, and one codepoint no face covers.
- Fix: answer coverage from the face's character map alone, and parse
  only the face that covers it. The reading is that `fontdue` already
  depends on a table parser that can do this; confirm before designing.
- Kill: if the coverage read costs more than 10% of a full parse per
  face, or needs `unsafe`, stop and record. R-close-5's ruling stands:
  no patched fontdue.
- Gate: the arm's heap figure, bounded, in `docs/results-text.md`.

**T92.13 — face bytes held once** (R-g-text-8). Measure first. Mapping
the file instead of reading it needs `unsafe` or a new dependency, which
`#![forbid(unsafe_code)]` and D1 decide. If the measured duplicate is
under 1 MB per face in the default configuration, close as `measured`.

**T92.14 — placements cross from layout to paint** (R-g-trait-3,
R-g-text-4, R-g-raster-5). Measuring is a trait; painting re-shapes
every visible run on every raster call.
- Arm first: a text-heavy frame with one damaged region, counting shape
  calls per raster.
- This is a design task with a prototype and a kill rule, not a fix:
  K81a's arm (`docs/results-text.md`) must not regress, and the kept
  placements must be bounded.
- It also decides whether a renderer can be written without `fontdue`,
  which is what R-g-gpu-11 and R-g-raster-11 need from T92.22.

**Close group 1: Phase A.**

### Phase B — features a consumer can actually turn

**T92.20 — windowing back ends are the consumer's choice** (R-g-deps-1,
R-g-feat-2, R-g-desk-5, R-g-mem-4, R-g-trait-10, R-g-api-10). Found by
six reviewers. `winit` and `softbuffer` are taken with default features.
- Take both with `default-features = false` and forward `x11`,
  `wayland` and the decoration stack as `fulgurite-winit` features. The
  defaults stay what they are today (D7).
- Show: `cargo tree -e features` for an X11-only build lists no Wayland
  crate and no second rasteriser. Red today.
- Measure: binary size and clean build time for X11-only, Wayland-only
  and both, into `docs/results-embedded.md`'s desktop table.
- Gate: `check-extra` builds each single-back-end set, and the X11-only
  set runs `live-gate` under Xephyr.

**T92.21 — GPU back ends likewise** (R-g-gpu-6, R-g-feat-11). The same
treatment for `wgpu`. Gate: a Vulkan-only build passes `gpu-test` under
lavapipe.

**T92.22 — a GPU window without the software path, and the reverse**
(R-g-raster-11, R-g-gpu-11, R-g-deps-7). `softbuffer` and the software
canvas are unconditional in the window crate.
- A `software` feature, on by default. Without it, a failed GPU start is
  an error the caller sees, not a fallback.
- Depends on T92.14 for the `Backend` trait's tie to `FontStack`.
- Gate: both single-backend builds in `check-extra`; `present-rate` runs
  on each.

**T92.23 — features add, they do not reshape** (R-g-feat-4, R-g-feat-9,
R-g-api-7, R-g-widgets-8, R-g-trait-8).
- R-g-api-7 first, because it is a live defect: the showcase's `NavRow`
  and `StatusChip` gate `observe` on `agent` alone, so the default
  screen-reader build publishes nothing for its own navigation.
  - Show: the D7 gate ("every leaf speaks or is hidden") run on the
    default feature set. It runs only with the agent on today, which is
    why it is green.
- Then the cause. A third-party widget must mirror the core's `observe`
  state by hand, `observe` adds a required `Node` method (R-g-feat-4),
  and `a11y` adds public struct fields (R-g-widgets-8).
  - Show: a fixture crate outside the workspace's feature set with one
    hand-written `Node`, built with and without the core's `observe`.
    Red today on one of the two.
- `#[non_exhaustive]` on the enums a consumer matches (R-g-trait-8)
  lands here (D4).

**T92.24 — the platforms nothing builds** (R-g-feat-7, R-g-deps-5,
R-g-desk-12, R-g-mob-7).
- `dialogs`, and winit without the clipboard, are compiled by no recipe.
  Add them to `check-extra`.
- Add a cross-target type-check tier to `just ci` for Windows, macOS,
  Android and iOS, with whichever targets this machine can install. A
  target that cannot be installed is a skip with exit 77, listed, not a
  silent absence.
- The default feature set links an X11 clipboard client on iOS
  (R-g-mob-7): make it target-gated.
- This does not prove those platforms work. It proves their `cfg` arms
  compile, which nothing does today.

**T92.25 — the small ones** (R-g-feat-8, R-g-feat-10, R-g-feat-14,
R-g-feat-5, R-g-deps-6, R-g-api-14, R-g-trait-13).
- Feature names that do not say what they gate (D8). Under D4 a rename
  needs no alias.
- Test hooks driven by environment variables in every release window
  (R-g-api-14): behind a feature, with `just live` enabling it.
- The dev-profile overrides that make a debug build usable reach no
  consumer (R-g-feat-5, R-g-deps-6): a documented snippet in the book,
  included by anchor from this workspace's manifest.
- `proc-macro2/span-locations` for every consumer (R-g-feat-14): measure
  the build cost, then decide.

**Close group 2: Phase B.**

### Phase C — one portable frame loop

Reported from six areas. The pass primitives are in the core; the loop
that calls them in order, with its timers, pacing and deferred work,
exists only in the std `Host` and in winit's callbacks. The firmware
re-assembles it by hand, and so would a mobile or custom host.

**T92.30 — the driver** (R-g-emb-5, R-g-trait-6).
- Design first, as a decision doc: what the loop owns (intake, dispatch,
  update, layout, place, paint, finish, the next deadline), what the
  host supplies (a clock, a surface, input), and what stays in `Host`.
  Whether it lives in the core or a new crate is D1.
- Then a prototype that `Host` and one firmware fixture both run on.
- Kill, written now:
  - the frame arm and the idle arm do not move outside their spread
    (`docs/results-frame-cost.md`);
  - `firmware_interactive` grows by no more than K4;
  - `just stack` does not grow per level.
  Any one fired, the driver is not adopted by that host, and the task
  records which.
- Gate: the firmware fixtures and `Host` produce byte-identical frames
  for one shared tree through the driver, with an injection that
  reorders two steps going red.
- `dyn Session` has 44 required methods and one driver (R-g-trait-6).
  The pacing policy moves off winit's types into the driver, so a second
  windowing host is writable. Protocol rule 4: the second host is a
  headless one in a test, and it must pace.

**T92.31 — timers and deferred work below std** (R-g-critic-2).
`Timers`, `Outbox` and `Subs` allocate nothing and are std-gated only
because they share a module with the thread pool.
- Move them. Show: a firmware fixture with a 120 ms subscription ticks.
- A `Future` seam for background work is D11, and is not built here.

**T92.32 — `Program`'s seams reach the top** (R-g-trait-7, R-g-api-8).
The spawner and retention seams stop at `Host`, and a run-time theme
switch cannot be reached from application code in a `Program` window.
- Show for each: a headless `Program` host with a counting spawner; a
  handler that changes the palette and a frame whose colours follow.

**T92.33 — direction and translation reach a host, or leave the claim**
(R-g-critic-3). `Direction`, `Catalogue` and `mirror_styles` are called
by no host, and mirroring does not reverse a row. Either wire them
through `Program` with a showcase entry and a drive, or state in the
book that they are parts and not a feature. The owner decides which
when this task starts; the second is a day's work and the first is a
milestone.

**Close group 3: Phase C.**

### Phase D — embedded produces pixels

The 80 KB figure is layout plus a display list drawn by a checksum
painter, on one MCU class.

**T92.40 — 3.7 KB of panic formatting** (R-g-emb-3). Verified on the
existing artifact by symbol. The K80b pattern, unfixed in `edit.rs`.
- Show: the symbols' sizes by name before and after. Gate: a check
  that fails when any of those symbols is linked into a firmware, with
  a plant.
- Smallest task in the phase and independent of the rest. Do it first.

**T92.41 — a canvas a device can own** (R-g-raster-3, R-g-mem-7,
R-g-robust-7, R-g-raster-12). `Canvas` is std-only, RGBA8, with owned
storage, so the window keeps two framebuffers and converts every frame,
and a device cannot use it at all.
- Design first. The questions: storage borrowed from the caller, the
  pixel format as a parameter (at least RGB565 and the window's native
  format), and which of the software renderer's commands a device tier
  carries. Where it lives is D1.
- Kill:
  - the desktop raster arms (`docs/results-wide-stores.md`) do not
    regress outside their spread, since a generic pixel type can lose
    the vectorised row forms;
  - if they do, the device canvas is a separate small renderer sharing
    the SDF and blend functions, and the desktop one is left alone.
- Index arithmetic that wraps on 32-bit (R-g-robust-7) is fixed here and
  shown under the `i686` target, which is installed.
- Gate: a parity test between the device canvas and the desktop canvas
  on the commands they share, with the measured difference printed
  beside its bound.

**T92.42 — the baked face draws** (R-g-emb-10, R-g-text-11). A blitter
for `BakedFace` onto T92.41's canvas, a baker a consumer can run on
their own face, and a glyph record smaller than 24 B if the arm shows it
matters.

**T92.43 — partial update on a device, assembled** (R-g-emb-4). No
firmware links `Streaming` or `Recording`, and `Recording` learns the
damage only after drawing.
- Build `firmware_partial`: a fixture that redraws only what changed
  into a line buffer, on T92.30's driver and T92.41's canvas.
- Measure its flash and RAM against the full-redraw firmware, and the
  bytes sent to the panel for a caret blink and for one label change.
- Kill: if retention's RAM exceeds a full-frame line-buffer redraw's
  cost on the reference panel size, the claim in `docs/plan-embedded.md`
  is corrected to say so and the mechanism is documented as a desktop
  one.
- Gate: the fixture joins `just firmware` and the 80 KB ceiling.

**T92.44 — what a small tree pays for** (R-g-emb-7, R-g-widgets-5,
R-g-emb-12).
- One text field is about a quarter of the firmware, and its desktop
  editing cannot be switched off. Split the editing set behind a
  feature. Show with `firmware-delta`.
- `Tree`, `Pagination`, `RangeSlider` and the pickers need `alloc` only
  by where their module sits. Move them. Show: each builds for
  `thumbv7em` without `alloc`.

**T92.45 — say what the embedded tier is** (R-g-emb-13, R-g-robust-4).
The FPU requirement and "bring your own renderer" are in a plan doc
while the book presents embedded as the home target. Until Phase D
closes, the book says what is true. The `alloc` tier's behaviour on
heap exhaustion is stated where the tier is described. A second MCU
class (a target without an FPU, or without atomics) is type-checked
here if its target installs; what breaks is recorded as findings, not
fixed in this task.

**Close group 4: Phase D.**

### Phase E — mobile starts

After A (fonts), B (features) and C (the driver). This machine has the
Android targets, `cargo-apk`, `cargo-ndk` and an SDK directory. Whether
an emulator can run is the first thing T92.50 finds out, and D3 decides
what happens if it cannot.

**T92.50 — the window starts on Android** (R-g-mob-1). The event loop is
built without the handle Android requires, and no entry point accepts
one.
- Show: an example packaged for Android that reaches its first frame on
  an emulator, driven through the agent over a forwarded port. Red
  today: a panic before the first frame.
- Gate: a `mobile-drive` leg in `just live`, which skips with 77 where
  no emulator exists.

**T92.51 — hover is cleared** (R-g-mob-8). A tapped control keeps its
hover shade after the finger lifts, and so does a control the pointer
left the window over. Desktop-showable: a pump with a pointer-left event
and a pixel check on the shade.

**T92.52 — the input method follows focus** (R-g-desk-4, R-g-mob-4). It
is enabled for the life of every window, so a shortcut typed at a button
can be captured into a composition, and the soft keyboard is up at
launch.
- Show: headless, the session's "wants text input" answer follows focus
  between a button and a text field; the window calls
  `set_ime_allowed` on the change. Live, once, under Xephyr with the
  agent's focus method.

**T92.53 — insets** (R-g-mob-5). Layout fills the whole screen, under
the status bar, the cutout and the soft keyboard.
- A host-supplied inset rect that the root lays out inside, with the
  background still painting under it. Desktop-showable with a synthetic
  inset. `Style` must not grow (the inset is the host's, not a node's).

**T92.54 — lifecycle, and errors instead of aborts** (R-g-mob-9,
R-g-mob-12, R-g-desk-9, R-g-robust-3).
- Suspend, resume and memory-pressure reach the session and the
  application. M89's resume leg is the starting point.
- The software present path panics on any surface error and `run`
  cannot return one. It reports a dropped frame as the GPU path does,
  and `run` returns a `Result`.
- Show: a surface stub that fails once. Red today: a panic.

**T92.55 — the backend on a phone** (R-g-mob-6, R-g-mob-10, R-g-gpu-1).
- The software backend repaints and converts every pixel every frame on
  Android. Depends on T92.66.
- The shapes pipeline needs fragment-stage storage buffers, with no
  capability check before falling back. Add the check; whether a
  GLES 3.0 path is built is recorded as a follow-up with its measured
  share of devices unknown.

**T92.56 — touch sizes** (R-g-widgets-7, R-g-mob-11). Row and cell
metrics are compile-time constants below touch-target size. They become
style, or a density the host sets. `Style` growth is the stop.

**Close group 5: Phase E.** If D3 leaves no emulator, the group closes
with T92.50 and T92.55 as `fixed-unshown`, and says so in its row.

### Phase F — work proportional to the change

Each task builds its arm first (protocol rule 1). Any of these may close
as `measured`.

**T92.60 — a size change in a column** (R-g-frame-1). The one S2 on the
frame path. A child's main-axis maximum is what earlier siblings left,
so one size change makes every later sibling's limits differ, and the
relayout boundary and the text memo both miss.
- Arm: a column of 100 labels, the first gains a line. Count measure
  calls, and time layout, under `Boundaries` and `Everything`.
- Fix: skip when the minimum and cross limits are equal and the cached
  size is under both the old and new maximum; key the text memo on wrap
  width.
- Kill: the invalidation oracle against `Everything` stays green on
  every existing leg, and the arm's unchanged-frame row does not slow
  down outside its spread. This is the place M25/T25.0 and M26/T26.1
  went wrong, so the oracle's session must include the arm's scenario.

**T92.61 — many marks** (R-g-frame-2, plausible). `is_clean` scans up to
256 unsorted ranges per container. Arm: 1 to 255 disjoint marks against
`Everything`. Build only if a crossover exists below the cap.

**T92.62 — an event that changes nothing** (R-g-frame-3, R-g-frame-4,
R-g-api-3). A hover change runs place and paint when no node involved
shows hover; an unsplit application marks everything for any consumed
event; a value widget has no change notification, so polling it marks
the tree. Arm first for each; M29's grid fixture is the place.

**T92.63 — the rest of the frame path** (R-g-frame-6, R-g-frame-7,
R-g-frame-9). Three nested `dyn Painter` wrappers, `List` being O(N),
and a cascade that compares strings per node per rule. Each is recorded
with a ceiling by M26's Phase D method: measure what removing it could
save at most, and build only above the arm's spread.

**T92.64 — blending by rows** (R-g-raster-4, R-g-raster-8). The S2 in
the renderer. Translucent fills, gradients, images, glyphs and path
masks go one bounds-checked pixel at a time; the row form exists only
for shadows.
- Arm: a full-window translucent fill, a paragraph of text and an
  opaque axis-aligned image, at 1080p.
- Kill: byte-identical output to the per-pixel path on every golden and
  on `parity.rs`, and `banded.rs` still splits.

**T92.65 — the renderer's smaller costs** (R-g-raster-2, R-g-raster-6,
R-g-raster-7, R-g-raster-9). Image stores turning threading off for
every frame; no overdraw avoidance; the border ring's row scan; the
blur's column pass. Ceiling first, as in T92.63.

**T92.66 — raster follows our damage, not the buffer's age**
(R-g-desk-1). The canvas is the framework's own retained frame, yet the
region rastered is taken from the surface buffer's age: a whole-window
re-raster every frame on macOS, two frames' damage on Wayland.
- Show: headless, a surface stub that reports age 0 every frame. Count
  pixels rastered for a caret blink. Red today: the whole window.
- T91's buffer-age gate (Phase A of M91) is the guard: presenting must
  still cover what the buffer lacks.

**T92.67 — pacing knows whether anyone is looking** (R-g-desk-6,
R-g-desk-7, R-g-desk-10).
- An animating window keeps rastering and presenting while occluded or
  minimised. Show: `present-rate` with the window unmapped. Red today:
  the display rate.
- Input-driven frames above the display rate (plausible): measure with
  a synthetic 1 kHz pointer first.
- The X11 expose workaround applied on every platform.

**T92.68 — the window loop's own costs** (R-g-desk-11, R-g-desk-13).
The clipboard opened at start-up and read on the UI thread; a per-frame
allocation and stderr output. `alloc_gate.rs` gains a window-loop arm.

**T92.69 — text widgets that redo their work** (R-g-widgets-1,
R-g-widgets-2, R-g-widgets-3, R-g-text-10). Seven widgets shape on every
layout with no memo; `RichText` and `Markdown` re-place the whole
document and paint every span, on or off the surface. Arm: M87's 64 KB
Markdown document, scrolled. K87's figures are the baseline.

**T92.70 — a large document's bookkeeping** (R-g-text-9, R-g-widgets-10,
R-g-mem-10, R-g-text-6). `Cluster.line` is a `u16` whose overflow
behaves three ways, and a `TextArea` keeps cluster data twice. The
overflow is a correctness fix and is shown with a 70,000-line document;
the duplicate is measured first.

**T92.71 — caches with a knob** (R-g-text-7, R-g-mem-9, R-g-robust-6).
The glyph cache's fixed limits and reset-everything policy; animated
images decoded whole up front under a fixed 256 MiB cap. Limits become
the consumer's, with today's values as defaults.

**T92.72 — widget odds** (R-g-widgets-6, R-g-widgets-9, R-g-widgets-12,
R-g-widgets-13). Pickers allocating in paint, a toast countdown that can
only run at display rate, three dropdown implementations, a tick drawn
as thirteen rects.

**Close group 6: Phase F.**

### Phase G — the GPU backend

**T92.80 — device loss** (R-g-gpu-2). No handling, and no run-time path
back to the software canvas. Show: lavapipe with a forced device loss
if wgpu exposes one, otherwise an injected error from the present path.
Depends on T92.22, since without the software feature there is nothing
to fall back to and the caller must be told.

**T92.81 — the consumer's device and settings** (R-g-gpu-3, R-g-gpu-5,
R-g-gpu-12). Backends, power preference, present mode and frame latency
are hard-coded, and `Gpu` cannot be built on a caller's device.

**T92.82 — GPU costs** (R-g-gpu-4, R-g-gpu-8, R-g-gpu-9, R-g-gpu-10,
R-g-gpu-13). Atlas churn under an animating path, window-sized glass
targets that ignore damage, 36 extra taps for a per-panel constant, two
submissions a frame, a 96-byte instance. Ceiling first; measured on the
reference GPU, with lavapipe's figure recorded and not judged (K83a's
ruling).

**Close group 7: Phase G.**

### Phase H — the consumer's API

**T92.90 — a row bind reaches application state** (R-g-api-1). The S2 in
the API. A repeater's bind is `fn(&mut T, usize)`, so the showcase
itself uses a thread-local, which the `alloc` tier does not have and two
windows of one program share.
- This is `docs/events-decision.md` rule 3's territory: a bind cannot
  capture. The design gives the bind the state by reference, as handlers
  already get it.
- Show: the showcase's sidebar without its thread-local, and two hosts
  of one program in one test thread whose lists differ.
- Kill: T29.5's repeater allocation arm stays at zero, and the grid's
  frame does not move outside its spread.

**T92.91 — wrapper tables sized to their content** (R-g-trait-1).
Hand-written wrappers pad their const tables to 256 entries, about
20 KB of rodata per distinct instantiation by the reviewer's reading.
- Measure first: rodata per wrapper instantiation in `binsize` and in
  one firmware. Then size them from the child's `NODE_COUNT`.

**T92.92 — options that are data** (R-g-api-4, R-g-widgets-4). Option
widgets take `&'static str` only and truncate silently at small caps. A
truncation becomes a lint (`W10xx`), and options become owned data.

**T92.93 — signatures that cannot grow** (R-g-trait-11, R-g-trait-12,
R-g-api-2). `Event::Scroll` carries only `dy`; `Renderer` cannot express
damage or resources; the derive refuses generic structs. All three are
breaks, which D4 allows.

**T92.94 — the documents an extender needs** (R-g-api-11, R-g-api-12,
R-g-trait-9, R-g-raster-13). The custom-widget chapter cannot be
followed to a compiling widget, and navigation by enum switch is
undocumented. The chapter's widget becomes a tested snippet, and a
hand-written container gets a public path that needs no hidden helper.

**T92.95 — the agent endpoint in a shipped binary** (R-g-robust-1,
R-g-robust-2). Nothing ties the endpoint to dev builds, the flagship
examples serve it on a fixed port in release, and `app.copy` returns the
system clipboard over it. It binds loopback only (M39), so this is
local exposure. The endpoint becomes opt-in per run, and clipboard
methods need a second opt-in.

**T92.96 — robustness odds** (R-g-robust-5, R-g-robust-8, R-g-robust-9,
R-g-robust-10). The loader-side allocator rule for hot reload, an
allocation sized by the library before the ABI stamp is checked, an
infinite `dt`, and non-finite layout caught only in debug builds.

**T92.97 — publishable** (R-g-api-13, R-g-deps-8, R-g-deps-9,
R-g-deps-11, R-g-deps-4, R-g-deps-10). Licence texts, `rust-version`,
`[workspace.dependencies]`, and `cargo-deny` checking licences, bans and
sources. Whether to publish at all is D10; these are worth doing either
way. R-g-deps-10 reopens a recorded decision (`rfd`'s `gtk3`) on changed
facts, which is D12.

**Close group 8: Phase H.**

## 3. Order and closes

Each group closes on its own `just ci-verify <sha>`, run on a quiet
machine (T92.0 says why), and its row here records the SHA.

| Group | Phases | Depends on | Close |
|---|---|---|---|
| 0 | 0 | — | not started |
| 1 | A (fonts) | 0 | not started |
| 2 | B (features) | T92.14 for T92.22 | not started |
| 3 | C (the driver) | 0 | not started |
| 4 | D (embedded) | 3, and T92.2 | not started |
| 5 | E (mobile) | 1, 2, 3; T92.66 for T92.55 | not started |
| 6 | F (speed) | 0, 1 | not started |
| 7 | G (GPU) | T92.22 | not started |
| 8 | H (API) | — | not started |

Groups 1, 2, 3 and 6 are independent of each other after group 0 and can
run in either order. The recommended order is 0, 1, 2, 3, 4, 5, 6, 7, 8:
fonts and features first because they are the cheapest large wins and
mobile needs both, then the driver because embedded and mobile both
stand on it.

**Stop rule for the whole plan.** After groups 0 to 3, re-run the
review's verdict table (results §2) against the code. If "partly met"
has not moved for the goals those groups serve, the plan's premise is
wrong and it is revised before group 4.

## 4. Decisions — five DECIDED 2026-11-16, seven OPEN

The open ones each have a recommendation. Tasks that wait on one say
so.

- **D1 — may this plan add a crate?** The iced roadmap's D1 was "no new
  crate". The driver (T92.30) and a device canvas (T92.41) each have a
  natural home in one. **DECIDED: yes, add crates where needed.** The
  plan's default stays the driver in the core if its kill rule holds,
  and a crate for the device canvas.
- **D2 — a bundled fallback face behind a feature** (T92.10), so a
  window never draws blocks. It costs binary size and needs a licence
  that allows redistribution. **DECIDED as recommended: yes, behind a
  feature that is off by default.**
- **D3 — Android showing.** If no emulator runs on this machine, either
  the owner provides a device or image, or mobile findings close as
  `fixed-unshown`. **DECIDED: try the emulator when T92.50 starts.**
- **D4 — API breaks.** Several fixes change public signatures
  (`run` returning a `Result`, `Event::Scroll`, the repeater bind,
  `#[non_exhaustive]`). **DECIDED: breaks are of no consequence. Make a
  breaking change even where it offers only a slight improvement.** So
  nothing is batched, and where a task chose a weaker fix to avoid a
  break, it takes the stronger one (§1).
- **D5 — the comparison harness** (T92.1): vendored into this repository
  or kept beside it, and which embedded framework is the comparison.
  **DECIDED as recommended: in the repository, outside the default
  workspace members; LVGL as the embedded arm.**
- **D6 — is the web a target?** No manifest names it and no doc decides
  against it. *Recommended: record it as out of scope for M92.*
- **D7 — defaults after T92.20.** *Recommended: unchanged (X11 and
  Wayland both on), so no consumer's build changes without asking.*
- **D8 — feature renames** (`truetype`, `agent` in the shell).
  *Recommended, changed by D4: rename them outright, with no alias.*
- **D9 — ship profiles in the workspace** (T92.2) and name one as the
  recommended release profile. *Recommended: yes, both.*
- **D10 — is publishing a goal?** T92.97's hygiene is worth doing either
  way. *Recommended: not in M92.*
- **D11 — a `Future` seam for background work** (T92.31). *Recommended:
  not built; recorded with what it would need.*
- **D12 — reopen `rfd`'s `gtk3` choice** on the reviewer's changed facts
  (R-g-deps-10, plausible). *Recommended: measure once in T92.97, decide
  on the number.*

## 5. What this plan does not do

- **It does not fix the 30 findings the skeptics set aside** (results
  §6), nor reopen what AGENT.md records as decided against on
  measurement.
- **It does not prove Windows, macOS, Wayland or iOS work.** T92.24
  makes their code compile in CI. Running them needs machines this
  repository does not have.
- **It does not answer the critic's open questions** on energy,
  input-to-photon latency against other frameworks, a screen reader end
  to end, 100,000-node trees or compile time as a tree grows. Each
  needs its own measurement, and T92.1 is where the first two would
  attach.
- **It does not review what nobody read**: the derive generator, the
  a11y adapter and the agent crate's 5,707 lines had no reviewer
  (results §5).
- **It does not touch M62 to M64**, the `.lss` milestones, which stay
  queued as they are.

## 6. What the review of this plan found

**Reviewed 2026-11-16, not yet revised.** Seven lenses, a skeptic
each: 93 findings, none refuted (14 blocking, 67 should-fix, 12 nits).
`docs/results-plan-review-m92.md` has every finding with its evidence
and its proposed revision. The tasks above still read as first written,
so **none of the blocking ones may be started as it stands.**

The blocking findings, which repeat across lenses and come to nine
distinct tasks:

- **P-goal-3, T92.1:** The LVGL arm is scheduled before the framework can draw a pixel, and this machine has no C toolchain for the target.
- **P-kill-4, T92.43:** The kill compares RAM with a "cost" of unstated unit; read as RAM against RAM it always fires.
- **P-pa-1, T92.23:** The D7 gate cannot be run on the default feature set: it is an agent drive.
- **P-pa-2, T92.13:** The close condition is measured where the duplicate is zero by construction.
- **P-pc-1, T92.31:** Timers/Outbox/Subs are not std-gated 'only by module placement', and a subscription cannot tick below std.
- **P-pc-4, T92.43:** The kill rule compares RAM with an undefined 'cost', and the caret-blink measurement is 100% by Streaming's own design.
- **P-pc-5, T92.52:** The headless Show tests an answer the session already gives, and the live leg cannot observe anything.
- **P-pf-1, T92.60:** The proposed skip condition is unsound: three layouts change under a maximum the cached size never reached.
- **P-pf-3, T92.64:** The kill rule's byte-identity is held by goldens and a parity test that contain none of the arm's scenes.
- **P-pf-5, T92.67:** An unmapped X11 window never receives Occluded, so the Show stays red after a correct fix.
- **P-show-1, T92.11:** The arm cannot see the font heap, and the kill rule compares two different sets of faces.
- **P-show-2, T92.52:** The headless showing is green today; the defect is in a call nothing observes.
- **P-show-3, T92.67:** The unmapped-window leg cannot run here and would stay red after a correct fix.
- **P-show-4, T92.23:** The D7 gate cannot run without the agent and never looks at the navigation.

What the should-fix findings say about the plan's shape:

- **Order.** Group 5 depends on T92.66, which is in group 6, and
  T92.31 is ordered after the task that needs it.
- **Size.** T92.14, T92.30 and T92.41 are each a milestone written as
  one task, with other groups resting on their outcome and no fallback
  if their kill rule fires.
- **The stop rule cannot fire.** It re-runs a judgment, and groups 0 to
  3 cannot move several of the verdicts it reads.
- **No acceptance measurement per goal.** Nothing at the end measures a
  minimal consumer build for each archetype against a ceiling.
- **Sixteen tasks have no showing**, and about a dozen cost tasks have
  no kill rule, against §1's own rules.
- **D4 is not carried through.** Several tasks still choose the
  compatibility-preserving fix, and D7's reason for keeping defaults is
  the one D4 removed.
- **The appendix does not parse** under `check_review_ledger.py`, and
  thirteen ids are mapped to a task whose text never says what is done
  about them.

## Appendix — every finding, its task and its status

Statuses are M91's: `open`, `fixed`, `fixed-unshown`, `not-reproduced`,
`measured`, `decided-against`, `split`. A fixed row carries its commit.

| Finding | Sev | Task | Status | Note |
|---|---|---|---|---|
| R-g-frame-1 | S2 | T92.60 | open | core-frame-path |
| R-g-frame-2 | S3 | T92.61 | open | plausible; core-frame-path |
| R-g-frame-3 | S3 | T92.62 | open | core-frame-path |
| R-g-frame-4 | S3 | T92.62 | open | core-frame-path |
| R-g-frame-6 | S3 | T92.63 | open | core-frame-path |
| R-g-frame-7 | S3 | T92.63 | open | core-frame-path |
| R-g-frame-9 | S3 | T92.63 | open | core-frame-path |
| R-g-mem-1 | S2 | T92.11 | open | memory-footprint |
| R-g-mem-2 | S2 | T92.12 | open | memory-footprint |
| R-g-mem-3 | S2 | T92.10 | open | memory-footprint |
| R-g-mem-4 | S3 | T92.20 | open | memory-footprint |
| R-g-mem-5 | S3 | T92.2 | open | memory-footprint |
| R-g-mem-7 | S3 | T92.41 | open | memory-footprint |
| R-g-mem-9 | S3 | T92.71 | open | memory-footprint |
| R-g-mem-10 | S3 | T92.70 | open | memory-footprint |
| R-g-mem-11 | S3 | T92.2 | open | memory-footprint |
| R-g-emb-3 | S2 | T92.40 | open | embedded |
| R-g-emb-4 | S2 | T92.43 | open | embedded |
| R-g-emb-5 | S3 | T92.30 | open | embedded |
| R-g-emb-7 | S3 | T92.44 | open | embedded |
| R-g-emb-9 | S3 | T92.2 | open | embedded |
| R-g-emb-10 | S4 | T92.42 | open | embedded |
| R-g-emb-12 | S4 | T92.44 | open | embedded |
| R-g-emb-13 | S4 | T92.45 | open | embedded |
| R-g-mob-1 | S2 | T92.50 | open | mobile |
| R-g-mob-3 | S2 | T92.10 | open | mobile |
| R-g-mob-4 | S3 | T92.52 | open | mobile |
| R-g-mob-5 | S3 | T92.53 | open | mobile |
| R-g-mob-6 | S3 | T92.55 | open | mobile |
| R-g-mob-7 | S3 | T92.24 | open | mobile |
| R-g-mob-8 | S3 | T92.51 | open | mobile |
| R-g-mob-9 | S3 | T92.54 | open | mobile |
| R-g-mob-10 | S3 | T92.55 | open | plausible; mobile |
| R-g-mob-11 | S4 | T92.56 | open | mobile |
| R-g-mob-12 | S3 | T92.54 | open | mobile |
| R-g-desk-1 | S2 | T92.66 | open | desktop-shell-winit |
| R-g-desk-2 | S2 | T92.11 | open | desktop-shell-winit |
| R-g-desk-4 | S2 | T92.52 | open | desktop-shell-winit |
| R-g-desk-5 | S3 | T92.20 | open | desktop-shell-winit |
| R-g-desk-6 | S2 | T92.67 | open | desktop-shell-winit |
| R-g-desk-7 | S3 | T92.67 | open | plausible; desktop-shell-winit |
| R-g-desk-9 | S3 | T92.54 | open | desktop-shell-winit |
| R-g-desk-10 | S4 | T92.67 | open | desktop-shell-winit |
| R-g-desk-11 | S3 | T92.68 | open | desktop-shell-winit |
| R-g-desk-12 | S3 | T92.24 | open | desktop-shell-winit |
| R-g-desk-13 | S4 | T92.68 | open | desktop-shell-winit |
| R-g-raster-2 | S3 | T92.65 | open | software-raster |
| R-g-raster-3 | S3 | T92.41 | open | software-raster |
| R-g-raster-4 | S2 | T92.64 | open | software-raster |
| R-g-raster-5 | S3 | T92.14 | open | software-raster |
| R-g-raster-6 | S3 | T92.65 | open | software-raster |
| R-g-raster-7 | S3 | T92.65 | open | software-raster |
| R-g-raster-8 | S3 | T92.64 | open | software-raster |
| R-g-raster-9 | S3 | T92.65 | open | plausible; software-raster |
| R-g-raster-11 | S4 | T92.22 | open | software-raster |
| R-g-raster-12 | S4 | T92.41 | open | software-raster |
| R-g-raster-13 | S4 | T92.94 | open | software-raster |
| R-g-gpu-1 | S3 | T92.55 | open | plausible; gpu-backend |
| R-g-gpu-2 | S2 | T92.80 | open | gpu-backend |
| R-g-gpu-3 | S3 | T92.81 | open | gpu-backend |
| R-g-gpu-4 | S3 | T92.82 | open | gpu-backend |
| R-g-gpu-5 | S3 | T92.81 | open | gpu-backend |
| R-g-gpu-6 | S3 | T92.21 | open | gpu-backend |
| R-g-gpu-8 | S3 | T92.82 | open | gpu-backend |
| R-g-gpu-9 | S3 | T92.82 | open | gpu-backend |
| R-g-gpu-10 | S4 | T92.82 | open | gpu-backend |
| R-g-gpu-11 | S4 | T92.22 | open | gpu-backend |
| R-g-gpu-12 | S4 | T92.81 | open | plausible; gpu-backend |
| R-g-gpu-13 | S4 | T92.82 | open | gpu-backend |
| R-g-feat-2 | S3 | T92.20 | open | feature-flags |
| R-g-feat-4 | S3 | T92.23 | open | feature-flags |
| R-g-feat-5 | S3 | T92.25 | open | feature-flags |
| R-g-feat-7 | S3 | T92.24 | open | feature-flags |
| R-g-feat-8 | S4 | T92.25 | open | feature-flags |
| R-g-feat-9 | S3 | T92.23 | open | feature-flags |
| R-g-feat-10 | S4 | T92.25 | open | feature-flags |
| R-g-feat-11 | S3 | T92.21 | open | feature-flags |
| R-g-feat-14 | S4 | T92.25 | open | plausible; feature-flags |
| R-g-trait-1 | S2 | T92.91 | open | trait-architecture |
| R-g-trait-2 | S2 | T92.10 | open | trait-architecture |
| R-g-trait-3 | S3 | T92.14 | open | trait-architecture |
| R-g-trait-6 | S3 | T92.30 | open | trait-architecture |
| R-g-trait-7 | S3 | T92.32 | open | trait-architecture |
| R-g-trait-8 | S3 | T92.23 | open | trait-architecture |
| R-g-trait-9 | S3 | T92.94 | open | trait-architecture |
| R-g-trait-10 | S3 | T92.20 | open | trait-architecture |
| R-g-trait-11 | S3 | T92.93 | open | trait-architecture |
| R-g-trait-12 | S3 | T92.93 | open | trait-architecture |
| R-g-trait-13 | S4 | T92.25 | open | trait-architecture |
| R-g-api-1 | S2 | T92.90 | open | public-api-consumer |
| R-g-api-2 | S3 | T92.93 | open | public-api-consumer |
| R-g-api-3 | S3 | T92.62 | open | public-api-consumer |
| R-g-api-4 | S3 | T92.92 | open | public-api-consumer |
| R-g-api-7 | S2 | T92.23 | open | public-api-consumer |
| R-g-api-8 | S3 | T92.32 | open | public-api-consumer |
| R-g-api-10 | S3 | T92.20 | open | public-api-consumer |
| R-g-api-11 | S3 | T92.94 | open | public-api-consumer |
| R-g-api-12 | S3 | T92.94 | open | public-api-consumer |
| R-g-api-13 | S4 | T92.97 | open | public-api-consumer |
| R-g-api-14 | S3 | T92.25 | open | public-api-consumer |
| R-g-text-1 | S2 | T92.10 | open | text-stack |
| R-g-text-2 | S2 | T92.12 | open | text-stack |
| R-g-text-3 | S2 | T92.11 | open | text-stack |
| R-g-text-4 | S3 | T92.14 | open | text-stack |
| R-g-text-6 | S3 | T92.70 | open | text-stack |
| R-g-text-7 | S3 | T92.71 | open | text-stack |
| R-g-text-8 | S3 | T92.13 | open | text-stack |
| R-g-text-9 | S3 | T92.70 | open | text-stack |
| R-g-text-10 | S3 | T92.69 | open | text-stack |
| R-g-text-11 | S3 | T92.42 | open | text-stack |
| R-g-widgets-1 | S3 | T92.69 | open | widgets-crate |
| R-g-widgets-2 | S3 | T92.69 | open | widgets-crate |
| R-g-widgets-3 | S3 | T92.69 | open | widgets-crate |
| R-g-widgets-4 | S3 | T92.92 | open | widgets-crate |
| R-g-widgets-5 | S3 | T92.44 | open | widgets-crate |
| R-g-widgets-6 | S3 | T92.72 | open | widgets-crate |
| R-g-widgets-7 | S3 | T92.56 | open | widgets-crate |
| R-g-widgets-8 | S3 | T92.23 | open | widgets-crate |
| R-g-widgets-9 | S3 | T92.72 | open | widgets-crate |
| R-g-widgets-10 | S3 | T92.70 | open | widgets-crate |
| R-g-widgets-12 | S4 | T92.72 | open | widgets-crate |
| R-g-widgets-13 | S4 | T92.72 | open | widgets-crate |
| R-g-robust-1 | S3 | T92.95 | open | robustness-safety |
| R-g-robust-2 | S3 | T92.95 | open | robustness-safety |
| R-g-robust-3 | S3 | T92.54 | open | robustness-safety |
| R-g-robust-4 | S3 | T92.45 | open | robustness-safety |
| R-g-robust-5 | S3 | T92.96 | open | robustness-safety |
| R-g-robust-6 | S3 | T92.71 | open | robustness-safety |
| R-g-robust-7 | S4 | T92.41 | open | robustness-safety |
| R-g-robust-8 | S4 | T92.96 | open | robustness-safety |
| R-g-robust-9 | S4 | T92.96 | open | robustness-safety |
| R-g-robust-10 | S4 | T92.96 | open | robustness-safety |
| R-g-deps-1 | S2 | T92.20 | open | deps-build |
| R-g-deps-2 | S3 | T92.2 | open | deps-build |
| R-g-deps-3 | S3 | T92.2 | open | deps-build |
| R-g-deps-4 | S3 | T92.97 | open | deps-build |
| R-g-deps-5 | S3 | T92.24 | open | deps-build |
| R-g-deps-6 | S3 | T92.25 | open | deps-build |
| R-g-deps-7 | S3 | T92.22 | open | deps-build |
| R-g-deps-8 | S3 | T92.97 | open | deps-build |
| R-g-deps-9 | S3 | T92.97 | open | deps-build |
| R-g-deps-10 | S4 | T92.97 | open | plausible; deps-build |
| R-g-deps-11 | S4 | T92.97 | open | deps-build |
| R-g-critic-1 | S2 | T92.1 | open | the critic's own, unverified |
| R-g-critic-2 | S3 | T92.31 | open | the critic's own, unverified |
| R-g-critic-3 | S3 | T92.33 | open | the critic's own, unverified |
