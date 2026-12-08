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

**Verdict: it fired, and its written response holds.** Eight invocations a
side, interleaved base / control / fix (base `aac89312`, the control a
never-taken panic at the top of `shape_paragraph` and of `prepare`, both
present in the binary), medians of each invocation's median, ns.

The first build asked `grapheme_end` and a cluster face for every
character, ASCII included, and fired on the three Complex rows: 166,175.9
against 152,137.2 (×1.092), 2,751,604.9 against 2,454,515.0 (×1.121) and
2,916,240.0 against 2,642,440.5 (×1.104), past the larger spread (3.6%,
2.7%, 5.8%). Its Basic rows held (×0.987, ×1.031, ×1.028 inside 5.9% and
6.8%). The response the bound wrote: an ASCII character followed by ASCII
(or the end), other than CR before LF, is a cluster of its own and asks
neither the boundary rule nor a face; no extending character is ASCII.
The shaper keeps only clusters of two or more characters, and walks them
beside its units instead of searching. With it:

| row | base | control | fix | larger spread | fix / base |
|---|---:|---:|---:|---:|---:|
| scene place, per run | 1,497.0 | 1,455.0 | 1,440.7 | 6.2% | 0.962 |
| scene clusters, per run | 1,941.1 | 1,924.1 | 1,915.0 | 5.6% | 0.987 |
| document 16 KB measure | 1,019,314.2 | 1,028,627.8 | 1,016,804.2 | 6.7% | 0.998 |
| Complex mixed 1 KB, 600 px | 153,180.8 | 154,447.3 | 155,571.4 | 4.6% | 1.016 |
| Complex mixed 16 KB, 600 px | 2,467,860.7 | 2,501,363.2 | 2,510,487.8 | 3.5% | 1.017 |
| Complex lines 16 KB, 300 px | 2,657,074.8 | 2,672,323.2 | 2,678,717.8 | 4.9% | 1.008 |

Every row inside the larger spread. The placement and cluster folds are
equal on all three binaries: the arm's text is in one face per cluster at
the base already, so the fix moves no glyph there. `tests/alloc_gate.rs`
(33 tests, `shaping,fonts`) unchanged at its exact counts. Firmware **+0 B**
on all seven (`just firmware-delta aac89312`), `just stack` unchanged: no
core measurer calls `grapheme_end`.

## K99.10 — runs split by script (R-n-text-3)

