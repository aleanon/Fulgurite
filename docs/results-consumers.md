# Results: the five consumers, at M92's close (2026-11-21)

> **A dated record, not the current state** (M95/T95.19, R-i-embedded-5).
> It was titled "as they are today", and its newest table is M92's close
> at `cd910692`: M62-M64 have landed since, so a figure here is that
> commit's. The current ones are owned elsewhere: the firmware `.text`
> by `docs/results-embedded.md`'s headline, `Style` and `NodeState` by
> `docs/results-style-capabilities.md` (K63.1, Q2) and
> `crates/fulgurite/tests/cursor.rs`, and the RAM row on a 100-node
> tree by `docs/results-embedded.md` (M95/T95.29). Every verdict below
> still holds within its ceiling on those.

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

## At M92's close (T92.100, 2026-11-21)

**Re-measured 2026-11-21 at `cd910692`** by M92/T92.100, with the
recipes this document names (`just consumers count size rss latency
build`, `scripts/check_text.sh`, `just stack`, `just compare-embedded`),
and the Android row by T92.50's method, by hand. The code measured is
that of every later commit of the task, which changed docs and scripts
only. **This section owns the figures in its table**, as "The table"
below owns the baseline's; the baseline's table is kept as it was.

**The load never fell under 1.0 for long.** The owner's desktop kept the
one-minute load between 2 and 11 all session. Each clean build started
under 1.0 (the consumers script waits for it), so the build times are
quiet. **The input latency and the Android first frame are LOADED**: the
latency ran at a load of 2.6 to 2.0 after ten minutes' wait, the Android
launches at 8.5 to 11.3 (T92.50's own were at 7 to 9).

| archetype | quantity | baseline (T92.5, or the task that first measured) | ceiling | at the close | holds |
|---|---|---:|---:|---:|---|
| small MCU UI | `.text`, `firmware_interactive`, `size` (the gated profile since D15) | 36,992 B (`docs/results-embedded.md`, "The proposed size-profile budget") | 47,104 B (46 KB) | 35,208 B | yes |
| | `.text`, the same, `release` (the baseline's column; gates nothing since D15) | 64,504 B | 81,920 B | 56,706 B | yes |
| | RAM for the tree | 16.8 KB per 100 nodes | 24 KB per 100 nodes | 16.8 KB (`Style` 84 B and `NodeState` 88 B at `cd910692`, as `crates/fulgurite/tests/cursor.rs` then asserted; since M63 it asserts `Style` 108 B on a host, 104 B on the target, and `NodeState` is 96 B: `docs/results-style-capabilities.md`) | yes |
| | stack, cold frame | 1,296 B (`release`) | 4,096 B | 1,288 B (`size`, `just stack`) | yes |
| | pixels drawn | draws no pixels | 7,680 px sent for a label change (T92.43's bound, `docs/results-embedded.md`, "Partial update, assembled") | `firmware_partial` draws: 209 px sent for the label change, of a 76,800 px panel (`docs/results-competitive.md` §9) | yes |
| Android app | package size | 852,323 B | 869,369 B | 864,611 B | yes |
| | first frame, by the timing rule (2026-11-22) | `977284d2` beside it: median 181 ms, p90 200 ms | median 199 ms, p90 250 ms | at `c2f8a505`: median 172.5 ms, p90 203 ms; max 376 ms, not judged (LOADED, 7.8 to 20.2) | **yes** |
| | resident memory | PSS 39,003 kB | PSS 39,783 kB | PSS 37,000 kB median (36,954 to 37,064); RSS 117,628 kB | yes |
| X11-only kiosk (`x11,software`) | `.text` | 1,506,038 B | under the default, 2,865,142 B | 1,498,902 B (−47.7%) | yes |
| | crate count | 57 | under 92 | 57 | yes |
| | idle RSS | 16,256 kB | under 17,604 kB | 16,280 kB (16,276 / 16,404 / 16,280) | yes |
| GPU-only desktop (`desktop,gpu`) | `.text` | 6,353,942 B | under the default, 2,865,142 B, as T92.5 wrote it; under the gpu build with the presenter, 6,838,598 B, as T92.22 asks | 6,679,030 B | no as written; **yes** against the gpu build (−159,568 B) |
| | crate count | 118 | under 92 as written; under 130 against the gpu build | 126 | no as written; **yes** against the gpu build (−4) |
| | idle RSS, GPU in use | not measured | the gpu build with the software presenter, 190,392 kB on the RTX 4070 (2026-11-27) | 190,076 kB (223,440 / 190,076 / 190,048), at `6d538179` on the RTX 4070 ("The GPU row on the reference GPU", below) | **yes** (−316 kB) |
| default desktop | `.text` | 2,859,238 B | 2,916,422 B | 2,865,142 B | yes |
| | crate count | 99 | 99 | 92 | yes |
| | idle RSS | 27,576 kB | 28,127 kB | 17,604 kB (17,604 / 17,640 / 17,484) | yes |
| | clean build time | 10.2 s | no baseline | 10.2 s median; 9.8 to 10.3 s | — |
| | input latency, by the timing rule (2026-11-22) | `aaa8fb8e` beside it: median 0.394 ms, p90 0.745 ms | median 0.433 ms, p90 0.931 ms | at `c2f8a505`: median 0.4145 ms, p90 0.778 ms; max 1.895 ms, not judged (LOADED, 9.5 to 11.5) | **yes** |

- **The two timings are judged by the timing rule since 2026-11-22**
  ("The timing rule", below), on the owner's instruction, and both hold.
  The two rows above replaced these, which are kept as the history: at
  `cd910692` the input latency read 0.770 ms median and **2.460 ms** max
  of eight launches' worst clicks (LOADED) against a ceiling of 0.860 ms,
  the baseline's single worst click; and the first frame **178 ms**
  median of three launches (153, 178, 208; LOADED, 8.5 to 11.3) against
  156 ms, T92.50's largest of three. **Both were over, and the gate went
  to the owner.** The latency's eight launches read 0.939, 0.717, 0.749,
  0.790, 0.637, 0.386, 2.460 and 0.871 ms: one launch carried the excess
  (two of its five clicks at 2.46 and 2.38 ms). **Re-measured beside
  their baseline commits, the baseline commits themselves read over both
  old ceilings**, so those ceilings were facts about the day they were
  taken, not about the code.
- **The GPU-only row is judged against the gpu build with the presenter**,
  as T92.22's note below asks, since no trimming can bring a build that
  holds the GPU renderer under the software-only default. Its idle RSS
  with the GPU in use was not measured at the close: the NVIDIA driver
  was not loaded (`nvidia-smi` fails), so only lavapipe enumerated, and a
  software rasteriser's footprint is not recorded in the GPU's place. The
  gpu build forced onto the software canvas idles at 18,200 kB (18,200 /
  18,220 / 18,148), 596 kB over the default. **It was measured on
  2026-11-27** on the RTX 4070 and holds against the gpu build ("The GPU
  row on the reference GPU", below).
- **The windowing sets' clean build times**, owed since T92.20
  ("Clean build time, by windowing set" below): X11 only 8.1 s median
  (8.1 to 8.4), Wayland only 8.3 s (8.1 to 8.3), both without the
  clipboard 9.8 s (9.5 to 10.1), beside the default's 10.2 s. Three
  builds each, each started under a load of 1.0.
- **Other sets, the same commit:** Wayland only 1,660,806 B and 69
  crates, both servers without the clipboard 2,290,678 B and 78 crates,
  the default with `gpu-vulkan` 6,377,142 B and 128 crates, the gpu-only
  build with `gpu-vulkan` 6,216,902 B and 124 crates. The decorations
  cost +385,104 B over the default without them (2,480,038 B), and
  `kms` +26,016 B. The default set before T92.20 (the default with
  `kms`) idles at 17,576 kB.
- **The default's idle RSS fell 36%** from the baseline, most of it
  Phase A's font work (T92.11's and T92.12's figures are in
  `docs/results-text.md`); "The X11-only kiosk" below has T92.20's own
  comparison.
- **The Android package** is `cargo apk build -p mobile --lib --release
  --target x86_64-linux-android`, signed with the debug key
  (cargo-apk's release-keystore variables), no agent: 864,611 B, the library
  2,281,880 B uncompressed. Launches on the AVD `fulgurite-mobile-drive`
  after a force-stop, `am start -W`'s TotalTime, `dumpsys meminfo` 5 s
  after. The first frame's row is `just consumers first-frame` since
  2026-11-22, the same package and quantity over twenty launches.
- Measured on the machine whose `/proc/cpuinfo` names an i9-14900K, as
  every figure M92 took (`docs/results-review-d06e7bec.md` §2).

## At M100's close (T100.41, 2026-12-12)

**Re-measured 2026-12-12 at `71bfd436` and `f8dec078`** (the same code:
`f8dec078` changed the comparison harness and docs only) by M100/T100.41,
with `just consumers count size rss latency first-frame` and `just
mobile-drive`. The two timings were each taken **beside M92's closing
commit `c2f8a505`**, interleaved launch by launch, so their ceilings are
that build's own figures in the session plus the timing rule's
tolerances. The M92 table above is kept as it was; this section owns the
figures below.

| archetype | quantity | at M92's close | ceiling | at M100's close | holds |
|---|---|---:|---:|---:|---|
| Android app | package size | 864,611 B | 869,369 B | **930,147 B** | **no**, +60,778 B over |
| | first frame, beside `c2f8a505` | median 172.5 ms, p90 203 ms (beside `977284d2`) | `c2f8a505` in the session: median 171.5 + 10% = 188.65 ms, p90 192 + 25% = 240 ms | median 170.5 ms, p90 189 ms, max 196 ms (not judged); LOADED, 4.5 to 10.7 | yes |
| | the drive (`just mobile-drive`) | passed | — | passes: identity, a real tap (54,214 px over 6 frames), typing and a delete through the platform's input, a HOME round trip, the agent switch cleared | yes |
| X11-only kiosk | `.text` | 1,498,902 B | under the default | 1,571,382 B | yes |
| | crate count | 57 | under 92 | 57 | yes |
| | idle RSS | 16,280 kB | 17,604 kB | 16,420 kB (16,428 / 16,336 / 16,420) | yes |
| GPU-only desktop | `.text` | 6,679,030 B | under the gpu build with the presenter, 6,945,958 B at this commit | 6,783,718 B | yes (−162,240 B) |
| | crate count | 126 | under 130 | 126 | yes |
| | idle RSS, GPU in use | 190,076 kB | 190,392 kB | 189,696 kB (222,668 / 189,696 / 189,316) on the RTX 4070 | yes |
| default desktop | `.text` | 2,865,142 B | 2,916,422 B | **2,938,214 B** | **no**, +21,792 B over |
| | crate count | 92 | 99 | 92 | yes |
| | idle RSS | 17,604 kB | 28,127 kB | 17,600 kB (17,600 / 17,676 / 17,492) | yes |
| | input latency, beside `c2f8a505` | median 0.4145 ms, p90 0.778 ms (beside `aaa8fb8e`) | `c2f8a505` in the session: median 0.471 + 10% = 0.518 ms, p90 0.735 + 25% = 0.919 ms | median **0.182 ms**, p90 0.362 ms, max 1.075 ms (not judged); quiet, 0.81 to 0.90 | yes |

- **Two sizes are over their ceilings, and they are one growth.** Built
  at every milestone close from `c2f8a505` (each `-p minimal` alone, and
  `cargo apk build -p mobile --lib --release`), the default `.text` and
  the package grow at the same closes and nowhere else by much:

  | close | default `.text` | package |
  |---|---:|---:|
  | `c2f8a505` (M92) | 2,865,398 B | 864,611 B |
  | `194263d4` (M93) | 2,865,398 | 864,611 |
  | `37d8f21a` (M62) | 2,884,726 (+19,328) | 880,995 (+16,384) |
  | `2bd17701` (M63) | 2,890,822 (+6,096) | 885,091 (+4,096) |
  | `3377d681` (M64) | 2,906,822 (+16,000) | 897,379 (+12,288) |
  | `7bbd0fbe` (M94 to M98) | 2,923,462 (+16,640) | 913,763 (+16,384) |
  | `d2dba34f` (M99) | 2,934,182 (+10,720) | 926,051 (+12,288) |
  | `219aaa0c`, `f8dec078` (M100) | 2,934,790, 2,938,214 (+4,032) | 930,147 (+4,096) |

  The package moves in 4,096 B steps (the archive's alignment); its
  library grew 2,281,880 → 2,421,056 B. Most of it lands at M62 and M64
  (the `.lss` cascade and parity) and M99 (shaping beyond one script),
  in the shared crates every consumer links; no single commit is named. **This is an open item for the next
  round**, outside Q9's cap (T100.41's rule); no ceiling was moved.
- **The input latency is 2.6× lower than the baseline's in the same
  session**, and lower than any figure above (M92's lone quiet run read
  0.172 ms median; this one 0.182). The session was quiet, which M92's
  beside-runs never were, so the baseline's own 0.471 ms is higher than
  its recorded 0.394; the ceiling is the session's, by the rule.
- **The Android first frame is unchanged** beside `c2f8a505` (−1 ms
  median, −3 ms p90), at a load the owner's virtual machine held at 3 to
  11 (LOADED, both sides alike).
- Sizes are deterministic and are compared with the recorded figures;
  `c2f8a505`'s package rebuilt here is 864,611 B, byte for byte the size
  M92 recorded.

## The size ceilings (M101/T101.3)

**Set 2026-12-13 by the owner's ruling** (M101's Q2 (a),
`docs/plan-measured-regressions.md` §4). The figure is the one after
M101's trims, at `4ef992d0`, and the ceiling is that figure plus 2%, the
rule T92.5 wrote the first ceilings by. **These rows are the gate's
input.** `scripts/check_consumer_sizes.sh` (`just consumer-sizes`, in
`check-extra`) reads the bold figure of each row and fails above it. It
never re-anchors: a ceiling moves only by a ruling recorded here, with its
attribution.

| row | profile | figure at `4ef992d0` | ceiling |
|---|---|---:|---:|
| default desktop `.text` | `examples/minimal`, `release`, built alone | 2,936,534 B | **2,995,264 B** |
| Android package | `examples/mobile`, `release`, signed with the debug key | 930,147 B | **948,749 B** |

**What the ruling bought.** The M92 ceilings were 2,916,422 B and 869,369 B.
At M100's close the two consumers were over them by 21,792 B and 60,778 B
("At M100's close", above), and T101.0 attributed the growth by symbol
(`docs/results-measured-regressions.md`). About 66 KB of the +72 KB of
`.text` is capability that M62 to M100 shipped on purpose: the cascade's
phases, shaping and graphemes, reveal, finiteness and decorations. Nothing
leaked. M101's trims (T101.2) took back 1,680 B of `.text`, 11,720 B of
`.rodata` and 12,920 B of the mobile library. Inside the package that was
986 B before the 4,096 B alignment and none after it, because deflate had
already compressed the tables that were packed.

**The `size` profile, for information** (T101.1, Q4 (a): the ceilings
stay on `release`, like-for-like with every earlier figure). At
`4ef992d0`:
- `examples/minimal` `.text` is 1,761,078 B (−40.0%);
- the Android package is 639,331 B (−31.3%), its library 1,480,288 B.
A consumer that copies the `size` profile (`book/src/embedded.md`) ships
those.

## At M101's close (T101.12, 2026-12-14)

**Re-measured 2026-12-14 at `1b70adcf`** by M101/T101.12, with the
recipes and baselines T100.41 used (`just consumers count size rss
latency first-frame`, `just mobile-drive`), the two timings each beside
`c2f8a505`, interleaved launch by launch. The sizes are judged against
the ceilings above (M101/T101.3), the rest as at M100's close.

| archetype | quantity | ceiling | at M101's close | holds |
|---|---|---:|---:|---|
| Android app | package size | 948,749 B | 930,147 B | yes |
| | first frame, beside `c2f8a505` | `c2f8a505` in the session: median 167.5 + 10% = 184.25 ms, p90 182 + 25% = 227.5 ms | median 165.5 ms, p90 184 ms, max 196 ms (not judged); LOADED, 1.38 to 9.50 | yes |
| | the drive (`just mobile-drive`) | — | passes, 0 panics, 0 ANRs, 0 relaunches | yes |
| X11-only kiosk | `.text` | under the default | 1,569,078 B | yes |
| | crate count | under 92 | 57 | yes |
| | idle RSS | 17,604 kB | 16,456 kB (16,440 / 16,472 / 16,456) | yes |
| GPU-only desktop | `.text` | under the gpu build with the presenter, 6,945,174 B | 6,782,662 B | yes (−162,512 B) |
| | crate count | under 130 | 126 | yes |
| | idle RSS, GPU in use | 190,392 kB | 188,820 kB (188,908 / 188,808 / 188,820) on the RTX 4070 | yes |
| default desktop | `.text` | 2,995,264 B | 2,937,430 B | yes, 57,834 B under |
| | crate count | 99 | 92 | yes |
| | idle RSS | 28,127 kB | 17,676 kB (17,676 / 17,720 / 17,624) | yes |
| | input latency, beside `c2f8a505` | `c2f8a505` in the session: median 0.575 + 10% = 0.632 ms, p90 0.726 + 25% = 0.907 ms | median **0.221 ms**, p90 0.506 ms, max 1.128 ms (not judged); quiet, 0.64 to 0.75 | yes |

- **Both sizes hold.** The default `.text` is 896 B over the ceilings'
  anchor (2,936,534 B at `4ef992d0`), the four code commits since (T101.8,
  T101.9 and its clippy follow-up, and the ellipsis fix `1b4d8a59`); it
  was not attributed further. The package is
  930,147 B, the same 4,096 B-aligned figure as at M100's close: the trims
  saved its library 12,920 B, which the alignment absorbed (above).
- **The input latency is 2.6× under the baseline's** in the same session
  again (0.221 against 0.575 ms median), as at M100's close.
- **The first frame is unchanged** beside `c2f8a505` (−2 ms median), with
  the emulator's own boot driving the load to 9.5 (LOADED, both sides
  alike).

## The timing rule (2026-11-22)

**The rule.** A timing in this document is judged on two figures of
every sample it takes: the **median** and the **90th percentile**
(nearest rank: the ⌈0.9 n⌉-th smallest of n). Each has its own ceiling,
set from the **baseline commit re-measured beside the commit judged**,
interleaved launch by launch in one session: the median at the
baseline's median **plus 10%**, the p90 at the baseline's p90 **plus
25%**. The maximum is printed beside them and **never judged**. A judged
figure over its ceiling fails the recipe by name, with the amount.

**One row has its own ceilings**: the frame arm's `+paint +observe`
stage row is judged at the baseline's median **plus 30%** and its p90 at
**plus 35%** (the owner's ruling of 2026-12-16, accepting M102/T102.3's
per-row audit: +26.1% and +24.8% median at 1,000 and 3,000 rows beside
`6cbbc9eb`, `docs/results-competitive.md` §8, "M102's close"). Until then
it was plus 15% median and plus 25% p90 (the ruling of 2026-12-13).
The row is the agent journal's cost (M99/T99.3's union of each node's ink),
paid only by builds with the `agent` feature, and it reads +11.9% at
3,000 rows and +12.6% at 1,000 beside `6cbbc9eb` after M101's fixes
(`docs/results-measured-regressions.md`, T101.10). At 100 rows it reads
+12.5 to +18.5% (a fixed 0.4 µs a frame), which the owner ruled covered
by this exception on 2026-12-14: the ceiling is judged at 1,000 and 3,000
rows (`docs/results-competitive.md` §8, "T101.12"). Every other row keeps
plus 10%.

**The frame arm is measured pinned** (the owner's ruling, 2026-12-14):
both commits' binaries run on one P-core (`taskset -c 2`), interleaved as
above. Unpinned, quiet sessions of the same two binaries differed by up
to 9 points on one row, against 1.2 points pinned, so an unpinned session
could not tell a +10% ceiling from noise (`docs/results-competitive.md`
§8, "T101.12"). The consumer timings above are whole-process launches
and stay unpinned. **`just frame-beside <base>`** runs it
(`scripts/frame_beside.sh`): both builds of the arm at both commits, eight
runs a side at 100, 1,000 and 3,000 rows, judged at 1,000 and 3,000 by
`scripts/frame_beside_judge.py`, which fails naming each row over its
ceiling.

**Why.** The two ceilings it replaced were each one extreme value: the
latency's was the baseline's single worst click of forty, and the first
frame's the largest of three launches. A ceiling that is a maximum is
exceeded by the next session's one slow sample, which on this machine's
desktop is a scheduler event and not the code: at M92's close one launch
of eight carried the whole latency excess. A median moves with the code
and barely with one sample; a p90 still watches the tail, which is why
it is judged at all. The tail is noisier than the middle, so its
tolerance is wider (25% against 10%). **Interleaving is what makes a
loaded comparison fair**: both commits meet the same load, launch by
launch, so neither is compared with a quieter hour than the other.

**The recipes.** `just consumers latency` keeps every click: ten a
launch over eight launches, 80 samples (T92.5 kept the worst of five a
launch). `just consumers first-frame` is the Android row's, and is new:
`am start -W`'s TotalTime of the release package (no agent, the debug
key) on the AVD `fulgurite-mobile-drive`, twenty launches, each after an
install and a force-stop, so that an interleaved run and a lone one
launch the same way; it exits 77 without the SDK, the image, an NDK,
`/dev/kvm`, cargo-apk, the target or the AVD, and stops its emulator and
its adb server by their pids. Twenty and not eight because with fewer
than ten samples the nearest-rank p90 *is* the maximum. Each takes a
build to run beside it (CONSUMERS_LATENCY_BESIDE with that commit's
launcher, CONSUMERS_FIRST_FRAME_BESIDE; `scripts/consumer_builds.sh`
says how); **with one, the ceilings are that build's own figures in the
session plus the tolerances**, and without one, the recorded ceilings
below. The rule's own instruction is the first: a lone run is judged
against a session it did not share.

**The baseline commits, re-measured beside the closing one, 2026-11-22.**
The desktop's is T92.5's `aaa8fb8e`, `examples/minimal` with
`fulgurite-winit/agent,fulgurite-widgets/observe` as T92.5 built it,
driven by its own commit's launcher (this tree's refuses a build older
than the window crate's `test-hooks`); Android's is T92.50's `977284d2`,
whose package reads 852,323 B, T92.50's own size. The closing commit is
`c2f8a505`. **Both sessions are LOADED**: the owner's desktop held the
one-minute load at 2 to 20 and the recipe's ten minutes' wait for 1.0
ran out each time.

| timing | commit | samples | median | p90 | max (not judged) | load |
|---|---|---:|---:|---:|---:|---|
| input latency | `aaa8fb8e` (baseline) | 80 | 0.394 ms | 0.745 ms | 3.424 ms | 9.5 to 11.1, LOADED |
| | `c2f8a505` (closing) | 80 | 0.4145 ms | 0.778 ms | 1.895 ms | 9.5 to 11.5, LOADED |
| first frame | `977284d2` (baseline) | 20 | 181 ms | 200 ms | 258 ms | 7.8 to 20.2, LOADED |
| | `c2f8a505` (closing) | 20 | 172.5 ms | 203 ms | 376 ms | 7.8 to 20.2, LOADED |

- **The ceilings, by the rule:** input latency median 0.394 × 1.10 =
  **0.433 ms**, p90 0.745 × 1.25 = **0.931 ms**; first frame median
  181 × 1.10 = **199 ms**, p90 200 × 1.25 = **250 ms** (each rounded
  down, as the size ceilings are).
- **The closing commit holds all four**: latency median 0.4145 ms against
  0.433 (+5.2% over its baseline), p90 0.778 against 0.931 (+4.4%); first
  frame median 172.5 ms against 199 (−4.7%), p90 203 against 250
  (+1.5%). No bisect was owed.
- **A second interleaved latency session**, an hour later at a load of
  8.3 to 13.0, judged against its own baseline's figures as the recipe
  does with a build beside: `aaa8fb8e` median 0.300 ms, p90 0.651 (max
  3.435); `c2f8a505` median 0.311 against 0.330 (+3.7%), p90 0.726
  against 0.814 (+11.5%), max 2.718; holds.
- **The baseline commits read over the old ceilings, on today's
  machine.** By the old method the baseline desktop's worst click is
  3.424 ms against 0.860 (the closing commit's, in the same session, is
  1.895), and the median of its eight launches' worst clicks (of ten
  each) 0.970 ms; the
  baseline Android's first three launches read 188, 179 and 192 ms,
  median 188 against 156, and its twenty 181. **The old ceilings were a
  fact about the day they were taken, not about the code.**
- **A lone run moves more between sessions than the tolerance allows**,
  which is the reason the beside build sets the ceilings when one is
  given. The closing build alone, an hour later at a load of 14 to 18,
  read a latency median of **0.172 ms** and p90 0.414 ms (max 3.802),
  against 0.4145 and 0.778 beside its baseline. The recorded ceilings are
  this session's and are what a lone run is held to; a reading near one
  of them is re-run beside the baseline before it is called a
  regression.
- **Shown both ways** (the rule's judgement, not the code's figure). A
  1 ms sleep in the button's click handler of the closing build: median
  **1.526 ms** against 0.433 (OVER by 1.093 ms, +252.4%), p90 **1.957**
  against 0.931 (OVER by 1.026 ms, +110.2%), exit 1; without it, median
  0.172 against 0.433 and p90 0.414 against 0.931, holds, exit 0. A
  60 ms sleep in the mobile program's boot closure, ten launches: median
  **233 ms** against 199 (OVER by 34 ms, +17.1%), p90 **258** against
  250 (OVER by 8 ms, +3.2%), exit 1, at a load of 17 to 21; without it,
  twenty launches at a load of 21 to 26: median 172.5 against 199 and
  p90 206 against 250 (max 459, not judged), holds, exit 0. Both lone
  runs, against the recorded ceilings. The p90 fired by only 8 ms
  because its tolerance is 50 ms wide: a delay under about 50 ms shows
  in the median alone, which is the figure the rule trusts most.
- The percentiles are of clicks and of launches, not of launches'
  worst clicks, so they are not comparable with the 0.704 ms "median"
  T92.5 recorded, which was the median of eight maxima.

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
- **Input latency** is `app.perf`'s `last.input_latency_ns` (the
  quantity `scripts/ui_check.py` judges). At the baseline it was the
  maximum over five clicks in one launch, over eight launches; since
  2026-11-22 every click is kept, ten a launch, and judged by "The timing
  rule" above. A default build has no agent endpoint,
  so this one figure is read from `examples/minimal` built with
  `fulgurite-winit/agent` and `fulgurite-widgets/observe`. Each launch
  asserts that all its clicks landed (the label reads "clicked 5
  times" at the baseline, "clicked 10 times" now); with the click aimed
  at the label instead, that assertion fires by name.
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
| Android app | `examples/mobile`, release, no agent (since T92.50, 2026-11-20; emulator, x86_64) | package size | 852,323 B | 869,369 B | yes |
| | | first frame | 145 ms median; 145 to 156 ms (`am start -W` TotalTime; loaded machine) | 156 ms | yes |
| | | resident memory | PSS 39,003 kB median; RSS 124,480 kB (`dumpsys meminfo`) | PSS 39,783 kB | yes |
| X11-only kiosk | `examples/minimal --no-default-features --features x11` (since T92.20, 2026-11-19; `x11,software` since T92.22) | `.text` | 1,506,038 B | under 2,859,238 B | **yes** (−47.3%) |
| | | crate count | 57 | under 99 | **yes** (−42) |
| | | idle RSS | 16,256 kB (15.9 MB) | under 27,576 kB | **yes** |
| GPU-only desktop | `examples/minimal --no-default-features --features desktop,gpu` (since T92.22, 2026-11-19) | `.text` | 6,353,942 B | under 2,485,494 B, the default at the same commit | **no** (2.56×) |
| | | crate count | 118 | under 83 | **no** (+35) |
| | | idle RSS, GPU in use | **not measured** | the gpu build with the software presenter, at the same commit | — |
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
*(T92.43, 2026-11-20: it has. `firmware_partial` draws, and its pixels
sent per change are bounded by that task's kill: `docs/results-embedded.md`,
"Partial update, assembled". T92.100 re-measures this row.)*

### Android app

**It did not start** until T92.50: the window's event loop was built
without an Android application handle, and no entry point accepted one
(R-g-mob-1). The row was "does not start" on all three quantities.

**Measured 2026-11-20, T92.50.** `examples/mobile` (a label, a button and
a text field), `cargo apk build -p mobile --lib --release --target
x86_64-linux-android`, no agent, signed with the debug key. Three
launches on an android-34 google_apis x86_64 emulator (AVD
`fulgurite-mobile-drive`, `-gpu swiftshader_indirect`), each after a
force-stop, the memory read 5 s after the launch. The machine's load was
7 to 9, so the first-frame figure is the reading of a loaded machine.

- **Package: 852,323 B**, of which the library is 2,246,904 B
  uncompressed. The debug package the leg drives is 47 MB.
- **First frame: 145 ms** median (145, 145, 156): `am start -W`'s
  TotalTime, which the system measures from the launch to the window's
  first drawn frame.
- **Resident memory: PSS 39,003 kB** median (38,942 to 39,051) and RSS
  124,480 kB. These are `dumpsys meminfo`'s quantities, **not
  `/proc/<pid>/status`'s VmRSS**, so they do not join the desktop rows'
  column (`docs/mobile-decision.md`, item 5). RSS counts the pages the
  process shares with every app forked from zygote; PSS divides them.
- **Ceilings, written here as T92.5 asks:** package size and PSS at the
  baseline plus 2%, as the default desktop's are (869,369 B and
  39,783 kB); first frame at the maximum of the runs, 156 ms, which "The
  timing rule" replaced on 2026-11-22.
