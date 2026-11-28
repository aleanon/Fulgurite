# `.lss` parity: M64's results

M64's results (`docs/plan-lss-parity.md`). Every figure an M64 kill rule
or budget is judged on is recorded here once, with the threshold beside
it and the verdict, and cited from the plan, the design spec and the
book. The plan keeps each task's mechanism, its gates and the red each
injection printed. The target's per-node RAM rows and the firmware
headline are `docs/results-embedded.md`'s; the figures below are readings
of the same binaries.

**Method.** Sizes and firmware bytes are counts, which load does not
move. K64.2, K64.6, K64.7, K64.8 and K64.9 are judged on `perf stat`
user-mode `cpu_core` instruction counts, by M63's method
(`docs/results-style-capabilities.md`, its "Method"): the process pinned
to one P-core, ASLR off (`setarch -R`), one row alone (`BENCH_ONLY` and
`BENCH_N`, or `GRID_LOOP`), the minimum of two runs. Timings are printed
with the load they were read at, and are not judged.

## 1. Thresholds and verdicts

| rule | quantity | threshold | at the base (`5f7ee17d`) | verdict |
|---|---|---|---|---|
| K64.1 | `size_of::<Style>()`, `NodeState`, `Patch`, `crates/fulgurite/tests/cursor.rs` (`k64_1_m64_keeps_m63s_struct_bounds`) | `Style` 108 B host / 104 B target, `NodeState` 96 B, `Patch` 168 B on a 64-bit host (Q3) | `Style` **108 B** (106 used), `NodeState` **96 B** (95 used), `Patch` **168 B**; 19.9 KB per 100 nodes (D4: 24 KB) | at every bound |
| K64.2 | instructions a tree that uses none of a task's properties executes, per arm | ≤ **+2%** | **no counter baseline**: perf is refused on this machine at the base (§3) | owed |
| K64.3 | each firmware's `.text` Δ for a host-only task | ≤ **16 B**; headline within 1%; cascade delta ≤ 2,304 B; K4 550 B; stack 4,096 B | §2 | baselines recorded |
| K4 | `firmware_interactive`'s `.text` Δ per task, `just firmware-delta <parent>` | **550 B** | T64.0: **+0** | holds |

## 2. T64.0 — the firmware baselines

**At `5f7ee17d`, `size` profile**, from `just firmware-delta 5f7ee17d`
run on `9f1a7225` (T64.0's own commits change no crate source, so every
Δ is **+0**):

| binary | `.text` B | `.rodata` B |
|---|---:|---:|
| `firmware` | 17,126 | 11,476 |
| `firmware_interactive` | 35,622 | 14,300 |
| `firmware_bind` | 21,730 | 12,152 |
| `firmware_cascade` | 19,384 | 12,436 |
| `firmware_timer` | 20,886 | 11,736 |
| `firmware_partial` | 38,026 | 12,456 |

- **`scripts/check_text.sh`, green**: the paint-only headline 17,126 B
  against `docs/results-embedded.md`'s 16,978 B, **0.87%** off
  (tolerance 1%, so about 22 B are left, as plan §1.6 says); the cascade
  delta **2,258 B** of 2,304 (46 B left); the bind firmware's own
  symbols 778 B of 896; `firmware_partial` 80.7% of the 47,104 B
  ceiling.
- **`just stack`, green, on `size` under qemu** (bound 4,096 B each):
  cold frame 1,328 B, warm frame 1,160, typed char 820, bound update
  576, the chain sheet 632, timer session 1,488, band walk 1,288,
  partial update 2,240 (label change) and **2,360** (caret toggle), the
  largest. Calibration 2,032 B for a 2,000 B local.
- **`scripts/check_bss.sh`, green**: `.data` 0 B on every firmware; one
  binding cache (4 B, exempt by pattern) on `firmware_bind` and
  `firmware_partial`.

## 3. T64.0 — the counter baselines are owed

**`perf stat` is refused**: `/proc/sys/kernel/perf_event_paranoid` reads
**4** on 2026-11-28 (M63 ran at 1, `docs/results-style-capabilities.md`
§2, 2026-11-25), and there is no valgrind. So none of T64.0's
instruction-count baselines exists: `crossover` `10/static`,
`either45/static`, `1k/static`, `1k/wrap+grid+stack`; the `grid` forced
`mark_all` loop; `cascade` `k62.2`; `appearance` `still` and `hover`.
**No task that K64.2, K64.6, K64.7, K64.8 or K64.9 judges can be judged
until they are taken**, at `5f7ee17d` beside the task, by the method
above. The recipe for each, once perf is allowed:

    setarch -R taskset -c 2 perf stat -e cpu_core/instructions/u -- env BENCH_ONLY=10/static BENCH_N=2000000 target/release/crossover
    setarch -R taskset -c 2 perf stat -e cpu_core/instructions/u -- env GRID_LOOP=20001 target/release/grid
    setarch -R taskset -c 2 perf stat -e cpu_core/instructions/u -- env "BENCH_ONLY=k62.2 Named10 111 simple" BENCH_N=20000 target/release/cascade
    setarch -R taskset -c 2 perf stat -e cpu_core/instructions/u -- env BENCH_ONLY=1k-toggles/hover BENCH_N=20000 target/release/appearance

