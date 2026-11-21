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

## What remains

- **`blit_0rgb` is still 3.8–4.9× off a copy.** A byte shuffle is
  exactly what SIMD is for, and this is the clearest candidate after the
  blend loop.
- **`Canvas::blend`** — `(src·a + dst·inv)/255` per channel, one pixel
  at a time — is untouched and is most of what is left in
  `render(all)`. T17.1.
- **`clear` at 1080p is 1.61× off its floor** while at 4K it is 1.00×.
  Not chased; the absolute is 0.1 ms and the 4K case says the code is
  right.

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