- **Every frame damaged the whole surface** (2,592,000 px, the 1080×2400
  screen, on every frame `app.perf` sampled in `just mobile-drive`):
  softbuffer's Android back end reports buffer age 0, which is R-g-mob-6,
  seen on the target. Since M92/T92.66 the raster follows the frame's
  damage and only the copy is whole: a tap's frames rasterise 54,214 px
  in all, against 5,184,000 at the parent (T92.55's leg).
- An emulator is not a phone: its CPU is the host's and its GPU is
  swiftshader. `docs/mobile-decision.md` says what this proves.

### X11-only kiosk

**At the baseline no feature dropped it.** The window crate took winit
and softbuffer with their default features and forwarded none
(R-g-feat-2, R-g-deps-1), so the nearest build was the default desktop
itself and all three figures equalled the default's: 2,859,238 B, 99
crates, 27,576 kB. What a kiosk carried and did not use, counted in that
graph: 12 Wayland and client-toolkit crates, 4 DRM crates and 2
`tiny-skia` crates, beside the 5 X11 crates it needs.

**T92.20 added the features, and the row above is that build**,
measured 2026-11-19: `--no-default-features --features x11`, which is
one display server and no clipboard. Its graph lists 0 Wayland crates
(the bound the plan's stop rule reads; `scripts/check_backend_sets.sh`
holds it in `just static`), 0 DRM and 0 `tiny-skia`. All three
quantities are under the baseline's default, and under the default of
its own commit too ("The windowing sets", below).

The idle RSS is not comparable with the baseline's 27,576 kB as a saving
of this task: the default build itself idles at 17,268 kB at this
commit, after Phase A's font work. The comparison that belongs to
T92.20 is 16,256 kB against that 17,268 kB.

### GPU-only desktop

**At the baseline no feature dropped the software presenter**, so the
nearest build *added* the GPU to the default instead of replacing
anything: softbuffer and fontdue were both in its graph (R-g-raster-11,
R-g-deps-7). It measured 6,825,126 B of `.text`, 2.39 times the
default's, and 135 crates, 36 more.

**T92.22 added the feature, and the row above is that build.** It links
no softbuffer. **It is still over the default on both quantities, and no
trimming can change that**: the GPU renderer alone is larger than the
whole default desktop. What the feature saves is read against the gpu
build that keeps the presenter ("Without the software presenter",
below): 96,848 B of `.text` and 4 crates. fontdue is still in its graph;
that half is T92.26's.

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

**No ceiling on this row can be met by trimming.** The task sets every
trimmed desktop's ceiling "strictly under the default desktop's figure".
By `docs/results-gpu.md` §5 an opened GPU context costs about 174 MB
resident, which no feature of this framework removes, and T92.22 showed
the same of `.text` and the crate count. The baseline said a GPU-only
build could come under the default on those two; it cannot. T92.100
should judge all three of this row's quantities against the gpu build
with the software presenter, at the same commit, and the plan should say
so. On `.text` and crates that comparison is below. **On RSS it was not
taken**: the reference GPU's driver was not loaded on 2026-11-19 either,
and a GPU-only build has no software canvas to be forced onto, so it has
no second reading.

### The GPU row on the reference GPU (2026-11-27)

**Measured at `6d538179`** on the NVIDIA GeForce RTX 4070 (Vulkan,
`DiscreteGpu`, driver 580.178.04), `DISPLAY=:73 just consumers size rss`:
a private Xephyr display, which the NVIDIA Vulkan driver presents to,
load average 1.1 to 0.8. Each GPU launch's backend line names the RTX
(`gpu (NVIDIA GeForce RTX 4070 (Vulkan, DiscreteGpu)), shared context (1
surface), surface Bgra8Unorm, AutoVsync, latency 1`).

| build | idle `VmRSS`, median of 3 | launches (kB) |
|---|---:|---|
| gpu (`--features gpu`), GPU in use | 190,392 kB (185.9 MB) | 223,700 / 190,392 / 190,192 |
| **gpu-only (`desktop,gpu`), GPU in use** | **190,076 kB (185.6 MB)** | 223,440 / 190,076 / 190,048 |
| gpu, forced onto the software canvas | 18,204 kB | 18,204 / 18,224 / 18,168 |
| default, for scale | 17,544 kB | 17,432 / 17,544 / 17,548 |

- **The GPU-only row holds against the gpu build with the presenter**,
  the ceiling T92.22 asks for: 316 kB under it, and under that build's
  smallest launch. That is the presenter's resident share; the context
  is the rest, as `docs/results-gpu.md` §5 says.
- The first launch of each build reads about 33 MB more than the other
  two, and the median sets it aside.
- The same run printed this commit's `.text` (gpu-only 6,715,942 B, the
  gpu build 6,875,542 B, so the presenter is 159,600 B); those are not the
  close's figures and are not re-judged here.

