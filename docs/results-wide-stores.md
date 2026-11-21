# Writing pixels four at a time instead of one

**Measured 2026-09-09.** Reference machine: i9-13900KF, governor
`powersave`. `benches --bin stores` for the microbenchmarks,
`just profile` for the frame. M17/T17.0.

## What was wrong

Every opaque write path in the software canvas was spelled

```rust
for px in dst.chunks_exact_mut(4) {
    px.copy_from_slice(&[c.0, c.1, c.2, c.3]);
}
```

— a four-byte store per pixel. `Canvas::clear`, `Canvas::span` (the
opaque fast path behind every rect and every straight row of every
rounded rect) and `clear_within` all used it, and `blit_0rgb` did the
matching thing on the way out: three shifts and two ors per pixel to
pack RGBA into `0RGB`.

Compiled into the library, the clear ran at **0.896 ms** for a 1080p
surface against **0.159 ms** for a `u32` fill of the same bytes — 5.6×.

**It is not the loop's shape.** The identical loop written inline in a
test crate vectorises fine and hits 0.159. What differs is surviving a
crate boundary with no LTO, which is why the fix is a wide *pattern* the
optimiser will widen either way rather than an `#[inline]`.

**And the first version of this measurement was wrong**, which is worth
recording because it nearly became the headline. It filled with a
constant colour and never read the result, so LLVM deleted the loop and
reported 0.000 ms — an 89 000× speed-up that did not exist. The second
version compared an opaque-coloured `Canvas::clear` against an
inline loop whose colour was a *constant*, so the optimiser could fold
four known bytes into a wide store on one side and not the other. Only
the third — both sides opaque, in one binary — was a comparison.

## What it is now

| path | 1080p | floor | vs floor |
|---|---:|---:|---:|
| `clear` | 0.257 ms | 0.160 (`fill`) | 1.61× |
| `blit_0rgb` | 0.570 ms | 0.150 (`copy`) | 3.81× |
| `clear` at 4K | 0.694 ms | 0.691 | **1.00×** |
| `blit_0rgb` at 4K | 2.672 ms | 0.546 | 4.89× |

`clear` now reaches the memset floor exactly at 4K. `blit_0rgb` did
**not** benefit much — 0.606 → 0.570 ms, 1.06× — and remains 3.8–4.9×
off a plain copy. Reading four pixels at a time and packing with
`from_le_bytes` was not enough for the optimiser to emit a shuffle. That
is the honest partial result and it is T17.1's target, not T17.0's
achievement.

## What it is worth on a real frame

The tally, `just profile`, before and after:

| stage | before | after | |
|---|---:|---:|---|
| `clear` | 96 µs | **10 µs** | 9.6× |
| `render(all)` | 482 µs | **346 µs** | 1.39× |
| `blit rgba->0rgb` | 76 µs | **57 µs** | 1.33× |
| **full redraw** | **654 µs** | **413 µs** | **1.58×** |
| `clear_within` | 4 µs | 0 µs | |
| `render_within` | 18 µs | 12 µs | 1.5× |
| `blit_within` | 6 µs | 7 µs | noise |
| **damaged frame** | **28 µs** | **19 µs** | **1.47×** |

`render(all)` improved without anything in the rasteriser changing:
`span` is the workhorse behind every opaque fill and every straight row
of a rounded rect, and it now writes wide.

**No `unsafe`, no dependency, no nightly, and it holds at both `no_std`
tiers** — which is the whole reason this came before the SIMD work. It
needed neither a gate exemption nor a feature.

## Why it is trusted

`crates/fulgurite-shell/tests/wide_stores.rs` writes out the loops
that were replaced and compares against them exhaustively — every
remainder shape (`w % 4` over 0..3), every start and end offset within a
row for the partial-span case, and one whole rasterised frame at
203×97, deliberately not a multiple of four.

Per `AGENT.md`'s rule, both faults were injected and both were caught:

| injection | result |
|---|---|
| drop the remainder loop in `fill_px` | 3 of 4 tests fail; `clear differs at 1x1 (w%4 = 1)` |
| swap two bytes in the blit pack | 2 of 4 fail; `blit differs at 440x1` |

In each case the tests that *should not* care stayed green — the
remainder fault left the blit test passing, and the pack fault left both
fill tests passing — which is what says they are testing different
things rather than all failing together.

## The arm, with its spread — M92/T92.41 (2026-11-19)

Every figure above is one run. T92.41 moves the canvas's scalar kernels
into the core, and its kill rule is read on this arm, so the arm is
recorded first, eight runs, at `e8ff8a51`, the commit before the move:
`benches --bin stores` (release, minimum of 300 a run) and the tally's
per-stage profile (`just profile`: the dev profile, where the shell is
built at opt-level 3; median of 50 a run). Median, then the minimum and
maximum of the eight.

| row | median | min | max |
|---|---:|---:|---:|
| `clear`, 1080p | 0.155 ms | 0.153 | 0.158 |
| `blit_0rgb`, 1080p | 0.550 ms | 0.547 | 0.567 |
| `clear`, 4K | 0.719 ms | 0.714 | 0.748 |
| `blit_0rgb`, 4K | 2.807 ms | 2.783 | 2.981 |
| profile `clear` | 10.5 µs | 10 | 13 |
| profile `render(all)` | 281 µs | 274 | 302 |
| profile `blit rgba->0rgb` | 62 µs | 61 | 123 |
| profile `render_within` | 9 µs | 9 | 17 |
| profile `blit_within` | 2 µs | 2 | 5 |

**Taken on a loaded machine**, and marked so: `just bench-lock` printed
`LOADED (load1 before 25.13, after 26.28; bound 8)` after a twenty-minute
wait for a one-minute load under 1.0 that never came (other people's
containers hold the machine). The minima are the figures to compare
with: a minimum of 300 is what the code can do, and a maximum under load
is what the machine was doing. The profile prints whole microseconds,
so its last three rows resolve nothing finer than a unit.

### The kernels, shared: the kill did not fire

T92.41's kill: with the scalar kernels in the core (`fulgurite::raster`)
and the canvas calling them, any row's median above the parent's
maximum, and the kernels are transcribed for the device instead of
shared. Eight interleaved runs a side, parent first in each pair, twice,
under the bench lock, both LOADED (load 24 to 52, then about 30):

| row | parent, run 1 | candidate, run 1 | parent, run 2 | candidate, run 2 |
|---|---|---|---|---|
| `clear`, 1080p (ms) | 0.173 [0.153, 0.333] | 0.168 [0.152, 0.312] | 0.156 [0.154, 0.260] | 0.156 [0.155, 0.161] |
| `blit_0rgb`, 1080p | 1.010 [0.548, 2.041] | 0.575 [0.548, 1.720] | 0.558 [0.550, 0.594] | 0.558 [0.551, 0.573] |
| `clear`, 4K | 1.134 [0.719, 3.875] | 0.882 [0.713, 1.222] | 0.772 [0.718, 1.309] | 0.762 [0.722, 1.033] |
| `blit_0rgb`, 4K | 3.106 [2.787, 5.882] | 3.078 [2.804, 5.328] | 2.949 [2.790, 3.190] | 2.911 [2.801, 3.300] |
| profile `render(all)` (µs) | 414.5 [276, 483] | 366.5 [275, 653] | 288.5 [280, 477] | 284.5 [275, 491] |
| profile `blit rgba->0rgb` | 70.5 [62, 117] | 113.5 [61, 148] | 83.5 [60, 121] | 62.5 [61, 113] |
| profile `render_within` | 11 [9, 16] | 16 [9, 21] | 9.5 [9, 18] | 16 [10, 18] |
| profile `blit_within` | 3 [2, 5] | 5 [3, 7] | 3 [2, 5] | 5 [2, 5] |

**No candidate median is above its parent's maximum, so the kernels are
shared.** The table is not strong evidence by itself: under that load a
row's spread is wider than any effect it could show. Two things are.

