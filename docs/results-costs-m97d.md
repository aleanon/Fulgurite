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