### Default desktop

All five quantities are measured. `.text` is the row
`scripts/check_minimal_size.sh` already holds to 2% either way, and the
ceiling here is that gate's upper edge.

At the baseline the latency was 0.86 ms at worst over 40 clicks, and
the first click of a launch was the slowest in six of the eight
launches. It is judged by "The timing rule" since 2026-11-22.

## The windowing sets (T92.20) and the GPU back ends (T92.21)

**Measured 2026-11-19**, by `just consumers count size rss`, on the
commit that added the features. `examples/minimal` again, built alone,
Cargo's default release profile. This section owns these figures.

The window crate takes winit, softbuffer and accesskit_winit without
their default features and forwards the back ends, and the GPU crate
does the same for wgpu. **The default set changed with it** (decision D7
of `docs/plan-goal-fixes-d06e7bec.md`): the clipboard, X11 and Wayland
with their run-time-loaded forms. The Adwaita decoration stack and
softbuffer's KMS presenter left it.

| build of `examples/minimal` | `.text` | crates | idle RSS |
|---|---:|---:|---:|
| the default set before T92.20, at this commit (`--features fulgurite-winit/wayland-csd-adwaita,fulgurite-winit/kms`) | 2,887,366 B | 99 | 17,564 kB |
| **default** | **2,482,742 B** | **83** | **17,268 kB** |
| `--no-default-features --features x11` | 1,506,038 B | 57 | 16,256 kB |
| `--no-default-features --features wayland` | 1,664,550 B | 69 | not measured |
| `--no-default-features --features x11,wayland` | 2,293,526 B | 78 | not measured |
| default, `--features gpu` (every native GPU back end) | 6,449,238 B | 122 | 17,996 kB forced onto the software canvas |
| default, `--features gpu-vulkan` | 5,987,670 B | 120 | not measured |

