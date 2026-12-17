# The GPU renderer: what it buys, what it costs, and how close it is

**Ran 2026-09-07.** Reference machine: i9-13900KF, governor `powersave`,
NVIDIA GeForce RTX 4070 (Vulkan). `cargo run --release -p raster-scaling`
in `benches-competitive/`, min of 30 after 5 warm-ups;
`cargo test -p fulgurite-wgpu` for the parity numbers.

This is the results doc for `docs/plan-capabilities.md` T15.12.

## Why this was built

`docs/results-raster-scaling.md` reversed T15.12's deferral: the software
rasteriser costs ~2.7 ms per megapixel, flat, so a full 4K redraw is
22.88 ms against a 16 ms budget. What holds the desktop together today is
damage tracking, which is load-bearing rather than an optimisation — and
which stops helping exactly when a lot changes at once.

That doc asked the question. This one answers it with the other arm
present.

## 1. Resolution, both backends

Same scene, same `DisplayList`, same process. The CPU column reproduces
`docs/results-raster-scaling.md`'s table (within 2%, which is machine
noise); it is repeated here only because a ratio needs both halves on one
row.

| canvas | Mpx | CPU | GPU | speedup | commands |
|---|---:|---:|---:|---:|---:|
| tally window (440×520) | 0.23 | 0.72 ms | 0.06 ms | 11.9× | 51 |
| 720p | 0.92 | 2.54 ms | 0.14 ms | 18.0× | 201 |
| 1080p | 2.07 | 5.60 ms | 0.29 ms | 19.3× | 481 |
| 1440p | 3.69 | 9.92 ms | 0.50 ms | 19.7× | 881 |
| 4K | 8.29 | **22.87 ms** | **1.10 ms** | 20.8× | 2041 |

> **The CPU column is pre-M17, 2026-09-09.** The software rasteriser is
> now 1.2–1.3× faster (`docs/results-simd.md`): 4K is 18.17 ms scalar,
> 17.65 with `simd`, so the speed-up at 4K is **16.1×** rather than
> 20.8×. Still over budget on the CPU, still comfortably under on the
> GPU; the conclusion is unchanged and the ratio is not.

### Re-run 2026-09-22, after M25–M30

| canvas | Mpx | CPU | GPU | speedup | commands |
|---|---:|---:|---:|---:|---:|
| tally window (440×520) | 0.23 | 0.64 ms | 0.06 ms | 10.1× | 51 |
| 720p | 0.92 | 2.24 ms | 0.14 ms | 16.2× | 201 |
| 1080p | 2.07 | 4.89 ms | 0.28 ms | 17.4× | 481 |
| 1440p | 3.69 | 8.57 ms | 0.49 ms | 17.5× | 881 |
| 4K | 8.29 | **19.48 ms** | **1.10 ms** | 17.6× | 2041 |

**The CPU side got faster and the GPU side did not move at all** — 1.10 ms
at 4K in both runs, to two decimal places, which is what a GPU doing 8.3
Mpx of nothing-much looks like. Per megapixel the software rasteriser is
now 2.32–2.43 ms against 2.7 in 2026-09-07's run, so the ratio narrowed
from 20.8× to 17.6× because *we* improved, not because the GPU regressed.
A full 4K redraw is still 117% of a 16.7 ms budget on the CPU and **6.6%
of one on the GPU**, so the conclusion this document was written to reach
is unchanged.

