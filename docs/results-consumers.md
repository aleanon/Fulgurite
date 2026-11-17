# Results: the five consumers, as they are today

**Measured 2026-11-18 at `aaa8fb8e`** (M92/T92.5,
`docs/plan-goal-fixes-d06e7bec.md`). The goal says the framework can be
"tailored to its intended use by the consumer". Until this document
nothing measured a consumer of each kind. This is the baseline: five
archetypes, each built from an artifact that already exists, each
quantity beside its ceiling or the words "no baseline".

**Three of the five cannot be built as specified today.** That is the
finding, and the table records it in the task's words ("does not start",
"no feature drops it", "draws no pixels") beside the nearest build that
does exist. T92.100 re-measures this table at M92's close, and the
plan's stop rule (§3) reads it.

**This document owns** the crate counts, the idle RSS, the clean build
time and the input latency below, and the gpu build's `.text`. Every
other figure is cited from the document that owns it, in the same row.

## How each figure was taken

`just consumers` (`scripts/consumer_builds.sh`) prints every desktop
figure here. It is a record and not a gate.

- **The artifact** for the three desktop archetypes is
  `examples/minimal`, built alone (`-p minimal`, one cargo invocation
  per feature set), on Cargo's default release profile. That is the
  column `docs/results-embedded.md` ("The profile a consumer ships")
  calls `release`, and the one every gate judges on through M92's
  group 0.
- **Crate count** is K2's method (`docs/plan-iced-roadmap.md`, K2)
  applied to the application: `cargo tree -p minimal -e normal --prefix
  none`, `(*)` markers stripped, deduplicated. It counts the application
  and the widgets crate, so it reads three above the same count taken on
  `fulgurite-winit` (96).
- **Idle RSS** is `VmRSS` four seconds after start, the median of three
  launches, which is `docs/results-gpu.md` §5's method.