- **What left the default.** Over today's default, `wayland-csd-adwaita`
  costs **+383,360 B** of `.text` and 9 crates (tiny-skia, ab_glyph and
  their relatives: a second rasteriser and a second font stack), and
  `kms` **+21,392 B** and 7 crates. Together they are 404,624 B, 14.0%
  of the old default, and 16 crates.
- **The decoration stack is back in the default** (the owner's
  decision of 2026-11-20, after reading the figures below): a default
  window on GNOME's Wayland session has a frame again, and every default
  window pays the +383,360 B. The table above was measured before that
  decision, so its **default** row is the default without decorations;
  `just consumers size` prints both today. What follows is the case
  T92.20 made for leaving it out, kept as the record of what was
  weighed.
- **Why the decoration stack was out** (D7 left it to this measurement).
  It is 13.3% of the old default's `.text`, for code that runs only on a
  Wayland compositor that draws no title bar. It is one feature to put
  back. **The cost of leaving it out is real**: on such a compositor
  (GNOME's is one) a default window has no title bar and no frame to
  drag or resize by. An application meant for it names
  `wayland-csd-adwaita`.
- **One display server.** X11 only is 39.3% under today's default and
  47.8% under the old one. Wayland only is 33.0% under today's.
- **One GPU back end.** GLES costs 461,568 B of `.text` and 2 crates
  over Vulkan alone. `gpu` itself is 13 crates lighter than at the
  baseline (135), which is the windowing change and not this one: wgpu's
  web features compile nothing on a native target.
- **RSS on a Wayland compositor is not measured.** The record's launcher
  reads the backend line on an X display; the Wayland-only build is run
  by `just live`'s `live-gate-wayland` leg, on a headless weston, which
  is a check and not a measurement.
- **Clean build time** for these sets: see below.

**Two leaks are named, and gated as they are**
(`scripts/check_backend_sets.sh`, rows 7 and 8):

- `clipboard` puts x11rb (2 crates) into a Wayland-only build. arboard
  is built without its Wayland back end, so on a Wayland-only session
  it finds no clipboard at all (`book/src/platform.md`).
- `gpu` puts wayland-sys into an X11-only build, through wgpu's GLES
  back end. `gpu-vulkan` does not.

**Each feature's crates, over today's default of 80** (K2's method on
`fulgurite-winit` itself, which reads three under the same count on
`examples/minimal`). The earlier figures in the documents that own each
feature were taken over the old default of 96:

| feature | crates | over the default |
|---|---:|---:|
| default without `clipboard` | 75 | −5 |
| `a11y` | 152 | +72 |
| `tray` | 136 | +56 |
| `a11y,tray` | 156 | +4 over `a11y` |
| `gpu` | 119 | +39 |
| `gpu-vulkan` | 117 | +37 |
| `shaping` | 88 | +8 |
| `clipboard-image` | 92 | +12 |
| `dialogs` | 90 | +10 |
| `agent` | 90 | +10 |
| `wayland-csd-adwaita` | 89 | +9 |
| `kms` | 87 | +7 |

`a11y` and `tray` each read one more than before (+71 and +55). The one
is `syn` 3.0.4, a build-time crate the old default's graph already held
and that is theirs alone now. By name, `tray` adds the same 54 crates
over either default.

### Without the software presenter (T92.22)

**Measured 2026-11-19** by `just consumers count size`, on T92.22's
commit. `examples/minimal`, built alone, Cargo's default release profile.
This section owns these figures.

The window crate's `software` feature is softbuffer and the backend that
blits the canvas through it. It is on by default. A build that leaves it
out has no fallback from a GPU that does not start (`book/src/backends.md`,
"A window with no fallback").

| build of `examples/minimal` | `.text` | crates | softbuffer in the graph |
|---|---:|---:|---:|
| default | 2,485,494 B | 83 | 1 |
| default, `--features gpu` (the GPU and the presenter) | 6,450,790 B | 122 | 1 |
| **`--no-default-features --features desktop,gpu`** (the GPU alone) | **6,353,942 B** | **118** | **0** |
| default, `--features gpu-vulkan` | 5,989,126 B | 120 | 1 |
| `--no-default-features --features desktop,gpu-vulkan` | 5,891,622 B | 116 | 0 |

- **The presenter is 96,848 B of `.text` and 4 crates** in a build with
  every GPU back end, and 97,504 B with Vulkan alone. That is 1.5% of
  the gpu build.
- **The stop rule's quantity is the last column**: 0 softbuffer crates
  against a bound of 0, where the same graph listed 1 before the
  feature. `scripts/check_backend_sets.sh` (row 14, `just static`) holds
  it, with the default and the X11-only rows as the pattern's positive
  controls.
- The windowing rows above name `software` now: the X11-only kiosk is
  `--no-default-features --features x11,software`. Rebuilt at this
  commit they read 1,508,950 B (X11), 1,667,558 B (Wayland) and
  2,296,230 B (both), with the same crate counts. Idle RSS: 17,264 kB
  default and 16,292 kB X11 only.
- **Idle RSS of the GPU-only build is not measured**, as the row says.

### Cross-target type-checks (T92.24)

`just cross-check` (in `check-extra`), measured 2026-11-19. A row is one
`cargo check --target`; nothing is linked and nothing runs, so a row
says that configuration's `cfg` arms compile for that target and no
more. The window crate's features are read from its manifest, 30 of
them, so each target has 36 rows: the core, the widgets, the shell, the
window crate with no optional feature, with its defaults, with each
feature alone, and with all of them.

| target | rows | ok | skipped |
|---|---:|---:|---:|
| `x86_64-pc-windows-msvc` | 36 | 36 | 0 |
| `aarch64-apple-darwin` | 36 | 36 | 0 |
| `aarch64-apple-ios` | 36 | 36 | 0 |
| `aarch64-linux-android` | 36 | 36 | 0 |

- Before the task, on the same rows: iOS and Android each failed one,
  `dialogs`, inside `rfd` (13 errors, the first E0277 at its
  `file_dialog.rs:241`). `rfd` and `arboard` are dependencies of the
  desktop targets only now.
- An iOS build's graph with the default features listed x11rb on 2
  lines of `cargo tree` (2 crates, x11rb and x11rb-protocol) and lists
  0; `scripts/check_backend_sets.sh` rows 17 to 22 hold it for both
  phones, with the host rows as positive controls.
- The allow list for rows whose build script cannot run
  (`scripts/cross-check.allow`) is empty.
- **Time is a record, taken loaded**: 230 s for all four targets in a
  clean worktree with nothing built, at a one-minute load of about 10,
  and 6 s for the two phones again once built. It was not taken quiet.
  The step is one of `just ci`'s, whose steps are bounded at an hour.

### The shell's feature names (T92.25)

Three features of `fulgurite-shell` were renamed on 2026-11-19, for
R-g-feat-8, with no alias (D4). The names are the coordinator's, under
D8.

| was | is | what it gates |
|---|---|---|
| `truetype` | `fonts` | real font faces through fontdue: `FontStack`, `FontMetrics`, the system source. `bundled-font`, `shaping` and `vector-text` build on it |
| `agent` | `lint` | the stylesheet lint and `Host::sheet_findings`, and nothing else |
| `live-agent` | `agent` | the endpoint: the agent crate, `serde_json`, `Session::agent`. The window crate's `agent` forwards to it |

- **`agent` changed meaning, so every user moved in one commit.** A
  manifest that still asks the shell for `agent` to get the lint gets the
  endpoint with it, which builds and links two more dependencies. The six
  example manifests that did are on `lint`.
- **The plans and results written before this date keep the old names.**
  They are records. A command copied from one needs the new name, and
  cargo says so: "does not have the feature".
- **The reload stamp names each feature twice**, as a `cfg!` and as a
  string (`session::abi_fields`). `just abi-stamp` has a pair per renamed
  feature. With the three `cfg!` names left stale the pairs were accepted
  or read "`fulgurite-shell features` does not differ" (3 of 3 legs exit
  101); renamed, each is refused by its word: `fonts`, `lint`, `agent`.
  A stale name is not quite silent: rustc's `unexpected_cfgs` warns of
  it, which `-D warnings` turns into an error.

### Clean build time, by windowing set

*(Measured at M92's close, 2026-11-21: "At M92's close" above.)*

**Not measured.** The task asks for the clean build time of the X11-only,
the Wayland-only and the two-server set. A timing needs a quiet machine,
and on 2026-11-19 the one-minute load stayed between 6 and 26 while
other work was building, so no figure was taken rather than a loaded one
recorded. `just consumers build` takes all four (the default beside the
three), three clean builds each, waiting for a load under 1.0 and
printing the load beside each figure; the baseline's 10.2 s for the old
default is the figure they are read against. It is owed.

### Clean build time, with and without `span-locations` (T92.25)

R-g-feat-14: the derive crate takes `proc-macro2` with its
`span-locations` feature, and features unify, so every proc macro in a
consumer's graph is built against it. The finding asked what that costs
a build and whether it should be a feature.

**Measured 2026-11-20.** A clean release build of `examples/minimal`
(`cargo build --release --offline -p minimal`, an empty target
directory each time, default jobs), eight a side, interleaved. "With" is
the tree as it is. "Without" is a copy whose derive crate takes
`proc-macro2` plain and asks the compiler's own span for a line
(`Span::unwrap().line()`), which is the three places the feature is
used; its graph lists 0 `span-locations` features against 1. The runs
started after the one-minute load fell to 0.93. The load printed beside
each run was 4.7 to 8.2 for the first twelve, most of it these builds,
and 10.6 to 17.2 for the last four, when other work began.

| | min | median | max | the eight |
|---|---:|---:|---:|---|
| with `span-locations` | 9.7 s | 9.95 s | 13.0 s | 10.1, 10.1, 9.8, 9.8, 9.7, 9.9, 13.0, 10.0 |
| without | 9.6 s | 10.0 s | 11.0 s | 10.0, 9.6, 9.9, 10.0, 10.2, 10.0, 11.0, 10.3 |

- **Inside the spread, so the kill rule fires and nothing is built.**
  The medians differ by 0.05 s, the other way from the claim. R-g-feat-14
  closes as `measured`.
- The finding's premise is off by one detail: the feature does not serve
  `.lss` diagnostics, which take line and column from the file's text.
  It serves the three source lines the derive stamps into a node's
  description.
- If it is ever wanted gone, the copy's two-line change is the way: the
  compiler's span answers the same question without the feature.

## The ceilings, and where they come from

Set in the commit that recorded the baseline, as T92.5 states.

- **Default desktop.** `.text` and idle RSS at the baseline plus 2%,
  rounded down: 2,916,422 B and 28,127 kB. Input latency at its
  eight-run maximum, 0.860 ms, until 2026-11-22; **replaced** by "The
  timing rule": median 0.433 ms and p90 0.931 ms, from `aaa8fb8e`
  re-measured beside the closing commit.
- **Crate count: 99**, the baseline. The task names no ceiling for it. A
  count has no spread, so its ceiling is the count.
- **Clean build time: no baseline is set as a ceiling.** The task names
  none, and the figure is this machine's as much as the code's.
- **The two trimmed desktops**: strictly under the default desktop's
  figure at the same commit, on every quantity. At the baseline that was
  under 2,859,238 B, under 99 crates and under 27,576 kB. At T92.20's
  commit the default is 2,482,742 B, 83 crates and 17,268 kB, and the
  X11-only kiosk is under all three.
- **The MCU row**: the thresholds `docs/results-embedded.md` states.
- **Android**: written by T92.50 from its first measurement (the Android
  app section above): baseline plus 2% on package size and PSS, the run
  maximum on the first frame (156 ms) until 2026-11-22; that one is
  **replaced** by "The timing rule": median 199 ms and p90 250 ms, from
  `977284d2` re-measured beside the closing commit.

## What this does not show

- Nothing here ran on a device, a phone, a Wayland compositor that
  paces presents, Windows or macOS. (Since T92.50 the Android row is
  measured on an emulator, which is not a phone.) (Since T92.20 a Wayland-only build
  is run on a headless weston by `just live`; nothing is measured there.)
- The latency is taken on a build with the agent compiled in, which is
  not the binary whose `.text` and RSS are in the same row.
- The idle RSS is under Xephyr. `docs/results-gpu.md` §5 read 25.6 MB
  for the same example on the desktop's own X server on 2026-09-07; the
  two differ in date, build and display, and the 1.3 MB between them is
  not attributed.
