# fulgurite against Qt, GTK, iced, Xilem, Slint, GPUI and Lumen

**First measured 2026-09-05.** Every number here was run on this machine
on the day its section names. Nothing is estimated, and no number comes
from a single run.

> **The current measurement is §8**, written by `just compare` with the
> commit and the date it measured, and **§9 is the embedded arm**, written
> by `just compare-embedded` the same way. §1 to §7 are earlier runs, kept for
> what each one found, and their figures describe the builds of their
> dates. Since M92/T92.1 every non-Lumen arm builds from this
> repository (`benches-competitive/foreign/`); only the Lumen arms need
> a Lumen checkout, and they skip by name without one.

> **Read §6 first if you read nothing else.** The benchmark's most
> valuable output was not a ranking. It found **two real defects in this
> framework**, worth 46× and 6.4× on two different frames, and both were
> invisible to every gate here because every gate here draws a handful
> of labels.

## Corrections, 2026-09-08 (M16/T16.4)

The performance review of 2026-09-08 re-ran this comparison across four
UI sizes and found three statements here to be wrong. They are corrected
in place below; this list is so a reader who remembers the old text can
find what moved.

1. **GTK's caveat gave the wrong reason.** It said GTK "lays out ~63
   rows at any N". Measured, nothing clamps — see §1.
2. **masonry's caveat named the wrong overhead.** It is not test-harness
   validation; it is an accessibility tree rebuilt every frame — see §1.
3. **§5's `Rebuild` row was not a configuration measurement.** It
   relabelled two numbers from the single `Incremental` arm.

Two things this review did *not* overturn, recorded because it is easy
to assume otherwise:

- **No number here came from the four differential Lumen arms**
  (`lumen-lean`, `-noa11y`, `-nodict`). Those binaries were invalid on
  disk — built in one cargo invocation, feature-unified, byte-identical
  — but they are cited nowhere in this file, so nothing published here
  was affected. `M16/T16.1` fixed them so they *can* be used; §4's
  clipboard delta was already measured the careful way and its note
  already says why.
- **Lumen's default-on ambient audit is not the asymmetry it looks
  like.** Its rows below are the audit-on build and fulgurite's are
  audit-off, which is not symmetric — but measured both ways the audit
  costs Lumen **1.6%** (85.1 vs 86.4 µs at 100 rows; 1 432 vs 1 456 at
  3 000). The gap is architectural, not configurational.

`docs/results-gpu.md` §5 also records a correction of its own from the
same review, about release profiles, which affects how its sizes may be
compared with §4 here.

---

## Method — inherited, not invented

The workload, the stopping points, the size and RSS definitions and the
fairness rules are **Lumen's**, from
the sibling Lumen checkout at `/mnt/Utvikling-linux/Lumen` — its
`benches-competitive/` harness and the report beside it dated
2026-08-29. Re-deriving them would have produced numbers that cannot be
compared with the ones that already exist, which is the opposite of the
point. Its caveats are inherited too, and marked where they apply.

