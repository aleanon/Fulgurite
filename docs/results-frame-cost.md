# Results: frame cost and input latency of the live window

**Date:** 2026-09-03. **Machine:** i9-13900KF, governor `powersave`
(the reference machine in `justfile`). **Subject:** `examples/
counter-window`, 440×520, `truetype` feature, Noto Sans. Per-stage
numbers from `FULGURITE_PROFILE=1 just tally-frame 12` (median of 50);
live numbers from `app.perf` over the last 128 frames after 140 agent
clicks (`scripts/ui_check.py latency`).

## The report that started it

"Response time from clicking a button to it reacting is very slow —
almost a second." Layout and paint were 1 µs. Nothing the agent could
see explained it: `app.perf` reported layout and paint only.

## Where the time went

| stage (dev build, before) | µs | after | notes |
|---|---:|---:|---|
| pump (layout + paint) | 1 | 1 | memoised; not the problem |
| clear | 3 411 | 96 | dev-profile fix |
| render: rounded rects | **184 388** | 201 | 26 cmds → 8; SDF shadow; span fills; AA corners |
| render: text | 595 | 20 | clip per glyph, not per pixel |
| blit RGBA → 0RGB | 1 863 | 69 | moved into the shell |
| **redraw** | **~190 000** | **~800** | |

Release-build figures for the same stages, before: render 5 263 µs;
after: 757 µs. The dev build is now the release build for this work.

Three causes, in order of size:

1. **The shadow was 18 translucent rounded rects.** Each was sampled
   per pixel against corner circles and blended through a
   bounds-checking `blend`. 97% of the frame. Now `Cmd::Shadow` — one
   command, one pass over the bounding box, alpha from the signed
   distance to the rounded rect with a quadratic falloff. Pixels more
   than 1 px inside the shape are skipped; what cast the shadow paints
   over them next.
2. **An unoptimised rasteriser.** `cargo run` is a dev build. With
   `opt-level = 3` on `fulgurite-shell` and `fontdue`, `clear` was
   still 800 µs, because `debug-assertions` also switch on std's
   `ub_checks` inside every slice operation the inner loops are made
   of. With both off for those two packages: 96 µs, equal to release.
   The core, the macros and the examples remain debug-built.
3. **Per-pixel work where per-row would do.** `fill_rounded_within`
   tested every pixel of a card against the corner circles; now the
   interior rows are spans (opaque spans are written, not blended) and
   only the four corner squares are sampled. Glyphs were clipped one
   pixel at a time; now once per glyph.

## Live, warm (128-frame window)

| | p50 | p95 | max |
|---|---:|---:|---:|
| frame (drain → presented) | 1.05 ms | 2.33 ms | 3.98 ms |
| render | 0.94 ms | 2.12 ms | 3.82 ms |
| present | 0.12 ms | 0.44 ms | 0.46 ms |
| **input → presented** | **2.22 ms** | **4.36 ms** | **7.63 ms** |

Budgets (`.claude/skills/verifying-apps/SKILL.md`): frame ≤ 16 ms,
input → presented ≤ 100 ms. **Verdict: pass, by 7× and 13× at p95.**

The first ~5 frames after launch render at 4.7 ms — cold clocks on a
`powersave` governor and first-touch of the pixel buffer. A latency
check reads the warm window: `ui_check.py latency` clicks first.

## M8b — incremental raster (2026-09-04)

The round above made a *full* frame cheap. M8b stops drawing the parts
that did not change. Same machine and method.

| stage, one click on the tally | full frame (M8b in) | partial |
|---|---:|---:|
| clear | 96 µs | **4 µs** |
| render | 478 µs | **25 µs** |
| blit | 69 µs | **6 µs** |

Damage for a count change is the value label: `[175, 143.5, 265,
247.5]`, **9 360 px of 228 800** — 4% of the frame.

Live, warm (128 frames, 140 agent clicks):

| | before M8b | after | budget |
|---|---:|---:|---:|
| frame p50 | 1.05 ms | **0.084 ms** | — |
| frame p95 | 2.33 ms | **0.154 ms** | 0.2 ms (T8b.3) |
| render p95 | 2.12 ms | 0.089 ms | — |
| input → presented p50 | 2.22 ms | **0.838 ms** | — |
| input → presented p95 | 4.36 ms | **1.421 ms** | 3 ms (T8b.3) |
| damaged px p50 | 228 800 | **9 464** | — |

**Verdict: both T8b.3 gates pass.** A click frame is 15× cheaper than
before M8b and 30× cheaper than at the start of 2026-09-03.

### The shadow, a second time

Profiling the partial path found the shadow was **586 µs of an 811 µs
full render** — one command, 72%. `shadow_within` computed the signed
distance for every pixel in the shape's bounding box and then discarded
the ~83% that fell inside the card. The rounded rect *is* its
inset-by-`radius` rect dilated by `radius`, so every pixel in that inset
rect is at distance ≤ −radius and cannot contribute: it is skipped
structurally now, by advancing `x` past it, with no arithmetic at all.
Full render 811 → 478 µs. The lesson is the same one this document
opened with — the expensive command was found by measuring per command
class, not by reading the code.

**Still the largest command, 2026-09-09** (`docs/results-simd.md`). The
skip took it from 72% of a full render to about half, not to a tenth —
a claim that had drifted into `software.rs`'s comment and is corrected
there. Two later passes brought it to 180 µs of a 270 µs render, 67%,
and it remains the one worth attacking. **The measurement per command
class had a hole in it the whole time:** `just profile`'s full-render
breakdown reported `rect`, `rounded_rect` and `text` and omitted
`Shadow`, so its rows summed to 86 of 346 µs and the largest class was
invisible in exactly the tool this section credits for finding it.

### Correction, same day: `no damage, no frame` was wrong

T8b.4 said "a redraw whose diff is empty presents nothing", and the
first implementation returned before the present. **It emptied the
window.** `RedrawRequested` is not only ours: X11 sends it on *expose*
— when the window is mapped, uncovered or moved — and an expose means
the display server has lost the content, which the application's own
damage knows nothing about. Skipping the present left whatever was in
the shared-memory segment on screen, which was another window's pixels.

The fix separates two questions that the first version conflated:

- the **buffer** needs only the damage written into it, because at
  `age >= 1` it already holds the frame presented last, and at age 0 the
  damage is `All` by construction;
- the **present** must be whole, every time, because this redraw may be
  an expose and winit 0.30 does not say which kind it is.

So `blit_0rgb_within(damage)` then `present()`. What T8b.4 actually
saves is the raster, which is the expensive half: render p95 0.089 ms
against present p95 0.039 ms. Costs after the correction — frame p50
**0.084 ms**, p95 **0.154 ms**; input → presented p50 0.838 ms, p95
1.421 ms — so both T8b.3 gates still hold.

**Why no test caught it.** Every check read the *canvas*:
`ui.screenshot` returned the renderer's buffer, and `ui.lint`,
`ui.lastChange` and the whole of `scripts/ui_check.py` are downstream of
that. Nothing between the canvas and the display server — the blit, the
damage rect, the present, the buffer age — was observable at all. That
gap is now `ui.screenshot { source: "surface" }`, which reads the window
back through `softbuffer::Surface::fetch`, and `ui_check.py presented`,
which compares the two. Re-injecting the bug makes it fail at 83% of
sampled pixels; softbuffer implements read-back on X11 and Web only, so
elsewhere it reports "not checkable" rather than passing.

### What the numbers say about the design

`Incremental` costs a copy of the display list per frame and a walk over
it. Both are in the p50 above, and `shell/tests/alloc_gate.rs` asserts
the copy allocates **zero** bytes in steady state once its buffers have
grown — the same standard every other path is held to.

The oracle held: `shell/tests/damage_oracle.rs` renders the tally at
every count from −12 to +12 both ways and compares the full pixel
buffers, plus a buffer-age case where a two-frame-old surface is redrawn
from two frames of unioned damage. That test is why the retention is a
type parameter and not a cargo feature: both paths must be alive in one
process to compare them (`docs/plan-architecture-v2.md` T8b.0).

## What the round also found (fixed in the same commit)

- **Text 4 px low in every button.** `Button` never measured its
  label: width was `0.62 em × chars`, the text box `font_size` tall;
  glyphs are placed from the line top, so the run landed low. Now
  measured (memo keyed on limits, size, weight, label hash) and the
  line box is centred — then shifted so the *cap height* is centred
  (`text::cap_shift`), from where the layout actually puts an `H`, not
  from the face's metrics: the bitmap sits a pixel below the metric
  baseline (`tests/glyph_placement.rs`). Residual: +1 px, inside the
  ±2 px budget.
- **Hard-edged corners.** Coverage was a binary in-or-out per pixel.
  Now a 1 px ramp from the distance to the corner circle.
- **White on the accent blue: 3.7:1.** Under WCAG AA's 4.5:1 for
  16 px text. Accent darkened two steps: 5.0:1.
- **The audit measured with `BlockMetrics`** while the window laid out
  with Noto, reporting every button truncated. `Agent::set_text_measure`
  installs the host's measurer. `Label::probe` also measured at 16 px
  regular with no padding; `Button` had no `probe` and would have
  poisoned its new memo (the F2.1 scar).
- **`frame_done` was never called by the window**, so `ui.lastChange`,
  `ui.lint` and `app.perf` described nothing. Called after present.

