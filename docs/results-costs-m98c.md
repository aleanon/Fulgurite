# Costs with kill rules — M98c (T98.25–T98.30)

> **Each section's arm, bound and kill rule was committed before its fix
> was built**, from `docs/plan-review-fixes-f0cbf519.md` §2 (M98c) and the
> findings in `docs/results-review-f0cbf519.md` §4. The verdict is appended
> under each, with its figures.
>
> **Counts, not clocks, wherever a count captures the claim**, as in
> `docs/results-costs-m97d.md`. A time is the thread's CPU clock, eight
> invocations a side interleaved one at a time, and it is judged by the
> plan's rule 5 (Q4): against **the larger of the base's spread and a
> placement control's**, the control being the base rebuilt with an inert
> change that moves the code under test (checked by `nm`: a change the
> linker drops controls for nothing). A faster median is not a firing.
> A time is a measurement recorded here, never a gate in `just ci`.
>
> The arms are `benches --bin costs-m98c` (CPU clock) and the tests each
> section names (counts).

## T98.25 — R-m-widgets-text-2: `place_line` is quadratic in a line's runs

**The claim.** `Shaper::place_line`'s bidi arm walks every unit of the
line twice per visual run (`filter` over the line, then `rposition`), so
a line of n units with about n/k direction changes costs O(n²/k). A
single-line field shapes unwrapped, so a long mixed Latin/Hebrew value
pays it on every keystroke under `Shaping::Complex`.

**The arm (count).** A unit-test module inside `fulgurite-text/src`
(`place_line_cost`; the crate had no unit tests, and an integration test
cannot see a `cfg(test)` item of the library) counts **units visited to
find each run's units**, through a per-thread counter that exists only
under `cfg(test)`, shaping `abc שלום ` over the pinned face at 16 px,
unwrapped. At the base (the same test, red):

| bytes | unit visits | per byte |
|---:|---:|---:|
| 3,250 | 1,689,501 | 519.85 |
| 6,500 | 6,754,001 | 1,039.08 |
| 13,000 | 27,008,001 | 2,077.54 |
| 26,000 | 108,016,001 | 4,154.46 |

Per byte 519.85..4,154.46, a ratio of 7.99: 4× per doubling, the
review's wall-clock reading (1.8, 4.9, 18.3, 70.7 ms) by count.

**The arm (clock).** `benches --features shaping --bin costs-m98c place`:
`Shaper::shape` over the pinned face at 16 px, ns per shape. At the base
(one invocation): 26 KB of the mixed text wrapped at 300 px (500 lines)
2.71 ms; 36 KB of Hebrew unwrapped 2.27 ms; 13 KB of the mixed text
unwrapped **17.19 ms**. Each row prints a fold of the glyphs and clusters
it shaped, which base, fix and control must print alike.

**The bound** (the gate, `place_line_cost`, in `just ci` through the
crate's unit tests): visits per byte within **2×** across 3, 6, 13 and
26 KB, printed beside the bound, each size asserted to be one line.

**The fix.** The line's units are in rising byte order, so a visual run's
units are the slice between two bisections (`partition_point`) on the
run's byte range, and its logically last unit is the slice's last.

**The kill rule.** The wrapped row and the Hebrew row: the fix's median
inside rule 5's spread (eight invocations a side, interleaved with the
base and the control); `tests/alloc_gate.rs`' arms at their bounds under
`fonts,shaping`. The layout folds equal on all three binaries.

**Verdict: fixed; the kill rule holds.** Two bisections a run. The gate,
visits per byte (now the bisections' probes): 3,250 B 12,110 (3.73 a
byte), 6,500 B 26,201, 13,000 B 56,382, 26,000 B 120,743 (4.64): **ratio
1.25** (bound 2), the same under twice the core count of busy loops.
Injection: the base's `filter` and `rposition` restored, 7.99 over 2, red
by name (the base reading above is that run).

| row (ns, eight invocations a side, interleaved) | base | fix | control |
|---|---:|---:|---:|
| mixed 26 KB wrapped 300 px | 2,711,374 / 2,725,320 / 2,836,724 | 2,650,993 / **2,661,183** / 2,717,055 | 2,715,819 / 2,736,563 / 2,823,728 |
| Hebrew 36 KB unwrapped | 2,217,987 / 2,226,509 / 2,296,500 | 2,232,700 / **2,239,553** / 2,272,182 | 2,202,108 / 2,218,417 / 2,311,869 |
| mixed 13 KB unwrapped | 17,172,817 / 17,259,554 / 17,493,772 | 1,294,087 / **1,301,974** / 1,363,730 | 17,342,281 / 17,411,016 / 17,599,700 |