- **Input latency** is `app.perf`'s `last.input_latency_ns`, the maximum
  over five clicks in one launch (the quantity `scripts/ui_check.py`
  judges), over eight launches. A default build has no agent endpoint,
  so this one figure is read from `examples/minimal` built with
  `fulgurite-winit/agent` and `fulgurite-widgets/observe`. Each launch
  asserts that all five clicks landed (the label reads "clicked 5
  times"); with the click aimed at the label instead, that assertion
  fires by name.
- **Clean build time** is the wall time of `cargo build --release -p
  minimal` into an empty target directory, 32 jobs, three times.
- **The display** was an Xephyr server (`DISPLAY=:73`) inside a headless
  weston, so no compositor paced a present and no input device was
  involved: the click is the agent's. The latency below is the
  framework's share and not input-to-photon.
- **Load.** The two timings waited for a one-minute load under 1.0. The
  latency run started at 0.94 and ended at 1.03. The three builds each
  started under 1.0.

## The table

| archetype | built from | quantity | measured | ceiling | holds |
|---|---|---|---:|---:|---|
| small MCU UI | `firmware_interactive` | `.text` | 64,504 B (`docs/results-embedded.md`, "The four firmwares", `release`) | 81,920 B (80 KB) | yes |
| | | RAM for the tree | 16.8 KB per 100 nodes (`docs/results-embedded.md`, headline table) | 24 KB per 100 nodes | yes |
| | | stack, cold frame | 1,296 B (`docs/results-embedded.md`, headline table) | 4,096 B | yes |
| | | pixels drawn | **draws no pixels** | no baseline | — |
| Android app | nothing | package size | **does not start** | no baseline | — |
| | | first frame | **does not start** | no baseline | — |
| | | resident memory | **does not start** | no baseline | — |
| X11-only kiosk | `examples/minimal`, default (**no feature drops it**) | `.text` | 2,859,238 B | under 2,859,238 B | **no** (equal) |
| | | crate count | 99 | under 99 | **no** (equal) |
| | | idle RSS | 27,576 kB (26.9 MB) | under 27,576 kB | **no** (equal) |
| GPU-only desktop | `examples/minimal --features gpu` (**no feature drops it**) | `.text` | 6,825,126 B | under 2,859,238 B | **no** (2.39×) |
| | | crate count | 135 | under 99 | **no** (+36) |
| | | idle RSS, GPU in use | **not measured** | under 27,576 kB | — |
| default desktop | `examples/minimal` | `.text` | 2,859,238 B (`docs/results-embedded.md`, "The desktop") | 2,916,422 B | yes |
| | | crate count | 99 | 99 | yes |
| | | idle RSS | 27,576 kB (26.9 MB); launches 27,476 / 27,592 / 27,576 | 28,127 kB | yes |
| | | clean build time | 10.2 s median; 10.1 to 10.3 s | no baseline | — |
| | | input latency | 0.704 ms median; 0.573 to 0.860 ms | 0.860 ms | yes |

## What each row means

### Small MCU UI

The three thresholds are the ones `docs/results-embedded.md` already
states, and all three hold. D15 moves the gates to the `size` profile at
the start of group 1; that document's "The proposed size-profile budget"
has the figures this row moves to (36,992 B against 46 KB).

**It draws no pixels.** Every firmware paints into the fixture's
`Checksum`, a `Painter` that folds each command into a number. No
rasteriser and no display target exists below `std` (R-g-emb-1,
`docs/results-review-d06e7bec.md`), so the 80 KB ceiling prices no
pixel-producing code. T92.43 is the first task that draws; this row
moves to `firmware_partial` then, and its pixel ceiling is written when
that task first measures.

### Android app

**It does not start.** The window's event loop is built without an
Android application handle, and no entry point accepts one (R-g-mob-1). There is no
package, so there is no size, no first frame and no resident memory.
The nearest thing that exists is `just mobile-check`, which type-checks
each crate for `aarch64-linux-android` and links nothing. T92.50's
example is the artifact for this row. It has no baseline, so its
ceilings are written when T92.50 first measures.

### X11-only kiosk

**No feature drops it.** The window crate takes winit and softbuffer
with their default features and forwards none (R-g-feat-2, R-g-deps-1),
so a consumer who will only ever run on X11 cannot say so. The nearest
build is the default desktop itself, which is why all three figures
equal the default's and none is under it.

What a kiosk carries and does not use, counted in the default graph by
`just consumers`: 12 Wayland and client-toolkit crates, 4 DRM crates and
2 `tiny-skia` crates (the client-side decoration stack's rasteriser),
beside the 5 X11 crates it needs. T92.20 adds the features; this row is
rebuilt with them then.

### GPU-only desktop

**No feature drops the software presenter**, so the nearest build *adds*
the GPU to the default instead of replacing anything: softbuffer and
fontdue are both still in its graph (R-g-raster-11, R-g-deps-7). Its
`.text` is 2.39 times the default's and it has 36 more crates. T92.22
adds the feature; this row is rebuilt with it then.

**Its idle RSS with the GPU in use was not measured.** The reference
GPU's driver was not loaded on 2026-11-18 (`nvidia-smi` fails and only a
software Vulkan adapter enumerates), and a software rasteriser's
footprint is not recorded in the GPU's place. Two readings stand beside
the gap:

- The same gpu build forced onto the software canvas
  (`FULGURITE_BACKEND=software`) idles at 28,180 kB (27.5 MB; launches
  28,180 / 28,172 / 28,204), 604 kB over the default build. That is what
  the compiled-in and unused GPU code costs resident.
- The last reading on the reference GPU is `docs/results-gpu.md` §5's
  199.3 MB, taken 2026-09-07 on an earlier build. It is not a figure of
  this commit.

**The RSS ceiling on this row cannot be met by trimming alone.** The
task sets every trimmed desktop's ceiling "strictly under the default
desktop's figure". By `docs/results-gpu.md` §5 an opened GPU context
costs about 174 MB resident, which no feature of this framework removes.
So a GPU-only build can come under the default on `.text` and on crate
count, and not on RSS. T92.22 and T92.100 should judge this row's RSS
against the gpu build before the feature, at the same commit, and the
plan should say so.

### Default desktop

All five quantities are measured. `.text` is the row
`scripts/check_minimal_size.sh` already holds to 2% either way, and the
ceiling here is that gate's upper edge.

The latency is 0.86 ms at worst over 40 clicks. The first click of a
launch was the slowest in six of the eight launches.

## The ceilings, and where they come from

Set in the commit that recorded the baseline, as T92.5 states.

- **Default desktop.** `.text` and idle RSS at the baseline plus 2%,
  rounded down: 2,916,422 B and 28,127 kB. Input latency at its
  eight-run maximum: 0.860 ms.
- **Crate count: 99**, the baseline. The task names no ceiling for it. A
  count has no spread, so its ceiling is the count.
- **Clean build time: no baseline is set as a ceiling.** The task names
  none, and the figure is this machine's as much as the code's.
- **The two trimmed desktops**: strictly under the default desktop's
  figure at the same commit, on every quantity. Today that is under
  2,859,238 B, under 99 crates and under 27,576 kB.
- **The MCU row**: the thresholds `docs/results-embedded.md` states.
- **Android**: no baseline. Written when T92.50 first measures.

## What this does not show

- Nothing here ran on a device, a phone, a Wayland compositor that
  paces presents, Windows or macOS.
- The latency is taken on a build with the agent compiled in, which is
  not the binary whose `.text` and RSS are in the same row.
- The idle RSS is under Xephyr. `docs/results-gpu.md` §5 read 25.6 MB
  for the same example on the desktop's own X server on 2026-09-07; the
  two differ in date, build and display, and the 1.3 MB between them is
  not attributed.
