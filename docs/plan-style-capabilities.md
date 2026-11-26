# M63 — style capabilities the framework does not have yet

> **Written 2026-09-29, not started. After M62**
> (`docs/plan-lss-selectors.md`). This is the third of four steps
> towards Lumen's `.lss` feature set. It adds the **framework**
> capabilities with the most value per unit of work: size limits and
> aspect ratio, margin, text alignment and ellipsis, opacity, gradient
> backgrounds, and a richer shadow. Each arrives as a `Style` field, a
> `Patch` setter and a `.lss` property together.
>
> **The fourth step, the large and design-level items, is deferred to
> M64 and is not started until M62 and this milestone are done.** §6
> lists every item, where it came from and why it waits.
>
> **Re-checked again 2026-11-24 against `69e85811`, 642 commits after
> the first re-check; read §8 first, then §7, then §1.** M91, M92, M93
> and M62 landed in between. None of them built a field this plan adds,
> but every budget it is judged by has moved or been found missing: K63.1
> needs a `NodeState` term and an owner reading of D4, `Patch` and the
> cascade firmware's 98 B margin are unbounded by K63, and `crossover`
> cannot see the `wrap` and `grid` code margin changes. T63.5 is
> recommended dropped. §8.6 lists the five owner questions.
>
> **Re-checked 2026-10-12 against `95ac01f`; read §7 before §1.** The
> iced roadmap (M80–M90) built two of the six tasks while this plan
> waited. Ellipsis (half of T63.3) came from M80/T80.3, and gradient
> backgrounds (T63.5) from M82/T82.3. K63.1's baseline moved too:
> `Style` is now 84 B, not 80.

*Each task is one commit and ends with `just test` green. Task ids go in
commit subjects. Every gate names the injection that must turn it red,
and shows that it accepts good input.*

## 0. What each new field costs

Every `Style` field is paid per node, in `NodeState` or `Style` RAM,
on every target, including the embedded one. That is the milestone's
main risk, so it is priced before it is built:

- **K63.1 — RAM.** The embedded `Ui`'s size assert
  (`fixtures/embedded`) and `docs/results-embedded.md`'s RAM row are
  re-measured per task. The total growth of `Style` over the milestone
  is stated beforehand as ≤ 24 B per node. If a task would exceed its
  share, its field goes behind a style tier (a `rich-style` feature,
  off for the embedded profile), and the plan records it.
- **K63.2 — no cost when unused.** For a tree whose sheet uses none of
  M63's properties, `crossover` and the `grid` pump stay within their
  run-to-run spread, and the firmware's `.text` stays within
  `check_text.sh`'s 1% of its headline.

## 1. Where things stand, at `7d58aad`

- `Style`: `width height padding spacing color background radius
  font_size font_weight shadow pressed_dim hover_dim align focus_ring
  cursor border_width border_color visible`.
- `Length` is `Fixed | Shrink | Fill | FillPortion`. There is no
  minimum, maximum or aspect ratio.
- **No margin model.** `style.rs`'s rustdoc says so. Hit testing
  assumes a child lies inside its parent, which is why a negative
  margin was never allowed.
- **Text** is `Cmd::Text { rect, text, size, weight, color }`. It has
  no alignment inside its box and no ellipsis; the only typographic
  axis is weight (`Painter`).
- **The display list** has `Gradient { rect, stops, angle }` and
  `Shadow { rect, color, radius, spread }`, but `Style` exposes neither
  a gradient nor a shadow's colour, spread or offset.
- **No opacity anywhere:** colours carry alpha, but there is no group
  opacity.

## 2. Decisions

### 2.1 Opacity multiplies colours; it is not a layer

`opacity` on a node multiplies the alpha of every command its subtree
paints, through a `Painter` wrapper like `Scaled`. It does **not**
render to an offscreen layer. The difference shows only where a
subtree's own commands overlap each other: then they blend with each
other at the reduced alpha, where a layer would blend once. That is
recorded as a known difference, as CSS's `opacity` on overlapping
children would render differently.

A true layer needs an offscreen target in both renderers and is M64.
The wrapper must forward every `Painter` method; AGENT.md's `Deferring`
lesson applies, and T63.4's gate checks every command kind.

### 2.2 Margin is non-negative and belongs to the parent's layout

`margin` (and the four longhands) is space the **parent** leaves
around a child, added in the container's layout, never a negative
offset. So a child still lies inside its parent, and hit testing's
assumption holds. A negative margin is a compile error in `.lss`, and
is repaired to 0 and reported (`W1012`) when it comes from Rust.

### 2.3 Min/max and aspect ratio clamp in `resolve_self`

`min-width`, `max-width`, `min-height`, `max-height` and
`aspect-ratio` clamp the node's own resolved box, in the one place
every node's box is decided. Constraints passed to children follow
from the clamped box, as `Fixed` does today.

## 3. Tasks

### T63.0 — the gates first

One red gate per task below, plus K63.1's RAM rows and K63.2's
benchmark arms, with baselines at `7d58aad`.

**Built 2026-11-24, in part** (§8.4 item 21 re-scoped it; the baselines
are §8.2 item 13, at `69e85811`):

- **The `.lss` gates.** `t63_1`, `t63_2`, `t63_3`, `t63_4` and `t63_6` in
  `crates/fulgurite-lss/src/tests.rs`, ignored with their red: "unknown
  property" for every name, and for `box-shadow` "takes a length in px
  … not `0px 4px 8px rgb(0 0 0 / 30%)`". Their refusal halves go through
  one check that a refusal is for the value and not for a missing
  property, held both ways by a test that runs now. The layout, paint and
  damage gates need setters that do not exist, so they are each task's.
  T63.4's wait for its design record, and T63.5 has none (§8.6 Q5).
- **K63.1's row.** `k63_1_style_grows_at_most_24_bytes_over_m63` in
  `crates/fulgurite/tests/cursor.rs`: `Style` at most 84 + 24 B, with
  `NodeState` and `Patch` printed unbounded until §8.6 Q2 and Q3 are
  answered. It fired at 112 B under an injected 28 B field and passed at
  108 B.
- **K63.2's arm.** `crossover`'s `1k/wrap+grid+stack` row, 28 × 36 =
  1,008 nodes, reaches the derive's flow layout and `ops::stack_child`.
  A panic injected in each fired at that row and no earlier one.
- **Owed: every timing baseline**, which is `crossover`, the `grid` pump
  and `cascade`, and each timing arm's proof under a cost injection. The
  brief takes wall-clock readings only below a 1-minute load of 1.0, and
  the load stayed between 5.8 and 14.8 for the whole session, from an
  emulator's qemu and the desktop. A task that needs a K63.2 reading
  takes the parent's baseline in the same interleaved run, so nothing
  waits on this.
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

### T63.1 — size limits and aspect ratio

§2.3, and `.lss`: `min-width max-width min-height max-height
aspect-ratio`.

**Gates:**

- `min-width` wins over a `Shrink` box, and `max-width` wins over
  `Fill`.
- `aspect-ratio` holds under both axes' constraints.
- A repeater row is clamped too.

**Injection:** apply the clamp after children are laid out; the
children's constraints are then wrong, and the gate names them.

**Built 2026-11-24, reverted on K63.2, then profiled to its cause and
re-landed 2026-11-25 (the last two items below).** `Style::limits`
(`style::Limits`): `min_w`, `max_w`, `min_h`, `max_h` as whole-px `u16`s
with `0` for none, the ratio as `[w, h]`, two whole numbers up to 255 (`Limits::ratio_of` picks the
nearest fraction, so `16 / 9` is exact), and since the re-landing a
one-byte mask of which are present, behind private fields. `Patch`
carries them in that encoding with a five-bit `limits_set` mask, T62.1's
shape. The figures,
until T63.7's results doc exists (the coordinator's), are here and in
`docs/results-embedded.md`:

- **Sizes (K63.1, Q2, Q3), as re-landed:** `Style` 84 → **96 B** (94
  used, bound 108), `NodeState` **88 B** (bound 96), `Patch` 128 →
  **144 B** on the host (bound 168); **184 B per node, 18.0 KB per 100
  nodes** against 24 KB. The first build was 92 / 140 B; the mask byte
  took `Style` to 96, and leaves three tail bytes for the tasks after.
- **Where the clamp is:** in `ops::within_own_size` and
  `ops::resolve_self` (out of line, in `ops::limited_offer` and
  `ops::limited_box`, behind one compare), **and in the derive's
  cross-`Fill` stretch in `place`** (`ops::stretch_cross`,
  `ops::stretch_stack`), which §8.3 item 14 did not name: `place`
  stretched a `max-width` `Fill` child of a column back to the column's
  width. `Label`'s `text_room` asks `within_own_size` when a label has
  limits.
