# M102: the cleanup -- what earlier milestones left open

> Written 2026-12-14, after M101 closed and T101.12 measured it. Nothing
> here is new: every item was recorded as open, carried forward or left
> to the owner by an earlier milestone (M48, M49, M51, M55, M64, M92, M97),
> and none was queued. Each was re-read at the base below before it was
> written down; two had moved (§0). **Q1–Q7 DECIDED 2026-12-15, all as
> recommended** (§4): the owner answered Q1, Q2, Q4 and Q7 and said to
> execute the plan, which takes Q3, Q5 and Q6 as recommended. The owner
> also asked for **GPUI as a comparison arm** (M102e, T102.17).
> **Base: `00e49034`** (K2's milestone base, M95/T95.12).

## 0. Where it stands

Re-checked at `00e49034`, 2026-12-14:

- **R-g-close-78 no longer reproduces.** `cargo clippy -p showcase
  --features agent -- -D warnings` is clean; M92's ledger still says
  `open`. Some commit since `c2db9281` fixed it and nobody updated the row.
- **R-g-close-79 still reproduces, and in two targets now.** `cargo test
  -p fulgurite --all-features --no-run` fails `tests/text.rs` (4 errors)
  and `tests/reload.rs` (9: `Fixed`, `Label`, `TextInput` are not
  `Reloadable`, because `reload` is not unified into the widgets
  dev-dependency). M101 met it too and stepped around it.
- **R-g-close-13 is not M101's.** M101 bisected from `6cbbc9eb`
  (2026-11-21) forward. R-g-close-13 is the September-to-November loss
  before that (`layout` 13.0 → 19.0 µs, `+paint` 29.4 → 38.3 since
  `cb00b43e`), which T92.100 confirmed and could not bisect under load.
  `just stage-bisect` and `perf_event_paranoid` 1 now exist for it.
- **T49.12 is larger than its row.** The showcase's `Show` derives
  `Default` and not `Reloadable`, its `program(entry, open)` takes
  arguments, and it has no library target. T49.13 made a reloadable
  application that implements `Default` a compile error.
- **`ui_check.py`'s p50 line (M48 §6) cannot be fixed by making it
  fail.** It is a wall-clock bound in a live leg, which the owner's rule
  of 2026-11-21 forbids in `just ci`.

## 1. The protocol every task follows

M100's protocol (`docs/plan-review-fixes-fc924cb5.md` §1) and M101's
additions (`docs/plan-measured-regressions.md` §1) apply unchanged: red
before green with the injection in the commit body, `just static` before
every commit, docs in the same commit, `just ci` before a half is called
closed, and a kill rule written before any cost-bearing change. Added:

1. **A finding's status moves in its own ledger.** Most items are M92's;
   each fix updates `docs/plan-goal-fixes-d06e7bec.md`'s row, held by
   `check_review_ledger.py m92`. A `fixed` row carries its commit.
2. **An intermittent finding gets a budget, not a hunt** (Q5). It is run
   under T101.12's synthetic load and quiet, up to the budget; red once
   is a reproduction and gets a task, no red is `not-reproduced` with the
   count in the note.
3. **Timings use the recipes that exist**: `just frame-beside` for the
   frame arm (pinned, the owner's ruling of 2026-12-14), `just
   stage-bisect` for a step, `just firmware-delta` for K4.

## 2. The tasks

### M102a — ledger truth and reach (first)

**T102.0 — the stale rows.** R-g-close-78 to `not-reproduced` with the
command and base in the note. R-g-close-13's row names this plan's
T102.1. No code.

**T102.1 — R-g-close-13, the September loss.** `just stage-bisect
cb00b43e 6cbbc9eb "layout"` and `"+paint"`. If the arm does not build at
an old commit, the bisect stops and names the range (the recipe's own
rule); the row is then `measured` with the range (Q6). A named commit is
fixed only under a kill rule written after the bisect (K102.1: the fix
must take back at least half the step on `just frame-beside cb00b43e`
without moving any other judged row over its ceiling).

**T102.2 — R-g-close-79, `--all-features` tests.** Unify `reload` into
`fulgurite`'s widgets dev-dependency so `tests/reload.rs` and
`tests/text.rs` build with every feature. Red: today's 13 errors. Gate:
`cargo test -p fulgurite --all-features --no-run` in `check-extra`,
planted by removing the unification.

**T102.3 — R-g-close-38 and M55 §6, the audit's rows.** The audit keys
findings by main-table index and cannot list an arena's materialized
rows. A `Node` seam that enumerates them and a finding key carrying the
row; the drive harness then judges lint findings by key. Red: a
`Repeat` row with a lint defect the audit does not report today. Cost:
the seam is provided-to-nothing for leaves, so firmware +0 under K4.

**T102.4 — M64's reload gaps.** A live `.lss` reload re-reads `@fills`
and `@media` (today it misses both). Red: a live reload changing an
`@media` block leaves the old rule applied, shown under `Boundaries`.
Run-time classes on containers (today leaves only) are Q7: they cost
per-node bytes.

**T102.5 — R-g-robust-5, allocations across the reload boundary.** The
two-image harness the row asks for: `fixtures/hot-window` with a
`#[global_allocator]` that records its pointers and refuses a foreign
free. Red with today's `Hot::drop`; fixed by the handles' round trip
(about thirty lines in `hot::Hot`).

**T102.6 — R-g-close-23, a static face per swap.** The shared-face
table releases a dead copy at once, not on the next lookup. Red: a count
of live copies after N swaps in `fixtures/hot-window`, N held, not N.

### M102b — costs, each with a kill rule (beside M102a)

**T102.7 — R-g-gpu-8, the glass scratch.** One 240×60 frosted panel at
4K holds 66,355,200 B of blur scratch, two whole targets
(`docs/results-gpu.md`). A capture-sized scratch with a viewport offset
per pass. Gate: `Gpu::scratch_bytes` for that panel under 4× its
capture, red today. **K102.2:** GPU time per glass frame on the
reference GPU (T92.82's arms) within +5% beside the base, else the
scratch ships only above a target size the record names.

**T102.8 — R-g-close-25, gesture steps on a device with no touch.** The
frame driver's touch promotion and gesture clocks behind a capability
the firmware can leave out: −1,052 B on the size profile, measured by
T92.30. **K102.3:** no firmware grows (K4), and `firmware_interactive`
shrinks by at least 800 B, else measured.

**T102.9 — the shadow seam (M51 §6).** Every card with a shadow has a
two-pixel page-coloured seam on both backends. The fix moves every
golden with a shadow, so it is Q2. Red: a pixel probe under a card's
edge reads the page colour.

*Built 2026-12-15.* The cause was the command, not a rasteriser:
`Cmd::Shadow` carried only the dropped rect, so every rasteriser skipped
what lay deep inside *it* as the caster's, and the rows between the
card's bottom edge and that rect's `d = -1` line belonged to neither.
The command now carries its offset from the caster (`wire::VERSION` 9),
and the canvas, the device canvas and the shader skip only what is deep
inside both boxes. The probe read 250 (the page) under the card at the
base and reads 171 on the canvas and 172 on the RTX 4070 and on
lavapipe. **No golden moved**: the four stored goldens
(`crates/fulgurite-shell/tests/golden/`) draw no shadow, and nothing
else in the repository stores pixels (the root's `counter.ppm` is a
stale artefact with no shadow, byte-identical before and after this
fix). The software canvas now blends the run where a row's alpha does
not depend on the column as one span, which the old skip only did for
zero alpha: `benches --bin raster_rows cards`, pinned to one P-core,
six runs a side, 3,760-3,847 us at the base against 2,793-2,880 us, the
pixels the per-pixel form gives (its checksum).

### M102c — gates and the S4 tail

**T102.10 — `ui_check.py`'s p50 line.** Removed from the gate's verdict
and printed as information, with the reason in the script's header; the
latency figure lives in `just consumers latency`, a recipe. No red: a
line that cannot fail is removed, not shown (Q3).

**T102.11 — R-g-close-76, the window's drain.** A deterministic test
that deleting the window's `transport::drain` call turns red (today only
a live script's line catches it).

**T102.12 — R-g-close-77, the fonts suite counter.** The test reads a
per-stack counter, not the process-wide one. Red: the race made an
order, a sibling's parse placed inside the window.

**T102.13 — R-g-close-52, live scripts that build between legs.** Each
of the seven builds before its first leg. Red: a source edit between
legs fails a later leg today (R-g-close-28's shape).

**T102.14 — R-g-close-19, the windows fixture.** The second window
draws the same content, and `docs/results-windows.md` is re-read from
it (software and the reference GPU).

**T102.15 — the intermittent three.** R-g-close-58 (a sheet 12 px low
once), R-g-close-71 (a tap lost after HOME on the emulator's Vulkan
GPU), R-g-close-75 (a GPU downlevel SIGSEGV twice in about 40 runs), each
under rule 2's budget.

*Run 2026-12-15, 20 quiet and 20 under 64 busy loops each:*
- **R-g-close-75: 0 red of 40** (`downlevel` alone, core dumps on), so
  `not-reproduced`.
- **R-g-close-58: reproduced, 1 of 40** (loaded run 8: `#SheetBody` at
  583.5 to 708 against its parent's 696, the recorded bounds), so it got
  a task, T102.18. A second loaded red, run 20, was four legs exiting 101
  with empty logs in the same second the -71 budget's builds failed with
  no output: a machine event, not attributed, not this finding.
- **R-g-close-71: reproduced, 15 of 40** on the second budget (7 quiet,
  8 loaded; 2 more reds were R-g-close-55's relaunch, 1 a first tap). Its
  first 40 had failed in that same second at the APK build with no log,
  so they proved nothing and were run again. It got a task, T102.19.

**T102.19 — R-g-close-71, a tap lost after HOME on the emulator's Vulkan
GPU. The drive's, and fixed.** It was first placed below fulgurite, in
winit or android-activity, and recorded as a known limit on the owner's
ruling of 2026-12-16. The re-check the owner asked for before an upstream
report overturned that the same day. Both stages are recorded, because
the first was wrong in a way worth knowing:
- **Lost, not late** (still true). The drive's step slept a fixed 1.0 s
  and judged, a wall-clock bound in a `just live` leg; it waits under a
  60 s hang ceiling now. A tap that counts does so in 0.01 to 0.15 s; a
  lost one does not in 60 s.
- **The first attribution, and why it was wrong.** Counters in the window
  showed the tap never reached winit as a `Touch` (4 → 4 on a loss, 4 → 6
  on a pass), and `dumpsys input` seemed to show both halves dispatched to
  the app, so the loss was placed between Android and winit, with "HOME
  swaps the input queue" as the mechanism. **`dumpsys input`'s recent
  queue lists what the dispatcher received, not where it delivered it**,
  and the queue swap was a reading of android-activity's source that no
  run had shown.
- **Where the tap died, by instrumentation.** Probes in patched copies of
  android-activity 0.6.1 and winit 0.30.13 (scratch only, never in the
  tree) covered the queue's creation and destruction, every looper wake,
  every event read and every motion event winit converted. Over 14 runs
  (9 lost): HOME never replaced the queue (no `onInputQueueDestroyed` in
  any of 17 streams, the same queue pointer before and after), and after a
  lost tap there were no wakes, no reads and no errors, while the window
  kept asking for input every frame. **The tap never reached the app's
  queue.** Android's dispatcher dropped it during the activity's opening
  transition, which ends 100 to 300 ms after focus is granted, and named
  each drop in its log: "No new touched window" in 9 of 9 lost runs and 0
  of 5 passing ones.
- **The drive knew one of the three ways the dispatcher names that drop**
  ("Dropping untrusted touch event"; it retried those) and read the others
  as a tap the window lost. The third, "Not sending touch gesture to ...
  ActivityRecordInputSink ... because it has config NO_INPUT_CHANNEL",
  appeared only under load, where the transition runs longest: a first fix
  that knew two of the three read 0 of 20 quiet and 15 of 20 loaded, 10 of
  them that third message.
- **The fix** (`scripts/mobile_drive.py`, `tap_until`): a tap the log names
  as dropped in any of the three ways is sent again until it counts, under
  one 60 s hang ceiling instead of five attempts; a tap the log does not
  name still fails at once, with the dispatcher's and the transitions' log
  lines printed. All three of the drive's taps use it, the first launch's
  included, since it runs the same opening transition.
- **Budget after the fix** (M102's rule 2, `MOBILE_GPU=vulkan`): **0 of 40**
  (20 quiet; 20 under 64 busy loops at load 54 to 75), against 15 of 40
  before. The drive sent 72 dropped taps again, all after the round trip:
  36 "No new touched window", 5 "Dropping untrusted touch event", 31 the
  sink (all loaded). No first tap was dropped in those 40, so the first
  tap's retry is in place and unshown; before it, 4 of 40 loaded runs
  failed there with no reason logged.
- **Why only the Vulkan build** is not measured: SwiftShader's slow first
  frame after a resume plausibly lengthens the transition past focus. And
  examples/mobile's `gpu` feature stayed GLES alone "until R-g-close-71
  was understood" (`docs/results-gpu.md`); on the owner's word
  (2026-12-17) `gpu` now carries Vulkan and GLES, and `gpu-vulkan` and
  `MOBILE_GPU=vulkan` are gone. Its budget (`MOBILE_GPU=1`, the same
  features `gpu-vulkan` had): 0 of 20 quiet; 2 of 20 at load 56 to 77,
  one R-g-close-55 relaunch and one **first tap lost with no reason
  logged** (frames 12 → 364 in 60 s, the dispatcher silent, no app log
  line, `dropped_inputs` 0). Before `tap_until`, 4 of 40 loaded first
  taps failed with nothing captured; the claim that they were the same
  transition drops was never shown and is withdrawn. **Open, unattributed**:
  only under load, about 1 in 20; the next step is the dispatcher's
  verbose log on a first tap.
- **Found on the way, fixed** (its own defect, not this one's cause): a
  lift that a suspend swallowed latched the primary touch, so every later
  tap was a second finger. A suspend now cancels a latched touch through
  the ordinary path (`Host::lifecycle`; `tests/touch_across_suspend.rs`,
  1 click where 2 were due before, 2 after). The panic screen's recovery
  already forgot the touch for this reason (M91/T91.37). On the emulator
  it changed nothing: 11 of 20 still lost.

**T102.18 — R-g-close-58, an open veil's bleed.** Not a layout fault and
not a transition: a sheet's or a drawer's panel runs `radius` px past its
veil by design and `paint` clips it, but the veil never answered
`Node::clips_children`, so the audit filed `W1003` on **every** frame an
open sheet was up (a quiet window reads it at 0.5 s and 2 s). The drive
judges what an action *gains*, and the baseline held it; under load the
baseline was once read before the sheet was laid out open. Fixed by
`Veil::clips_children`; `crates/fulgurite-agent/tests/veil_clips.rs`
holds a sheet and a drawer with real boxes and the whole catalogue with
every veil open (red: 2 and 1 findings; green: 0 and 0).

### M102e — GPUI in the comparison (the owner's request, 2026-12-15)

**T102.17 — a GPUI arm.** Zed's GPUI joins `just compare`'s frame and
size tables beside iced, Qt and GTK, built from this repository like the
other foreign arms (pinned by version and checksum, never vendored), at
the matched stopping point: a list of N text rows, one changing, laid
out and painted into GPUI's scene with nothing rasterised or presented.
If GPUI cannot reach that point without a window and a GPU, the arm says
which stopping point it measures instead, and §8 prints it apart from the
matched rows rather than beside them. `just compare-smoke` builds and runs
it once, so it cannot rot as the vello arm did (R-o-close-15).

*Built 2026-12-15.* GPUI reaches the matched point headlessly: its test
platform draws a dirty window with the same `Window::draw` its Linux frame
callback runs, and the arm stops before `present()`. Two things building
it found, each recorded where it applies: the test platform shapes no text
(`NoopTextSystem`), so the arm installs GPUI's Linux `CosmicTextSystem`
and asserts the shaping is real; and GPUI 0.3.0 does not build on the
repository's 1.94.0, so `foreign/gpui/` pins its own compiler. GPUI is in
§8's matched table (`docs/results-competitive.md`, "What changed since
§7"); `gpui-app` is in its size table.

### M102d — T49.12, reload latency on a real application (Q1)

**T102.16.** `docs/plan-reload-hardening.md` T49.12 as written, with what
§0 found first: `Show` loses `Default` (its boot builds it), derives
`Reloadable`, and the showcase gains a library target exporting a
zero-argument wrapper of `program`. Then T49.12's own kill rule decides
between a measured figure, a `[profile.hot]`, and "run a hot window in
debug". Closes R4-F2.

## 3. Order and closes

- **M102a first**; T102.0 lands alone, before any fix.
- **M102b beside it.** T102.1's bisect and T102.7's GPU arms need a
  quiet machine, so neither runs beside a CI run.
- **M102c after T102.2**, which unblocks the all-features build some of
  its tests want.
- **M102e beside the rest**: the arm is built in the comparison's own
  workspaces and measured only on a quiet machine.
- **M102d last**, as Q1 keeps it: it changes the showcase every live
  drive runs.
- **Each half closes on its own `just ci-verify`**, its queue entry citing
  the SHA, then `just compare` and `just frame-beside 6cbbc9eb` (AGENT.md's
  close rule).

## 4. Questions for the owner — Q1–Q7 DECIDED 2026-12-15, all as recommended

| Q | question | recommendation |
|---|---|---|
| Q1 | Is T49.12 in this milestone? It drops `Default` from `Show` and gives the showcase a library target. | (a) yes, as M102d, last |
| Q2 | T102.9 fixes the shadow seam and re-blesses every golden with a shadow. | (a) yes, in its own commit, the changed pixels counted per golden |
| Q3 | `ui_check.py`'s p50 line: (a) remove it from the verdict, or (b) make it fail, against the load rule. | (a) |
| Q4 | M97/T97.26's `showcase-shaped` +2.3% against the base binary alone (placement, by its controls). | accept as measured |
| Q5 | The intermittent three's budget. | 40 runs each, half under synthetic load |
| Q6 | R-g-close-13 if the arm does not build at September's commits. | `measured` with the range; no further hunt |
| Q7 | Run-time classes on containers cost per-node bytes on every target. | (b) not built; record as decided against with the byte count |

## 5. What this plan does not do

- **R-g-close-55** (an Android relaunch hangs the window): the owner
  decided on 2026-11-22 to leave it documented; winit#4755 is open.
- **`fulgurite-video`** (K84b): the GStreamer development libraries are
  not installed.
- **R-h-platform-2**: no Mac to show it on.
- **M86's transitions (T86.2–T86.4), T64.13 and T64.14**: stopped on K86b.
- **R9 §5's unread list**: the next review round's, not a cleanup's.

## 6. What the close found

The first `just ci` at the close (`c53bc419`, 2026-12-15) failed 11 of
41 steps. Seven were a full disk (0 B free when the steps ran: the
debug and CI incremental caches and the bisect's builds, 128 GB once
cleared), not code. Three were defects M102's own commits made and none
of its tasks' runs reached, each a step only `just ci` builds:

- **T102.20, `observe-inlining`.** T102.3's `Node::arena_row_node`
  coerced each row node to `&dyn Node` with no `DEFERS` guard, which
  built the row widget's vtable: in every `observe` build `List::paint`
  then called `Label::paint` out of line (3 calls, and 1 to `layout`),
  the cost M35 removed. The hook is `arena_row_stats` now, over a new
  `Node::stats_walk` that the leaf macro and the struct derive answer
  statically, as `observe_walk` is.
- **`dev-shape`.** T102.14's `SAME` window opens the `List` program,
  and a window program must be `Reloadable` once workspace unification
  turns on `fulgurite-shell/reload`; `List` derives it, every field
  `fresh`, as `Detail` does.
- **`mobile-clippy`.** T102.6's `thread_local!` in `font_heap.rs` has a
  `const` initializer, and clippy on `aarch64-linux-android` asks for
  one anyway; allowed on that item, with the reason.

The second run (`0c9118c5`) failed 5 of 41, none on the disk, and each
again a sibling of an M102 change that its own task's runs did not build:

- **T102.14's `boxed`** was bound on `Program<A>: OpenProgram`, which
  names the default strategy only; the drive's `everything` leg builds
  `Program<A, Everything>` and did not compile. It is bound on
  `WindowApp` now, what makes every strategy's program an `OpenProgram`.
- **T102.16 moved the showcase's tests into its library**, so
  `fonts_masked.sh`'s pin on `--bin showcase` listed 0 (it reads `--lib`
  now: 3 listed), and the window crate's `hot_tests` count is 5, not 4
  (`profile_of`'s test).
- **T102.13 moved each leg's build to a line before the legs**, and
  three live plants still edited the run lines: `leg-drop` stayed green
  (its edit landed on a line that only declares), and `shadow-absent`
  and `shadow-unexpected` did not apply. They edit the build lines now;
  `just selftest-live` reads 8 of 8 red.
- `ellipsis_gap.rs` (`1b4d8a59`, before M102's base) lists no tests when
  the shell is built alone, as its sibling `ellipsis_graphemes` does
  (`cfg(feature = "fonts")`), and is allowed with that reason.

**`just ci-verify b0ce7b3a` is green** (41 steps, 0 failed, 0 skipped).
`just compare` and `just frame-beside 6cbbc9eb` followed
(`docs/results-competitive.md` §8, "M102's close"): every judged plain
row holds, and `+paint +observe` (`agent` builds only) is over its +15%
at 1,000 and 3,000 rows, bisected to T102.3 alone (+20.7 µs at 3,000;
+10.2 µs left after T102.20). **The owner accepted the cost
(2026-12-16)**: the row is judged at plus 30% median and plus 35% p90
(`scripts/frame_beside_judge.py`), and the close's samples hold.
R-g-close-71 was recorded as a known limit on the same day's ruling; the
re-check before an upstream report found it the drive's, and it is fixed
(T102.19).

## Appendix — tasks and status

| task | half | status |
|---|---|---|
| T102.0 the stale rows | M102a | done 2026-12-15 |
| T102.1 R-g-close-13's bisect | M102a | measured 2026-12-15: spread across M80-M82's text and paint (each 1-3 µs), K102.1 cannot be met; bisectable from `d1e17a39` (`docs/results-measured-regressions.md`) |
| T102.2 R-g-close-79, `--all-features` tests | M102a | done 2026-12-15 (`a77ca33c`) |
| T102.3 R-g-close-38, the audit's rows | M102a | done 2026-12-15 (W1013 and W1014 per row; the drive judges by key) |
| T102.4 M64's reload gaps | M102a | done 2026-12-15 (container classes: Q7, not built) |
| T102.5 R-g-robust-5 | M102a | done 2026-12-15 (handle round trip; shown in one image by a side-tagged allocator, not two) |
| T102.6 R-g-close-23 | M102a | done 2026-12-15 (shown in one image: the dead entry's state a swapped-out image keeps) |
| T102.7 R-g-gpu-8, the glass scratch | M102b | done 2026-12-15 (358,400 B for the 4K panel; K102.2 +0.65%) |
| T102.8 R-g-close-25, gesture steps | M102b | measured 2026-12-15: K102.3 fired; every firmware +0 B (none runs on the driver), the driver twin −976 B; not shipped (`docs/results-embedded.md`) |
| T102.9 the shadow seam | M102b | done 2026-12-15 (the command carries its caster; no stored golden holds a shadow, so none moved) |
| T102.10 `ui_check.py`'s p50 line | M102c | done 2026-12-15 (information only) |
| T102.11 R-g-close-76 | M102c | done 2026-12-15 (`run`'s tail is `ended`, held in flight by a unit test) |
| T102.12 R-g-close-77 | M102c | done 2026-12-15: already fixed at `ff2c00bc` (M97a serialised the tests, the review's second remedy) |
| T102.13 R-g-close-52 | M102c | done 2026-12-15 (13 scripts, not 7; a static check holds every script with legs) |
| T102.14 R-g-close-19 | M102c | done 2026-12-15 (a same-content second window: +1.3 MB software, +5.4 MB GPU) |
| T102.15 the intermittent three | M102c | done 2026-12-15: -75 0/40 (not reproduced), -58 1/40 (T102.18), -71 15/40 (T102.19) |
| T102.19 R-g-close-71, a tap lost after HOME | M102c | fixed 2026-12-17: the drive's, not upstream's (the re-check before an upstream report overturned the known limit); 0 of 40 after, 15 of 40 before; a latched-touch defect found on the way is fixed |
| T102.20 the audit's row walk kept rows out of line | close | fixed 2026-12-15: found by the close's `just ci c53bc419` |
| T102.18 R-g-close-58, a veil's bleed | M102c | done 2026-12-15 (`Veil::clips_children`) |
| T102.16 T49.12 | M102d | done 2026-12-15 (§5's second branch: `release` 6.33 s, `[profile.hot]` 1.89 s, both on a loaded machine; `docs/step4-hot-reload.md`) |
| T102.17 a GPUI arm | M102e | built, at the matched point (`foreign/gpui/`); its figures wait for the next `just compare` |