Each cell is min / median / max. The control is the base with a
never-taken early return at the top of `place_line`, which grows
`break_and_place` (where `place_line` is inlined) and moves every
function after it (`rtl_class` +0x150). The wrapped row's median is below
both spreads; the Hebrew row's is inside the base's (2,217,987–2,296,500).
The unwrapped 13 KB line is **13.3×** faster. The three binaries fold the
same layout on every row. `tests/alloc_gate.rs` is green under
`fonts,shaping` (32 arms). `fulgurite-text` is linked by no firmware.

## T98.29 — R-m-agent-reload-macros-3: a selector error grows with its steps

**The claim.** `resolve_one` recurses once per `>`, and each level
wrapped its inner error as ``in `{selector}`: {m}``, where `selector` is
that level's whole remaining selector; the kind refusal at the bottom
named the selector again. So a selector whose steps resolve and whose
last term is long draws a reply of about (steps + 2) times the request.

**The arm (count).** `crates/fulgurite-agent/tests/descendant.rs`,
`a_descendant_error_names_the_selector_once`, extended: `ui.resolve` on
the test's `Ui > Mid > Part` tree with zero to four steps (`#first >`,
`#mid >`, `#part-label >`, then `#part-label >` again, past the leaf)
before a 100,000-byte unknown kind; reply bytes over request bytes. At
the base (the extended test, red):

| steps | reply / request |
|---:|---:|
| 0 | 200,163 / 100,071 = 2.00× |
| 1 | 300,179 / 100,080 = 3.00× |
| 2 | 400,200 / 100,087 = 4.00× |
| 3 | 500,249 / 100,101 = 5.00× |
| 4 | 400,330 / 100,115 = 4.00× (the fourth step matches nothing) |

**The bound** (the gate, in `just ci` through the agent's tests): the
reply at most **2 × the request + 512 B** at every step count, printed
beside the ratio; the test's earlier cases (the selector named exactly
once, no garbling) unchanged.

**The fix.** The recursion's levels name only their own failing term, and
the outermost level names the whole selector once, as the prefix.

**The kill rule.** None (plan §2, T98.29): an error path, no hot path.

**Verdict: fixed.** `resolve_one` names a selector with a step once, as
the prefix of what its failing step said; `resolve_step`, below a `>`,
names only its own term (the kind refusal says ``` `K` is no kind ``` there,
and an empty side of a step says only that). The gate: 2.00× at zero to
three steps (200,163 to 200,194 B of reply for 100,071 to 100,101 B of
request; bound 2 × request + 512 B), 1.00× at four. Injections: the kind
refusal naming the selector below a `>` again, 3.00× at one to three
steps, red by name; each level wrapping its inner error in its remaining
selector again, red on the earlier `#first > e` case (the selector named
twice).

## T98.28 — R-m-gates-6: a `NumberInput` step allocates every time

**The claim.** `NumberInput::set_value` builds its text with
`format_fixed`, which is `alloc::format!`, before it compares: every
Increment, Decrement, SetValue and Up or Down on a focused field allocates
and frees a `String`, even when the text keeps its length, and the
per-variant arms in `tests/alloc_gate.rs` drive fixed widgets, so they
cannot see it.

**The arms (counts).** (a) `tests/alloc_gate.rs`, the review's probe as
arms: on a focused `NumberInput` (0..10, step 1) under `Boundaries<256>`,
Increment and Decrement alternated, SetValue 3 and 7 alternated, and Up
and Down alternated; 20 warm events, then 40 counted, each with the pump
it owes. At the base the review read 40 allocations and 40 frees over 40
events on each. (b) The siblings, enumerated:
`crates/fulgurite-widgets/tests/step_allocs.rs` takes every catalogue
node that the pass records as consuming a step action (T98.0's
`Increment`, `Decrement`, `SetValue`, `Expand`, `Collapse`, `ScrollPage`,
exhaustively over `ActionKind::ALL`) and every focusable node whose
`keys.rs` row takes an arrow pair, and alternates the pair's halves the
same way on a fresh catalogue. At the base: **31 action members and 34
key members**; the catalogue's `NumberInput` 40 / 40 on Increment and
Decrement, SetValue, and Up and Down; every other member 0 / 0 but one.
The first run read **every** member at 3 / 3 an event: the catalogue's own
row binds (`bind_row`, `bind_select`) called `format!` on each layout of
their repeaters, the fixture shape M29/T29.5 found in the grid, so the
fixture writes into a stack buffer before anything is read.