**`BENCH_ONLY` reaches `bench_cpu` rows since T64.0** (`9f1a7225`), and
`k62.2` is one. Before it, the third command skipped `--bin cascade`'s
`bench` rows and still timed all five `bench_cpu` rows in full (5 rows
printed, 6.84 s for `BENCH_N=2000`, against 0 rows and 0.22 s now). So
M63's `k62.2` instruction counts (`docs/results-style-capabilities.md`
§6.3, 146.6 G for "20 k") were a reading of the five K62 rows together:
a valid parent-against-task comparison, not `k62.2` alone, and not
comparable with T64.0's per-row baseline when it is taken.

## 4. T64.0 — which arms can see a cost, on timings

What could be read without counters, **LOADED by M63's rule** (1-minute
load 1.04–1.27; it never fell under 1.0 at this sitting): eight runs a
side, the base's binaries (`9f1a7225`, whose crate sources are
`5f7ee17d`'s) interleaved run by run with a build that adds T63.0's
injection — a 16-step `black_box` loop — to `ops::resolve_self`,
`ops::shaded` (the paint-side read K64.7 judges) and `Patch::apply_to`.
Each process pinned to CPU 2 with ASLR off. Median of run medians, ns
(µs for `grid`), spread over runs:

| row | base | spread | injected | spread | ratio | moves? |
|---|---:|---|---:|---|---:|---|
| `crossover` `10/static` | 135.47 | 134.78–135.89 | 182.82 | 182.66–183.04 | 1.350 | yes |
| `crossover` `either45/static` | 320.93 | 320.58–324.18 | 453.74 | 453.24–454.13 | 1.414 | yes |
| `crossover` `1k/static` | 12,848.16 | 12,801.52–13,016.69 | 20,482.34 | 20,430.57–21,433.96 | 1.594 | yes |
| `crossover` `1k/wrap+grid+stack` | 12,423.34 | 12,376.58–12,462.03 | 18,166.02 | 18,153.70–18,219.62 | 1.462 | yes |
| `grid` `mark_all` layout (µs) | 20.66 | 20.01–20.71 | 38.09 | 36.75–39.42 | 1.844 | yes |
| `grid` `mark_all` pump (µs) | 78.06 | 77.14–78.23 | 98.30 | 95.17–106.80 | 1.259 | yes |
| `cascade` `k62.2 Named10 111 simple` (cpu) | 105,691.96 | 105,248.56–105,935.50 | 102,539.35 | 102,393.00–102,699.61 | **0.970** | **no** |
| `appearance` `1k-toggles/still` | 15,625.01 | 14,509.71–16,750.09 | 26,984.18 | 25,771.85–28,211.13 | 1.727 | yes |
| `appearance` `1k-toggles/hover` | 14,542.83 | 14,508.58–16,761.34 | 25,763.99 | 25,751.20–25,809.60 | 1.772 | yes |

**`k62.2` ran faster under the injection**, which is a finding about the
arm, not a pass: T63.0 read it at ×1.054 under the same injection. The
injection was moved into the cascade's own inner loop (after each
match's `apply_to` in `style::apply_matching`, which is
`#[inline(always)]`, so `apply_to`'s inlining could not change): six
runs a side, base 105,167.62–105,758.77, injected 104,262.02–104,740.73,
still ×0.99. At **128** steps a match it moves, ×1.50 (base
104,875.16–105,583.00, injected 158,401.30–158,850.93, four a side). So
on the clock `k62.2` resolves an eight-fold injection and not the
16-step one, whose cost (2,308 matches of 16 `black_box` stores, about
2%) is the size of K64.8's bound and smaller than the ±3% the code's
placement moves it by. **`k62.2` can judge K64.8 on counters only.**
Every other arm moves outside its spread under the 16-step injection, so
on timings each can see a cost of that size; whether each resolves +2%
is the counters' question (§3).

The script is the run's only tool and is not committed: it runs each
binary and reads its rows.

## 5. T64.0 — the sizes

`k64_1_m64_keeps_m63s_struct_bounds` prints, at the base: `Style` 108 B
(106 used; bound 108, `rich-style`), `NodeState` 96 B (95 used; bound
96), `Patch` 168 B (bound 168), 19.9 KB per 100 nodes. Plan §2.2's two
host tail bytes are free: a `[u8; 2]` field added to `Style` left it at
108 B, and a `[u8; 3]` one took it to 112 B and fired the row.
