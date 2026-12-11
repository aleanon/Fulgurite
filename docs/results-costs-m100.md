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
