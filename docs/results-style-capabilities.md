# Style capabilities: size limits, margin, shadow, alignment, opacity

M63's results (`docs/plan-style-capabilities.md`). Every figure an M63
kill rule or budget was judged on is recorded here once, with the
threshold beside it and the verdict, and cited from the plan, the design
spec and the book. The plan keeps each task's mechanism, its gates and
the red each injection printed. The target's per-node RAM rows and the
firmware's four-binary table are `docs/results-embedded.md`'s (its M63
sections, "RAM: `Style` 84 → 96 B" onwards); the per-task firmware
figures below are the same readings.

The task texts in §3–§8 were moved here from the plan's "Built" notes by
T63.7, as they were written; a `§n` or "item n" inside one is the plan's,
and "below" or "above" means within that task.

**Method, for every reading below.** Sizes and firmware bytes are counts,
which load does not move. From T63.6 on, K63.2 is judged on `perf stat`
user-mode `cpu_core` instruction counts, the process pinned to one
P-core and ASLR off (`setarch -R`, the `BENCH_ONLY`/`GRID_LOOP` loop
modes, `56f4b136`), the minimum of two runs, which repeat to the
instruction; the interleaved timings are printed beside a control that
adds the same bytes and no code, and are not judged. T63.1 and T63.2 were
judged on timings, before that reading was taken. **Every timing in this
document is LOADED**: the 1-minute load never fell under 1.0 in any
session, and each table names the load it was read at.

## 1. Thresholds and verdicts

| rule | quantity | threshold | at the close (`c01b1fe7`) | verdict |
|---|---|---|---|---|
| K63.1 | `size_of::<Style>()` over M63, `crates/fulgurite/tests/cursor.rs` (`k63_1_style_grows_at_most_24_bytes_over_m63`) | 84 + 24 = **108 B** (§0; owner, Q1) | **108 B** on a host (106 used), **104 B** on the target | **holds**, at the bound on a host |
| Q2 | `size_of::<NodeState>()` | **96 B** (owner) | **96 B** (95 used) | **holds** |
| Q3 | `size_of::<Patch>()` on the host, `padding_longhands.rs` | **168 B** (owner) | **168 B** (nothing left) | **holds**, at the bound |
| D4 | RAM per 100 nodes, `docs/results-embedded.md` | 24 KB | 19.5 KB on the target (200 B a node), 19.9 KB on a host (204 B) | **holds** |
| K63.2, counters | instructions a tree that uses none of a task's properties executes, per arm, against the parent | ≤ **+2%** a row (owner, 2026-11-25) | T63.6 holds, T63.3 holds (`grid` +1.99%), T63.4 **fired** on by default and ships opt-in (§8.2) | see each task |
| K63.2, timings | `crossover`, the `grid` pump, `cascade` `k62.2`, against the parent's spread | inside the spread (T63.1, T63.2); printed, not judged, from T63.6 on | T63.1 **fired** and was reverted, then held re-landed (§4); T63.2 **fired** and ships opt-in (§5.3) | see each task |
| K63.2, firmware | the paint-only `firmware`'s `.text` against `docs/results-embedded.md`'s headline | **1%** | **0.87%** off | **holds**; fired on the first build of T63.6, T63.3 and T63.4's bytes, each time taking K63.1's fallback |
| K4 | `firmware_interactive`'s `.text` Δ per task, `just firmware-delta <parent>`, `size` profile | **550 B** | the largest shipped Δ **+212 B** (T63.1) | **holds**; fired on T63.1's first build (1,950 B) |
| cascade delta | `firmware_cascade`'s `.text` over the paint-only firmware, `scripts/check_text.sh` | **2,304 B** (the script's bound, unmoved); the owner allowed 2,604 B over M63 (Q4) | **2,258 B** | **holds**; the allowance was not used |
| stack | `just stack`, every row | **4,096 B** | the largest, partial update, 2,360 B | **holds** |
| `.rodata` | every firmware's Δ per task | printed, not bounded (Q3) | +48, +48, +24, +0, +0 B on the two firmwares with a sheet, +0 on the rest | printed |

