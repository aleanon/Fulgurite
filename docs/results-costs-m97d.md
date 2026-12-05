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