**The bound** (the gates, in `just ci`): 0 allocations and 0 frees over
the 40 counted events, every arm and every member, or a reason that a
case holds; each must change a frame on at least 20 of its 40 events, or
say why its step paints nothing (and then paint nothing).

**The fix.** `format_fixed` writes into a fixed buffer through
`core::fmt::Write`; `set_value` compares that with the field's text and
writes it into the field's own `String` only when they differ.

**The kill rule.** None on time; the gate is the count.

**Verdict: fixed** (`def3587e`, `fc1e73dc`). `format_fixed` writes into a
64-byte stack buffer; `alloc_gate.rs`'s three arms read **0 and 0** on 40
events each, the value moved on all 40 (base 40 and 40 each). The sweep:
31 action members and 34 key members, **every one 0 and 0**, green under
twice the core count of busy loops. It found one more member, the menu
bar's open (R-m-close-6, `docs/results-review-f0cbf519.md` §7): 20 and 20
over 40 Collapse/Expand events, one `Vec` of accelerator labels each
open, now written into the strings the list kept. Nine members change
no pixel of the catalogue by design and are held to none (`QUIET`, each
with its reason).

## T98.27 — R-m-gpu-3: a glass panel re-runs its window search every frame

**The claim.** The GPU's `collect` asks `software::blur_plan` and
`software::full_res_windows` for every glass panel of every damage region
of every frame. The search visits every `p` and every odd `q` up to the
widest window and skips a pair more than two taps apart only after
visiting it: quadratic in the widths, for an answer that depends on the
blur alone.

**The arms (clock).** (a) `benches --bin costs-m98c glass`: `blur_plan`
then `full_res_windows`, ns a call, at `Material::FROSTED`'s blur (12)
times the display scale 1, 2 and 3, and at σ 40; each row prints the
windows it found, which base, fix and control must print alike. At the
base (one invocation): **1,058 ns, 3,548 ns, 7,584 ns and 8,850 ns**.
R7 read 50.7 µs at σ 40; that was not a release build, and this arm is.
(b) `fulgurite-wgpu`'s `examples/gpu_costs.rs glass`: a 1080p frame of one
800 × 500 FROSTED panel at those four blurs, drawn whole, its draw to the
submit on the thread's CPU clock (where `collect` runs), on the RTX 4070.
At the base (one invocation): 7.14, 10.70, 18.81 and 32.03 µs.

**The arm (count).** `Gpu::glass_searches()`, new with the fix, counts the
searches; at the base there is one per panel per region per frame, by
reading `collect`.

**The bounds** (the gates, in `just ci` and `just gpu`):
`tests/glass_blur.rs` holds the narrowed search equal to the old one, kept
in the test, at every σ from 0 to 200 by halves times the scales 1 to 3,
and prints the plans compared; `tests/glass_parity.rs` holds two blurs
drawn for 30 frames to **2** searches, and four new blurs drawn twice each
to **4**.

**The fix.** For each `p` the search tries `q` in `p − 2 ..= p + 2` only
(odd, at least 1, at most `max`): the pairs it already did not skip, in
the same order, so the same strict-`<` winner. `Gpu` keeps the last four
blurs' windows by their bits.

**The kill rule.** `glass_parity.rs` unchanged and green; the frame arm's
fix inside or below rule 5's spread on every row.

**Verdict: fixed; the kill rule holds.** The gates: the narrowed search
equals the old one on all **467** distinct `(k, d)` plans the sweep reaches
(k 1 to 8), differ 0; two blurs over 30 frames, **2** searches; four new
blurs drawn twice, **4**. Injections: `q` up to `p` only (one valid
candidate skipped), 202 of 467 plans differ, red by name; `collect`'s
lookup skipped, 60 searches over the 30 frames, red by name. Both gates
green under twice the core count of busy loops. `glass_parity.rs` is green
and unchanged (its five tests; the windows it uploads are equal by the
first gate).