**K4 and the firmware per task**, on `size`, shipped shapes (`.text` Δ in
bytes; the headline is the paint-only firmware's distance from
`docs/results-embedded.md`'s, tolerance 1%):

| task, against | `firmware` | `_interactive` (K4) | `_bind` | `_cascade` (delta) | `_timer` | `_partial` | headline |
|---|---:|---:|---:|---:|---:|---:|---:|
| T63.0 baseline, `69e85811` | 16,978 | 35,388 | 21,356 | 19,184 (2,206) | 20,684 | 37,896 | — |
| T63.1, `a8228374` | +100 | +212 | +40 | +168 (2,274) | +20 | −124 | 0.59% |
| T63.2, `c6fa9caa` | +2 | −30 | −20 | +8 (2,280) | −16 | −76 | 0.60% |
| T63.6, `87ac905c` | +30 | +122 | +334 | +12 (2,262) | +182 | +264 | 0.78% |
| T63.3, `b885722e` | +16 | −72 | +24 | +12 (2,258) | +20 | +70 | 0.87% |
| T63.4, `a5d2688b` | +0 | +2 | −4 | +0 (2,258) | −4 | −4 | 0.87% |

The table collects the readings §4–§8 record task by task.
**By T63.4's design record the paint-only firmware had a few bytes left
under its 1%** (§8.1), so no later field can be honoured on the firmware
without a recovery.

## 2. The owner's decisions

- **2026-09-29**: M64's list waits until M62 and M63 are both closed
  (plan §6).
- **2026-11-24, §8.6 Q1–Q5, each as recommended.** Q1: D4 is read as its
  own text (grow as needed, printing the RAM per 100 nodes against
  24 KB), so K63.1 binds M63 and `Style` may reach 108 B. Q2: `NodeState`
  at most 96 B. Q3: `Patch` at most 168 B on the host, every firmware's
  `.rodata` Δ printed per task. Q4: the cascade firmware delta may rise
  to at most 2,604 B over M63, each task printing its figure and trying a
  recovery first. Q5: **T63.5 is dropped**; a fill table written in
  `.lss` joins plan §6.2's list for M64.
- **2026-11-25, T63.1**: profile the cost to its cause and recover it;
  only if it cannot be recovered, make `rich-style` opt-in. `perf` was
  enabled for this (`perf_event_paranoid` 1). It was recovered (§4.3),
  so `rich-style` stays implied by `std`.
- **2026-11-25, T63.2**: "Opt-in for now". `margin` stays an opt-in core
  feature that nothing implies; a later recovery that brings the default
  build under K63.2 may flip it.
- **2026-11-25, the rest of M63**: build T63.6, T63.3 and T63.4 (after
  its design record), and read K63.2 on instruction counts from T63.6 on,
  ≤ +2% an arm, with the timings printed beside a same-bytes control (a
  timing move the control shows too is not a firing). The reading was
  the coordinator's recommendation, taken when the owner chose the tasks;
  the owner may change it.
- **2026-11-26, T63.4**: if K63.2 fires, opacity takes T63.2's fallback,
  an opt-in core feature, `opacity`, stored and not applied by default.
  It fired (§8.2), and the fallback is what shipped.
- **Host-only under `rich-style`, by K63.1's fallback**: the shadow's look
  (T63.6, `ops::HONOURS_SHADOW_LOOK`), `text-align` (T63.3,
  `ops::HONOURS_TEXT_ALIGN`) and opacity (T63.4) are stored or honoured
  only where `rich-style` is, which `std` implies and no firmware
  enables, because each fired the firmware's arm (§6.2, §7.1, §8.1).
  Size limits are honoured there for K4 (§4.1). A firmware stores a
  shadow's look and paints the drop, stores no alignment, and stores no
  opacity.

## 3. T63.0 — the baselines

### 3.1 Sizes at `69e85811`

Size figures, which load does not move:

- firmwares, `size` profile, `.text` / `.rodata` B: `firmware`
  16,978 / 11,476; `firmware_interactive` 35,388 / 14,180;
  `firmware_bind` 21,356 / 12,152; `firmware_cascade` 19,184 /
  12,316 (delta 2,206 of 2,304); `firmware_timer` 20,684 / 11,736;
  `firmware_partial` 37,896 / 12,456, which is 80.5% of the 47,104 B
  ceiling;
- `just stack`: cold frame 1,288 B, warm 1,120, typed char 820,
  bound update 576, the chain sheet 608, timer session 1,440, band
  walk 1,256, partial update 2,200 / 2,312 (bound 4,096 each);
- `Style` 84 B (82 used), `NodeState` 88 B (88 used), `Patch` 128 B
  on the host.

### 3.2 K63.2's timing arms, and which can see a cost

- **Taken 2026-11-24 at `a46be964`, LOADED** (1-minute load 1.9–4.8 over
  the runs; it never fell under 1.0). Eight runs a side under `just
  bench-lock`, the parent's binaries interleaved run by run with a build
  that adds a 16-step `black_box` loop to `ops::resolve_self` and to
  `Patch::apply_to`. Median of run medians, spread over runs:

  | row | `a46be964` | spread | injected | spread | ratio |
  |---|---|---|---|---|---|
  | `crossover` `10/static` | 135.45 ns | 133.05–162.31 | 140.25 | 138.78–145.42 | 1.035 |
  | `crossover` `1k/static` | 13,221.94 ns | 13,172.52–13,395.75 | 14,350.52 | 14,186.07–15,115.24 | 1.085 |
  | `crossover` `1k/wrap+grid+stack` | 12,664.12 ns | 12,591.30–12,754.09 | 14,104.42 | 13,984.49–14,141.61 | 1.114 |
  | `crossover` `100k/static` | 1,553,160.54 ns | 1,539,730.14–1,594,848.64 | 1,673,232.29 | 1,661,494.36–1,777,645.93 | 1.077 |
  | `cascade` `cascade_deep (whole table)` | 14,318.11 ns | 14,153.35–14,489.79 | 14,214.15 | 14,109.93–14,682.41 | 0.993 |
  | `cascade` `k62.1 Ten10 2 Kind` (cpu) | 14,099.92 ns | 14,029.91–14,213.75 | 14,419.01 | 14,155.51–14,631.60 | 1.023 |
  | `cascade` `k62.1 Named10 6 simple` (cpu) | 21,689.81 ns | 21,373.54–22,010.74 | 21,788.94 | 21,549.06–22,107.84 | 1.005 |
  | `cascade` `k62.2 Named10 111 simple` (cpu) | 98,987.25 ns | 98,446.78–99,410.10 | 104,346.41 | 103,746.57–104,547.99 | 1.054 |
  | `grid` `mark_all` cascade | 21.54 µs | 21.04–21.87 | 21.62 | 21.30–22.21 | 1.004 |
  | `grid` `mark_all` layout | 20.13 µs | 20.02–20.70 | 22.05 | 21.85–22.63 | 1.095 |
  | `grid` `mark_all` pump | 77.29 µs | 76.62–77.84 | 79.52 | 78.66–80.40 | 1.029 |

  Every `crossover` row, the `grid` layout and pump, and `k62.2` move
  outside their spread under the injection, so they can judge K63.2.
  **`cascade_deep (whole table)`, `k62.1 Named10 6 simple` and the
  `grid` pump's cascade column do not**: they are dominated by matching
  and apply a patch to few nodes, so a new `Patch` field's apply cost is
  invisible to them. A task adding a `Patch` field is judged on `k62.2`
  (2,308 matches per cascade) and on `firmware_cascade`'s `.text`. The
  script is the run's only tool and is not committed: it runs each binary
  and reads its rows.

## 4. T63.1 — size limits and aspect ratio

### 4.1 Sizes, and the first build's firmware

- **Sizes (K63.1, Q2, Q3), as re-landed:** `Style` 84 → **96 B** (94
  used, bound 108), `NodeState` **88 B** (bound 96), `Patch` 128 →
  **144 B** on the host (bound 168); **184 B per node, 18.0 KB per 100
  nodes** against 24 KB. The first build was 92 / 140 B; the mask byte
  took `Style` to 96, and leaves three tail bytes for the tasks after.
- **K4 fired, and K63.1's fallback was taken for it.** With the clamps
  linked, `firmware_interactive` grew **1,950 B** against 550
  (`ops::limited_box` 450 B, `limited_offer` 444, `narrowed` 192,
  `stretched` 104, and the derived `place` bodies). So the code that
  honours the limits is behind a core feature, **`rich-style`**, which
  `std` implies and no firmware enables, M86's `transitions` shape: the
  fields exist in every build, so sizes do not depend on it, and without
  it a limit is stored and not applied (the cascade's arm is gated too).
  No D3 mechanism was needed, because the derive emits calls to core
  functions whose bodies the feature decides. Without it, on `size`:
  `firmware` +76 B, `firmware_interactive` **+28 B** (bound 550),
  `firmware_bind` +66, `firmware_cascade` +36 (its cascade delta
  2,166 B of 2,304), `firmware_timer` +66, `firmware_partial` −42;
  `.rodata` +36 B on the two firmwares with a sheet, +0 on the others.
  A first gated build was +260 B on `firmware`: an unconditional store
  in the emitted `place` changed two inlining decisions, and keeping the
  stretch's condition at the call site recovered it.
- `just stack` (first build): cold frame 1,288 → 1,304 B, warm 1,120 →
  1,136, chain sheet 608 → 616, timer session 1,440 → 1,456, the rest
  unchanged. As re-landed, §4.5.

### 4.2 K63.2 fired, and T63.1 was reverted

- **K63.2 fired, and T63.1 was reverted** (the code is in history at `69936c2d`,
  reverted by `a8228374`). Eight runs a side under
  `just bench-lock`, the parent's binaries interleaved run by run, 1-minute
  load 1.7–7.2 (LOADED by the brief's rule; the 1.0 threshold never came).
  Median of run medians, spread over runs:

  | row | parent | spread | `rich-style` on | spread | ratio | `rich-style` off | spread | ratio |
  |---|---|---|---|---|---|---|---|---|
  | `crossover` `10/static` | 133.77 ns | 132.07–135.92 | 150.37 | 147.97–183.58 | 1.124 | 134.66 | 131.97–137.77 | 1.002 |
  | `crossover` `1k/static` | 13,263 ns | 13,214–13,499 | 15,839 | 15,602–16,020 | 1.194 | 13,411 | 13,134–13,823 | 1.008 |
  | `crossover` `1k/wrap+grid+stack` | 12,701 ns | 12,621–12,986 | 14,362 | 14,200–14,449 | 1.131 | 12,713 | 12,594–13,283 | 0.991 |
  | `grid` `mark_all` layout | 20.40 µs | 20.23–21.00 | 30.48 | 30.38–30.75 | **1.494** | 20.56 | 20.14–21.08 | 1.008 |
  | `grid` `mark_all` pump | 78.14 µs | 77.06–79.94 | 88.24 | 87.84–88.64 | 1.129 | 79.97 | 78.34–81.27 | 1.028 |
  | `cascade` `k62.2` (cpu) | 99,821 ns | 99,401–102,011 | 99,600 | 98,808–100,723 | 0.998 | 107,232 | 106,090–109,266 | 1.076 |

  ("Off" is the same tree with the limit checks forced false, so
  only `Style`'s eight bytes remain; the parent and "off" columns are a
  second interleaved run, which is why the parent figures differ. Its
  `k62.2` ratio is the reverse of "on"'s and the last two runs of that
  pass were taken at load 7.2 and 5.7; it is not read as a finding.)
  **A tree that sets no limit pays up to 49% of its layout** with the
  clamps linked. Six variants were measured on `grid` (3–4 runs a side)
  to find why, and none recovered it: the struct compare as one OR
  (`Limits::is_none`, then as two combined loads), the helpers marked
  `#[cold]`, their arguments passed by value rather than `&Style`, the
  label's room moved out of line, the kit functions forced
  `#[inline(always)]` (30.5–31.6 µs each), and an `is_none` that answers
  `true` from a `black_box` without reading the fields (31.2 µs). With
  every branch's body made trivial the layout still read 26.0 µs, and
  with the branches compiled out 21.0. So it is **the presence of the
  branches and of the calls, not the work in them** — consistent with
  code placement or register allocation across the derive's per-child
  bodies, which this machine cannot profile (`perf_event_paranoid` is 4,
  and there is no valgrind). §5's rule is "fixed before the next task
  starts, or reverted"; the fix is not known, so it is reverted.

### 4.3 Profiled: four causes

- **Profiled 2026-11-25: four causes, none of them the branches.** Read
  with `perf stat` and `perf record`/`perf annotate` on the user-mode
  `cpu_core` counters, the process pinned to one P-core, on the rows
  alone (`GRID_LOOP` and `BENCH_ONLY`, `56f4b136`): instruction counts do
  not move with the load, which stayed 3–35 for the whole session.
  The parent (`a8228374`), `69936c2d`, and the re-landing, for 20,001
  forced `mark_all` frames of `grid`:

  | | instructions | cycles | branch misses | L1i misses |
  |---|---|---|---|---|
  | parent | 37.16 G | 9.13 G | 27.8 M | 30.2 M |
  | `69936c2d` | 39.25 G (+5.6%) | 10.18 G (**+11.6%**) | 28.5 M | 32.8 M |
  | re-landed | 37.42 G (+0.7%) | 8.88 G (−2.7%) | 24.2 M | 31.0 M |

  and for `crossover`'s rows (instructions; cycles in brackets):

  | row, iterations | parent | `69936c2d` | re-landed |
  |---|---|---|---|
  | `10/static`, 2 M | 7.48 G (1.57 G) | 8.16 G, +9.0% (1.74 G) | 7.64 G, +2.1% (1.63 G) |
  | `1k/static`, 50 k | 18.42 G (4.06 G) | 20.31 G, +10.3% (4.48 G) | 18.78 G, +2.0% (4.03 G) |
  | `1k/wrap+grid+stack`, 50 k | 17.62 G (3.87 G) | 19.34 G, +9.8% (4.28 G) | 17.77 G, +0.9% (3.73 G) |

  1. **A store-forwarding stall, half the cost.** `text_room`'s new
     branch un-inlined `fulgurite_widgets::ops::text_limits`, which took
     the offer by pointer and, because the cold call needed it in memory,
     copied it with one 16-byte load right after its caller had stored it
     field by field. That load cannot be forwarded: 48.9% of
     `text_limits`' cycle samples sat on the instruction after it, and
     `text_limits` was 7,315 of 51,278 samples, about 2,800 calls a
     frame at ~26 cycles each. Inlining it (the previous session's
     `#[inline(always)]` variant) moved the same 16-byte copy into
     `Label::layout` (40% of its samples), and passing `&Constraints`
     kept it. **Passing the offer to every cold helper as four `f32`s**
     (`ops::limited_offer`, `ops::limited_box`, the label's
     `limited_room`; M85's `ops::round_limits` shape) took `grid` from
     10.16 G to 9.07 G cycles against the parent's 9.05 G.
  2. **The derive's per-node copy of `Style`.** `let me = style[i]`
     copied 92 B with overlapping 16-byte stores (at +0x40 and +0x4c),
     and the next read of `limits` was an 8-byte load the two split: a
     second stall, 12.7% of a `GridRow::layout`'s samples. And **the copy
     makes every container pay for `Style`'s size whatever reads it**:
     the parent with eight unread bytes on `Style` (92 B, no new code)
     read `crossover` `10/static` ×1.043 and `1k/wrap+grid+stack` ×1.026,
     and with twelve (96 B) `1k/wrap+grid+stack` ×1.042. Borrowed
     (`let me = &style[i]`), the same eight bytes read ×0.955 and ×1.004.
     **The firmware wants the opposite**: borrowed, `firmware_cascade`
     grew 538 B under `size`'s fat LTO (its cascade delta 2,808 B
     against 2,304) while the paint-only firmware shrank 64. So the
     derive borrows where `std` is (`ops::BORROW_OWN_STYLE`) and copies
     on the firmware.
  3. **`Limits::is_none` as written was twelve instructions per node**
     — an 8-byte vector load, two shuffles, two ORs and two byte loads,
     not the two scalar loads its comment promised. A private one-byte
     mask, kept by `Limits::with` and `Limits::with_ratio`, makes it one
     compare. An `is_none` reading one `u16` (the floor of any check)
     had cut `1k/wrap+grid+stack`'s instructions from +5.1% to +1.5%.
  4. **A cold call in the middle of a leaf's layout cost four register
     saves on every call.** `Fixed::layout` ends in a tail call to
     `record_painted`; with `limited_box` inlined into its middle through
     `resolve_self`, it pushed and popped `r12`–`r15` around a call that
     never happens. `ops::settle` is `record_painted(resolve_self(..))`
     with the limits' call at the tail, so the hot arm saves nothing; the
     derive's containers and the eleven widget call sites whose layout
     ends that way use it.

  The previous session's six variants each changed one of these and left
  the others, which is why none recovered it, and why "the presence of
  the branches" read true: a trivial body still needed the offer in
  memory. What is left is a byte compare and a predicted branch per node
  at each site (+0.9% to +2.1% instructions on `crossover`, +0.7% on
  `grid`), and the timing arms cannot see it.

### 4.4 K63.2 holds as re-landed

- **K63.2 holds as re-landed.** Eight runs a side, the parent's binaries
  interleaved run by run, 1-minute load 5.5–7.6 (LOADED; the 1.0 never
  came). Median of run medians, spread over
  runs:

  | row | parent | spread | re-landed | spread | ratio |
  |---|---|---|---|---|---|
  | `crossover` `10/static` | 137.69 ns | 135.05–140.16 | 135.00 | 134.07–135.54 | 0.980 |
  | `crossover` `either45/static` | 334.89 ns | 333.30–347.56 | 325.36 | 323.86–341.17 | 0.972 |
  | `crossover` `1k/static` | 13,411.84 ns | 13,341.97–13,681.41 | 13,200.88 | 13,111.27–13,792.59 | 0.984 |
  | `crossover` `100k/static` | 1,698,823 ns | 1,580,532–2,061,970 | 1,648,361 | 1,581,502–1,981,956 | 0.970 |
  | `crossover` `1k/wrap+grid+stack` | 12,728.42 ns | 12,643.37–14,327.31 | 12,940.96 | 12,729.18–13,987.45 | 1.017 |
  | `grid` `mark_all` layout | 20.78 µs | 20.27–20.95 | 20.13 | 19.75–22.37 | 0.969 |
  | `grid` `mark_all` pump | 79.70 µs | 79.44–82.75 | 78.22 | 77.55–86.70 | 0.981 |
  | `cascade` `k62.2 Named10 111 simple` (cpu) | 109,043 ns | 106,459–120,797 | 101,350 | 99,654–104,934 | 0.929 |

  Every re-landed median is inside the parent's spread or below it. A
  second interleaved run read `1k/wrap+grid+stack` at ×0.997. The
  `cascade` run (load 6.2–12.5) also read `k62.1 Ten10 showcase-shaped`
  at ×1.051, a row T63.0 found blind to a `Patch` field's apply cost
  and not one of K63.2's; it is recorded, not judged. **`rich-style`
  stays on with `std`; the fallback is not taken.**

### 4.5 The size gates as re-landed

- **The size gates as re-landed**, on `size` against `a8228374`:
  `firmware` +100 B, `firmware_interactive` **+212 B** (K4, bound 550),
  `firmware_bind` +40, `firmware_cascade` +168 (its delta 2,274 B of
  2,304, so `scripts/check_text.sh`'s bound did not move), `firmware_timer`
  +20, `firmware_partial` −124; `.rodata` +48 B on the two firmwares with
  a sheet, +0 on the rest; the paint-only headline 0.59% off (tolerance
  1%). The copy written as `ops::BORROW_OWN_STYLE`'s `else` arm costs the
  firmware 86 B more than a plain `let me = style[i]` (interactive +126);
  it is kept for one emitted body on both targets. `just stack`: cold
  frame 1,288 → 1,312 B, warm 1,120 → 1,144, chain sheet 608 → 624,
  timer session 1,440 → 1,472, the rest unchanged (bound 4,096 each).
  `scripts/check_bss.sh` green.

## 5. T63.2 — margin

### 5.1 Sizes and firmware

- **Sizes (K63.1, Q2, Q3):** `Style` 96 → **100 B** (98 used, bound 108),
  `NodeState` **88 B** (bound 96), `Patch` 144 → **160 B** on the host
  (bound 168, so **8 B are left for T63.3, T63.4 and T63.6's `Patch`
  fields**); 188 B per node, 18.4 KB per 100 nodes against 24 KB.
- **Firmware, on `size` against `c6fa9caa`:** `firmware` +2 B,
  `firmware_interactive` −30 B (K4, bound 550), `firmware_bind` −20,
  `firmware_cascade` +8 (its delta 2,280 B of 2,304, so
  `scripts/check_text.sh`'s bound did not move), `firmware_timer` −16,
  `firmware_partial` −76; `.rodata` +48 B on the two firmwares with a
  sheet, +0 on the rest; the paint-only headline 0.60% off (tolerance 1%).
  `just stack`: cold frame 1,312 → 1,320 B, warm 1,144 → 1,152, the rest
  unchanged (bound 4,096). **One shape cost the firmware 518 B and the cold
  frame 336 B with every margin path folded away**: the derive's layout
  sites named the offer (`let lim = ..;`) before choosing between the
  margin call and the plain one, and under `size`'s fat LTO that moved
  `_start`'s stack slots and inlining; with the offer written inline in the
  plain arm, as the site always had it, the firmware is back to +2 B.

### 5.2 What a tree with no margin pays

- **What it costs a tree with no margin**, read on the counters first
  (T63.1's method; user-mode `cpu_core`, pinned, ASLR off with
  `setarch -R`, which made the counts repeat to the instruction). The
  derive checks each child's margin once per layout site (one four-byte
  compare and a branch, the work in `#[cold]` helpers) and loads it once
  per `place` site:

  | row | parent instructions | T63.2 | Δ |
  |---|---:|---:|---:|
  | `crossover` `10/static`, 2 M | 7.636 G | 7.729 G | +1.2% |
  | `crossover` `either45/static`, 1 M | 9.159 G | 9.285 G | +1.4% |
  | `crossover` `1k/static`, 50 k | 18.781 G | 19.063 G | +1.5% |
  | `crossover` `1k/wrap+grid+stack`, 50 k | 17.774 G | 18.448 G | +3.8% |
  | `grid`, 20,001 forced `mark_all` frames | 37.421 G | 37.684 G | +0.7% |

  The flow row pays most because a `wrap`'s and a `grid`'s `place` walk
  their children twice. **Cycles moved more than instructions on the
  small trees** — `either45/static` +5–7%, `10/static` +3–6% (minimum of
  five interleaved runs each, at 1-minute loads of 11–18) — and topdown
  puts it in the front end (`tma_frontend_bound` 16.5% → 21.2% on
  `either45`): the derived bodies are larger, with the cold arms' call
  set-up placed after their hot paths. **Three shapes were measured and
  not taken**: the first, with the sides as `[u8; 4]` and the work inline
  (`crossover`'s `1k/static` +13.4% instructions: the compiler split the
  compare into four byte loads and turned the margin's arithmetic into
  branch-free selects on the hot path); one cold helper per check with the
  margin loaded once (`either45` +2.2% instructions, cycles no better);
  and a plain body and a margin body per container, chosen once on the OR
  of the children's margins (`10/static` +5.1% instructions: both bodies
  call every child, and the children stopped being inlined). Two
  hypotheses were tested and are not the cause: a 100 B `Style` row splits
  more loads across cache lines (`mem_inst_retired.split_loads` 2.3 M →
  9.4 M on `either45` with four unused bytes on the parent's `Style`, which
  read no slower), and aligning `Style` to 8 or 16 B recovered nothing.

### 5.3 K63.2 fired with margin on by default

- **K63.2 fired with margin on by default, so it is opt-in** — the
  owner's ruling for T63.1's case (recover the cost, or make the feature
  opt-in), applied here. Eight runs a side, the parent's binaries (`c6fa9caa`)
  interleaved run by run under `just bench-lock`, every read LOADED
  (1-minute load 4–20). Median (parent's spread) → median:

  | row | margin on, read 1 | margin on, re-read | `margin` off (default), read 1 | off, re-read (quiet by the lock) |
  |---|---|---|---|---|
  | `crossover` `10/static` | 136.22 (133.80–444.67) → 149.02, ×1.094 | 138.37 (133.42–149.37) → 145.34, ×1.050 | 138.56 (133.06–165.59) → 141.06, ×1.018 | — |
  | `crossover` `either45/static` | 329.65 (324.05–619.07) → 347.77, ×1.055 | 332.42 (322.06–344.20) → **354.53, ×1.067** | 329.81 (325.33–501.17) → 330.87, ×1.003 | — |
  | `crossover` `1k/static` | 13,496.83 (13,108.44–22,105.76) → 14,117.37, ×1.046 | 13,488.41 (13,137.20–15,587.39) → 15,244.94, ×1.130 | 13,373.94 (13,047.87–16,880.57) → 13,461.85, ×1.007 | — |
  | `crossover` `1k/wrap+grid+stack` | 12,975.88 (12,672.98–13,468.48) → **13,606.55, ×1.049** | 13,330.10 (12,789.91–14,881.11) → 13,488.44, ×1.012 | 12,970.17 (12,798.12–13,919.13) → 13,108.60, ×1.011 | — |
  | `grid` `mark_all` layout (µs) | 20.13 (19.86–20.71) → 20.30, ×1.009 | — | 20.13 (19.81–20.72) → 19.87, ×0.987 | 20.00 (19.65–20.29) → 19.91, ×0.996 |
  | `grid` `mark_all` pump (µs) | 79.76 (77.88–82.33) → 79.98, ×1.003 | — | 79.84 (77.81–99.97) → 78.26, ×0.980 | 78.41 (78.05–79.90) → 78.11, ×0.996 |
  | `cascade` `k62.2 Named10 111 simple` | 101,323.77 (98,640.12–103,439.06) → 99,242.39, ×0.979 | — | 102,785.49 (98,659.94–109,156.39) → **110,818.12, ×1.078** | 99,078.54 (98,048.83–102,357.22) → **109,904.70, ×1.109** |

  (An earlier build of the same shape, before the firmware fix above, read
  every row inside the parent's spread twice; it is not the shape shipped.)
  **With margin on, K63.2 fired on a read and on its re-read**, on
  different rows, as the counters predict for a real +1.2–3.8% of
  instructions. **With it off, the layout rows hold and `k62.2` fires** —
  and that is not margin code, which the off build does not contain: its
  instruction counts are the parent's with four unused bytes on `Style`
  to the instruction (`crossover` −0.4% to −1.1%, the whole `cascade`
  bench +0.3%), and a control built from the parent with exactly that
  (`Style` 100 B, a `[u8; 4]` no code reads) reads the `cascade` bench
  +6–8% of its cycles, as the off build does (64.0–65.3 G against the
  parent's 60.4–60.5 G, ASLR off). So the off build's residue is the cost
  of `Style`'s four bytes, which K63.1 budgets and the owner accepted
  (§8.6 Q1); the margin-on build, with the same struct, reads the cascade
  ×0.98, so how much four bytes cost depends on code placement. **The
  owner confirmed the opt-in on 2026-11-25** ("Opt-in for now"): `margin`
  stays off by default, and a later recovery that brings the default
  build under K63.2 may flip it.

## 6. T63.6 — a shadow's offset and colour

### 6.1 Sizes

- **Sizes (K63.1, Q2, Q3):** `Style` 100 → **104 B** (104 used, bound 108),
  `NodeState` 88 → **96 B** (94 used, bound 96), `Patch` 160 → **168 B** on
  the host (bound 168: a colour, an offset and a mask byte in the 2 B of
  tail padding and 8 B left); 200 B per node, 19.5 KB per 100 nodes against
  24 KB. **T63.3 and T63.4 have 4 B of `Style`, 2 of `NodeState` and none
  of `Patch` left**: a `Patch` field for either must be recovered from an
  existing one.

### 6.2 Firmware

- **The firmware arm fired first, and is behind `rich-style` for it**
  (`ops::HONOURS_SHADOW_LOOK`, T63.1's mechanism): with the look honoured,
  the paint-only firmware grew +196 B, 1.76% off its headline against
  K63.2's 1%, though no firmware sets an offset. Gated, the firmware stores
  the look and paints the drop in 30% black, and the fixture's `Checksum`
  folds an offset only where one can arrive (folding a `None` cost 70 B).
  `ops::shadow` is `#[inline(always)]`: out of line it cost the paint-only
  firmware 46 B more. On `size` against `87ac905c`: `firmware` +30 B
  (headline 0.78% off), `firmware_interactive` **+122** (K4, bound 550),
  `firmware_bind` +334, `firmware_cascade` +12 (its delta 2,262 B of 2,304,
  so `scripts/check_text.sh`'s bound did not move), `firmware_timer` +182,
  `firmware_partial` +264; `.rodata` +24 B on the two firmwares with a
  sheet, +0 on the rest. A control with the same bytes on the three structs
  and no code reads +32, +88, +276, −82, +120 and +72: the bind and timer
  growth is the structs' size. `just stack`: cold frame 1,320 → 1,328 B,
  warm 1,152 → 1,160, chain sheet 624 → 632, timer session 1,472 → 1,488
  (bound 4,096). `scripts/check_bss.sh` green.

### 6.3 K63.2 on the counters

- **K63.2 on the counters (§8.6's reading): holds, after one recovery.**
  Copying the look for every node in `record_painted` cost `crossover`
  +2.23% (`10/static`), +2.34% (`either45/static`), +2.41% (`1k/static`)
  and +2.59% (`1k/wrap+grid+stack`) of its instructions, past the 2% — more
  than the control's +1.2–1.5% from the bytes alone. The copy is now behind
  the node's spread, and `ops::shadow` is its only reader. User-mode
  `cpu_core`, pinned, ASLR off, the minimum of two runs (the counts repeat
  to the instruction):

  | row, iterations | parent | control (bytes, no code) | T63.6 |
  |---|---:|---:|---:|
  | `crossover` `10/static`, 2 M | 7.551 G | 7.639 G, +1.17% | 7.519 G, **−0.42%** |
  | `crossover` `either45/static`, 1 M | 9.101 G | 9.222 G, +1.33% | 9.084 G, **−0.18%** |
  | `crossover` `1k/static`, 50 k | 18.655 G | 18.907 G, +1.35% | 18.611 G, **−0.24%** |
  | `crossover` `1k/wrap+grid+stack`, 50 k | 17.687 G | 17.943 G, +1.45% | 17.641 G, **−0.26%** |
  | `grid`, 20,001 forced `mark_all` frames | 37.262 G | 37.544 G, +0.76% | 37.269 G, **+0.02%** |
  | `cascade` `k62.2 Named10 111 simple`, 20 k | 146.598 G | 147.037 G, +0.30% | 147.739 G, **+0.78%** |

### 6.4 The timings

- **The timings, printed beside the control, move where the counts do
  not** (eight runs a side, the three builds interleaved run by run under
  `just bench-lock`, 1-minute load 7.0–16.5, LOADED). Median (spread) and
  ratio to the parent:

  | row | parent | control | T63.6 |
  |---|---|---|---|
  | `crossover` `10/static` | 144.71 (142.52–147.72) | 143.52, ×0.992 | 148.73, ×1.028 |
  | `crossover` `either45/static` | 343.53 (333.72–553.32) | 343.03, ×0.999 | 363.61, **×1.058** |
  | `crossover` `1k/static` | 13,707 (13,388–32,351) | 13,531, ×0.987 | 14,371, ×1.048 |
  | `crossover` `1k/wrap+grid+stack` | 13,372 (13,098–16,169) | 13,426, ×1.004 | 13,680, ×1.023 |
  | `grid` `mark_all` layout (µs) | 20.79 (20.34–38.52) | 20.77, ×0.999 | 21.07, ×1.013 |
  | `grid` `mark_all` pump (µs) | 82.79 (80.43–149.40) | 82.88, ×1.001 | 82.17, ×0.992 |
  | `cascade` `k62.2` | 113,655 (112,230–140,731) | 111,328, ×0.980 | 110,431, ×0.972 |

  `perf stat`'s cycles agree (+2.0% `10/static`, +5.6% `either45`, +2.8%
  `1k/static`, the control −1.3% to +0.3%) with 0.2–0.4% fewer
  instructions: T63.2's front-end shape again, the derived bodies' code
  placed differently. By §8.6's reading this is not a firing, and it is
  recorded for the coordinator rather than judged.

## 7. T63.3 — `text-align`

### 7.1 The firmware arm fired twice

- **K63.2's firmware arm fired twice, and K63.1's fallback was taken.**
  As a field of its own (`Style` 104 → 108 B) the paint-only firmware grew
  **+198 B**, the headline 1.94% off against 1% (a same-bytes control: +62
  B, so even the bytes fired it). Packed into the overflow's byte (`Style`
  104 B) rustc re-ordered the one-byte fields, which it sorts by the values
  they leave unused, and the derive's `type_defaults` grew: **+134 to
  +144 B** in two shapes. So the alignment is stored only where the build
  honours it (`ops::HONOURS_TEXT_ALIGN`, `rich-style`): `Style::text_flow`
  (`style::TextFlow`) is the overflow alone on a firmware, whose `Style` is
  the one it had, and the overflow and a byte of alignment on a host. On
  `size` against `b885722e`: `firmware` **+16 B** (headline 0.87% off),
  `firmware_interactive` **−72 B** (K4, bound 550), `firmware_bind` +24,
  `firmware_cascade` +12 (its delta 2,258 B of 2,304, so
  `scripts/check_text.sh`'s bound did not move), `firmware_timer` +20,
  `firmware_partial` +70; `.rodata` +0 on all six. `just stack`: cold frame
  1,328 B, warm 1,160, chain sheet 632, timer session 1,488 (unchanged),
  band walk 1,264 → 1,288, partial update 2,208 / 2,328 → 2,240 / 2,360
  (bound 4,096); `scripts/check_bss.sh` green. The cost is that `Style`'s
  size depends on the build, which M86 had avoided and §8.2 item 8 names.

### 7.2 Sizes

- **Sizes (K63.1, Q2, Q3):** `Style` **104 B on the target, 108 B on a
  host** (105 used; K63.1's bound), `NodeState` **96 B** (95 used),
  `Patch` **168 B** on the host (`Option<TextAlign>` in its tail padding;
  nothing recovered was needed); 200 B per node on the target, 204 on a
  host (19.9 KB per 100 nodes against 24 KB). **T63.4 has, on a host, 3
  tail bytes of `Style` and 1 of `NodeState`; on the target `Style` is full
  (104 of 104), so an opacity byte there grows it to 108 or is not stored
  (this task's shape); `Patch` has 0 B left by its own count but took this
  field in padding**, so T63.4 prints `size_of::<Patch>()` after adding its
  own before deciding.

### 7.3 K63.2 on the counters

- **K63.2 on the counters: holds, after three recoveries** (user-mode
  `cpu_core` instructions, pinned, ASLR off, the minimum of two runs, which
  repeat to the instruction). The first build decoded the alignment out of
  a packed byte for every node in `record_painted` (+2.3–3.1%); a raw copy
  with the decode at paint was +1.4–2.1% (`grid` +2.10%, and +2.32% with a
  shape that moved its inlining); folding the byte beside the line height
  (in `Recording` and `Cmd::hash_into`) and a byte of its own on a host,
  copied without a decode, is what shipped. A control with four unread bytes
  on `Style` moves nothing, since the derive borrows a node's style on a
  host (`ops::BORROW_OWN_STYLE`):

  | row, iterations | parent `b885722e` | control (bytes, no code) | T63.3 |
  |---|---:|---:|---:|
  | `crossover` `10/static`, 2 M | 7.519 G | 7.519 G, +0.00% | 7.607 G, **+1.17%** |
  | `crossover` `either45/static`, 1 M | 9.084 G | 9.084 G, +0.00% | 9.184 G, **+1.10%** |
  | `crossover` `1k/static`, 50 k | 18.611 G | 18.611 G, +0.00% | 18.831 G, **+1.19%** |
  | `crossover` `1k/wrap+grid+stack`, 50 k | 17.641 G | 17.641 G, +0.00% | 17.885 G, **+1.38%** |
  | `grid`, 20,001 forced `mark_all` frames | 37.267 G | 37.267 G, −0.00% | 38.010 G, **+1.99%** |
  | `cascade` `k62.2 Named10 111 simple`, 20 k | 147.739 G | 147.889 G, +0.10% | 148.262 G, **+0.35%** |

  `grid` is 0.01% under the bound: it paints a label per cell through three
  wrappers (`Recording`, `Scaled`, the list), and each now takes the
  alignment as an eighth argument, passed on the stack. The cycles moved
  down (−3.1% to −5.8%, +0.4% on the flow row), as T63.2 found them moving
  with code placement.

### 7.4 The timings

- **The timings, printed beside the control and not judged** (§8.6's
  reading): eight runs a side, the three builds interleaved run by run
  under `just bench-lock`, 1-minute load 2.7–7.3 (LOADED). Median (spread)
  and ratio to the parent:

  | row | parent | control | T63.3 |
  |---|---|---|---|
  | `crossover` `10/static` (ns) | 142.02 (141.13–221.16) | 133.86, ×0.943 | 137.95, ×0.971 |
  | `crossover` `either45/static` | 340.54 (336.83–348.19) | 318.83, ×0.936 | 326.75, ×0.959 |
  | `crossover` `1k/static` | 13,342 (13,213–13,650) | 12,823, ×0.961 | 12,996, ×0.974 |
  | `crossover` `1k/wrap+grid+stack` | 12,676 (12,610–13,140) | 12,330, ×0.973 | 12,928, ×1.020 |
  | `crossover` `100k/static` | 1,721,390 (1,687,638–1,775,929) | ×0.977 | ×0.973 |
  | `cascade` `k62.2` | 105,256 (104,439–106,024) | 108,308, ×1.029 | 107,306, ×1.019 |
  | `grid` `mark_all` layout (µs) | 19.99 (19.77–20.69) | 19.90, ×0.996 | 20.41, ×1.021 |
  | `grid` `mark_all` pump (µs) | 79.72 (78.96–82.72) | 77.35, ×0.970 | 78.08, ×0.979 |

## 8. T63.4 — opacity

### 8.1 The design record's measurements (scratch edits at `d53afcc9`)

- **Sizes, measured (K63.1, §8.6 Q2, Q3).** A byte in `Style`, a byte in
  `NodeState` and an `Option<u8>` in `Patch`, all unconditional: on the
  host `Style` **108 B** (106 of 108 used), `NodeState` **96** (96 of 96),
  `Patch` **168** (in its last two tail bytes; a second `Option<u8>` makes
  it 172); on `thumbv7em-none-eabihf` `Style` **104 → 108**, `NodeState`
  96, `Patch` 168. So no host struct grows and no bound is passed, but the
  target's `Style` is full (T63.3).
- **Firmware, measured on `size` against `d53afcc9`** (`just firmware-delta
  d53afcc9 print`, `scripts/check_text.sh`), bytes only, no code:

  | shape | `firmware` | `_interactive` | `_bind` | `_cascade` | `_timer` | `_partial` | `.rodata` | headline |
  |---|---:|---:|---:|---:|---:|---:|---:|---|
  | all three unconditional | +60 | +76 | +70 | +60 | +70 | +62 | +0 | **1.23%** (fires) |
  | `Style`'s byte under `rich-style` | +8 | +8 | +8 | +8 | +8 | +8 | +0 | 0.92% |
  | `Style`'s and `NodeState`'s under `rich-style` | **+0** | +0 | +0 | +0 | +0 | +0 | +0 | **0.87%** |

  The cascade delta is 2,258 B of 2,304 in all three (both binaries grow
  alike). The paint-only firmware has 21 B left under the 1% (17,126 B
  against 16,978 B ± 169 B), so **opacity cannot be honoured on the
  firmware**: its byte alone fires the arm, and the code is of the order of
  another wrapper (`Scaled` is 1,416 B of `firmware_partial` on `size`,
  `scripts/check_text.sh`'s record line). The last shape is T63.3's
  fallback: the firmware stores none and applies none, `Patch`'s
  `Option<u8>` stays unconditional (+0, so a sheet lowers alike on both),
  `Patch::apply_to` writes it only under `rich-style`, and a rule setting
  it there is `W1010` (margin's off case). A firmware then loses opacity
  entirely; its cascade apply arm does not exist, so `check_text.sh`'s
  bound does not move.
- **K63.2's host risk: `NodeState`'s last byte.** Read on the counters
  (user-mode `cpu_core` instructions, pinned, `setarch -R`, two runs a
  build, which repeat to within 0.0001%), with no code reading any field:

  | row, iterations | parent `d53afcc9` | all three bytes | `NodeState`'s byte alone | `Style`'s and `Patch`'s alone |
  |---|---:|---:|---:|---:|
  | `crossover` `10/static`, 2 M | 7.607 G | +1.58% | +1.58% | +0.00% |
  | `crossover` `either45/static`, 1 M | 9.184 G | +1.50% | +1.50% | +0.00% |
  | `crossover` `1k/static`, 50 k | 18.831 G | +1.58% | +1.58% | +0.00% |
  | `crossover` `1k/wrap+grid+stack`, 50 k | 17.885 G | +1.69% | +1.69% | +0.00% |
  | `grid`, 20,001 forced `mark_all` frames | 38.010 G | +0.73% | +0.73% | +0.00% |
  | `cascade` `k62.2 Named10 111 simple`, 20 k | 148.262 G | +0.06% | — | +0.06% |

  Filling `NodeState`'s last tail byte, with nothing reading it, spends
  1.5–1.7 of K63.2's 2 points on `crossover`; it was not attributed (a
  `perf record` of `10/static` moves `Fixed::paint` and
  `DisplayList::rect`, on too few samples to say why). **So the node's
  fade goes in `NodeState::pointer_mix`'s bits 16–23**, which that field's
  rustdoc says are always 0: no struct changes, and the control is the
  last column. `ops::shaded` tests bit 15 alone, so it needs no mask;
  nothing in the crates writes the field outside tests (T86.2's host table
  was not built), so the writer to change is `ops::record_painted`, and
  the field is renamed for what it holds (D4). Stored as a **fade**, 255
  minus the alpha, in `Style` too, so a zeroed state is opaque, as `fill`
  and `pointer_mix` are; `opacity: 0.5` lowers to fade 128.
- **Recommendation:** build it as above, host-only under `rich-style`,
  with the fade in `pointer_mix`'s high bits. **No owner bound rises**:
  `Style` stays 108 B on a host (106 used) and 104 on the target, `NodeState`
  96 (95 used), `Patch` 168 (168 used, nothing left for any later field),
  the cascade delta 2,258 of 2,604, K4 +0 and the paint-only headline 0.87%
  on the bytes. What the owner gives up is opacity on the firmware.
  `ALIASES`'s `opacity` row goes in the same commit (§7 item 5).

### 8.2 As built

- **K63.2 fired with opacity on by default, and four recoveries did not
  bring it under**, so the owner's fallback of 2026-11-26 is taken: the core
  feature `opacity`, off by default and implied by nothing (it implies
  `rich-style`, which stores the byte). Without it a host stores a sheet's
  opacity (the agent reports it) and paints it opaque, the seeds do not
  declare `Fields::OPACITY`, and the sheet lint reports the rule
  (`sheet_lint.rs`); the firmware stores none. Split by building each half
  out: the stamp cost +0.5% of `crossover`, the check per child +2.3% (about
  8 instructions a child, a bounds check, a byte load, a test and a branch,
  where a child with an empty paint cost none before). Recoveries, on the
  check: comparing `paint_mix` above `0xFFFF` without a shift (R1, ±0.00);
  a generic cold arm in place of `&dyn Node` (R2, ±0.03%); one bounds check
  for every child, a slice ending at the subtree in the derive's paint (R3,
  −0.6 points, **kept under the feature**); the stamp as a byte store (R4,
  ±0.00, already one). User-mode `cpu_core` instructions, pinned, ASLR off,
  the minimum of two runs, which repeat to the instruction:

  | row, iterations | parent `a5d2688b` | control (bytes, no code) | default (shipped) | `--features opacity` (R3) | on by default, first build |
  |---|---:|---:|---:|---:|---:|
  | `crossover` `10/static`, 2 M | 7.607 G | 7.607 G, +0.00% | 7.607 G, **+0.00%** | 7.777 G, +2.24% | 7.827 G, +2.89% |
  | `crossover` `either45/static`, 1 M | 9.184 G | 9.184 G, +0.00% | 9.184 G, **+0.00%** | 9.388 G, +2.22% | 9.432 G, +2.70% |
  | `crossover` `1k/static`, 50 k | 18.831 G | 18.832 G, +0.00% | 18.832 G, **+0.00%** | 19.198 G, +1.95% | 19.302 G, +2.50% |
  | `crossover` `1k/wrap+grid+stack`, 50 k | 17.885 G | 17.885 G, +0.00% | 17.885 G, **+0.00%** | 18.282 G, +2.22% | 18.372 G, +2.73% |
  | `grid`, 20,001 forced `mark_all` frames | 38.010 G | 38.011 G, +0.00% | 38.011 G, **+0.00%** | 38.371 G, +0.95% | 38.466 G, +1.20% |
  | `cascade` `k62.2 Named10 111 simple`, 20 k | 148.262 G | 148.357 G, +0.06% | 148.606 G, **+0.23%** | 147.647 G, −0.41% | 147.758 G, −0.34% |

  The control is the parent with the same bytes (a `Style` byte under
  `rich-style` and an `Option<u8>` on `Patch`) and no code; the default
  build's `cascade` residue is `Patch::apply_to`'s arm, which stores the
  value.
- **The timings, printed beside the control and not judged** (§8.6's
  reading): eight runs a side, the three builds interleaved run by run
  under `just bench-lock`, 1-minute load 2.1–6.1 (LOADED). Median (spread)
  and ratio to the parent:

  | row | parent | control | default (shipped) |
  |---|---|---|---|
  | `crossover` `10/static` (ns) | 135.91 (132.33–136.76) | 135.11, ×0.994 | 134.28, ×0.988 |
  | `crossover` `either45/static` | 322.75 (311.16–328.46) | 330.66, ×1.025 | 322.44, ×0.999 |
  | `crossover` `1k/static` | 12,999.69 (12,894.00–13,045.38) | 12,784.03, ×0.983 | 12,863.09, ×0.989 |
  | `crossover` `1k/wrap+grid+stack` | 12,870.33 (12,609.10–13,247.16) | 12,459.91, ×0.968 | 12,637.59, ×0.982 |
  | `crossover` `100k/static` | 1,675,669 (1,626,090–1,713,132) | ×1.001 | ×0.999 |
  | `cascade` `k62.2` | 106,084 (105,753–107,304) | 98,594, ×0.929 | 101,541, ×0.957 |
  | `grid` `mark_all` layout (µs) | 20.47 (19.99–20.91) | 20.71, ×1.012 | 20.42, ×0.998 |
  | `grid` `mark_all` pump (µs) | 77.99 (76.85–80.21) | 78.52, ×1.007 | 78.12, ×1.002 |

  The opt-in build was read on the counters only.
- **Firmware, on `size` against `a5d2688b`** (`just firmware-delta a5d2688b
  print`), bytes, no code: the firmware stores no
  opacity and applies none, so this is `Patch`'s byte alone.
  `firmware` **+0 B** (headline 0.87% off, unchanged), `firmware_interactive`
  **+2 B** (K4, bound 550), `firmware_bind` −4, `firmware_cascade` +0 (its
  delta 2,258 B of 2,304, so `scripts/check_text.sh`'s bound did not move),
  `firmware_timer` −4, `firmware_partial` −4; `.rodata` +0 on all six.
  `just stack` unchanged (cold frame 1,328 B, warm 1,160, chain sheet 632,
  timer session 1,488, band walk 1,288, partial update 2,240 / 2,360; bound
  4,096); `scripts/check_bss.sh` green.
- **Sizes (K63.1, Q2, Q3):** `Style` **108 B on a host (106 used), 104 B on
  the target** (the byte is a ZST there), `NodeState` **96 B** (95 used: the
  fade is in `paint_mix`, so its last spare byte stays spare), `Patch`
  **168 B** on the host (the `Option<u8>` in its last tail bytes; nothing
  left); 204 B per node on a host, 19.9 KB per 100 nodes against 24 KB.

## 9. Found on the way, and not fixed

Each is an `R-g-close` candidate or a recorded limit; none was fixed by
M63.

- **The canvas and lavapipe disagree on a shadow's interior under a
  translucent card** (found by T63.4): a
  shadow's interior under a translucent card differs between the canvas and
  the GPU — 54 px over 8, worst 21 on lavapipe, all inside the card's box —
  which an opaque card hides and no gate had put a translucent card over.
  Opacity makes it reachable, but a card with a half-alpha background shows
  it too; the faded parity case prints it and judges the rest of the region.
  **It does not reproduce on the reference GPU** (§10): the same case at
  `6d538179` reads **0 px over 8, worst 2** on the RTX 4070, and 54 over 8,
  worst 21, again on lavapipe in the same session. It is lavapipe's, not
  the GPU renderer's.

## 10. The GPU parity cases on the reference GPU (2026-11-27)

Every M63 GPU parity case was run on lavapipe only, because the NVIDIA
driver was not loaded. Re-run at `6d538179` on the NVIDIA GeForce RTX 4070
(Vulkan, `DiscreteGpu`, driver 580.178.04), `cargo nextest run -p
fulgurite-wgpu --test parity --no-capture`, load average 1.8 to 3.2 (the
figures are pixel counts, which load does not move). Each case was then
run on lavapipe in the same session (the Vulkan loader pointed at lavapipe, the
EGL vendor list at nothing) for the comparison.

| case (`crates/fulgurite-wgpu/tests/parity.rs`) | RTX 4070 | lavapipe, same session | bound |
|---|---|---|---|
| T63.6 `an_offset_coloured_shadow_agrees_across_backends` | 0 px over 8, worst 1; red over green at (139, 62): canvas 21, GPU 21 | the same | 2 |
| T63.3 `an_alignment_reaches_both_backends`, `End` | 0 px over 8, worst 1; rightmost ink column 139 on both | the same | 2 |
| T63.4 `a_faded_frame_agrees_across_backends`, every region | 0 px over 8 in each of 11 regions, worst 2; the page 0 px | 0 px over 8 in each, worst 21 (the shadow region's); the page 0 px | 2 (page 0) |
| T63.4, the shadow interior under the translucent card (printed, not judged) | **0 px over 8, worst 2** | 54 px over 8, worst 21 | — |

The whole `parity.rs` and `glass_parity.rs` pass on the RTX 4070 (33
tests), as does the rest of the GPU crate's suite but one test, which
`docs/results-gpu.md` ("The program's device and surface options") records.
- **A same-bytes control moves the timings with no code.** Four unread
  bytes on the parent's `Style` moved the `cascade` bench's cycles
  (§5.3), eight moved `crossover` while the derive copied `Style` per node
  (§4.3, item 2), and filling `NodeState`'s last tail byte, with nothing
  reading it, moved `crossover`'s *instructions* and was not attributed
  (§8.1). Cycles moving more than instructions on the small trees, in the
  front end, recurred in T63.2 (§5.2) and T63.6 (§6.4). None of it is a
  defect in a field's code; it is code placement, which is why K63.2 is
  read on the counters, and it is open.
- **rustc's ordering of one-byte fields is a firmware cost.** Packing the
  alignment into the overflow's byte made rustc re-order `Style`'s
  one-byte fields (it sorts them by the values they leave unused), and
  the derive-emitted `type_defaults` grew (§7.1). Nothing pins the order.
- **`ops::BORROW_OWN_STYLE`'s copy arm costs the firmware more than the
  plain copy it stands for** (§4.5); it is kept so one emitted body
  serves both targets.
- **`Style`'s size depends on the build** since T63.3 (§7.2), which M86 had avoided (`docs/results-transitions.md`
  K86d) and plan §8.2 item 8 names.
- **The cascade delta is held only by `scripts/check_text.sh`**, which
  `just firmware-delta` does not run; M62's close failed on it, so every
  M63 task ran both (plan §8.2 item 10).
- **The bench's `paint_sink.rs` forwarder inherits all eleven provided
  `Painter` methods.** It paints only rects, so it measures what it
  claims, and it was left out of T63.4's scope (plan T63.4's design
  record) — but it is the `Deferring` shape AGENT.md warns of. **Fixed
  by M64/T64.0**: the forwarder is `benches::fwd::Fwd` now, overrides
  every method, and `benches/tests/paint_sink.rs` holds it to the check
  `Deferring` is held to (`docs/plan-lss-parity.md` T64.0).
- **Limits by design, not defects** (plan T63.2 and T63.4): a margin is
  honoured by the five derived axes only, not by a hand-written container,
  an `Either`, `List`, `Dyn` or a `Repeat` row's root (the lint reports
  it); overlapping children under opacity double-blend, glass and a
  shader's own output are not faded, and the focus ring is not (M64's
  layer, plan §6.1); and the firmware has no opacity.