**Arm.** `costs-m99b complex` and `fulgurite-text`'s `place_line_cost`
(T98.25's count). **Bound.** Rule 5, per row. **If it fires**, the task
stops for the owner; Q2 (b) is the fallback.

**Verdict: the kill rule holds.** Eight invocations a side, interleaved
base / control / fix (base `591afe9b`, the control a never-taken panic at
the top of `shape_run`, present in the binary), medians of each
invocation's median, ns:

| row | base | control | fix | larger spread | fix / base |
|---|---:|---:|---:|---:|---:|
| Complex mixed 1 KB, 600 px | 156,600.3 | 156,441.5 | 159,069.7 | 7.2% | 1.016 |
| Complex mixed 16 KB, 600 px | 2,537,275.8 | 2,526,313.1 | 2,576,127.3 | 6.7% | 1.015 |
| Complex lines 16 KB, 300 px | 2,694,084.8 | 2,707,603.0 | 2,704,979.5 | 7.8% | 1.004 |

Every row inside the larger spread. The cluster folds are equal on all
three binaries: the arm's scripts each sit in their own run already
(a space or a face change splits them), so no glyph moved. T98.25's count
(`place_line_cost`) is unchanged: 3.73 to 4.64 unit visits a byte, ratio
1.25 against 2.00, at the base and the fix. No core file changed, so the
firmware cannot move.

## K99.13 — a line reorders only its own levels (R-n-text-1)

**The count.** Level entries copied per shape, defined as a model (the
levels' length added at each reorder call: the whole paragraph's at the
base), verified once by counting allocations around one call; bound 2× the
text's bytes, printed, in `just ci` through `fulgurite-text`'s unit
tests. **Arm (clock).** `costs-m99b complex` and T98.25's unwrapped arm.
**Bound.** Rule 5; `tests/alloc_gate.rs`' Complex rows unchanged from the
base.

**Verdict: the count holds and the kill rule holds.** The count
(`place_line_cost::a_wrapped_bidi_paragraph_copies_its_levels_a_bounded_number_of_times`,
one paragraph, a Hebrew letter then a Latin line repeated, wrapped at
300 px): at the base **470.00** entries a byte at 16 KB (470 lines,
7,721,160 entries) rising to **7,491.00** at 256 KB, one paragraph copy a
line; at the fix **1.00** at every size, against the bound of 2. The model
was verified at the base by counting around one `visual_runs` call on the
16,428 B paragraph: 2 allocations, 16,492 bytes (the 16,428 one-byte
levels and the runs). The clock, eight invocations a side, interleaved
base / control / fix (base `c559493f`, the control a never-taken panic at
the top of `place_line`, present in the binary), ns:

| row | base | control | fix | larger spread | fix / base |
|---|---:|---:|---:|---:|---:|
| Complex mixed 1 KB, 600 px | 158,791.1 | 158,813.0 | 158,718.2 | 2.1% | 0.9995 |
| Complex mixed 16 KB, 600 px | 2,575,719.8 | 2,562,286.3 | 2,549,540.8 | 2.1% | 0.990 |
| Complex lines 16 KB, 300 px | 2,702,027.5 | 2,701,968.0 | 2,661,309.8 | 4.8% | 0.985 |

Folds equal on all three. T98.25's count unchanged (3.73 to 4.64 visits a
byte). `tests/alloc_gate.rs`' right-to-left row **falls** from 400 to
**320** (40 runs × 8, the `ParagraphBidiInfo` alone): the two allocations
each line's `visual_runs` made are gone, and the scratch allocates nothing
once warm (`docs/results-allocation.md`). The bound said "unchanged"; a
row that falls is not what it guards against, and the test's model was
re-read. No core file changed.

## K99.14 — one advance rule for Latin under both modes (R-n-text-6)

**Arm.** `costs-m99b basic`; `RASTERISED` over the showcase's frames
unchanged from the base (no new phase). **Bound.** Rule 5, per row. **If
it fires**, Q9 (b): the jump is recorded as a cost of Complex.

**Verdict: it fired on the first build, and holds with one advance read a
glyph.** Eight invocations a side, interleaved base / control / fix (base
`6bf37d59`, the control a never-taken panic at the top of
`place_run_into` and of `shape_into`, both present in the binary),
medians of each invocation's median, ns.

The first build read each glyph's advance in the placement loop and again
in `extent_by` for the box, and fired on placement: 1,942.8 against
1,491.3 (×1.303), past the larger spread (3.9%); its cluster row
(×0.950) and the document (×0.998) held. The written response, Q9 (b),
was withdrawn with the owner's re-ruling of Q9 to (i), which is this
build; so the response taken is the cost's own cause: the glyphs are
placed inside the box's walk (`FontStack::walk`), which hands each glyph
both pens, and each advance is read once, as at the base. With it:

| row | base | control | fix | larger spread | fix / base |
|---|---:|---:|---:|---:|---:|
| scene place, per run | 1,488.6 | 1,509.2 | 1,500.8 | 3.0% | 1.008 |
| scene clusters, per run | 2,011.0 | 1,988.9 | 1,913.8 | 21.3% | 0.952 |
| document 16 KB measure | 1,067,809.8 | 1,072,342.2 | 1,070,107.8 | 10.0% | 1.002 |

Every row inside the larger spread (the clusters row's base spread is one
outlier invocation; its fix is faster, which is not a firing). The folds
**differ** on the fix, as the task says they must: placement
`ec10a0f045240000` → `a1f2bd7d23380000`, clusters `065dae5b7a4f4606` →
`f6ebbe66f2a24606` (base and control equal). `RASTERISED` is unchanged:
every one of the showcase's 65 entries, `--shot` at base and fix, misses
the glyph cache exactly as often on its first frame (no new identity).
`tests/alloc_gate.rs` (33 tests, `shaping,fonts`) unchanged at its exact
counts. No core file changed.
