# Costs with kill rules — M97d (T97.26–T97.30)

> **Each section's arm, bound and kill rule was committed before its fix
> was built**, from `docs/plan-review-fixes-a24949d4.md` §2 (M97d) and the
> findings in `docs/results-review-a24949d4.md`. The verdict is appended
> under each, with its figures.
>
> **Counts, not clocks, wherever a count captures the claim**, as in
> `docs/results-costs-m95d.md`. A time is the thread's CPU clock, eight
> invocations a side interleaved one at a time with a control (the base's
> binary again, at a path of the same length), and it is a measurement
> recorded here, never a gate in `just ci`.

## T97.26 — R-k-core-style-lss-4: descendant matching backtracks

**The claim.** `steps_match` tries every ancestor whose compound holds
for every descendant step and recurses on the rest with no exit, so a
selector whose farthest compound nothing carries explores on the order of
C(depth, steps) placements per node. CSS engines stop with "not matched
globally" once a descendant step has walked to the root.

**The arm.** `crates/fulgurite/src/style.rs`, `descendant_tests`: a chain
of nested nodes each carrying `.a`, one rule `.x .a .a .a .a .a .a .a .a`
(the subject, seven descendant `.a` steps, a farthest `.x` no node
carries), one `cascade`, counting **`compound_matches` calls** through a
per-thread counter that exists only under `cfg(test)` (so no firmware and
no consumer links it). At the base, debug build:

| depth | calls per cascade | bound |
|---:|---:|---:|
| 8 | 255 | 136 |
| 12 | 4,016 | 252 |
| 16 | 50,642 | 400 |
| 20 | 431,909 | 580 |

The review's probe timed the same cascade in release: 253 ms at depth 32,
12.06 s at 48.

