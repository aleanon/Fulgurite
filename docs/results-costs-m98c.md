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