- **The minima agree.** Every row's best run is within one unit of the
  print's last digit on both sides, and a minimum is what the code can
  do.
- **The code is the same code.** No `fulgurite::raster` function is out
  of line in the candidate (0 symbols), and the canvas's 33 functions
  are 60,764 B in the parent and 60,803 B in the candidate. Three
  differ: `Surface::render` by 3 B, `Canvas::render_impl` by 16 and
  `Surface::blit_glyph` by 20.

`render_within` and `blit_within` read a higher candidate median in
both runs (16 against about 10, and 5 against 3), which is the shape a
real regression has. It is the machine: both sides show the same two
values, about 9 and about 16, and which one a run gets is which core it
landed on. With both sides pinned to one core (`taskset`, twelve runs a
side, interleaved) `render_within` is 9.5 [9, 22] for the parent and
10 [9, 17] for the candidate, and `blit_within` 2 [2, 7] and 3 [2, 5],
at a resolution of one microsecond.

### Taken again, less loaded (R-g-close-43, 2026-11-20)

The same arm, the same two commits (parent `087cb81b`, candidate
`c50c841e`, each built in its own worktree), eight interleaved pairs,
parent first, under `just bench-lock`, three times. Run A was taken at
03:23 at a one-minute load of 0.96 to 0.98 (printed at its start and end
only). The machine did not fall under 1.0 again in two twenty-minute
waits that evening (another project was building), so runs B and C were
taken anyway, with the load printed before every run: 3.44 to 4.38, and
1.95 to 2.36. Median [min, max] of eight; stores in ms, profile in µs.

| row | A parent | A candidate | B parent | B candidate | C parent | C candidate |
|---|---|---|---|---|---|---|
| `clear`, 1080p | 0.150 [0.144, 0.154] | 0.152 [0.146, 0.160] | 0.151 [0.143, 0.157] | 0.151 [0.142, 0.159] | 0.150 [0.143, 0.154] | 0.146 [0.143, 0.154] |
| `blit_0rgb`, 1080p | 0.520 [0.519, 0.550] | 0.521 [0.520, 0.549] | 0.521 [0.520, 0.549] | 0.521 [0.520, 0.549] | 0.522 [0.521, 0.547] | 0.521 [0.520, 0.547] |
| `clear`, 4K | 0.684 [0.668, 0.693] | 0.691 [0.677, 0.703] | 0.699 [0.675, 0.840] | 0.702 [0.675, 0.788] | 0.700 [0.663, 0.722] | 0.694 [0.669, 0.702] |
| `blit_0rgb`, 4K | 2.710 [2.697, 2.732] | 2.708 [2.703, 2.725] | 2.708 [2.701, 2.719] | 2.714 [2.704, 2.816] | 2.707 [2.697, 2.718] | 2.712 [2.703, 2.714] |
| profile `clear` | 9 [9, 9] | **9.5** [9, 12] | 10 [9, 10] | 10 [9, 11] | 10 [9, 10] | 10 [9, 11] |
| profile `render(all)` | 268 [255, 280] | 265.5 [256, 278] | 271.5 [268, 281] | 279 [268, 284] | 266.5 [255, 273] | 272 [263, 281] |
| profile `blit rgba->0rgb` | 57 [57, 62] | 57.5 [57, 61] | 60 [57, 91] | 60 [57, 61] | 57 [57, 61] | 60 [57, 61] |
| profile `render_within` | 9 [9, 10] | 9 [9, 10] | 9 [9, 10] | 9 [9, 10] | 9 [9, 9] | 9 [9, 10] |
| profile `blit_within` | 2 [2, 3] | 2 [2, 3] | 2 [2, 3] | 2 [2, 2] | 2 [2, 3] | 2 [2, 3] |

**By the kill's letter, run A fires on one row**: the profile's `clear`,
a candidate median of 9.5 µs over a parent whose eight runs all read 9.
Runs B and C fire on none. What that row is:

- **Its code did not change.** `Canvas::clear` is not one of the moved
  kernels, and its machine code is the same in both binaries: 0x11e
  bytes, the same instructions with addresses masked (one hash), placed
  16 bytes further on in the candidate. The other rows the candidate's
  code does touch (`render(all)`, the blits) are inside in all three
  runs, and the two `clear` rows of the stores bench, which time the same
  function to a thousandth of a millisecond, are inside in all three.
- **9.5 is four runs of 9, three of 10 and one of 12** (9, 10, 10, 12,
  9, 9, 10, 9), at a print resolution of one
  microsecond, against a parent that happened to read 9 eight times; B
  and C read 10 [9, 10] for the same parent.

So the reading is one unit of the print on a function the move left
byte-identical, and the fallback (kernels transcribed, not shared) would
not change that function at all. **T92.41's fallback is not applied
here; R-g-close-43 is reported to the coordinator with this table**, as
the brief asks of a kill that fires, and stays open until it is ruled on.
The quiet re-timing the finding asked for was not available after run A.

**Ruled 2026-11-20 by the M92 coordinator: not a firing.** The kill
exists to catch a cost the kernel move adds. A row whose function has
byte-identical machine code in both binaries cannot carry that cost, so
a one-unit difference on it is a fact about the arm (code placement and
the print's resolution), the shape M26's Phase D recorded when two call
sites of one quantity read 20x apart. Every row whose code the move did
change is inside its parent's spread in all three runs. T92.41 stands
as built, and R-g-close-43 closes as `measured`.

## Blending by rows — M92/T92.64 and T92.65 (2026-11-21)

The arm is `benches --bin raster_rows`: one scene per row at 1920x1080,
rendered whole onto a cleared canvas with the pinned face (DejaVu Sans)
and a 1920x1080 opaque image in the store, the render timed without the
clear, the minimum of 50 a run. Eight interleaved runs a side under
`just bench-lock`; median [min, max] of the eight, in µs.

### The baseline, and the arm moving under its own injection

At the arm's commit, against the same code with `Surface::blend` made to
compute every channel twice (the second result `black_box`ed). Taken
**loaded**: the one-minute load was 5.1 to 7.8 throughout (no quiet
window came; the bench lock's own bound, 8, was not crossed).

| row | arm | `blend` twice |
|---|---|---|
| `rect a255` | 155.4 [153.2, 276.2] | 155.0 [146.4, 155.6] |
| `rect a128` | 4791.8 [4625.9, 5060.6] | 7475.9 [7109.9, 7493.0] |
| `text` | 637.5 [607.0, 653.0] | 1032.5 [979.9, 1038.3] |
| `image 1:1` | 8202.5 [7964.0, 8888.4] | 12352.0 [12050.3, 12678.5] |
| `image tint` | 8269.6 [7980.5, 8458.3] | 12263.8 [12075.3, 12767.5] |
| `gradient` | 19888.7 [19364.8, 20408.5] | 20720.5 [20325.3, 21410.6] |
| `gradient a160` | 19832.7 [19373.6, 20863.9] | 20888.3 [20267.3, 21391.1] |
| `path` | 2295.6 [2212.1, 2362.4] | 3690.8 [3576.6, 3801.8] |
| `stroke` | 2532.1 [2457.2, 2643.4] | 2767.7 [2647.0, 2771.3] |
| `rounded` | 172.9 [159.2, 176.5] | 192.1 [178.1, 194.1] |

Every row that blends moves out of its own spread; `rect a255`, the wide
store, does not, and is the row the others are read against. A
half-alpha full-window fill is **30.9x** the opaque one, an unscaled
opaque image 52.9x, and a vertical two-stop gradient 128x. `gradient`
barely moves under the injection: its cost is the per-pixel sample, not
the blend. `stroke` (R-g-raster-7) is 14.6x `rounded` for a ring that
inks about a twentieth of the box's pixels.

### The row kernels, and two kinds the kill kept per-pixel

Parent (the arm's commit) against the row kernels, eight interleaved
pairs under the bench lock, **loaded** (load1 7.75 at the start, 4.63 at
the end). T92.64's kill, per command kind: the kind ships only if the
candidate's eight runs lie wholly under the parent's (its maximum under
the parent's minimum).

| row | parent | row kernels | | verdict |
|---|---|---|---:|---|
| `rect a128` | 4705.1 [4683.3, 4869.6] | 2078.6 [2078.4, 2188.1] | 2.26x | ships |
| `image 1:1` | 7995.4 [7960.0, 8027.7] | 2478.5 [2464.9, 2555.9] | 3.23x | ships |
| `image tint` | 7976.0 [7958.5, 8006.6] | 4814.6 [4795.5, 5035.4] | 1.66x | ships |
| `gradient` | 19373.7 [19355.7, 19635.9] | 1982.7 [1979.9, 2049.4] | 9.77x | ships |
| `gradient a160` | 19411.2 [19356.9, 19462.3] | 3933.7 [3918.5, 3962.9] | 4.93x | ships |
| `text` | 611.1 [606.4, 642.1] | 588.7 [583.5, 623.2] | 1.04x | **kill fires** |
| `path` | 2232.4 [2221.5, 2315.5] | 2175.9 [2171.3, 2288.6] | 1.03x | **kill fires** |
| `rect a255` | 154.9 [153.4, 160.9] | 154.2 [152.9, 158.0] | | untouched |
| `stroke`, `rounded` | 2531.4, 160.7 | 2437.1, 163.6 | | untouched |

The two that fired were re-read once, as a kill under load must be (8
pairs each, load1 3.9): `text` 640.0 [605.5, 643.5] against 615.2
[584.5, 617.2], `path` 2310.5 [2215.4, 2321.5] against 2204.1 [2173.5,
2288.0]. Both fire again, so the glyph and path-mask row kernels were
reverted and both kinds keep the per-pixel `blend_cov`: what a glyph or
a path costs is not its blend. A glyph is about ten pixels wide, so its
row is mostly the per-glyph work around it (the placement, the clip, the
cache lookup); a path's is the mask `rasterize_path` builds.

The shipped kernels, each byte-identical to `Surface::blend`:

- **The translucent span** (`blend_run`): one row slice, `src * a`
  taken once, `chunks_exact_mut(4)`. The same expression as
  `raster::blend8`. Two variants that tried to widen it — sixteen
  bytes against a four-pixel pattern, in `u32` and in `u16` with an
  exact shift-and-add `/ 255` — compiled to scalar code on the default
  x86-64 target and read 2163 to 2189 µs, no faster; not kept.
- **The image**: a texel row sliced once per row, the tint skipped when
  it is white (`m(a, 255)` is `a`), and an opaque texel stored, not
  blended (`blend8` at 255 is `src`). The column map is still computed
  per pixel, so `image 1:1` stays 16x the opaque store.
- **The gradient**: the stop sample is memoised on the parameter's bits.
  A vertical gradient's row has one `t` (a handful, since `cos(π/2)` is
  not 0), so the 2 Mpx of `Stops::sample` become about one a row.

`tests/blend_rows.rs` renders every case both ways (`Canvas::per_pixel`,
test-only): the arm's scenes, a translucent gradient, a tinted scaled
image and a stroked path at scales 1 and 1.5, whole and in three damage
strips, and seven command kinds at alpha 0, 1, 128, 254 and 255, widths
0 to 9, across every canvas edge, under a cutting clip and a cutting
damage rect, on a ground whose alpha byte varies: `cases 5048, rows
through the row kernels [2537, 4607, 5114] [span, image, gradient],
differing bytes 0 (bound 0)`, and under `threads` 2 scenes banded. Each
injection is red by name: the span ending one pixel short (8,396 bytes),
its rounding changed to nearest (116,128), the gradient's memo never
refreshed (418,367), every opaque tint taken as white (2,605), and the
alpha-0 skip removed (14,159).

The frame arm (K3, `fulgurite-frame`, eight pairs, the same load) moves
on no row: `+paint` 38.0 [37.8, 38.9] against 38.1, `+render (damage)`
72.3 [72.0, 72.6] against 72.2, `ALL rows: +paint` 1246.6 [1241.3,
1295.3] against 1248.5. Its tree draws no translucent fill, image or
gradient.

## The smaller costs — M92/T92.65 (2026-11-21)

Each row's ceiling first, as T92.63's are: what removing the cost could
save at most, on an arm that can show it.

**The frame arm** (K3, `fulgurite-frame`), the three rows' code against
T92.64's, eight pairs, loaded (load1 17 to 20): `layout` read 18.6
against a parent maximum of 18.2, on code the task does not touch (the
canvas is not in it). Re-read once at load1 8.5: 18.2 [17.7, 18.7]
against 18.0 [17.5, 18.3], and no row's median is above its parent's
maximum (`+render (damage)` 70.7 against [68.8, 72.6]). Not a firing.

### A registered image store kept every frame on one thread (R-g-raster-2)

`render_banded` declined whenever a store was registered, and
`Canvas::bands_for_list` did not ask, so it answered the worker count for
a frame the splitter then drew on one thread. The arm is `raster_rows`
built `--features threads`: `cards` (120 cards, no image) on the canvas
holding the image store, and `cards, no store` on one without. Eight
interleaved pairs under the bench lock, load1 5.1 to 5.5, median [min,
max] in µs:

| row | parent | list decides |
|---|---|---|
| `cards` | 4465.0 [4452.2, 4698.3] | 1081.1 [985.0, 1267.5] |
| `cards, no store` | 1193.5 [919.1, 1289.8] | 1188.1 [930.4, 1318.7] |

The ceiling is the second row: 4.47 ms on one thread against 1.19
banded. The fix is the review's first: the list decides (`unbandable`, a
glass or an image command), and `bands_for_list` asks the same
predicate. A frame that draws an image still renders on one thread; the
review's "better" fix, resolving images on the frame thread so their
frames band too, is not built. `tests/banded.rs`'s
`a_store_with_no_image_drawn_still_bands` counts the strips the workers
drew (`band_strips_drawn`, test-only): red at the parent,
"bands_for_list 8, strips drawn by workers 0"; green, 32 strips, and a
list that draws an image reads 1 band and 0 strips. With
`bands_for_list` asking only for glass (injection) the second half is
red: "bands_for_list would band a list that draws an image". The frame
arm is unaffected by construction: the splitter is compiled only with
`threads`, which K3's arm is built without.

### Overdraw: no rect covers a whole region (R-g-raster-6, measured)

`examples/showcase --overdraw N` (with `--features raster-counters`
for the counts) renders entry N's full redraw headlessly and prints the
pixels the canvas wrote, every store and blend counted once by the
test-only `pixels_written`, against the pixels the frame damaged. Over
seventeen entries (every third of 0 to 50) it is **2.96x to 3.00x**:
2,548,861 written for 851,200 damaged on entry 0, the clear included.
With the opaque store left uncounted (injection) the same frame reads
0.06x, so the count is the stores'.

The review's fix starts the walk at the last opaque rect that covers the
whole region at clip depth 0 and drops the clear under it. **No frame
has one**: on all 53 entries probed the last such rect is `None`, since
the chrome is a sidebar, a header and a canvas card, each covering part
of the window, over a page that is the clear itself. So the fix's
ceiling is 0 pixels and the row closes `measured`. What the 2x past the
clear is made of is cards over the page and text over cards, which a
per-region occlusion pass would have to find; that is a larger design
than this row and was not built. The clear alone is about 60 µs of a
530 to 620 µs full redraw on this window (1120x760, loaded, load1 8),
and is not removable without a cover.

### The border ring (R-g-raster-7)

`raster_rows`'s `stroke` row (40 borders, 1000x40, radius 8, width 1)
against `rounded` (the same boxes filled): eight interleaved pairs,
**loaded** (load1 8.9), median [min, max] in µs.

| row | parent | flat runs |
|---|---|---|
| `stroke` | 2543.2 [2416.9, 2544.3] | 123.8 [117.5, 123.9] |
| `rounded` | 165.7 [163.4, 170.1] | 163.9 [152.0, 170.0] |

The ceiling was the whole gap: a ring inking a twentieth of the box cost
15x the box filled, because its top and bottom bands, `bw + rad_i` rows
each, ran two square roots per pixel through a `&mut dyn Iterator`. A
corner row is now its two corner column ranges through the distance
field and one span between them (`flat_run`): where `qx ≤ min(0, qy)`,
`raster::sd_round_box` reads the same value at every column to the bit,
so the run's coverage is computed once. 20.5x, and the ring is now
cheaper than the fill it borders. Bytes: `tests/blend_rows.rs` draws two
border kinds through the per-pixel loop and the flat runs (6,488 cases,
0 differing), and the device canvas's `tests/parity.rs` holds it at 0 px.
Widening the run by one column (injection) is red in both: 1,871 bytes,
"Stroked alpha 1 width 7", and "curved commands ... 8 px differ from the
desktop canvas (bound 0)". **`tests/border_pixels.rs` stayed green under
it**: it holds the double-blend and half-coverage cases it was written
for, not every byte, so the byte gate for the ring is `blend_rows.rs`.

### The blur's passes (R-g-raster-9)

`benches --bin glass-cost`, the panel's cost at each requested sigma,
eight interleaved pairs under the bench lock (load1 2.4 at the start,
10.1 at the end: **loaded** by the end), median [min, max] in ms. The
ceiling is the same binary with the box passes skipped (four pairs):
what the passes cost at most.

| σ | parent | passes skipped | row-major, reciprocal |
|---|---|---|---|
| 2 | 12.5 [12.2, 13.3] | 6.1 [5.9, 8.1] | 9.0 [9.0, 9.4] |
| 4 | 12.7 [12.7, 13.4] | 5.9 [5.9, 7.7] | 9.3 [9.2, 9.7] |
| 6 | 8.9 [8.7, 9.4] | 7.1 [7.1, 8.6] | 8.1 [7.9, 8.3] |
| 8 | 8.9 [8.8, 9.3] | 7.2 [7.1, 8.6] | 8.1 [8.0, 8.2] |
| 12 to 32 | 7.1 to 7.5 | 6.9 to 8.1 | 7.1 to 7.4 |

At σ 2 and 4 (`k` 1, every pass at full resolution) the passes were
about 6.6 ms of the panel's 12.5; the rewrite takes 3.5 of it, 1.39x on
the panel. Above σ 5 the downsample has already made the passes small,
and the rows sit inside their spread. Two changes, both exact:
`box_cols` walks rows with a running sum per column (the glass
scratch's accumulator, free once the capture is reduced), and
`box_rows` sweeps the three channels together; both divide by a
reciprocal, `(s · ⌈2³²/n⌉) >> 32`, which equals `s / n` for every sum a
pass can hold. `box_cols_match_the_column_walk` holds both passes to
the old walks over 252 windows and sizes, and
`the_reciprocal_divides_exactly` checks 33,489,152 quotients; a
floored reciprocal (injection) is red at "3 / 3", and a column sum that
drops its oldest row one row late at "box_cols differs at 1x9".

## What remains

- **`blit_0rgb` is still 3.8–4.9× off a copy.** A byte shuffle is
  exactly what SIMD is for, and this is the clearest candidate after the
  blend loop.
- **`Surface::blend`** — `(src·a + dst·inv)/255` per channel, one pixel
  at a time — is what glyphs, path masks, corners, lines and borders
  still blend through. The translucent span, the image and the gradient
  left it in M92/T92.64 ("Blending by rows" above); the glyph and the
  path-mask row kernels were measured and not kept.
- **`clear` at 1080p is 1.61× off its floor** while at 4K it is 1.00×.
  Not chased; the absolute is 0.1 ms and the 4K case says the code is
  right.