| row (eight invocations a side, interleaved; min / median / max) | base | fix | control |
|---|---:|---:|---:|
| search, FROSTED ×1 (ns) | 1,009 / 1,057 / 1,120 | 254 / **319** / 383 | 1,006 / 1,057 / 1,586 |
| search, FROSTED ×2 (ns) | 3,522 / 3,528 / 3,705 | 446 / **447** / 659 | 3,521 / 3,570 / 3,709 |
| search, FROSTED ×3 (ns) | 7,611 / 7,637 / 7,679 | 585 / **615** / 617 | 7,475 / 7,529 / 7,702 |
| search, σ 40 (ns) | 8,806 / 8,825 / 8,993 | 624 / **641** / 665 | 8,866 / 8,983 / 9,038 |
| GPU frame, FROSTED ×1 (µs) | 6.7 / 7.1 / 14.6 | 5.5 / **5.7** / 6.0 | 6.7 / 7.0 / 11.4 |
| GPU frame, FROSTED ×2 (µs) | 10.3 / 10.5 / 11.4 | 5.5 / **5.7** / 6.9 | 10.0 / 10.3 / 10.6 |
| GPU frame, FROSTED ×3 (µs) | 15.1 / 22.7 / 38.3 | 12.3 / **14.8** / 15.5 | 16.2 / 24.7 / 40.6 |
| GPU frame, σ 40 (µs) | 25.7 / 30.2 / 42.6 | 6.4 / **15.1** / 30.4 | 16.3 / 28.8 / 41.1 |

The search rows are the narrowing alone (the bench calls the function, so
no cache); the frame rows are both, the search run once and kept. The
control is the base with a never-taken early return in `full_res_windows`
(`blur_plan` moves +0x10 in both binaries). Every fix median is below
both spreads' minimums but σ 40's frame row, whose median is under both
and whose spread overlaps theirs: a cost no larger, which is the rule.
The search is **13.8×** faster at σ 40 and runs once per blur value.
`fulgurite-wgpu` and `full_res_windows` are linked by no firmware.

## T98.26 — R-m-gpu-2: the glyph and path atlases never give back a peak

**The claim.** The glyph atlas doubles to hold a frame's glyphs, and the
path atlas a frame's path tiles, up to the device's limit; the image
atlas has shrunk after quiet draws since M95/T95.27, and these two never
did. One 4K frame of large text and a full-window path holds their peak
for the renderer's life.

**The arms (counts).** `crates/fulgurite-wgpu/tests/atlas_shrink.rs`, on a
3840 × 2160 headless renderer with the pinned face:

- *the peak*: one frame of 400 px text and a path that fills the window,
  then 1,000 frames of one small label and one small path. At the base:
  **glyph 2048² (4 MiB) and path 4096² (16 MiB), after the 1,000 frames
  too**; the small page rasterised (10, 1) glyphs and tiles once and
  nothing after.
- *the refill*: the small page's own glyphs and tiles, on a renderer that
  never saw the peak, against what the 1,000 frames rasterised.
- *the thrash*: big and small frames alternating every 60 frames and
  every 150, 1,440 frames each, growths and shrinks counted from the
  edges. At the base: 2 growths and 0 shrinks; 0 and 0.
- *partial draws*: the big page drawn whole, then 300 draws damaged over
  a 300 × 200 corner, then the whole page again.

