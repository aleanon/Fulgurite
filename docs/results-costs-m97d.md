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

**Verdict: fixed; the kill rule holds.** `selection_runs` tints the
lines `paint_lines` paints, found by bisection from the scroll and the
box height layout recorded, plus the next line's first cluster so the
last shown cluster's trailing edge is read as before; `caret::at` bisects.
The gate, select-all in 1,000 numbered lines: **17 rects for 17 painted
lines at the end** (where select-all puts the caret) and 20 for 20
scrolled to the middle, against 1,000 at the base; injection, the window
widened back to the whole document: 1,000 over 19, red by name; and the
trailing cluster dropped: the last painted line untinted, red by name.
(The bound's "at the top" above is the end: select-all reveals the
caret.)

**A row that measured the allocator, not the code.** The first run put
the keystroke row after the select-all paint, and the fix read 4.33 ms
against the base's 3.24, +34%, with the fix executing none of its code
there. Its layout stage alone was 1.1 ms slower. The cause is glibc's
dynamic mmap threshold. Laying the area out frees large blocks on every
keystroke, and malloc raises the threshold when an mmapped block is
freed. The base's 1,021-command lists had raised it before the row ran;
the fix's 38-command lists never did. With the threshold pinned
(`GLIBC_TUNABLES=glibc.malloc.mmap_threshold=33554432`), the two read
3.23 and 3.19 ms. So the row now runs first, on its own host. **The
number it leaves is real**: a 62 KB area pays about 1.1 ms a keystroke
in mmap churn on an allocator nothing else has warmed. That is the
layout's cost, not T97.27's, and it is recorded here, not fixed.

| row (ns, eight invocations a side, interleaved) | base | fix | control |
|---|---:|---:|---:|
| paint, all selected | 145,862 / 146,763 / 150,729 | 3,063 / **3,147** / 3,236 | 145,937 / 146,422 / 147,059 |
| paint, nothing selected | 488 / 524 / 554 | 522 / **548** / 656 | 517 / 538 / 579 |
| paint, focused, caret at end | 16,099 / 16,147 / 16,608 | 529 / **562** / 596 | 16,093 / 16,118 / 16,189 |
| keystroke + layout + paint | 4,306,407 / 4,379,954 / 4,435,800 | 4,261,288 / **4,328,103** / 4,356,321 | 4,373,894 / 4,402,614 / 4,571,535 |

Each cell is min / median / max; the control is the base's binary again.
The nothing-selected paint and the keystroke medians are inside the
base's spread. `tests/alloc_gate.rs` is green the way `just` runs it
(`fonts`: 28 arms; `fonts,shaping`: 31). `just firmware-delta c1d536e3`:
`firmware_interactive` .text +24 B (bound 550), `firmware` +32, four
others +24, `firmware_data` +0; `.rodata` +0 on all seven.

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

**Verdict: both halves ship; the kill rule holds.** `failure_frame` lays
out every line but the message first, and the message gets the rows
they leave; one that does not fit is wrapped one row short and ends in
`… N more lines`, counting the message's own lines from the one the cut
falls in. `wrap_at_most` stops measuring at the cut. The gate
(`tests/failure_screen.rs`, `BlockMetrics`): at 800 × 600, **24 text
commands (bound 26)**, against 2,656 at the base; at 320 × 240, 6
(bound 9); the location, the hint and the ellipsis line on screen at
both. Injections: no cut (`room` unbounded), 2,656 over 26, red by name;
the lines after the message left out of the reserve, 29 over 26, red.
The short message's frames match their goldens, unchanged.

| row (ns, eight invocations a side, interleaved) | base | fix | control |
|---|---:|---:|---:|
| `failure_frame`, short message | 51,429 / 51,506 / 58,899 | 51,761 / **51,961** / 52,228 | 51,384 / 51,604 / 51,737 |
| `failure_frame`, long message | 76.36 / 76.67 / 86.34 ms | 1.449 / **1.459** / 1.537 ms | 76.62 / 76.79 / 77.08 ms |

Each cell is min / median / max. The short message's median is inside
the base's spread, as the rule reads. **That spread is wide because of
one 58.9 µs invocation**: against the control's 51,384–51,737, the
fix's median is 0.4% above the maximum. The long message is 25 commands
at 800 × 600 under the pinned face (2,981 at the base), and 53× faster.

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

**Verdict: fixed; the kill rule holds.** The count term waits for twice
what the last eviction kept, as the byte term already did (`kept_n`).
The gate (`runs.rs`' unit tests, in `just gpu`): **1 walk in 100
frames** (bound 2), 0 runs placed again; and pages of 5,000 runs that
change every frame still evicted, at most 15,000 entries (bound three
pages) over 20 walks in 40 frames. Injections: the count term bare
again, 99 walks over 2, red by name; `kept_n` never lowered by a walk,
75,000 entries over 15,000, red by name.

| `gpu_costs runs`, the steady 1080p page (ms, CPU clock, eight a side interleaved, RTX 4070) | min | median | max | placed again |
|---|---:|---:|---:|---:|
| base | 0.3992 | 0.4022 | 0.4191 | 0 |
| fix | 0.3970 | **0.3996** | 0.4036 | 0 |
| control | 0.3981 | 0.4000 | 0.4220 | 0 |

The fix's median is inside the base's spread. `just gpu` is green.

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

**Verdict: fixed; the kill rule holds.** The bound is half as much again
as the most one raster read in this epoch of 256 rasters or the last
(`RunStore::EPOCH`). It used to be the most over the canvas's life. A
reset whose buffers keep more than four times the bound shrinks them to
what first use reserves. The gate (`tests/banded.rs`,
`the_kept_runs_come_back_down_after_one_large_frame`): over the last 500
of 1,500 label frames after the large one, **peak 41,140 B** (bound
82,280; the same frames with no large frame 41,140), **held 67,840 B at
the end** (bound 135,680; 67,840). The base read 5,394,298 B and
10,112,282 B. Injections: the epoch never rolls gives 5,394,298 B over
82,280, red by name; no shrink on reset gives held 10,064,666 B over
135,680, red by name. `tests/alloc_gate.rs` is green under `fonts` (28)
and `fonts,shaping` (31): a steady screen's buffers never exceed four
times its bound, so they never shrink.

| arm (eight invocations a side, interleaved) | runs laid out, base / fix | CPU ms, base min / median / max | fix median | control median |
|---|---:|---:|---:|---:|
| (a) no large frame | 14,802 / 14,802 | 673.9 / 678.2 / 684.6 | **682.8** | 676.8 |
| (b) after the large frame | 10,000 / **14,802** | 673.4 / 677.9 / 683.4 | 682.2 | 677.2 |
| (c) partial rasters | 29,163 / 29,163 | 69.0 / 70.5 / 71.9 | 72.7 | 69.5 |

(a) and (c) lay out exactly the base's runs. (a)'s CPU median is inside
the base's spread. (b) lays out what (a) does over its last 10,000
frames: the store comes back to the screen it is showing. That is
4,802 more than the base's (b), which kept the large frame's runs for
good: the trade Q7 measures, recorded. Arm (b) at the end: 15,211 B
kept and 67,840 B held, against 3,223,787 and 10,778,906 at the base.
**Two readings outside a spread that the rule does not time, recorded**:
(a)'s median is 0.4% over the control's maximum (680.1), and (c)'s,
72.7 ms, is 1.1% over the base's maximum (71.9). `begin` adds a counter
and a comparison to every raster, and the partial arm rasters 20,000
times in 72 ms.