**`just raster-sweep` was broken the whole time between the two runs.**
`raster-scaling` gained a second binary (`bands`, M16's threading work)
and `cargo run -p` then refuses as ambiguous, so the recipe exited 101.
Fixed with `--bin`. Nothing was wrong with the measurement; it simply
could not be taken by the command that documents how to take it.

### 1b. When is the GPU actually worth it — the crossover

1080p, damaged fraction × command count, min of 20, same re-run. Each
cell is CPU/GPU in ms:

| cmds | 1% damage | 2% | 3% | 5% | 10% |
|---:|---|---|---|---|---|
| 16 | 0.03/0.04 **cpu** | 0.03/0.04 **cpu** | 0.04/0.04 **cpu** | 0.05/0.04 **gpu** | 0.06/0.04 **gpu** |
| 160 | 0.03/0.04 **cpu** | 0.03/0.04 **cpu** | 0.04/0.04 **cpu** | 0.05/0.04 **gpu** | 0.09/0.05 **gpu** |
| 1600 | 0.03/0.04 **cpu** | 0.04/0.04 **cpu** | 0.04/0.05 **cpu** | 0.05/0.05 **gpu** | 0.09/0.05 **gpu** |

**The crossover is damage, not complexity.** It sits between 3% and 5% of
the surface at every command count tested — a hundredfold change in
command count moves it not at all, because the GPU's cost here is
per-*pixel* dispatch overhead and the CPU's is per-pixel work. So the
rule a shell needs is one number, not a heuristic: below ~3% damage the
software path wins outright, and it is what a typical interaction
produces (M29's grid damages 770–990 px of 1.26 M, which is 0.06%).

**A full 4K redraw goes from 143% of a frame budget to 6.6% of one.**
That is the whole argument, and it is the one number the deferral was
missing.

Two things the table says that the headline does not:

- **The GPU is not free at small sizes.** 0.06 ms at 0.23 Mpx is mostly
  fixed cost — buffer upload, pass setup, submission — and the speedup
  climbs from 11.9× to 20.8× as that floor is amortised. A tally-sized
  window is *not* where this pays.
- **It is still linear**, at ~0.13 ms per megapixel against the CPU's
  ~2.7. A GPU rasteriser is pixel-bound too; it just has twenty times
  the fill rate.

`draw` is timed with a `Gpu::wait` after it. Without that wait the GPU
column would be measuring queue submission and reporting it as a render,
which would flatter this arm by about an order of magnitude.

## 2. Do the two backends agree?

The gate T15.12 set: *"the same frame renders pixel-comparably on both
backends (within an antialiasing tolerance, stated)."*

**A skip is not a pass (M43/T43.10).** Without an adapter the parity
tests in `crates/fulgurite-wgpu/tests/` return early, and libtest
captures their "skipping" line on a pass — so `just gpu` was green on a
machine that compared nothing (M38's R17-F6). The policy now: a plain
`cargo test` still skips, because a developer's partial run is not a gate;
`just gpu`, the recipe that claims the comparison happened, sets
`FULGURITE_REQUIRE_GPU=1`, under which a missing adapter panics with
`FULGURITE_REQUIRE_GPU=1 but no adapter`, and prints the adapter it used
(`adapter: <name> (<backend>, <device type>)`, from `the_gpu_half_ran`; the device type since M51, because llvmpipe is an adapter for parity and not evidence about a discrete GPU).
`FULGURITE_ALLOW_SKIP=1` is the explicit way to run it without one.

> **Superseded 2026-09-27 by per-region bounds (M51/T51.1, §2b below).**
> The whole-frame bound this section states could not see the one shape
> the frame existed to hold (R9-F7), and "every command in the
> vocabulary" was false: the frame drew no `Image` (R9-F2). The table
> and prose below are kept as the record of what was claimed.

**Stated: fewer than 0.2% of pixels may differ by more than 8 levels.**
Measured, on a frame using every command in the vocabulary:

| frame | worst channel delta | pixels over 8 |
|---|---:|---:|
| `tests/parity.rs`, 240×180 | 96 | 4 (0.01%) |
| `examples/compare`, 480×320, text at three sizes | 2 | 0 (0.000%) |
| a live 320×160 window, same binary both ways | 1 | 0 (0.000%) |

The bound has ~20× headroom over the worst of these and is still tight
enough to catch a shape that moved by one pixel, which would put a whole
edge over the line rather than four corners.

**Where they differ, and why it is only there.** The software canvas
fills a straight edge in whole pixels — `floor(x0)` to `ceil(x1)` — and
antialiases only at a corner. The GPU antialiases everything, because a
signed-distance field has no reason not to. So a shape whose edge lands
*between* pixels differs by up to one pixel of ramp, and a shape on whole
pixels does not differ at all. `tolerance_is_bounded_at_fractional_edges`
isolates exactly that case and asserts the direction: the software arm is
the *more* covered one.

Nothing else differs, and three things were done to keep it that way:

- **The same shaping path.** `FontStack::place_run` was split out of
  `FontStack::glyphs` so both renderers shape through one function; the
  GPU adds only an atlas in front of `FontStack::rasterize`. Glyph
  positions are therefore identical by construction, not by agreement,
  and the text band of the comparison frame has the same 315 inked
  pixels on both arms.
- **The same coverage arithmetic.** `shader.wgsl` transcribes
  `fill_rounded_within`, `shadow_within`, `stroke_line` and
  `Stops::sample` rather than reimplementing them. `0.5 - signed
  distance` *is* the software canvas's `rad + 0.5 - dist`.
- **The same colour space.** The target is deliberately `Rgba8Unorm` and
  not `*Srgb`. Blending in linear space is the more correct thing to do
  and is not what `software::Canvas` does; matching the other arm is
  worth more here than being right in isolation.

### 2b. By region, on both adapter classes — M51/T51.1, 2026-09-27

**The machine has a working GPU again**, so the plan's "discrete
baseline owed" rows are measured, not owed: the RTX 4070 (Vulkan,
`DiscreteGpu`) on the default loader, and llvmpipe (Vulkan, `Cpu`)
through lavapipe (`VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`).
Each gate's first line names the adapter and its device type.

`tests/parity.rs` `every_region_is_within_its_own_bound`: the frame is
ten named shapes (eleven since M82/T82.6 added a path) in disjoint boxes, each counted alone (pixels over 8
levels) against `2 × b + 2`, where `b` is the larger of the two
adapters' baselines — twice, so a doubled baseline is green and a shape
that moved a pixel is not; plus two, so a zero baseline is not a bound
of zero. Everything outside every box is the page and must agree
exactly. "Every command" is now `kind`, an exhaustive `match` over
`Cmd`: a new command does not compile there, and
`the_frame_uses_every_command` fails until the frame draws it or `kind`
names the file that does (glass: `tests/glass_parity.rs`).

| region | RTX 4070 | llvmpipe | bound |
|---|---:|---:|---:|
| rect | 0 | 0 | 2 |
| rounded rect | 0 | 0 | 2 |
| clip scope | 0 | 0 | 2 |
| text | 0 | 0 | 2 |
| shadow | 0 (54 until M91/T91.64, a tie) | 0 | 2 (110 until T91.64) |
| line | 0 (4 until M91/T91.60) | 0 | 2 (10 until T91.60) |
| gradient | 0 | 0 | 2 |
| translucent rect | 0 | 0 | 2 |
| image (16×16 card at 2×) | 0 | 0 | 2 |
| border | 0 | 0 | 2 |
| path, filled and stroked (M82/T82.6) | 0 | 0 | 2 |
| page, outside every box | 0 | 0 | 0 |
| whole frame, for the record | 0 (54 until T91.64; 58 until T91.60) | 0 | — |
| hairlines through `Scaled`, 1.25 and 1.5 (M40's arm) | 0, 0 | 0, 0 | 2 |

**The line's 4 px on the RTX were a defect** (M91/T91.60, R-wgpu-1):
the shader tested every quad's clip at pixel centres, and a line's clip
is its own box, so the antialiased skirt the canvas ramps into was
discarded. The shader now tests the clip rounded outward,
`floor(x0)..ceil(x1)`, the software canvas's module rule; the line reads
0 on both adapters (2026-10-15) and its bound is 2.
`tolerance_is_bounded_at_fractional_edges` holds a `.75`/`.25` clip
scope, a line at x 10.3 and a text run's `.4` far edge to 0 px over 8:
before the fix 64, 64, 46 and 90 px, worst 250, 250, 50 and 250.

Injections, each red by region name on both adapters:

| injection | red output |
|---|---|
| binary ring coverage in the software border | `border: 56 px over 8 (bound 2)`; the whole frame, which the pre-M51 test bounded, read 60 px (0.14%) on the RTX in the T51.0 frame: green under its 86 |
| the GPU draws no `Image` | `image: 1024 px over 8 (bound 2)`; `images_agree_across_the_backends`: `image 1:1 is not drawn: inked 196/0 of 196` |
| the software canvas draws no `Image` | the same region, and `fulgurite-shell/tests/image_pixels.rs` (in `just test`): `256 of 256 px differ from their texel` |
| the image removed from the frame | `commands the parity frame does not draw: ["Image"]` |

`images_agree_across_the_backends` draws the card at 1:1, 2×, tinted 3×,
alpha 128 over a dark bar, and a fractional placement: 0 px over 8
inside each on both adapters, and every interior pixel inked. The
software twin asserts every pixel of four placements equals the texel it
names, blended as `Canvas` documents: 0 of 4,608 differ.

**The shadow's 54 px were one row, and they were a tie** (until M91/T91.64).
`DisplayList::shadow` drops the box by `0.35 × spread` (3.5 px at a
spread of 10), so with whole-pixel card edges the row one pixel inside
the dropped box's bottom edge lands at a signed distance of exactly −1 —
the threshold both backends use to skip "interior" pixels (`d >= -1`
keeps a pixel in software; `d < -1` discards it in `shader.wgsl`).
Which side a GPU lands on is float noise that depends on where the quad
is: here the RTX drops the row and llvmpipe keeps it; at the pre-M51
frame's shadow position it was the reverse, which is the 56 px of
llvmpipe's whole-frame baseline in the review (`docs/results-deep-review.md`
R9-F7). The bound therefore followed the larger baseline, as
`docs/plan-gpu-fidelity.md` §2.2 says it must -- **and a bound of 110
over a tie could not see a shadow defect of 56 px** (M91/T91.64,
R-wgpu-16): the shader discarding at `d < -2` instead of `d < -1` read
22 px, under the baseline, green. The frame's shadow box now ends a
quarter pixel short of the card (109.75), so no pixel centre sits on the
tie: the region reads 0 on both adapters (2026-10-15), its bound is 2,
and the same injection reads 74 px against 2, red on both.

**The tie exposed a defect it is not part of, on both backends.** The
skip exists because "whatever cast the shadow paints over" its
interior — but the box is *dropped*, and the caster is not, so the rows
between the card's bottom edge and the dropped box's `d = −1` line are
skipped and nothing paints them: a column under this frame's card reads
card, card, **page, page**, shadow (30, 30, 250, 250, 171 on the red
channel, both backends identically). Every card with a shadow has a
two-pixel page-coloured seam along its bottom edge, and at some positions
a third row on the GPU. Not fixed here: it changes every shadow on both
rasterisers and every golden that holds one, so it is reported to the
index rather than folded into a parity task
(`docs/plan-gpu-fidelity.md` T51.1, "What building found"). **Fixed by
M102/T102.9:** the command carries its offset from the caster and the
skip is deep inside both boxes, so the same column reads 171, 171 under
the card on the canvas and 172, 172 on the RTX 4070
(`fulgurite-wgpu/tests/parity.rs`, `the_shadow_has_no_seam_under_its_card`).

### 2c. Live, by row — M91/T91.63, 2026-10-15

**`just gpu-parity`'s bound could not see a shape a row off** (R-wgpu-4).
Each window comparison was held to 1% of the window over 8 levels: 512 px
on `minimal`'s 320×160, whose baseline is 0, and 8,512 px on the
showcase's 1120×760, more than all the ink PaintBox (6,134 px) and
VectorText (1,528 px) draw. With every `RoundedRect` drawn one row low on
the GPU (in `collect`), the gate passed live on the RTX under Xephyr: 198,
1,704 and 1,576 px over 8. `tests/parity.rs` caught the same injection
headlessly (`rounded rect: 168 px over 8 (bound 2)`).

Now `scripts/live/gpu_compare.py` counts pixels over 8 in total, per row
and per column, and bounds each at `2 × b + 2` over the leg's measured
baseline `b`, the rule `tests/parity.rs` has used since M51 (§2b). A
failing comparison is reported at the end, so every leg prints.

| leg | baseline: total / worst row / worst column (RTX 4070, Xephyr :73, two runs) | bound | the injection |
|---|---|---|---|
| `minimal`, 320×160 | 0 / 0 / 0 (worst delta 1) | 2 / 2 / 2 | 198 px; row 34: 83 px — red |
| PaintBox, 1120×760 | 0 / 0 / 0 (worst delta 3) | 2 / 2 / 2 | 1,704 px; row 728: 783 px — red |
| VectorText, 1120×760 | 0 / 0 / 0 (worst delta 3) | 2 / 2 / 2 | 1,576 px; row 728: 783 px — red |

With every baseline 0 the total alone would have caught this injection;
the per-row and per-column counts are what stay sensitive once a leg has
a baseline of its own, which a total of hundreds would hide a one-row
shift of a 100 px shape inside. `gpu_compare.py --selftest` (run by
`gpu_parity.sh --selftest`, in `just static`) checks both directions on
synthetic windows: identical and two stray pixels pass; a one-row shift,
a one-column shift and three strays in one row are refused.

### 2a. At a fractional display scale — M40/T40.3, 2026-09-25

**The 0.2% bound above was measured on whole-pixel edges, and nothing
painted through `Scaled` at a scale other than 1.** At 1.25 every edge of
a 1-logical-px divider lands between pixels; the software canvas filled
both boundary rows whole and the GPU ramped them, so the documented ramp
difference became every hairline in the frame (R9-F5,
`docs/results-deep-review.md`).

**What changed:** `Scaled::rect` rounds each scaled edge to the nearest
device pixel (ties to even), independently per edge, and keeps at least
one pixel per axis (`docs/plan-physical-damage.md` §2.2). A plain rect
therefore reaches both rasterisers with whole-pixel edges, which is the
case the two already agreed on. Rounded and stroked rects, text, lines,
gradients, images and glass are unchanged. **A hairline is one or two
device pixels at 1.25 and 1.5, depending on where it sits** — the price
of edges that stay shared.

| gate | before | after | bound |
|---|---:|---:|---:|
| `parity.rs` `hairlines_through_scaled_agree_at_fractional_scales`, 1.25 | 4 772 px (11.046%) over 8, worst 250 | 0 (0.000%), worst 0 | 0.2% |
| same, 1.5 | 2 853 px (6.604%), worst 210 | 0 (0.000%), worst 0 | 0.2% |
| `fractional_ink.rs`, worst divider ink / snapped geometry, 1.25 | 2.016 | 1.000 | 1.00 |
| same, six dividers' ink / geometric area, 1.25 | 1.613 | 1.067 | — (informational) |
| same, a shared fractional edge at 1.25 (edge 10 → 12.5) | overlap row 12 | no gap, no overlap | none |

The 0.2% bound therefore holds at 1.25 and 1.5 for plain rects. The 1.0
and 2.0 arms are exact before and after.

**The kill rule** (plan §5, written before the build): showcase's paint
time at 1.0, eight runs a side; if the after-median left the before-arm's
spread, the snap would be restricted to scales other than 1.0. Release,
`examples/showcase` `snap_cost::measure_the_snap`, a moving hover, paint
alone (`Host::timings3`), before and after alternated twice under
`flock`, load 1.2–1.7:

| arm | before, two sessions (µs, spread) | after (µs, median) |
|---|---|---:|
| showcase `Button`, 0 of 15 cmds a plain rect | 0.294–0.297, 0.294–0.297 | **0.295** |
| showcase `DataGrid`, 1 of 32 | 0.738–0.757, 0.737–0.749 | **0.752** |
| 2 000 rects through `Scaled(1.0)` | 21.837–21.849, 21.835–21.845 | **29.458** |

The first after session was disturbed (its `DataGrid` spread was
0.905–1.280, five times either before session's) and is not used; the
second is. Against the pooled before spread (0.294–0.297; 0.737–0.757)
**both showcase medians are inside it, so the rule does not fire** and
the snap applies at 1.0 too, where a fractional *layout* edge over-inked
by the same mechanism.

**What the rule could not see**: showcase paints almost no plain rects
(the counts above), so its arms bound nothing about a per-rect cost. The
isolated arm does: **+3.8 ns a rect** at 1.0 (21.84 → 29.46 µs for
2 000). That is the final form, which rounds by adding and subtracting
1.5 · 2²³. The first form rounded with `crate::num::floor` and a compare,
and cost 20.2 → 52.2 µs on the same arm (2.6×), branch-free or not, so
it was replaced before it shipped.

#### One rule for every snapped path — M91/T91.30, 2026-10-15

**The finding** (R-core-style-1/-2, `docs/results-review-26ff183.md`):
`rect` rounded ties to even, while `rounded_rect`, `stroked_rect` and a
text run's origin (snapped by M57/A15) rounded half-up, and a gradient
was not snapped. At scale 1.0 a 1 px rect at y 10.5 inked rows 10–11 and
a rounded rect of the same geometry row 11; a rect and a rounded rect
sharing edge 10.5 left gap row 10; a square gradient over 10.5–20.5
inked 11 rows against its rect's 10.

**The kill rule, K91d** (written before the build,
`docs/plan-review-fixes-26ff183.md`): half-up `rect` on the isolated
2 000-rect `Scaled(1.0)` arm above may cost no more than 29.46 µs plus
that arm's spread, eight runs a side. Release, `snap_cost::measure_the_snap`,
arms alternated twice under `scripts/bench_lock.sh`, load 0.98–1.13 (quiet):

| arm | median (µs) | spread (µs) |
|---|---:|---:|
| ties to even (as shipped), two sessions | 29.557, 29.545 | 29.542–29.564 |
| half-up: `nearest` plus a tie fix-up (`r - x == -0.5`) | 34.189, 34.179 | 34.134–34.204 |
| ties to even, a second pair of sessions | 29.538, 29.538 | 29.527–29.556 |
| half-up within 2⁻¹⁰: `nearest(x + 2⁻¹⁰)` | 29.755, 29.749 | 29.729–29.780 |

**K91d fires on both candidates**: +4.6 µs (+15.7%) for the exact one,
+0.21 µs (+0.7%) for the biased one, each wholly outside the
ties-to-even spread. So, as the plan's fallback writes, **the one rule is
ties to even**: `rect`, `rounded_rect`, `stroked_rect` and `gradient`
go through one function (`Scaled::snapped`), and a text origin rounds by
the same `nearest`. The collapse rule is one too: an edge pair that
rounds together keeps one whole pixel on every path (a rounded rect used
to keep its exact sub-pixel extent there).

After, same arm, alternated twice: ties to even before **29.552 /
29.544**, one function after **29.521 / 29.535** (spreads 29.539–29.555
and 29.429–29.596): unchanged. Firmware `+0` B on all four profiles
(`just firmware-delta`).

**The price** is the one ties to even always had, now on every path: a
hairline whose edges sit on halves inks one row or two by the parity of
the pixel below it, at every scale including 1.0. M57/A15's centred
divider at 10.5 inks rows 10 and 11 again (it inked one row half-up);
at 11.5 it inks row 12. Every row it inks is whole, so it never smears.
No golden moved; the one expectation that moved is `pixel_snap.rs`'s
divider arm (1 row → 2 at 10.5, scale 1).

**Since 2026-11-12 a `Divider` does not pay it.** The owner decided a
divider inks its own thickness, so the widget snaps its thin axis as
origin and extent before `Scaled` sees it
(`fulgurite::display::snap_extent`): 1 row at 10.5 and at 11.5 at scale
1, and `max(1, nearest(thickness · scale))` rows at 1.25, 1.5 and 2
(`pixel_snap.rs`). `Scaled`'s snapped paths are unchanged, so the arm
above was not re-measured, and a plain or rounded rect drawn by anything
else keeps the parity. Firmware `+0` B on all four profiles: none links
a `Divider`. One showcase render of 65 moved, the Divider entry: its
rule at 428.5 inks row 428 where it inked 428 and 429.

### 2d. A third party's painter and image source — M97/T97.17, 2026-12-05

`tests/hostile_seams.rs` implements `TextPaint` and `ImageSource` to the
edges their contracts allow and holds both backends to equal ink, with
the GPU's atlases neither reset nor given up over ten frames. On the RTX
4070, a painter answering one glyph of "Hello world" (16 px, 320×80)
with `f(0, 0, &[])`, `f(5, 0, &[])`, `f(0, 5, &[])` or no call at all:

| | canvas ink | GPU ink | resets / give-ups in 10 frames | glyph atlas |
|---|---:|---:|---:|---:|
| before (R-k-gpu-1), `f(0, 0, &[])` | 246 px | 0 px | 10 / 10 | 32768² |
| after, each of the four | 246 px | 246 px | 0 / 0 | 1024² |

The whole run, unholed, inks 278 px. An image source answering `0×0`,
`8×0` and `None` beside one ordinary 8×8 image inks 1,024 px on both,
with no reset; with the GPU's zero-size guard deleted it reset once and
gave up ten times.

### 2e. A glyph past the device's texture limit — M100/T100.23, 2026-12-11

An "8" at 6,000 px in a 320×240 window on a device opened with
`max_texture_dimension_2d` 4,096 (`tests/parity.rs`,
`a_glyph_past_the_atlas_limit_is_drawn_as_the_canvas_draws_it`), the
pinned DejaVu, the RTX 4070:

| | canvas ink | GPU ink | first frame growths | five more frames: resets / give-ups / rasters | glyph atlas |
|---|---:|---:|---:|---:|---:|
| before (R-o-gpu-2) | 21,267 px | 0 px | 2 | +5 / +5 / — | 4096² |
| after | 21,267 px | 21,267 px | 0 | +0 / +0 / +0 | 1024² |

A bitmap that fits no atlas the device can make is drawn as
[`PATH_TILE`]-square tiles in the glyph atlas, only those meeting the clip,
as a path is (`MaskKey::GlyphTile`); a frame whose tiles are resident asks
the painter for nothing. **Below the limit the atlas still grows for one
large glyph and keeps the edge** (R9's observation, measured, not changed):
in the same window on the RTX's 32,768 px limit, an "8" at 1,000 px keeps
the 1024² atlas, at 3,000 px it grows twice to 4096² (16 MiB of R8) and at
6,000 px three times to 8192² (64 MiB), for a glyph mostly off screen; the
atlas shrinks back only after `MASK_QUIET` quiet whole-surface draws
(M98/T98.26).

### 2f. A long, thin image — M100/T100.26, 2026-12-11

`tests/image_frames.rs`, `a_long_thin_image_costs_what_it_holds_and_draws_as_the_canvas_draws_it`,
the RTX 4070 (limit 32,768). Every byte of image texture is
`AtlasStats::image_texture_bytes`, counted where the texture is made:

| image (bytes) | before: image atlas, texture bytes | after: image atlas, texture bytes | canvas parity after |
|---|---:|---:|---:|
| 20000 × 64 (5,120,000 B) | 32,768², 4,294,967,296 B (838.86×) | 2048², 16,777,216 B (3.28×) | 0 px of 202,021 differ |
| 64 × 20000 (5,120,000 B) | 32,768², 4,294,967,296 B (838.86×) | 2048², 16,777,216 B (3.28×) | 0 px of 41,221 differ |

R9 read VRAM rise 1,136 → 5,230 MiB on the base (`nvidia-smi`, a
measurement, not the gate). **An image is cut when the square atlas its
long side needs holds more than 16× its texels**, into tiles of
`ceil(sqrt(w × h))` texels along that side (`image_tiling` in
`src/lib.rs`), each a slot in the one image atlas: no texture of its
own, so no bind group or pass per image. The shader reads a tile's texel
from the whole image's mapping, so a cut image draws what the same image
laid whole draws, on every pixel of a 400-row seam sweep
(`a_cut_image_draws_what_the_same_image_laid_whole_draws`: 0 of 465,236
px; 37 with each tile mapping its own quad). T91.66's strips were 1100 ×
60 and 300 × 2100, not near-square; both are cut now and grow nothing, so
the growth tests draw 1100 × 300, 1100 × 2100 and 1500 × 180 instead.

## 3. Damage on the GPU path

T15.12's second gate: *"`damage_oracle`'s partial-redraw property holds
on the GPU path too."*

It holds, and **exactly** — not within a tolerance. Rendering only a
damaged region on top of the previous frame is bit-identical to a full
redraw of the same list. Two properties make that true, and both were
found by injecting the fault rather than by reasoning:

- **The damage region is snapped outward to whole pixels.** Without it,
  the antialiased clear leaves a boundary pixel at 70% of the page colour
  over 30% of the last frame. Under opaque content that is invisible —
  the next command overwrites it — which is why the first version of the
  test passed with the snapping removed. Under *translucent* content it
  is not: the fault injection produces 23 differing pixels, up to 19
  levels. The test now damages a region inside a translucent rect for
  that reason.
- **The clip test in the shader is hard, never antialiased.** A boundary
  pixel is wholly redrawn or wholly left alone. Removing the damage scope
  from the clip stack differs on 4,845 pixels by up to 225 levels.

There is also one thing the GPU path gets for free that the softbuffer
path spends a page of `retain.rs` on: **buffer age is always 1.** The
renderer draws into a texture it owns and blits that to the swapchain, so
the surface it accumulates into is never handed to a presentation engine
and never comes back holding a frame from two presents ago. The cost is
one full-screen textured triangle per frame.

## 4. What the design is

One pipeline, one draw call, one instanced quad per command, in paint
order.

Batching by kind would be faster and would be wrong: instances rasterise
in submission order, and that ordering *is* the display list's ordering.
Sorting glyphs into their own batch would put a popup's text underneath
its own background.

Everything in the `Cmd` vocabulary is a signed-distance quad — rect,
rounded rect, shadow, line, gradient — plus two atlas lookups, for glyphs
(R8) and images (RGBA8). Gradient stops live in a storage buffer rather
than in the instance: four stops are 96 bytes, almost no frame has a
gradient in it, and paying for them per instance would make every rect
60% larger to describe something it is not.

The glyph atlas is shelf-packed and reset-on-overflow: when a frame needs
more room than the atlas has left, it is emptied and the frame is *built
again*. Rebuilding costs one extra shaping pass in a frame that was
already exceptional.

> **Corrected 2026-09-27 (M51/T51.1, R9-F1).** The paragraph above went
> on to say the frame is built again "rather than finishing with glyphs
> missing". That was false whenever a frame's glyphs did not fit an
> *empty* 1024² atlas: the second build gave up, submitted what fitted,
> and counted and logged nothing. Printable ASCII in eight sizes and two
> weights through `Scaled(2)` at 3840×2160 did it on every frame, with
> 5.0% of the text's ink missing (the review's corpus, other sizes,
> measured 10.6%).
>
> Now a frame that does not fit an empty glyph atlas **doubles it and is
> built again**, once per doubling, up to the device's
> `max_texture_dimension_2d` (32,768 on the RTX, 16,384 on llvmpipe). Only past
> that limit, or with an image set larger than the image atlas, is
> anything dropped, and then `Gpu::atlas_stats().give_ups` counts it and
> the first one is logged. The atlas never shrank within a renderer's
> life until M98/T98.26, which gives a peak back after 120 quiet
> whole-surface draws (`docs/results-costs-m98c.md` T98.26).
> `tests/parity.rs`, both adapters identically:
>
> | corpus | resets / growths / give-ups, frame 1 then 2 | atlas | ink software / GPU |
> |---|---|---|---|
> | scale 1 | (0,0,0), (0,0,0) | 1024² | 74,005 / 74,005 |
> | scale 2, before | (1,–,1), (1,–,1) | 1024² | 297,133 / 282,306 |
> | scale 2, after | (1,1,0), (0,0,0) | **2048²** | 297,133 / 297,133 |
>
> One doubling is enough, so the plan's scope rule (a better packer
> first, if 2048 did not fit) did not fire. A 2048² R8 atlas is 4 MB
> against 1 MB, paid only by a renderer whose frame needed it. With
> growth disabled the scale-2 case reads `(1,0,1), (1,0,1)` and fails
> `the atlas gave up 2 times`; with the atlas started at 64 the scale-1
> case reads `(1,4,0)` and fails on its "nothing to reset, grow or give
> up" assertion, which is the old inverse check (an atlas of 64 left
> parity green) now red.
>
> **A give-up builds every damage region, and an image set that cannot
> fit stops resetting** (M91/T91.61, R-wgpu-2, R-wgpu-9, 2026-10-15).
> Two 600² images (the image atlas is 1024², and since T91.66 grows only
> for one image larger than it) in one region and
> a rect in a later one: until T91.61 the build stopped at the
> overflowing region, so the rect's region was neither cleared nor drawn
> (its centre stayed blue, wanted red); and the same frame drawn again
> reset the image atlas and re-uploaded 1.44 MB to overflow again, every
> frame. Now every region is built, and a frame whose image set gave up
> last frame and sampled every resident slot this build gives up at once:
> resets +0, uploads +0 on the second frame; a changed set that fits an
> empty atlas still resets once and draws (`tests/image_frames.rs`). The
> image give-up line names the image atlas's fixed edge, not the
> device's limit.
>
> **A frame's overflows are ranked, not last-wins** (M94/T94.10,
> R-h-gpu-1, 2026-12-02). Inside `collect` a later image or path
> overflow replaced an earlier one unless that was a glyph's, so a set of
> images that does not fit erased an earlier image wider than the atlas:
> a 1000², a 1500 × 10 and a 1000² drawn in that order gave up on every
> frame (the 1000² green and the strip the page colour, image atlas 1024²,
> growths 0, give-ups 1, 2, 3), where order [2, 1, 3] grew to 2048² and
> drew all three. The path variant left 14 of 25 tile probes of a
> 1200² filled path undrawn under two 600² images that cannot fit
> (path atlas 1024², growths 0). Now `Overflow::keep` ranks every
> overflow the same way, in a region and across regions: both orders
> draw all three at 2048² with no give-up, and the path atlas grows to
> 2048² with every tile drawn while the images still give up
> (`tests/image_frames.rs`; the RTX 4070 and lavapipe read the same).
>
> **`app.perf` reports it** as `atlas_give_ups` (the newest frame's
> running count; `null` from the software canvas), since M48/T48.3 made
> `app.perf` carry measured frames at all. `just gpu-parity`'s live leg
> runs a debug showcase with `FULGURITE_GPU_ATLAS_MAX=64` (a debug-only cap,
> like `FULGURITE_GPU_DROP_FIRST`) on the RTX: `app.perf atlas_give_ups = 1;
> the renderer logged 1 give-up line(s)`; uncapped, `= 0` and 0 lines.
> With `app.perf` dropping the field, the capped leg fails `app.perf
> carried no atlas count`, and `protocol.rs`
> `perf_reports_the_atlas_give_up_count` fails `app.perf lost the
> renderer's give-up count`.