- **Semantics settled by building:** the offer's *maximum* wins over a
  limit, but a limit's maximum wins over the offer's *minimum*, or a
  `max-height` `Fill` child of a column could never be shorter than its
  tight share (`fill_child`); a minimum wins over a maximum, as in CSS. A
  ratio fills in an axis left to the content from a decided one
  (`Fixed`, `Fill` under a finite offer, or a tight offer), the height
  from the width when both are open, and a limit that cuts the derived
  axis pulls the other with it. A child with a ratio is not stretched.
- **The plan's injection is half right.** Clamping in `resolve_self`
  only leaves a *row's* `Fill` child 500 px wide in a 200 px `max-width`
  row, and a column's 400 px tall under `max-height: 120px`, and the
  gate names `#fill`. But a column's width is its cross axis, and `place`
  re-stretches a cross-`Fill` child to the column's settled width, which
  repairs the child itself (not what it laid out inside), so the width
  case as §8.3 item 14 wrote it stays green; the gate carries the row.
- **`aspect-ratio`'s grammar:** `16 / 9`, a bare number or `auto`; the
  parser now takes `/` outside a function too, and `width: 16 / 9` is
  refused for its value. A ratio no fraction up to 255 matches within
  0.1% is refused. A limit is whole px from 1 to 65,535 or `none`;
  `0px` and fractions are refused, because the core stores `0` as none.
- **The lint judges a limit as the axis it limits** (`Patch::fields`),
  so `Fields` gained no bit; `style_reads.rs` now holds every kind that
  declares `WIDTH` or `HEIGHT` to moving under a `max-width` or
  `max-height` (70 axes, all honour it; 55 of 70 went red with the
  clamps removed).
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
  unchanged. As re-landed, the last item below.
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
- **The owner's decision, 2026-11-25:** profile the cost to its cause and
  recover it; only if it cannot be recovered, make `rich-style` opt-in.
  `perf` was enabled for this (`perf_event_paranoid` 1).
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
- **Injections, re-run on the re-landing.** `Limits::with` that never
  sets the mask: "max-width did not win over Fill: the box is (500.0,
  40.0)", "the label's box is not its max-width" (200.0) and "max-width
  did not win over Fixed" (300.0), 3 of `size_limits.rs`' 6. `settle`'s
  cold arm resolving without the limits: 4 of 6 ("the minimum did not
  win over Shrink", "max-height did not win over Fill" (40.0, 400.0), "the
  ratio did not hold" (320.0, 90.0)), and `style_reads.rs` "12 ignore it"
  of 70 axes. `69936c2d`'s I1 (no clamp in `within_own_size`) and I3 (no
  limits in the stretch) still fire by name.

### T63.2 — margin

§2.2, and `.lss`: `margin` and `margin-top/-right/-bottom/-left`.

**Gate:** row, column, wrap and grid containers each leave the margin,
and a click in the margin reaches the parent, not the child.
**Injection:** add the margin to the child's position without the
parent reserving it; the child then overlaps its sibling, and the gate
fails by pixel count.

**Built 2026-11-25; K63.2 fired, and margin ships behind an opt-in core
feature, `margin`** (the last items below). `Style::margin` (`style::Margin`): four whole-px
sides packed in a `u32`; `Patch` carries `margin: Edges` and
`margin_sides`, T62.1's shape with the same `Patch::LEFT`… bits, so a
longhand composes with the shorthand in declaration order.

- **Who honours it: the five derived axes, and nothing else** (§8.3 item
  15). A `row`, `column`, `wrap`, `grid` or `stack` offers a child its
  room less its margin, counts its box plus its margin, places it inset
  by its left and top margin, and stretches a cross-`Fill` child to its
  extent less the margin (`ops::lay_in_margin`, `ops::outer_by`,
  `ops::inset_margin`, inside `ops::stretch_cross` and `ops::stretch_stack`). A
  **stack insets** each child inside the box they share, which is §8.3's
  "natural reading". A hand-written container (the wrapper kit's users:
  `ScrollView`, `Glass`, `Popup`…), an `Either`, `List`, `Dyn` and a
  `Repeat` row's *root* lay their content out as before — a repeater lays
  rows at a fixed stride — while a margin *inside* a row template, under a
  derived container, is honoured (the gate's repeater case). The plan's
  "the wrapper kit" is not among them: the kit is functions a hand-written
  container calls on its own box, and honouring a child's margin would be
  a change to every such container, not to the kit.
- **The lint judges a margin by the matched node's parent.** On a seed,
  `Fields::MARGIN` means "honours its children's margins"; the derived
  seeds declare it (`Fields::MARGIN_HONOURED`, nothing without
  `rich-style`), `lint_sheet_deep` drops the matched node's own bit and
  asks its parent's, and a margin under any other container, or on a root,
  is `W1010` naming `margin`. `style_reads.rs` measures the bit as that:
  whether a margin on the kind's first table child moves anything.
- **A hidden child takes no margin**, as it takes no gap; a negative or
  non-finite side, or one past 255 px, is reported as `W1012` and stored as
  0 or 255 (`Margin::px`); `.lss` refuses a negative side, a fraction and
  one past 255 at build time (`Takes::MarginEdges`, `Takes::MarginEdge`).
  The `ALIASES` row is gone and `margn` now suggests `margin`.
- **Behind the core's `margin` feature** (`ops::HONOURS_MARGIN`), which
  nothing implies: without it a margin is stored and not applied, the
  derive's margin code folds to what it emitted before, its seeds do not
  declare the bit, and the lint reports a margin rule. `dev-shape` runs
  `tests/margin.rs` and `style_reads.rs` with it, since no workspace crate
  enables it.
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
- **Injections, each red by name and restored green** (on the shipped
  shape, `--features margin`): the plan's — offset without reserving
  (`lay_in_margin` offering the whole room and `outer_by` adding nothing):
  6 of `margin.rs`' 12, "#b overlaps its siblings or leaves its parent by
  345 px²" (row, column, wrap; 100 px² for the grid, whose `#b` overruns
  its box rather than a sibling), "the stack did not reserve #b's margin"
  (40, 20) and "the Fill child's share did not leave its margin" (50,
  120); no inset: 9 of 12, the click "did not reach the row" (`Some(2)`)
  and the repeater's cell at 40 not 49; a hidden child keeping its margin:
  "a hidden child's margin was reserved" (91 against 80); the stretches
  ignoring it: "a cross-Fill child was not stretched to the column less
  its margin" (`[10, 20, 50, 40]`) and the stack's `Fill` child at 205×107;
  the lint asking the node's own seed: "a margin on a derived row's child
  was reported"; the repair dropped: "a negative margin was not reported";
  the derive's seeds without the bit: `style_reads.rs` "omits read
  [margin]" for all four derived kinds; the `ALIASES` row kept:
  `no_alias_shadows_a_real_property`; `.lss` taking a fraction: "margin
  fraction: compiled"; the runtime reader without `margin_left`:
  `lss_parity.rs` red.

### T63.3 — text alignment and ellipsis

`text-align: start | center | end` inside the text's box, and
`text-overflow: ellipsis` for a single line that does not fit. Both
live in the label and text-painting path, and both are measured with
the real face.

**Gates:**

- Centred text's ink is centred within ±0.5 px, measured by the gate
  itself. `ui_check.py centring` checks buttons at ±2 px, which is too
  loose to catch an alignment off by one pixel: the bound would come from
  the wrong quantity.
- An overflowing label ends in "…" and its ink stays inside its box.
- M45's memo keys include the new fields.

**Injection:** leave alignment out of the text memo key; the second
layout serves the old position.

**Built 2026-11-26.** `text-align: start | center | end` is
`style::TextAlign`, applied **per line, by the placer**, and the plan's
injection is rewritten for that (§8.3 item 16): the measured box does not
depend on alignment, so the text memo must *not* key on it (an injection
that adds it turns the restyle gate's "memo warm" red), and the caches that
can serve a stale position are the software canvas's kept runs, retention
and the journal's hash, each of which keys on it and is held red by name.

- **Where it is applied.** `Cmd::Text` gained `align` (payload 37 → 38 B,
  `Cmd` still 60; `wire::VERSION` 5 → 6, a byte past 2 refused),
  `Painter::text_spaced` gained the parameter (still required; all 19
  implementations and every call site moved) and `text::TextPaint::place`
  too, so the implementor that breaks lines moves each one:
  `text::LineAligner` (and `text::align_line` for a placer that holds a line
  whole) shifts a line by `TextAlign::shift` of the room its **ink** leaves,
  the leftmost placement's `x` to the rightmost's `x + w`, in whole pixels
  (centre rounded half away, end rounded down, never left of `Start`). The
  ink because it is what a placement holds whatever placed it, and what the
  gate measures; a tight box therefore moves a line by at most its
  bearings' difference. `FontStack::place_run_into` aligns on fontdue's
  path and on the shaper's, so the canvas, the GPU (which places through
  the same painter), the device band over a `TextPaint`, and
  `BakedFace::place` (which holds no buffer and shapes the run again per
  line, 2*n* + 1 passes for *n* lines, only when asked) all draw one
  placement. The SVG writer anchors `<text>` by `text-anchor`. `Start` takes
  every path it took before.
