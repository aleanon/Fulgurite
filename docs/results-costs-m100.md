# Costs with kill rules — M100 (T100.10, …)

> **Each kill rule's arm and bound was committed before its fix was
> built**, from `docs/plan-review-fixes-fc924cb5.md` §2 and the findings
> in `docs/results-review-fc924cb5.md` (R9). The verdict is appended under
> each, with its figures.
>
> Timed on the **thread's CPU clock**, eight invocations a side,
> interleaved one at a time base / control / fix, judged against **the
> larger of the base's spread and a placement control's**, the control
> being the base rebuilt with an inert change beside the code under test
> (a never-taken panic, checked to survive the linker). A faster median is
> not a firing. A time is a measurement recorded here, never a gate in
> `just ci`.

## K100.10 — a closed deep clip scope restores its parent's clip (R-o-critic-1)

**The cost.** `ClipStack::pop_in` closes a scope on every list-driven
pass (the canvas raster, its text pass `prepare`, a `Band` rendering a
list). When a folded scope closes with others still folded it re-derives
the fold, from the fold kept before the latest folded push when that is
the scope closing, and otherwise by walking the list back from the pop.

**Arm.** `benches --bin raster_rows clip` (committed first, `8991e3f5`):
nine nested clips around 64 small rects; sixteen; and twelve deep holding
N = 1, 10, 100 and 1,000 closed sibling scopes, each clipping an 8x8
fill.

**Bounds.** The nine-deep row inside the larger spread; the sixteen-deep
row at most 1.10x the base; the sibling rows' time per sibling at
N = 1,000 at most 2x its value at N = 10. *If it fires:* the walk
remembers a fold so each closed sibling is passed once; if that fires
too, the list paths take the streaming answer.

**Verdict, first build (the walk alone): fired.** Per sibling, 72.5 ns at
N = 10 and 477.7 ns at N = 1,000, 6.6x: every sibling's pop walked back
past every earlier one (medians of eight: 725.0 and 477,721.5 ns a
render).