> **Path masks, since M82/T82.6 (2026-10-06).** A `Cmd::Path` is drawn
> as R8 coverage in the **glyph** atlas, not by stencil-then-cover: the
> backend has no stencil attachment and runs at one sample. Each
> non-transparent paint of a path is its own mask under its own
> `MaskKey::Path` (a filled and stroked path is two), rasterised on a
> miss by the software canvas's `rasterize_path` at the canvas's own
> origin and drawn by the `KIND_GLYPH` quads text uses, in `PATH_TILE`
> (256 px) tiles. The key hashes the path at its ink box's integer floor,
> so a whole-pixel scroll is an atlas hit. `tests/parity.rs`, RTX 4070
> and llvmpipe:
>
> | gate | RTX 4070 | llvmpipe | bound |
> |---|---|---|---|
> | each paint alone over the page (star fill, circle fill and stroke, rotated bar stroke), worst channel delta | 1, 1, 1, 1 | 1, 1, 1, 1 | 1 |
> | the whole scene (the circle's stroke over its translucent fill) | worst **1**, 0 px over 1 | worst **2**, 31 px over 1 | 2 (one per blend) |
> | masks rasterised: first frame / idle / changed path / moved 1 px | 1 / 0 / 1 / 0 | 1 / 0 / 1 / 0 | – / 0 / 1 / 0 |
> | a 2,000 × 100 px path: tiles, resets, growths | 8, 0, 0 | 8, 0, 0 | –, 0, 0 |
> | live, `just gpu-parity`'s PaintBox leg (1120×760) | worst **3**, 0 px over 8 | — | 1% over 8 (2 px, and 2 per row and column, since M91/T91.63, §2c) |
> | K82d, PaintBox's first GPU frame | **15,580** texels in 2 tiles, **1.49%** of 1024² | — | 25% |
>
> The injections and their red numbers are in
> `docs/results-paint-vocabulary.md` T82.6.

### A moving path resets only the path atlas — M92/T92.82, 2026-11-21

Path masks shared the glyph atlas (M82/T82.6). They are keyed by content
and the atlas has no per-key eviction, so a path whose geometry moved
every frame filled it, and a full atlas reset **every** atlas: every
glyph rasterised again and every image uploaded again (R-g-gpu-4). Path
masks have their own R8 atlas now, made on the first path and growing
like the glyph atlas, and each atlas is reset alone when it overflows.
That is K82d's fallback (`docs/plan-paint-vocabulary.md`), built for this
reason rather than its own.

`tests/atlas_churn.rs`: a label, a 64×64 image and a 300×200 filled and
stroked wave whose points move each frame, 60 frames, then 10 idle ones.
These are counts, so lavapipe's figures are the structure's:

| 60 moving frames | before | after |
|---|---:|---:|
| glyph and image atlas resets | 8 | 0 |
| path atlas resets | — | 8 |
| glyph rasterisations | 192 | **0** |
| image uploads | 8 (131,072 B) | **0** |
| path tiles | 240 | 256 |

The 10 idle frames add 0 to every row, before and after. With the path
atlas's overflow resetting the glyphs and images too (injection): 192
glyphs and 8 uploads again, red by name. The path atlas costs 1 MB of R8
once a program draws a path, and nothing before. **The frame time of a
reset frame was not measured** then: it is a reference-GPU figure, and the
driver was not loaded.

**Measured 2026-11-27** at `6d538179` on the RTX 4070 (Vulkan,
`DiscreteGpu`), `cargo run --release -p fulgurite-wgpu --example gpu_costs
reset`: the same scene at 640×400, eight fresh renderers × 60 moving
frames, each frame drawn and the device waited for. Two sessions, load
average 0.6:

| frame | session 1 | session 2 |
|---|---:|---:|
| a moving frame (416 of them), median (max) | 0.195 ms (0.388) | 0.200 ms (0.319) |
| **a frame on which the path atlas reset** (64), median (max) | **0.258 ms** (0.491) | **0.267 ms** (0.368) |
| an unchanged frame (80), median | 0.038 ms | 0.038 ms |

A reset frame costs about 0.06 ms more than a moving one, the path tiles
rasterised again; no glyph or image goes with it any more (the table
above). R-g-gpu-4 stays `fixed`.

## 5. What it costs, and why the CPU is still the default

Three axes, measured today. The crate count is unique packages in
`cargo tree -p fulgurite-winit --prefix none`; the binary is
`examples/minimal` built `--release`, unstripped; RSS is the median of
three launches read from `VmRSS` four seconds after start, which is the
method `docs/results-competitive.md` §3 uses.

| | crates | binary | idle RSS |
|---|---:|---:|---:|
| software (default) | 101 | 2.71 MB | 25.6 MB |
| `--features gpu`, GPU in use | 138 | 6.58 MB | **199.3 MB** |
| `--features gpu`, `FULGURITE_BACKEND=software` | 138 | 6.58 MB | **26.2 MB** |

> **Corrected 2026-09-08 (M16/T16.5). The binary column was wrong, and
> wrong in the GPU's disfavour.** It first read 5.29 and 12.26 MB, taken
> from `examples/minimal` built in the *framework* workspace — which sets
> no `[profile.release]` at all: unstripped, no LTO, sixteen codegen
> units. `docs/results-competitive.md` §4's 2.7 MB comes from
> `benches-competitive`, which sets `lto=true, codegen-units=1,
> strip=true, panic="abort"`. Putting the two in one column compared a
> debug-shaped binary with a shipped one.
>
> Re-measured with both arms built under the competitive workspace's
> profile, one `cargo` invocation each, the GPU backend costs
> **+3.87 MB**, not +6.97 — the old figure overstated it by 1.8×. The
> crate count and the RSS rows were never affected.

**A second window, measured — M89b/T89.9–T89.10.** On `examples/two-windows`
(release, `just windows-rss`, median of three, this section's method per
window), what the second window adds to `VmRSS`:

| second window | `VmRSS` delta | over the software canvas (the GPU's share) |
|---|---:|---:|
| software canvas | +74.5 MB | — |
| GPU, a context per window (T89.9) | +91.9 MB | +17.5 MB |
| **GPU, one context shared** (T89.10, shipped) | **+75.4 MB** | **+1.0 MB** |

**The shared row is what ships** since T89.10, on the owner's decision
of 2026-10-07 to judge K89b on the GPU's share (6% of the separate
context's, bound 50%) rather than on the whole delta (82%): 74.5 MB of
either delta is the detail program's fallback fonts, which the software
canvas pays identically, so the whole-delta ratio could not fall below
81%. The rows and the reasoning are `docs/results-windows.md`
T89.9–T89.10.

**The price is the context, not the code.** Compiling the GPU backend in
and not using it costs 0.6 MB resident. Opening an adapter costs 174 MB,
which lands `fulgurite` squarely among the GPU-backed arms of
`docs/results-competitive.md` §3 — iced at 196.3, Lumen at 169.6 — and
confirms that doc's guess that the gap over them "is mostly a GPU
context". It was.

That is the whole case for keeping the software canvas the default. A
form at 1080p should pay 5.6 ms and save 174 MB; a chart animating at 4K
should not. The choice is per-application (`Config::backend`), per-run
(`FULGURITE_BACKEND`), and per-build (the `gpu` feature), and none of the
three is the framework's to make.

**The blur scratch is paid for by glass only — M51/T51.5, 2026-09-27.**
The backdrop filter's two ping-pong targets are surface-sized
`Rgba8Unorm`, 8 bytes a pixel together: 16.6 MB at 1080p and 66.4 MB at
4K (arithmetic on their descriptors, not a driver query). `build` and
every `resize` made them whether or not a `Cmd::Glass` was ever drawn
(R9-F9). They are now made by the first frame that holds a glass
command and resized only once they exist; until then group 1 names a
1×1 placeholder, because every pass binds it. `glass_parity.rs`
`the_blur_scratch_is_made_on_the_first_glass_command`, at 320×240 then
360×260: no glass after a frame 0 B, after a resize 0 B, one panel
748,800 B, a second glass frame 748,800 B (want 0, 0, 748,800, 748,800);
before, 614,400 and 748,800 B with no glass at all. Injections: eager
allocation at `build` (614,400 B), an unguarded resize (748,800 B), and
the lazy creation removed (B1 100% of the panel over 8, B2 fringe 0.0),
each red by name. On llvmpipe the pages are lazily committed and RSS
cannot show the saving; on the RTX 4070 it is committed VRAM that this
change stops allocating, and its size is the arithmetic above — no
per-process VRAM figure was taken.

For scale against the other optional features on the same crate, by the
same count: clipboard +5 crates, dialogs +24, GPU +37. (The +11 and +79
recorded in `crates/fulgurite-winit/Cargo.toml` for the first two are
from 2026-09-05/07 on a different counting method and an older lockfile;
the ordering agrees, the absolutes do not, and neither has been re-run.)

### One GPU back end instead of all of them — M92/T92.21, 2026-11-19

The GPU crate took `wgpu` with its default features until M92/T92.21,
so every back end was compiled in and no dependent could take one out.
It is taken without them now. The GPU crate forwards `vulkan`, `gles`,
`metal` and `dx12` under wgpu 30's names, with all four as its default;
the window crate's `gpu` is still all four, and `gpu-vulkan`,
`gpu-gles`, `gpu-metal` and `gpu-dx12` are one each. wgpu's web back
ends are not forwarded (decision D6 of
`docs/plan-goal-fixes-d06e7bec.md`).

`docs/results-consumers.md` ("The windowing sets") owns what it
measured: on Linux the choice is between Vulkan and GLES, and GLES costs
461,568 B of `.text` and 2 crates over Vulkan alone. This section's
table above is from 2026-09-07 and was not re-run.

- **The crate graph is gated**: `scripts/check_backend_sets.sh`
  (`just static`), row 10: a Vulkan-only build of the GPU crate lists 0
  of `glow` and `khronos-egl` and 0 Wayland crates, and row 12 shows the
  pattern matching 2 in the default build.
- **The Vulkan-only build runs**: `just gpu` runs the crate's suite on
  it under lavapipe (43 tests), and requires the adapter line to name
  Vulkan. With the Vulkan loader pointed at nothing the default build
  opens `llvmpipe (Gl, Cpu)`, which that requirement refuses.
- A build with **no** back end compiles and finds no adapter; a window
  then draws on the software canvas and says why.
- Not measured: anything on the reference GPU. Its driver was not
  loaded on 2026-11-19, so the Vulkan-only build ran on lavapipe only.
  **Run on the RTX 4070 on 2026-11-27**: the Vulkan-only build's suite,
  57 of 57, adapter "NVIDIA GeForce RTX 4070 (Vulkan, DiscreteGpu)".

### The program's device and surface options — M92/T92.81, 2026-11-21

Every wgpu choice was fixed in the GPU crate (R-g-gpu-5, R-g-gpu-12).
`Program::gpu` takes a `GpuOptions` now: the graphics APIs an adapter may
come from, the power preference, the memory hints, the present mode and
the frame latency. The defaults are wgpu's except the latency, which is
**1** (D4); wgpu's `get_default_config` gives 2. Since 2026-11-28 the
memory hint is the other exception, `MemoryUsage` (below, "Made the
default"). A program that owns its
device builds a context on it (`GpuContext::from_device`), a renderer on
that (`Gpu::on_context`), and draws the frame into its own texture
(`Gpu::blit_to`, R-g-gpu-3). **An sRGB texture is written through its
non-sRGB view** (M96/T96.17, R-j-gpu-1, decision Q8): the target already
holds sRGB-encoded bytes, and the review's probe found an `Rgba8UnormSrgb`
blit landing `Color(128, 64, 200)` as `[188, 137, 229]`. A texture made
without that view format is refused with a `BlitError`, and a window
surface that offers only sRGB formats is written the same way. **So is
every texture the blit cannot write** (M97/T97.18, R-k-gpu-2, Q6): an
integer, depth or stencil format (`NotFloatColor`) and a multisampled
texture (`Multisampled`), and one whose default view is not one 2D image (`NotOneImage`: two mip levels, two layers or 3D; R-k-close-17). Before T97.18, `Rgba8Uint`, `R32Sint`,
`Depth32Float`, `Depth24PlusStencil8` and a 4-sample `Rgba8Unorm` each
panicked in the caller's device handler, and so did the three view shapes; `tests/own_device.rs` holds all
eight refused and `Rgba8Unorm` and `Rgba16Float` accepted, in one session.

The plan's measurement, this section's method (release `examples/minimal
--features gpu`, `VmRSS` 4 s after start, median of three, each change
one line in `program()`), **on lavapipe**, the only adapter while the
reference GPU's driver was not loaded. These are lavapipe's figures, in
system memory; none of them is the reference GPU's, and no committed VRAM
was read.

| `FULGURITE_BACKEND=gpu`, llvmpipe (Vulkan, Cpu) | idle `VmRSS`, median of 3 | runs (KiB) |
|---|---:|---|
| the defaults | 198.2 MB | 200,776 197,924 198,224 |
| `memory: MemoryUsage` | 198.0 MB | 197,976 198,016 197,880 |
| `apis: VULKAN` | **166.9 MB** | 166,860 166,816 166,900 |
| `power: LowPower` | 198.0 MB | 197,940 198,016 198,188 |
| `FULGURITE_BACKEND=software`, for scale | 19.1 MB | 19,208 19,100 19,144 |

- **No default changes.** Memory hints and power preference are inside
  the defaults' own spread here. Vulkan alone saves 31.3 MB, because the
  GLES back end is never initialised. That saving is a build's choice
  (`gpu-vulkan`, T92.21) or a program's (`GpuApis::VULKAN`), and is not
  a default: a platform without Vulkan needs GLES.
- **The frame arm was not read.** The rule is that a default changes
  only if it saves memory with the frame arm unmoved, and no default
  moved. The figures owed on the reference GPU are idle RSS and committed
  VRAM (`nvidia-smi`) under the same three changes.
- **Found on the way (R-g-close-70):** under `Prefer::Auto` on this
  machine, a window that refuses llvmpipe and draws on the software canvas
  holds **136.4 MB**, against 19.1 MB with `FULGURITE_BACKEND=software`.
  The refused instance's libraries stay loaded. With `apis: VULKAN` the
  same refusal holds 76.7 MB. M93/T93.2 takes the GL half away (below).

**On the reference GPU, 2026-11-27.** The same method at `6d538179` on the
RTX 4070 (Vulkan, `DiscreteGpu`, driver 580.178.04), each window on
`DISPLAY=:73`, a private Xephyr display, which NVIDIA's Vulkan presents to
(every GPU launch's backend line names the RTX), load average 4.4 falling
to 1.5. Committed VRAM is the process's own line in `nvidia-smi`, read
beside `VmRSS`; it was the same in all three launches of each build.

| `examples/minimal --features gpu`, `Prefer::Auto` | idle `VmRSS`, median of 3 | runs (KiB) | VRAM (`nvidia-smi`) |
|---|---:|---|---:|
| the defaults | 187.2 MB | 191,672 191,892 191,736 | 203 MiB |
| **`memory: MemoryUsage`** | 187.4 MB | 225,048 191,648 191,912 | **23 MiB** |
| `apis: VULKAN` | **164.3 MB** | 201,560 168,228 168,112 | 200 MiB |
| `power: LowPower` | 187.3 MB | 225,212 191,816 191,604 | 203 MiB |
| `FULGURITE_BACKEND=software`, for scale | 18.5 MB | 18,932 18,968 18,936 | — |

- **The memory hint saves 180 MiB of VRAM** and no resident memory:
  wgpu's `Performance` hint commits large allocator blocks up front, on
  the card. Lavapipe could not show it, because its "VRAM" is the same
  system memory `VmRSS` already counted.
- **The frame does not move with it.** `gpu_costs hints` draws the same
  frames on a device opened with each hint, interleaved, eight runs a side
  of 21 frames, at 1080p, two sessions at load 0.2: a page of text
  1.104 against 1.083 ms and 1.105 against 1.096 ms, full-screen LIQUID
  glass 0.802 against 0.825 ms and 0.776 against 0.773 ms (Performance
  first). Every pair's spreads overlap.
- **So the rule this section set is met**: `MemoryUsage` saves memory
  with the frame arm unmoved, which is when a default changes. The
  measuring pass did not change it; the next did (below).
- **Made the default, 2026-11-28** (`GpuOptions::DEFAULT`, R-g-gpu-5's
  last clause). Re-read on the RTX 4070 on `:73`, load 1.2, the same
  method, the change and its parent built side by side:

  | `examples/minimal --features gpu` | idle `VmRSS`, 3 launches (KiB) | VRAM (`nvidia-smi`) |
  |---|---|---:|
  | the parent's default, `Performance` | 191,896 191,924 191,924 | 203 MiB |
  | **the new default, `MemoryUsage`** | 191,904 191,928 191,892 | **23 MiB** |

  The frame, `gpu_costs hints` after the change, eight interleaved runs
  a side: a 1080p page of text 1.078 (1.063..1.217) against 1.080 ms
  (1.062..1.139), full-screen LIQUID 0.831 (0.667..0.979) against 0.819
  ms (0.691..1.126), `Performance` first; both pairs inside each other's
  spread, as before.
- Vulkan alone saves 22.9 MB resident here (31.3 on lavapipe), the GLES
  back end not started, and 3 MiB of VRAM. Low power changes nothing on a
  machine with one GPU.
- The first launch of each new binary reads about 33 MB more than the
  other two; the median sets it aside.
- **`GpuApis::GLES` alone opens no device on this card (R-g-close-80).**
  The next section says why, and what `just gpu` does about it.

### NVIDIA's GL is a known limit — R-g-close-80, 2026-11-28

`own_device.rs`'s `the_options_choose_the_graphics_api` failed on the RTX
4070: "no adapter for GpuApis(2), which this build compiled in". The GL
adapter enumerates ("NVIDIA GeForce RTX 4070/PCIe/SSE2 (Gl)", `Other`),
and nothing this crate can set lets it run the renderer.

- **The cause is the context wgpu asks for.** wgpu-hal 30.0.1's EGL path
  requests an OpenGL **3.3 core** context, with no way to ask for more
  (its `gles/egl.rs` asks major version 3, minor 3; wgpu's GL backend
  options set only a GLES minor version). NVIDIA's EGL gives exactly that:
  the GL version string "3.3.0 NVIDIA 580.178.04", the shading language
  version "3.30 NVIDIA via Cg compiler" (a probe outside the workspace, wgpu
  30.0.1, `RUST_LOG=wgpu_hal=debug`). Mesa's EGL, asked the same, answers
  "4.5 (Core Profile)", which is why the test passed on the lavapipe
  machine.
- **GLSL 330 has no storage buffers.** wgpu still reports 16 storage
  buffers a stage and the fragment-storage downlevel flag for that context,
  so `accept_adapter` cannot tell.
- **Turning wgpu's indirect-call validation off does not help.** With
  wgpu's indirect-call validation flag removed from the instance, the
  device opens (that validation's compute pipeline was the first thing to
  fail), and the shapes pipeline then fails the same way: "Internal error
  in ShaderStages(FRAGMENT) shader: The selected version doesn't support
  Features(BUFFER_STORAGE | DYNAMIC_ARRAY_SIZE)", a lost device. The test
  passed under that change, because it reads only the adapter's name, on
  a device that could draw nothing. So the flag was not changed: a device
  wgpu refuses to open is the better answer, since a window falls back to
  the software canvas on it either way, and only the refusal says so
  before the first frame.
- **A real fix is in wgpu.** Asking for 4.3 core first and 3.3 after would
  let NVIDIA's GL run this renderer. That is a patched `wgpu-hal`
  (`[patch.crates-io]`) or an upstream change, both an owner's decision.
  An external GL context (`wgpu::hal::gles::Adapter::new_external`) needs
  `unsafe`, which only the reload crate may contain.
- **What `just gpu` does:** where NVIDIA's EGL vendor file is installed,
  it runs the crate's suite without the GL-alone test, then that test
  under Mesa's EGL (`__EGL_VENDOR_LIBRARY_FILENAMES=
  /usr/share/glvnd/egl_vendor.d/50_mesa.json`), where GL is llvmpipe's.
  On the RTX 4070: 56 passed and 1 skipped, then "apis GpuApis(2) ...
  llvmpipe (LLVM 20.1.2, 256 bits) (Gl, Cpu)", 1 passed. Under NVIDIA's
  EGL the same test still fails as above, which is the red half. Without
  Mesa's EGL beside NVIDIA's the case cannot run, which the recipe refuses
  unless `FULGURITE_ALLOW_SKIP=1`.
- **So on NVIDIA's Linux driver with wgpu 30, `GpuApis::GLES` alone draws
  in software**: no adapter, and the window keeps the canvas.
  `GpuOptions::apis`' rustdoc says so.

### Instances are created one at a time — R-g-close-82, 2026-11-28

`tests/downlevel.rs` died on SIGSEGV about once in 30 runs on the RTX 4070
(NVIDIA 580.178.04, Vulkan loader 1.3.275; measured 1/30, 1/31, 1/90),
which failed `just ci`'s test-crates step twice. Its three tests run on
three threads, and each makes and drops a `Gpu` before making another.

- **The crash.** gdb at the fault: one thread jumps to address 0 from
  `libvulkan.so.1`, inside `vkCreateInstance` or
  `vkEnumerateInstanceExtensionProperties`. Meanwhile another thread is in
  the NVIDIA ICD's `vk_icdNegotiateLoaderICDInterfaceVersion`, which opens
  an X display. A third and fourth wait on the loader's mutex, one of them
  in `vkDestroyInstance`. Every thread got there through `wgpu::Instance::new`.
- **The trigger is creating again after a destruction, not creating
  concurrently.** A child process whose threads each create a bare
  Vulkan-only `wgpu::Instance` and drop it, released by a barrier:

  | each child process | crashed |
  |---|---:|
  | 4 threads, 1 instance each (creation only) | 0 of 10 |
  | 4 threads, 2 instances each | 5 of 10 |
  | 4 threads, 6 instances each | 20 of 20 |
  | 8 threads, 10 instances each | 99 of 100 |
  | the same, creation under one process-wide mutex, drops not | **0 of 100** |
  | 4 threads x 6, creation and drop under the mutex | 0 of 20 |
  | 4 threads x 6, one instance kept alive for the whole process | 0 of 20 |
  | the gate below with the lock removed, lavapipe alone (`VK_ICD_FILENAMES`) | 0 of 20 |
  | the gate below with the lock removed, `DISPLAY` unset | 20 of 20 |

  So it is NVIDIA's ICD with the loader, and the X server is not part of
  it. The earlier probe that opened instances on eight threads at once,
  once each, in 150 fresh processes, never crashed, and the first row
  agrees with it.
- **The fix is the lock on creation alone.** `instance()` holds a
  process-wide mutex, `INSTANCE_LOCK`, across `wgpu::Instance::new`. Every
  instance the crate opens is made there. The lock does not cover
  destruction: the drop that destroys an instance can happen in any wgpu
  object that last holds it (a device, a buffer or a surface), so a lock
  there cannot be placed, and the table says it is not needed. Keeping an
  instance alive for the process also worked, but it would hold every
  ICD's memory after a refusal, which is what R-g-close-70 (M93/T93.2)
  stopped doing. It was not chosen.
- **The gate**: `tests/instance_race.rs` runs its own binary as 20 child
  processes. In each, four threads open and drop an instance through
  `adapters_on(GpuApis::VULKAN)` six times. With the lock removed: 20, 20
  and 19 of 20 children crashed in three runs, 8 s each. With it: 0 of 20
  in each of four runs, about 12.5 s each, and every child opened all 24
  instances, which the test checks by the crate's own count. With the
  lock, `tests/downlevel.rs` passed 200 runs of 200; the same binary with
  the lock removed died on SIGSEGV in 52 of 200, run straight after
  (about 1 in 30 when the finding was filed).
- **Not covered**: an application that makes its own instances for
  `GpuContext::from_device` and creates others on several threads meets
  the driver's race without the lock. `INSTANCE_LOCK`'s rustdoc says so.

### A refusal starts only Vulkan — M93/T93.2, 2026-11-22

R-g-close-70. Under `Prefer::Auto` the GPU crate now asks a Vulkan-only
instance which adapters it lists before it opens one with every back end
(`only_a_cpu_on_vulkan` in `crates/fulgurite-wgpu/src/lib.rs`). When
every adapter listed is one `accept_adapter` refuses, nothing else is
started and the window keeps the software canvas; no adapter at all (no
Vulkan driver) or a usable one opens every back end, as before.

The same method as the section above (release `examples/minimal
--features gpu`, `VmRSS` 4 s after start, three launches, on `:73`, with
the machine's own loaders: lavapipe for Vulkan, Mesa's llvmpipe for GL;
the NVIDIA driver was not loaded, so this is the CPU-only machine the
finding describes). Sizes, so load does not move them.

| build, `Prefer::Auto` unless named | idle `VmRSS`, median of 3 | runs (KiB) |
|---|---:|---|
| before the change | 136.5 MB | 136,468 136,468 136,344 |
| with the Vulkan look | **76.4 MB** | 76,448 76,296 76,492 |
| `FULGURITE_BACKEND=software`, for scale | 18.9 MB | 18,960 18,920 18,880 |
| `FULGURITE_BACKEND=gpu`, unchanged by it | 197.7 MB | 197,516 197,768 197,696 |

- **60.0 MB less**, the GL back end's, which is no longer started.
- **57.5 MB over the software canvas stay**: the look itself. Listing
  Vulkan's adapters loads lavapipe, and dropping the instance does not
  unload it. Without starting Vulkan there is no way to know the adapter
  is a CPU rasteriser, so that half is the price of asking.
- **What it gives up**: a GPU only GL can drive, on a machine that also
  has lavapipe, gets the software canvas under `Auto`.
  `FULGURITE_BACKEND=gpu` still takes it. **Accepted by the owner,
  2026-11-23** ("keep the GL-only trade, it's fine").
- **The gate is a count** (`fulgurite_wgpu::instances_with`), not this
  table: `crates/fulgurite-winit/tests/cpu_adapter.rs`'s live half, under
  `just gpu`'s lavapipe-only loader, asks how many instances `Auto`'s
  refusal opened with each API. At the parent: "Vulkan 1 (want 1: the
  probe), with GL 1 (want 0)". With the look: Vulkan 1, GL 0. The pure
  decision has its own table in the GPU crate's unit tests, which an
  injection that ignores a usable adapter fails ("Vulkan listed [Cpu,
  DiscreteGpu]").
- **Not read on the reference GPU.** With its driver loaded the look
  finds the discrete adapter and opens every back end as before, at the
  cost of one more Vulkan instance at start; that start-up time is not
  measured.

### The glass scratch on a 4K target — M92/T92.82, 2026-11-21

One 240×60 FROSTED panel on a 3840×2160 headless target leaves
**66,355,200 B** of blur scratch (`Gpu::scratch_bytes`). That is two
whole targets, against the panel's own 115,200 B before the blur's reach.
Read on lavapipe; it is arithmetic on the descriptors, so any adapter
reads the same. A capture-sized scratch was not built (R-g-gpu-8, open):
`docs/plan-goal-fixes-d06e7bec.md` T92.82 says what it needs.

**Built by M102/T102.7, 2026-12-15.** The scratch is the largest
capture's size, and the blur passes write and read it with the capture's
corner at its origin (`shader.wgsl`'s `tap` and blur arm). The same panel
reads **358,400 B**, two of its 320×140 capture (179,200 B), on the RTX
4070 (`glass_parity.rs`, `the_blur_scratch_is_the_capture_s_size_at_4k`;
bound four captures, 716,800 B). A resize drops the scratch.

**K102.2 holds.** The `precision` arm of `examples/gpu_costs.rs` (GPU
timestamps around a 1080p frame with one LIQUID panel), on the RTX 4070,
one run at a time, 20 runs a side interleaved with the base build
(`a370f400`): median 549.38 → 552.96 µs (+0.65%), p90 593.92 → 595.97 µs
(+0.3%), against a bound of +5%. The runs spread 372–624 µs on both
sides.

### The GPU-time arms on the reference GPU — M92/T92.82, 2026-11-27

R-g-gpu-9, R-g-gpu-10 and R-g-gpu-13 were left `open` because each arm is
GPU time (`docs/plan-goal-fixes-d06e7bec.md` T92.82). The arms are
`crates/fulgurite-wgpu/examples/gpu_costs.rs`: headless, every frame drawn
and the device waited for, two sides interleaved, eight runs a side, each
run the median of 21 frames (the plan's §1 rule 1). At `6d538179` on the
RTX 4070 (Vulkan, `DiscreteGpu`, driver 580.178.04), load average 0.4 to
0.6 for every row below (a first session beside a build, at load 5 to 12,
is not recorded). Two sessions each; the run medians' spreads are in
brackets.

| arm | baseline side | cost side | difference | spreads |
|---|---:|---:|---:|---|
| R-g-gpu-9: full-screen LIQUID @1080p, `adapt` 0 / 190 | 0.654 (0.499..0.661) | 0.837 (0.671..1.039) | **+0.183 ms (+28.0%)** | apart |
| the same, second session | 0.625 (0.495..0.651) | 0.799 (0.671..0.822) | **+0.173 ms (+27.7%)** | apart |
| a 400×200 panel @720p, `adapt` 0 / 190 | 0.113 (0.107..0.198) | 0.125 (0.117..0.250) | +0.011 ms (+10.0%) | overlap |
| the same, second session | 0.106 (0.106..0.110) | 0.116 (0.116..0.122) | +0.010 ms (+9.3%) | apart |
| R-g-gpu-10: a 572×22 damage @1080p, draw / draw + `blit_to` in its own submission | 0.045 (0.044..0.045) | 0.068 (0.068..0.068) | **+0.023 ms (+52%)** | apart |
| the same, second session | 0.045 (0.044..0.046) | 0.068 (0.067..0.068) | +0.023 ms | apart |
| the second submission alone: draw / draw + an empty encoder's submission | 0.044 (0.044..0.044) | 0.056 (0.045..0.057) | **+0.012 ms (+27%)** | apart |
| the arm's injection, `GPU_COSTS_BLITS=4` | 0.044 (0.044..0.045) | 0.137 (0.136..0.138) | +0.092 ms, 4 × 0.023 | apart |
| R-g-gpu-13: 12,601 instances' upload, 64 B / 96 B, written and waited for | 0.097 (0.097..0.097) | 0.135 (0.135..0.136) | **+0.038 ms** | apart |
| the same, three more sessions | 0.097 to 0.098 | 0.136 to 0.138 | +0.038 to +0.040 ms | apart |
| a full 1080p page of text (those 12,601 instances), the frame | | 1.089 to 1.135 ms | the upload's +0.038 is 3.4 to 3.6% of it | run spreads 0.008, 0.050, 0.035, 0.029 ms |
| that frame's CPU half, draw to the submit: the instances as rects / as text | 0.167 (0.166..0.169) | 1.018 (1.016..1.027) | **+0.851 ms** placing glyphs | apart |

- **R-g-gpu-9's cost is real at the finding's own arm**: the adaptive
  tint's 36 taps a fragment are 0.17 to 0.18 ms of a 1080p full-screen
  LIQUID frame, 28%, outside the spread in both sessions. On a
  toolbar-sized panel at 720p it is 0.01 ms (9 to 10%), inside the spread
  in one session and outside in the other. By rule 1 the fix is justified
  (the mean once per panel); **it was not built** (this pass measured).
  Built 2026-11-28 (below, "The adaptive tint once per panel").
- **R-g-gpu-10's second submission is 0.012 ms of every presented
  frame**, outside the spread of a small-damage frame that costs 0.044 ms,
  so it is 27% of such a frame. The blit with its submission is 0.023 ms;
  the injection that adds four reads 4 × 0.023, so the arm resolves it.
  Merging the submissions saves the 0.012, not the blit. Justified by rule
  1 on this arm, **not built**: the present path is the window's, and
  only a live gate shows it. Built 2026-11-28 (below, "One submission a
  frame").
- **R-g-gpu-13 has two halves, and the instance size is the small one.**
  A 64 B instance would save at most 0.038 to 0.040 ms of a 1.09 to
  1.14 ms text page (3.4 to 3.6%), which is outside the frame's run
  spread in three sessions of four. The CPU half is 1.02 ms of that frame,
  and **0.85 ms of it is placing glyphs**: the same 12,601 instances as
  plain rects walk and upload in 0.167 ms. That is the finding's second
  clause, a per-run placed-glyph cache, and it is the larger cost by
  twenty times. **Neither was built** in that pass; the cache was on
  2026-11-28 (below, "Placed runs, kept").
- A CPU rasteriser's timings for these arms are not recorded (§1's rule).

### Placed runs, kept — R-g-gpu-13, 2026-11-28

The design note is the plan's (T92.82, R-g-gpu-13): of the 0.854 ms
"placing glyphs" cost above, the painter's `place` for the page's 180
runs alone is 0.54 to 0.57 ms, and the per-glyph walk the rest. Built: a
per-renderer cache of each run's placements (`src/runs.rs`), keyed on
the run's text, size, weight, line pitch, alignment and wrap width,
cleared with the glyph atlas when the painter or its generation changes,
bounded at 4,096 runs (past it, what the last frame did not use goes;
and, since M96/T96.11, at 8 MiB, below).
The walk runs unchanged on the kept placements, so the pixels cannot
move, and a run whose rect moves is still a hit. Runs that read alike
share one entry: the test page's six runs are two.

- **The gate is a count and a byte comparison** (`tests/run_cache.rs`,
  `AtlasStats::runs_placed`). Against a renderer with the cache off, on
  the RTX 4070: the first frame places 2 runs (the uncached one asks 6),
  an unchanged frame 0, one edited run 1, the page moved 3.25 px 0; 0 px
  differ on every frame. After `set_painter` with another painter (the
  same face's placements moved 5 px, at the same generation) 2 runs, 0 px
  differ from a renderer that only had that painter. Injections, each red
  by name: the cache never keeping a run, "the first frame placed 6
  runs"; `set_painter` keeping the runs, "a new painter placed 0 of 2"
  with 10,644 px differing; the key forgetting the text, 1 run placed
  and 1,603 px differing on the first frame.
- **The time**, `gpu_costs instance`, the 1080p page of 12,601
  instances, draw to the submit, every run placed (the cache off, the
  parent's frame) against the runs kept, eight interleaved runs a side,
  the RTX 4070, load 0.9 to 2.2, four sessions:

  | session | every run placed | runs kept | difference |
  |---|---:|---:|---:|
  | 1 | 0.979 (0.976..0.984) | 0.439 (0.436..0.448) | **−0.540 ms (−55.1%)**, apart |
  | 2 | 1.021 (0.988..1.023) | 0.456 (0.443..0.457) | −0.566 ms (−55.4%), apart |
  | 3 | 0.979 (0.975..1.016) | 0.439 (0.437..0.453) | −0.540 ms (−55.2%), apart |
  | 4 | 1.020 (0.983..1.023) | 0.455 (0.440..0.457) | −0.566 ms (−55.4%), apart |

  The whole frame, with the device waited for: 1.09 to 1.14 ms before,
  0.54 to 0.56 after. The kill rule (rule 2's default) holds in four
  sessions of four.
- **What is left** of the CPU half is the walk: "as text" 0.44 to
  0.46 ms against the same count of rects' 0.157, so +0.28 to +0.30 ms
  for `pen_of`, the atlas's key lookup and the quads. A cache of finished
  quads would take that too; the plan's note says why it was not built.
- **The 64 B instance is measured, not built.** Its saving is the same
  upload, 0.038 to 0.039 ms; against the halved frame it is now **6.9%**
  of 0.560 ms and outside that frame's run spread (0.025 ms). It changes
  the vertex layout and the colour's precision (Unorm8 for `f32`), which
  every parity baseline would have to hold to; recorded for a later
  task.
- **Live**: `just gpu-parity` on `:73` green on the RTX 4070, and
  `tests/alloc.rs`'s caret frame still allocates nothing this crate owns.

### The placed-run cache's bytes — R-j-gpu-2, M96/T96.11, 2026-12-04

The cache above is bounded by **count** (4,096 entries), and an entry is
as large as its run: one 2,000-character label whose text changes every
frame (a log line, a transcript, a counter at the end of a paragraph)
adds an entry a frame until 4,096 are held. `examples/gpu_costs.rs runs`
reads `AtlasStats::run_bytes` (the entries' map slots, text and
placements; not the map's spare capacity), on the RTX 4070:

| arm | base (`count` only) |
|---|---:|
| 2,000-char run changed each frame, at 1,000 / 2,000 / 3,000 / 4,000 frames | 45.6 / 91.2 / 136.8 / 182.4 MB |
| the same, peak over 4,100 frames | **186.8 MB** (45.6 KB an entry) |
| a 1080p page of 180 distinct runs, its working set | **0.298 MB** (1,657 B a run) |
| that page unchanged, draw to the submit, thread CPU | 0.396 ms (0.395..0.422), 0 runs placed again |

The review's RSS reading (+164 MB) is the same quantity seen from the
process. **The budget is taken from this arm** (Q3): 4,096 entries of the
steady page's runs hold 4,096 × 1,657 B = 6.79 MB, so a byte bound at the
next power of two, **8 MiB**, binds before the count only for runs longer
than the page's.

**Built** (`runs.rs`, `BUDGET`): past 4,096 entries *or* 8 MiB, what the
last frame did not use goes; the next eviction waits until the cache is
twice what that one kept, so a single frame larger than the budget does
not walk the map on every frame. *(Corrected by M97/T97.29, R-k-gpu-5:
that held for the byte term only. A page of more than 4,096 distinct
runs kept them all and walked the map on 99 frames of 100, until the
count term was given the same rule, `docs/results-costs-m97d.md`.)*

| arm | base | fix |
|---|---:|---:|
| the changing run, peak over 4,100 frames | 186.8 MB | **8.43 MB** |
| the same at 1,000 / 2,000 / 3,000 / 4,000 frames | 45.6 / 91.2 / 136.8 / 182.4 MB | 3.65 / 7.53 / 3.06 / 6.93 MB |
| the 1080p page's working set | 0.298 MB | 0.298 MB |

- **The gate** (`tests/run_cache.rs`,
  `a_long_run_changing_every_frame_keeps_the_cache_under_its_byte_budget`,
  in `just gpu`): 400 frames, peak 8,433,040 B against a bound of
  8,434,144 B (the budget plus one 45,536 B entry), the last run kept (0
  placed when drawn again). Injection, the byte condition removed from
  `begin_frame`: peak 18,230,960 B, red by name.
- **The kill rule held.** The steady page's draw to the submit on the
  thread CPU clock, one run of 21 frames a side, interleaved eight rounds,
  binaries at paths of one length, load 8.7 to 13.7 (a CI run beside it):

  | side | median | spread |
  |---|---:|---:|
  | base | 0.4188 ms | 0.3971..0.6685 |
  | fix | 0.4136 ms | 0.4048..0.6729 |
  | control (the base's binary again) | 0.4027 ms | 0.3974..0.4251 |

  The fix lies inside the base's spread, and placed 0 runs again.

### The adaptive tint once per panel — R-g-gpu-9, 2026-11-28

The panel's mean over its primary rect, the 6×6 grid the fragment
stage took for every pixel, is taken in the vertex stage
(the vertex output `mean`, flat, in `shader.wgsl`): four invocations of 36 taps a panel, where there
were 36 a fragment. The glass quad carries the primary rect in `color`,
which glass did not read, and `adapt` in `params.y`; the capture's
texture and sampler (group 1) are visible to the vertex stage. The taps
are the same, so the value is.

- **Parity is unchanged**: `glass_parity`'s B1 (LIQUID with dispersion
  and `adapt` engaged over a bright backdrop) reads 0 of 24,000 panel px
  over 8, worst 3, on the RTX 4070; on lavapipe (the Vulkan-only build)
  and on Mesa's GL (llvmpipe) the suite passes, B1 worst 4 on GL. With
  the vertex stage not taking the mean (injection: its condition
  `false`, so every panel tints from a mean of 0): **23,381 of 24,000 px
  over 8 (97.4%), worst 73**, red by name.
- **The time**, `gpu_costs adapt`, eight interleaved runs a side, the RTX
  4070, load 0.4 to 0.7. Before, at the parent, two sessions the same
  hour; after, three:

  | arm | `adapt` 0 | `adapt` 190 | difference | spreads |
  |---|---:|---:|---:|---|
  | full-screen LIQUID @1080p, before | 0.653 (0.498..0.985) | 0.822 (0.676..0.997) | +0.169 ms (+25.9%) | overlap |
  | the same, before | 0.609 (0.455..0.661) | 0.774 (0.612..0.803) | +0.165 ms (+27.0%) | overlap |
  | **the same, after** | 0.653 (0.495..0.658) | 0.659 (0.504..0.932) | **+0.006 ms (+0.9%)** | overlap |
  | the same, after | 0.606 (0.453..0.610) | 0.615 (0.461..0.620) | +0.009 ms (+1.5%) | overlap |
  | the same, after | 0.605 (0.452..0.607) | 0.612 (0.460..0.622) | +0.007 ms (+1.1%) | overlap |
  | 400×200 panel @720p, before | 0.106 (0.106..0.111) | 0.116 (0.116..0.122) | +0.010 ms (+9.2%) | apart |
  | the same, before | 0.106 (0.106..0.107) | 0.116 (0.116..0.121) | +0.010 ms (+9.5%) | apart |
  | **the same, after** | 0.107 (0.107..0.109) | 0.113 (0.113..0.116) | **+0.006 ms (+5.3%)** | apart |
  | the same, after | 0.108 (0.108..0.111) | 0.114 (0.113..0.117) | +0.006 ms (+5.4%) | apart |
  | the same, after | 0.107 (0.107..0.110) | 0.113 (0.113..0.116) | +0.006 ms (+5.4%) | apart |

- **The kill rule (rule 2's default) holds**: the `adapt` 190 frame
  moved from 0.774 to 0.822 ms to 0.612 to 0.659, and the adaptive
  tint's cost on a full-screen panel from +0.17 ms, **28%** of the frame
  (the measuring pass's sessions, apart), to +0.006 to +0.009 ms, inside
  `adapt` 0's spread in all three sessions. In this hour's "before"
  sessions the full-screen pair's spreads overlapped on a slow outlier
  run each, so the measuring pass's two apart sessions and these medians
  are the comparison. On the small panel +0.006 ms stays, outside the
  spread: the tint's own mix and the four vertex invocations' taps, a
  fixed cost per panel.
- **Live**: `just gpu-parity` on `:73` green on the RTX 4070.

### One submission a frame — R-g-gpu-10, 2026-11-28

`Gpu::draw_regions` records the frame and leaves its encoder pending;
`present`'s blit, `blit_to` and `read_rgba`'s copy record into it and
submit once. Anything else submits it first (`Gpu::flush`): the next
draw, before it writes its instances, since a `queue.write_*` lands
before the next submission's commands; `wait`; and a resize. Every
present arm that puts nothing on screen (a drop, Outdated, Lost, no
surface) still submits it, so the target holds the frame for the retry.

- **The gate is a count** (`tests/submissions.rs`, `Gpu::submissions`).
  A draw alone 0 submissions (pending), a draw and `blit_to` 1, a draw
  and `read_rgba` 1, a headless draw and `present` 1; two draws and a
  readback 2, with both frames' pixels (1,536 red and 1,536 blue). With
  the draw submitting its own encoder (the parent, injected): 1, 2, 2 and
  1, and 3 for the pair, red by name. With no flush before a draw's
  writes (injected): the first frame's 1,536 red px read 0, by name. A
  headless present was one submission before as well, which is why the
  count is taken through `blit_to`: the same pass into a caller's
  texture.
- **The time**, `gpu_costs blit`'s last row: the draw and its blit as two
  submissions (`flush` between them, the parent's frame) against one, a
  572×22 damage at 1080p, eight interleaved runs a side, the RTX 4070,
  load 0.5 to 0.6, six sessions:

  | session | two submissions | one submission | difference | spreads |
  |---|---:|---:|---:|---|
  | 1 | 0.081 (0.077..0.082) | 0.077 (0.075..0.078) | −0.004 ms (−4.5%) | overlap |
  | 2 | 0.081 (0.071..0.093) | 0.080 (0.065..0.089) | −0.001 ms (−1.4%) | overlap |
  | 3 | 0.071 (0.071..0.075) | 0.066 (0.065..0.070) | **−0.006 ms (−8.0%)** | apart |
  | 4 | 0.072 (0.072..0.076) | 0.066 (0.066..0.070) | **−0.006 ms (−7.8%)** | apart |
  | 5 | 0.071 (0.071..0.073) | 0.065 (0.065..0.067) | **−0.006 ms (−8.6%)** | apart |
  | 6 | 0.071 (0.071..0.073) | 0.065 (0.065..0.067) | **−0.006 ms (−8.4%)** | apart |

- **The kill rule (rule 2's default) holds**: the merged side is faster
  in all six sessions and outside the other's spread in four. The saving,
  0.006 ms, is half the 0.012 the measuring pass read for a second empty
  submission; in these sessions that ceiling row itself read +0.001 and
  +0.007 ms, inside its spread, so the small frame's figures drift with
  the card's clocks from session to session, and the interleaved pair is
  the one to read.
- **Live**: `just gpu-parity` on `:73` (the window's own present, with 0
  and 2 dropped presents: 0 px differ from the presented frame) and `just
  device-lost` pass on the RTX 4070.

## 5b. When the GPU *loses* — the crossover

**Added 2026-09-08 (M16/T16.5), because §1 on its own reads more
favourably than the whole measurement supports.**

§1's 20× is a *full-surface redraw*. On the incremental path — which is
what the desktop actually runs, and what `Host::pump` produces every
frame — the ordering inverts. From the per-stage profiler
(`benches-competitive/arms/stages`), raster only, µs:

| workload | damaged | N=100 | N=1 000 | N=3 000 | N=10 000 |
|---|---|---|---|---|---|
| one row, software | 2 002 px (0.6%) | **4.9** | **7.6** | **12.4** | **29.9** |
| one row, GPU | 2 002 px (0.6%) | 33.3 | 35.6 | 40.4 | 87.7 |
| all rows, software | 96 800 px (30%) | 128.0 | 128.9 | **135.4** | **157.6** |
| all rows, GPU | 96 800 px (30%) | **65.8** | **69.1** | 143.5 | 190.8 |

**The GPU loses every damage-clipped frame measured**, by 1.5–6.8×. It
wins the all-rows case at small N and loses it again by 10 000. So the
backend is not simply faster; it is faster on one axis and slower on
another, and both axes move.

Two costs are visible and they pull in opposite directions:

- **A fixed floor per frame** — buffer upload, pass setup, submission,
  and on this path a `wait`. It is what makes 2 002 damaged pixels cost
  33 µs on the GPU and 5 µs on the CPU.
- **A per-command cost that the software path does not pay.** With the
  damaged area held at 96 800 px, GPU raster grows 65.8 → 190.8 µs from
  100 to 10 000 rows while software grows 128.0 → 157.6. Both walk and
  cull the same list, so the GPU's extra growth has another source —
  instance building is the obvious suspect and has not yet been
  profiled.

**What a reader should take from this:** enable the GPU for large
repaints at high resolution — a chart animating, a canvas, a list
scrolling, anything at 1440p and above where §1's numbers apply. Leave
it off for a form or a tally, where damage is a rect and the software
canvas is several times faster *and* 174 MB lighter.

### Where the curves cross (M16/T16.13, 2026-09-08)

Swept, at 1080p, over the two variables the table above showed moving
the answer. Each cell is cpu/gpu in milliseconds, min of 20:

| commands | 1% | 2% | 3% | 5% | 10% |
|---:|---|---|---|---|---|
| 16 | 0.03/0.04 **cpu** | 0.03/0.04 **cpu** | 0.04/0.04 **cpu** | 0.05/0.04 **gpu** | 0.10/0.06 **gpu** |
| 160 | 0.04/0.06 **cpu** | 0.06/0.06 **cpu** | 0.04/0.04 **cpu** | 0.05/0.04 **gpu** | 0.09/0.05 **gpu** |
| 1 600 | 0.03/0.05 **cpu** | 0.05/0.05 **cpu** | 0.07/0.06 **gpu** | 0.08/0.06 **gpu** | 0.11/0.06 **gpu** |

**The crossover is 3–5% of the surface**, arriving earlier as the frame
gets busier.

> **Re-measured after M17, 2026-09-09: it is 5% at every command
> count.** The faster CPU rasteriser pushed the one cell that had gone
> to the GPU at 3% (1 600 commands) back to the CPU. The shape is the
> same and the rule of thumb below is unchanged; the boundary moved by
> one column, in the direction a faster CPU predicts. Below it the GPU's fixed per-frame cost — buffer upload,
pass setup, submission — dominates a job too small to amortise it.
Above it the CPU's per-pixel cost takes over and never gives it back:
§1's 20× at 4K is the same curve at 100%.

This reconciles §5b rather than contradicting it. Those numbers were
2 002 damaged pixels on a 320 000-pixel surface — **0.6%**, squarely in
the region where the CPU wins — and the all-rows row was 30%, where the
GPU won at small command counts. Both readings were correct and neither
was the whole shape.

**The rule of thumb this yields:** the GPU is the right backend when a
frame repaints more than about a twentieth of the window. A form or a
tally, which dirty a rect, should stay on the software canvas; a chart
animating, a canvas being drawn on, or a list scrolling should not.

Two things this still does not answer: the per-command cost noted above
is unprofiled, and whether the backend should switch on this threshold
by itself is deliberately open — a backend that changes under load is a
backend whose frame times are bimodal, and that trade has not been
measured. `docs/plan-invalidation.md` T16.13.

## 6. The fallback, end to end

The GPU is chosen at *runtime*, not at compile time, because an adapter
can be absent on a machine the binary was built for: no driver, no
`/dev/dri`, a remote session. `pick_backend` tries the GPU when the
feature is on and `Prefer` allows it, prints why it fell back if it
cannot, and returns the software canvas. **A window always opens.**

Which one you got is printed at startup and available from
`Backend::name`, because "it is slow" should not require guessing.

### A CPU rasteriser is not a GPU under `Auto` — M51/T51.2, 2026-09-27

**The paragraph above was false on exactly the machine it describes.**
`Gpu::build` asked wgpu for any adapter and never looked at its device
type, so where Mesa is installed and no driver works the one adapter
found was llvmpipe, and `Prefer::Auto` took it. The review measured it
at 1080p: a full frame 2.673 ms against the software canvas's 0.822
(3.3×), a caret 0.146 against 0.037 ms (3.9×), and RSS 3.7 → 219.7 MB
with 133 threads after one frame (`docs/results-deep-review.md` R9-F6,
8 alternating rounds, LOADED).

Now `accept_adapter(device_type, accept_cpu)` refuses a `Cpu` adapter
unless `accept_cpu`, before any device is made, and prints why once.
`pick_backend` passes `accept_cpu` for `Prefer::Gpu` only (the decision
is `choose_backend`), so `FULGURITE_BACKEND=gpu` still opens llvmpipe on
purpose, and `Gpu::headless` accepts any adapter so parity stays
executable there. `Other` and `VirtualGpu` are accepted: NVIDIA's GL
adapter reports `Other` on this machine, and a virtualised GPU that
reports an odd type is still a GPU.

| gate | base | the device-type check deleted |
|---|---|---|
| `accept_adapter` unit table, 10 cases | 10 right | `wrong answers: [(Cpu, false)]` |
| `cpu_adapter.rs`, the decision, 5 cases | 5 right | (flag always `true`) `Auto … left: Gpu { accept_cpu: true }` |
| `cpu_adapter.rs` live, lavapipe-only loader | `Auto: software; Gpu: gpu (llvmpipe … (Vulkan, Cpu))` | `Auto: gpu (llvmpipe …)` → `Prefer::Auto opened a CPU rasteriser` |

The live half needs a CPU-only machine. `just gpu` makes this one into
one — the Vulkan loader (VK_ICD_FILENAMES) at lavapipe, the EGL vendor list at nothing —
under `FULGURITE_REQUIRE_CPU_ONLY=1`, where a visible GPU fails instead of
reporting "NOT RUN". The other half, that `Auto` still takes a discrete
GPU, is live on this machine's default loader (the RTX 4070) and covered
by the table.

The live check that the two are interchangeable is `just gpu-parity`: it
builds `examples/minimal` once, runs *that one binary* twice — plain and
`FULGURITE_BACKEND=software` — and reads the window back off the X server
both times. Measured 2026-09-07 at 320×160: **worst channel delta 1, no
pixel over 8.** Since M91/T91.63 each window is held to its measured
baseline by row and by column, not to 1% of it (§2c). It skips rather than fails without a display, an adapter
or `xwd`.

It exists because "rendered" and "shown" are different claims and this
project has been caught by the gap: the first partial redraw skipped the
present entirely and left another window's pixels on screen
(`crates/fulgurite-winit/src/surface.rs`). No headless test sees that.

The GPU backend deliberately answers `None` to `Backend::fetch_rgba`. It
*could* read its target back, but the target is what was rendered, not
what was presented, and that method exists to see the present.
Answering with the pre-present texture would make
`ui.screenshot { source: "surface" }` report that a frame reached the
screen when it did not. `None` means "not checkable", which is true.

### A device with no fragment storage buffers is refused — M92/T92.55, 2026-11-21

R-g-mob-10 and R-g-gpu-1: the shapes pipeline's fragment stage reads
gradient stops and glass materials from two read-only storage buffers
(`STORAGE_BUFFERS_NEEDED`), which a GLES 3.0 or WebGL2-class device does
not have. `accept_adapter` looked only at the device type, the device was
asked for the adapter's own limits, and nothing was under an error scope,
so on such a device the bind group layout's validation error reached
wgpu's uncaptured-error handler, which panics.

- **Shown on a real adapter of that class.** The android-34 emulator's
  GLES translator, "Android Emulator OpenGL ES Translator (Google
  SwiftShader)", offers 0 storage buffers per stage. `examples/mobile`
  built with `gpu` (GLES only) under `Prefer::Gpu`, at the parent's
  behaviour (the check and the scope removed), logcat's RustPanic tag: "In
  Device::create_bind_group_layout, label = 'fulgurite binds': Too many
  bindings of type StorageBuffers in Stage ShaderStages(FRAGMENT), limit
  is 0, count was 2". With the fix: "not using Android Emulator OpenGL ES
  Translator (Google SwiftShader) (Gl): fewer storage buffers per shader
  stage than the shapes pipeline reads", "no usable GPU adapter — falling
  back to the software canvas", and `just mobile-drive` passes on the
  software canvas (`MOBILE_GPU=1`).
- **Headless** (`crates/fulgurite-wgpu/tests/downlevel.rs`, under
  lavapipe, "llvmpipe (LLVM 20.1.2, 256 bits) (Vulkan, Cpu)", which offers
  48): a device asked for `Limits::downlevel_webgl2_defaults()` is refused
  before it is made; with the check skipped, the error scope that now
  wraps every creation in `GpuContext::open` answers `None` with wgpu's
  message, where without the scope the same test panics with it. At the
  adapter's own limits the same constructor draws (200, 30, 30 inside a
  red rect). The unit test holds 0 and 1 storage buffers refused and the
  default limits' 8 accepted, for every device type; with the limit check
  removed it fails "DiscreteGpu with no fragment storage buffers was
  accepted".
- **Not built:** a data-texture path for such devices, which would let
  the GPU renderer run on them. They draw with the software canvas.
- **The emulator's Vulkan path was not usable either**, for another
  reason: built with both back ends, wgpu took Vulkan, and the emulator
  process itself (host-side
  SwiftShader through gfxstream) segfaulted on the renderer's first shader
  module, after "SPIR-V ERROR: Invalid source language operand: 10"
  (R-g-close-61). The application never answered.
- **Fixed by M92/T92.82, and the cause was ours to change.** Operand 10
  is WGSL as an OpSource instruction's language, which naga writes only under
  `InstanceFlags::DEBUG`, wgpu's default in a debug build, and the
  emulator's translator does not know it. The GPU crate leaves that flag
  out on Android (its other half, object labels, is a debugger's). With
  `examples/mobile`'s new `gpu-vulkan` (`MOBILE_GPU=vulkan just
  mobile-drive`), the emulator's log names the error 0 times against 2
  at the parent, the emulator does not crash, and **the GPU renderer
  draws on Android**: "gpu (SwiftShader Device (Subzero) (Vulkan, Cpu))",
  the first frame, a tap's 6 frames rasterising 54,214 px, typing, and
  the lifecycle round trip.
- In two of three runs a tap after the HOME round trip did not count
  within the drive's 1 s (R-g-close-71). The third run passed whole.
  `gpu` stays GLES alone until that is understood. *(Understood
  2026-12-17, M102/T102.19: the drive's, not the GPU path's. Android
  drops a tap during the opening transition, and Vulkan's slow first
  frame lengthens it. On the owner's word `gpu` carries Vulkan since,
  and `gpu-vulkan` is gone.)*

### Readback — `ui.screenshot` on the GPU, M88/T88.2, 2026-10-06

What was rendered is `Backend::frame_rgba`'s to answer, and until
M88/T88.2 the GPU answered `None` there too, so `ui.screenshot` said
"does not render" on every GPU window. `GpuBackend::frame_rgba` now
reads the target back **on each call** (`Gpu::read_rgba`: a copy, a
map, a blocking wait) into a buffer it owns and lends out; the receiver
became `&mut self` on `Backend`, `Screen` and `AgentHost::frame`.
Nothing is read back on a frame nobody asked about. `fetch_rgba` stays
`None`, for the reason above.

| quantity | measured | bound | verdict |
|---|---|---|---|
| `readback_cost` (`tests/parity.rs`), 1920×1080, median of 8, release | **1.66 ms** (min 0.82, max 6.70) | K88c: 100 ms | not fired |
| the same, debug (`just gpu`'s build) | 1.89 ms (min 0.96, max 6.31) | 100 ms | not fired |
| since 2026-11-21, judged by `just readback-cost` only; `just gpu` prints it unjudged (docs/results-load-independence.md) | | | |
| `just resume-drive` GPU leg: canvas vs `xwd`, 460×997 | worst channel delta **0**, 0 px over | 1 (`just gpu-parity`'s) | |
| the software still leg, the same comparison | 0 | 0 | the accept direction |

RTX 4070, Vulkan. Injections (T88.2's commit): the readback copying rows
at the unpadded stride reads delta 255 on 457,176 px; a `frame_rgba`
that returns its cached `shot` leaves `just tasks-drive`'s GPU swatch
hash unchanged across a click; a `fetch_rgba` that answers the readback
makes `source: "surface"` answer an image there.

### A dropped present is asked for again — M47/T47.4, 2026-09-26

`Gpu::present` returned `()` and swallowed Outdated, Lost and Timeout,
saying that dropping one frame "is what every other backend does here
too" — false, softbuffer panics. The window asks for another frame only
while something moves, so on an idle window a dropped present stayed
unpainted until input (R7-F7). `present` now answers whether the frame
got there, `GpuBackend` sets `Frame::dropped`, and the window asks again
up to `MAX_PRESENT_RETRIES` (3) times in a row (`present_retry`). The
target still holds the whole frame, so the retry shows it without a
re-render.

`just gpu-parity` gained the live half, on a debug `examples/minimal`
with the fault switch `FULGURITE_GPU_DROP_FIRST=n` (320×160, idle 3 s, one
`xwd` read, against the presented GPU frame; bound 1% of pixels over a
channel delta of 8):

| n dropped | before T47.4 | after | |
|---|---|---|---|
| 0 | 0 px differ | 0 px | the accept leg |
| 2 | **51,105 px (99.8%)** | **0 px** | |
| 20 | — | 4 presents attempted in 3 s (bound 8) | the retry stops: 1 + 3 retries |

Injections: the redraw on a drop removed — `50395 px (98.428%) differ …
nothing asked for another one (R7-F7)`; the bound removed — the unit
test fires (`[true ×6]` against three), and live `the window attempted
20 presents` (bound 8). The plan's first form of the check, "more than
one distinct pixel value", could not go red: with every present dropped
the window read back 2,578 distinct values, the X server's pixels under
it, so the step compares against the real frame instead.

### A lost device moves every window to the software canvas — M92/T92.80, 2026-11-21

Until T92.80 the fallback existed only when a window opened: nothing
installed wgpu's device-lost callback or its uncaptured-error handler,
and `pick_backend` was reached from `resumed` alone (R-g-gpu-2). The
context now installs both, each setting a flag every surface on it reads
(`Gpu::lost`); a lost device draws nothing, reads back nothing and
answers `DeviceLost` from `present`; and `Backend::lost`, asked after
every present, moves each window whose backend answers it to the software
canvas, images taken back first. A build without `software` ends the loop
with `RunError::DeviceLost`. The fault switch is
`FULGURITE_GPU_LOSE_AFTER=n` in a debug build (or `Gpu::lose_after`):
`wgpu::Device::destroy` after n presents of any surface on the context,
which is how a driver reset looks to wgpu.

All of it was shown on **lavapipe** (llvmpipe's Vulkan, `Cpu`), the only
adapter while the reference GPU's driver was not loaded; nothing in the
table is a reference-GPU figure. **Re-run on the RTX 4070 on 2026-11-27**
(`DISPLAY=:73 just device-lost`, load 4.5): the same outcome. The switch
fired after 34 clicks, both windows moved to `software (softbuffer)`, each
drawn with its own `#swatch` colour (19.79% and 12.06% inked), a click
after the loss changed 91 px, and the GPU-only showcase exited 1 with the
line that says why. `tests/device_lost.rs` passes on it too. Still not a
real driver reset: `destroy` is the switch.

| | before T92.80 | after |
|---|---|---|
| headless, after `destroy` (`tests/device_lost.rs`) | draw and present answer `true`; the readback **panics** in wgpu's default handler ("Buffer with 'readback' label is invalid") | present `Err(DeviceLost { reason: "Destroyed" })`, readback 0 bytes, no panic |
| live, `examples/two-windows`, both windows on one context, the switch at 40 presents (`just device-lost`) | (the window side removed, injection) neither window moves, both stay on the GPU, and a click changes 0 px of the list | both windows on `software (softbuffer)`, the idle detail included; each 12-20% inked, its `#swatch` its own program's colour; a click changes 91 px |
| live, a GPU-only debug showcase, the switch at 2 | — | exits 1: "the GPU device under the window was lost (…), and this binary was built without the `software` feature" |

Injection on the headless half: the lost callback not installed reads
"the device was destroyed and the renderer does not say it is lost". Note
that `destroy` only marks the device, and wgpu runs the callback from the
next maintenance; a loss the driver reports runs it inside the failing
call. So the frame path polls nothing, and the switch polls for itself.

A window that moved stays on the software canvas for the rest of the
run, and so does every window opened after it: no attempt is made to
open a second device.

## 7. What has not been done

- **No layer tree, and no second thread.** Handoff §2's item 4 — "the GPU
  keeps its own retained copy… an unchanged frame is a few quads plus a
  damage rect" — is *half* built. There is one persistent target texture
  and a damage scissor; there is no per-subtree layer, no transform-only
  frame, and raster is on the UI thread.
- **No MSAA.** Coverage is analytic and single-sampled, which is what
  makes the software comparison meaningful. A backend that wanted 4× MSAA
  would be a better renderer and a worse oracle.
- **Images larger than the device's texture limit are refused, not
  scaled.** Silently resampling someone's asset is a worse surprise than
  a missing one, and `ImageSource` already says a missing image draws
  nothing. Until M91/T91.66 (R-wgpu-7) the limit was the image atlas's
  fixed 1024², so an 1100 × 60 strip drew the page on the GPU and the
  strip on the canvas. The image atlas now grows to the next power of
  two that holds its largest image laid whole (1100 → 2048², 2100 →
  4096²; 16 MB and 64 MB), up to `max_texture_dimension_2d` (32,768 on
  the RTX 4070, 16,384 on llvmpipe), and `image_frames.rs`'s
  `an_image_larger_than_the_atlas_is_drawn_on_both_backends` holds both
  backends equal at five probes. **A long, thin image is cut into tiles
  instead** (M100/T100.26, §2f), so a strip one texel past the limit is
  drawn as the canvas draws it; an image laid whole past the limit is the
  page on the GPU (`a_whole_image_past_the_device_limit_is_refused`, on a
  device limited to 2,048). The software canvas has no limit, so past it
  the two still disagree, on purpose. A *set* that does not fit together
  still resets once and gives up (§4).
- **A target past the device's texture limit is refused or clamped, not
  a panic** (M91/T91.67, R-wgpu-8). `Gpu::headless(40000, 4)` and a
  resize past `max_texture_dimension_2d` panicked in `create_texture`. A
  new renderer past the limit is now `None` (a window keeps the software
  canvas), and a resize clamps each side to it, drawing nothing beyond;
  `parity.rs`'s `a_target_past_the_texture_limit_is_refused_or_clamped`
  checks both, and that a target *at* the limit is made and draws, on the
  RTX (32,768) and on llvmpipe (16,384).
- **No text-only or shadow-only sweep.** The scene is mixed on purpose;
  attributing the 20× to a stage has not been done.
- **The crossover** is §5b's: 3–5% of the surface. This bullet said it
  was "bounded but not located" after §5b had located it (R9-F12,
  corrected by M55/T55.8), so it now points there instead of restating.
- **Multi-window was software-only** while `Pane` owned a `Surface` and
  a `Canvas` directly. M89/T89.1 deleted it: each window's `WindowSlot`
  holds a `Box<dyn Backend>`, so a second window is a second GPU context
  — 174 MB, a decision rather than a detail, which M89b
  (`docs/plan-windows.md`) prices against a shared device.
- **Nothing is threaded.** Raster is still on the UI thread; `draw`
  returns once the work is queued, but nothing overlaps frame N's layout
  with frame N−1's raster.