**The arm (clock).** `gpu_costs runs` (M96/T96.11's): a 1080p page of 180
distinct runs, unchanged, its draw to the submit on the thread's CPU
clock, on the RTX 4070. At the base (one invocation): 0.4187 ms.

**The bounds** (the gates, in `just gpu`): after the 1,000 small frames,
glyph at its start edge and path at `GLYPH_ATLAS`; the page rasterised at
most once plus once per shrink of its atlas, and nothing in the last 500
frames; under the 60-frame period no shrink, and under any period at most
one shrink per atlas per quiet window's worth of frames; the corner draws
shrink nothing, and the whole page after them grows and rasterises
nothing.

**The fix.** `IMAGE_QUIET`'s rule carried to the mask atlases, judged over
what is live on screen: each atlas entry keeps the last draw that used
it, a draw of the whole surface counts the texels its entries take, and
120 such draws in a row that fit a smaller edge (twice their texels, for
the shelves' slack) remake the atlas at the edge the largest needs. A
partial draw neither counts nor ends the run.

**The kill rule.** At most one refill of the page per shrink and none
after; the thrash arm at most one cycle per quiet window; the frame arm's
fix inside rule 5's spread.

**Verdict: fixed; the kill rule holds.** After the 1,000 small frames the
glyph atlas is **1024²** and the path atlas **1024²** (from 2048² and 4096²,
20 MiB of R8 back), one shrink each. The page rasterised **(20, 2)**, once
and once more after its atlas's shrink (bound (20, 2)), and **(0, 0)** in the
last 500 frames. Thrash: under the 60-frame period 2 growths and **0**
shrinks; under the 150-frame period 8 growths and **8** shrinks over 1,440
frames, one per atlas per 300-frame cycle (bound 24). The corner draws
shrink nothing, and the whole page after them grows and rasterises
nothing. Green under twice the core count of busy loops; `just gpu` green
(89 tests on the RTX 4070, 36 on the Vulkan-only build under lavapipe).

Injections, each red by name: the settle step never run (the base's
reading); every draw counted as whole, "partial draws shrank an atlas the
screen needs"; a quiet window of 1, 24 shrinks under the 60-frame period;
the atlas remade at its floor every quiet window, the page refilled
(90, 9) against (10, 1) a fill. A unit test holds `Atlas::texels_drawn` to
the entries the draw used or inserted.

| `gpu_costs runs`, ms (eight a side, interleaved; min / median / max) | base | fix | control |
|---|---:|---:|---:|
| first interleave | 0.3975 / 0.4012 / 0.4188 | 0.4030 / **0.4070** / 0.4096 | 0.3974 / 0.4004 / 0.4022 |
| second interleave | 0.3973 / 0.4018 / 0.4031 | 0.4025 / **0.4036** / 0.4063 | 0.3971 / 0.4012 / 0.4099 |

The control is the base with a never-taken early return in `glyphs`,
which moves `draw_regions_into` (−0x10; the first attempt, `placed.len()
== usize::MAX`, the compiler proved false and dropped, `nm` showing no
move). The fix's median is inside the larger spread both times (the
base's first, the control's second): +0.4% to +1.4% of the steady page,
the stamp each glyph lookup writes. At its start edge an atlas is not
walked. `fulgurite-wgpu` is linked by no firmware.

## T98.30 — Q5: a `TextArea` keystroke reuses its buffers

Not an R7 finding: M97/T97.27's recorded cost (`docs/results-costs-m97d.md`,
"A row that measured the allocator"), queued by Q5 with a kill rule.

**The claim.** A keystroke in a 62 KB `TextArea` reshapes the document,
and the measurer lays it out in a fontdue `Layout` it does not keep past
`ShapeScratch::KEEP_GLYPHS` (16,384 glyphs, M92/T92.100's fix for
R-g-close-67), so every keystroke grows a fresh layout from empty by
doubling, and frees it: blocks past glibc's mmap threshold are mapped and
unmapped each time, about 1.1 ms a keystroke on an allocator nothing else
has warmed.

**The arms.** (a) Count: an `alloc_gate.rs`-shaped probe (the per-thread
counting allocator, plus the largest size asked), a 62 KB `TextArea`
(1,000 lines, 300 px box, 14 px, the pinned face) focused with the caret
at the end; `Text` then `Backspace`, each pumped, 20 cycles. At the base:
**1,080 allocations and 1,080 frees over 40 keystrokes (27 a keystroke),
the largest 4,194,304 B**, all in `fontdue::Layout::append` and
`finalize` under `FontStack::shape_into` (a backtrace per allocation of
one cycle: the glyph and output records doubling from 256 B to 4 MiB,
and `finalize`'s 3,968,064 B). (b) Clock: `costs-m97d textarea`'s
keystroke row, glibc's mmap threshold left to rise and pinned at 32 MiB
(`GLIBC_TUNABLES=glibc.malloc.mmap_threshold=33554432`).

**The fix, as planned.** The per-keystroke layout's buffers kept and
reused: the measurer keeps the layout of a run past `KEEP_GLYPHS`.

**The kill rule.** The typing arm and the unselected paint arm inside rule
5's spread; `alloc_gate.rs`' text arms at their bounds. If it fires, the
task is dropped and the cost stays recorded.

**Verdict: dropped; not built.** The only way to reuse the layout across
keystrokes is to keep it past the run, and a kept layout is what
R-g-close-67's gate refuses: built as planned (`KEEP_GLYPHS` raised past
any run), the count arm reads **0 and 0** and the keystroke 27 % faster
when the threshold has not risen, but `tests/font_heap.rs`
`a_text_area_keeps_one_buffer_of_clusters` reads **"the measurer keeps
184,025,100 B of a 901,120 B document's layout after its text area is
gone"** (bound 1 MiB): 209 B per byte of document, held by the measurer
for as long as it lives. The measurer cannot tell a document still on
screen from one whose area was dropped, and the gate measures right after
the drop with no later run to decay on; so a decay rule cannot satisfy
it either. Trading that retention for the keystroke is the owner's
ruling to make, not a kill rule's.