## Not fixed, recorded

- ~~**No press or hover feedback.**~~ **Fixed 2026-09-04 (M9/C6).**
  `NodeState` carries `pressed`, `hovered` and `focused`; `dispatch`
  sets them; `record_painted` resolves `Style::pressed_dim`/`hover_dim`
  into the painted background. `scripts/ui_check.py press` checks it
  live. Left visible rather than deleted: this entry is why the check
  exists.
- **Damage is one rect, not a list of them.** Two changes at opposite
  corners damage everything between. The tally's worst case is a digit
  count changing, which re-centres the label and shifts the card:
  58 368 px, 25% of the frame, against a 9 464 px median. A rect list
  would fix it and is not worth it until a screen exists where it
  matters.

## Idle — what a window costs when nothing happens (M47/T47.8, 2026-09-26)

The figures four comments cite ("the idle frame numbers in this file",
`crates/fulgurite-winit/src/lib.rs`, `crates/fulgurite/src/event.rs`,
`crates/fulgurite/src/anim.rs`). Until M47 this file had none;
`scripts/check_idle_citations.sh`, in `just static`, now refuses a
comment that cites idle numbers from a file with no Idle heading.

**Counts, not clocks.** `scripts/idle_count.sh` (`just idle-count`)
launches `examples/tasks-demo` (release, `Boundaries`) and makes **one
read before and one after** 60 s with no RPC traffic — a read asks for a
frame, so a polled window is never idle (`docs/plan-timers-wake.md`
rule 1). Frames are the agent's frame counter less the first read's own
frame; wakes are the event-loop thread's **voluntary** context switches
from `/proc`; threads are the process's task list, sampled every 50 ms.
*(Changed 2026-11-17, M92/T92.0: until then a wake was the sum of the
voluntary and involuntary counters, and every wake figure in this
section dated before that is such a sum. "What a wake is", below, has
the reason and the measurements.)*

**Run on a private nested X server** (`Xephyr :47`). On the shared `:0`
display, with other windows opening and the pointer moving, the still
window drew 84 and 552 frames in two 60 s runs, all window-system events
(`Resized`, expose, pointer) — a real cost, but not the framework's idle
cost. On `:47` the same binary drew none.

| phase, 60 s | frames | loop-thread wakes | process context switches | threads alive / created |
|---|---:|---:|---:|---|
| still (nothing scheduled) | **0** | 3 | 9 | 4 / 0 |
| a 120 ms timer (500 periods) | **1000** | 2413 | 2916 | 5 / **0** |

- **Both rows are bounds since M91/T91.52** (R-scripts-gates-7): until
  then `scripts/idle_count.py` printed them and asserted nothing, so a
  window waking every 50 ms (301 loop-thread wakes in 15 s, injected)
  or a timer that never started (0 frames in 125 periods) left `just
  live` green. Still: 0 frames and at most 2 + one a 30 s loop-thread
  wakes; the timer: between one and two frames a period, plus the
  fencepost. The daemon's timer leg gained the same floor.
- **Still is zero frames.** `about_to_wait` arms `Wait` when no deadline
  is pending (M47/T47.1), and nothing else asks.
- **A timer costs two frames a period**, not one: the deadline's frame
  ticks the timer and spawns its job; the job's result wakes the loop
  and a second frame applies it. 1000 frames for 500 periods is that
  exactly. Folding the two needs a timer that applies without a job, which
  `docs/plan-tasks.md` §2.4's one-path rule does not want.
- **No thread per firing** (M47/T47.3): the timer phase created no thread
  in 500 firings. Before T47.3 each firing was a `std::thread` (R7-F5).
  *(Corrected 2026-10-15, M91/T91.35: this row said the one new thread
  (4 → 5 alive) was a pool worker started by the subscription's first
  job. Since T91.35 a subscription's job never takes a pool worker; it
  runs on a `fulgurite-sub-N` thread of its own, and the timer's first
  job starts the worker. The thread counts here are as measured before
  that change and were not re-run.)*

### A live `.lss`, polled (M91/T91.43, 2026-10-15)

R-lss-3, decided by D10 (`docs/plan-review-fixes-26ff183.md`): a window
whose sheet is read live (`Program::live_lss`, debug and `reload` builds)
checked the file's modification time only inside a pump, and an idle
window pumps only when something wakes it, so a save showed at the next
pointer motion. The live key now asks to be **polled** every
`LSS_POLL_MS` (250 ms): the window wakes on a `WaitUntil` of its own
(`WindowSlot::poll_at`), asks `Session::poll` (the modification time
against the one last read, no frame), and asks for a frame only when the
file changed. *(Since M100/T100.21, R-o-shell-2: the key is the
modification time and length, and the first poll after each change also
re-reads the file's bytes once, so a second write in one timestamp tick is
seen; a still window's polls read only metadata, as before, and an
unchanged re-read asks for no frame.)*

`just idle-count`'s `lss-still` leg, `fixtures/hot-window` built `agent`
in the dev profile (live by `debug_assertions`), on Xephyr `:73`, 60 s
with no traffic. The leg exits 1 above its bounds:

