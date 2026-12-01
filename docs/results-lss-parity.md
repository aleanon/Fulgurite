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
| K64.1 | `size_of::<Style>()`, `NodeState`, `Patch`, `crates/fulgurite/tests/cursor.rs` (`k64_1_m64_keeps_m63s_struct_bounds`) | `Style` 108 B host / 104 B target, `NodeState` 96 B, `Patch` 168 B on a 64-bit host (Q3), **140 B since T64.1** | `Style` **108 B** (106 used), `NodeState` **96 B** (95 used), `Patch` **168 B**; 19.9 KB per 100 nodes (D4: 24 KB). After T64.1: `Patch` **140 B** (§6) | at every bound |
| K64.2 | instructions a tree that uses none of a task's properties executes, per arm | ≤ **+2%** | §3: every arm's count at `5f7ee17d` and `8bcc4e2c`, and each moves under T63.0's injection | baselines recorded |
| K64.3 | each firmware's `.text` Δ for a host-only task | ≤ **16 B**; headline within 1%; cascade delta ≤ 2,304 B; K4 550 B; stack 4,096 B | §2 | baselines recorded |
| K4 | `firmware_interactive`'s `.text` Δ per task, `just firmware-delta <parent>` | **550 B** | T64.0: **+0**; T64.1: **−26**; T64.2: **+0**; T64.3: **+0**; T64.4: **+0**; T64.5: **+0**; T64.6: **+0** (§11); T64.7: **+0** (§12); T64.8: **+0** (§13); T64.9: **+2** (§14); T64.10: **+0** (§15); T64.11: **+0** (§16); T64.12: **−4** (§17) | holds |
| K64.4 | a sheet using none of a task's syntax: every firmware's `.text` and `.rodata` (`just firmware-delta <parent>`, `scripts/check_lss_parity.sh`); `include_lss!`'s warm build cost (`scripts/lss_build_cost.sh`, `docs/results-lss.md` K2) | byte-identical; **< 100 ms** | T64.2: every firmware **+0**, `.lss` and hand sheets identical; K2 tally **+8 ms**, showcase **+58 ms** (§7). T64.3: the same, K2 **−14** / **+72 ms** (§8). T64.4: the same, K2 **+9** / **+51 ms** (§9). T64.5: the same, K2 **+20** / **+74 ms** (§10). T64.7: the same, K2 **−4** / **+69 ms** (§12). T64.8 (no syntax, but the tree check meets a dynamic name): every firmware **+0**; K2 fired at **+105** / **+88 ms** on two readings of the first build, **−8** / **+60 ms** after one recovery (§13) | **holds** after one recovery |
| K62.1 (T64.5) | a sheet with no important rule cascades as it did: `cascade`'s four simple rows, instructions against the parent (`ce82fcab`) | flat (`docs/plan-lss-selectors.md` §5) | every row within **175** instructions of its parent (§10) | **holds** |
| K64.2 (T64.6) | instructions on every T64.0 arm, none of which names `:disabled` or `:readonly`, against the parent (`d39cf1e2`) | ≤ **+2%** | first build: `cascade` `k62.2` **+4.21%** (fired); after one recovery **+0.47%**, every other arm within ±0.0003% (§11) | **holds** after one recovery |
| K64.5 (T64.6) | widget-state re-cascades, counted (`tests/shadow.rs`, `a_disabled_and_a_readonly_rule_…`) | a pump with nothing changed re-cascades 0 nodes; a `read_only` flip the field alone | 0 nodes on every unchanged pump; a flip **1 root, 1 node**; opening a disclosure 1 root, 3 nodes (its subtree) | **holds** |
| K64.6 (T64.6) | instructions per frame that flips `:disabled`, against the same frame with no state rule (the showcase's Accordion, `k64_6`) | ≤ **1.5×** | **1.211×** (the widget-state re-cascade alone 1.149×) (§11) | **holds** |
| K64.5 (T64.7) | whole-tree cascades a host runs, counted (`Host::sheet_cascades`; `tests/lss_media.rs`, `tests/alloc_gate.rs`) | a resize inside a band, or a theme event that changes nothing: 0 nodes; a crossing: one cascade of the tree | **0** on every non-crossing resize and repeated theme event; a crossing (resize, scale or theme) **1 sheet, 3 nodes** (the whole tree); six resizes inside a band **0 allocations, 0 frees** (§12) | **holds** |
| K64.2 (T64.7) | instructions on every T64.0 arm, none of which has a media block, against the parent (`3b70388e`) | ≤ **+2%** | every arm within **+0.006%** (`grid` +2.25 M of 38.01 G; the rest within 60 instructions) (§12) | **holds** |
| K64.2 (T64.8) | instructions on every T64.0 arm, none of which declares a dynamic class, against the parent (`47c9e147`) | ≤ **+2%** | `cascade` `k62.2` **+0.83%** (a flag test a node); every other arm within ±0.17% (§13) | **holds** |
| K64.5 (T64.8) | widget-state re-cascades on a dynamic-class flip, counted (`tests/lss_classes.rs`) | a pump with no bit changed, or only a bit no rule names: 0 nodes; a flip: the node's subtree | 0 on every unchanged pump and on a flip of `odd` (no rule names it); a `.pos`/`.neg` flip **1 root, 1 node** (the label's subtree) of 5 (§13) | **holds** |
| K64.6 (T64.8) | instructions per frame that flips `.pos`/`.neg`, against the same frame with no rule naming either (`k64_6_t64_8_frame_arms`) | ≤ **1.5×** | **1.450×** (§13) | **holds** |
| K64.1 (T64.9) | the same sizes, with bytes A and B (`Style::arrange`, `Style::line_gap`) and the justify and line gap in `Patch` | the same | `Style` **108 B, 108 used** (host), 104 B on the target; `NodeState` **96 B**; `Patch` **140 B** (the two bytes ride in `Scalars`' padding) (§14) | **holds** |
| K64.2 (T64.9) | instructions on every T64.0 arm, none of which sets a justify or a line gap, against the parent (`81b6af26`) | ≤ **+2%** | `cascade` `k62.2` **+1.46%**; `crossover` +0.39–0.51%, `appearance` +0.40%, `grid` +0.19%, `1k/wrap+grid+stack` −0.23% (§14) | **holds** |
| K64.3 (T64.9) | each firmware's `.text` Δ against the parent; `scripts/check_text.sh`; `just stack` | ≤ **16 B**; the rest as above | first build +20 to +54 B (fired); after one recovery **+0** on five, **+2** on `firmware_interactive` (alignment: no symbol changed size); cascade delta 2,212 B; stack unchanged (§14) | **holds** after one recovery |
| K64.2 (T64.10) | instructions on every T64.0 arm, none of which sets an `align-self`, against the parent (`7d3a7613`, T64.9) | ≤ **+2%** | first build (honoured under `rich-style`): `1k/static` **+3.64%**, `either45/static` +3.42%, `appearance` +3.26%, `10/static` +2.85% (fired); after one recovery `10/static` **+2.33%**, `1k/static` +2.14% (fired); the fallback, honoured under the opt-in `margin` feature: every layout arm within **±0.002%**, `k62.2` −0.36% (§15) | **holds** on the fallback (Q4) |
| K64.1, K64.3 (T64.10) | the struct sizes; each firmware's `.text` Δ; `just stack` | as above | `Style` 108 B (108 used), `NodeState` 96 B, `Patch` 140 B (byte A's and `Scalars`' bits 3–5); every firmware **+0** `.text` and `.rodata`; stack unchanged (§15) | **hold** |
| K64.2 (T64.11) | instructions on every T64.0 arm, none of which sets an `overflow`, against the parent (`37f85101`, T64.10) | ≤ **+2%** | `cascade` `k62.2` **+1.39%**; `crossover` +0.31–0.96%, `appearance` +0.85%, `grid` +0.40% (§16) | **holds** |
| K64.1, K64.3 (T64.11) | the struct sizes; each firmware's `.text` Δ; `just stack` | as above | `Style` 108 B (108 used), `NodeState` 96 B, `Patch` 140 B (byte A's bit 6, `Scalars`' bits 6–7, `paint_mix` bit 24); first build `firmware_interactive` **+24** (fired), after one recovery every firmware **+0** `.text` and `.rodata`; stack unchanged (§16) | **hold** after one recovery |
| K64.2 (T64.12) | instructions on every T64.0 arm, none of which sets a decoration, against the parent (`df404b27`, T64.11) | ≤ **+2%** | first build `appearance` +1.64%, `crossover` +1.38–1.56% (under the bound; the same cause as K64.3's); shipped: `k62.2` **+0.22%**, every other arm −0.13% to +0.0000% (§17) | **holds** |
| K64.1, K64.3 (T64.12) | the struct sizes; each firmware's `.text` Δ; `just stack` | as above | `Style` 108 B, `NodeState` 96 B, `Patch` 140 B (`Scalars`' last byte); first build +36 to +90 B (fired), after a second shape +12 to +20 B (fired), after the third every firmware **−4 to +4** `.text`, `.rodata` +8; stack unchanged (§17) | **hold** after two recoveries |
| K64.7 (T64.13) | K86b on counters: instructions a tree at `transition == 0` executes with the shell's `transitions` on, against the same commit (`5890fd78`) with it off | ≤ **+2%** on `appearance` `still` and `hover` and the frame arm's `idle (floor)` | `still` **+6.64%**, `hover` **+6.63%**, `idle (floor)` **+2.69%** a frame; every other T64.0 layout arm +2.47% to +5.97% (§18) | **fires**: M86's stop confirmed, T64.13 and T64.14 do not ship |
| K64.2, K64.9 (T64.15) | instructions on every T64.0 arm, none of which has a row rule, against the parent (`1b14f4d0`, whose code is `acc30cc8`'s); `grid` is the `Repeat` arm | ≤ **+2%** | `grid` **+0.016%**; `cascade` `k62.2` **−1.13%**; every other arm within 184 instructions (§19) | **holds** |
| K64.9 (T64.15) | a row-state frame's damage, the journal's regions against the two rows' boxes (`fulgurite-agent/tests/row_states.rs`) | the rows' boxes, **1.00×** | **1.00×** (8,000 px² of 8,000), where every row recoloured reads 3.00× (§19) | **holds** |
| K64.1, K64.3 (T64.15) | the struct sizes; each firmware's `.text` Δ; `just stack` | as above | `Style` 108 B, `NodeState` 96 B, `Patch` 140 B (no per-node byte: the looks are per arena); every gated firmware **+0** `.text` and `.rodata`; the `alloc` tier's cascade firmware **+16** (record); stack unchanged (§19) | **hold** |
| K64.8 | T64.1: `cascade` `k62.2` instructions against its parent (`8bcc4e2c`), and `firmware_cascade`'s delta over the paint-only firmware | ≤ **+2%**; ≤ **2,304 B** | **−1.94%** (38.7201 → 37.9679 G); delta **2,212 B** (2,258 at the base) | **holds** (§6) |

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

## 3. T64.0 — the counter baselines

**Taken 2026-12-01**, once `perf_event_paranoid` read 1 (it read 4 on
2026-11-28, when T64.0 was built, and perf was refused). User-mode
`cpu_core` instructions, by the method above; each binary built with
`cargo build --release -p benches --bins` in a worktree of its commit.
Every row is the command

    setarch -R taskset -c 2 perf stat -e cpu_core/instructions/u -- env <row's env> target/release/<bin>

with the row's environment:

| row | env | `5f7ee17d` runs | min | `8bcc4e2c` runs | min |
|---|---|---|---:|---|---:|
| `crossover` `10/static` | `BENCH_ONLY=10/static BENCH_N=2000000` | 7,607,728,003 / 7,607,727,999 | **7.6077 G** | 7,607,727,996 / 7,607,727,996 | **7.6077 G** |
| `crossover` `either45/static` | `BENCH_ONLY=either45/static BENCH_N=1000000` | 9,184,728,971 / 9,184,728,968 | **9.1847 G** | 9,184,728,965 / 9,184,728,967 | **9.1847 G** |
| `crossover` `1k/static` | `BENCH_ONLY=1k/static BENCH_N=50000` | 18,831,784,205 / 18,831,784,203 | **18.8318 G** | 18,831,784,193 / 18,831,784,192 | **18.8318 G** |
| `crossover` `1k/wrap+grid+stack` | `BENCH_ONLY=1k/wrap+grid+stack BENCH_N=50000` | 17,884,893,462 / 17,884,893,462 | **17.8849 G** | 17,884,893,451 / 17,884,893,459 | **17.8849 G** |
| `grid`, 20,001 forced `mark_all` frames | `GRID_LOOP=20001` | 38,010,453,526 / 38,010,454,305 | **38.0105 G** | 38,010,454,384 / 38,010,453,528 | **38.0105 G** |
| `cascade` `k62.2 Named10 111 simple` | `BENCH_ONLY="k62.2 Named10 111 simple" BENCH_N=20000` | 148,606,165,978 / 148,606,166,603 (all five K62 rows) | — | 38,720,055,082 / 38,720,055,082 | **38.7201 G** |
| `appearance` `1k-toggles/still` | `BENCH_ONLY=1k-toggles/still BENCH_N=20000` | 7,933,497,349 / 7,933,497,322 | **7.9335 G** | 7,933,497,344 / 7,933,497,367 | **7.9335 G** |
| `appearance` `1k-toggles/hover` | `BENCH_ONLY=1k-toggles/hover BENCH_N=20000` | 7,935,477,319 / 7,935,477,319 | **7.9355 G** | 7,935,477,329 / 7,935,477,337 | **7.9355 G** |

- **The two commits are one baseline.** `git diff 5f7ee17d 8bcc4e2c
  --stat -- crates/` touches only tests (`fulgurite-lss/src/tests.rs`,
  `tests/cursor.rs`, `tests/overlay.rs`, `tests/support/`), and T64.0's
  other changes are the bench crate's; every row that both can isolate
  agrees to within 0.0000025% (`grid`'s run-to-run spread, ~900
  instructions, is the largest). `8bcc4e2c`'s column is T64.1's parent.
- **`k62.2` alone exists only from `9f1a7225`.** At `5f7ee17d`
  `BENCH_ONLY` does not reach `bench_cpu`, so its count is all five K62
  rows (148.6 G, M63's reading of the same quantity, §6.3 of
  `docs/results-style-capabilities.md`), and is printed, not used. The
  per-row baseline is `8bcc4e2c`'s, whose cascade and core code are
  `5f7ee17d`'s byte for byte; the bench change only stops the other four
  rows running.
- **Every arm moves under T63.0's injection on the counters**, which §4
  could not show for `k62.2` on the clock. T64.0's own binaries (built
  2026-11-28 at `9f1a7225`, the base and the 16-step `black_box`
  injection of §4 in `ops::resolve_self`, `ops::shaded` and
  `Patch::apply_to`), counted the same way, two runs each:

  | row | base | injected | Δ | run-to-run |
  |---|---:|---:|---:|---:|
  | `crossover` `10/static` | 7,607,727,759 | 8,721,727,821 | +14.64% | 8 |
  | `crossover` `either45/static` | 9,184,728,727 | 10,404,728,784 | +13.28% | 0 |
  | `crossover` `1k/static` | 18,831,783,952 | 21,457,530,674 | +13.94% | 5 |
  | `crossover` `1k/wrap+grid+stack` | 17,884,893,214 | 20,144,493,996 | +12.63% | 1 |
  | `grid` forced `mark_all` | 38,011,129,194 | 40,478,901,588 | +6.49% | 802 |
  | `cascade` `k62.2` | 38,720,054,865 | 38,960,383,666 | **+0.62%** | 4 |
  | `appearance` `still` | 7,933,497,229 | 8,847,497,451 | +11.52% | 12 |
  | `appearance` `hover` | 7,935,477,257 | 8,849,477,451 | +11.52% | 4 |

  `k62.2` moves by 240 M instructions against a run-to-run spread of
  four, so on the counters it resolves a cost far below K64.8's 2%. The
  two later cascade builds in that session's scratchpad, by their order
  §4's in-loop 16-step and 128-step injections, read +0.79% and +60.3%. Each binary's base count
  agrees with the table above to within 0.002% (`grid`) and 250
  instructions (the rest), which is what a rebuild of the same sources
  in another directory gives.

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
is the counters' question, and §3 answers it: every arm resolves it.

The script is the run's only tool and is not committed: it runs each
binary and reads its rows.

## 5. T64.0 — the sizes

`k64_1_m64_keeps_m63s_struct_bounds` prints, at the base: `Style` 108 B
(106 used; bound 108, `rich-style`), `NodeState` 96 B (95 used; bound
96), `Patch` 168 B (bound 168), 19.9 KB per 100 nodes. Plan §2.2's two
host tail bytes are free: a `[u8; 2]` field added to `Style` left it at
108 B, and a `[u8; 3]` one took it to 112 B and fired the row.

## 6. T64.1 — `Patch` gives its bytes back

Eight `Option<f32>` fields of `Patch` (`spacing`, `radius`,
`font_size`, `font_weight`, `shadow`, `pressed_dim`, `hover_dim`,
`line_height`) became `Patch::scalars`, a `Scalars`: eight bare `f32`s
and one presence byte, private, written only by the setters.

**Size** (`tests/cursor.rs`' K64.1 row, `tests/patch_setters.rs`):
`Patch` **168 → 140 B** on a 64-bit host, **28 B back** against plan
§2.3's estimate of 31 (`Scalars` is 36 B: 33 used and three of padding,
which a struct of its own cannot share with `Patch`'s other bytes).
Nothing is left in its tail: one more byte makes it 144 B (a `[u8; 1]`
field added to fire the row: "K64.1 fired: Patch is 144 B, bound 140").
The bound is lowered to 140 in the K64.1 row and in
`tests/padding_longhands.rs`. `Style` 108 B and `NodeState` 96 B do not
move (19.9 KB per 100 nodes).

**K64.8 on the counters: holds.** User-mode `cpu_core` instructions by
§3's method and commands, two runs a build, the minimum; the parent is
`8bcc4e2c` (§3's column), and the control is T64.1's code with 28 unread
bytes added to `Patch` (168 B, the parent's size), so the two halves of
the change read apart:

| row, iterations | parent `8bcc4e2c` | control (T64.1 code, 168 B) | T64.1 (140 B) |
|---|---:|---:|---:|
| `crossover` `10/static`, 2 M | 7,607,727,995 | +0.00% | **+0.00%** |
| `crossover` `either45/static`, 1 M | 9,184,728,964 | +0.00% | **+0.00%** |
| `crossover` `1k/static`, 50 k | 18,831,784,197 | −0.00% | **−0.00%** |
| `crossover` `1k/wrap+grid+stack`, 50 k | 17,884,893,453 | −0.00% | **−0.00%** |
| `grid`, 20,001 forced `mark_all` frames | 38,010,453,543 | −0.0007% | **+0.0040%** |
| `cascade` `k62.2 Named10 111 simple`, 20 k | 38,720,055,079 | −1.840% | **−1.943%** |
| `appearance` `1k-toggles/still`, 20 k | 7,933,497,325 | +0.00% | **−0.00%** |
| `appearance` `1k-toggles/hover`, 20 k | 7,935,477,323 | +0.00% | **+0.00%** |

(Runs: `k62.2` T64.1 37,967,904,646 / 37,967,904,647, control
38,007,571,807 / 38,007,571,805; every other row's two runs agree to
within 20 instructions, `grid`'s to within 800.) **The cascade got
cheaper, mostly from the code**: `Patch::apply_to` tests one mask byte
for the eight instead of eight `Option` tags, which is −1.84% of `k62.2`
at the old size, and the 28 B fewer per rule are another −0.10%. Not
attributed further. Every other arm is flat, as it should be: none of
them cascades a sheet per frame.

**The firmware** (`just firmware-delta 8bcc4e2c`, `size` profile):
`firmware_cascade` `.text` 19,384 → **19,338 (−46)**, `.rodata` 12,436 →
12,352 (−84); `firmware_interactive` `.text` 35,622 → 35,596 (−26),
`.rodata` 14,300 → 14,216 (−84); the other four +0. `scripts/check_text.sh`
green: the cascade delta **2,212 B** of 2,304 (92 B left, against 46 at
the base), the headline 17,126 B unchanged. `just stack` unchanged at
every row (the largest the caret toggle's 2,360 B of 4,096).

## 7. T64.2 — nested rules

A compile-time desugaring in the parser, so nothing below the parser
changes and K64.4 is the only rule that can judge it.

**The firmware** (`just firmware-delta 56d36c87`, `size` profile, on
T64.2's work tree): every one of the six binaries **+0** on `.text` and
`.rodata` (`firmware_interactive` 35,596 B, `firmware_cascade` 19,338 B,
§6's figures). `scripts/check_lss_parity.sh` (K1): all six identical
between the hand-written sheet and the `.lss` one. The firmware sheet
nests nothing, so this is K64.4's "a sheet that uses none of the syntax"
read directly.

**K2** (`just bench-lock ./scripts/lss_build_cost.sh 8`, 2026-12-01; load
1.06 before, 2.83 after, "quiet" by the lock's bound): eight warm builds
an arm, interleaved, median and spread in ms:

| crate | hand | const | macro | `include_lss!` adds | of which checks | of which the macro |
|---|---:|---:|---:|---:|---:|---:|
| tally (30 checks) | 472 (447–489) | 478 (466–495) | 480 (454–507) | **+8** | +6 | +2 |
| showcase (58 checks) | 1,448 (1,422–1,484) | 1,514 (1,464–1,535) | 1,506 (1,484–1,585) | **+58** | +66 | −8 |

**K2 holds**, inside the range `docs/results-lss.md`'s loaded M62 readings
put the showcase in (+46 to +92 ms). Neither sheet nests, so the parser's
extra work is one look-ahead per declaration, to its `;`; "the macro"
column, which is that work, is inside its own spread. The absolute times
are higher than M61's, as the showcase has grown since.

## 8. T64.3 — `calc()` and units

Compile-time again: a `calc(..)` is evaluated when the sheet is lowered,
so K64.4 is the rule that judges it.

**The firmware** (`just firmware-delta 33e5d2bc`, `size` profile): all
six binaries **+0** on `.text` and `.rodata`; `check_lss_parity.sh`
identical on all six. The firmware sheet uses no `calc` and no new unit.

**K2** (`just bench-lock ./scripts/lss_build_cost.sh 8`, 2026-12-01; load
0.99 before, 2.50 after, "quiet"):

| crate | hand | const | macro | `include_lss!` adds | of which checks | of which the macro |
|---|---:|---:|---:|---:|---:|---:|
| tally (30 checks) | 492 (458–517) | 483 (472–502) | 478 (456–518) | **−14** | −8 | −5 |
| showcase (58 checks) | 1,447 (1,421–1,498) | 1,496 (1,486–1,527) | 1,520 (1,502–1,548) | **+72** | +48 | +24 |

**K2 holds.** Neither sheet uses `calc`, and a value that is not one pays
one string comparison per word in a value; the macro's share moved from −8
(§7) to +24 ms between two readings of the same work, which is the size of
this arm's spread, not a cost.

## 9. T64.4 — the fill table in `.lss`

Compile-time: an `@fills` table lowers to `Fill` literals, and the core
is unchanged, so K64.4 judges it.

**The firmware** (`just firmware-delta d93fc348`, `size` profile): all
six binaries **+0** on `.text` and `.rodata`; `check_lss_parity.sh`
identical on all six. The firmware sheet has no `@fills`.

**K2** (`just bench-lock ./scripts/lss_build_cost.sh 8`, 2026-12-01; load
0.98 before, 2.94 after, "quiet"):

| crate | hand | const | macro | `include_lss!` adds | of which checks | of which the macro |
|---|---:|---:|---:|---:|---:|---:|
| tally (30 checks) | 480 (451–517) | 497 (462–545) | 489 (483–499) | **+9** | +17 | −8 |
| showcase (58 checks) | 1,444 (1,420–1,516) | 1,516 (1,470–1,557) | 1,495 (1,465–1,558) | **+51** | +72 | −21 |

**K2 holds.** Neither sheet has a fill table; `include_lss!` lowers the
whole file, so a table costs a sheet that has one its lowering, and a
sheet without one a scan of its items for `@fills` names.


## 10. T64.5 — `!important`

An important declaration is split off its rule into a rule of its own
whose selector is in the important tier: `Complex::important`, the
specificity key's top bit (`1 << 15`), above the three five-bit counts
(which reach `0x7fff` at most). A sheet is sorted when it is built, so
the tier is a sort key; the cascade's code did not change.

**The firmware** (`just firmware-delta ce82fcab`, `size` profile): all six
binaries **+0** on `.text` and `.rodata`; `check_lss_parity.sh` identical
on all six. The firmware sheet has no important declaration, and
`Complex::important` is a `const fn` no firmware calls at run time.

**K62.1 on the counters: holds.** `benches --bin cascade`, the four rows
of simple sheets, by §3's method and command (`BENCH_ONLY=<row>
BENCH_N=20000`), two runs a build; the parent `ce82fcab` built in a
worktree of its own:

| row | parent runs | T64.5 runs | Δ of the minima |
|---|---|---|---:|
| `k62.1 Ten10 2 Kind` | 5,242,503,996 / 5,242,504,033 | 5,242,504,012 / 5,242,504,011 | +15 |
| `k62.1 Ten10 showcase-shaped` | 7,082,739,270 / 7,082,739,261 | 7,082,739,129 / 7,082,739,115 | −146 |
| `k62.1 Named10 6 simple` | 8,487,484,438 / 8,487,484,441 | 8,487,484,398 / 8,487,484,400 | −40 |
| `k62.2 Named10 111 simple` | 37,967,906,256 / 37,967,906,255 | 37,967,906,091 / 37,967,906,080 | −175 |

Every difference is the size of one row's own run-to-run spread (37
instructions on the first) and none is a cost: the cascade runs the same
code on a sheet without the tier.

**K2** (`just bench-lock ./scripts/lss_build_cost.sh 8`, 2026-12-01; load
0.72 before, 1.93 after, "quiet"):

| crate | hand | const | macro | `include_lss!` adds | of which checks | of which the macro |
|---|---:|---:|---:|---:|---:|---:|
| tally (30 checks) | 460 (430–494) | 484 (451–504) | 480 (448–520) | **+20** | +24 | −5 |
| showcase (58 checks) | 1,438 (1,422–1,491) | 1,499 (1,450–1,527) | 1,512 (1,486–1,549) | **+74** | +61 | +14 |

**K2 holds.** Neither sheet has an important declaration; a declaration
pays one token test for the `!` it does not have.

## 11. T64.6 — `:readonly` and `:disabled`

`:readonly` is a widget state (`StateSet::READONLY`, in `WIDGET`), which
`TextInput` answers from `read_only`; `:disabled` (`StateSet::DISABLED`)
is two-phase: the cascade walks a node with every `:disabled` part unmet,
and walks a node it resolved disabled once more from its seed with the
part met. Both need `alloc`.

**The firmware** (`just firmware-delta d39cf1e2`, `size` profile): all six
binaries **+0** on `.text` and `.rodata`, `check_lss_parity.sh` identical,
`just stack` unchanged (the caret toggle's 2,360 B the largest). The first
build read `firmware_interactive` **+12 B**, which a symbol diff put
entirely on `TextInput`'s `Node::style_state`, the one new symbol: the
leaf firmware's vtable linked the override although nothing below `alloc`
asks it. It is `cfg(feature = "alloc")` now, and the delta is +0.

**K64.2 on the counters: fired, and held after one recovery.** §3's
method and commands, two runs a build, the parent `d39cf1e2` (T64.5) in a
worktree:

| row | parent (min) | first build | after the recovery |
|---|---:|---:|---:|
| `crossover` `10/static` | 7,607,729,330 | −0.0000% | **−0.0000%** |
| `crossover` `either45/static` | 9,184,730,289 | −0.0000% | **−0.0000%** |
| `crossover` `1k/static` | 18,831,785,552 | −0.0000% | **−0.0000%** |
| `crossover` `1k/wrap+grid+stack` | 17,884,894,798 | −0.0000% | **−0.0000%** |
| `grid`, 20,001 forced `mark_all` frames | 38,011,867,571 | +0.0014% | **+0.0003%** |
| `cascade` `k62.2 Named10 111 simple` | 37,967,906,139 | **+4.21%** (39,565,092,478) | **+0.47%** (38,146,224,624) |
| `appearance` `1k-toggles/still` | 7,933,498,698 | −0.0000% | **−0.0000%** |
| `appearance` `1k-toggles/hover` | 7,935,478,709 | −0.0000% | **−0.0000%** |

**The cause, profiled** (`perf record -e cpu_core/instructions/u` on
`k62.2`, by symbol): the first build had the second walk inline in
`cascade_nodes`' loop, a second copy of `apply_matching`, and with it
`style::matches` appeared as a symbol of its own (0.58% of the samples):
the loop had grown past what the inliner would fold `matches` into, so
every rule test became a call, on a sheet that names no `:disabled`.
**The recovery** moved the second walk into `disabled_phase`, cold and
never inlined, so the loop is the parent's but for one test of a value
hoisted out of it; `matches` is inline again and `k62.2` reads +0.47%,
about ten instructions a node. Every other arm cascades no sheet per
frame, and is flat.

**K64.5, counted** in `crates/fulgurite-shell/tests/shadow.rs`
(`a_disabled_and_a_readonly_rule_apply_on_their_frame_under_both_strategies`),
under `Boundaries<16>` and `Everything`: every pump with nothing changed
re-cascades **0** nodes; flipping a `TextInput`'s `read_only` re-cascades
**1 root, 1 node**; opening or shutting `#sec` re-cascades its subtree,
**1 root, 3 nodes**. `:disabled` adds no input of its own, so it adds no
re-cascade: whatever re-cascades a node re-decides it.

**K64.6 on the counters: holds.** `k64_6` in `examples/showcase`: the
Accordion demo, pressing the first and the second section's header in
turn, each frame opening one section and shutting the other. One arm a
process, `K64_6_N` frames, and a run at `K64_6_N=0` subtracted for the
setup; release test binary, `--test-threads=1`, §3's pinning, two runs
each (minimum):

    setarch -R taskset -c 2 perf stat -e cpu_core/instructions/u -- env K64_6_ARM=<arm> K64_6_N=<n> target/release/deps/showcase-<hash> --ignored --exact k64_6::k64_6_frame_arms --test-threads=1

| arm | `N=0` | `N=2000` | per frame | against `plain` |
|---|---:|---:|---:|---:|
| `plain` (the program's sheet) | 342,956,122 | 615,447,304 | 136,246 | 1 |
| `expanded` (+ two widget-state rules recolouring the open body) | 344,555,497 | 657,643,039 | 156,544 | 1.149 |
| `disabled` (+ the same two setting `disabled`, and `label:disabled`) | 344,669,110 | 674,682,623 | 165,007 | **1.211** |

The frame that flips `:disabled` costs **1.211×** the frame without a
state rule, under K64.6's 1.5×; of the 21%, 15 points are the
widget-state re-cascade M62/T62.7b already had, and the second walk adds
1.054× over it. Each arm asserts, on its first two frames, that the press
moved the sections and the arm's rules followed them, and prints how many
widget-state roots it re-cascaded (0, 400 and 400 over 200 frames).

## 12. T64.7 — `@media`

A media block lowers to its queries and its rules
(`style::Media`); a host composes the rules of the blocks that match its
window with its sheet into one sorted `SheetBuf`, and only when the set
that matches changes.

**The firmware** (`just firmware-delta 3b70388e`, `size` profile): all six
binaries **+0** on `.text` and `.rodata` (`firmware` 17,126, `firmware_interactive`
35,596, `firmware_bind` 21,730, `firmware_cascade` 19,338, `firmware_timer`
20,886, `firmware_partial` 38,026); `check_lss_parity.sh` identical on all
six; `scripts/check_text.sh` green. No firmware names a media type, and
`SheetBuf::compose` is `alloc`'s.

**K64.5, counted** (`crates/fulgurite-shell/tests/lss_media.rs`, under
`Boundaries<16>` and `Everything`, a tree of 3 nodes): every resize that
crosses no breakpoint (550 x 300, 800 x 290, 390 x 280) and a second theme
event that changes nothing cascade **0** sheets and **0** nodes; every
crossing (a resize over 600 px, under 400 px and back, `scale 2`, a theme
event each way) cascades **1 sheet, 3 nodes**. `tests/alloc_gate.rs`: six
resizes and the frames after them inside a band where a block matches,
**0 allocations, 0 frees, 0 nodes cascaded**; the crossing printed beside
them allocates nothing either (the composed sheet's buffer already holds
the rules).

**K64.2 on the counters: holds** (not T64.7's kill, read because a host's
pump now tests one more flag). §3's method and commands, two runs a build,
the parent `3b70388e` (T64.6) in a worktree:

| row | parent (min) | T64.7 (min) | Δ |
|---|---:|---:|---:|
| `crossover` `10/static` | 7,607,727,749 | 7,607,727,765 | +16 |
| `crossover` `either45/static` | 9,184,728,694 | 9,184,728,748 | +54 |
| `crossover` `1k/static` | 18,831,783,918 | 18,831,783,970 | +52 |
| `crossover` `1k/wrap+grid+stack` | 17,884,893,194 | 17,884,893,247 | +53 |
| `grid`, 20,001 forced `mark_all` frames | 38,011,529,660 | 38,013,783,066 | **+0.0059%** |
| `cascade` `k62.2 Named10 111 simple` | 38,146,223,151 | 38,146,223,154 | +3 |
| `appearance` `1k-toggles/still` | 7,933,497,256 | 7,933,497,239 | −17 |
| `appearance` `1k-toggles/hover` | 7,935,477,217 | 7,935,477,256 | +39 |

`grid` pumps a `Host`, whose after-update hook now tests whether a theme
event left the queries to ask: about 113 instructions a frame.

**K2** (`just bench-lock ./scripts/lss_build_cost.sh 8`, 2026-12-01; load
3.50 before, 2.33 after, "quiet"):

| crate | hand | const | macro | `include_lss!` adds | of which checks | of which the macro |
|---|---:|---:|---:|---:|---:|---:|
| tally (30 checks) | 480 (448–506) | 468 (448–490) | 476 (467–494) | **−4** | −11 | +7 |
| showcase (58 checks) | 1,479 (1,443–1,503) | 1,538 (1,512–1,606) | 1,548 (1,509–1,575) | **+69** | +59 | +10 |

**K2 holds.** Neither sheet has a media block; a sheet without one pays a
scan of its items.

## 13. T64.8 — run-time classes

A field declares dynamic classes (`#[widget_class("value", dynamic("pos",
"neg"))]`), its widget carries a `Classes` the application binds, and the
widget-state snapshot watches each node for the dynamic classes a rule
names; a flip re-cascades and marks the node's subtree.

**The firmware** (`just firmware-delta 47c9e147`, `size` profile): all six
binaries **+0** on `.text` and `.rodata`. The first build kept the dynamic
branch in `compound_matches` and `holds_but_states` in every build; both
are behind `cfg!(feature = "alloc")` now (no firmware has a snapshot to
read them from), and `Label`'s and `Button`'s field and `style_state`
override are `alloc`'s. `NodeDesc` does not grow: the dynamic names ride
in `classes` behind a prefix byte, and the flag is `flags` bit 7.

**The widgets** carry the bits on a host: `Label<&str>` 72 → **80 B**,
`Label<String>` 80 → **88 B** (`crates/fulgurite-widgets/tests/selectable.rs`),
`Button<()>` 80 → **88 B**, `Button<(), String>` 88 → **96 B**: one byte and
its padding, with `std` only. No `Style`, `NodeState` or `NodeDesc` byte;
the firmware's widgets are as they were, the alloc tier's included.

**The alloc tier** (`scripts/check_text.sh`'s record, not gated): its
cascade firmware `.text` 36,842 → **36,858 B** (+16), the snapshot's
masked compare in `restyle_widget_states` and the driver's emptiness gate;
its paint-only firmware unchanged (21,992 B). The first build failed that
record outright: `Label`'s and `Button`'s `classes` were `alloc`'s, and
`fixtures/embedded`'s assertion that the alloc-tier `Ui` is 1,448 B fired.
They are `std`'s now, and every matcher branch is behind
`style::DYNAMIC_CLASSES` (`alloc` and `rich-style`).

**K2: fired on the first build, held after one recovery**
(`just bench-lock ./scripts/lss_build_cost.sh 8`, 2026-12-01, each run
"quiet"). `style::names_contain`, which every `include_lss!` tree check
evaluates in `const`, tested each list entry for the dynamic form beside
the plain one, so a name found anywhere paid the second test on every entry
before it:

| build | tally adds | showcase adds | of which checks (showcase) |
|---|---:|---:|---:|
| first, run 1 (load 2.21 → 1.78) | +8 | **+105** | +62 |
| first, run 2 (load 1.64 → 2.26) | +2 | **+88** | +74 |
| recovery: a second pass for the dynamic form, after the plain one misses (load 1.84 → 2.60) | **−8** | **+60** | +58 |

The first run's +105 is past K2's 100 ms; its "macro" share (+42 ms) is
noise, since `include_lss!`'s expansion did not change in this task, and
the second run read +88. The recovery puts a name that is found on the
plain pass back at the parent's cost, and the dynamic pass runs only for a
name the plain pass misses: a dynamic class, or an error.

**K64.2 on the counters: holds**, without a recovery. §3's method and
commands, two runs a build, the parent `47c9e147` (T64.7) in a worktree:

| row | parent (min) | T64.8 (min) | Δ |
|---|---:|---:|---:|
| `crossover` `10/static` | 7,607,727,768 | 7,607,765,006 | +0.0005% |
| `crossover` `either45/static` | 9,184,728,747 | 9,184,765,948 | +0.0004% |
| `crossover` `1k/static` | 18,831,783,964 | 18,831,821,206 | +0.0002% |
| `crossover` `1k/wrap+grid+stack` | 17,884,893,251 | 17,855,680,460 | −0.16% |
| `grid`, 20,001 forced `mark_all` frames | 38,013,782,643 | 38,014,180,478 | +0.0010% |
| `cascade` `k62.2 Named10 111 simple` | 38,146,223,156 | 38,463,343,960 | **+0.83%** |
| `appearance` `1k-toggles/still` | 7,933,497,256 | 7,933,497,224 | −0.0000% |
| `appearance` `1k-toggles/hover` | 7,935,477,212 | 7,935,477,229 | +0.0000% |

`k62.2`'s +0.83% (317 M instructions over 20,000 cascades, 15.9 k a
cascade) is the cascade's per-node test of `NodeDesc::DYN_CLASSES` and the
class arm of `compound_matches` growing a branch; the other arms cascade no
sheet per frame. `1k/wrap+grid+stack`'s −0.16% is in no code this task
touched.

**K64.5, counted** (`crates/fulgurite-shell/tests/lss_classes.rs`, under
`Boundaries<16>` and `Everything`, a tree of 5 nodes): a count bound to a
label's text and to its `pos`, `neg`, `zero` and `odd` classes. Each step
that flips `.pos` or `.neg` re-cascades **1 root, 1 node**, the label's
subtree; 1 → 2 (only `odd`, which no rule names, flips) and −3 → −4
re-cascade **0**, as does every pump with nothing changed; two labels
flipping `.pos` together re-cascade 2 roots, 2 nodes.

**K64.6 on the counters: holds.** `k64_6_t64_8_frame_arms` in
`tests/lss_classes.rs`: each frame flips the count's sign, so the label's
text changes and `.pos`/`.neg` flip; `plain` cascades the file's sheet
less the three rules that name either class (the snapshot watches
nothing), `classed` the whole sheet. One arm a process, `K64_6_N` frames,
`K64_6_N=0` subtracted, release test binary, §3's pinning, two runs each
(minimum):

    setarch -R taskset -c 2 perf stat -e cpu_core/instructions/u -- env K64_6_ARM=<arm> K64_6_N=<n> target/release/deps/lss_classes-<hash> --ignored --exact k64_6_t64_8_frame_arms --test-threads=1

| arm | `N=0` | `N=2000` | per frame | against `plain` |
|---|---:|---:|---:|---:|
| `plain` | 1,204,073 | 16,417,614 | 7,607 | 1 |
| `classed` | 1,210,806 | 23,262,879 | 11,026 | **1.450** |

The arm is the least kind one there is: a five-node tree whose frame is
7.6 k instructions, against which re-asking three watched nodes and
re-cascading one with a six-rule sheet, twice (the ordinary walk, then
`dyn_walk`), is 3.4 k. T64.6's `:disabled` arm read 1.211× on a showcase
frame of 136 k.

## 14. T64.9 — `justify-content` and the cross gap

A derived row or column spreads the main-axis space its children leave
free by its `Justify` (`justify-content`), and a derived wrap or grid
leaves its `LineGap` between lines (`row-gap`), `spacing` staying the gap
along a line (`column-gap` is an alias of `spacing`). Both are plan §2.2's
bytes: `Style::arrange` (byte A, the justify in bits 0–2) and
`Style::line_gap` (byte B), under `rich-style` only.

**The sizes** (`tests/cursor.rs`, K64.1's row): `Style` **108 B, 108
used** on a host (106 at the parent: the two bytes are its tail padding),
104 B on the target, where neither byte is stored (`fixtures/embedded`
asserts it); `NodeState` 96 B; `Patch` **140 B**. `Patch` had no tail byte
(§6), so the justify and the line gap ride in `Scalars`' three bytes of
padding: a `[u8; 2]` there leaves both structs their size.

**The firmware** (`just firmware-delta 81b6af26`, `size` profile):

| build | `firmware` | `_interactive` | `_bind` | `_cascade` | `_timer` | `_partial` |
|---|---:|---:|---:|---:|---:|---:|
| first | +20 | **+54** | +36 | +20 | +36 | +36 |
| after one recovery | **+0** | **+2** | **+0** | **+0** | **+0** | **+0** |

`.rodata` +0 on every binary in both. The first build fired K64.3's 16 B:
the derive's `place` added `between` (the justify's per-gap share) to every
child's step, `main += size + spacing + between`, and `between` is a
constant `0.0` where nothing stores a justify, but `x + 0.0` is not `x` to
the compiler (it is `-0.0` for `x = -0.0`), so every firmware's every
derived row and column kept an add per child. The recovery adds it behind
`ops::HONOURS_JUSTIFY`, which folds. The +2 B left on
`firmware_interactive` is placement: a symbol diff (`llvm-nm -S`, hashes
stripped) finds every symbol the same size, 34,214 B named and 1,636 B of
outlined functions on both sides. `scripts/check_text.sh` green (the
headline 17,126 B, 0.87% off; the cascade delta 2,212 B of 2,304), and
`just stack` unchanged at every row (the caret toggle's 2,360 B the
largest).

**K64.2 on the counters: holds.** §3's method and commands, two runs a
build, the parent `81b6af26` (T64.8's close) in a worktree:

| row | parent (min) | T64.9 (min) | Δ |
|---|---:|---:|---:|
| `crossover` `10/static` | 7,607,767,092 | 7,637,766,527 | +0.39% |
| `crossover` `either45/static` | 9,184,768,060 | 9,231,767,506 | +0.51% |
| `crossover` `1k/static` | 18,831,823,288 | 18,924,072,738 | +0.49% |
| `crossover` `1k/wrap+grid+stack` | 17,855,682,570 | 17,815,082,005 | −0.23% |
| `grid`, 20,001 forced `mark_all` frames | 38,015,960,020 | 38,086,724,911 | +0.19% |
| `cascade` `k62.2 Named10 111 simple` | 38,463,346,032 | 39,023,430,079 | **+1.46%** |
| `appearance` `1k-toggles/still` | 7,933,499,264 | 7,965,498,549 | +0.40% |
| `appearance` `1k-toggles/hover` | 7,935,479,309 | 7,967,478,557 | +0.40% |

The parent's column agrees with §13's T64.8 column to within 2.2 M
instructions (`grid`) and 6 k (the rest). The layout arms pay the test of
each container's justify in `place` and the add behind the const per
child; `k62.2` (no layout) pays `Patch::apply_to`'s two more reads per
applied rule and two more bytes of `Style` per node, which is the nearest
mechanism and is not attributed further. Every row is under K64.2's 2%.

**The gates** (`crates/fulgurite/tests/justify.rs`,
`crates/fulgurite-widgets/tests/style_reads.rs`,
`crates/fulgurite/tests/patch_setters.rs`, the `.lss` crate's
`t64_9_justify_content_and_row_gap_lower`): their injections and the red
each printed are the plan's T64.9 entry.

## 15. T64.10 — `align-self`

A child's own cross alignment (`align-self`, `Arrange::align_self`, byte
A's bits 3–5 and `Scalars`' in `Patch`) overrides its parent's `align` in a
derived row, column and stack: in `layout` (scan 1's `loose_child` and
scan 2's `ops::round_limits`, so `fill` stretches the child) and in `place`.
A flow places each item at its line's top and has no cross alignment to
override, so a wrap and a grid do not honour it. No struct grows: `Style`
108 B (108 used), `NodeState` 96 B, `Patch` 140 B.

**K64.2 on the counters: fired, fired again after one recovery, and holds
on the fallback** (plan Q4, approved in advance: the opt-in `margin`
feature). §3's method and commands, two runs a build, the parent
`7d3a7613` (T64.9) built in a worktree:

| row | parent (min) | first build | after one recovery | the fallback (shipped) |
|---|---:|---:|---:|---:|
| `crossover` `10/static` | 7,637,766,527 | **+2.85%** | **+2.33%** | −0.0000% |
| `crossover` `either45/static` | 9,231,767,506 | **+3.42%** | +1.98% | −0.0000% |
| `crossover` `1k/static` | 18,924,072,738 | **+3.64%** | **+2.14%** | −0.0000% |
| `crossover` `1k/wrap+grid+stack` | 17,815,082,005 | +1.26% | +0.86% | −0.0000% |
| `grid`, 20,001 forced `mark_all` frames | 38,086,724,911 | +1.56% | +0.85% | +0.0017% |
| `cascade` `k62.2 Named10 111 simple` | 39,023,430,079 | +0.91% | +0.48% | −0.36% |
| `appearance` `1k-toggles/still` | 7,965,498,549 | **+3.26%** | +1.86% | −0.0000% |
| `appearance` `1k-toggles/hover` | 7,967,478,557 | **+3.26%** | +1.86% | −0.0000% |

(The parent's column is §14's T64.9 column, the same binaries.)

**The cause, profiled** (`perf record -c 200003 -e cpu_core/instructions/u`
on `crossover` `1k/static`, 20,000 frames, both builds, samples by symbol):
the growth is in the derived bodies, `Item::layout` +256 samples, `Item::place`
+157, `Card::layout` +75, `Card::place` +29, and `ops::round_limits` +75
(the rest moved between symbols by about as much as it grew). Annotated,
`Item::place` decodes every child's bits inline, `shr $3; and $7; jmp
*%rdi`: `ops::align_for` became a jump table per child at each of the three
sites (scan 1, scan 2, `place`), where the parent's `align` had been a
loop invariant. **The recovery** asks one masked test a child
(`Arrange::has_align_self`) and decodes out of line, cold (`ops::own_align`):
the layout arms fell to +1.98–2.33%, still over 2% on `10/static` and
`1k/static`. A tree with no `align-self` still pays the byte's load and test
per child per site, margin's shape (`docs/results-style-capabilities.md`
§5.3).

**The fallback**: `ops::HONOURS_ALIGN_SELF` is `margin` with `rich-style`,
so the parent's read folds away in every other build, the cascade applies
no `align-self` there (as it applies no margin), and the seeds declare no
`Fields::ALIGN_SELF`, so the sheet lint reports the rule. The bits are
still stored under `rich-style`. The opt-in's own cost is the recovery's
column above.

**The firmware** (`just firmware-delta 7d3a7613`, `size` profile): every
binary **+0** on `.text` and `.rodata`; `scripts/check_text.sh` green
(cascade delta 2,212 B); `just stack` unchanged at every row.

**The gates** (`crates/fulgurite/tests/align_self.rs`, under `margin`;
`style_reads.rs`'s `honours_align_self`; `patch_setters.rs`; the `.lss`
lowering's every-property and every-variant sheets): their injections and
the red each printed are the plan's T64.10 entry.

## 16. T64.11 — `overflow` as style

A derived container styled `overflow: clip` (`style::Overflow`, byte A's
bit 6, `Arrange::overflow`) clips its children to its box: its `layout`
stamps the bit into `NodeState::paint_mix` bit 24 (`ops::stamp_clip`, at
the derive's tail only, so no leaf pays the copy), its `paint` pushes a clip
of its rect around the children, and `ops::clips_at` answers it beside the
type's own `Node::clips_children`, for the audit's `W1003`, the visibility
pass and the agent's damage; the accessibility tree hides what it clips
away. Its `hit` refuses a point outside the box, as every derived
container's always has. No struct grows: `Style` 108 B (108 used),
`NodeState` 96 B, `Patch` 140 B (`Scalars`' last two bits).

**K64.2 on the counters: holds.** §3's method and commands, two runs a
build, the parent `37f85101` (T64.10) built in a worktree:

| row | parent (min) | T64.11 (min) | Δ |
|---|---:|---:|---:|
| `crossover` `10/static` | 7,637,765,013 | 7,661,765,046 | +0.31% |
| `crossover` `either45/static` | 9,231,765,964 | 9,320,766,000 | +0.96% |
| `crossover` `1k/static` | 18,924,071,220 | 19,090,571,269 | +0.88% |
| `crossover` `1k/wrap+grid+stack` | 17,815,080,459 | 17,910,280,490 | +0.53% |
| `grid`, 20,001 forced `mark_all` frames | 38,086,661,741 | 38,239,502,182 | +0.40% |
| `cascade` `k62.2 Named10 111 simple` | 38,882,108,551 | 39,424,347,800 | **+1.39%** |
| `appearance` `1k-toggles/still` | 7,965,497,173 | 8,033,497,177 | +0.85% |
| `appearance` `1k-toggles/hover` | 7,967,477,167 | 8,035,477,176 | +0.85% |

The parent's column agrees with §15's shipped column to within 1.3 k
instructions (`grid` 0.7 M). The layout and paint arms pay the copy at each
derived container's layout and the bit's test at its paint; `k62.2` (no
layout or paint) pays `Patch::apply_to`'s one more read per applied rule,
the nearest mechanism, not attributed further. The first build's counts,
before the recovery below, were the same to within 166 k instructions
(`grid`) and 40 (the rest): the recovery moved nothing the arms run.

**K64.3: fired on the first build, holds after one recovery.**
`just firmware-delta 37f85101`, `size` profile:

| build | `firmware` | `_interactive` | `_bind` | `_cascade` | `_timer` | `_partial` |
|---|---:|---:|---:|---:|---:|---:|
| first | +0 | **+24** | +0 | +0 | +0 | +0 |
| after one recovery | **+0** | **+0** | **+0** | **+0** | **+0** | **+0** |

`.rodata` +0 on every binary in both. The first build answered the clip
from the trait, as plan T64.11 said (`Node::clips_children` taking the
node's state, the derive answering from the bit). A symbol diff
(`llvm-nm -S`, hashes stripped) put all of it in that method: the base's
`fn(&self) -> bool { false }` bodies were one folded copy, and with the
state argument three copies of 8 B each stood in `firmware_interactive`'s
vtables (two of the provided body, one of the derived `DeviceUi`'s, which
answers `false` there); the provided body answering from the bit, with no
derived impl, was three copies of the provided body, +24 again. Moving the
derive's answer out of the trait into `ops::clips_at` (the bit, then the
type) left the trait as it was: +0 everywhere. `scripts/check_text.sh` green (the headline 17,126 B, 0.87%
off; the cascade delta 2,212 B of 2,304); `just stack` unchanged at every
row (the caret toggle's 2,360 B the largest).

**The gates** (`crates/fulgurite-agent/tests/overflow_clip.rs`, on a `Host`
under `Boundaries` with the agent attached, both `visible` and `clip`;
again under the opt-in `opacity` in `dev-shape`, whose fade stamp shares the
word; `style_reads.rs` measures the bit; `patch_setters.rs`; the `.lss`
crate's `t64_11_overflow_lowers`; `lss_parity`'s every-variant sheet): their
injections and the red each printed are the plan's T64.11 entry.

## 17. T64.12 — `text-decoration`, and the selection role

A `Label`'s `text-decoration: none | underline | line-through`
(`style::TextDecoration`) rides in the alignment's host byte
(`style::TextLook`: bits 0–1 the alignment, 2–3 the decoration), copied raw
into `NodeState::text_look` and handed unread to `Painter::text_run`, the
required text body (it was `text_spaced`, which took a `TextAlign`). The
renderer's `TextPaint` adds one `text::DECORATION` placement per inked line,
at the face's `post`/`OS/2` figures (`text::DecorationMetrics`, read once
when the shell's stack is built), which the software canvas and the GPU
fill in the run's colour. The palette gained a `selection` role (each core
palette's `accent` at alpha 64), the highlight of `TextInput`, `TextArea`
and `Selectable` when their own `selection_color` is unset. No struct
grows: `Style` 108 B, `NodeState` 96 B, `Patch` 140 B (the decoration plus
one in `Scalars`' last byte of padding); `TextInput`'s copy of the role is
`std`-only, so the firmware's `Ui` stays 1,184 B.

**K64.2 on the counters: holds.** §3's method and commands, two runs a
build, the parent `df404b27` (T64.11; its binaries are §16's shipped
column):

| row | parent (min) | first build | shipped | Δ shipped |
|---|---:|---:|---:|---:|
| `crossover` `10/static` | 7,661,765,046 | 7,773,765,059 | 7,653,765,052 | −0.10% |
| `crossover` `either45/static` | 9,320,766,000 | 9,449,766,003 | 9,311,766,000 | −0.10% |
| `crossover` `1k/static` | 19,090,571,269 | 19,367,321,267 | 19,070,321,246 | −0.11% |
| `crossover` `1k/wrap+grid+stack` | 17,910,280,490 | 18,188,880,505 | 17,886,480,490 | −0.13% |
| `grid`, 20,001 forced `mark_all` frames | 38,239,502,182 | 38,451,011,631 | 38,198,187,814 | −0.11% |
| `cascade` `k62.2 Named10 111 simple` | 39,424,347,800 | 39,608,986,895 | 39,512,075,955 | **+0.22%** |
| `appearance` `1k-toggles/still` | 8,033,497,177 | 8,165,498,199 | 8,033,498,201 | +0.0000% |
| `appearance` `1k-toggles/hover` | 8,035,477,176 | 8,167,478,195 | 8,035,478,188 | +0.0000% |

The first build read +1.38% to +1.64% on every layout and paint arm (under
the bound). Its cause was K64.3's below, `NodeState`'s layout: the shipped
build differs from it in the byte's type (and in the trait's provided
method, which these arms never call), and reads flat. `k62.2` pays
`Patch::apply_to`'s one more read per applied rule.

**K64.3: fired twice, holds after two recoveries.** `just firmware-delta
df404b27`, `size` profile:

| build | `firmware` | `_interactive` | `_bind` | `_cascade` | `_timer` | `_partial` |
|---|---:|---:|---:|---:|---:|---:|
| first | +40 | +36 | +40 | +40 | +40 | **+90** |
| a required `text_run` only, no provided `text_spaced` | +16 | +12 | +16 | +16 | +16 | **+20** |
| `TextLook` with a niche (shipped) | **+0** | **−4** | **+0** | **+0** | **+0** | **+4** |

`.rodata` +12 (first), +8 (the other two) on every binary, printed. The
symbol diffs (`llvm-nm -S`, hashes stripped) named two causes. **The first
build's `TextInput` also kept the role**, 4 B more of the firmware `Ui`
than the fixture's assert allows (1,184 B), so it did not build at all
until that copy went behind `std`. Then: **a provided `text_spaced`
forwarding to the required `text_run`** is a body in every painter's vtable
(+24 B in `firmware`, +56 B in `firmware_partial`, called by nothing there),
so the trait has `text_run` alone and a caller with an alignment passes
`TextLook::from_align`; `DisplayList::text_spaced` stays, inherent. And
**`ops::record_painted` +16 B on every firmware**: `TextLook` as a bare
`u8` has no niche where the `TextAlign` it replaced in `NodeState` had one,
and rustc orders one-byte fields by the values they leave unused (M63's
finding, `docs/results-style-capabilities.md`), so the struct's order
moved; the byte is an enum of its sixteen patterns now, and the order is
the parent's. `scripts/check_text.sh` green; `just stack` unchanged.

**The face's figures, against what is painted** (the pinned DejaVu Sans,
32 px, scales 1 and 2): each stroke's top row lands 0.25–0.44 px from the
baseline plus the face's offset (bound 1), its thickness is the face's
rounded (the underline 1 row at 1x and 3 at 2x, the strikeout 2 and 3), and
it spans each line's ink to within a pixel (`crates/fulgurite-shell/tests/text_decoration.rs` prints every
line). **The text seam had no underline metrics** (fontdue reads neither
table), which is why the shell's stack reads them with ttf-parser once, and
why `TextPaint` did not gain a method: a decoration is a placement.

**The gates** (`text_decoration.rs` in the shell; `svg.rs`'s
`a_decoration_is_written_as_text_decoration`; the GPU's
`a_decoration_reaches_both_backends`, run on the RTX 4070; `overlay.rs`'s
wrappers; `wire.rs`; `style_reads.rs`; `patch_setters.rs`; the `.lss`
gates): their injections and the red each printed are the plan's T64.12
entry.

## 18. T64.13 — K86b on counters: it fires, so M86's stop stands

**What K64.7 asks of K86b, written down before reading it.** K86b
(`docs/plan-transitions.md`) is "unused costs nothing": every tree at
`transition == 0` while the shell enables `transitions`, its rows
`appearance` `still` and `hover` and the frame arm's `idle (floor)`, and it
fired when a row left the base's wall-clock spread. Q10 and K64.7 move it
to counters and give the bound: each of those rows at most **+2%** of
instructions. The quantity is the feature's cost at `transition == 0`, so
the two sides are **one commit, `5890fd78`, built twice**: as it is, and
with `features = ["transitions"]` removed from `fulgurite-shell`'s
dependency on `fulgurite` (the only crate that turns it on; the binaries
differ, 572,528 against 571,784 B for `appearance`). The original reading
compared T86.0's commit with T86.1's; at the base the feature is the only
difference left between them that this reading could isolate, and nothing
writes a level on either side.

**Method.** §3's: `setarch -R taskset -c 2 perf stat -e
cpu_core/instructions/u`, two runs a side, the minimum; `appearance` by
§3's environment. The frame arm (`benches-competitive`'s `fulgurite-frame`,
3,000 rows) has no row selector, so both sides were built with one
uncommitted line after its `idle (floor)` print, `if
std::env::var_os("IDLE_ONLY").is_some() { return; }`, and run at 200 and
2,200 iterations: the difference over 2,000 is one idle frame, with the
setup, the font and the 20 warm-ups cancelled. Read 2026-12-01.

| row | `transitions` off | on | Δ |
|---|---:|---:|---:|
| `appearance` `1k-toggles/still` | 7,533,498,557 | 8,033,498,578 | **+6.64%** |
| `appearance` `1k-toggles/hover` | 7,535,498,590 | 8,035,478,598 | **+6.63%** |
| frame arm, 200 iterations, whole process | 470,739,306 | 480,679,851 | +2.11% |
| frame arm, 2,200 iterations, whole process | 3,817,495,455 | 3,917,466,000 | +2.62% |
| frame arm `idle (floor)`, one frame | 1,673,378 | 1,718,393 | **+2.69%** |

Run-to-run on every row is under 50 instructions. The `on` side's
`appearance` counts are §17's shipped column to within 410 instructions,
so this is the tree T64.12 measured.

**Every other T64.0 arm**, the same two builds, `counts.sh`'s rows (§3),
printed because K64.2's arms are the ones every later task is judged on:

| row | off | on | Δ |
|---|---:|---:|---:|
| `crossover` `10/static` | 7,253,765,005 | 7,653,765,040 | +5.51% |
| `crossover` `either45/static` | 8,851,765,979 | 9,311,766,000 | +5.20% |
| `crossover` `1k/static` | 18,080,321,208 | 19,070,321,237 | +5.48% |
| `crossover` `1k/wrap+grid+stack` | 16,878,480,456 | 17,886,480,487 | +5.97% |
| `grid`, 20,001 forced `mark_all` frames | 37,278,537,794 | 38,199,582,486 | +2.47% |
| `cascade` `k62.2 Named10 111 simple` | 39,608,989,548 | 39,512,076,062 | −0.24% |

**Verdict: K86b fires on counters, on all three of its rows**, and its
written response — the blend `#[cold] #[inline(never)]` behind the
`paint_mix & 0x8000` test — is the code already measured. So M86's stop
at T86.1 is confirmed on the new reading: **T64.13 and T64.14 do not
ship**, and K86c, K86e and the rest of K64.7 are not reached.

**Where it goes.** `perf record` on the same counter (`appearance`
`still`, sampled every 100,003 instructions) splits the +500 M about as
`Toggle::layout` +249 M, the derived `Toggles::layout` +145 M,
`Toggles::paint` +44 M, `ops::shaded` out of line +66 M, and
`ops::record_painted` +12 M — about 25 instructions per toggle per frame,
most of it in `shaded`'s callers rather than in `shaded`, which is more than
the load, test and branch the source adds: the feature changes the code
generated around the call, not only the call. The frame arm's binary is stripped and was not
attributed; its +45,015 instructions a frame are 15 per row. **The
wall-clock reading's attribution does not survive**: T86.1 called the
`idle (floor)` crossing "code placement, not the branch executing",
because that row lays nothing out; on counters the idle frame executes
2.69% more instructions with the feature than without, which placement
cannot do.

**Found, then fixed (2026-12-01).** The shell turned `transitions` on for
every program, and nothing writes a level, so every tree paid the rows
above for a blend no frame can reach. The shell no longer enables it:
the "off" column above is the build that ships, so every program gets the
rows' deltas back, with no change in what any frame paints (no shipped
code sets bit 15 of `paint_mix`). `transition_shade.rs`, the only caller
of a set level, moved to the core's tests behind `required-features =
["transitions"]`, and `just dev-shape` runs it with the feature.

## 19. T64.15 — `:hovered` and `:selected` on a row

`:hovered` and `:selected` on a `Repeat`'s row template's root, colours
only (`background`, `color`, `border-color`), lowered to three looks per
arena (`arena::RowLooks`: hovered, selected, both) that `Repeat::layout`
writes into the lit row's own `NodeState` after the row's layout, by ring
slot, in place of the tint it paints with none. The design is
`docs/lss-selectors-decision.md` §7; `Select` takes it through its
`Repeat` (`selectrow:hovered`); the choosers have no row template. Behind
`rich-style` (`ops::HONOURS_ROW_LOOKS`), as every run-time M64 capability.

**K64.1: no struct moves.** `Style` 108 B, `NodeState` 96 B, `Patch` 140 B
(`k64_1_m64_keeps_m63s_struct_bounds`). The looks are one `RowLooks` per
arena (three looks of a flag and three colours), and the row state the
look walks hold rides in `Interaction`'s padding.

**K64.2 and K64.9 on the counters: hold.** §3's method and commands, two
runs a build, the parent `1b14f4d0` (the design record's commit, whose
code is `acc30cc8`'s):

| row | parent (min) | T64.15 (min) | Δ |
|---|---:|---:|---:|
| `crossover` `10/static` | 7,253,766,519 | 7,253,766,536 | +0.0000% |
| `crossover` `either45/static` | 8,851,767,531 | 8,851,767,515 | −0.0000% |
| `crossover` `1k/static` | 18,080,322,706 | 18,080,322,723 | +0.0000% |
| `crossover` `1k/wrap+grid+stack` | 16,878,481,985 | 16,878,481,989 | +0.0000% |
| `grid`, 20,001 forced `mark_all` frames | 37,279,207,341 | 37,285,213,115 | **+0.016%** |
| `cascade` `k62.2 Named10 111 simple` | 39,608,991,046 | 39,162,851,246 | **−1.13%** |
| `appearance` `1k-toggles/still` | 7,533,499,749 | 7,533,499,565 | −0.0000% |
| `appearance` `1k-toggles/hover` | 7,535,499,750 | 7,535,499,584 | −0.0000% |

`grid` is K64.9's `Repeat` arm, its sheet with no row rule: +300 a frame,
the look's test per row and the tint's per paint. `k62.2` runs fewer
instructions: the matcher's state arm moved into `Pos::state_holds`, and
the cascade's code around it was generated differently; not attributed
further, since it is under the bound in the direction that does not fire.

**K64.9, the damage: 1.00×.** A hover move from row 2 to row 3 of a
`Repeat` with the agent attached damages 8,000 px², the two rows' boxes,
in two regions; recolouring every row damages 24,000 px² (3.00× the two
rows), which shows the quantity can exceed the bound.

**Found: the journal signed a repeater as one node**, so the plan's
gate could not be met by the look alone. A `Repeat` has no table
children, so the journal painted it as a leaf and charged any change in
any row to the whole list: the first build read **3.00×** for a hover
move, with the look and with the widget's tint alike. The journal now
splits a virtualizing node's commands by the row band each falls in,
from the node's own item extent and scroll offset (`journal::RowSig`),
and a change of rows alone damages those rows' boxes; a change of the
repeater's own commands (its fill, its clip) or of its geometry still
damages its box. So the widget's tint, with no rule, reads 1.00× too. Its
injection, every change damaging the node whole, reads 3.00× again.

**K64.3: every gated firmware +0.** `just firmware-delta 1b14f4d0`,
`size` profile: `.text` and `.rodata` +0 on all six; the cascade delta
2,212 B (bound 2,304); the headline 0.87% off (tolerance 1%); `just
stack` unchanged (the cascade's chain sheet 632 B). The `alloc` tier's
cascade firmware (`scripts/check_text.sh`'s record, not gated) read
36,868 → 36,924 B (+56) with the looks honoured on every `alloc` build,
and **36,884 B (+16)** behind `rich-style`, which is how it ships.

**The gates and their injections**, each red by name and green again
(`fulgurite-agent/tests/row_states.rs`, both strategies where a frame is
driven):

| gate | injection | red |
|---|---|---|
| a scrolled repeater (first row 3, window 7) paints the look on the row under the pointer | the plan's: the look written into window position `k`'s slot, not the ring slot | "drew the hovered look on [], not on row 4", both strategies: the slot is laid out again later in the loop and loses it |
| hovering paints the hovered row alone | the look on every row | every row of the window drawn hot, before the pointer arrived |
| selecting moves the selected look | `hot` read for both states | "the selected look is not on row 1 alone": nothing drawn |
| a hover move damages the two rows, 1.00× | the journal signing a repeater whole | "3.00x the two rows' boxes" |
| a more specific stateless rule wins | the row rules applied over the rest | the hovered look's background the row rule's, not the specific rule's |
| a palette role follows `set_palette` | the looks resolved against the light palette | the light palette's accent after `set_palette(DARK)` |
| `W1010` is silent on a `Repeat` root's row rule, reports a `List` root's | no arena-root match; the root visited for any arena | `Unmatched` on the `Repeat`'s; nothing on the `List`'s |
| `.lss`: `:selected` with a non-colour is refused at the declaration | the lowering's colour check dropped | `.row:selected { width: 1px; }` lowered to a `width` setter |
| `include_lss!`: a `:hovered` rule on a root setting `width` is refused; a row rule naming a non-root is refused | the offender ignored; any template name for a root | `tree_fail_row_width` compiled; `tree_fail_state_row` lost its first error |
| the two readers agree (`lss_parity.rs`) | the run-time reader's `SELECTED` mapped to `HOVERED` | rules 2 and 4 of `pass_row_states.lss` differ |