- **Who reads it: `Label`, and nothing else.** `TextInput`, `TextArea` and
  `Selectable` place their caret and selection from each line's start, so
  they hand `Start` and their seeds do not declare `Fields::TEXT_ALIGN`: a
  rule on them is `W1010` (`sheet_lint.rs`). A cut (`Clip`/`Ellipsis`) line
  fills its room to within a grapheme and is placed at the start.
  `i18n::mirror_styles` swaps `start` and `end`; nothing reads a run's own
  direction (D13).
- **`.lss`:** `text-align: start | center | end`; `left`, `right` and
  `justify` are refused for their value (`t63_3`, un-ignored).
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
- **Gates, each red under its injection by name and green restored** (all
  on the shipped shape unless said): `text_align.rs` (shell, the pinned
  face) — each line's ink centred within ±0.5 px of its box at scales 1 and
  2 (measured +0.5, 0, 0 at 1 and 0, +0.5, 0 at 2; the bound is the shift's
  whole-pixel rounding) and `End` within a pixel, on fontdue's path and the
  shaper's: the placer aligning the run as one block, "line 0: ink centre
  42.5 against the box's 80"; the `Label` handing `Start`, the canvas
  handing the placer `Start`, or `record_painted` not copying the byte,
  "ink centre 12.5 against the box's 80"; the shaped branch without its
  aligner, "ink centre 12". The kept runs: `RunStore` comparing and hashing
  without the byte, "the kept canvas differs from a fresh one in 1658 px"
  (hashing alone: the lookup lands on another chain, green — the compare's
  redundancy); and the memo the other way, alignment added to
  `MeasureKey`, "an alignment restyle left the text memo cold".
  `retain_align.rs`: `Recording` without the byte, "Start -> Center damaged
  -0 px², not the run's 9600". `overlay.rs`: `Scaled`, `Recording` or
  `Deferring` forwarding `Start`, each named ("Scaled did not forward the
  alignment"; Deferring's "first difference at Some(5) … align: End became
  … align: Start"). `wire.rs`: the encoder dropping the byte, four tests
  red. GPU (`parity.rs`, under lavapipe; the reference GPU not measured):
  0 px over 8 (bound 2), ink ending at x 139 on both; the GPU handing
  `Start`, 462 px over 8, ink at 43. Device (`parity.rs`): the baked face,
  the band over a `TextPaint` and the canvas agree to 0 px on an `End` and
  a `Center` run; `BakedFace::place` ignoring it, "End line 0 ends at 39,
  the box at 150"; `Band::run_baked` or `Band::run_chunked` handing
  `Start`, 2,184 px. `fixtures/text-paint`: `Forward` handing `Start`, "the
  wrapper dropped the alignment: 1180 px differ". `i18n.rs`: no swap,
  "Start text did not become End". `sheet_lint.rs`: `TextInput` declaring
  the bit, the finding gone. `style_reads.rs`: `Label` not declaring it,
  "omits read [text_align]". `t63_3`: a lowering that maps any keyword,
  red on `justify`.

### T63.4 — opacity

§2.1, and `.lss`: `opacity`.

**Gates:**

- Every `Cmd` kind painted under `opacity: 0.5` has its alpha halved,
  checked through the software renderer and the GPU parity harness.
- The wrapper forwards every `Painter` method; a new method added
  without forwarding fails to compile, or fails this gate.

**Injection:** make one `Painter` method provided rather than
forwarded; its command keeps full alpha, and the gate names the kind.

**Design 2026-11-26** (§8.3 item 17; nothing built, the figures below
were taken on scratch edits at `d53afcc9` and reverted).

- **Who applies it: a `Painter` wrapper, pushed where a child is painted,
  not by the child.** A node's paint is entered from exactly one place,
  its parent's call: the derive's per-child `d.paint(st, at, out)` (struct
  and enum bodies), about 45 sites in hand-written containers
  (`grep '\.paint(' crates/fulgurite-widgets/src`: `ScrollView`, `Glass`,
  `Popup`, the veils, the choosers, the split panes, `Video`…), the arena loops
  (`Repeat`, `List`, `Dyn`, `Assembled`, each item's root at index 0 of its
  slice) and the pass's root call. All of them go through one new `ops`
  helper: if the child's fade is 0 it calls the child exactly as today
  (the hot arm keeps the static, inlined call, which T63.2 found must not
  be split into two bodies); otherwise a `#[cold]`, out-of-line arm wraps
  `out` in the fading wrapper and paints the child through `&dyn Node`.
  The wrapper multiplies every colour's alpha by its own and forwards, so a
  child at 0.5 inside a parent at 0.5 is a wrapper around a wrapper and
  paints at 128 × 128 / 255 = 64, 0.25 (the gate's ±1/255). The two
  rejected mechanisms: fading the node's own colours in `ops::record_painted`,
  as `disabled` does (M57/A16), misses every colour a widget picks in its
  own paint (a switch's knob, a checkbox's tick, a tint, a path), so it is
  not opacity; and a required push/pop alpha on `Painter`, like
  `push_clip`, puts an alpha stack in every leaf renderer, the firmware's
  `Checksum` and `Band` included, and applies the alpha *below* `Recording`
  (`Scaled(Recording(sink))`), so retention would hash unfaded colours and
  an opacity change would damage nothing. The wrapper sits above `Deferring`,
  `Scaled` and `Recording`, so everything below it sees the faded colour.
- **Hit testing is not affected.** A node at opacity 0 is still hit, as in
  CSS, and the derive's `bg.3 == 0` predicate reads the unfaded colour.
  **The focus ring is not faded**: `driver::paint_focus_ring` paints it
  after the tree, outside any subtree's call; the record keeps that.
- **Each command kind** (the gate's list, §2.1's "every `Cmd` kind"):
  `Rect`, `RoundedRect`, `StrokedRect`, `Text`, `Shadow` and `Line`
  multiply their colour's alpha; `Path` its fill and its stroke; `Gradient`
  every stop (`ops::fill` paints the fill table through `gradient`, so
  fills fade with it); `Image` its tint's alpha, which both renderers
  already multiply into each texel (`blit_image`'s `m(s[3], tint.3)`, the
  GPU quad's `color: linear(tint)`). **`Glass` is forwarded unchanged**: it
  samples what lies under it, a blur's output is not a colour, and scaling
  the tint or the strengths would draw neither the panel nor the backdrop
  at half. **The `Shader` bracket is forwarded unchanged** too: the program
  is opaque bytes, so its output is not faded on the GPU, while the
  fallback painted inside the bracket is ordinary commands and fades. Both
  are stated in the rustdoc of the new field and fixed only by M64's layer
  (§6.1). `PushClip`/`PopClip` carry no colour. **Overlapping children
  double-blend**: a label at 0.5 over its card at 0.5 is 0.5 label + 0.25
  card + 0.25 backdrop where a layer gives 0.5 label + 0.5 backdrop; §2.1's
  known difference, which the gate pins on one overlapping pair so a later
  layer shows up as a change.
- **Popups.** The overlay phase paints a deferred node at its own index
  (`pass::paint_overlaid`), outside every ancestor's call, so the fade in
  force when it deferred would be lost. `Painter::defer` takes the fade as
  a second argument (D4; the two callers, `popup.rs` and `veil.rs`, pass
  0), the wrapper forwards the product, `Deferred` carries it (32 B on a
  host with the byte added, measured: no growth) and phase 2 wraps the
  repaint in it. `Deferring`'s `painting == Some(d)` must then compare the
  node and the row only. The fallback if that costs: the wrapper refuses
  every deferral, and a popup in a faded subtree paints inline, faded and
  clipped (`defer`'s documented degradation).
- **Caches.** Nothing below the wrapper keys on opacity, because it never
  sees anything but the faded colour: `Recording` hashes the colour each
  method is handed (a change of an ancestor's opacity re-signs every
  descendant command, and its damage is their ink), `Cmd::hash_into` hashes
  the command's stored colour, and the canvas's kept runs (`RunStore`) are
  placements, keyed on text, size, weight, width, pitch and alignment, with
  the colour applied at the blit. Paint walks the whole tree on every
  painted frame, so a clean subtree under a restyled ancestor is repainted
  through the new wrapper with no relayout; an opacity restyle marks only
  its own node, whose layout stamps the byte. **The one consumer that does
  not paint from the root is the agent's journal** (`journal.rs` paints each
  leaf at its own index and signs a container from its state): it must
  paint a leaf through the same helper (or a leaf's own opacity change is a
  change `ui.lastDamage` never reports) and fold the fade into a
  container's state signature, so an ancestor's change damages the
  container's box. The gate's ancestor-only case (§8.3 item 17) runs both
  through retention and through the journal.
- **`Painter`'s 20 methods.** The new wrapper overrides 18: the six that
  draw a colour and are required (`rect`, `text_spaced`, `rounded_rect`,
  `shadow`, `stroked_rect`, `path`), the three required that carry none
  (`push_clip`, `pop_clip`, `fills`), and nine of the eleven provided
  (`line`, `gradient`, `image`, `glass`, `shader`, `shader_end`,
  `clip_bounds`, `defer`, `in_arena`). `text` and `text_weighted` stay
  provided, by the trait's own rule: they call `self.text_spaced`, which
  fades. §8.3's "overrides all 20" is therefore 18 plus those two; the
  injection set is the nine provided ones, each left inherited, and an
  inherited one is wrong in its own way, so the gate compares the faded
  list with the unfaded one **command by command, kind and geometry equal
  and only the alpha changed**, not alpha alone: `line` and `image`
  inherited drop the command; `gradient` turns into a faded `RoundedRect`
  (right alpha, wrong kind); `glass` into a `RoundedRect` at
  `GLASS_FALLBACK_ALPHA`; `shader` into a clip; `clip_bounds` answers
  `None` and a viewport culls nothing (the gate compares the culled
  count); `defer` refuses (the popup paints inline, the overlay list
  stays empty); `in_arena` is lost (an item's deferral is recorded with a
  main-table index). The existing test to extend is `tests/overlay.rs`'s
  `deferring_forwards_every_command`. **No existing wrapper needs a new
  method**, because none is added; the `defer` signature moves every
  override of it (`Scaled`, `Recording`, `Deferring`). The bench's
  `paint_sink.rs` forwarder inherits all eleven provided methods already;
  it paints only rects, and is out of scope.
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
- **What a tree without opacity then pays, and where** (the code's cost,
  unmeasured until built): one byte copy a node in `ops::record_painted`
  (T63.3's lesson: a raw copy, never a decode, ideally in a store it
  already makes); one byte load, compare and branch per child per painted
  frame at every call site above, arena items included (`grid` paints a
  label per cell through `List` and `Repeat`); one arm in
  `Patch::apply_to` (the control's +0.06% on `cascade`). Nothing in
  `Recording`, `Cmd::hash_into`, the kept runs or the renderers changes.
  Each is held to the parent `d53afcc9` on the counters, ≤ +2% a row,
  beside the control; T63.2's margin, the same shape (a check a child a
  site), cost +1.2–3.8%, so a firing is plausible on the flow row, and the
  per-site check is the first thing to move. **If K63.2 fires,** the
  record's fallback is T63.2's: the helper's check behind a core feature
  that nothing implies, opacity stored and not applied by default.
- **Recommendation:** build it as above, host-only under `rich-style`,
  with the fade in `pointer_mix`'s high bits. **No owner bound rises**:
  `Style` stays 108 B on a host (106 used) and 104 on the target, `NodeState`
  96 (95 used), `Patch` 168 (168 used, nothing left for any later field),
  the cascade delta 2,258 of 2,604, K4 +0 and the paint-only headline 0.87%
  on the bytes. What the owner gives up is opacity on the firmware.
  `ALIASES`'s `opacity` row goes in the same commit (§7 item 5).

**Built 2026-11-26, as the design record says, and opt-in: K63.2 fired.**
The mechanism is the record's: `style::Opacity` (a fade, 255 minus the
alpha; `opacity: 0.5` is alpha **128**, fade 127, `style::fade_of_ratio`,
where the record said fade 128) on `Style`, stamped into
`NodeState::paint_mix`'s bits 16–23 (the field renamed from `pointer_mix`,
the agent still publishing the low half as `pointer_mix` and the fade beside
it), and applied by the node's parent through `ops::paint_child`, whose cold
arm wraps the painter in `display::Faded` (18 of `Painter`'s 20 methods
overridden). Every child paint site moved: the derive's struct and enum
bodies, 36 hand-written sites in `fulgurite-widgets` and the core's
`Either`, `List`, `Dyn`, `Repeat`, `Assembled`, `fixtures/widget-ext`'s
`Framed`, and the pass's root; a wrapper painting its child at its own index
(`Option`, `NumberInput`'s field) does not, by the helper's rustdoc.
`Painter::defer(i, fade)`, `Deferred::fade` (`Deferred` 32 B), phase 2 wraps
the repaint, `Deferring` refuses the node it repaints by
`Deferred::same_node`; `Overlays`' slot is 24 B where the build applies an
opacity (16 B elsewhere). The journal paints a leaf through the helper and
folds a container's fade into its signature, a faded container counting as
painting. `.lss`: `opacity: <0..1> | <0..100>%` (`lower::Takes::Opacity`),
anything outside refused for its value; `ALIASES`'s row is gone and `t63_4`
is un-ignored.

- **What building found, beyond the record.** The record had every node's
  fade stamped by `ops::record_painted`; **six kinds never call it**:
  `Image`, `Popup`, `List`, `Dyn`, a derived enum and `Either`. The first
  five now stamp the fade alone (`ops::record_fade`); `Either`'s own node
  resolves no style, as for `visible`, and its seed says so
  (`Seed::unfaded`, beside the spacer, which paints nothing). `style_reads.rs`
  found all seven. `Fields::OPACITY` is declared for every kind by
  `Seed::new` (`Fields::OPACITY_HONOURED`) rather than seed by seed, because
  the parent applies it: a third-party kind that stamps its state through
  `record_painted` reads it without saying so.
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
- **Gates, each red under its injection by name and green restored.** The
  wrapper (`overlay.rs`, `faded_changes_only_the_alpha_of_every_command`
  and `faded_forwards_bounds_deferral_and_arena_origin`): the nine provided
  methods each left inherited — `line`, `image` "Faded changed which
  commands were painted" (the kind gone from the list), `gradient` and
  `glass` the same (a `rounded_rect` in their place), `shader` (a
  `push_clip`) and `shader_end` (a `pop_clip`) under `--features shader`,
  `clip_bounds` "Faded hid the surface bounds" (`None`), `defer` "Faded
  refused a deferral", `in_arena` "Faded lost the arena origin" ((1, None)
  for (3, row 11)). The call sites (`opacity.rs`, under `--features
  opacity`), each painting past `ops::paint_child`: the derive's struct body
  (seven of the file's eight tests, the card at 255), its enum body, `Either`,
  `List`, `Dyn` (each "… did not fade its own row and only it", the row at
  255), `Repeat` and `Assembled` ("a repeater's rows at 0.5 painted at [255,
  255, 255]"), the pass's root, `record_painted` without the stamp (six
  tests), `record_fade` dropped from `List` and the enum ("#list", "#stage"),
  phase 2 without its wrapper ("the popup in a faded panel painted at [255]")
  and `Deferring` storing no fade ("the deferral lost the panel's fade", 0
  for 127). The journal (`opacity_journal.rs`): the fade left out of a
  container's signature, or the faded container not counted as painting
  ("the panel's opacity changed and the journal saw nothing"), and a leaf
  painted past the helper. The pixels (`opacity_paint.rs`): `Faded::c`
  returning the colour unchanged, every kind inking its opaque amount and
  the double blend's pixel a layer's; `Recording::rect` signing without the
  alpha, "the partial repaint left 1200 pixels of the unfaded subtree
  behind". The lint (`sheet_lint.rs`): `OPACITY_HONOURED` on in every
  build, the off leg's finding gone. GPU (`parity.rs`,
  `a_faded_frame_agrees_across_backends`, under lavapipe; the reference GPU
  not measured): every region within its bound and the page at 0 px; the GPU
  handed the opaque frame, every region over (199 to 2,400 px over 8, bound
  2). Measured green: every kind at 0.5 inks 0.4994–0.5030 of its opaque
  amount (bound ±0.015), the glass panel 0 px changed, the double blend's
  pixel (191, 63, 63) where a layer's is (128, 0, 0), 0.5 inside 0.5 at 64,
  the partial repaint 0 px from the full one over a 1,200 px² damage of
  9,600, a culled list painting 12 of 400 rows faded and opaque alike, a
  transparent node still hit. Each "applied" gate's off leg runs in the
  default build ("stored, not applied": 0 px changed, nothing in the
  journal, the lint's finding), and `dev-shape` runs the on legs.
- **Found on the way (an `R-g-close` candidate, not fixed here):** a
  shadow's interior under a translucent card differs between the canvas and
  the GPU — 54 px over 8, worst 21 on lavapipe, all inside the card's box —
  which an opaque card hides and no gate had put a translucent card over.
  Opacity makes it reachable, but a card with a half-alpha background shows
  it too; the faded parity case prints it and judges the rest of the region.
- **Not fixed by M63, as the record said**: overlapping children
  double-blend, glass and a shader's own output are not faded, and the
  focus ring is not (M64's layer, §6.1).

### T63.5 — gradient background

`background: linear-gradient(<angle>, <stop>, …)` through
`Cmd::Gradient`. The stops are evaluated at compile time, as M62's
colour functions are.

**Gates:** software and GPU parity within the existing tolerance; a
gradient under a rounded corner is clipped.

**Injection:** drop the radius clip; the corner pixels fail.

### T63.6 — a richer shadow

`box-shadow: <x> <y> <blur> <spread> <color>`. `Cmd::Shadow` already
takes a colour and a spread; the offset is new.

**Gates:** the shadow's ink is offset by (x, y) within ±0.5 px, and
damage includes the offset shadow, which M40's damage oracle checks.

**Injection:** leave the offset out of the damage rect; a moved card
leaves a stale shadow, and the oracle names it.

**Built 2026-11-25.** `Style::shadow_color` and `Style::shadow_offset`
(`style::ShadowOffset`: an `i8` an axis, whole px from -127 to 127, with
`y == i8::MIN` reserved as **the drop**, today's 0.35 × spread downward,
which is the default), copied to `NodeState` for paint and handed to
`Painter::shadow(rect, radius, spread, offset, color)`, now required, with
the offset as `Option<Point>`: `None` reaches the list, which drops from
the spread it was handed, so `Scaled` drops as it always did to the bit
(at 1.5× the logical drop scaled is a different `f32`, and the gate pins
it). `display::SHADOW_COLOR` is the old hard-coded 30% black;
`display::shadow_drop` and `display::shadow_ink` take the offset, so paint
and retention's damage still share one function, and `Recording` signs
the colour and offset. `Cmd::Shadow` did not change, so neither renderer
did: a GPU parity case under lavapipe holds the canvas and the GPU to the
shadow region's bound (0 px over 8). `ops::shadow` paints a node's own
shadow for the derive, `Repeat` and the six widget paints with a panel; `Card`'s
elevation stamps the look itself (`ops::stamp_shadow_look`).

- **`.lss`:** `box-shadow: 12px` lowers as before, to `shadow` alone, as the
  blur, so a sheet written before T63.6 keeps the drop; `box-shadow: <x>
  <y> <blur> [<colour>]` lowers to `shadow`, `shadow_offset` and
  `shadow_color`, the two extra setters through a second table beside
  `PROPERTIES` (`lower::ALSO`, `also_setter:` rows that
  `scripts/check_lss_setters.sh` reads, with a plant), and `none` to
  `shadow(0)`. **The blur is the renderer's `spread`**, how far the falloff
  reaches; CSS's fourth length, which grows the box before blurring, is
  refused by name ("takes no spread (CSS's fourth length)"), and so are a
  fractional or out-of-range offset, a negative blur, `inset` and a palette
  role (there is no role setter for the colour; the `Patch` had 8 B left).
- **Sizes (K63.1, Q2, Q3):** `Style` 100 → **104 B** (104 used, bound 108),
  `NodeState` 88 → **96 B** (94 used, bound 96), `Patch` 160 → **168 B** on
  the host (bound 168: a colour, an offset and a mask byte in the 2 B of
  tail padding and 8 B left); 200 B per node, 19.5 KB per 100 nodes against
  24 KB. **T63.3 and T63.4 have 4 B of `Style`, 2 of `NodeState` and none
  of `Patch` left**: a `Patch` field for either must be recovered from an
  existing one.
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
- **Injections, each red by name and restored green.** `Recording`
  damaging without the offset: `a_shrinking_offset_shadow_leaves_nothing_behind`
  "height 120: the old shadow was left behind" (2,968 px); not signing the
  colour, or the offset: "a shadow that changed its colour (its offset) was
  not repainted"; the list dropping the offset: the ink "moved by (0.000,
  0.000)" for (14, -9), and 572 stale px; the list hard-coding the colour:
  "does not ink in its style's colour: red -1.9, default -1.9" (48.5 when
  right); `Deferring` forwarding the drop and 30% black: "first difference
  at Some(6)"; `Scaled` not scaling the offset: `[17, 45, 97, 125]` for
  `[14, 50, 94, 130]`; `Scaled` resolving the drop itself: 3.6750002 for
  3.675; `record_painted` not stamping: the setup's "inked 0"; not stamping
  the offset alone, or `apply_to` ignoring the mask: "moved by (0.000,
  0.000)"; `Card` not stamping: `None` for `Some((8.0, red))`; the GPU
  hard-coding 30% black: "the GPU did not ink the shadow in its colour";
  the run-time reader swapping `x` and `y`: `lss_parity.rs` "rule 60
  differs"; the every-variant sheet without the full form: "does not set:
  setter shadow_offset (box-shadow), setter shadow_color"; the lowering
  taking an offset past 127: `t63_6` red on `0px 128px`; the `ALSO` row
  dropped: the plant `lss-also-setter-dropped`. The ink gate measures its
  own centroid within ±0.5 px: (+0.000, +0.000), (+0.046, +0.000) and
  (+0.000, +0.000) for its three offsets.

### T63.7 — docs

- The book's styling chapter (each property by anchor).
- The handoff's styling section.
- A results doc, `results-style-capabilities.md` (promised; written
  by this task), with K63.1's RAM figures and K63.2's timings.
- `docs/competitive-feature-gaps.md`'s style-language entry.

## 4. Boundaries of this plan

Everything not in §3 is §6's, deferred to M64.

## 5. Kill rules

- **K63.1** and **K63.2** (§0).
- **Per task:** a task that moves a hot path measured by `crossover`,
  `grid` or `cascade` beyond its spread, for a tree that does not use
  the feature, is fixed before the next task starts, or reverted.

## 6. Deferred to M64 — come back to these when M62 and M63 are done

**Decision (2026-09-29, the owner's): these wait.** Nothing here is
started until M62 and M63 are both closed with a green `just
ci-verify`. **When they are, M64 is planned from this list**, re-checked
against the code as it is then, like every other milestone's T.0.

### 6.1 Large or design-level

These are what the owner asked to wait:

- **Transitions, `animation`, `@keyframes`.** `Animated<T>` exists
  (`anim.rs`), but no style field is interpolated over time. This needs
  a design for where interpolation lives (cascade, tick or paint) and
  how it interacts with M41's invalidation.
- **`@media` and container queries.** A re-cascade on resize or scale
  is cascade work. Container queries make style depend on layout, which
  is a two-pass design question.
- **Run-time classes** (Lumen's `.value.pos` toggled at run time).
  Classes are `&'static` per type in `NodeDesc`. This needs a dynamic
  class set per node, and is why M61 has `@sheet` and `style_by`.
- **`transform`, `transform-origin`, `z-index`, `filter`, `blend-mode`,
  `backdrop-filter` as style.** The display list has no transform or
  z-order. `backdrop-filter` exists only as the `Glass<W>` widget. True
  group opacity (§2.1's layer) belongs here too.
- **`font-family` per node and italic.** `FontStack` has fallbacks but
  no per-node choice. `Painter`'s only typographic axis is weight.
- **Layout axes as style** (`display`, `flex-direction`, `flex-wrap`,
  `grid-template-*`, `grid-row/-column`). These are type-level derive
  axes by design, because the tree's shape is a type. Making them
  styleable is a question about the static tree itself, and it must be
  decided before anything is built.

### 6.2 Framework items not chosen for M63

These came from the same gap analysis and were not picked for M63.
They are also deferred, so none is lost:

- `justify-content`, `flex-grow`/`flex-shrink`/`flex-basis` (today
  `FillPortion` ≈ `flex-grow`), `align-items` vs `align-self`,
  `row-gap`/`column-gap`.
- `position`/`inset` (absolute positioning; today only the `stack`
  axis and overlays).
- `overflow` as style (today clipping is `clips_children`, per widget
  type).
- Borders per side (`border-top` and so on).
- `line-height`, `letter-spacing`, `text-decoration`, `text-wrap`,
  `font-features`/`font-variation`, `selection-color`.
- Widget states with no widget model yet: `:disabled`, `:readonly`,
  `:required`, `:invalid`, `:busy` (M62 §2.3).
- `calc()`, layout-dependent `%`, `ms`/`s`/`deg` units, nested rules
  (`&`), `!important`.

## Appendix: task → gate → injection

| task | gate | injection |
|---|---|---|
| T63.1 | min/max beat Shrink/Fill; aspect holds; repeater rows clamped | clamp after the children's layout |
| T63.2 | margin reserved in every container; margin clicks reach the parent | offset the child without reserving |
| T63.3 | centred ink ±0.5 px; ellipsis inside the box; memo keys | alignment left out of the memo key |
| T63.4 | every Cmd kind at half alpha, on both renderers | one Painter method provided, not forwarded |
| T63.5 | gradient parity; clipped at the corner | drop the radius clip |
| T63.6 | shadow offset ±0.5 px; damage includes it | offset left out of damage |

## 7. Re-checked 2026-10-12, against `95ac01f`

The plan was written at `7d58aad` and merged unchanged at `d74372f`.
§1 and every task were checked against the code; the findings below are
corrections. The sections above are left as written.

1. **§1's `Style` list is stale.** `Style` has gained `disabled`
   (M57/A16), `line_height` (M80/T80.2), `overflow` (M80/T80.3),
   `background_fill` (M82/T82.3) and `transition` (M86/T86.1).
   `Length` gained `Flexible` (M85/T85.1). `Cmd::Text` carries a
   `line_height`.
2. **K63.1 starts from 84 B.** `background_fill` grew `Style` from 80
   to 84 B, with two tail bytes left (`tests/cursor.rs`). The ≤ 24 B
   budget is therefore measured against 84 B. T63.0 re-records the
   embedded RAM row at the commit M63 starts from, not at `7d58aad`.
3. **T63.3 shrinks to `text-align`.** Ellipsis exists as
   `TextOverflow::{Clip, Ellipsis}`, cut by grapheme and read by
   `Label` and `AppBar`; `.lss` spells it `text-overflow`. Its gates
   shipped with T80.3 and are not rebuilt. T63.3's ±0.5 px centring
   gate and its memo-key injection stand, for alignment only.
4. **T63.5 is built, in a different shape, and as written it would
   break a rule.** M82/T82.3 shipped gradient backgrounds, linear and
   radial (`GradKind`). The `.lss` declaration is
   `background-fill: <index>`, an index into the table an application
   passes to `Program::fills`, resolved before paint. T63.5's
   `background: linear-gradient(…)` would overload `background`,
   which `docs/plan-iced-roadmap.md` §2.4 forbids: one declaration per
   setter. What could be left is writing a fill table in `.lss` itself.
   T63.0 either plans that as its own declaration, or drops T63.5 and
   says so.
5. **T63.2 and T63.4 must delete a hint as they land.** `lower.rs`'s
   `ALIASES` answers `margin` and `opacity` with "v1 has no …". A hint
   that names a real property shadows it. So the commit adding each
   property removes its row, and M62 §6 item 3's ported test catches a
   row that is left behind.
6. **T63.6 is unchanged.** `Cmd::Shadow` is still
   `{ rect, color, radius, spread }` with no offset, and `Style.shadow`
   is one `f32`.
7. **§6 has moved under M80–M90:**
   - Transitions are partly built: M86 ships `transition-duration` for
     the hover and press shade only, with no `transition-property` or
     timing function. General property transitions, `animation` and
     `@keyframes` remain.
   - Paths exist (`Cmd::Path`, `Painter::path`, M82/T82.5). A transform
     command does not.
   - **`z-index` is already decided against.**
     `docs/plan-iced-roadmap.md` §1.3 rejects arbitrary z-order on the
     record, because paint order is tree order. M64 starts from that
     decision instead of re-asking it.
   - `line-height` (§6.2) is done (M80/T80.2). `flex-grow` is partly
     covered by `Length::Flexible` (M85/T85.1).

Checked and unchanged: there is still no margin model, no opacity, no
size limits or aspect ratio, and no text alignment. `W1012` is the
cascade's existing repair warning (`Patch::repairs`, M55/T55.5), so
§2.2 reuses it as intended. `scripts/check_text.sh`, `scripts/ui_check.py`,
`fixtures/embedded`, and the `crossover`, `grid` and `cascade` arms
all exist.

## 8. Re-checked 2026-11-24, against `69e85811`

Checked against the code at `69e85811`, on branch `review-26ff183`,
which is `main`. M91 (`docs/plan-review-fixes-26ff183.md`), M92
(`docs/plan-goal-fixes-d06e7bec.md`), M93 (`docs/plan-m92-cleanup.md`)
and M62 (`docs/plan-lss-selectors.md`, closed at `37d8f21a`) landed after
§7, 642 commits. `Style`, `Patch` and the cascade
(`crates/fulgurite/src/style.rs`), the layout kit
(`crates/fulgurite/src/ops.rs`), `Painter` and the display list
(`crates/fulgurite/src/display.rs`), `Label`
(`crates/fulgurite-widgets/src/ops.rs`), the `.lss` lowering
(`crates/fulgurite-lss/src/lower.rs`), the size asserts
(`crates/fulgurite/tests/cursor.rs`, `fixtures/embedded/src/lib.rs`) and
the firmware gates (`scripts/check_text.sh`, `scripts/firmware_delta.sh`,
`scripts/check_stack.sh`) were each read. The sections above, §7
included, are left as written. M62's §7.5 listed six impacts on this
plan; each is taken up below.

### 8.1 The prerequisites

1. **M62 closed: holds.** `just ci-verify --allow-skip 37d8f21a` green.
   M64 still waits on this milestone (§6's decision stands).
2. **Nothing in M91, M92, M93 or M62 built a field this plan adds.**
   `Style` has the same 23 fields as at §7 item 1: no margin, opacity,
   size limit, aspect ratio, text alignment or shadow offset. The only
   `opacity` in the crates is the SVG rasteriser's attribute
   (`crates/fulgurite-shell/src/svg.rs`). `Cmd::Shadow` is still
   `{ rect, color, radius, spread }`.
3. **API breaks are free (M92's D4).** Every task below that changes a
   signature (`Painter::shadow`, `Painter::text_spaced`,
   `resolve_self`, the box-shadow value grammar) takes the break and
   moves every call site in the same commit.

### 8.2 §0 and the kill rules

4. **`Style` is 84 B with 82 used; `NodeState` is 88 B with 88 used.**
   `crates/fulgurite/tests/cursor.rs` asserts both sizes and both
   used-byte sums exactly, and `fixtures/embedded/src/lib.rs`'s `sizes`
   module asserts 84, 88 and 172 B per node on the target (16.8 KB per
   100 nodes against the 24 KB row of `docs/results-embedded.md`). So
   `Style` has two spare tail bytes and `NodeState` none.
5. **K63.1 and D4: they conflict only on AGENT.md's wording, and the
   owner must say which reading binds** (§8.6 Q1).
   - AGENT.md's summary of the M80–M90 index says "D4 `Style` 84 /
     `NodeState` 88 at most". Read that way, M63 may not add a byte to
     either struct, and T63.1, T63.2, T63.4 and T63.6 cannot be built.
   - The decision itself (`docs/plan-iced-roadmap.md`, owner decisions,
     D4) says the two structs "grow as needed, and every task that grows
     either prints the new size and the RAM per 100 nodes against the
     24 KB ceiling". 84 and 88 were that programme's planned end points
     (its §2.1 byte inventory), not a ceiling on later milestones.
   - Under that reading K63.1 is the stricter rule and both hold:
     `Style` may reach 108 B over M63.
6. **K63.1 bounds only `Style`, but paint reads `NodeState`.** Paint
   has no `&[Style]`; `ops::record_painted` copies what paint needs
   (`docs/plan-iced-roadmap.md` §2.1: "a style field that paint must see
   costs a byte in both structs"). Opacity, a shadow's colour and
   offset, and text alignment if it is applied at paint, each need a
   copy, and `NodeState` has no spare byte. So any one of them grows
   `NodeState` by 4 B. K63.1 needs a `NodeState` term (§8.6 Q2).
7. **K63.1's 24 B does not fit the fields at `f32` width.** Margin as an
   `Edges` (16 B), four `f32` limits (16 B), an `f32` aspect ratio
   (4 B), a shadow colour (4 B) and offset (8 B), plus a byte each for
   opacity and alignment, is about 50 B. Compact encodings fit: margin as
   four `u8` (4 B), the limits as four `u16` (8 B), the ratio as a `u16`
   (2 B), the colour (4 B), the offset as two `i8` (2 B), and the two
   bytes. That is 22 B, of which 2 land in the tail padding, so `Style`
   ends at 104 B. A third option is M82's: a shadow as an index into a
   program table, as `background_fill` indexes the fill table, which
   costs `Style` one byte and lets the shadow's colour follow a palette
   by `Role`. Each task measures the shape it picks against its share.
8. **K63.1's fallback, a style feature off for the embedded profile,
   has a cost the plan did not name.** M86 kept `pointer_mix`
   unconditional so "every build sizes the same"
   (`docs/results-transitions.md` K86d). A gated `Style` field makes the
   size depend on the build. Derive-emitted layout code that reads it
   also needs the D3 mechanism (`cfg(fulgurite_shader)`-style, handed to
   dependents by the core's build script), because emitted code cannot
   name the core's own feature. The fallback stands, but a task taking
   it uses that mechanism and says so.
9. **`Patch` grows too, and nothing in K63 bounds it.** `Patch` is
   128 B on a 64-bit host. `crates/fulgurite/tests/padding_longhands.rs`
   bounds it at 132 B ("no larger than before the longhands"), so the
   first M63 field fails that test. Every rule of every sheet is a
   `Patch` in `.rodata`, and `scripts/firmware_delta.sh` prints
   `.rodata` without bounding it (K4 bounds `.text`). §8.6 Q3 asks for a
   bound. Margin longhands take T62.1's shape (item 15), which keeps
   their share to about 20 B.
10. **The cascade firmware's margin is 98 B.** `scripts/check_text.sh`
    holds `firmware_cascade`'s `.text` within CASCADE_DELTA (2,304 B)
    of the paint-only firmware, and it reads 2,206 B
    (`docs/results-lss.md`, "the cascade firmware's delta, recovered").
    Every new `Patch` field adds an arm to the cascade's apply, and
    `firmware_cascade` links it whatever its sheet sets. Five tasks add
    about a dozen fields, so M63 will likely pass 98 B. M62's tasks ran
    `just firmware-delta` only, and the closing run failed on exactly
    this gate. **So every M63 task runs `scripts/check_text.sh` beside
    `just firmware-delta`.** §8.6 Q4 asks whether the bound may move.
11. **K63.2's firmware arm is three bounds, not one.**
    - The paint-only `firmware` against `docs/results-embedded.md`'s
      headline, 1% (170 B), which is the one K63.2 names;
    - K4's 550 B on `firmware_interactive` (`just firmware-delta`,
      `size` profile, D15), M92 §1's default for every change;
    - item 10's cascade delta.
    `just stack` is a fourth, for T63.1 and T63.2, which change emitted
    layout code. M85's lesson was +72 B a derived level from one
    out-of-line helper (AGENT.md, M85).
12. **K63.2's timing arms cannot see every task.**
    - `benches --bin crossover` lays out and paints `Ten`, `Card` and
      the `Assembled` slabs. Every one is a derived `row` or `column`,
      so the `wrap`, `grid` and `stack` code that T63.2 changes is not in
      it. That is the "setup silently did not happen" shape. T63.0 adds a
      `wrap`-and-`grid` row.
    - `crossover` styles every node with `pass::default_styles`, so its
      rows run no cascade. A new `Patch` field's apply cost shows only in
      `benches --bin cascade` (`cascade_deep`, and the `k62.*` rows on
      `Named10`) and in the `grid` pump, which §5's per-task rule names
      already.
    - `bench` reads `Instant`. These are measurement recipes, not
      pre-commit gates, so wall-clock time is allowed, but only on a
      quiet machine (load under 1.0, printed beside the figure), with the
      parent's and the child's binaries interleaved run by run, as M62's
      readings were (`docs/plan-lss-selectors.md` §7.2 item 9).
13. **The baselines at `69e85811`** (size figures, which load does not
    move; they are stated here until T63.7's results doc exists, which
    then owns them):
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
    The timing baselines are taken on a quiet machine, or are owed.

### 8.3 Part by part

14. **T63.1 — holds, with §2.3's "one place" now two.**
    - Since M56 and M92/T92.94, a node's box is decided twice. Before
      its children, `ops::within_own_size` turns a `Fixed` length into
      the limits the content gets (the wrapper kit). After them,
      `ops::resolve_self` resolves the box from the content. A clamp in
      `resolve_self` alone gives a `max-width` container's `Fill` child
      the whole offer, which is M56's `Fixed` defect again.
    - So the limits clamp in both, through one helper, and the
      injection is concrete: clamp in `resolve_self` only. A
      `max-width: 200px` `Fill` column offered 400 px then lays its
      `Fill` child out 400 px wide, and the gate names the child.
    - `Label`'s `text_room` reads only a `Fixed` width. It must read the
      limits too, or a `max-width` label wraps at its offer.
    - A seed declares the field (`Fields` is a `u32` with 21 bits used),
      so `W1010` reports a limit on a kind that never calls the kit.
    - **`aspect-ratio` needs a grammar decision.** CSS writes `16 / 9`.
      The parser accepts `/` only inside a function's arguments
      (`parser.rs`), so v1 takes either a number or a parser change.
      T63.1 picks one and pins it in its gate.
15. **T63.2 — holds, with four things to add.**
    - **The shape is T62.1's.** An `Edges` and a four-bit side mask on
      `Patch`: its own side mask beside `padding_sides`, with the same
      bits (`Patch::LEFT`, `Patch::RIGHT`, `Patch::TOP`,
      `Patch::BOTTOM`), so `Patch` has one representation for per-side
      values (M62 §7.5).
      `Takes::Edges` and `Takes::Edge` already refuse a negative value
      at build time (R-lss-5), which is §2.2's `.lss` half, and
      `Patch::repairs` reports `W1012`, which is its Rust half.
    - **`W1010` cannot judge it as it judges every other field.**
      Margin is read by the *parent's* layout, but a seed declares what
      its own kind reads. A `Label` in a derived row honours a margin,
      and the same `Label` in a hand-written container does not. T63.2
      states which containers honour it: the derived axes and the
      wrapper kit. It also states what the lint reports for a rule
      whose subject sits in any other container.
    - **`stack` is a derive axis too** (`#[widget(stack)]`, M11/T11.6),
      and the plan names row, column, wrap and grid only. So T63.2 also
      decides what a margin means in a stack, where children share a
      box: an inset is the natural reading. `Repeat` rows are laid out
      by their own template and need a case in the gate.
    - **Two existing tests move with it.** The refusal row "missing,
      misspelt" in `crates/fulgurite-lss/src/tests.rs` expects `margn`
      to answer "v1 has no margin". `ALIASES`'s `margin` row must go in
      the same commit, which `no_alias_shadows_a_real_property` holds.
    - **What T63.1 cost to learn, for every per-node field after it**
      (T63.1's "Profiled 2026-11-25"). A check per node per site is
      about +1–2% of `crossover`'s instructions, and that is all it
      should cost; everything above it in T63.1's first build came from
      the shape around the check. So: the presence test is one byte
      (a mask, as `Limits::is_none`); a cold helper takes the offer as
      four `f32`s, never a `Constraints` by value or by reference, or the
      caller copies it with a wide load the caller's caller stored
      narrow; the cold call sits at a tail (`ops::settle`), or a leaf
      saves registers on every call; and `Style` growing is itself a cost
      wherever it is copied per node, which the derive no longer does on
      a host (`ops::BORROW_OWN_STYLE`). Margin is read by the parent for
      every child, in the derive's per-child bodies, so all four apply.
      **Read the counters before a timing**: `BENCH_ONLY=<row> perf stat
      -e instructions` and `GRID_LOOP` do not move with the load, and the
      arms moved ±4% from `Style`'s size alone with no new code.
16. **T63.3 — text alignment only, and it must say where alignment is
    applied, because the injection depends on it.**
    - `Label::paint_run` hands the renderer its content box, and the
      renderer places every line at the box's left. A wrapped label's
      lines differ in width, so centring the block is not centring its
      lines.
    - Per-line alignment belongs in the renderer. It needs an alignment
      byte on `Cmd::Text` and a parameter on `Painter::text_spaced`.
      `Cmd` stays 60 B: `Text` uses 37 B of the payload, and the byte
      sits beside `line_height`. That changes every `Painter` impl and
      every text renderer: `DisplayList`, `Scaled`, `Recording`,
      `Deferring`, `fulgurite-device`'s `Band`, the embedded fixture's
      `Checksum`, the software and GPU text paths.
    - If alignment is applied in paint or in the renderer, the measured
      box does not depend on it, and §3's injection ("leave alignment
      out of the memo key") cannot fire: there is no stale position to
      serve. The memo-key injection applies only if layout computes an
      offset, as `Label`'s `fit` does for the ellipsis. So T63.3 picks
      the mechanism first and writes the injection that breaks it. For
      the renderer path, that is a renderer which drops the byte.
    - `start` and `end` under right-to-left. `i18n::mirror_styles`
      mirrors a horizontal `align` and the padding (R-l-5), and no host
      calls it, because direction was withdrawn as a claim (M92's D13). T63.3 says whether
      `start` means left or the run's start, and does not claim RTL
      beyond what D13 left.
    - The ±0.5 px gate stands. `scripts/ui_check.py centring` is still
      ±2 px (its own usage line), so the gate measures its own ink.
17. **T63.4 — §2.1 holds, but it needs a design record before its
    gate, as M62's T62.5–T62.7 did.**
    - `Painter` has 20 methods: 9 required and 11 provided
      (`text_weighted`, `line`, `gradient`, `image`, `glass`, `shader`,
      `shader_end`, `text`, `clip_bounds`, `defer`, `in_arena`). An
      opacity wrapper overrides all 20, which is §2.1's `Deferring`
      lesson. The gate's injection, one method left provided, stands.
    - **"A `Painter` wrapper like `Scaled`" does not say who wraps.**
      `Scaled` wraps the whole list once, at the root. A subtree's
      opacity has to be pushed by the container that paints the
      subtree, which is derive-emitted paint in every container. Then
      every firmware pays for the branch, whatever its sheet sets.
      There are three alternatives, and the record compares them with
      `just firmware-delta`:
      - fade the node's own colours in `record_painted`, as `disabled`
        does (M57/A16). That costs no wrapper, but it misses every
        colour a widget chooses in its own paint, and images and paths;
      - push and pop an alpha on `Painter`, as `push_clip` does. That is
        a required method on every renderer, so it is D6-style accepted
        growth only if the owner accepts it;
      - the wrapper, emitted only under a feature, through D3's
        mechanism.
    - **Two command kinds cannot simply be multiplied.** `Cmd::Glass`
      samples what lies under it, and `Cmd::Shader` is a program the
      framework cannot see into. The record says what each does under
      opacity, and the gate's "every `Cmd` kind" lists them.
    - Retention replays a clean subtree's commands. A change of an
      ancestor's opacity must reach them, and the gate needs a case
      where only the ancestor changed.
    - `ALIASES`'s `opacity` row goes in the same commit (§7 item 5).
18. **T63.5 — drop it (§8.6 Q5).** M82/T82.3 shipped gradient
    backgrounds as `background-fill: <index>` into `Program::fills`, and
    T63.5's `linear-gradient(…)` would overload `background`, which
    `docs/plan-iced-roadmap.md` §2.4 forbids (§7 item 4). What is left
    is writing the fill table itself in `.lss`, for example an `@fills`
    block lowered to a `Fill` const as T62.3's `@theme` lowers to a
    `Palette` const. That is new sheet-level data rather than a missing
    capability, so it belongs in §6.2's list for M64. If the owner keeps
    it, its stops use T62.2's colour functions, which exist now.
19. **T63.6 — holds, but `Cmd::Shadow` is not where the work is, and the
    injection needs rewriting.**
    - `Painter::shadow(rect, radius, spread)` takes **no colour**, and
      `DisplayList`'s impl pushes `Color(0, 0, 0, 80)`. So "`Cmd::Shadow`
      already takes a colour" is true of the command, but nothing above
      the list can set it. `Painter::shadow` gains the colour and the
      offset, and is required, so all six impls change (`DisplayList`,
      `Scaled`, `Recording`, `Deferring`, `Band`, the fixture's
      `Checksum`), and so do the seven paint call sites: `surface.rs`
      twice, `repeat.rs`, `glass.rs`, `nav.rs`, `pick.rs` and
      `choose.rs`.
    - **Every shadow is already offset**, by 0.35 × its spread downward
      (`display::shadow_drop`). M57/A14 made `display::shadow_ink` the
      one function that both the list and retention's damage use, so
      the two cannot drift. A style offset replaces that fixed drop
      inside `shadow_drop`. §3's injection, "leave the offset out of the
      damage rect", becomes: `Recording` damages from a rect computed
      without the offset rather than from `shadow_ink`. That is M57/A14's
      defect, and the stale rows it leaves are what M40's oracle names.
    - **`radius` is the corner, and `spread` is the blur.** CSS's
      `<x> <y> <blur> <spread> <color>` has a fifth term, `spread`, that
      grows the box before blurring, which the renderer does not have.
      T63.6 either drops CSS's spread (`<x> <y> <blur> <color>`) or adds
      it. Today's `box-shadow: 8px` (one length, `Takes::Px`) keeps
      lowering, as the blur.
    - The colour and offset reach paint through `NodeState` (item 6), or
      through a table index (item 7).
20. **T63.7 — holds.** `book/src/styling.md`, `docs/00-handoff-static-tree.md`
    and `docs/competitive-feature-gaps.md` exist. The results doc does
    not, and a new doc needs its `docs/README.md` entry in the same
    commit (`scripts/check_docs_index.sh`). Until then item 13 and each
    task's "Built" note carry the figures, and T63.7 moves them.

### 8.4 What T63.0 builds

21. Following M62's T62.0 (`235c84bd`, `9289dfbc`):
    - **The `.lss` gates**, committed ignored in
      `crates/fulgurite-lss/src/tests.rs` as `t63_*`, each with its red.
      There is one for T63.1, T63.2, T63.3, T63.4 and T63.6. The layout,
      paint and damage gates need setters and fields that do not exist
      yet, so they cannot compile before their task and are each task's
      own. T63.4's wait for its design record (item 17), and T63.5 has
      none unless the owner keeps it.
    - **K63.1's RAM row**: `tests/cursor.rs` gains M63's cumulative
      bound, `Style` at most 84 + 24 B, and prints `NodeState`'s and
      `Patch`'s growth since M63's base beside it. The exact asserts stay
      as they are, so the stricter reading of D4 holds until the owner
      answers Q1.
    - **K63.2's arms**: `crossover` gains a `wrap` and `grid` row
      (item 12). The baselines of item 13 are recorded, and the timing
      rows (`crossover`, `cascade`, the `grid` pump) are taken on a quiet
      machine, each arm shown to move under an injection, or owed.

### 8.5 Recommended order

T63.0, then the owner's answers to Q1–Q4, then:

1. **T63.1**, which changes the wrapper kit that T63.2 builds on.
2. **T63.2**, after its container list and lint answer (item 15).
3. **T63.6**, a signature break with a known damage path.
4. **T63.3**, after it picks where alignment is applied.
5. **T63.4**, after its design record. It is the one most likely to
   fire K4 or item 10, since it reaches every container's paint.
6. **T63.7.**

### 8.6 Questions only the owner can answer

- **Q1. Does D4 cap `Style` at 84 B and `NodeState` at 88 B beyond
  M80–M90?** *Recommended: no.* Read D4 as its own text: grow as needed,
  printing the size and the RAM per 100 nodes against 24 KB. K63.1 then
  binds M63. AGENT.md's "at most" is corrected to say the 84 and 88 were
  M80–M90's end points. If the answer is yes, T63.1, T63.2, T63.4 and
  T63.6 cannot be built, and M63 shrinks to T63.3 and T63.7.
- **Q2. What may `NodeState` grow by in M63?** *Recommended: at most
  8 B (88 → 96),* for opacity, alignment and a shadow's colour and
  offset as compact copies. With K63.1's `Style` at 108 B, that is
  204 B per node, 19.9 KB per 100 nodes against the 24 KB row.
- **Q3. A bound on `Patch` for M63?** *Recommended: at most 40 B over
  128 on the host (168 B),* checked where `padding_longhands.rs` checks
  132 now, with each task printing every firmware's `.rodata` delta.
  Compact `Option`s keep it there.
- **Q4. May CASCADE_DELTA rise for M63's apply arms?** *Recommended:
  yes, by at most 300 B over M63 (2,304 → 2,604),* each task printing
  its figure and trying a recovery first, as `d8533955` did. The bound
  exists to catch a linked vtable (13 KB, R12-F4), and new apply arms
  are the cascade's own cost, not that.
- **Q5. Drop T63.5?** *Recommended: yes.* Gradient backgrounds exist
  (M82/T82.3); a fill table written in `.lss` moves to §6.2's list for
  M64.

**Answered by the owner 2026-11-24, each as recommended.** Q1: D4 is
read as its own text, so `Style` and `NodeState` may grow, and K63.1
binds M63 (`Style` at most 108 B). Q2: `NodeState` at most 96 B. Q3:
`Patch` at most 168 B on the host, every firmware's `.rodata` delta
printed per task. Q4: the cascade firmware delta (`scripts/check_text.sh`) may rise to at most 2,604 B over
M63, each task printing its figure and trying a recovery first. Q5:
T63.5 is dropped; a fill table written in `.lss` joins §6.2's list.

**2026-11-25: the rest of M63, and how K63.2 is read.** The owner chose
to build all three remaining capabilities: T63.6 (shadow offset and
colour), T63.3 (`text-align`) and T63.4 (opacity, after its design
record). From T63.6 on, K63.2 is judged on `perf stat` instruction
counts with ASLR off (`setarch -R`, the `BENCH_ONLY`/`GRID_LOOP` loop
modes): a tree that does not use the feature may cost at most +2% on
each arm. The interleaved timings are still printed beside a control
build that adds the same bytes to `Style` and no code, and a timing move
the control shows too is not a firing. T63.2 found the arms moving ±7%
from struct size and code placement alone with flat instruction counts,
so a spread on time could not be met by any growth K63.1 allows. This
reading was the coordinator's recommendation, taken when the owner chose
the tasks and left the rule open; the owner may change it.

Checked and unchanged:
- §2.2's premise. There is no margin model, and `Style::padding`'s
  rustdoc still says hit testing assumes a child lies inside its parent.
- `W1012` is `Patch::repairs`; it now covers spacing (M91, R-core-style-3)
  and the padding longhands (T62.1).
- `ALIASES` still answers `margin` and `opacity` with "v1 has no …".
- `TextOverflow` is unchanged, and ellipsis stays built (§7 item 3).
- `Length` is still 8 B (`a_length_is_eight_bytes`).
- `scripts/ui_check.py`, `fixtures/embedded`, `scripts/check_lss_setters.sh`,
  the run-time reader and its parity test (`fulgurite-shell`'s
  `lss_parity.rs`), and the `crossover`, `grid` and `cascade` arms.