**Machine.** 62 GB, X11, governor `powersave`: an i9-13900KF for every
figure before 2026-11-18, and an i9-14900K from 2026-11-18 on, when the CPU
was replaced (the owner confirmed it on 2026-11-22; §8, "The machine line
changed"). A `docs/results-*.md` figure is the machine of its date.

**Frame workload.** N = 3000 rows in a flat column at 400 px wide, one
row's text replaced each iteration, **min of 200 iterations after 20
warm-ups**. Row heights are natural, not squashed into the viewport.
**No arm virtualizes**: `List` materializes every element, as `GtkBox`,
`QVBoxLayout`, iced's `column` and a GPUI `div` with N children do.

**App workload.** A window with a label and a button, shown, then idle —
byte-for-byte the same content in every arm, because a size comparison
between differently-shaped applications measures the shapes.

---

## 1. Single field update — one row of 3000 changes

The measurement a counter, a clock or a progress bar actually performs,
and the one where 2 999 of 3 000 rows hit whatever text cache the
framework has.

**Rust arms** stop at the matched point Lumen's harness defines — a
display list, iced's primitives, masonry's vello scene plus AccessKit
tree. Nothing is rasterised. Criterion, 20 samples.

| arm | 3000 rows | 100 rows |
|---|---:|---:|
| **fulgurite** (layout + display list) | **33.8 µs** | — |
| iced 0.14 | 340.0 µs | 16.5 µs |
| Lumen (memoized) | 724.0 µs | 67.2 µs |
| masonry 0.4 (Xilem's widget layer) | 887.6 µs | 32.8 µs |
| Lumen | 1 486.8 µs | 87.1 µs |
| Lumen + semantics | 1 872.1 µs | 100.6 µs |

**C/C++ arms**, which rasterise, so they belong in their own block:

| arm | change → layout | → +pixels | idle floor |
|---|---:|---:|---:|
| **fulgurite** | **18.7 µs** | **71.8 µs** (damage) / 215.2 µs (full) | **51.7 µs** |
| Qt 6.4.2 | 304.2 µs | 564.0 µs | 251.2 µs |
| GTK 4.14.5 | 111.5 µs | — | — |

**fulgurite is 10× faster than iced and 44× faster than Lumen** at
the matched stopping point, and 16× faster than Qt on the layout half.

The architectural reason is not subtle and is worth stating plainly:
**every other arm rebuilds or diffs a view tree for a one-row change,
and fulgurite has no view tree to rebuild.** The topology is in the
type; a text change is a `Dirty` flag on one node and a memo miss on one
label. That is what the whole design is *for*, and this is the row that
shows it.

Four caveats, or the table flatters us:

- **masonry's number is an upper bound, and the overhead is not the one
  named here until 2026-09-08.** The caveat said `masonry_testing::
  TestHarness` "may carry validation overhead". In a release build that
  validation is `debug_assertions`-gated and off, and its tracing spans
  are once per pass rather than per widget.

  What the test harness actually adds is **`WindowEvent::
  EnableAccessTree`, sent unconditionally at construction** — so masonry
  is charged for an accessibility tree rebuilt every frame that
  fulgurite and plain Lumen are not, and only `Lumen + semantics` is.
  A probe driving masonry through the public `RenderRoot` instead
  produces 203 AccessKit nodes at 100 rows with it enabled and 0
  without, while shaping all 100 rows either way. It *can* be driven
  without the test harness, in about fifty lines
  (`benches-competitive/probes/masonry-raw`), which is what makes the
  difference measurable rather than merely arguable.
- **GTK's number is a floor — but not for the reason this file gave
  until 2026-09-08.** It said GTK's box "clamps to the window, so it
  lays out ~63 rows at any N". It does not. `gtk_widget_measure(box,
  VERTICAL, 400)` returns exactly 16 px × N — 1 600 / 16 000 / 48 000 /
  160 000 at N = 100 / 1 000 / 3 000 / 10 000 — and the arm's timing
  scales 9.0 → 375.9 µs across that sweep. Nothing is clamped. The
  sibling report's original wording was about *rasterisation*, and it
  was restated here as layout, which is not true of the layout number
  being quoted.

  It is still a floor, for the real reason: **GTK caches per-widget size
  requests**, so a one-row change re-measures one label and reuses 2 999
  cached ones, and **no paint happens at all** — `gtk_widget_snapshot`
  returns NULL outside a live frame-clock pass, and the harness asserts
  rather than quietly timing nothing.
- **Qt's four numbers are min-of-200 over separate loops** and cannot be
  subtracted from one another. Its idle floor is quoted so a reader does
  not read `natural update+paint` as the marginal cost of the change.
- **`+render (full)` is the honest comparison with Qt**, which is not
  being allowed a damage rect. The damage number is what fulgurite
  ships and is reported beside it, not instead of it.

## 2. Full frame — every row of 3000 changes

The measurement that denies every framework its text cache: no arm can
serve 3 000 new strings from one.

| arm | 3000 rows | 100 rows |
|---|---:|---:|
| **fulgurite** | **1 392 µs** | — |
| Lumen | 15 924 µs | 1 586 µs |
| iced 0.14 | 18 047 µs | 590 µs |

**11.4× faster than Lumen and 13.0× faster than iced.**

That margin is *not* the static tree — when every string must be shaped,
nobody's tree matters. It is that §6.2 removed a rasterisation from the
measurement path. Before that fix this row read **8 736 µs** and
fulgurite was 1.8× ahead instead of 11×; the framework has been
paying for it since the shell gained real glyphs.

At 100 rows iced is faster than Lumen (590 µs vs 1 586 µs) and the order
flips by 3 000. Small-N and large-N are different questions and this
table answers both rather than picking the flattering one.

## 3. Idle RSS — a window with a label and a button

Median of 3 launches, `VmRSS` 4 s after launch.

| arm | RSS |
|---|---:|
| **fulgurite (lean)** | **24.3 MB** |
| **fulgurite** | **24.6 MB** |
| Qt 6.4.2 | 46.4 MB |
| Slint | 68.5 MB |
| GTK 4.14.5 | 136.9 MB |
| Lumen | 169.6 MB |
| iced | 196.3 MB |
| Xilem | 321.1 MB |

**Re-measured after M16, 2026-09-08:** default **25.75 MB**, lean
**25.59 MB** — within the drift of the 2026-09-05 figures above and
still the smallest of the eight. The `gpu` feature is its own row
(`docs/results-gpu.md` §5): 197.8 MB with an adapter open, 26.58 MB in
the same binary forced to software.

**fulgurite is the smallest resident of the eight, by 1.9× over the
next one.** The gap over the GPU-backed arms (iced, Xilem, Lumen) is
mostly a GPU context: a wgpu device and its driver-side allocations are
tens of megabytes before a frame is drawn. That is a real cost a user
pays, and it is also not a fair measure of *framework* overhead — both
statements are true and the table means less without the second.

**And most of fulgurite's own figure is two parsed fonts** (M38,
R8-F10; attributed 2026-09-27 for M50/T50.7). fontdue's parse of Noto
Sans is **8.61 MB** of heap for the regular face and **8.42 MB** for the
bold, and `FontStack::system` held **17.03 MB** after start-up — against
a resident 24–26 MB. The GPU paragraph above explains the gap to the
GPU-backed arms; this explains what the smallest resident is made of.
Since T50.7 the bold face is parsed on its first bold run rather than at
start-up (`tests/font_heap.rs`), so a window that never draws bold holds
one face. The table above predates that and has not been re-measured.

## 4. Distributable size

Executable, plus the unique shared objects `ldd` resolves for it,
excluding the C runtime every binary on the system already has.

| arm | exe | shared libs |
|---|---:|---|
| **fulgurite (lean)** | **2.5 MB** | 0.2 MB in 1 |
| **fulgurite** | **2.7 MB** | 0.2 MB in 1 |
| iced | 10.7 MB | 0.2 MB in 1 |
| Xilem | 10.8 MB | 0.2 MB in 1 |
| Slint | 14.8 MB | 2.0 MB in 9 |
| Lumen | 16.8 MB | 28.0 MB in 66 |
| GTK 4.14.5 | 0.0 MB | 32.1 MB in 65 |
| Qt 6.4.2 | 0.0 MB | 70.1 MB in 45 |

**Re-measured after M16, 2026-09-08:** default **2.71 MB**, lean
**2.56 MB**, and the `gpu` feature **6.58 MB** — all three built one
package per `cargo` invocation under this workspace's release profile,
which is the only way these are comparable (M16/T16.1, T16.5). M16 added
about 500 bytes to the default binary.

**4× smaller than the next self-contained arm**, and the whole
distributable is smaller than the *delta* between any two of the others.
Qt and GTK ship a near-empty executable and link tens of megabytes of
system libraries — which is the right answer on a distribution that
already has them and the wrong one anywhere else, exactly as Lumen's
BENCH3 wrote it.

**The clipboard costs 159 728 bytes** (2 827 184 → 2 667 456), which is
the `arboard` stack from T14.5. Building both arms in *one* `cargo`
invocation reported them byte-identical — cargo unifies features across
a multi-package selection, which is the trap this repository's own
justfile documents, and it hid the number until each was built alone.

And the number that has no column here, because no other framework has
one: the same core, `no_std` with no allocator, links a **22 458-byte
`.text`** firmware for `thumbv7em-none-eabihf`
(`docs/results-embedded.md`).

## 5. fulgurite configurations

| configuration | effect |
|---|---|
| default | the rows above |
| `--no-default-features` on the windowing crate | −156 KB binary, −0.3 MB RSS |
| `observe` (the dev surface) | **+64 µs a frame** at 3000 nodes: `+paint` 33.8 → 97.6 µs |
| `Rebuild` retention | **not a configuration measurement** — see below |
| `no_std`, no allocator | not on this table: it has no window. 22 458 B of `.text` at 2026-09-10 (`docs/results-embedded.md`) |

**Why the `Rebuild` row cannot say what it used to.** It quoted 215.2 µs
against 71.8 µs and called damage 3.0×. Both numbers came from the
*same* `Incremental` arm — they are its `+render (full)` and `+render
(damage)` rows relabelled — so the line described a rendering choice
within one build, not two configurations of the framework.

There is no build flag that separates the two, and by design there
cannot be: retention is a type parameter with a default, deliberately
kept out of the feature system so `Rebuild` stays available in the same
binary as the oracle every incremental gate is compared against
(M8b/T8b.0). A real comparison needs one process running both, which is
what `benches-competitive/arms/stages` now does — it reports every stage
under `Rebuild` and `Incremental` side by side, and that is where the
question belongs.

**`observe` costs nothing until it runs.** Layout, paint and render are
within noise of the default build ; the whole cost is the per-frame journal and ambient audit.
That is worth stating because the first measurement here said `observe`
made layout 46% slower — and that was a cold run, caught by repeating it.
**No number in this file comes from a single run.**

---

## 5b. Four UI sizes, and what M16 changed (2026-09-08)

Every number above was taken at one tree size. Resolution was swept in
`docs/results-raster-scaling.md`; **tree size never was**, and small N
is where a static tree's advantage should be smallest because fixed
per-frame costs dominate. It is not: the margin over iced is *wider* at
100 rows than at 3 000.

Re-run after M16 (`docs/plan-invalidation.md`) on the same machine the
same day. **The cross-arm rows below are the ones M16 did not touch**,
which is the point — see "what M16 changed" at the end.

### One row of N changes — the matched stopping point, no raster

| arm | 100 | 1 000 | 3 000 | 10 000 |
|---|---:|---:|---:|---:|
| **fulgurite** (layout + display list) | **1.9** | **13.0** | **37.4** | **129.0** |
| GTK 4.14.5 (measure only) | 8.9 | 40.7 | 126.5 | 374.0 |
| iced 0.14 | 15.6 | 98.8 | 287.9 | 920.9 |
| Qt 6.4.2 (natural update) | 23.4 | 99.9 | 300.6 | — |
| masonry 0.4 | 32.7 | 283.0 | 889.8 | — |
| egui 0.29 | 37.2 | 261.1 | 779.1 | — |
| Lumen (audit off) | 84.7 | 498.4 | 1 400.5 | — |

At 3 000 rows: **7.7× iced, 8.0× Qt, 20.8× egui, 23.8× masonry, 37.4×
Lumen.** GTK measures and never paints, so it belongs against
fulgurite's `layout` alone — 1.4 / 7.3 / 20.2 / 66.2 µs — a **6.3×**
margin rather than the 3.4× the raw columns suggest.

The 10 000-row column has four gaps: masonry, egui and Lumen have
compile-time size arrays that stop at 3 000, and Qt's harness was not
driven past it.

### Every row of N changes

| arm | 100 | 1 000 | 3 000 |
|---|---:|---:|---:|
| **fulgurite** | **43.7** | **484.6** | **1 478** |
| Lumen | 1 575 | 5 923 | 16 124 |
| iced 0.14 | 585 | 5 921 | 17 767 |

**10.9× Lumen and 12.0× iced at 3 000.** At 100 rows the margin over
Lumen is 36×, collapsing as shaping comes to dominate every arm
equally. Reporting only one end of that would misdescribe the other.

Four arms have no all-rows workload — masonry, egui, Qt and GTK have no
churn group — so this table cannot be widened without new harness code.
Slint still has no frame arm at all.

### What M16 changed, and what it deliberately did not

**The cross-arm rows above are unchanged.** That is the correct outcome
and it was checked rather than assumed: M16's two optimisations are
`Boundaries` invalidation, which is opt-in and off by default, and paint
culling, which requires a host to declare a surface. Neither is on in
the arm, because an arm that culls cannot be compared with iced or
Lumen, which do not.

**And neither does M17's SIMD** (2026-09-09, `docs/results-simd.md`).
Every row in this section is 1.00× within noise between the scalar and
`simd` builds at all four sizes, because the matched stopping point is a
display list and there is no rasterisation in it to vectorise. M17 moved
`+render`, which is not a cross-arm row.

**The relayout boundary costs nothing when unused**, measured directly
rather than inferred from a cross-day comparison: the generated check
compiled in gives 65.6 µs of layout at 10 000 rows, compiled out 65.8,
restored 65.8. Within noise, in the noise's own direction.

What M16 *did* buy, in configurations an application opts into:

| | before | after |
|---|---:|---:|
| layout, one subtree marked (901 nodes) | 5.29 µs | **0.53 µs — 10×** |
| layout only, still frame | 5.29 µs | **0.01 µs — ~450×** |
| paint stage at 10 000 rows (culled) | 62.8 µs | **7.5 µs — 8.4×** |
| commands emitted for an 800 px viewport | 10 002 | **39** |

The culled paint figure is reported by the arm as its own row and must
not be put in the cross-arm table: forty rows of work against ten
thousand is not a comparison.

### Per-stage, one row of N changes

`benches-competitive/arms/stages`, `Incremental` retention, default
`Everything` invalidation, min of 5 runs of min-of-200. The summed
stages and an independently timed whole frame agree to under 1%, which
is what makes the decomposition usable.

*Qualified 2026-09-26 (M53/T53.1, R6-F4):* this table was taken with no
stylesheet, so the arena cascade `Host::pump_with` runs after a binding
writes did not exist in the arm. It has a `cascade` stage and a sheet
now, and prints the host's own stages beside its decomposition
(`Host::stage_timings`). On this fixture the cascade is 0.03–0.08 µs —
the `List`'s arena is one template, whatever N is — so the rows below
stand; on the grid's 2,227-node table it is ~21 µs, a third of a
narrowed frame (`docs/results-damage-precision.md`, T53.1).

| stage | 100 | 1 000 | 3 000 | 10 000 |
|---|---:|---:|---:|---:|
| dispatch | 0.03 | 0.03 | 0.03 | 0.04 |
| update (bindings) | 0.16 | 1.57 | 4.85 | 17.01 |
| layout | 1.07 | 6.23 | 17.65 | 57.90 |
| place | 0.05 | 0.71 | 2.27 | 7.64 |
| **paint** | **1.30** | **12.84** | **38.49** | **127.93** |
| damage | 0.01 | 0.01 | 0.01 | 0.01 |
| raster (software) | 4.88 | 7.32 | 12.27 | 29.67 |
| blit | 0.96 | 0.97 | 0.97 | 0.98 |
| **sum** | **8.51** | **29.88** | **76.74** | **242.22** |
| frame (independent) | 8.73 | 30.43 | 77.08 | 242.51 |
| raster (GPU, alternative) | 33.01 | 34.61 | 41.08 | 88.66 |

*Which raster build (M50/T50.5):* `raster (software)` is the stages arm's
default build — scalar, one thread, no `simd` and no `threads`, which
are default-off and reached from the window crate as
`fulgurite-winit/simd` and `/threads`. The fast software row this
project publishes is `docs/results-vello.md`'s, built with both.

**Paint is the largest stage of a small-update frame** and the damaged
region is 2 002 px in every cell — identical rasteriser work — so the
growth is the walk, not the pixels. That is what culling addresses and
what the `Everything` column above still pays.

For the full-redraw workload the bottleneck is a different one
entirely: at 10 000 rows layout is **4 911 µs of a 5 292 µs frame, 93%**,
and that is text shaping, because every row's string genuinely changed.
The two workloads need different fixes and no single number describes
both.

An idle frame — nothing changed, damage `None` — costs 211 µs at 10 000
rows under `Everything`, of which raster and blit are 0.01 each. Under
`Boundaries` the 0.01 µs row in the table above is **layout only**: the
whole idle pump placed, painted and finished every time, and cost
0.49–0.50 µs on the showcase (R6-F1; `docs/results-damage-precision.md`
T53.1). Since M53/T53.3 an idle pump is skipped, and costs 0.06 µs
(`docs/results-damage-precision.md` T53.3); since T53.4 a window whose
pointer moves over nothing presents nothing either
(`docs/results-frame-cost.md`, Idle).

Reproduce: `benches-competitive/competitors.sh`, `just stages`,
`benches --bin invalidation`. Every build in `benches-competitive` passes
`--locked` since M43/T43.12: its `Cargo.lock` had drifted from its
manifests at M30 and each rebuild rewrote it; `scripts/check_locks.sh`
now refuses a stale one.

## 6. What the benchmark found

Two defects, both real, both fixed, neither visible to any existing
gate — because every gate here draws a handful of labels and both only
appear at hundreds.

### 6.1 Text was shaped even when culled — 46×

`Canvas::render_impl` tested every command against the damage rect
before drawing it, **except text**, which was shaped and rasterised
whatever the rect said; only its individual *glyphs* were clipped
afterwards. On a 3 000-row list that is 3 000 shaping calls a frame for
the ~40 rows an 800 px viewport can show.

| | before | after |
|---|---:|---:|
| `+render (full)` | 7 315.8 µs | **158.6 µs** |
| `+render (damage)` | 7 304.0 µs | **73.6 µs** |

Damage had been buying **nothing** on a text-heavy frame, because the
expensive half ignored it.

### 6.2 Measuring text rasterised it — 6.4×

`FontMetrics::measure` called `FontStack::glyphs` and kept only its
`Size` — discarding a `Vec` of freshly rasterised coverage bitmaps.
fontdue has no glyph cache, so **every layout pass rasterised every
glyph it then threw away**.

| | before | after |
|---|---:|---:|
| all-rows `layout` | 8 228.8 µs | **1 299.6 µs** |
| all-rows `+paint` | 8 736.0 µs | **1 392.3 µs** |
| one-row `layout` | 23.0 µs | **18.7 µs** |

`measure_run` does the same width and height arithmetic — lifted
verbatim, so the two cannot disagree about a box — without the raster.

### 6.3 And one that was not a defect

The first `observe` measurement read **46% slower on layout**, which
would have been a striking finding about the dev surface. It was a cold
run. Repeating it five times showed `observe` within noise of the
default build on every stage, its whole cost being the per-frame journal
and audit. **That is why nothing in this file comes from a single run.**

---

## 7. Re-measured 2026-09-22 — and the arm was lying

Run because M29 re-opened the question and five milestones (M25–M30)
had landed since §5b's sweep of 2026-09-08. Same machine, same
governor, same harness, `./competitors.sh`.

### The finding is about the harness, not the frameworks

The first run said fulgurite had regressed **22% on paint** since
2026-09-05. It had not. `refactor(M30): one crate owns the widgets`
(`6052492`) added `features = ["observe"]` to the *unconditional*
dependency line of `benches-competitive/arms/frame/Cargo.toml`, so the
**plain** arm was compiled with the widgets' observability methods in —
the one thing that arm exists to be free of, given there is a second
arm beside it for exactly that comparison.

Bisected, with the arm rebuilt at each point:

| commit | layout | +paint | idle floor |
|---|---:|---:|---:|
| `aed779d` — the commit before M30 | 14.7 µs | 33.1 µs | 49.4 µs |
| `6052492` — the widget move | 21.1 µs | 46.6 µs | 63.6 µs |
| with the feature moved to where it belongs | **14.5 µs** | **32.3 µs** | **49.1 µs** |

**Two wrong explanations were measured and discarded before the right
one**, which is the only reason this is in the file rather than a
guess. First: `Style` grew 72 → 80 B and `NodeState` 76 → 84 B in
M27/T27.1, and paint streams one `NodeState` per node, so cache
pressure was the obvious cause. Adding a further **16 B** of padding to
`NodeState` and re-running moved nothing — 41.4 against 41.2 µs. Per-node
bytes are not this frame's cost. Second: a crate boundary blocking
inlining; the arm builds with `lto = true, codegen-units = 1`, and the
fix had nothing to do with the boundary.

**What the observability feature costs when merely compiled in** — no
agent attached, no journal running, nothing asking for a role:

| arm at 3 000 rows | +paint |
|---|---:|
| widgets built without `observe` | **32.3 µs** |
| widgets built with `observe` | 40.2 µs (**+24%**) |
| …and the journal actually running | 112.5 µs |

The feature adds `probe` and `observe` methods to every widget's `Node`
impl. The hypothesis first written here was that `probe`'s body calls
`layout` and so gives it a second call site. **That was the right kind
of cause and the wrong source**, as the attribution below shows. An
application that enables `observe` so an agent *can* attach pays this on
every frame, whether or not an agent ever attaches. The gating policy in
`docs/plan-capabilities.md` is written about runtime cost; this is a
compile-time inclusion cost, which that policy does not cover.

#### Attributed, 2026-09-23 — a vtable, not `probe`

Three builds of the frame arm at 3 000 rows, run interleaved and
**unstripped**, so the symbol table can say what the optimiser did:

| build | layout (µs) | +paint (µs) | `Label::layout` as its own symbol |
|---|---:|---:|---|
| plain | 13.5–14.3 | 30.7–33.1 | no — inlined into `List::layout` |
| `fulgurite-widgets/observe`, no agent | 17.3–19.4 | 38.3–41.1 | **yes**, 0x21b B; `Label::paint` too, 0x118 B |
| the same, with `List::observe`'s one `emit_subtree` call removed | 13.8–14.7 | 31.0–33.0 | no |

Ranges are min–max. The plain and observe rows are over 14 runs each
(8, then 6 beside the third build); the third build is over 6.

**The mechanism.** `List::observe` hands each item to
`observe::emit_subtree`, which walks it as a `&dyn Node`. The coercion
builds `Label`'s vtable, and the vtable holds the addresses of `layout`
and `paint`. Once those addresses are taken, both functions need
standalone copies, and LLVM stops inlining them into `List`'s per-row
loops. `probe` is not involved: `Label` overrides it, and its override
does not call `layout`. Removing that single call site restores the
plain build's frame and the inlining together. `perf` is unavailable on
this machine (`perf_event_paranoid` = 4), so the symbol table stood in
for a profile.

**What this reaches, and what it does not.** The cost is per *row
widget type inside a runtime container*: `List` and `Repeat` reach their
statically typed items through `emit_subtree`. (`Dyn`'s content is
already a `dyn Node` in every build.) A widget on the
derived table already has a vtable in every build: a non-`fuse` derived
container coerces each child to `&dyn Node` in its layout and paint
bodies (the derive's `call_child`), and a leaf's `node(0)` returns
`self` as one, which dispatch reaches in every build. *Corrected
2026-09-23: this first said the derive's `node(i)` does the coercing.
It is a static call; a review found the error.* So the 24% is the frame arm's shape (3 000
`Label`s in one `List`), and the whole-application cost is **not
measured**. `docs/plan-observe-cost.md` owns the fix and the measurement
that scopes it.

#### T35.0 — the baselines, before the fix (2026-09-24)

`just observe-inlining --clock` (`scripts/check_observe_inlining.sh`):
eight interleaved runs of the frame arm; the fast cluster is every run
within 5% of its build's minimum, by rule.

| stage | plain fast cluster | `observe` fast cluster | delta of minima | plain width |
|---|---:|---:|---:|---:|
| layout | 13.50–14.10 µs | 17.30–17.40 µs | **+3.80 µs** | 0.60 µs |
| +paint | 30.60–31.80 µs | 37.80–39.60 µs | **+7.20 µs** | 1.20 µs |

**The grid, which an application is shaped like, shows none of it.**
`just grid` built with `observe` and with `--no-default-features`, eight
runs each; the prediction written before the number was *small*, because
the grid's `BodyRow` is a non-`fuse` derived row whose labels are coerced
by `call_child` in every build.

| arm | with `observe` | without |
|---|---|---|
| `bound` | 36.67–37.14 µs | 37.83–38.24 µs (two slow-cluster runs set aside) |
| `mark_all` | 57.71–59.38 µs (one slow run set aside) | 60.36–60.77 µs |

The build *with* `observe` came out faster, which is not an effect: it is
code alignment, Phase D's second lesson — two arms that disagree about
one quantity are a fact about the arms. **So the frame arm's cost belongs
to a list of leaves**, and T35.1 is justified by that shape, not by a
claim about every application.

#### T35.1 and T35.2 — after the fix (2026-09-24)

`List` and `Repeat` now reach their rows through `Node::observe_walk`,
which `leaf_common!` and the derive override with a static walk. **The
symbol gate is green on both arms.** The same statistic:

| stage | plain fast cluster | `observe` fast cluster | delta of minima | plain width |
|---|---:|---:|---:|---:|
| layout | 13.50–14.10 µs | 13.40–14.00 µs | −0.10 µs | 0.60 µs |
| +paint | 30.60–31.40 µs | 30.30–31.00 µs | −0.30 µs | 0.80 µs |

**The frame arm's compiled-in cost is gone** — both deltas are inside
the plain build's own width. The grid, which paid nothing measurable
before the fix, pays nothing after: `bound` 36.30–36.97 µs with
`observe` against 35.66–37.97 µs without, `mark_all` 56.69–58.95 against
58.25–58.70 (slow-cluster runs set aside). **So the fix is worth the
frame arm's +3.80 µs of layout to a list of leaves, and nothing to an
application shaped like the grid** — which is the scoping T35.2 exists
to write down.

### One row of N changes — the matched stopping point, no raster

| arm | 100 | 1 000 | 3 000 |
|---|---:|---:|---:|
| **fulgurite** (layout + display list) | **1.7** | **11.2** | **32.3** |
| GTK 4.14.5 (measure only) | 8.8 | 41.0 | 112.2 |
| iced 0.14 | 15.6 | — | 290.1 |
| Qt 6.4.2 (natural update) | 23.6 | 101.9 | 304.8 |
| masonry 0.4 (Xilem's widget layer) | 32.9 | — | 896.3 |
| egui | 36.7 | — | 812.3 |
| Lumen (memoized) | 66.7 | — | 734.6 |
| Lumen | 87.5 | — | 1 447.4 |
| Lumen + semantics | 101.4 | — | 1 737.3 |

At 3 000 rows: **9.0× iced, 9.4× Qt, 25.2× egui, 27.8× masonry, 44.8×
Lumen.** GTK measures and never paints, so it belongs against
fulgurite's `layout` alone — 1.2 / 5.3 / 14.5 µs — a **7.7×** gap at
3 000.

fulgurite's own stages, for reference: idle floor 1.6 / 16.5 / 49.1
µs; `+render (damage)` 13.4 / 32.1 / 73.5; `+render (full)` 189.2 /
200.5 / 229.4. A full-frame churn at 3 000 rows is 1 364 µs of layout
and 1 477 with paint — every row's text replaced, which is the workload
§2 describes.

### Full frame — every row of N changes

The workload that denies every framework its text cache. **Two arms
cannot answer it**: `vs_toolkits` has no churn group for masonry and
neither does `vs_egui`, so Xilem and egui are absent here rather than
quietly folded into the point table's ranking.

| arm | 100 | 3 000 |
|---|---:|---:|
| **fulgurite** (layout) | **42.7** | **1 333.7** |
| **fulgurite** (layout + display list) | **46.1** | **1 446.8** |
| GTK 4.14.5 (set + measure) | 459.8 | 14 311.6 |
| iced 0.14 | 585.2 | 17 608.0 |
| Qt 6.4.2 (set + layout) | 688.2 | 20 472.8 |
| Qt 6.4.2 (set + layout + paint) | 968.9 | 20 848.2 |
| Lumen | 1 584.1 | 15 932.0 |

At 3 000 rows: **12.2× iced, 14.4× Qt, 11.0× Lumen**, and 10.7× GTK
compared layout-to-layout, since GTK's arm measures and never paints.

**The margin is a third of what the point workload shows, and that is
the honest reading of both.** On a one-row change fulgurite is 9–45×
ahead because nobody else has a tree that can decline to rebuild itself.
When all 3 000 strings are new, everybody shapes 3 000 strings and no
tree architecture helps — what is left is the text path and the
rasteriser. A framework can lead one of these axes and be ordinary on
the other; quoting only the flattering one is the easiest way to mislead
with true numbers.

GTK's bench5 arm also reports a sustained frame time its point arm
cannot: **27.18 ms at 3 000 rows** against a 16.67 ms vsync floor, and
20.13 ms at 100 — not vsync-bound at either size, i.e. missing frames on
this workload.

### Both backends, and what the comparison above does *not* depend on

**Every row in both tables stops before rasterisation**, so the CPU/GPU
choice moves none of them. That is what makes the comparison possible at
all: Qt and GTK rasterise to pixels, iced and Xilem to a GPU surface,
egui to a texture, and a matched stopping point is the only place the
seven can be put on one axis.

fulgurite's own backends are measured against each other on the same
`DisplayList` in `docs/results-gpu.md` §1 (re-run 2026-09-22): **17.6×
at 4K**, with the crossover at 3–5% surface damage regardless of command
count. `benches-competitive/arms/raster` is the only arm here that
rasterises on both sides; composing its figures onto the tables above
would be mixing two different scenes, which is why it is cited rather
than added as a column.

### The control, and what actually moved

Every foreign arm is within a few percent of §5b's 2026-09-08 numbers,
which is what makes the fulgurite comparison meaningful rather than
a story about the machine:

| arm, 3 000 rows | 2026-09-08 | 2026-09-22 |
|---|---:|---:|
| iced | 287.9 | 290.1 |
| Qt (natural update) | 300.6 | 304.8 |
| masonry | 889.8 | 896.3 |
| egui | 779.1 | 812.3 |
| Lumen (audit off) | 1 400.5 | 1 447.4 |
| GTK | 126.5 | 112.2 |
| **fulgurite** | **37.4** | **32.3** |

**fulgurite is 9–14% faster than it was**, across all three sizes
(1.9 → 1.7, 13.0 → 11.2, 37.4 → 32.3), which is M26 Phase B's
optimizations arriving. Nothing regressed.

### Idle RSS and distributable size

| arm | idle RSS | size |
|---|---:|---|
| **fulgurite** | **24.7 MB** | 2.8 MB exe + 0.2 MB in 1 lib |
| fulgurite (lean) | — | 2.6 MB exe + 0.2 MB in 1 lib |
| Qt 6.4.2 | 46.5 MB | 0.0 MB exe + **70.1 MB in 45 libs** |
| Slint | 68.3 MB | 14.8 MB exe + 2.0 MB in 9 libs |
| GTK 4.14.5 | 136.9 MB | 0.0 MB exe + 32.1 MB in 65 libs |
| iced 0.14 | 196.2 MB | 10.7 MB exe + 0.2 MB in 1 lib |
| Xilem | 321.3 MB | 10.8 MB exe + 0.2 MB in 1 lib |

The shape is unchanged from §3 and §4: the Rust GPU-backed toolkits
carry a wgpu device and its shader pipeline in RSS, and the C++ ones
carry their library set on disk instead.

### What this run is worth

The ranking did not change and was not the point. **The run's output was
a harness defect that would have made every future comparison wrong**,
and it was found only because the foreign arms held still while ours
appeared to move. A benchmark whose control arms are all in the same
repository as the thing being measured cannot do that.

## 8. The current measurement

This section is the one to quote. Everything between the two markers
below is written by `just compare` (`benches-competitive/compare.sh`),
which builds every arm at the commit checked out, measures them, and
replaces the block with that commit's figures, its SHA and the date.
The ratios in it are computed from the same run and are not typed.
T92.100 re-runs it at M92's close (`docs/plan-goal-fixes-d06e7bec.md`).

### What changed since §7, in the harness

- **The headline row is `Host::pump_with`** under the host's default
  invalidation strategy, which the arm prints. Every earlier ratio in
  this document divides by a loop the arm assembles from the passes
  (layout, then paint into a display list). No application runs that
  loop. An application runs the host's pump, which also drains input,
  runs the bindings, owes the arena cascade, consults the invalidation
  strategy and diffs the frame for damage. The hand-assembled row is
  still printed beside it, and it is the one §1 to §7 describe.
- **The pump row's application binds every row.** Its `update` compares
  each row's text with the model and writes on a difference, as a
  generated binding does, so the step is O(N) on a frame where one row
  changed. It is hand-written, so the host cannot know where it wrote
  and marks the whole tree. An application whose one changing label is a
  `#[bind]` marks one node instead (`docs/results-damage-precision.md`);
  that arm is `just grid`, and it is not this table.
- **The foreign harnesses are in this repository**, under
  `benches-competitive/foreign/`, copied from the Lumen checkout this
  document used to read them from. `foreign/Cargo.toml` records where
  each file came from and the licence check. The toolkits are not
  vendored: the Rust ones are pinned by the two lock files there, at the
  versions the 2026-09-22 run used, and GTK and Qt are the system's.
- **The Lumen arms skip by name** when there is no Lumen checkout. Lumen
  itself cannot be vendored. `just compare-smoke` runs every arm once
  with the Lumen paths pointing at an empty directory, and
  `just check-extra` runs that, so the harness cannot rot unseen.
- **Slint has a frame arm** (`foreign/apps/slint-frame`), written for
  this run. Slint's public headless path rasterises: one call on its
  minimal software window re-evaluates, lays out and draws the dirty
  region with Slint's software renderer. There is no stop between
  layout and pixels. So its row is in a table of its own, beside the
  fulgurite and Qt rows that also rasterise what changed, and it is not
  in the matched table. Nobody who knows Slint's internals has reviewed
  the harness.
- **GPUI has a frame arm and a size arm** (`foreign/gpui/`, M102/T102.17,
  the owner's request of 2026-12-15), GPUI 0.3.0 from crates.io, pinned
  by its own `Cargo.lock` and built by the newer compiler its
  `rust-toolchain.toml` names (GPUI has no MSRV and fails on 1.94). Its
  row is **in the matched table**: the timed span is the state change and
  `Window::draw` -- the view's `render` builds N row elements, taffy lays
  them out, prepaint and paint walk every one and paint inserts each
  glyph's sprite into the window's `Scene` -- and stops before
  `present()`, so nothing is rasterised into a surface and nothing reaches
  a GPU. It runs headless on GPUI's own test platform, which draws a dirty
  window at the end of every update with the same `window.draw(cx)`
  GPUI's Linux frame callback calls. **That platform's default text system
  is a stub** (`NoopTextSystem`, equal advances, nothing shaped): the trap
  `vs_iced.rs` names for iced's null renderer. The arm replaces it with
  `CosmicTextSystem`, the cosmic-text/swash system GPUI's Linux platform
  installs, over the system's face, and asserts it: row 1's line has as
  many glyphs as characters and unequal advances, and its laid-out width
  is that shaped line's (the stub fails it at 9.60..9.60 px). It also
  asserts that each timed frame ran `render` exactly once and that a probe
  frame laid out N rows with height. **Against GPUI**: the list is one
  view with N children, where a GPUI application would use
  `uniform_list` and lay out only the visible rows; no arm here
  virtualises. **For GPUI**: its line-layout cache reuses the previous
  frame's shaped lines, so in the one-row workload only the changed row is
  shaped again (iced keeps paragraphs in its tree and fulgurite memoises
  measurement, so this is every arm's case); paint resolves glyphs
  through a sprite atlas the warm-ups already filled; and it drops a
  primitive outside the 800 px window from the scene after resolving it.
  Nobody who knows GPUI's internals has reviewed the harness.
- **GTK's window opens on the display it is given.** The runner used to
  default to `:0`. It now refuses to pick one.
- **Idle RSS is recorded only where this machine can give it.** GTK,
  Slint, iced, Xilem, GPUI and Lumen render through GL or wgpu, so their
  resident size is the GPU driver's as much as their own. The recipe
  measures them only when the reference GPU's driver is loaded, and
  since 2026-11-28 (R-g-close-81) puts a figure in the GPU's column
  only when the arm's pid is in the driver's process list on all three
  launches; otherwise the row reads "not on the card" with the figure
  beside it, which is that other renderer's.

### How stale §7 was

§7 was measured at `cb00b43e` on 2026-09-22. By `git rev-list --count
cb00b43e..d06e7bec` the reviewed commit was 838 commits later (the
review's "611" does not reproduce by this count or by the 549 of them
that touch `crates/`), and the commit this task started at, `aaa8fb8e`,
was 858.

<!-- compare:begin -->
<!-- Written by `just compare` (benches-competitive/compare_render.py) from one
     measurement. Do not edit between the markers: re-run the recipe. -->

**Measured 2026-12-15 at `b0ce7b3a`**, by `just compare`. Intel(R) Core(TM) i9-14900K, governor `powersave`, GTK 4.14.5, Qt 6.4.2, display `:73`. One-minute load 0.90 at the start, 0.96 after the fulgurite arms and 1.12 at the end.

Each cell is microseconds: the lowest of the arm's runs, with the highest in brackets. fulgurite's arms have 8 runs, interleaved; every other arm has 8. A run is a minimum of 200 iterations (fulgurite, GTK, Qt, Slint, GPUI) or criterion's median of 20 samples (iced, masonry, egui, Lumen).

### One row of N changes: the matched stopping point, no raster

| arm | 100 | 1 000 | 3 000 | runs |
|---|---:|---:|---:|---:|
| **fulgurite, `Host::pump_with` (what an application runs)** | **3.1 (3.3)** | **22.5 (23.9)** | **66.8 (69.6)** | 8 |
| fulgurite, hand-assembled layout + display list | 1.7 (1.8) | 12.7 (14.5) | 37.3 (40.2) | 8 |
| fulgurite, hand-assembled layout | 1.1 (1.2) | 5.9 (6.5) | 16.9 (18.1) | 8 |
| GTK (measure only) | 8.0 (19.4) | 38.9 (57.4) | 107.0 (108.9) | 8 |
| iced | 14.8 (15.8) | 91.2 (93.3) | 279.5 (288.7) | 8 |
| GPUI (update + `Window::draw`, no present) | 79.2 (80.9) | 623.8 (718.5) | 1 936.8 (2 367.5) | 8 |
| Qt (natural update) | 21.4 (21.8) | 90.9 (96.8) | 274.8 (279.7) | 8 |
| masonry (Xilem's widget layer) | 30.4 (31.1) | 256.9 (273.6) | 837.7 (855.0) | 8 |
| egui | 35.0 (35.7) | 248.5 (252.7) | 739.0 (758.6) | 8 |
| Lumen (memoized) | 62.9 (63.8) | 251.4 (255.1) | 672.8 (696.0) | 8 |
| Lumen | 82.5 (83.4) | 485.0 (493.7) | 1 354.3 (1 386.2) | 8 |
| Lumen + semantics | 93.5 (95.1) | 589.2 (603.3) | 1 645.0 (1 690.1) | 8 |

At 3 000 rows, each arm's lowest over fulgurite's lowest:

| arm | against `Host::pump_with` | against the hand-assembled loop |
|---|---:|---:|
| iced | **4.2×** | 7.5× |
| GPUI | **29.0×** | 51.9× |
| Qt (natural update) | **4.1×** | 7.4× |
| masonry | **12.5×** | 22.5× |
| egui | **11.1×** | 19.8× |
| Lumen (memoized) | **10.1×** | 18.0× |
| Lumen | **20.3×** | 36.3× |

GTK's arm measures and never paints, so it belongs against fulgurite's `layout` alone: 6.3× at 3 000 rows.
`Host::pump_with` is 1.79× the hand-assembled loop on the same tree.

### Full frame: every row of N changes

| arm | 100 | 1 000 | 3 000 | runs |
|---|---:|---:|---:|---:|
| **fulgurite, `Host::pump_with`** | **36.5 (38.3)** | **386.5 (409.7)** | **1 233.7 (1 292.7)** | 8 |
| fulgurite, hand-assembled layout + display list | 36.7 (39.7) | 394.7 (401.6) | 1 200.6 (1 263.2) | 8 |
| fulgurite, hand-assembled layout | 32.8 (36.1) | 356.8 (364.1) | 1 086.9 (1 149.7) | 8 |
| GTK (set + measure) | 373.2 (392.7) | 3 795.7 (3 941.4) | 11 608.2 (11 792.9) | 8 |
| iced | 551.1 (562.0) | 5 584.2 (5 639.5) | 16 763.0 (16 913.0) | 8 |
| GPUI (update + `Window::draw`) | 578.4 (592.8) | 5 682.5 (5 768.6) | 18 376.4 (18 690.9) | 8 |
| Qt (set + layout) | 622.0 (661.5) | 6 313.6 (6 462.0) | 19 098.1 (19 346.6) | 8 |
| Qt (set + layout + paint) | 870.7 (914.0) | 6 633.5 (6 770.5) | 19 468.1 (19 680.7) | 8 |
| Lumen | 1 495.3 (1 519.4) | 5 551.8 (5 622.0) | 15 213.0 (15 651.0) | 8 |

At 3 000 rows against `Host::pump_with`: iced 13.6× (14.0× the hand-assembled loop); GPUI 14.9× (15.3× the hand-assembled loop); Qt (set + layout) 15.5× (15.9× the hand-assembled loop); GTK 9.4× (9.7× the hand-assembled loop); Lumen 12.3× (12.7× the hand-assembled loop).

### The control: the same arms on 2026-09-22

§7's figures beside this run's, at 3 000 rows, one row changing. The foreign arms' versions are pinned, so their column is what the machine and the display moved by; fulgurite's is that and 800-odd commits.

| arm | 2026-09-22 (§7) | this run | this run / §7 |
|---|---:|---:|---:|
| fulgurite, hand-assembled layout + display list | 32.3 | 37.3 | 1.15 |
| fulgurite, hand-assembled layout | 14.5 | 16.9 | 1.17 |
| GTK (measure only) | 112.2 | 107.0 | 0.95 |
| iced | 290.1 | 279.5 | 0.96 |
| Qt (natural update) | 304.8 | 274.8 | 0.90 |
| masonry | 896.3 | 837.7 | 0.93 |
| egui | 812.3 | 739.0 | 0.91 |
| Lumen | 1 447.4 | 1 354.3 | 0.94 |

The foreign arms run at 0.90 to 0.96 of their §7 figures.

### One row of N changes, with the changed pixels rasterised

A different stopping point from the tables above, and the only one Slint has.

| arm | 100 | 1 000 | 3 000 | runs |
|---|---:|---:|---:|---:|
| **fulgurite, `+render (damage)`** | **6.0 (6.3)** | **26.2 (29.9)** | **72.7 (78.2)** | 8 |
| fulgurite, `+render (full)` | 63.9 (67.1) | 80.3 (85.0) | 118.4 (125.5) | 8 |
| Qt (natural update + paint) | 194.6 (202.5) | 282.4 (301.5) | 512.0 (517.0) | 8 |
| Slint (update + render of the damage) | 1 024.8 (1 409.1) | 11 921.9 (12 003.9) | 39 964.5 (40 393.8) | 8 |
| Slint, every row changes (update + render) | 2 774.1 (2 927.5) | 20 551.4 (20 809.1) | 64 112.8 (64 627.0) | 8 |

At 3 000 rows against fulgurite's `+render (damage)`: Qt 7.0×, Slint 549.7×.

### fulgurite's own rows

| arm | 100 | 1 000 | 3 000 | runs |
|---|---:|---:|---:|---:|
| `pump: idle` (`Host::pump_with`, nothing changed) | 0.2 (0.2) | 1.4 (1.6) | 4.3 (4.8) | 8 |
| `idle (floor)` (the hand-assembled loop, nothing changed) | 1.7 (3.5) | 18.0 (19.8) | 54.6 (59.4) | 8 |
| `+paint` with `observe` compiled in | 1.8 (1.8) | 12.8 (14.6) | 37.5 (40.5) | 8 |
| `+paint +observe` (the journal running) | 3.3 (3.6) | 31.1 (35.0) | 94.7 (100.0) | 8 |

### The rasteriser against `vello_cpu`

`vello-cpu-arm --features simd,threads`, 16 vello threads, milliseconds, the same scene on both sides (`docs/results-vello.md` says what the arm is).

| canvas | Mpx | fulgurite | vello_cpu | vello / fulgurite | runs |
|---|---:|---:|---:|---:|---:|
| tally window | 0.23 | 0.37 (0.39) | 0.29 (0.33) | 0.78× | 8 |
| 720p | 0.92 | 0.71 (0.91) | 0.88 (1.11) | 1.24× | 8 |
| 1080p | 2.07 | 0.86 (0.95) | 2.03 (2.19) | 2.36× | 8 |
| 1440p | 3.69 | 1.13 (1.15) | 3.95 (7.42) | 3.50× | 8 |
| 4K | 8.29 | 1.71 (1.97) | 8.43 (12.21) | 4.93× | 8 |

### Idle RSS and distributable size

| arm | idle RSS | size |
|---|---:|---|
| **fulgurite** | 17.4 MB | 3.1 MB exe + 0.2 MB in 1 shared libs |
| fulgurite (lean) | 16.9 MB | 2.5 MB exe + 0.2 MB in 1 shared libs |
| Qt | not on the card (97.7 MB; listed on 0 of 3 launches) | 0.0 MB exe + 70.1 MB in 45 shared libs |
| Slint | not on the card (120.4 MB; listed on 0 of 3 launches) | 14.8 MB exe + 2.0 MB in 9 shared libs |
| GTK | not on the card (207.8 MB; listed on 0 of 3 launches) | 0.0 MB exe + 32.2 MB in 65 shared libs |
| iced | 213.0 MB | 10.7 MB exe + 0.2 MB in 1 shared libs |
| Xilem | 335.1 MB | 10.8 MB exe + 0.2 MB in 1 shared libs |
| GPUI | not on the card (6.2 MB; listed on 0 of 3 launches) | 8.0 MB exe + 0.2 MB in 1 shared libs |
| Lumen | 168.4 MB | 16.7 MB exe + 28.1 MB in 66 shared libs |

**"Not on the card"**: the reference GPU's driver was loaded, but the arm's process was not in its process list on every launch, so it drew with something else: another GL (a nested X server gives Mesa's software GL whatever the card) or the CPU (Qt's widgets on the desktop's X server). The figure beside it is that renderer's, not the GPU's.

<!-- compare:end -->

### Reading it

The figures are in the block above and are not repeated here, so that a
re-run cannot leave this prose behind.

- **Quote the `Host::pump_with` column.** The second ratio column is the
  one §1 to §7 quoted, and it is against a loop no application runs.
- **fulgurite's hand-assembled rows are slower than §7's while every
  control arm is faster.** The control table shows it: the foreign arms'
  versions are pinned and they all moved one way, and fulgurite's two
  rows moved the other. So the framework's layout and paint on this arm
  cost more than they did on 2026-09-22, by more than the table's last
  column says. Which of the commits between spent it was not bisected.
  It is filed as a finding for M92's speed phase and is not explained
  here.
  **Read again 2026-11-21 by M92/T92.100 (R-g-close-13), and confirmed.**
  The frame arm's own binary at `cb00b43e` (the September run's commit,
  its bench lock re-resolved offline) and at the closing code, eight
  interleaved invocations a side, at a load of 3.4 falling to 2.6
  (LOADED by the plan's rule): `layout` 12.90 / 13.00 / 13.60 µs against
  18.00 / 19.00 / 19.10 (min / median / max), `+paint` 29.00 / 29.40 /
  31.40 against 36.60 / 38.25 / 38.70, the spreads apart. `+render
  (damage)` moved less, 67.3 against 72.5 median, and `ALL rows: +paint`
  the other way, 1,379.6 against 1,243.0. **It was not bisected**: by the
  time the bisect began, another agent's busy loops held the load at 70,
  and its first step read 39 µs for a row that is 19 quiet. The loss
  stands as recorded and is not attributed.
- **The 2026-11-21 block's SHA was rewritten by hand once** (that block is
  superseded by T100.41's, below): the run measured `a66707e2`, which was rebased to `6cbbc9eb` before it landed, onto commits that changed no code the arms build (`git diff --stat` of `crates/*/src`, `fixtures`, `examples` and `benches-competitive` between them is empty).
- **The 2026-11-21 run, at `6cbbc9eb`, is the most loaded in this
  document** (the block now holds T100.41's run, below). The one-minute load
  was 25 at its start and 72 at its end, from other work on the machine
  (on the owner's instruction the run was not held for a quiet machine).
  Every figure in the block above is LOADED. The pinned controls read
  0.93 to 1.01 of September's, so the foreign arms' ratios moved by less
  than the load suggests; Lumen's memoized arm, which ran last, at the
  highest load, read 1.7 times its §7 figure, and its row is not to be
  quoted.
- **The machine line changed.** `/proc/cpuinfo` named an i9-14900K on
  2026-11-18. The method section above, and every other results
  document, says i9-13900KF. The owner confirmed on 2026-11-22 that the
  CPU was replaced a few days before, so every figure from 2026-11-18 on
  is the i9-14900K's and every earlier one the i9-13900KF's. The control
  arms are what makes the two runs comparable at all, and they are why
  the table exists.
- **Slint's row is large, and has had no second reader.** Its cost grows
  with N on a one-row change, so it is layout and not the raster of one
  row. A Slint application would use its virtualised list, which this
  comparison denies every arm. Treat the ratio as the cost of that rule
  on Slint until someone who knows Slint has read the harness.
- **The display was an Xephyr server under software GL.** The matched
  rows stop before any pixel and do not depend on it. Qt's and Slint's
  rasterising rows are CPU work too. GTK's sustained-frame figure and
  every idle RSS but fulgurite's do depend on it, and are left out.
- **Load.** The 2026-11-18 run started under 1.0 and the load rose
  while the Lumen arms ran. The 2026-11-21 run in the block was LOADED
  throughout (the bullet on it above).
- **The machine line** (R-g-close-14): it reads i9-14900K again on
  2026-11-21. The change from the i9-13900KF the older documents name is
  the one the bullet above dates: the owner confirmed on 2026-11-22 that
  the CPU was replaced a few days before 2026-11-18, so every figure from
  that date on is the i9-14900K's (M100/T100.40 made this bullet and the
  method section agree with that confirmation;
  `docs/results-review-d06e7bec.md` §2 asked it).

### T100.41: the 2026-12-12 run, and fulgurite beside `6cbbc9eb`

M100/T100.41 (`docs/plan-review-fixes-fc924cb5.md`) re-ran both recipes
after M100's last close: the block above was `just compare` at `f8dec078`,
and §9's block `just compare-embedded` at `71bfd436` (both blocks now hold
T101.12's runs, below). The arms build
the same code at both (`f8dec078` changed the vello arm's harness and
docs only). **The first attempt could not run**: the vello arm had not
built since M63/T63.6 widened `DisplayList::shadow`, and no gate built it
(R-o-close-15, `docs/results-review-fc924cb5.md` §7; `just compare-smoke`
builds it since `8fc559a8`).

**The block's run was quiet for fulgurite's arms**: load 0.99 at the
start, 1.21 after fulgurite's arms and 2.28 at the end, the rise from a
virtual machine of the owner's. The foreign arms' figures moved by the
machine alone, since their versions are pinned (the control table).

**fulgurite beside the commit §8 last measured.** The block is one commit,
so it cannot say what M93 to M100 cost. That is read from the frame arm's
own binary at `6cbbc9eb` and at `f8dec078`, interleaved run by run (eight
runs a side, `<bin> <n> 200`, as `competitors.sh run` invokes it), and
judged by the timing rule `docs/results-consumers.md` states (median
within +10% of the baseline's in the session, p90 within +25%). Two
sessions were taken, at a load of 3.10 falling to 1.99 and of 1.43 to
1.45, and they agree to within 4 points on every row below. The second:

| row, one row of 3 000 changing | `6cbbc9eb` median (p90) | `f8dec078` median (p90) | median | p90 | holds |
|---|---:|---:|---:|---:|---|
| **`pump (Host)`** | 67.85 (68.30) | 70.80 (71.40) | +4.3% | +4.5% | yes |
| `layout` | 19.00 (19.30) | 17.45 (17.60) | −8.2% | −8.8% | yes |
| `+paint` | 38.50 (38.60) | 42.30 (43.00) | +9.9% | +11.4% | yes, by 0.1 point |
| `+render (damage)` | 72.75 (73.10) | 86.05 (86.60) | +18.3% | +18.5% | **no** (median) |
| `+paint +observe` (the observe build) | 79.40 (80.00) | 94.75 (95.60) | +19.3% | +19.5% | **no** (median) |
| `ALL rows: pump (Host)` | 1,289.70 (1,303.60) | 1,302.45 (1,327.50) | +1.0% | +1.8% | yes |

At 1 000 rows the same rows read `+paint` +11.9%, `+render (damage)`
+16.0% and `+paint +observe` +21.8% (medians), and `pump (Host)` +4.3%.
**The headline an application runs holds; three stage rows do not.**

**Where it was spent.** The observe build of the frame arm at every
milestone close from `6cbbc9eb` to `f8dec078`, five interleaved runs at
3 000 rows, medians in µs (one session, load about 3):

| close | `pump (Host)` | `+paint` | `+paint +observe` | `+render (damage)` |
|---|---:|---:|---:|---:|
| `6cbbc9eb` (M92) | 67.8 | 38.7 | 79.7 | 73.1 |
| `37d8f21a` (M93, M62) | 68.3 | 38.8 | 79.5 | 73.3 |
| `2bd17701` (M63) | 72.3 | 43.4 | 89.0 | 78.5 |
| `4259113b` (M64, M94 to M97) | 71.7 | 42.4 | 88.4 | 77.9 |
| `7bbd0fbe` (M98) | 71.2 | 42.0 | 87.9 | 83.6 |
| `d2dba34f` (M99) | 72.2 | 43.0 | 95.4 | 85.0 |
| `f8dec078` (M100) | 72.4 | 43.1 | 95.5 | 85.2 |

Three steps and no drift: **M63** (`+paint` +12%, the pump +4 µs: the
closes between hold its figures), **M98** (`+render (damage)` +7%) and
**M99** (`+paint +observe` +8%). Each falls on a milestone whose changes
reach every node's paint (M63's `Style`, 84 to 108 B on a host, and
the shadow's offset and colour, `docs/results-style-capabilities.md`;
M98d's non-finite checks on every raster; M99a's container signing in the
observe walk), but the bisect stopped at milestone closes and no single
commit is named. **This is an open item for the next round**, not a
finding of R9 and not an `R-o-close` member (T100.41's rule).

**§9, the embedded arm**, against its previous run (`e15046bc`,
2026-12-04): fulgurite's `.text` 38,718 → 39,188 B (+470), its first-frame
stack 2,384 → 2,424 B (+40), everything else unchanged, LVGL's column
identical. LVGL's image is 2.06× fulgurite's (2.08× before).

### T101.12: the 2026-12-14 run, and fulgurite beside `6cbbc9eb`

M101/T101.12 (`docs/plan-measured-regressions.md`) re-ran T100.41's
recipes after M101's close (`just ci-verify 0ccb4b0a`): the block above
is `just compare` at `1b70adcf`, and §9's block `just compare-embedded` at
the same commit. Both recipes stamped the run "with 1 uncommitted files",
which was this document, being rewritten by `just compare`; the stamp was
cut by hand, since no arm builds it. **The block's run was quiet for
fulgurite's arms** (load 0.99 at the start, 1.52 after them). Against
iced and Qt, `Host::pump_with` is 4.2× and 4.1× at 3 000 rows, one row
changing.

**fulgurite beside `6cbbc9eb`**, the frame arm's two builds at both
commits interleaved run by run (eight runs a side, `<bin> <n> 200`), as
T100.41 did, judged by the timing rule (`docs/results-consumers.md`; the
`+paint +observe` median at plus 15% since the owner's ruling of
2026-12-13). **Two methods were taken, and they disagree in their
spread, not in their centre.**

*Pinned to P-core 2*, M101's own method (T101.8 to T101.10), three
sessions at a load of 0.67 to 1.12. The sessions agree to within 1.2
points on every row below. The second:

| row, one row of 3 000 changing | `6cbbc9eb` median (p90) | `1b70adcf` median (p90) | median | p90 | holds (three sessions) |
|---|---:|---:|---:|---:|---|
| **`pump (Host)`** | 67.75 (67.90) | 70.15 (71.30) | +3.5% | +5.0% | yes, +3.3 to +3.6% |
| `layout` | 19.00 (19.10) | 18.10 (18.20) | −4.7% | −4.7% | yes |
| `+paint` | 38.40 (38.70) | 39.95 (40.60) | +4.0% | +4.9% | yes, +4.0 to +5.2% |
| `+render (damage)` | 72.75 (73.20) | 78.10 (78.50) | +7.4% | +7.2% | yes, +7.2 to +7.4% |
| `+paint +observe` (the observe build) | 79.70 (80.30) | 89.05 (89.50) | +11.7% | +11.5% | yes at +15%, +11.7 to +12.5% |
| `ALL rows: pump (Host)` | 1,277.65 (1,283.00) | 1,284.55 (1,287.70) | +0.5% | +0.4% | yes |

At 1 000 rows, pinned, every row holds in all three sessions: `+paint`
+2.3 to +4.6%, `+render (damage)` +6.1 to +6.5%, `+paint +observe` +12.2
to +12.6% (p90 up to +19.7%, under its +25%), `pump (Host)` +2.4 to +3.3%.
**At 100 rows `+paint +observe` reads +14.5%, +12.5% and +18.5%**: 2.70
to 2.80 µs against 3.15 to 3.20, a fixed 0.4 µs a frame on a row the
harness prints in 0.1 µs steps. The row times `Agent::frame_done` alone,
which only the `observe` build (`fulgurite-agent`, an optional
dependency) compiles, as T101.10 found for applications; the ruling cited
3 000 and 1 000 rows only, and **the owner ruled on 2026-12-14 that the
100-row reading is covered by it**: an `agent`-only cost, accepted as
measured, not a firing.

*Unpinned*, T100.41's method, five sessions, the second LOADED (4.89 to
3.02) and the others at 0.46 to 1.38. Medians at 3 000 rows unless named:

| row | s1 | s2 (LOADED) | s3 | s4 | s5 | quiet sessions holding |
|---|---:|---:|---:|---:|---:|---|
| `pump (Host)` | +5.2% | +1.6% | +2.8% | +3.4% | +5.8% | 4 of 4 |
| `+paint` | +7.4% | −1.7% | +4.0% | +4.0% | +6.7% | 4 of 4 |
| `+render (damage)` | +11.6% | +2.8% | +7.4% | +8.2% | +10.4% | 2 of 4 |
| `+render (damage)`, 1 000 rows | +8.4% | +8.8% | +2.2% | +8.4% | +11.4% | 3 of 4 |
| `+paint +observe` | +8.2% | +15.7% | +12.1% | +15.5% | +15.6% | 2 of 4 |
| `+paint +observe`, 1 000 rows | +10.2% | +12.3% | +13.1% | +11.4% | +20.0% | 3 of 4 |
| `+paint +observe`, 100 rows | +17.0% | +14.3% | +16.4% | +10.7% | +18.5% | 1 of 4 |

Every p90 of these rows holds in every session. The rule written before sessions 4 and
5 were taken was that a row holds if it holds in most quiet sessions, so
by it **two rows at 3 000 rows do not hold unpinned**: `+render (damage)`
and `+paint +observe`, each two of four. The same rows pinned sit 2.6 and
2.5 points under their ceilings with a spread of 0.2 and 0.8 points. The
unpinned spread, up to 9 points between quiet sessions on one row, is
wider than the margin the rule tests. The likely cause, not shown here,
is the scheduler placing a run on an E-core. **The owner ruled on
2026-12-14 that the frame arm is judged pinned** (`docs/results-consumers.md`,
"The timing rule"), so the pinned table is T101.12's verdict: **T100.41's
three stage rows are fixed, and every row at 1 000 and 3 000 rows holds.**
The unpinned sessions are kept as the evidence for the ruling.

**§9, the embedded arm**, against T100.41's run (`71bfd436`): unchanged,
byte for byte (`.text` 39,188 B, first-frame stack 2,424 B; LVGL's image
2.06× fulgurite's).

### M102's close: the 2026-12-15 run, and fulgurite beside `6cbbc9eb`

M102 (`docs/plan-cleanup-m102.md`) ran both recipes after its close
(`just ci-verify b0ce7b3a`): the block above is `just compare` at
`b0ce7b3a` on `:73`, and **it is the first block with GPUI** (T102.17).
GPUI's update and `Window::draw` cost 1,936.8 µs at 3,000 rows, one row
changing: 29.0× `Host::pump_with`, beside iced's 4.2× and Qt's 4.1×. A
first run of the block was taken on the desktop's `:0` against the
owner's rule and discarded unread into this document.

**fulgurite beside `6cbbc9eb`** (`just frame-beside 6cbbc9eb`, pinned to
P-core 2 as the owner ruled, eight runs a side): **every judged plain row
holds**. `layout` reads −7.4% and −6.0% at 1,000 and 3,000 rows,
`+paint` +3.1% and +3.2%, `+render (damage)` +5.9% and +5.8%, `pump
(Host)` +2.2% and +2.6%.

**`+paint +observe` is over its +15% ceiling** at 1,000 rows (+26.1%) and
3,000 (+24.8%), an `agent`-only row (`observe`). `just stage-bisect
00e49034 b0ce7b3a "+paint +observe" 3000` names one commit: **T102.3**
(`92ad0b58`), +20.7 µs (+23%) beside its own good build, every commit
before it within 0.5 µs. T102.3 made the per-frame audit read every
materialized arena row's stats (W1013, W1014). Its first form also kept
the rows out of line, which T102.20 (`0c9118c5`) fixed; what is left at
the close is +10.2 µs (+11.5%) beside M102's base, about 3.4 ns a row on
the 3,000 rows this arm's `List` materializes. **The owner accepted the
cost (2026-12-16)**: the row is judged at plus 30% median and plus 35%
p90 now (`docs/results-consumers.md`, "The timing rule"), and these
samples hold under it.

### Idle RSS on the reference GPU — 2026-11-27

The block's "not measured" column, taken for the arms that can give it
here. At `6d538179` with the NVIDIA driver loaded (RTX 4070, driver
580.178.04), the block's method (`foreign/measure.sh rss`: `VmRSS` 4 s
after launch, median of three), the arms the 2026-11-21 run built, on
`DISPLAY=:73`, a private Xephyr display, load average 1.3. Each launch
was also asked which driver it mapped and whether `nvidia-smi` lists it,
since a display decides which GL a process gets:

| arm | idle RSS | drew on | launches (kB) |
|---|---:|---|---|
| iced | **214.6 MB** | the RTX 4070 (Vulkan; `nvidia-smi` lists 23 MiB) | 252,252 / 219,784 / 219,676 |
| Xilem | **337.0 MB** | the RTX 4070 (Vulkan; 296 MiB) | 412,588 / 344,800 / 345,080 |
| Lumen | **170.1 MB** | the RTX 4070 (Vulkan; 21 MiB) | 205,788 / 173,744 / 174,136 |
| Qt | not measured | Mesa's software GL (no NVIDIA library mapped, not listed) | — |
| GTK | not measured | Mesa's software GL (NVIDIA's libraries mapped, the process not listed) | — |
| Slint | not measured | Mesa's software GL (no NVIDIA library mapped, not listed) | — |
| fulgurite, for scale | 18.1 MB | the software canvas | 18,528 / 18,424 / 18,520 |

- **The three GL arms cannot be measured on Xephyr.** A nested X server
  offers GL through Mesa, so Qt, GTK and Slint draw with llvmpipe there
  whatever card is in the machine (Qt idled at 97.5 MB, GTK at 209.7 and
  Slint at 122.2: software GL's figures, not recorded in the GPU's
  place). They need the desktop's NVIDIA X server, where a window cannot
  be kept off the monitor the owner reads; they are left for a run on it
  (taken 2026-11-28, on the owner's approval, with the windows moved off
  that monitor: the next subsection).
- **`just compare` would have recorded them wrong on this display.** Its
  gate was that `nvidia-smi` succeeds, which it does whatever GL a launch
  got, so a run on `:73` wrote Mesa's figures into the GPU's column. The
  table above asked each process instead. Fixed 2026-11-28
  (R-g-close-81): the recipe now asks each process too, and on `:73`
  marks Qt, GTK and Slint "not on the card" while keeping iced's figure
  (`compare.sh rss ARM...` prints just those rows).
- The block above is not rewritten: the frame rows in it are the
  2026-11-21 run's, and these are another commit's.

### Qt, GTK and Slint on the desktop's NVIDIA X server — 2026-11-28

The three arms the table above could not give. At `0b842cea` with
R-g-close-81's `measure.sh` (`bd3fb1b8`; no arm's
code differs from `6d538179`'s), same RTX 4070 and driver 580.178.04,
the same method (`foreign/measure.sh rss` with `MEASURE_ON_CARD=1`:
`VmRSS` 4 s after launch, median of three, and each launch looked for in
`nvidia-smi`'s process list) on `DISPLAY=:0`, the desktop's own X
server. Every window was moved onto the monitor the owner does not read
(`scripts/drive_window.sh`'s position, 40,40 on the non-primary DP-0;
Qt also asked for it with `-qwindowgeometry`), and `xwininfo` put all
18 of them at (40, 72), on that monitor. Two readings, a minute apart;
one-minute load 2.65 falling to 1.95 over the first and 1.43 to 1.24
over the second, so both are LOADED by the plan's rule, though by
little:

| arm | idle RSS | drew on | readings (MB) |
|---|---:|---|---|
| Qt | **46.6 MB** | the CPU: Qt's widget raster (no GL driver mapped, not listed on 0 of 3 launches) | 46.6 / 46.6 |
| GTK | **133.6 MB** | the RTX 4070 (GL; listed on 3 of 3, 7 MiB) | 133.7 / 133.6 |
| Slint | **65.2 MB** | the RTX 4070 (GL; listed on 3 of 3, 4 MiB) | 65.6 / 65.2 |

- **Qt does not draw on the card at all here.** A `QWidget` window paints
  with Qt's raster engine, and on the desktop's server the process maps
  no GL driver; on Xephyr it maps Mesa's `libgallium`, which is where its
  97.5 MB came from. So Qt's 46.6 MB is the CPU figure, not a GPU one,
  and `just compare` would print it as "not on the card" beside the
  figure. It matches September's 46.5 MB (§7).
- GTK and Slint agree with §7's 136.9 MB and 68.3 MB to within a few
  per cent, on a different CPU.
- Against the table above (iced 214.6, Xilem 337.0, Lumen 170.1 MB, on
  `:73` but drawing on the card), and fulgurite's software canvas at
  18.1 MB, every row of the column is now a measured figure.

## 9. The embedded arm: fulgurite against LVGL on one device

Added by M92/T92.49 (R-g-critic-1's embedded half; owner decisions D5
and D16, `docs/plan-goal-fixes-d06e7bec.md` §4). Everything between the
markers below is written by `just compare-embedded`
(`benches-competitive/lvgl/run.sh`, which is the method), and `just
compare-embedded-smoke`, in `check-extra`, runs every assertion and
writes nothing.

**The device and the scene.** Both images are built for
`thumbv7em-none-eabihf` and run under qemu's `mps2-an386` board with
`fwq`'s memory map, the board `just stack` uses. The scene is
`firmware_partial`'s: the device tree (a title, a box, a one-line text
field, two buttons at the ends of a row, a check box, a radio, a switch
and a bound label) on a 320 by 240 RGB565 panel with no framebuffer, an
8-row line buffer, and the session of "Partial update, assembled" in
`docs/results-embedded.md`: the first frame, the bound label from 0 to 1,
the field's caret shown, and a frame in which nothing changed. LVGL is
v9.6.0, vendored and checked file by file against the release
(`benches-competitive/lvgl/vendor.sh` has the pin and the licence). It
draws in **fulgurite's own face**, the baked DejaVu Sans at 16 px and 8
bits a pixel, converted to LVGL's font format and held to the face byte
for byte by `fixtures/embedded/tests/lvgl_face.rs`. That the two draw
the same scene is checked: after the session each panel's ink must lie
within a pixel of the other's, each way.

**What differs, and cannot be made not to:**

- **The compilers.** fulgurite is Rust on the gated `size` profile
  (opt-level "z", fat LTO, one codegen unit); LVGL is C with
  `arm-none-eabi-gcc -Os -flto` and section garbage collection, LVGL's
  own advice for size. Each is its language's smallest ordinary build.
- **The configuration.** LVGL has every widget the scene does not use
  turned off, one pixel format, no theme and no OS
  (`benches-competitive/lvgl/lv_conf.h` says why each line), and keeps
  its defaults otherwise: argument checks on, asserts off, flex layout,
  the observer. Without a theme each widget's look is set as local
  styles, which LVGL allocates from its pool; a themed build would carry
  the theme in flash instead.
- **The face's rounding.** LVGL's format holds an advance to a sixteenth
  of a pixel and the line height and baseline to whole pixels, where
  fulgurite's are `f32`; glyphs land at different sub-pixel pens, which
  is why the exact pixel count that differs is large while no ink is
  stray.
- **RAM is counted the way each holds it.** fulgurite keeps no statics
  and no heap: its figure is the tree, the session's `InputState` and
  `Boundaries<16>`, `Streaming<18>` and the line buffer, as `fwq` prints
  them. The session's two were left out until M96/T96.18
  (R-j-embedded-4), which put the ratio at 1.13 where the table's is
  now. LVGL keeps its objects in a pool its
  configuration reserves (32 KB here): its figure is the pool's
  high-water mark after the session, its other statics and the line
  buffer, and the reservation is printed beside it.
- **No time.** qemu is not cycle-accurate and this machine's qemu has no
  instruction-count plugin, so a frame time read here would be the
  emulator's. A frame time needs the board.

<!-- embedded:begin -->
<!-- Written by `just compare-embedded` (benches-competitive/lvgl/run.sh) from one
     measurement. Do not edit between the markers: re-run the recipe. -->

**Measured 2026-12-14 at `1b70adcf`**, by `just compare-embedded`: fulgurite's `firmware_partial` and `fwq` on the `size` profile, LVGL v9.6.0 with arm-none-eabi-gcc 13.2.1 at `-Os -flto`, both under qemu 8.2.2 `-M mps2-an386`. Bytes, except the pixel rows.

| | fulgurite | LVGL 9.6.0 | LVGL / fulgurite |
|---|---:|---:|---:|
| flash: `.text` | 39,188 | 95,216 | 2.43 |
| flash: `.rodata` | 12,464 | 11,226 | 0.90 |
| **flash: the image** | 51,668 | 106,450 | 2.06 |
| the face, in it | 10,530 | 9,866 | 0.94 |
| **flash less the face** | 41,138 | 96,584 | 2.35 |
| **RAM the session holds** | 10,032 | 10,952 | 1.09 |
| stack: the first frame | 2,424 | 4,000 | 1.65 |
| stack: the label change | 2,304 | 2,784 | 1.21 |
| stack: the caret shown | 2,424 | 2,980 | 1.23 |
| **px sent: the label change** | 209 | 378 | 1.81 |
| px sent: the caret shown | 7,653 | 496 | 0.06 |
| px sent: the first frame | 76,800 | 76,800 | 1.00 |
| px sent: nothing changed | 0 | 0 | - |

fulgurite's RAM is the tree 3,656 B, the session's input and invalidation state 304 B, `Streaming<18>` 952 B and the line buffer 5,120 B, with no statics and no heap. LVGL's is its pool's high-water mark 5,180 B (4,412 B still held after the session, of a 32,768 B pool the configuration reserves), 652 B of other statics and the line buffer 5,120 B. LVGL's start (`lv_init`, the display and the tree) uses 1,196 B of stack and its first frame 4,000 B; fulgurite's first frame of the same tree, the whole panel through the same partial path into its line buffer, is 2,424 B (its cold frame, a layout and a hash with nothing rasterised, is 1,328 B, and is not the matched quantity). After the session fulgurite's panel holds 0 px of ink with none of LVGL's within a pixel, and LVGL's 0 px with none of fulgurite's (bound 16 each way); 856 px differ exactly, most of them glyphs placed at different sub-pixel pens, and fulgurite inked 5,148 px to LVGL's 5,113.
<!-- embedded:end -->

### Reading it

Each row's ratio is in the table; this says what is behind the rows.

- **Flash is where the two differ most, and the face is not why.** The
  face is the same bytes on both sides and within a kilobyte in each
  image, and "flash less the face" is the frameworks against each other.
  By symbol, LVGL's image carries its whole software draw unit whatever
  the scene draws (the image decoder, arcs, triangles and lines are all
  linked, reached from its draw dispatch), and its object model's
  event, style and scroll machinery. fulgurite's
  carries what the tree's paint calls, plus retention's hashing body for
  every `Painter` method (`docs/results-embedded.md`, "Partial update,
  assembled", has that share).
- **RAM is close, and held differently.** fulgurite's figure is four
  type sizes, fixed at compile time. LVGL's is a high-water mark in a
  pool the firmware reserves up front, so what a product reserves is the
  pool, with its fragmentation, not the mark.
- **Stack.** LVGL uses more for each update and for the first frame,
  and its first frame comes within a hundred bytes of the 4 KB row
  `docs/results-embedded.md` holds fulgurite's firmware to. **The first
  frame row is the matched quantity since M95/T95.19** (R-i-embedded-3):
  until then the paragraph set fulgurite's cold frame (a layout and a
  hash into a `Checksum`, nothing rasterised) beside LVGL's rendered
  first frame, which showed a 3.1x advantage where the matched one is the
  table's.
- **Pixels.** Both send the whole panel once and nothing for a frame in
  which nothing changed. For the label change fulgurite sends fewer: its
  retention sends the changed command's box, LVGL its refresh area for
  the label. **The caret is the one row LVGL wins outright.** Showing it
  adds a command, and `Streaming` answered any change in a frame's length
  with the whole panel until M92/T92.66 (R-g-close-48,
  `docs/results-review-d06e7bec.md` §7): 76,800 px at `2b4b6e63`. It
  compares position by position now, so the caret costs every command
  after it in the stream, about a tenth of the panel, where LVGL
  invalidates the field's own area. Alignment as `Incremental` does it
  would send the caret's box and double `Streaming`'s slots, which its
  rustdoc refuses for RAM.
- **What it does not say.** Nothing about time, nothing about a board, a
  themed LVGL or LVGL's other draw back ends, and nothing about another
  scene. One scene of ten widgets is the size of a status screen; a
  larger tree may move every row.

## What is not measured here, and why

- **Slint's row is not a matched row.** Its frame arm, added by
  M92/T92.1, stops after rasterising the damage because Slint has no
  earlier public stopping point. §8 says where it sits.
- **No mobile arm.** Every arm in §1 to §8 is an x86-64 desktop arm.
  The embedded arm is §9's, under an emulator: flash, RAM, stack and
  pixels, and no time.
- **Xilem's view layer.** `masonry` is its widget/layout half and the
  part with a headless driver. A full Xilem frame also diffs a view
  tree, so its row understates it — stated because it is the asymmetry
  that flatters masonry.
- **GPU rasterisation.** Every arm here is CPU. iced via `tiny_skia`,
  masonry stopped before vello's GPU pass, Qt via `QWidget::render`,
  fulgurite via its own software canvas. No arm gets a GPU
  advantage, and none of these numbers describe a GPU frame.
- **The rasteriser, until 2026-09-09.** Every arm above stops at a
  display list, which is right for comparing *frameworks* and means none
  of them says anything about the renderer underneath. `docs/results-vello.md`
  adds the arm that does: our software canvas against `vello_cpu`, both
  rasterising the same scene. It is also the first arm this project
  loses — below 1 Mpx, to a worker heuristic rather than to the
  rasteriser.
- **Real applications.** A 3 000-row flat list is not how any competent
  application in *any* of these frameworks builds a long list — all of
  them have virtualized containers, and none is used here, on purpose,
  so that the arms are shaped identically. Lumen's report makes the same
  disclaimer and it applies unchanged.