| `costs-m97d textarea`, ns (eight a side, interleaved; min / median / max) | base | layout kept | base again |
|---|---:|---:|---:|
| keystroke + layout + paint, threshold free | 4,325,703 / 4,360,459 / 4,403,599 | 3,163,974 / **3,182,837** / 3,298,325 | 4,356,245 / 4,378,008 / 4,516,186 |
| keystroke + layout + paint, threshold pinned | 3,192,672 / 3,210,121 / 3,278,819 | 3,164,305 / **3,228,344** / 3,290,764 | 3,199,124 / 3,210,107 / 3,300,527 |
| paint, nothing selected, threshold free | 495 / 547 / 555 | 502 / **516** / 527 | 521 / 541 / 570 |

So the whole 1.18 ms is the mmap churn: with the threshold pinned the
kept layout is no faster (its median inside the base's spread). The cost
stays recorded here and in `docs/results-costs-m97d.md`; the probe is not
committed, since its bound of zero is the dropped fix's.

**Owner's ruling, 2026-12-07: option C.** The `TextArea` owns its
layout's buffers, reused between keystrokes and freed with the area, so
`font_heap.rs`'s 1 MiB bound is kept unchanged; relaxing that bound and a
retention cap were both declined. It is queued for M100, whose task first
checks whether glibc's self-adjusting mmap threshold already removes the
churn in a running application.

**M100/T100.28: Q7's counts, and option C built (2026-12-11).** Counted
per keystroke after 1,000 warm-up keystrokes, over 200 measured (`x` then
Backspace, each landing), on an area asserted first to hold 62,000 B and
61,000 glyphs against `KEEP_GLYPHS`' 16,384. The syscalls are counted
with strace and the minor faults from `/proc/<pid>/stat`:

| arm | brk | madvise, mprotect, mmap, munmap | minor faults |
|---|---:|---:|---:|
| headless `Host` (`costs-m100 churn`), base | **7.05** | 0 | **2,026** |
| the live showcase's `TextArea` demo on Xephyr, base (`input.fill` and pastes to 62 KB) | 0 | 0 | 0.00 |
| the live showcase, a 450 B area (no churn expected) | 0 | 0 | 0.03 |
| headless `Host`, option C | 0 (−0.02) | 0 | 0.01 |

The live window ran under strace from its launch: Yama's `ptrace_scope`
of 1 refuses attaching to a running window, and a count taken that way
read an empty zero. The live arm reads no churn. The cause is not
attributed: glibc has a heap top there that it does not trim, which only
the window's own allocations could explain. **Q7's stop condition is no
churn on both arms, and the headless arm churns**, as Q7 (c)'s false zero
predicted. glibc's raised threshold had moved it from mmap to trim and
regrow. So option C is built.

**The shape, Q10 (a).** `TextMeasure::shape_lent` takes a
`fulgurite::cx::LentLayout` the caller keeps, and the shell's
`FontMetrics` swaps its run buffers (fontdue's layout, the placements,
the shaped run) into its scratch for the run and back out after it. A
focused `TextArea` shapes through it, and gives the buffers back on
`Event::Focus { gained: false }`. The measurer keeps nothing past
`KEEP_GLYPHS`, as before.

| quantity | base | option C | bound |
|---|---:|---:|---|
| allocations a keystroke, focused 62 KB area (`tests/textarea_lent.rs`) | 25 | **0** | — |
| largest block a keystroke | 4,194,304 B | **0 B** | 2,097,152 B (the measurer's own scratch at `KEEP_GLYPHS` glyphs) |
| a blurred area's live bytes over its unfocused frame | 61,936 B | 62,768 B | under 1 MiB (8,274,488 B while focused) |
| the measurer after a focused 880 KB area is gone (`font_heap.rs`) | 204 B | 204 B | 1 MiB |
| a focused area's bytes a byte of text, Basic 880 KB / Complex 55 KB | — | 223.98 / 62.23 (14.00 / 3.89 clusters) | printed |
| an unfocused area's, the same | 1.24 / 1.23 clusters | 1.24 / 1.23 | 1.5 |

The kill rule's figures are `docs/results-costs-m100.md` K100.28's: it
holds, the threshold-free keystroke 4,457,488 → 3,234,370 ns. **Verdict:
built.**
