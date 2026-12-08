# Costs with kill rules — M99b (T99.9–T99.14)

> **Each kill rule's arm and bound was committed before its fix was
> built**, from `docs/plan-review-fixes-a78486f0.md` §2 (M99b) and the
> findings in `docs/results-review-a78486f0.md` (R8). The verdict is
> appended under each, with its figures.
>
> **Counts where a count captures the claim; otherwise the thread's CPU
> clock**, eight invocations a side, interleaved one at a time, judged by
> the plan's rule 5: against **the larger of the base's spread and a
> placement control's**, the control being the base rebuilt with an inert
> change beside the code under test (a never-taken branch, checked to
> survive the linker). A faster median is not a firing. A time is a
> measurement recorded here, never a gate in `just ci`.
>
> **The arms are `benches --bin costs-m99b`** (`basic`, `complex`). The
> plan names `--bin reshape` and `--bin textarea` for them; both time on
> the wall clock, so their paths are re-run here on the CPU clock: the
> `basic` rows are `reshape`'s scene (every run placed, and every run's
> clusters) and `textarea`'s 16 KB Latin document, the `complex` rows
> `textarea`'s mixed document. Each row prints a fold of what it laid
> out, so base, fix and control are seen to lay out alike, or a task that
> moves glyphs says so.

## K99.11 — default-ignorable characters draw nothing (R-n-text-4)

**The cost.** `FontStack::prepare` asks `fulgurite::text::default_ignorable`
of every character of every run it lays out (one comparison for a
character below U+00AD), and the shaper of every character it pushes.

**Arm.** `costs-m99b basic`: the scene's place and cluster rows and the
document row. `tests/alloc_gate.rs`' text rows unchanged from the base
(exact counts).

**Bound.** Rule 5: the fix's median within the larger of the base's and
the placement control's spread, per row. **If it fires**, the check moves
behind an ASCII fast path.

**Verdict: the kill rule holds.** Eight invocations a side, interleaved
base / control / fix (`1c311c13`, the control a never-taken panic at the
top of `prepare`, present in the binary), medians of each invocation's
median, ns:

| row | base | control | fix | larger spread | fix / base |
|---|---:|---:|---:|---:|---:|
| scene place, per run | 1,479.9 | 1,436.0 | 1,498.6 | 5.7% | 1.013 |
| scene clusters, per run | 1,903.1 | 1,915.6 | 2,001.5 | 5.9% | 1.052 |
| document 16 KB measure | 1,012,026.5 | 1,020,568.5 | 1,066,508.5 | 5.9% | 1.054 |

Every row is inside the larger spread (the control's), the last two by
under a point: one comparison a character below U+00AD is what the Basic
path pays. The placement and cluster folds are equal on all three
binaries (`ec10a0f045240000`, `065dae5b7a4f4606`): no glyph moved.
`tests/alloc_gate.rs` (33 tests, `shaping,fonts`) is unchanged, its text
rows at their exact counts. Firmware **+0 B** on all seven
(`just firmware-delta 1c311c13`): no core measurer calls the predicate.

## K99.9 — a cluster is shaped in one face (R-n-text-2)

**Arm.** `costs-m99b basic` (Basic's per-character path, the default) and
`costs-m99b complex` (the shaper's run loop). **Bound.** Rule 5, per row.
**If it fires**, the boundary check moves behind Basic's ASCII fast path,
which no extending character is on.

## K99.10 — runs split by script (R-n-text-3)

**Arm.** `costs-m99b complex` and `fulgurite-text`'s `place_line_cost`
(T98.25's count). **Bound.** Rule 5, per row. **If it fires**, the task
stops for the owner; Q2 (b) is the fallback.

## K99.13 — a line reorders only its own levels (R-n-text-1)

**The count.** Level entries copied per shape, defined as a model (the
levels' length added at each reorder call: the whole paragraph's at the
base), verified once by counting allocations around one call; bound 2× the
text's bytes, printed, in `just ci` through `fulgurite-text`'s unit
tests. **Arm (clock).** `costs-m99b complex` and T98.25's unwrapped arm.
**Bound.** Rule 5; `tests/alloc_gate.rs`' Complex rows unchanged from the
base.

## K99.14 — one advance rule for Latin under both modes (R-n-text-6)

**Arm.** `costs-m99b basic`; `RASTERISED` over the showcase's frames
unchanged from the base (no new phase). **Bound.** Rule 5, per row. **If
it fires**, Q9 (b): the jump is recorded as a cost of Complex.