| phase, 60 s | frames | loop-thread wakes | process context switches | threads alive / created |
|---|---:|---:|---:|---|
| live `.lss`, still — **the poll as first built** (a deadline, so a frame each) | 239 | 487 (8.12/s) | 489 | 4 / 0 |
| live `.lss`, still — **the poll** (240 periods of 250 ms) | **0** (bound 2) | **243** (bound 243: 241 polls with the fencepost, and the two reads') | 245 | 4 / 0 |
| tasks-demo still, no `.lss` (the control) | **0** | 2 | 4 | 4 / 0 |
| tasks-demo, a 120 ms timer (500 periods) | 1000 | 2037 | 2543 | 5 / 0 |

- **The first build held D10 on frames and not on wakes.** It folded the
  poll into the host's deadline, and a passed deadline is a frame: each
  poll cost the deadline's wake and the redraw it asked for, 8.12 loop
  wakes a second against D10's 4. **The poll is a wake of its own now**,
  one a period, and a still window draws nothing.
- **Under the injection** (the poll asks for a frame whatever the file
  says), the leg reads 482 wakes and 239 frames and fails by name ("D10
  FIRED").
- **A save still lands within a poll**: `hot_window_drive.sh`'s `lss`
  leg reads `#value`'s hash once, 2 s after an edit with no input sent,
  and it changed; with the poll never asking for a frame it did not.
- **Without a live sheet nothing changed**: the control's still phase is
  0 frames, as before, and a release window without `reload` never makes
  its sheet live, so it never polls.

### What a wake is, and which interval it is counted over (M92/T92.0, 2026-11-17)

M91's close read the `lss-still` leg at 64 wakes against a bound of 63
in two CI runs taken beside a review's agents, and at 62 in three
standalone runs. The bound is `periods + 1 + 2` (the fencepost and the
two reads' own) and has no slack. `scripts/idle_count.py` summed the loop
thread's voluntary and involuntary context switches and had never
printed them apart, so the cause was not known. Each leg now prints both
counters, the time of each counter read, and the 1-minute load.

All runs below are the `lss-still` leg alone, 15 s (60 periods, bound
63), `fixtures/hot-window` built `agent` in the dev profile, on a private
Xephyr `:74`, while three other agents built in the same checkout. The
load is the 1-minute figure at the second read.

| run | voluntary | involuntary | sum | periods, bound | load | sum against bound (the old rule) | voluntary against bound (the rule now) |
|---|---:|---:|---:|---|---:|---|---|
| as it stood, counters printed | 61 | 4 | 65 | 60, 63 | 23.9 | **over** (the leg fired) | within |
| 0.6 s injected before the counter read, periods from the sleep | 64 | 0 | 64 | 60, 63 | 13.4 | **over** (the leg fired) | **over** |
| the same injection, periods from the counter reads | 64 | 3 | 67 | 62, 65 | 12.6 | over (the leg fired) | within |
| window and one busy loop pinned to core 5, three tries | 62, 63, 62 | 0, 0, 0 | 62, 63, 62 | 60, 63 | 9.9, 6.3, 10.1 | within | within |
| pinned with the busy loop and eight tasks waking every 0.5 ms | 61 | 1 | 62 | 60, 63 | 11.8 | within | within |
| the same, on the script as it is now, two runs | 63, 61 | 1, 1 | 64, 62 | 60, 63 | 5.7, 3.4 | **over** on the first | within (both passed) |
| unpinned, as it is now | 62 | 1 | 63 | 60, 63 | 2.0 | within | within (passed) |
| the poll at 100 ms instead of 250 (injected, 10 Hz) | 153 | 3 | 156 | 60, 63 | 3.4 | over | **over** (the leg fired, 153 against 63) |

- **Both candidates were real, and each has its own fix.**
  - *The gap.* `periods` came from the sleep's own elapsed time, and the
    second sample then listed the tasks, read every thread's status and
    made an RPC before it read the loop thread's counter. A poll landing
    there was counted with no period to answer for it. Rows 2 and 3 are
    that, made certain by a 0.6 s delay: 64 voluntary switches are one
    over 63, and inside 65 once `periods` is the span between the two
    counter reads. The frame bounds use the span between the two frame
    reads for the same reason. Unforced, the gap measured 0 to 4 ms of a
    250 ms period.
  - *The scheduler.* An involuntary switch is the kernel taking the core
    from a thread that was running. It is not a wake, and it is what
    moved with load: 4 on the first row, with the voluntary count (61)
    inside the bound. A wake is a voluntary switch now, and the
    involuntary count is printed beside it and not judged.
- **The 64 against 63 is reproduced exactly on row 6's first run**: 63
  voluntary and 1 involuntary. 63 is the bound itself, 61 polls with the
  fencepost and the two reads'.
- **The plan's own setup for the second candidate did not produce it.**
  It asked for one involuntary switch with the window and a busy loop
  pinned to one core, in three tries. All three read 0: a thread that
  wakes for microseconds four times a second is not preempted by one
  busy loop. Ambient build load produced them (rows 1 and 3), and so did
  the pinned core once eight frequently waking tasks shared it (rows 5
  and 6). The voluntary rule was shipped on those runs, and that is a
  different setup from the one the plan named.
- **The voluntary count is not constant.** It read 61, 62 and 63 across
  these runs with nothing changed: whether the fencepost poll and each
  read's own block fall inside the span. 63 is reachable on a correct
  window, and 64 voluntary would be a real extra wake.
- **The gate still fires on a real one**: with the poll's period changed
  to 100 ms in a scratch worktree, the leg reads 153 against 63 and
  exits 1 with "D10 FIRED".
- Only the `lss-still` leg was run. The window's still and timer phases
  and the two daemon legs take the same two changes and were not re-run
  here.

### A tick-driven animation, on either backend (M91/T91.41 and T91.85, 2026-10-15)

R-winit-5, decided by D7 (`docs/plan-review-fixes-26ff183.md`). A frame
that presented asked for the next one at once, on the reasoning that a
present is paced by the display. softbuffer's is not, so a tick-driven
animation on the software backend presented as fast as it could render.
T91.41 had each backend say whether its present waits (a required method
on `Backend`), and paced only the ones that said no. **A GPU swapchain's
FIFO waits only for the vblanks the display server delivers**, and
Xephyr delivers none, so the GPU backend did the same there (R-close-7,
T91.85). Since T91.85 every presented animating frame waits one display
interval from its start, on every backend, as an unpresented moving frame
already did, and the method is gone.

`just present-rate` (`scripts/present_rate.sh`): `examples/showcase` on
its Spinner entry, release with `agent,gpu`, on a private Xephyr started
from `:73` (whose monitor reports no refresh rate, so the window paces by
60 Hz's 16.667 ms). `app.presents`, two reads 2 s apart:

| | presents a second | skipped a second | bound |
|---|---:|---:|---|
| software, before T91.41 | **93.9** | 46.5 | 75.0 (1.25 × 60) |
| software, after T91.41 | **59.5**, 60.0 | 0 | 75.0 |
| GPU (RTX 4070, Vulkan), after T91.41 | **110.7** (106.4 at the coordinator's run) | 0 | 75.0 |
| software, after T91.85 | **60.0** | 0 | 75.0 |
| GPU, after T91.85 | **59.5** | 0 | 75.0 |
| injection: a presented animating frame asks at once (T91.85) | 94.4 software, 109.1 GPU | 48.5, 0 | 75.0 |

Until T91.85 the GPU leg never ran on a GPU: the build line had no `gpu`
feature, so the window fell back to software, and the leg's NOT MEASURED
exited 0. It builds with `gpu` now, and a fallback skips (77), which
fails unless `FULGURITE_ALLOW_SKIP=1`; shown with the old build line:
exit 77. `just motion-present`, the non-regression check, is unchanged:
0 presents for 200 motions, 1 for the button's edge, the expose case
equal.

**The real desktop was not measured.** One GPU leg on `:0` (the window on
the secondary monitor, through `scripts/drive_window.sh`) read **1.0**
presents a second, with the fix and with the injection alike, because
the monitors were in DPMS Off: FIFO then waits on vblanks that do not
come, about a second a present, and the leg's setup check (at least half
the display rate) refused the run.

### Covered (M92/T92.67, 2026-11-21)

R-g-desk-6: pacing ignored visibility, so an animating window kept
ticking, rastering and presenting at the display's rate while another
window covered it. `just present-rate`'s software leg now covers the
Spinner with an override-redirect window 8 px past every edge
(`scripts/live/xcover.py`), on the private Xephyr inside `:73`, and asks
`app.presents`, which since T92.67 says how many occlusions the window was
told of and what the first present after the last one copied:

| | occlusions told | presents in 5 s covered | uncovered, a second | first present after |
|---|---:|---:|---:|---|
| before T92.67 | (not reported) | **293** | | |
| after | 1 | **0** | 58.9 | 851,200 px of 851,200 |
| injection: the window passes `visible: true` to both decisions | 1 | 293 | 59.0 | 851,200 of 851,200 |

Covered, a moving frame waits only for its deadline and no frame
presents; seen again, the window repaints all and presents it, which is
the whole surface. **The timers still fire covered**: `just idle-count`'s
tasks-demo leg runs its 120 ms timer phase a second time under the cover
and holds it to the same floor, with no present. A minimised X11 window
is unmapped and told nothing, and Wayland (and Windows) report no
occlusion at all. Both were recorded `fixed-unshown` in the plan, with no
code acting on either; they are `open` since M94/T94.22 (R-h-platform-4,
D5), and pacing them is a later task gated on presents per second.

**The GPU leg was red at the parent**, unrelated to this change: on
llvmpipe under Xephyr it presents 216.5 a second against a bound of 75
(211.9 with T92.67), with about 3,600 redraws a second that presented
nothing. `app.presents` reports an interval of 0: T92.56's
`pacing::interval` gives a vsynced backend with no refresh rate no wait,
and a swapchain's FIFO on a server that sends no vblank does not wait
either, which is R-close-7's case again. Recorded as R-g-close-66.

### A pointer moving over nothing (M53/T53.4, 2026-09-27)

R7-F6: every `CursorMoved` asked for a redraw, the redraw ran a whole
pump and the surface presented all of itself. Since M53/T53.3 the pump is
skipped when nothing changed, and since T53.4 a redraw the window asked
for itself whose damage is `None` presents nothing.

`just motion-present` (`scripts/motion_present.sh`): 200 XTest motions
over a 40×16 px region inside `#blurb` in `examples/showcase`, release,
on a private Xephyr display; counts from the window's `app.presents`.

| per 200 motions | presents | redraws that presented nothing |
|---|---:|---:|
| before (T53.4's injection: always present), `Everything` | 199 | 0 |
| after, `Everything` | **0** | 199 |
| after, `Boundaries<256>` | **0** | 199 |

- **`Everything` presents nothing too**: it lays out and paints every
  frame, but retention compares each command's hash, so an unchanged
  frame's damage is `None` all the same. The present decision keys on
  damage, not on the pump's fast path.
- **The pump a motion costs** is the idle pump: 0.49–0.50 µs before
  T53.3, 0.06 µs after, headless (`docs/results-damage-precision.md`
  T53.3).
- **Accepting cases**, both strategies: crossing `#d_button_a`'s edge in
  12 motions presents exactly **1** frame (the hover shade; 12 with every
  frame presented); a window covered and uncovered by another presents
  (3 frames) and the surface read back from the server equals the canvas.
- **A move presents nothing** (M92/T92.67, R-g-desk-10). The expose
  workaround forced a whole-window present on every `Moved`, `Focused`,
  `CursorEntered` and `CursorLeft`, on every platform. It keeps only the
  two that ask a frame of their own, on X11, where an expose can fold into
  that frame; an expose that comes alone is a platform redraw and
  presents anyway. Case 4 sends ten synthetic ConfigureNotify events, as
  a window manager does for a move (winit reports `Moved` for no other),
  with the pointer off the window: **10** presents before, **0** after,
  both strategies, the surface still the canvas; and the cover case
  above still equal. The reduction on Wayland, macOS and Windows, where
  the forced presents also went, is not on this machine.

### A drag at 1 kHz (M92/T92.67, R-g-desk-7, 2026-11-21)

Input-driven frames had no pacing: every motion's redraw was a pump, a
raster and a present, whatever the display's rate. `just motion-present`
case 5 drags `#d_slider_a` with one XTest motion a millisecond for a
second; case 6 is the kill's quantity, the input latency of eight
isolated clicks on the slider, read as the first frame after a read that
consumed input (`app.perf`'s `since` lists each frame's latency since
T92.67). On the private Xephyr inside `:73` (a 60 Hz interval),
median [min, max]:

| | `Everything` | `Boundaries` |
|---|---|---|
| presents for 1,000 motions in 1 s, before | 928 | 943 |
| bound (the display's rate plus one) | 61 | 61 |
| isolated click latency, before (µs) | 777.3 [402.7, 1613.9], load1 5.8 | 974.8 [465.4, 1586.5], load1 4.1 |

The plausible finding is confirmed: 15x the bound, so the fix is built.
**The fix** (`pacing::input_wait`): a pointer's frame within one
interval of the window's last present waits for the rest of it, on the
window's wait, so the loop wakes for it; anything later draws at once.
The events are posted when they come. The kill, an isolated click's
latency rising, was read in two interleaved rounds a side under the bench
lock (load1 3.7 to 9.5, loaded), eight clicks a run, median [min, max]
in µs:

| run | `Everything` | `Boundaries` |
|---|---|---|
| parent, round 1 | 853.0 [279.1, 1545.7] | 1134.4 [382.4, 1628.3] |
| paced, round 1 | 948.1 [277.8, 3877.0] | 1113.5 [515.0, 1481.4] |
| parent, round 2 | 1023.9 [304.8, 1594.4] | 1332.5 [495.7, 1727.4] |
| paced, round 2 | 1088.3 [347.9, 1291.3] | 1168.1 [330.5, 2505.4] |

**The kill did not fire**: no paced median is above the parent maximum
in its round, and `Boundaries` reads lower in both. `Everything`'s
medians read 65 to 95 µs higher, inside spreads of more than 1 ms; an
isolated click takes the same path as before (no present within an
interval, so `input_wait` answers at once), plus one clock read. The drag
reads **60** presents for 1,000 motions on both strategies (bound 61),
against 844 to 956 at the parent in the same rounds; with `input_wait`
answering at once (injection) the pacing unit test is red, "input
Some(5ms) after a present".

### The clipboard (M92/T92.68, R-g-desk-11, 2026-11-21)

**Opened on first use.** Every window opened arboard's clipboard at
start-up, and on X11 that is a second connection to the server and a
thread to serve it. `examples/minimal`, release, on `:73`, its threads
counted after 2 s (`/proc/<pid>/task`), three launches each: **2** at the
parent, **1** with the clipboard opened lazily. Once opened it stays open:
on X11 what the window copied is served from that thread.

**A read from an owner that never answers still blocks the loop (open).**
A python-xlib client takes CLIPBOARD and answers no SelectionRequest; a
Ctrl+V into the showcase's `#d_textinput_a` (XTest, the window given the
input focus) blocked the event loop: the agent's next reply came **24.01
s** later. `app.perf` cannot show it: the read is in the key handler, not
in a frame, and the frames on either side read 9.8 to 24.5 ms. The fix the
review names, a read on a worker answered through the request path, is
not built (the plan's R-g-desk-11 row says why).

### While the panic screen is up

T47.1 arms no deadline while a panic is shown, because the timers' clock
is frozen and a deadline would only redraw the screen at the timer's
rate. Nothing the agent reports counts those frames (the journal is not
fed on them), so `scripts/panic_drive.py` counts the loop thread's
context switches over the 2 s the screen is up with a 120 ms timer on:

| build | loop-thread wakes in 2 s | bound |
|---|---:|---:|
| T47.8, both strategies | **0** | 4 |
| a deadline armed while failed (injection) | **786** | 4 |

The injection was worse than the ~16 the plan predicted: the frozen
remainder is re-armed from each frame's start, so a past deadline fires
again at once and the loop spins.

M53/T53.4 adds a per-motion row here.

## A consumer's dev build — M92/T92.25 (2026-11-19)

The dev-profile lines in this workspace's `Cargo.toml` (the
`dev_profile` block: the shell at `opt-level = 3` without debug
assertions, fontdue at `opt-level = 3`) are what "Where the time went"
above ended in. **They reach no consumer**: Cargo reads profiles from the
top-level workspace only. R-g-feat-5 and R-g-deps-6 asked what an
application outside this workspace gets, and nothing had measured it.

Measured on a crate of its own, outside the workspace, depending on the
framework by path: `examples/minimal`'s source, a 320x160 window, `cargo
build` (dev), `FULGURITE_SHOT` with `FULGURITE_PROFILE=1`, which prints
each stage's median of 50. Three runs a side. **The machine was loaded**
(1-minute load 41 to 44, someone else's containers), so read the ratios
and not the microseconds; the two sides were taken two minutes apart
under the same load.

| stage | no profile lines | with the `dev_profile` lines | ratio |
|---|---:|---:|---:|
| clear | 468 to 533 µs | 4 to 6 µs | about 100x |
| render (one rounded rect, two text runs) | 177 to 196 µs | 15 to 17 µs | about 11x |
| blit to the window's format | 817 to 938 µs | 32 to 38 µs | about 24x |
| layout and paint | 2 to 4 µs | 4 to 5 µs | none |

- **About 27x on the pixel stages of a small window**: roughly 1,540 µs
  a frame against 58 µs. The cost is per pixel, so a 1080p window is 40
  times that: a full redraw in the tens of milliseconds, in a build the
  author did nothing unusual to get.
- Layout and paint do not move. They are the core's, which the lines
  leave unoptimised on purpose.
- The 190 ms this document opens with was the tally of its day, with an
  18-layer shadow. It is not this row's baseline.
- **The lines are in the book's first page now**, included by anchor
  from this manifest, and named in the README.
- **A window says so itself.** The shell publishes whether it was built
  with debug assertions (`fulgurite_shell::DEBUG_ASSERTIONS`), and a
  window whose shell was prints one line at start naming the four lines
  to add. On the outside crate: 1 such line without them, 0 with.

**The other half: the shell with its debug assertions on.** A consumer
who does not copy the lines runs the shell that way, and every build in
this repository has them off. `just shell-debug-assertions` (in
`check-extra`) runs the shell's suite with the override's three keys put
back to Cargo's dev defaults: the shell with debug assertions and
`opt-level = 0`, fontdue at `opt-level = 0`.

- **Its first run found nothing**: 740 tests run, 740 passed, 0 skipped,
  in 56 s, features `fonts,shaping,agent,reload,a11y`. No debug
  assertion, overflow check or std precondition fires anywhere the
  shell's tests reach.
- The setting is asserted, because cargo ignores a profile key it does
  not know: one test reads `DEBUG_ASSERTIONS` and the script requires
  its pass. With the key misspelt (`debug-assertion`), 739 pass, that one
  fails, and the leg exits 1.
- The same test, run without the leg, holds the opposite: this
  workspace's own override is in force. With the override defeated it
  fails with "the shell's debug assertions are on and this run wants
  them off".

## The window's second framebuffer — M92/T92.47 (2026-11-20)

A software window rasterises into a retained RGBA canvas and copies the
damaged rows into softbuffer's `0RGB` buffer, converting each pixel.
R-g-raster-3 and R-g-mem-7 asked what that canvas costs. Its fix, a
canvas in the surface's own format so the copy is a plain row copy, was
conditioned on T92.41 shipping a format-generic canvas, and T92.41
shipped a separate device crate instead (`docs/seams-decision.md` §6).
So the task closes `measured` unless this arm shows the conversion is a
large share of a frame. It does not, and the canvas stays.

**Resident memory**, `just window-canvas-rss W H`: the tally on the
software backend under the private Xephyr (`:73`), resized from the
440 x 520 it opens at, `/proc/<pid>/smaps` read before and after. Private
memory and softbuffer's shared segment are read apart, so the canvas is
measured without a prototype that drops it. A count, so load does not
matter.

| size | VmRSS | canvas | its share | VmRSS without it | surface |
|---|---:|---:|---:|---:|---:|
| 440 x 520 (as opened) | 52.7 MiB | 0.87 MiB | 2% | 51.8 MiB | 0.88 MiB |
| 1920 x 1080 | 66.8 MiB | 7.91 MiB | 12% | 58.9 MiB | 7.91 MiB |
| 3840 x 2160 | 114.0 MiB | 31.64 MiB | 28% | 82.3 MiB | 31.64 MiB |

- Private memory grew by exactly the canvas's growth, 4.00 B for each new
  pixel, and so did the surface: on X11 softbuffer keeps **one** resident
  buffer, not the two or three the finding supposed. So the canvas doubles
  the window's framebuffer memory, and that is all it costs in memory.
- The script's first bound was wrong: it asked private memory to grow by
  nine tenths of the whole canvas, and the canvas the window opened with is
  freed when the larger one is made. It refused a correct 1080p reading
  (7,385,088 B against 7,464,960), and now asks for the growth.

**The blit's share of a frame**, `just profile` (the tally, dev profile,
the shell at `opt-level = 3`; median of 50 a run). The profile now prints
a floor under each blit row: a plain copy of the same rows between two
`u32` surfaces, which is what a canvas in the surface's order would still
pay. Eight runs, three times: at load 0.96 (1-minute load at start and
end of the run), at 3.44 to 4.38 and at 1.95 to 2.36 (printed before each
run). The machine did not fall under 1.0 again in two twenty-minute
waits. Median, then the minimum and maximum of the eight, in µs.

| row | load 0.96 | load 3.4-4.4 | load 2.0-2.4 |
|---|---:|---:|---:|
| `clear` + `render(all)` | 9.5 + 259 | 10 + 275.5 | 10 + 259.5 |
| `blit rgba->0rgb` | 57.5 [57.2, 60.2] | 59.2 [57.2, 60.9] | 57.6 [57.2, 73.0] |
| `copy rows (floor)` | 14.6 [13.9, 16.8] | 15.4 [13.7, 16.1] | 15.3 [14.0, 18.0] |
| `render_within` | 9 | 9 | 9 |
| `blit_within` | 2.95 [2.5, 3.1] | 2.75 [2.5, 3.2] | 2.95 [2.4, 3.1] |
| `copy_within (floor)` | 0.7 [0.7, 0.8] | 0.7 [0.7, 0.8] | 0.8 [0.7, 1.0] |

- **A whole frame** is about 326 µs; the blit is 18% of it and the
  conversion, the blit over its floor, about 43 µs: 13%.
- **A damaged frame** (one click on `#inc`, 9,152 px) is about 12 µs of
  pixel work; the blit is 2.95 µs of it and the conversion 2.2 µs, a
  fifth of a frame that is itself 12 µs. A format-generic desktop canvas
  would save about 2 µs a click. It is not built.
- *Injection:* the floor copies only its first row. `copy rows (floor)`
  reads 0.0 µs (from 15.3) and `copy_within (floor)` 0.0 (from 0.7), so
  the floor is the copy of those rows and not a loop the optimiser
  removed. Copying each row twice moved it only from 15 to 17 µs: a
  440 x 520 surface is 0.9 MB, and the second pass is from cache.

**Verdict: `measured`.** The canvas is 4 B a pixel per window (7.91 MiB at
1080p, 31.64 MiB at 4K), and the conversion is 13% of a whole frame and
2.2 µs of a damaged one. The canvas stays: it is also what keeps raster
work to one frame's damage while the surface's buffers age, and the
read-back path for screenshots, glass and the byte-identity gates.

## Raster follows the frame's damage — M92/T92.66 (2026-11-21)

R-g-desk-1 and R-g-mob-6: a software window asked the host one question,
`take_damage_for_age(buf.age())`, and used the answer for both the raster
into its canvas and the copy into softbuffer's buffer. The canvas is the
framework's own retained frame (the section above), so it needs only what
changed since it last drew; only the buffer depends on its age. softbuffer
reports age 0 for every buffer on Android and on macOS, so there every
frame re-rasterised the whole window, and a Wayland buffer of age 2
rasterised two frames' damage.

**The fix** (`crates/fulgurite-winit/src/surface.rs`, `Surface::present`):
the raster takes the host's age-1 answer (age 0 the first time this
surface draws through its renderer, or after the renderer's size changes);
the copy is the union of this frame's damage and the damage of the
`age - 1` presents before it, which the surface keeps itself, four deep as
the core's retention is. A buffer of age 0, past four, or after a dropped
frame is copied whole. The union needs no dilation for glass, because it
copies finished pixels. `Frame::copied_px` reports the copy beside
`damaged_px`, which is now the raster's.

**The gate**, `crates/fulgurite-winit/tests/surface_drop.rs`, on T92.54's
surface seam: a swap chain in memory of one, two and three buffers, and
one whose buffers are always age 0, through the function
`Software::present` calls. Three changes (a click that rewrites a label,
a text field focused so its caret shows, a second click), each followed
by a quiet frame. A 200 x 140 surface, 28,000 px; counts, so load does not
matter.

| change | rastered at age 1 | at age 0 before | at age 0 | copied at age 0 | rastered at age 3 before | at age 3 |
|---|---:|---:|---:|---:|---:|---:|
| label rewritten | 3,416 | 28,000 | 3,416 | 28,000 | 3,416 | 3,416 |
| caret shown | 1,995 | 28,000 | 1,995 | 28,000 | 3,915 | 1,995 |
| label rewritten again | 3,915 | 28,000 | 3,915 | 28,000 | (not reached) | 3,915 |

- Every presented buffer, at every age, is byte-equal to the frame
  rendered whole into a canvas of its own: 0 px differ in every step.
- *Injections.* The raster taking the buffer's age again (the parent's one
  answer, in `Surface::present` only): "change 0 at age 0 rastered 28000
  px, not its own damage's 3416", and with three buffers "change 1 at age
  3 rastered 3915 px, not its own damage's 1995". The copy following the
  raster at age 2: "2 buffer(s), step 3: the buffer presented at age 2 is
  not the frame rendered whole (a stale buffer)", 1,264 px.
- M91/T91.2's host-level gate (`damage_oracle.rs`) stays as it was: it
  holds `take_damage_for_age` to its contract and does not cover the copy,
  which is this one's.
- What stays whole at age 0 is the copy: 4 B a pixel converted into a
  buffer that holds nothing known. On Android that is softbuffer's own
  per-pixel swizzle as well, which is not this crate's code (T92.55).

**Timed, and loaded.** The `#[ignore]`d arm in the same test file: a
1920 x 1080 window whose buffers are always age 0, 200 frames that each
show or hide a field's caret, the median of the present call (raster and
copy). Eight interleaved runs a side, the parent's one answer (the
injection's build) against T92.66's, `--release`, under
`scripts/bench_lock.sh`. The machine did not fall under a load of 1.0 in
a twenty-minute wait; the run read **LOADED** (load 9.68 before, 11.71
after), so these are a record, not a ruling (the task has no kill).

| side | px rastered a frame | medians of the eight runs, µs |
|---|---:|---|
| before (raster at the buffer's age) | 2,073,600 | 1,117.7, 1,179.7, 1,801.3, 1,118.9, 1,149.5, 1,182.7, 1,223.7, 1,094.7 |
| T92.66 | 3,004 | 1,084.5, 1,197.7, 1,033.0, 1,058.0, 1,015.3, 4,767.0, 945.9, 1,011.6 |

- The scene is a sparse one (three widgets on a page), so a whole raster
  is mostly the clear, and the frame is dominated by the whole copy that
  age 0 still needs: about a tenth is saved here, at a raster 690 times
  smaller. A scene with more to draw saves its whole raster; the copy is
  what stays, and on Android softbuffer's swizzle beside it (T92.55).

## One frame loop — M92/T92.34 (2026-11-18)

`Host::pump_with` and `Host::tick` are `fulgurite::driver::Driver`'s
`pump` and `tick` now (`docs/seams-decision.md` §1): the order of a
frame is written once, in the core, and the `std` host adds its own
steps as that driver's hooks (`crates/fulgurite-shell/src/hooks.rs`).
T92.34's kill rule was written before the port: any row of the frame
arm above its parent's spread, `just idle-count` above its bounds, or a
non-zero `alloc_gate.rs` arm. **None fired.**

**The frame arm**, `R=1 benches-competitive/run.sh -p fulgurite-frame`,
eight interleaved invocations a side under `just bench-lock`, this tree
against its parent `79a7638a`, microseconds. One-minute load 0.94 to
1.04 over the sixteen runs (the last two pairs were taken at 1.04);
the lock's own verdict was "quiet". Read one-sided: a row fires when
this tree's median is above the parent's maximum.

| row | parent min | median | max | this tree min | median | max | |
|---|---:|---:|---:|---:|---:|---:|---|
| `idle (floor)` | 49.1 | 54.5 | 57.7 | 51.6 | 53.1 | 56.9 | inside |
| `ALL rows: layout` | 1064.4 | 1105.6 | 1153.2 | 1064.9 | 1122.0 | 1127.4 | inside |
| `ALL rows: +paint` | 1171.1 | 1216.0 | 1245.6 | 1174.5 | 1234.3 | 1239.8 | inside |
| `layout` | 17.1 | 17.2 | 18.0 | 17.0 | 17.1 | 18.0 | inside |
| `+paint` | 35.6 | 36.3 | 37.8 | 35.6 | 36.3 | 37.5 | inside |
| `+render (full)` | 126.1 | 126.8 | 133.7 | 126.2 | 127.2 | 133.0 | inside |
| `+render (damage)` | 67.8 | 68.0 | 71.7 | 67.4 | 67.8 | 71.3 | inside |
| `pump: idle` | 4.5 | 4.8 | 4.9 | 4.4 | 4.5 | 4.7 | inside |
| `pump (Host)` | 63.6 | 64.7 | 66.8 | 63.2 | 64.3 | 66.3 | inside |
| `ALL rows: pump (Host)` | 1202.6 | 1251.8 | 1292.6 | 1204.8 | 1211.3 | 1265.1 | inside |
| `+paint (culled)` | 18.9 | 19.5 | 20.0 | 18.8 | 18.9 | 19.9 | inside |

Only the three `pump` rows run `Host::pump_with`; the ladder above them
is a loop the arm assembles from the passes and cannot see this change.
They are the ones the kill is about, and none of the three medians is
above its parent's.

**Wakes**, `just idle-count` on a private X server (counts, taken at
loads of 1.7 to 3.8): a still window drew 0 frames with 2 loop-thread
wakes in 60 s (bound 4); a 120 ms timer drew 1,000 frames for 500
periods (bounds 500 to 1,002); the windowless daemon 0 frames still and
500 frames for 500 periods; a polled live sheet 241 wakes for 240 polls
(bound 243) and 0 frames. Every leg is inside its bounds, and the
frames are the figures of the Idle section above.

**Allocations**: `tests/alloc_gate.rs`, 19 tests, every arm 0.

**Size**, which the kill did not name: the release window
`scripts/check_minimal_size.sh` measures, `examples/minimal`, is
2,876,614 B of `.text` on the driver and 2,873,174 B at the commit
before the port: **+3,440 B, 0.12%**. Not attributed: no symbol diff
of the two was taken.

**The same frames.** The workspace's tests with the shadow oracle
compiled in judged 1,703 frames and reported no divergence (1,686 and
none at the parent; the difference is the new gate's own frames). The
gate itself is `fixtures/driver-gate`: one scripted session on the
driver with a firmware's host parts and on `Host`, compared frame by
frame by the stream both fold, eight steps and their echoes, equal.

**What changed in a number this file reports**: the stage times
(`Host::stage_timings`) are the intervals between the driver's stage
hooks, read from one clock. The visibility watch and clearing the list
are inside the paint stage's interval now; they were outside every
stage, in the gap `StageTimes::gap` reports.

## M44/T44.6 — an event writes the nodes it changed (2026-09-26)

`pass::dispatch` published hover, press and focus by writing every node
of the state array — the hover sweep on every move and press, the focus
sweep on every event, the press sweep on every release (R3-F12). T44.6
writes the node an index left and the node it reached, and publishes
focus after the event instead of before it.

**The gate is a count, not this clock** (M35's rule 3): one
`PointerMove` on a 1,728-node table writes **2** states against a bound
of 4, where it wrote 3,457 before
(`crates/fulgurite/tests/hover.rs`, `InputState::state_writes`).

**The clock, as a record.** `benches --bin invalidation`, rows
"dispatch, one PointerMove" (901 nodes, `Ten10`) and "(tiny)" (2 nodes),
min of 2,000 per run, eight runs a side under the bench lock, before at
`ad36bd7` and after with T44.6. **LOADED**: load average 4.9–7.4 while
other agents compiled.

| row | before (µs, 8 runs) | after (µs, 8 runs) |
|---|---|---|
| one move, 901 nodes | 1.18–1.90 | 0.03–0.06 |
| one move, 2 nodes | 0.02–0.03 | 0.02–0.03 |

The 901-node row now costs what the 2-node row does, within its spread:
the per-node term was the sweep. The plan named a 1,685-node arm; the
bench's existing table is 901 nodes and the count gate uses 1,728, so no
third table was added for the clock.

## Work proportional to the change — M92 Phase F (2026-11-21)

`docs/plan-goal-fixes-d06e7bec.md` T92.60 to T92.63. Every timing here is
eight interleaved invocations a side under `scripts/bench_lock.sh`, each
invocation's figure, printed as minimum / median / maximum. **The
machine was never quiet**: other users' work held the one-minute load at
3 to 9 through the session, and each table says what it was read at. A
count does not move with load, and the counts are what the gates hold.

### A size change in a column (T92.60, R-g-frame-1)

A derived column offers each later child what the earlier ones left, so
one label gaining a line moved every later sibling's maximum height, and
every text memo keyed on all four limits re-shaped its text.
`benches --bin growth` is the arm: a column of 100 labels whose first
alternates between one line and three, under a real face, and the
layout time a frame (the median of 1,000 pairs, since the two frames of
a pair cost different amounts). Its rows print the siblings whose limits
changed (from the state array) and the measure calls one frame makes
(counted in the measurer).

| row | siblings whose limits changed | measure calls, parent | measure calls, with the fix |
|---|---|---|---|
| `tall` (4,000 px: the last label's offer exceeds its own before and after) | 99 of 99 | 100 | **1** |
| `fold` (600 px: the labels past the fold are offered 0 both times) | 27 of 99 | 28 | **1** |
| `buttons` (a column of 100 `Button`s) | 99 of 99 | 100 | **1** |
| `rows` (a column of 100 rows of two labels) | 99 of 99 | 200 | **2** (the first row's two) |

Layout a frame, µs, parent `35c2be74` against the fix, load 4.1 to 4.4:

| row | Boundaries, parent | Boundaries, fix | Everything, parent | Everything, fix | unchanged frame, Boundaries | unchanged frame, Everything |
|---|---|---|---|---|---|---|
| `tall` | 72.20 / 72.46 / 74.66 | 4.90 / 4.97 / 8.38 | 72.11 / 72.62 / 74.69 | 4.90 / 4.98 / 5.04 | 0.01 both | 0.95 / 0.96 / 1.03 → 0.85 / 0.90 / 0.91 |
| `fold` | 22.55 / 23.25 / 24.36 | 4.88 / 4.97 / 5.41 | 22.38 / 23.56 / 35.62 | 4.89 / 4.99 / 5.16 | 0.01 both | 0.92 / 0.97 / 1.88 → 0.90 / 0.90 / 0.91 |
| `buttons` | 72.35 / 75.96 / 79.21 | 4.95 / 5.05 / 5.20 | 74.72 / 75.55 / 80.44 | 4.86 / 5.08 / 5.24 | 0.01 both | 1.14 / 1.15 / 1.18 → 1.02 / 1.06 / 1.06 |
| `rows` | 63.60 / 64.52 / 67.73 | 6.94 / 6.96 / 7.17 | 63.56 / 63.94 / 67.39 | 6.86 / 6.88 / 7.09 | 0.01 both | 2.99 / 3.12 / 3.15 → 2.81 / 2.84 / 2.91 |

**The fix is the memo's half**: `MeasureKey` holds the width the text
wraps at, and a maximum height only where the style clips or elides, so
every later sibling's memo hits. What is left of a frame is the one
label's own shaping and the walk. The key is 28 B where it was 36, so
`Label<&'static str>` is 72 B (80 before) and `Label<String>` 80 (88).

**The boundary's half was built and is not shipped: its kill fired.**
The candidate skipped a clean subtree offered only a different maximum
height when every node in it sat strictly under its own maximum (by the
amount an offer shrank) and none had a `Fill` or `Flexible` height. It
held the plan's three counterexamples (two `Flexible` children whose
offer grows, a row of wrapping labels whose sibling shrinks, a wrap
whose offer grows), and moved the `rows` row from 6.9–7.2 µs to 4.6–5.2
(the walk of the 99 rows the change cannot reach; loaded, three runs).
**A fourth leg, written when it was built, went red**: the first leg's
pair as the item of a `List` (`crates/fulgurite-shell/tests/invalidation_oracle.rs`,
`a_lists_flexible_rows_follow_a_growing_offer_under_both_strategies`).
The list's box sat under both maxima while a `Flexible` child inside its
arena was laid out against them, and the skip served 330 px where the
oracle laid out 380. An arena's nodes are not in the state array the
skip reads, and the plan's flag bit would have been blind to them the
same way: it is set by the derive for table nodes. Skipping safely
needs every arena holder (`List`, `Repeat`, `Dyn`) to report what its
content consumed, which is a design of its own.

`benches --bin grid` moved too, on the rows that lay the sheet out
(`docs/results-damage-precision.md`, "M92/T92.60").

The frame arm (K3), the same runs: `idle (floor)` 52.4 / 52.9 / 96.6 µs
against the parent's 52.0 / 54.6 / 57.7; `ALL rows: +paint` 1,237.4 /
1,244.1 / 1,589.2 against 1,236.6 / 1,247.6 / 1,259.0; `+render (damage)`
70.2 / 72.9 / 74.4 against 69.5 / 72.4 / 145.9. No median above its
parent's maximum.

### Many marks (T92.61, R-g-frame-2)

`Changed::is_clean` answered with a linear scan of the marked ranges,
and every clean container asks it once a layout. `benches --bin
invalidation` has the arm: k disjoint leaves of Ten10 marked under the
shipped `Boundaries<256>`, layout only, the range count printed beside
each row (it equals k, asserted). µs, min of 2,000 a run; parent is
T92.60's tree, load 3.8 to 4.3 for the first pair and 9.1 to 11.6 for
the shipped form's:

| marks | parent | binary search | shipped (scan to 8, then search) |
|---|---|---|---|
| `Everything` | 7.53 / 7.56 / 7.82 | 7.53 / 7.67 / 7.84 | 7.58 / 7.79 / 7.93 |
| 1 | 0.08 / 0.08 / 0.09 | 0.08 / 0.08 / 0.08 | 0.08 / 0.08 / 0.13 |
| 16 | 1.98 / 1.99 / 1.99 | 1.53 / 1.54 / 1.55 | 1.54 / 1.54 / 1.60 |
| 64 | 7.13 / 7.18 / 7.24 | 4.48 / 4.58 / 4.61 | 4.56 / 4.64 / 4.68 |
| 128 | 10.28 / 10.88 / 10.97 | 7.14 / 7.22 / 7.38 | 7.24 / 7.42 / 7.46 |
| 255 | 11.69 / 12.09 / 12.35 | 6.61 / 6.69 / 6.90 | 6.67 / 6.89 / 6.93 |

**The crossover existed below the cap**, between 64 and 128 marks
(0.95x and 1.44x the whole walk), which is the kill's condition for
building. With the ranges kept sorted it is gone: 128 marks are 0.95x
and 255 are 0.88x.

**The first form read slower on the frame arm**, and the shipped one is
the response. A binary search on every `is_clean` put `+render
(damage)`, a frame with one change, at 72.9 / 75.2 / 75.8 µs against
the parent's 72.9 / 73.2 / 73.5, and again at 74.9 / 75.4 / 75.8 against
72.7 / 72.9 / 79.6 on a re-read (load 2.5): halving one or two ranges
costs more than scanning them. So up to eight ranges are scanned and
more are halved; `mark` keeps them sorted either way. The shipped form:
`idle (floor)` 52.7 / 53.3 / 69.1 against 52.4 / 55.2 / 96.4, `ALL
rows: +paint` 1,238.5 / 1,248.3 / 1,408.9 against 1,186.6 / 1,246.5 /
1,332.2, `+render (damage)` 70.3 / 73.2 / 75.0 against 69.2 / 72.9 /
73.4, every median inside its parent's spread (loaded, 9.1 to 11.6).

`tests/invalidate_model.rs` gates it: the bitset model it had ran a set
of six, which never reaches the search, and an injection that searched
by start instead of end left it green. A second model of thirty-two
slots over 200 nodes holds up to 30 ranges (asserted at nine or more)
and went red under that injection with 1,333,993 disagreements of
20,100,000; an insertion that did not keep the order went red in both.

### An event that changes nothing (T92.62, R-g-frame-3, R-g-frame-4)

**(a) A hover nothing shows** (R-g-frame-3). The host marked the old and
the new hovered node whenever the pointer crossed from one to another,
so the frame laid out, placed and painted. Counts, not clocks
(`crates/fulgurite-shell/tests/idle_pump.rs`): a move between two plain
labels ran **1 place and 1 paint, 0 skipped** on the parent, and runs
**0, 0 and 1** with the fix. A hovered node is marked only where
something shows it (`driver::shows_hover`): its style dims or blends on
hover, it is a container, or it or an ancestor carries
`NodeDesc::READS_HOVER`, which `Tooltip` sets. The four accepting legs
each paint once under `Boundaries` and agree with `Everything` frame for
frame: two buttons (the shade moves, 226 → 198 grey), a label with a
transition, a tooltip's plain content (it opens after a rest and closes
when the pointer leaves, the same under both), and the agent reading
the hover after a skipped frame (`crates/fulgurite-agent/tests/hover_skipped.rs`).
Each goes red by name under its own injection: no `READS_HOVER` ("a
hover onto a tooltip's content was not laid out", 0 paints), no
`transition` (0 paints), nothing shows (node 1's shade differs from the
oracle's), dispatch not clearing the old bit (the agent reads both
hovered).

**(b) Handled, with no application code run** (R-g-frame-4). An unsplit
application marked everything for any handled event, and dispatch
reported one bool for "a node took it", "dispatch took it" and "a
handler ran". `pass::Consumed::ran` says the last, set wherever the pass
calls a handler and by the host's hooks for theirs (`Hooks::claimed`
answers whether a menu ran). `crates/fulgurite-shell/tests/conservative_marks.rs`:
a modifier key in an unsplit application read **all** on the parent and
reads no mark and an idle frame; a wheel a `ScrollView` takes read
**all** and reads one range, the scroller's, and agrees with
`Everything`; a click whose handler runs still reads all (dropping the
note at activation turns that red: one range).

The grid's unsplit `scroll` row is where it shows on a real frame (µs,
eight interleaved invocations, load 3.1 to 3.7, against (a)'s tree):

| row | column | before (b) | with (b) |
|---|---|---|---|
| `scroll` (unsplit) | layout | 20.38 / 20.81 / 21.12 | **2.78 / 2.82 / 2.94** |
| | frame | 94.72 / 94.94 / 97.51 | **54.30 / 54.58 / 56.49** |
| `scroll/split` | frame | 54.75 / 55.09 / 82.84 | 54.32 / 54.53 / 56.33 |
| `handled` (a click whose handler runs) | frame | 79.56 / 80.19 / 145.55 | 77.78 / 78.84 / 81.91 |

An unsplit wheel now costs what a split one does. The frame arm, the
same session (against T92.61's tree): `idle (floor)` 52.95 (a) and 52.80
(b) against a parent maximum of 58.20; `ALL rows: +paint` 1,246.6 and
1,249.1 against 1,275.3; `+render (damage)` 73.15 and 73.15 against
73.80. No median above its parent's maximum.

**(c) A value widget polled in `after_update`** (R-g-api-3, D14). `just
grid` has the arm: the split twin with a `Slider` beside the button,
whose value an `#[app(after_update)]` hook copies into the state the
formula bar is bound to (`slider/polled`: a drag of one pixel a frame),
against a click writing the same field through `#[bind]`
(`button/bound`), on one application. µs, eight interleaved invocations
with T92.62 (b), load 7.1 to 14.6 (LOADED):

| row | layout | frame |
|---|---|---|
| `slider/polled` | 20.02 / 20.15 / 20.68 | 84.16 / 84.79 / 86.44 |
| `button/bound` | 1.75 / 1.81 / 1.87 | 39.05 / 39.25 / 40.28 |

**Outside the spread, so D14's condition to reopen `Slider::on_change`
holds**: the hook that reports a change marks the whole tree, and the
polled frame costs what an unsplit click did before T29.6. The arm found
a second cost: the hook runs after the bindings, so the bar shows the
value a frame late ("= 549" with the state at 552 after the last drag
frame, level one idle pump later). The change notification is not
built; the plan says why.

### The rest of the frame path (T92.63, R-g-frame-6, R-g-frame-7, R-g-frame-9)

Each row got its ceiling first, by M26 Phase D's method. Eight
interleaved invocations a side, against T92.62's tree, load 7.1 to 14.6
(LOADED).

**Three nested `dyn Painter` wrappers** (R-g-frame-6), `benches --bin
paint_sink`, 2,000 commands. The probe is three forwarding wrappers that
do no work of their own, composed through `dyn` and statically, so the
two differ in the indirect calls alone; ns:

| stack | min / median / max |
|---|---|
| one `dyn` (the list) | 6,394.6 / 6,509.4 / 9,015.2 |
| three `dyn` wrappers | 6,567.2 / 6,792.1 / 6,949.0 |
| three static wrappers | 6,403.7 / 6,538.1 / 6,828.0 |
| the host's `Deferring(Scaled(Recording(list)))` | 15,397.2 / 15,570.5 / 16,205.8 |

**The ceiling is inside the spread**: 254 ns a frame of 2,000 commands
(0.13 ns a command) at the medians, with the static stack's maximum above
the `dyn` stack's minimum. The wrappers' own work, a hash and a
multiply, is the other 8.8 µs of the host's stack. Closed `measured`; the
wrappers stay `dyn`.

**A `List` is O(N)** (R-g-frame-7), `benches --bin invalidation`, a list
of two-label rows; µs:

| row | parent | with the fix |
|---|---|---|
| 100 rows, the list marked | 2.33 / 2.42 / 2.78 | 2.36 / 2.40 / 4.50 |
| 100 rows, a label beside it marked | 0.33 / 0.34 / 0.39 | 0.03 / 0.03 / 0.04 |
| 100 rows, a `PointerMove` over the last | 0.17 / 0.17 / 0.20 | 0.04 / 0.04 / 0.05 |
| 10,000 rows, the list marked | 261.86 / 264.25 / 287.57 | 254.02 / 260.83 / 281.47 |
| 10,000 rows, a label beside it marked | 29.42 / 30.08 / 32.97 | **0.03 / 0.03 / 0.04** |
| 10,000 rows, a `PointerMove` over the last | 13.01 / 13.25 / 14.52 | **0.04 / 0.04 / 0.06** |

Each ceiling was the row itself, so each was outside its spread. The fix
gives `List` the derive's relayout boundary (clean, the same limits, and
the item count and gap it last laid out, so a pushed row is still laid
out) and halves to the first row in `hit` and in the paint cull. **The
marked row is not fixed**: one row's change still re-lays all 10,000,
because a list has no per-row mark and an application can only mark the
list. That needs an API (a row mark, or a generation per item, as
`Repeat`'s slots have) and is left open.

**The cascade** (R-g-frame-9), `benches --bin cascade`, the showcase
sheet's three `Kind` rules and R − 3 `Id` rules over Ten10, which
carries no ids; ns. *(Corrected 2026-12-04, M96/T96.13, R-j-style-3: the
"showcase-shaped sheet" below is a synthetic 27-rule sheet, 24 `Id` and
3 `Kind`, kept as K62.1's arm. It does not resemble the showcase, whose
`showcase.lss` lowers to 130 rules, 76 of them needing no id, which put
it past the 32-entry list this fix introduced, so the reference
application never took the skip; "The showcase's real sheet" below.)*

| sheet | parent | with the fix |
|---|---|---|
| 3 `Kind` rules (the floor) | 19,444.8 / 19,777.7 / 20,445.5 | 18,266.6 / 18,534.1 / 19,144.5 |
| 10 rules | 27,103.0 / 27,344.3 / 27,800.6 | 18,534.5 / 18,663.5 / 19,360.0 |
| 50 rules | 64,623.6 / 65,434.5 / 69,219.5 | 18,624.9 / 18,828.4 / 19,131.8 |
| 100 rules | 114,237.9 / 114,601.1 / 117,513.5 | 18,836.7 / 18,944.8 / 19,376.3 |
| 400 rules | 363,081.8 / 365,272.0 / 375,178.9 | 20,007.1 / 20,217.3 / 21,261.2 |
| the showcase-shaped sheet (27 rules) | 47,085.3 / 48,596.1 / 48,980.4 | 18,503.6 / 18,626.8 / 35,239.4 |
| `cascade_deep` (2 `Kind` rules) | 15,505.2 / 15,592.7 / 15,807.4 | 14,753.5 / 15,421.4 / 29,286.6 |

The ceiling (the `Id` rules' share, the rows less the floor) was 7.6 to
345 µs. The fix skips the `Id` level for a node without an id and the
`Class` level for one without classes, and walks a node through a list
of the sheet's lower rules (up to 32, 64 B of stack) instead of
stepping over the `Id` rules at every level. A node that has an id still
tests every `Id` rule; bucketing them by id would need the sheet indexed
per cascade, and the rows above leave nothing for it on a tree of
unnamed nodes. **This moves M62's K62 baselines**: K62.1 to K62.3 read
the cascade against today's figure, and today's figure is the column on
the right.

The frame arm, the same session: `idle (floor)` 52.95 µs against a
parent maximum of 80.90, `ALL rows: +paint` 1,256.7 against 1,429.1, `+render (damage)` 72.35
against 74.60, `+paint (culled)` 18.80 against 20.90 (a `List` row: the
halved cull).

### The showcase's real sheet (M96/T96.13, R-j-style-3, 2026-12-04)

The skip above lists at most 32 rules that need no id (`LOW_RULES`, 64 B
of stack), and a sheet with more walked every rule for every node.
`examples/showcase/showcase.lss` lowers to **130 rules, 76 of them needing
no id**, so the reference application never took it, and one rule past the
32nd cost every id rule again. `benches --bin cascade`'s `t96.13` rows read
the file itself (`lss::load_str`, its split asserted) on Ten10, thread CPU
clock, µs.

**The fix.** A node without an id walks the sheet's leading rules that
need no id as a slice, then the list holds only the no-id rules *after* the
first id rule (the showcase has none), and past that list too the rest of
the sheet, passing over each id rule by one byte test. A walk that has
nothing after the slice returns there.

Base (`c0408f76`), fix and a control (the base's binary again), eight whole
runs of the bin interleaved, pinned to one core, load 4 to 12; median (min..max) of
the eight run medians:

| row | base | fix | control |
|---|---:|---:|---:|
| `showcase.lss` 76/54 | 222.15 (221.68..224.10) | **140.53** (139.83..236.90) | 222.11 |
| `showcase.lss`'s 76 no-id rules alone (the floor) | 141.44 (139.71..220.36) | 140.77 (139.50..238.41) | 141.55 |
| cliff 31 + 54 | 44.35 (44.27..67.48) | 44.77 | 44.36 |
| cliff 32 + 54 | 45.29 (45.14..70.51) | 45.86 | 45.38 |
| cliff 33 + 54 | **78.09** (77.64..125.41) | **46.45** | 78.39 |
| K62.1: Ten10 2 Kind | 14.96 (14.73..16.14) | 15.28 | 14.86 |
| K62.1: Ten10 showcase-shaped | 17.86 (17.44..26.58) | 17.93 | 17.55 |
| K62.1: Named10 6 simple | 23.05 (22.95..23.93) | 23.13 | 23.11 |

- **K96.13a holds**: each K62.1 row's fix median inside the base's spread.
- **K96.13b holds**: the 76/54 row recovers 81.61 µs (−36.7%) against the
  base's spread of 2.42 µs; it now costs what its 76 no-id rules cost
  alone.
- **K96.13c holds**: the step from 32 to 33 no-id rules is +0.60 µs against
  the 31→32 step's +1.09 (it was +32.81 on the base).
- `firmware_interactive` −252 B and `firmware_cascade` −152 B of `.text`
  (`just firmware-delta c0408f76`, `size`); `just stack`'s cascade line
  648 → 640 B.

**Two shapes were measured and not shipped.** The first walked the slice
and then the (empty) list on every node: the showcase row read 153.68,
but the floor **+8.6%** (141.83 → 154.11, six interleaved rounds), the
empty list's walk on 901 nodes. The second kept the list from rule 0 and
moved the long-sheet walk out of line: the list path itself slowed, Ten10's
2-rule sheet 14.99 → 18.83 and the 31+54 cliff row 44.66 → 64.55 (single
runs). The shipped walk returns after the slice when nothing follows.

**Every sheet in the repository fits both lists now**
(`crates/fulgurite-shell/tests/sheet_lists.rs`: 47 sheets in 62 `.lss`
files, counted by the cascade's own walk, `cascade_lists`); `restyle_states`'s
32-entry state-rule list is the other one, and no sheet comes near it.

### A marked list's rows (T92.70, R-g-frame-7's open half)

T92.63 left one row open: a marked `List` told every row everything
changed, so one row's new text re-laid all of them, and an application
could mark only the list. `List::mark_row(k)` names the row; the next
layout of the marked list tells the named rows everything changed and
skips every other row offered what it was offered before, without the
call. Counted by `crates/fulgurite/tests/hatch_containment.rs`, 10,000
rows:

| frame | rows laid out |
|---|---|
| the list marked, no row named (every list before this) | 10,000 |
| the list marked, the changed row named, its height kept | **1** |
| the same, the row 20 px taller | 5,000: it and every row below, whose offer moved |

With the names ignored (the row view never consulted), the second line
reads 10,000 and the test is red by name. `benches --bin invalidation`,
the two-label rows T92.63 measured: µs, min / median / max of eight invocations, load 0.80:

| row | the list marked | the row named |
|---|---|---|
| 100 rows | 2.29 / 2.37 / 2.44 | 0.25 / 0.26 / 0.27 |
| 10,000 rows | 249.61 / 257.38 / 268.52 | **17.13 / 18.56 / 19.20** |

What is left at 10,000 is the walk that sums the rows' heights and
compares their offers, under 2 ns a row..

### Widget odds (T92.72)

**Pickers paint without the allocator** (R-g-widgets-6).
`crates/fulgurite-shell/tests/alloc_gate.rs`, a `DatePicker` held open
under `Everything` with the pointer crossing its cells, ten frames:
**33.00 allocations and 33.00 frees a frame** on the parent (the
trigger's text, the month title and each day, a `String` apiece), **0
and 0** with the text formatted on the stack. A file name is drawn as
the `&str` it is. The 64-name table T92.92 already moved to the file
kind (`Pad<KIND, N>`, `N` 0 for the others).

**A toast's countdown is one wake** (R-g-widgets-9).
`crates/fulgurite-shell/tests/toast.rs`, a 3,000 ms toast in a host
ticked the way a window ticks it: kept alive by `tick` answering `true`,
**180 wakes and 180 frames** at 16.67 ms; woken at
`Toast::remaining_ms` through `App::wake_in_ms`, **1 wake and 1 frame**.
With `remaining_ms` answering `None` the second reads 180 wakes and is
red by name. The showcase's Toast entry wakes this way now.

**One stepping rule for the three dropdowns** (R-g-widgets-12).
`OptionList`, `CommandList` and `Select` each collected their admitted
rows into a `Vec` on every Up and Down; they share `step_rows`, which
scans, and answers what the collecting rule answered on every admitted
set of seven rows, every start and steps of 1 and 3 (4,096 cases, a unit
test in the widgets crate). Forty steps through a `PickList`: **80
allocations and 80 frees** with the collecting rule put back, **0** with
the scan (`alloc_gate.rs`). The three widgets keep their own layout,
paint and hit test; one row-list core for those is not built.

**A tick is two strokes** (R-g-widgets-13). `CheckBox`'s tick was
thirteen rounded squares; it is two `Painter::line`s, whose ends are
round on both canvases. `just firmware-delta` against the parent, with
the rest of group 8: `docs/results-embedded.md`, "M92 group 8's firmware cost".

**A pill's shadow blends each column once** (R-g-close-42). On an inner
row the shadow is two runs either side of the shape's hole; for a pill
with a fractional centre the hole's edges cross (`ceil` past `floor`)
and the column between them was blended by both runs, on the desktop
canvas and the device canvas that mirrors it. The second run starts
where the first ends now, in both at once. `crates/fulgurite-shell/tests/simd_shadow.rs`
gains a pill 2.4 px wide at centre 11.2 with radius 1.2: **84 bytes off
the per-pixel reference** on the parent, scalar and SIMD alike, **0**
fixed; `crates/fulgurite-device/tests/parity.rs` stays at 0 px.

**A value the hook writes is bound the frame it is written**
(R-g-close-64). The derive runs the bindings again when
`#[app(after_update)]` answers `true`
(`crates/fulgurite/tests/derive_app.rs`): the label read "= 549" over a
state of 552 after one update on the parent and reads "= 552"; with the
second run left out, the first update's write is not bound ("= 0" for
549). An application with no hook, or no binding, emits nothing more.

**`Slider::on_change`** (R-g-api-3, D14). `Slider<S>` (`S` is `()` for
a slider nobody handles) runs `on_change` with the new value whenever a
press, a drag, a key or a reader's action moves it, through
`Node::take_action`; `slider::changed_to` reads the value. Counted by
`crates/fulgurite/tests/slider.rs`: a press, two moves of which one
moved it, and an arrow key run it three times, with the values in
order; an unwired slider runs nothing. **The arrow key was the defect
it found (R-g-close-68)**: the pass offers an arrow to the focused node
first, and that path never asked `take_action`, so a value an arrow
produced reached no handler; `Video`'s seek track, the route's first
user, takes its arrows on the same path and was not checked.
`just grid`, the polled arm's application with the hook replaced by the
handler (`slider/on_change`), one invocation of eight runs: µs, min / median / max of its eight runs, load 2.5 (quiet by the lock's
bound):

| row | layout | frame |
|---|---|---|
| `slider/polled` | 19.96 / 20.16 / 20.31 | 83.72 / 84.32 / 84.58 |
| `button/bound` | 1.68 / 1.70 / 1.73 | 39.70 / 39.81 / 40.11 |
| `slider/on_change` | 1.74 / 1.78 / 1.81 | **43.80 / 44.63 / 45.18** |

The handler's frame is the narrowed one; the 4.8 µs over the click is
the slider's own repaint. And `slider/polled`'s bar now reads "= 552"
with the state at 552 after the last drag frame (R-g-close-64)..