**Verdict, the shipped build (the fold kept before the latest folded
push, the kill rule's written response): holds.** Base `8991e3f5`,
control the base with a never-taken panic in `ClipStack::pop` (present in
the binary), fix the working tree of the fix commit. Medians of eight, ns
a render, [min..max]:

| row | base | control | fix | verdict |
|---|---|---|---|---|
| clip 9 deep | 3,223.2 [3,099.1..4,938.1] | 3,200.5 [2,969.4..4,951.0] | 3,276.2 | inside both spreads |
| clip 16 deep | 3,309.5 [3,190.8..6,295.6] | 3,150.8 [2,855.9..4,090.5] | 3,238.7 | 0.98x the base (bound 1.10x) |
| 12 deep, 1 closed | 109.3 | 107.6 | 176.7 | — |
| 12 deep, 10 closed | 280.1 | 278.6 | 666.7 | 66.7 ns a sibling |
| 12 deep, 100 closed | 1,974.8 | 1,977.4 | 5,636.2 | 56.4 ns a sibling |
| 12 deep, 1,000 closed | 18,937.6 | 18,980.2 | 54,997.6 | 55.0 ns a sibling: 0.82x N = 10 (bound 2x) |

The sibling rows are slower than the base because **the base drew
nothing for them**: past the slots every sibling after the first was
clipped to the first's fold (R-o-critic-1). The rows' ink checksums
differ at every N on the fix and are one value at every N on the base,
which is the defect; the time is the 64 px each sibling now inks.

**Firmware (K4):** `just firmware-delta` +0 on `firmware_interactive`
(bound 550) and every firmware but `firmware_partial`, +40 B of `.text`
(the push recording the kept fold; it paints through a streaming
`Band`). **Stack:** `just stack` green; the band walk 3,712 -> 3,736 B and
1,288 -> 1,312 B (the kept fold's 24 B in each `ClipStack`), budget 4,096.

## K100.22 — the GPU blur's work is bounded by its capture (R-o-gpu-1)

**The cost.** A glass blur's six passes each ran the blur's whole window
per pixel, and the window search that picks them (`software::full_res_windows`,
run on the CPU inside `collect`) ran to the blur's own widest window: at
σ 1e6 it evaluated **8,140,527** `(p, q)` pairs (R9 timed it at 15 ms; at
σ 1e9, 13.8 s) for windows of about 940,000 taps a side over a 320 px
capture, every tap past the capture skipped by the shader.

**The fix.** The search stops at `2 * side + 5` widths, `side` the
surface's largest side, and a blur whose three equal passes would each be
wider than that answers windows covering the surface without searching;
`collect` clamps each window to its capture's extent less one along its
direction. **The gates** (counts): `glass_blur.rs` holds the pairs at σ 1e6
and 1e9 on a 1,920 px side to `3 * (2 * side + 5)` (11,535; both read 0),
and the bounded windows to the open ones under every clamp a capture on
that side can apply (278,632 cases, 0 differ); `glass_parity.rs` holds
every blur pass's reach under its capture's extent (σ 1e6 at the base:
939,987 taps over 320 px; now 319, which still covers it, asserted), and
`parity.rs`'s odd-value sweep runs `Glass.material.blur = 1e9` again
(125 cases, 0 apart; the sweep finishes in 1.2 s).

**Arms.** *GPU:* `crates/fulgurite-wgpu/examples/glass_cost.rs` (M22's
arm: a `Material::LIQUID` panel at 400×200 in 720p and full screen at 1080p
and 4K, the GPU's frame with the device waited for, best of 20, ms) and
`examples/gpu_costs.rs glass` (a 1080p frame of one 800×500 FROSTED panel
at four blurs, its draw to the submit on the thread's CPU clock, µs), on
the RTX 4070 (driver 580.196.07). *CPU:* `benches --bin costs-m98c glass`
(the search alone, ns a call, thread CPU clock); `benches --bin glass-cost`
has no window-search half (plan §7). *Bound:* each inside the larger of the
base's and a placement control's spread. Base `42480f3f`; control the base
with a never-taken panic in `full_res_windows` and one in `collect`'s blur
branch (both present in the binaries); fix the working tree of the fix
commit. Eight invocations a side, interleaved base / control / fix;
min / median / max:

| row | base | control | fix | verdict |
|---|---|---|---|---|
| `gpu_costs` FROSTED ×1 (µs) | 6.18 / 6.51 / 9.46 | 6.13 / 6.39 / 6.89 | 6.31 / **6.42** / 8.18 | inside |
| `gpu_costs` FROSTED ×2 (µs) | 6.13 / 6.40 / 8.30 | 6.10 / 6.31 / 8.27 | 6.19 / **6.87** / 8.40 | inside |
| `gpu_costs` FROSTED ×3 (µs) | 6.45 / 7.99 / 12.82 | 7.06 / 10.51 / 18.23 | 8.39 / **10.64** / 25.94 | inside |
| `gpu_costs` σ 40 (µs) | 6.85 / 9.15 / 11.55 | 8.49 / 10.89 / 16.03 | 9.24 / **11.67** / 16.10 | inside |
| `glass_cost` 400×200 @720p (ms) | 0.05 / 0.05 / 0.05 | 0.05 / 0.05 / 0.05 | 0.04 / **0.05** / 0.05 | inside |
| `glass_cost` full screen @1080p (ms) | 0.36 / 0.40 / 0.41 | 0.40 / 0.41 / 0.41 | 0.37 / **0.41** / 0.41 | inside |
| `glass_cost` full screen @4K (ms) | 1.47 / 1.51 / 1.53 | 1.49 / 1.51 / 1.52 | 1.49 / **1.51** / 1.54 | inside |
| search FROSTED ×1 (ns) | 257.6 / 260.7 / 379.5 | 259.3 / 320.7 / 381.7 | 259.7 / **262.8** / 405.6 | inside |
| search FROSTED ×2 (ns) | 446.5 / 451.1 / 554.9 | 450.8 / 451.8 / 463.6 | 451.1 / **451.9** / 459.3 | inside |
| search FROSTED ×3 (ns) | 619.8 / 622.4 / 623.2 | 620.0 / 621.7 / 622.7 | 618.5 / **622.5** / 623.8 | inside |
| search σ 40 (ns) | 662.6 / 663.0 / 664.0 | 662.2 / 663.1 / 671.3 | 659.7 / **664.0** / 665.0 | inside |

**Verdict: holds.** Every fix median is inside the larger spread; the
`gpu_costs` rows' medians move by more than the search rows' because the
draw to the submit is microseconds of wgpu's own work, whose spread the
base and the control share. `fulgurite-wgpu` and `full_res_windows` are
linked by no firmware, so K4 does not apply.

## K100.23 — a glyph past the atlas's limit is drawn in tiles (R-o-gpu-2)

**The cost.** Every glyph now asks `Atlas::never_fits` of its placed size
before its atlas lookup, and every atlas insert answers `Insert` (placed,
full, never fits) where it answered `Option<Slot>`. The tiled draw runs
only for a glyph no atlas the device can make holds.

**Arm.** `examples/gpu_costs.rs instance` (a full 1080p page of 12,601
instances: its draw to the submit, and with the device waited for, each the
median of eight runs of 21 frames) and `runs` (that page unchanged, its
draw to the submit on the thread's CPU clock), on the RTX 4070. *Bound:*
inside the larger of the base's and a placement control's spread. Base
`7fe9563e` (the T100.22 build), control the base with a never-taken panic
before the glyph lookup in `Gpu::glyphs` (present in the binary), fix the
working tree of the fix commit; eight invocations a side, interleaved; min
/ median / max:

| row | base | control | fix | verdict |
|---|---|---|---|---|
| `instance` draw to the submit (ms) | 0.465 / 0.468 / 0.475 | 0.462 / 0.465 / 0.478 | 0.421 / **0.422** / 0.431 | below |
| `instance` with the wait (ms) | 0.559 / 0.560 / 0.570 | 0.554 / 0.558 / 0.574 | 0.513 / **0.516** / 0.532 | below |
| `runs` steady page, CPU clock (ms) | 0.419 / 0.420 / 0.425 | 0.418 / 0.421 / 0.424 | 0.383 / **0.388** / 0.617 | below |

**Verdict: holds.** Every fix median is below both spreads; a faster
median is not a firing, and none of the change is on a path that should
make the page faster, so the 9% is read as placement the control did not
reproduce, not as a saving. No firmware links `fulgurite-wgpu`.

## K100.24 — a short coverage slice draws what it has (R-o-gpu-3)

**The cost.** The canvas's `blit_glyph` runs for every glyph drawn from
the glyph cache; the GPU's texture upload runs once per glyph rasterised;
the device's `Band` is unchanged (it already read the slice through
`get(..).unwrap_or(0)`).

**Arm.** `benches --bin raster_rows glyphs` (committed first, `ebf48710`):
the `text` row's 46-line 16 px paragraph and twelve lines at 64 px on a
1920×1080 canvas, the glyph cache warm, ns a render on the thread's CPU
clock (median of the bench's blocks), each with its ink checksum (equal
on every side). **And K4**: `just firmware-delta`. Base `ebf48710`;
control 1 the base with a never-taken panic at the head of `blit_glyph`,
control 2 the base with one in `draw_uncached` (both present in their
binaries); eight invocations a side, interleaved; min / median / max.

**First build (each row's columns bounded by the slice): fired.**

| row | base | control 1 | fix | |
|---|---|---|---|---|
| glyph blit 16 px | 648,109 / 649,209 / 653,527 | 644,690 / 653,381 / 662,381 | 690,758 / **692,043** / 697,317 | +6.6%, above both |
| glyph blit 64 px | 491,613 / 494,863 / 498,023 | 462,876 / 464,528 / 469,523 | 533,101 / **534,308** / 545,601 | +8.0%, above both |

**The written response, built: one length check a glyph**, the original
loop when the slice is whole and an out-of-line cold `blit_short` when it
is not.

| row | base | control 1 | control 2 | fix | verdict |
|---|---|---|---|---|---|
| glyph blit 16 px | 648,399 / 651,284 / 654,538 | 649,594 / 653,086 / 662,053 | 648,972 / 651,924 / 655,295 | 648,027 / **649,935** / 655,997 | inside every spread |
| glyph blit 64 px | 489,719 / 492,788 / 495,009 | 462,537 / 464,469 / 466,257 | 500,112 / 502,865 / 516,151 | 509,068 / **510,573** / 511,536 | inside control 2's |

(The 64 px fix column is one run of eight beside base and control 1 and
one beside base and control 2; both readings are 510.6–511.0 µs.)

**Verdict: holds, on the written response.** The 64 px row is the
placement-bound one: two inert changes move it −5.8% and +1.9%, so the
larger spread is a control's, and the fix's +3.4% over the base sits
inside control 2's. **K4:** `just firmware-delta ebf48710` +0 `.text` and
+0 `.rodata` on all seven firmwares (`firmware_interactive` 36,828 B,
bound 550): the device's code is unchanged and the core's change is the
`TextPaint::coverage` rustdoc.

## K100.25 — every atlas judged on whole-surface draws (R-o-gpu-4)

**The cost.** The image atlas's settle now returns before its quiet
tally on a partial draw (one `settle_atlases(whole, side)` for all
three atlases). That is less work a partial draw, never more.

**Arm.** `cargo run --release -p fulgurite-wgpu --example gpu_costs images`
(committed first, `88068d21`), `GPU_COSTS_RUNS=1` so builds interleave:
600², 1100² and 2100² images on a 1920×1080 renderer, 21 whole draws, then
five rounds of 121 partial draws away from the image and one that reaches
it. Uploads and bytes are exact counts. The time is the frame's wall time
with the device waited for (ms, median of the row's frames), **not GPU
timestamps as the plan wrote** (a timestamp query would time the passes,
and the cost R-o-gpu-4 names is the atlas rebuild and upload, which a
wait includes). Base `88068d21`; control the base with a never-taken
panic at the head of `settle_image_atlas`; eight invocations a side,
interleaved; min / median / max; RTX 4070, Vulkan.

| row | base | control | fix | verdict |
|---|---|---|---|---|
| 600² whole | 0.0734 / 0.0738 / 0.0797, 0 up | 0.0733 / 0.0738 / 0.0775, 0 up | 0.0735 / **0.0741** / 0.0745, 0 up | inside |
| 600² partial | 0.0321 / 0.0325 / 0.0429, 0 up | 0.0320 / 0.0325 / 0.0339, 0 up | 0.0321 / **0.0325** / 0.0329, 0 up | inside |
| 1100² whole | 0.0733 / 0.0739 / 0.0742, 0 up | 0.0736 / 0.0741 / 0.0750, 0 up | 0.0733 / **0.0735** / 0.0944, 0 up | inside |
| 1100² partial | 0.0321 / 0.0329 / 0.0370, **5 up** | 0.0322 / 0.0328 / 0.0344, 5 up | 0.0322 / **0.0325** / 0.0506, **0 up** | inside |
| 2100² whole | 0.0746 / 0.0754 / 0.0770, 0 up | 0.0750 / 0.0753 / 0.0756, 0 up | 0.0746 / **0.0751** / 0.0757, 0 up | inside |
| 2100² partial | 0.0323 / 0.0327 / 0.0387, **5 up** | 0.0323 / 0.0326 / 0.0516, 5 up | 0.0321 / **0.0325** / 0.0327, **0 up** | inside |

Bytes: the base's partial rows uploaded 24,200,000 B (1100²) and
88,200,000 B (2100²) a run, the fix's 0; every whole row 0 on both.

**Verdict: holds.** Uploads and bytes are unchanged on the whole rows
(exact) and lower on the partial rows (5 to 0); every fix median is
inside the larger spread. The shrink-and-regrow a round does not show in
the median frame time, since it is one frame in 122.

## K100.26 — a long, thin image is cut into tiles (R-o-gpu-5)

**The cost.** `image_slot` decides each image's layout (`image_tiling`, a
few integer operations) and a cut image draws one quad a tile; the shader's
image arm takes one branch more.

**Arm.** `gpu_costs images` (`88068d21`), as K100.25, plus its
`GPU_COSTS_IMAGES=strips` rows (1100 × 60 and 300 × 2100), printed since
the cut moves them. Base e0ecf5ce; control the base with a never-taken
panic at the head of `image_slot`; eight invocations a side, interleaved;
min / median / max, ms with the wait; RTX 4070, Vulkan. Uploads 0 and
bytes 0 on every row and side after the first draw.

| row | base | control | fix | atlas base → fix | verdict |
|---|---|---|---|---|---|
| 600² whole | 0.0733 / 0.0742 / 0.0797 | 0.0734 / 0.0736 / 0.0743 | 0.0740 / **0.0742** / 0.0793 | 1024² → 1024² | inside |
| 600² partial | 0.0323 / 0.0326 / 0.0387 | 0.0320 / 0.0321 / 0.0327 | 0.0322 / **0.0326** / 0.0363 | 1024² → 1024² | inside |
| 1100² whole | 0.0736 / 0.0737 / 0.0925 | 0.0733 / 0.0736 / 0.0741 | 0.0736 / **0.0740** / 0.0748 | 2048² → 2048² | inside |
| 1100² partial | 0.0322 / 0.0324 / 0.0367 | 0.0321 / 0.0324 / 0.0355 | 0.0324 / **0.0325** / 0.0431 | 2048² → 2048² | inside |
| 2100² whole | 0.0747 / 0.0754 / 0.1061 | 0.0747 / 0.0751 / 0.0949 | 0.0752 / **0.0754** / 0.0797 | 4096² → 4096² | inside |
| 2100² partial | 0.0321 / 0.0324 / 0.0358 | 0.0320 / 0.0324 / 0.0503 | 0.0324 / **0.0325** / 0.0507 | 4096² → 4096² | inside |
| 1100 × 60 whole (printed) | 0.0607 / 0.0612 / 0.0632 | 0.0605 / 0.0611 / 0.0646 | 0.0613 / **0.0615** / 0.0627 | 2048² → 1024² | inside |
| 1100 × 60 partial (printed) | 0.0321 / 0.0324 / 0.0512 | 0.0321 / 0.0323 / 0.0327 | 0.0322 / **0.0328** / 0.0402 | 2048² → 1024² | inside |
| 300 × 2100 whole (printed) | 0.0743 / 0.0748 / 0.0794 | 0.0742 / 0.0746 / 0.0749 | 0.0748 / **0.0750** / 0.0755 | 4096² → 1024² | inside |
| 300 × 2100 partial (printed) | 0.0322 / 0.0326 / 0.0363 | 0.0321 / 0.0325 / 0.0334 | 0.0322 / **0.0324** / 0.0330 | 4096² → 1024² | inside |

**Verdict: holds.** The near-square rows' uploads are unchanged (exact)
and every fix median is inside the larger spread. The strips draw in
1024² where they held 2048² (16 MiB) and 4096² (64 MiB). The ship-if is
`image_texture_bytes` for 20000 × 64 at most 16× its bytes: 16,777,216 B,
3.28× (`docs/results-gpu.md` §2f).

## K100.27 — a GIF's charge counts the buffers a larger frame left (R-o-shell-1)

**Quantity.** The smallest limit `decode_gif` accepts each uniform-frame
GIF at, found by bisection (`smallest_limit`), an exact count, pinned at
the base before the fix (`329d798f`,
`the_smallest_limit_a_uniform_gif_decodes_at_is_pinned`). **Bound:**
unchanged.

| uniform GIF | base | first build | written response |
|---|---:|---:|---:|
| 512², 1 frame | 3,407,984 B | 3,407,984 B | 3,407,984 B |
| 512², 3 frames | 5,505,136 B | 5,505,136 B | 5,505,136 B |
| 1024², 2 frames | 17,825,904 B | 17,825,904 B | 17,825,904 B |
| 1², 5 frames | 505 B | **510 B** | 505 B |

**It fired on the first build**: the charge took the read buffer's
capacity on every frame, and a `Vec<u8>`'s least allocation is 8 bytes,
so a 1 × 1 frame was charged 8 + 2 B instead of 4 + 1. **The written
response holds**: the capacity is counted only when a frame is smaller
than the largest decoded so far, and all four figures are back on their
pins. Verdict: holds, on the response.

## K100.28 — a focused `TextArea` holds its layout's buffers (T98.30's option C)

**Arms.** `costs-m97d textarea`'s keystroke row, glibc's mmap threshold
free and pinned at 32 MiB
(`GLIBC_TUNABLES=glibc.malloc.mmap_threshold=33554432`), and its paint
row with nothing selected. Base `3e343988` (Q7's arm, the code of
`f25ea82d`). The control is the base with a never-taken panic beside
`TextArea::layout`'s shaping call, present in the binary. The fix is the
fix commit's working tree.

**Bounds** (one-sided, as K82c was read). The threshold-free keystroke at
or below the pinned base's maximum. The pinned keystroke and the paint
row inside the larger of the base's and the control's spread.
`alloc_gate.rs`' text arms unchanged (exact). `font_heap.rs`' 1 MiB
unchanged. K4.

Medians of eight, ns, [min..max]:

| row | base | control | fix | verdict |
|---|---|---|---|---|
| keystroke, threshold free | 4,457,487.5 [4,399,064.1..4,581,203.5] | 4,461,597.2 [4,430,457.0..4,476,592.1] | **3,234,370.0** [3,226,811.3..3,267,754.2] | at most 3,279,813.8, the pinned base's maximum: holds |
| keystroke, threshold pinned | 3,270,768.7 [3,248,397.3..3,279,813.8] | 3,260,970.7 [3,259,549.1..3,282,170.0] | 3,239,442.1 [3,228,943.0..3,252,325.6] | below the base's minimum, not a firing |
| paint, nothing selected, free | 551.6 [535.4..580.3] | 553.3 [548.9..595.8] | 568.2 [530.0..588.3] | inside both |
| paint, nothing selected, pinned | 575.7 [560.2..591.3] | 576.7 [552.2..587.1] | 572.9 [557.3..594.3] | inside both |

`alloc_gate.rs` passes unchanged under `fonts` (30 tests) and
`fonts,shaping` (33). `font_heap.rs`' measurer reads 204 B after a
focused or an unfocused area is gone. K4 reads +0 on every firmware, so
`shape_lent` is `alloc`-only and no firmware links it. **Verdict:
holds.** The keystroke's whole 1.22 ms was the allocator: threshold free,
the fix runs at the pinned base's speed.