**The bound** (the gate, in `just ci` through the core's unit tests):
calls per cascade at most **nodes × (depth + steps + 1)**, at depths 8 to
48 in steps of 8 — a match per node linear in its depth and the steps, as
one walk to the root per node would be. Printed beside the count.

**The fix tried first.** The early exit: a descendant step that walks to
the root without the rest matching fails the whole selector, not only the
placement (`docs/lss-selectors-decision.md` §2.3's backtracking keeps the
child-step restart). A memo per (node, step) needs storage the firmware
cascade does not have, and is not tried unless the early exit fails the
bound.

**The kill rules.** (1) `benches --bin cascade`'s four `k62.1`/`k62.2`
simple rows and its `k62.2 … descendant` row: the fix's median inside the
base's spread (min..max of eight medians), on the thread's CPU clock,
eight invocations a side interleaved with the control. (2) `just
firmware-delta` within K4 (550 B on `firmware_interactive`). (3) `just
stack` unchanged. (4) `tests/cascade_levels.rs`' reference matcher agrees
on its random sheets.


**Verdict: fixed; the kill rules hold, judged against placement
controls.** The early exit (`style.rs`, `Chain`): a descendant step that
walked to the root, or a child step at the root, answers `Never`, and a
descendant step stops on it; a child step whose parent fails answers
`Restart`, and the descendant step before it tries a farther ancestor.

| depth | calls, base | calls, fix | bound |
|---:|---:|---:|---:|
| 8 | 255 | 36 | 136 |
| 16 | 50,642 | 136 | 400 |
| 24 | — | 300 | 792 |
| 32 | — | 528 | 1,312 |
| 40 | — | 820 | 1,960 |
| 48 | — | 1,176 | 2,736 |

One walk to the root a node: depth × (depth + 1) / 2. Injection, the
`Never` arm folded into `Restart` in the descendant loop: depth 8, 255
calls over 136, red by name. `tests/cascade_levels.rs`' random sheets now
take up to four steps (two before), so a chain that reaches the root with
steps left is common (208,702 chains failed on a matching subject over
4,000 sheets); injection, a child step whose parent fails answering
`Never`: red there and in the backtracking test.

**The clock** (`benches --bin cascade`, ns per cascade, min / median /
max of eight invocations a side, interleaved one at a time; every binary
built in one worktree):

| row | base | fix | inert 1 | inert 2 |
|---|---:|---:|---:|---:|
| `k62.1 Ten10 2 Kind` | 13,937 / 14,080 / 14,483 | 13,982 / **14,297** / 14,503 | 13,888 / 14,000 / 15,187 | 13,780 / 14,097 / 14,354 |
| `k62.1 Ten10 showcase-shaped` | 17,390 / 17,536 / 18,003 | 17,878 / **17,932** / 18,155 | 18,048 / 18,129 / 18,991 | 17,990 / 18,198 / 18,320 |
| `k62.1 Named10 6 simple` | 22,291 / 22,351 / 22,657 | 21,691 / **21,799** / 21,966 | 21,561 / 21,682 / 22,748 | 21,623 / 21,728 / 21,937 |
| `k62.2 Named10 111 simple` | 102,463 / 102,933 / 103,323 | 95,382 / **96,089** / 96,546 | 95,735 / 96,184 / 100,565 | 95,290 / 95,720 / 96,228 |
| `k62.2 Named10 111 descendant` | 186,376 / 187,268 / 188,008 | 180,103 / **180,358** / 181,818 | 178,574 / 179,808 / 185,859 | 179,930 / 180,506 / 181,301 |

**The four simple rows never call the matcher**, so the fix executes
none of its code there, and yet every one moved: by −6.6% to +2.3%. The
inert rebuilds are the base with a never-taken branch added to
`steps_from` (one and two), which put the hot `cascade_range` at the
fix's address and 64 B past it; they move the same rows the same way
(+3.4% and +3.8% on `showcase-shaped`, −6.6% and −7.0% on `111 simple`).
So against the base's binary alone the fix reads *above* the spread on
`showcase-shaped` (+2.3%), and that is placement: the fix lies inside
the two inert rebuilds' range, or below it, on every row. **Two
placement controls that did not move placement come first**: an unused
`pub fn` added to the crate was dropped by the linker and left every
address where it was, so it could not control for anything (the
`#[no_mangle] pub static` lesson of M15 again). `perf stat` was refused
(`perf_event_paranoid` 4), so no instruction counts were taken.

**`just firmware-delta 5161a816`**: `firmware_interactive` .text +12 B
(bound 550), `firmware_cascade` +8 B, the other five +0; `.rodata` +0
on all seven. **`just stack`**: green, the sweep and the partial path as
T97.16 left them (depth 13 cold 4,288 B).

## T97.27 — R-k-widgets-text-3: `TextArea` paints every selected line

**The claim.** `TextArea::paint` culls its text to the lines that meet
the box (M45/T45.11), but its selection pass walks every cluster of the
document (`selection_runs` → `caret::spans`) and emits a rect for every
selected line, on screen or not; and the focused caret's cluster is found
by `caret::at`, a linear scan, on every paint. `TextInput::x_of` reads the
same scan.

**The arm.** `benches --bin costs-m97d textarea`: a 62 KB `TextArea`
(1,000 lines) in a 300 px box at 14 px under the pinned face, one paint
into a `DisplayList`, on the thread's CPU clock: everything selected;
nothing selected; focused with the caret at the end; and a keystroke
typed, laid out and painted. It prints the commands and rects of a paint
beside them. At the base (one invocation; the kill rule's spreads are in
the verdict):

| row | base |
|---|---:|
| commands / rects, nothing selected | 21 / 0 |
| commands / rects, all selected | **1,021 / 1,000** |
| paint, all selected | 147,397 ns |
| paint, nothing selected | 522 ns |
| paint, focused, caret at end | 16,100 ns |
| keystroke + layout + paint | 3,339,500 ns |

**The bound** (the gate, `crates/fulgurite-shell/tests/area_selection_paint.rs`,
in `just ci`): with everything selected, **rect commands at most the
lines painted plus 2**, at the top and scrolled to the middle, printed
beside the count; and the accept direction, every painted line tinted.

**The kill rule.** The fix's median for the nothing-selected paint and
for the keystroke inside the base's spread (eight invocations a side,
interleaved with the control); and `tests/alloc_gate.rs`' text arms at
their bounds.

## T97.28 — R-k-shell-5: the panic screen wraps the whole message

**The claim.** `failure_frame` wraps the whole message and emits a
`Cmd::Text` for every wrapped line, on screen or not, on every frame the
screen is drawn, and a long message pushes the location and the retry
hint below the window.

**The arm.** `benches --bin costs-m97d panic`: `failure_frame` at
800 × 600 under the pinned face, for the 257,827-byte message an
`assert_eq!` on two 20,000-element vectors prints, and for
`tests/failure_screen.rs`' short message, commands and CPU time. At the
base:

| row | base |
|---|---:|
| commands, long message | **2,981** (the review's system face read 2,653) |
| commands, short message | 7 |
| `failure_frame`, short message | 51,704 ns |
| `failure_frame`, long message | 77.0 ms |

**The fix (Q10).** The lines after the message are laid out first; the
message gets the height they leave, and when it does not fit, its last
line that fits says how many of the message's own lines are not shown.
The message is wrapped only as far as it is shown.

**The bound** (the gate, `tests/failure_screen.rs`, in `just ci`): at
800 × 600 and 320 × 240, **text commands at most (height − 2 × margin) ÷
the body's line height**, every text rect inside the window, and the
location and the hint among them; the short message's screen unchanged
(its goldens).

**The kill rule.** The cost half ships only if the short message's frame
is inside the base's spread (eight invocations a side, interleaved with
the control). The visibility half ships either way.

## T97.29 — R-k-gpu-5: the placed-run cache walks its map every frame

**The claim** (by reading). `Runs::begin_frame` evicts when
`map.len() > CAP || bytes > BUDGET.max(2 * kept)`: only the byte term
waits for twice what the last eviction kept, so a frame of more than
`CAP` (4,096) distinct runs, all used last frame, keeps them all, stays
above `CAP`, and walks the whole map on every frame, contrary to
`BUDGET`'s rustdoc.

**The arm.** `crates/fulgurite-wgpu/src/runs.rs`' unit test: a counter of
`begin_frame`'s walks, a painter that answers one placement a run (no
device), 5,000 distinct runs drawn as one page for 100 frames. At the
base:

**99 walks in 100 frames**, 0 runs placed again, 5,000 entries held:
the finding's prediction, shown red by count.

**The bound** (the gate, in `just gpu`, which runs the crate's unit
tests): **at most 2 walks** over the 100 frames, with 0 runs placed again;
and the accept direction, a cache whose pages change still evicts (its
entries stay under three frames' worth).

**The kill rule.** `examples/gpu_costs.rs runs`' steady 1080p page
(M96/T96.11's arm (c)), draw to the submit on the thread's CPU clock,
`GPU_COSTS_RUNS=1`, one run of 21 frames a side interleaved eight times
with the control: the fix inside the base's spread, and 0 runs placed
again.

## T97.30 — R-k-shell-4: the kept-run store never comes back down

**The claim.** `RunStore::begin` empties the store when it holds more
than `max(FLOOR_BYTES, 1.5 × high)`, and `high` is the most bytes any one
raster has read, lowered only by a resize; so one large frame keeps the
bound, and the bytes under it, for the canvas's life. A reset clears the
buffers' lengths and keeps their capacity.

**The arm.** `benches --bin costs-m97d runstore`, the software canvas at
800 × 600 under the pinned face, 50 labels a frame of which the last
shows a counter: (a) 20,000 frames rastered whole; (b) the same after one
frame of a 200,000-character run; (c) only the counter's rect rastered,
the whole frame every 100th. It prints the store's bytes, the capacity
its buffers keep (`RunStats::held`, new for this arm), the runs laid out
and the CPU time. At the base:

| arm | bytes at the end | peak, last 10,000 | held at the end | runs laid out, last 10,000 | resets | CPU, 20,000 frames |
|---|---:|---:|---:|---:|---:|---:|
| (a) no large frame | 18,201 | 41,224 | 67,840 | 14,802 | 187 | 678 ms |
| (b) after the large frame (5,010,973 B kept by it) | 3,223,787 | **3,223,787** | **10,778,906** | 10,000 | 1 | 683 ms |
| (c) partial rasters | 7,176 | — | 67,840 | 29,163 (all 20,000) | 187 | 73 ms |

Arm (b)'s store holds 78× arm (a)'s peak, and its buffers 159× arm (a)'s,
20,000 frames after the one large frame.

**The fix (Q7).** A decaying high: the bound reads the most one raster
read over the last one to two epochs of 256 rasters, not over the
canvas's life; and a reset whose buffers keep more than four times the
bound shrinks them to what first use reserves.

**The bound** (the gate, `tests/banded.rs`, in `just ci`): after the
large frame and 1,500 frames of the labels, the store's peak bytes over
the last 500 frames **at most 2 × arm (a)'s** over the same frames, and
its held capacity at most 2 × arm (a)'s, printed beside both.

**The kill rule.** Fires if arm (a) or arm (c) lays out more runs than
the base (a count), if arm (a)'s CPU time leaves the base's spread (eight
invocations a side, interleaved with the control), or if arm (b) lays out
more runs over its last 10,000 frames than arm (a) does — the store must
come back to what it does with no large frame, not below it. Arm (b)
laying out more runs than the *base's* arm (b) is the trade Q7 measures
(a large frame's runs no longer kept for good), recorded, not a firing.
If it fires, the retention is documented in the rustdoc and here, and
the row closes `measured`.
