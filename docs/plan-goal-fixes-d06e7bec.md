# M92 — closing the gap to the goals (T92.0–T92.101)

> **Status: reviewed and revised 2026-11-16. Not started.** The plan
> for what `docs/results-review-d06e7bec.md` found: 146 findings
> against the owner's goals, no S0 or S1, 23 S2. A seven-lens review of
> the first draft (`docs/results-plan-review-m92.md`: 93 findings, 14
> blocking) is applied here, and §6 records what each finding changed.
> All eighteen of §4's decisions are taken: D1 to D5 on 2026-11-16, and
> D6 to D18 on 2026-11-17, each as recommended.

## 0. Where it stands

The review judged the code against two sentences: to be "the/or among
the fastest/most resource efficient GUI frameworks that works for
embedded, mobile and desktop", and to be "highly modular, through traits
and feature flags, so that it can be tailored to its intended use by the
consumer".

- **Its verdicts** (results §2): speed, resource efficiency, embedded and
  both kinds of modularity are partly met. Desktop is met on Linux/X11
  and unproven elsewhere. Mobile is not met.
- **Its findings are readings.** A CI run was in progress, so no
  reviewer built or measured anything. Every quantity in the results doc
  is quoted from another doc or is an expectation.
- **Many findings are one defect seen from several areas.** The font
  findings appear in five. So this plan is built around the review's
  root causes (results §3), and one task usually closes several ids.
- **`main` is at `68036dd3`.** M91 is closed with nothing open.

**What this machine has and lacks** (read 2026-11-16, and probed again
by T92.3 on 2026-11-17, whose entries are R-g-close-1 to 12 in the
results doc; a task that needs one of these says so):

- Has: the `thumbv7em-none-eabihf`, `aarch64-linux-android` and
  `i686-unknown-linux-musl` targets declared in `rust-toolchain.toml`;
  `x86_64-linux-android`, `armv7-linux-androideabi` and
  `wasm32-unknown-unknown` installed but not declared; qemu-system-arm
  (`scripts/check_stack.sh` already runs `fwq` on mps2-an386); an
  Android SDK under `~/Android/Sdk` with an emulator, an NDK, an
  android-34 x86_64 image and two AVDs; `/dev/kvm`; cargo-apk and
  cargo-ndk; python-xlib, wmctrl, xprop, taskset, chrt, ibus;
  cargo-deny and mdbook.
- Has since 2026-11-17, installed but not declared in
  `rust-toolchain.toml`: the `thumbv6m-none-eabi`,
  `riscv32imc-unknown-none-elf`, `x86_64-pc-windows-msvc`,
  `x86_64-pc-windows-gnu`, `aarch64-apple-darwin` and
  `aarch64-apple-ios` targets. They type-check; none of them links a
  window or runs.
- Has, found by T92.3: a C toolchain for thumb (arm-none-eabi-gcc
  13.2.1 with newlib, so D16 is met); weston 13 with its headless back
  end (D17 is met; sway, cage and labwc are absent); lavapipe; OpenJDK
  21; `/dev/kvm`, usable by this user.
- Lacks: xdotool; cargo-hack; Xvfb; `qemu-system-riscv32` and a RISC-V
  C toolchain; any Windows or Apple linker or runner (no MinGW, no
  Wine). adb and the emulator are not on PATH, and the Android SDK and
  NDK variables are unset.
- On 2026-11-17 `xrandr` listed one monitor, so a live leg had no
  secondary monitor to open on.

## 1. The protocol every task follows

M91's protocol (`docs/plan-review-fixes-26ff183.md` §1) holds here:
name the test that should have caught it, show it red, fix it in the
framework, show it green, docs in the same commit. Five things are
added, because this plan is mostly about cost and reach rather than
wrong behaviour.

1. **A cost finding is shown by an arm, and the arm is built first.**
   The task's first commit adds the bench arm or the probe, proves it
   moves under its own injection, and records the baseline: eight
   interleaved runs a side under `just bench-lock`, against the task's
   parent commit, in one binary. Only then is the fix built. If the
   baseline shows the cost is inside the arm's own spread, the finding
   closes as `measured`.
2. **Every optimisation has a kill rule, written before the build.**
   Where a task writes *Kill*, that is the stop. Where it writes none,
   the default applies: the fix ships only if the candidate's eight
   runs lie outside the baseline's spread on the task's named row
   (faster: the candidate's maximum under the baseline's minimum), and
   no row of the frame arm is above its parent's spread. Otherwise it
   is reverted and the finding closes as `measured`, with the numbers.
   Where no baseline exists yet, the task says "set from the baseline":
   the number goes into this plan, in the task, in the commit that
   records the baseline, before the fix is built. A fired kill rule is
   recorded in the task and in the results doc that owns the number,
   and the code is not shipped.
3. **A reach finding is shown on the target.** "Cannot start on Android"
   is shown by starting on Android. Where this machine cannot run the
   target, the task builds for it, and the finding closes as
   `fixed-unshown` with the reason, never as `fixed`.
4. **A seam is not done with one implementation.** A new trait or hook
   ships with a second implementation outside the crate that defines it,
   in a test or a fixture, and an injection showing that a wrapper which
   fails to forward it goes red (AGENT.md, "a provided method is right
   for a leaf and wrong for a wrapper"). A new method on `Session` is
   required, never provided, and `Hot` (the hot-reload forwarder) and
   `fixtures/miri-reload` implement it in the same commit.
5. **A break that later seams are written against lands before them.**
   `Renderer`'s new shape (T92.46) lands before the device canvas, and
   the surface seam (T92.54) before T92.66.

**Every task has a Show.** A task with nothing to run says "docs only",
and its red is the quoted contradiction.

**One root cause per commit.** The subject names the task and every id
that commit closes: `fix(M92, T92.20, R-g-deps-1, R-g-feat-2): …`. This
replaces M91's "one finding per commit", which cannot hold where six
ids are one manifest line.

**"The frame arm" is K3's** (`docs/plan-iced-roadmap.md`, "K3 — the
frame arms"): `R=1 benches-competitive/run.sh -p fulgurite-frame`, rows
`idle (floor)`, `ALL rows: +paint` and `+render (damage)`, eight
invocations a side against the task's parent under `just bench-lock`,
with the spread printed. It is read one-sided, by K82c's recorded
ruling: a faster median is not a firing. A base run whose spread
contains a figure an earlier close recorded as a firing was taken on a
loaded machine and is re-run (M86's K86b precedent). Wakes are
`just idle-count`, not a timing row.

**Budgets are stops**, as in M91: `Style` 84 B and `NodeState` 88 B (D4
of the iced roadmap), the firmware ceiling, K4's per-task cap on
`firmware_interactive` (`just firmware-delta <parent>`), `just stack`
for emitted layout code, and the zero-statics rule of
`scripts/check_bss.sh`. K91d's rect arm (`docs/results-gpu.md` §2a) and
the frame arm bind any task that touches the paint or layout path.
**From group 1 on the firmware gates judge on the size profile** (D15,
decided; switched 2026-11-18): the ceiling is **46 KB (47,104 B)** and
K4 is **550 B per task**, both on `size`, and the stack budget is
unchanged. `docs/results-embedded.md` ("The size profile is the gated
one") defines them and says which build each gate reads; the opt-3
column is printed by `scripts/check_text.sh` on every run and gates
nothing. Through group 0 they judged Cargo's default release, with the
80 KB ceiling and the 1,000 B K4 of `docs/plan-iced-roadmap.md`.

**API breaks cost nothing here (D4, decided).** A fix that changes a
public signature lands with its task and is taken even for a slight
improvement. No break is deferred or batched, no compatibility alias is
kept, and no default is kept only because a consumer's build would
change. The book and every example move in the same commit.

## 2. The tasks

Ids are `R-g-<area>-<n>` in `docs/results-review-d06e7bec.md` §4 and §5.
The appendix maps every id to its task. Each task lists what is wrong,
then **Arm** or **Show**, **Fix**, **Kill**, **Gate**, **Depends** and
**Fallback** where they apply. Claims, locations and the reviewers'
showings live in the results doc and are not repeated.

### Phase 0 — measure and design, before anything is fixed

**T92.0 — the ledger and the gate this plan stands on.**
- The ledger. `scripts/check_review_ledger.py` is hard-wired to M91's
  pair in five places, and all five change:
  1. The plan and results paths are module constants. They become a
     table of pairs in the script, and the script takes the pair's
     name.
  2. `defined_ids` opens only on headings that start "Surviving
     findings", "Follow-up", "Found while closing" or "Critic's own
     finding". The prefixes move into the pair's table entry. For this
     pair they are "Findings by area", "The critic" and "Found while
     closing".
  3. The "at least 100 ids" bound becomes the pair's own floor: 146 for
     this pair, and the count is printed.
  4. Every message names the pair's files, not the constants.
  5. The five plants (`scripts/selftest/plants/static/ledger-*.sh`)
     name M91's paths. This pair gains its own: a dropped row, a
     duplicated row, an unknown status, and a renamed "Findings by
     area" heading that must produce the "only N finding ids defined"
     refusal.
- `docs/results-review-d06e7bec.md` gains a "Found while closing"
  section for `R-g-close-n`: defects found while building or closing.
  T92.3's probes and T92.23's read file theirs there.
- `just static` runs the script once per pair.
- The appendix below is already in the format the changed script reads:
  the markers, the lowercase header, five cells a row.
- Show: before the change, the script pointed at this pair exits on "no
  ledger markers" or defines 0 ids. After it: "146 ids defined, each in
  exactly one of 146 rows", and each plant red by name.
- `idle-count`. The leg that read 64 against 63 is the live-`.lss` leg
  (`scripts/idle_count.py`: its bound is `periods + 1 + 2`, with no
  slack). The script sums voluntary and involuntary switches and has
  never printed them apart, so the cause is unknown. Two candidates:
  the extra switch was involuntary, or it was a real 250 ms poll that
  landed between the moment `phase()` takes its elapsed time and the
  moment `sample()` reads the counter.
  - Show, in order: (a) print both counters, and the two counter-read
    timestamps, on every leg. (b) Derive `periods` from the two
    counter-read timestamps, so the gap cannot hold an uncounted wake:
    red is a run with a sleep injected in `sample()` before the counter
    read, which reads one over the bound before and at the bound after.
    (c) Count voluntary switches only: the setup assertion is
    "involuntary >= 1" on a run with the launch and a hog pinned to one
    core by taskset. If three tries do not produce one, (c) is recorded
    as not produced and (b) is the fix.
  - Gate: the injected 10 Hz wake still fires. Every leg prints its
    quantity beside its bound, so a quiet run sitting on the bound is
    visible.
- **Built 2026-11-17.** The ledger half went as written, and the
  appendix needed no change. This pair has five plants, not four: the
  fifth files an id under "Found while closing" with no row, since that
  section starts empty. The `idle-count` half found **both candidates
  real**, and `docs/results-frame-cost.md` ("What a wake is") has every
  run.
  - (a) On the first run with the counters apart, beside three building
    agents, the leg fired on the scheduler's switches alone.
  - (b) went red and green as written, on the voluntary count.
  - (c) **The setup named above did not produce an involuntary switch**
    in three tries. A setup that mirrors the real condition did: ambient
    build load, and a pinned core shared with eight frequently waking
    tasks. Voluntary-only counting shipped on those runs. That departs
    from "recorded as not produced and (b) is the fix", because (a) had
    already measured the involuntary switches firing the leg.
  - The gate fires on a poll changed to 10 Hz. Only the `lss-still` leg
    was run; the other three legs take the same changes unrun.
  - A close still wants a quiet machine for its timing rows. This leg no
    longer needs one.

**T92.1 — the comparison with other frameworks, desktop half**
(R-g-critic-1).
- What is true: `benches-competitive/` is already in this repository as
  its own workspace, with seven fulgurite arms and vello-cpu. What is
  outside is the competitors: `competitors.sh` reads the gtk, qt,
  slint, apps and bench5 harnesses from a Lumen checkout, and
  `resources.sh` reads Lumen's `measure.sh` and its apps. The table was
  last measured 2026-09-22; the commit count since is taken, with its
  method, when the task starts (the review's "611" does not reproduce).
- Fix (D5): vendor, or pin by URL and revision, the competitor harness
  sources that are not Lumen itself, after checking each one's licence.
  Lumen's own arm cannot be vendored and prints a named skip.
- Add a `Host::pump_with` row under the default `Boundaries` strategy
  beside the hand-assembled layout-plus-paint row, and publish it as the
  headline. The hand-assembled row is what the old ratios describe.
- Decide the Slint frame arm in the task: build it, or record why not.
- Add a comparison recipe to the justfile that writes the measured SHA
  and the date into `docs/results-competitive.md`.
- Correct every figure the book and AGENT.md cite from that doc.
- Show: with both Lumen paths pointing at an empty directory, every
  non-Lumen arm builds and runs and each Lumen arm prints its skip. Red
  today: FAILED rows.
- Gate: the same run, in `check-extra`, so the harness cannot rot.
- The embedded arm is T92.49, after the firmware draws pixels. The
  comparison is re-run at the closing SHA by T92.100.
- **Built 2026-11-18**; measured at `aef2e72e`. The figures are in
  `docs/results-competitive.md` §8, written by `just compare`.
  - The harness is vendored under `benches-competitive/foreign/`, with
    the licence check in its manifest. The Lumen arms skip by name.
  - The commit count: §7 was measured at `cb00b43e`. `git rev-list
    --count cb00b43e..d06e7bec` is 838, and 549 of those touch
    `crates/`.
  - **The Slint frame arm is built.** Slint has no stop before pixels,
    so it is in a table of its own beside the rows that rasterise the
    damage.
  - **`Host::pump_with` costs about 1.8 times the hand-assembled loop**
    on the arm's tree, because a hand-written `update` marks the whole
    tree. The headline ratios fall by that factor.
  - **Overturned: nothing in the book or in AGENT.md cites a figure
    from that document.** The book cites the document once, and that
    sentence said it measures both backends against other toolkits. It
    measures neither backend. The sentence is corrected.
  - **Found: fulgurite's hand-assembled rows are slower than on
    2026-09-22 while every pinned control arm is faster.** Not
    bisected. It is a candidate for the speed phase.
  - **Found: the reference machine reports an i9-14900K**, where every
    results document says i9-13900KF.
  - **Not measured:** idle RSS for every arm but fulgurite's, since the
    reference GPU's driver was not loaded. T92.100 owed it. On 2026-11-27
    iced, Xilem and Lumen were read on the RTX 4070; Qt, GTK and Slint
    draw with Mesa's GL on the Xephyr display and are still owed
    (`docs/results-competitive.md`, "Idle RSS on the reference GPU").
  - `just compare-smoke` is in `check-extra`. It needs a display.

**T92.2 — the profile a consumer ships** (R-g-mem-5, R-g-emb-9,
R-g-deps-2, R-g-mem-11, R-g-deps-3). Every recorded size, the 80 KB
ceiling and the stack figure are at opt-level 3, without LTO, at 16
codegen units.
- Measure: build the four firmwares, `fixtures/binsize` and
  `examples/minimal` under three profiles (today's release; a size
  profile; a speed profile with LTO and one codegen unit) and record
  all three columns in `docs/results-embedded.md`. `firmware_build`
  hard-codes `cargo build --release` (`scripts/lib/firmware.sh`), so it
  gains a profile parameter. With the parameter unset every existing
  gate reads `release` and no headline moves.
- Record T92.40's symbol sizes and the `firmware_interactive` headline
  under all three, since LTO may change what T92.40 is worth.
- `benches-competitive/Cargo.toml` already builds with LTO, one codegen
  unit, strip and abort. That is one consumer-profile column for the
  desktop, and it is reused, not re-invented.
- A library cannot ship a profile: Cargo reads profiles from the
  top-level workspace only (the root manifest says so beside
  `release-small`). So the recommended profile reaches a consumer as a
  book snippet, included by anchor from this manifest (D9).
- Gate the desktop binary size (R-g-mem-11) on `examples/minimal` built
  alone: a headline row, a 2% tolerance, per-crate symbol totals
  printed when it fires. Plant: add `fulgurite-winit/a11y` to minimal
  (a measured +4.12 MiB) and watch it fail.
- `docs/results-simd.md` calls SSE2 ratios AVX2 ratios (R-g-deps-3).
  Show: count `ymm` operands in the blit loop of a default build (0
  expected) and of one built for x86-64-v3. Re-measure the blit arm
  under both, eight runs a side, and state at the `simd` feature which
  a default build gets.
- Show (the gate): the plant above. The measurements are records.
- Depends: the measurement waits on nothing. Committing the profiles to
  the workspace and naming one in the book is D9. Which profile the
  ceiling, K4 and `just stack` judge on is D15.
- **Built 2026-11-17.** `docs/results-embedded.md` ("The profile a
  consumer ships") owns every figure; what the later tasks need:
  - The profiles are `size` (opt-level "z") and `speed` in the root
    manifest. `FULGURITE_FIRMWARE_PROFILE` selects one in
    `scripts/lib/firmware.sh` and `scripts/check_stack.sh`; unset, both
    build `--release`. `just profile-sizes` prints all three columns.
  - `firmware_interactive` `.text`: 64,504 B on `release`, 36,992 B on
    `size` (−42.7%), 60,154 B on `speed`. The stack falls under both
    LTO profiles and stays under the model.
  - **T92.40 is worth about 2.8 KB on `release` and at most 52 B on
    `size`.** With LTO and `panic = "abort"` the fixture's panic
    handler, which ignores its argument, lets the linker drop the
    formatting: `is_printable`, `escape_debug_ext` and `Formatter::pad`
    are 0 symbols, `.rodata` loses 4.9 KB with them, and
    `slice_error_fail` is two stubs of 52 B. T92.40's bound-0 class is
    still red on that one symbol under `size`.
  - **D15's budget, as proposed** (in force since 2026-11-18; "The
    switch" below). Ceiling: 81,920 / 64,504 =
    1.2700 headroom today, × 36,992 = 46,980 B, rounded up to a whole
    kilobyte: **46 KB (47,104 B)**. K4: 1,000 × 36,992 / 64,504 = 573,
    rounded to 50: **550 B**. The stack budget and model are unchanged.
    `scripts/check_text.sh`'s fixed bounds (cascade delta, binding's
    own bytes) and its headline row need re-measuring at the switch.
  - **The switch is not one variable.** Under `size`,
    `scripts/check_text.sh` fails its own preconditions: LTO inlines
    `cascade_range`, `update_marked` and the binding symbols, so three
    binaries read as pricing nothing, and a bound-0 symbol class can
    read 0 because the function was inlined. The symbol checks need a
    form LTO cannot erase, or a `release` build kept beside the `size`
    one for them. T92.40's bound-0 class has the same problem.
  - The desktop gate is `scripts/check_minimal_size.sh`, in
    `just release-window-shape`. Its plant (`a11y` on minimal) is red at
    +2,913,712 B (+101.91%), not the +4.12 MiB the task quoted: that
    figure was the showcase's whole file with `a11y`, and this is
    minimal's `.text`.
  - **The switch, made 2026-11-18** (`docs/results-embedded.md`, "The
    size profile is the gated one", owns the figures). Unset,
    `FULGURITE_FIRMWARE_PROFILE` is `size`. The ceiling is 47,104 B, K4
    550 B, the cascade delta's bound 2,304 B over 1,966 B, and the
    binding's own bytes 896 B over 778 B. The symbol checks took the
    second of the two forms above: `scripts/lib/firmware.sh` builds a
    `release` names build beside the `size` one, names are read from it
    and bytes from the gated binary, and the forbidden classes are
    counted in both. Three things later tasks need:
    - **Float formatting cannot show on `size`.** The `f32::clamp` plant
      is 18 symbols and +22,842 B on `release`, and 0 symbols and −14 B
      on `size`. A task that removes panic formatting (T92.40) has its
      bound-0 class read on the names build, and is worth what T92.2
      measured on the gated column: at most 52 B.
    - **`just firmware-delta` builds the base with this tree's script**
      and this tree's definition of the profile, so a base older than
      the profile is still a `size` build. Its first line names the
      profile.
    - **`just firmware` is two builds now**, and `just stack`'s gated
      leg is `size`; the dev leg is still a record.
  - **The stack headline was stale**: `release` reads 1,296 B a cold
    frame, not 1,216 B, with 32 B left under the model. Nothing holds
    the headline to the measurement. Corrected in the results doc; the
    cause was not bisected.
  - `panic = "abort"` ends the process when a background job panics, so
    `App::failed` is never asked. The book says so beside the snippet.
  - **R-g-deps-3, measured 2026-11-18** (`docs/results-simd.md`,
    "Which lanes a default build gets"): a default `simd` build names 0
    `ymm` registers in the blit and 25 `xmm`; built for x86-64-v3 it
    names 4 and 0. The blit arm at 1080p reads 0.521 ms scalar, 0.234
    SSE2, 0.218 AVX2, and the two `simd` spreads overlap there; at 4K
    AVX2 is 6.4% ahead. The doc's ratios are SSE2 ratios. No runtime
    dispatch was built (it needs `unsafe`); the feature's manifest
    comment now says which lanes a default build gets.

**T92.3 — platform probes** (new; feeds T92.24, T92.45, T92.67).
Probes that decide the shape of later phases, run once, by hand.
- Type-check the `no_std` core and the four firmwares for
  `thumbv6m-none-eabi` (no FPU, no atomic compare-and-swap), and for a
  riscv32 target if one installs.
- Type-check `fulgurite-winit` for one Windows and one Apple desktop
  target and for `aarch64-apple-ios`. A check links nothing.
- Check that Xephyr delivers VisibilityNotify to a fully covered
  window, with python-xlib selecting the mask (T92.67 stands on it).
- Show: each probe's first error, or "clean", recorded in the results
  doc's "Found while closing" section as `R-g-close-n` with a task. A
  target that does not install is named as such. Nothing is fixed here.
- The Android emulator is not probed here: D3 says to try it when
  T92.50 starts. §0 records what is installed.
- **Run 2026-11-17, at `93d514ec`.** Twelve entries, R-g-close-1 to 12.
  - Clean: both embedded targets (checked and linked, both tiers);
    Windows and macOS on all 21 configurations; Xephyr's
    VisibilityNotify, so T92.67 keeps its live leg.
  - Two first errors. `dialogs` on iOS fails inside `rfd`, which has no
    iOS back end (R-g-close-5, for T92.24's allow list). The window
    crate's `agent` and `a11y` do not compile together on any target,
    so T92.24 cannot use `--all-features` as a row until T92.20 has
    fixed R-g-feat-9 (R-g-close-6).
  - Beyond the three listed probes it read what D16, D17 and D3 depend
    on: R-g-close-8 to 12.

**T92.4 — the seams, designed once** (new; no code). Fonts, the frame
loop and pixels interlock, and D4 makes breaking them cheapest now. One
decision record in `docs/`, written before group 1 starts, answers:
- The driver: what it owns (intake, dispatch, update, layout, place,
  paint, finish, the next deadline), what the host supplies (a clock, a
  surface, input, a font source, a text painter), what stays in `Host`.
  The pass sequence and the pacing policy are two seams, not one. It
  lives in the core unless T92.30's kill says otherwise (D1).
- Which painter-call stream two hosts must agree on, and the wrapper
  both hash it through (T92.30's gate needs this).
- How a fired timer reaches an application below std (T92.31).
- Fonts: how a consumer's font source crosses the hot-reload boundary.
  The default direction is that it crosses as data (paths and borrowed
  bytes) through one required `Session` method and the loader builds
  the renderer's stack from it. Whether the library's measurer then
  borrows that stack (one stack; `FontStack` becomes a stamped type and
  `vector-text` joins the stamp's feature list) or builds its own (two
  stacks in a hot session, recorded as a limit) is decided here.
- The text-paint seam (T92.16), and whether a renderer that drops
  fontdue is a feature split or a crate.
- The device canvas (T92.41): generic over the pixel format, or a
  separate small renderer; where the SDF, blend and row kernels live so
  a `no_std` build reaches them; which commands a device tier carries;
  whether the destination may be translucent (R-g-raster-12).
- Show: docs only. T92.10, T92.14 to T92.16, T92.30 to T92.35 and
  T92.41 cite it, and each records where building proved it wrong.

**T92.5 — the five consumers, measured as they are today** (new). The
goal is "tailored to its intended use", and nothing measures a consumer
of each kind. One table in a new results doc for the consumer builds,
each figure citing the doc that owns it:

| archetype | built from | figures |
|---|---|---|
| small MCU UI | `firmware_interactive` today; `firmware_partial` after T92.43 | `.text`, RAM for the tree, stack, pixels drawn |
| Android app | T92.50's example | package size, first frame, resident memory |
| X11-only kiosk | `examples/minimal` with T92.20's features | `.text`, crate count, idle RSS |
| GPU-only desktop | `examples/minimal` with T92.22's features | `.text`, crate count, idle RSS |
| default desktop | `examples/minimal` | `.text`, crate count, idle RSS, clean build time, `app.perf` input latency |

- Today three rows cannot be built as specified. The baseline records
  that ("does not start", "no feature drops it", "draws no pixels")
  beside the nearest build that exists.
- Ceilings are set from the baselines, in this task's commit: default
  desktop at its baseline plus 2% (`.text`, RSS) and at its eight-run
  maximum (latency); the two trimmed desktops strictly under the
  default desktop's figure at the same commit; the MCU row at the
  thresholds `docs/results-embedded.md` already states. Android has no
  baseline, so its ceilings are written when T92.50 first measures.
- Show: the table, with each quantity beside its ceiling or the words
  "no baseline". No new fixture unless an archetype has no artifact.
- T92.100 re-measures it. The stop rule (§3) reads it.
- **Built 2026-11-18** at `aaa8fb8e`: `docs/results-consumers.md`, and
  `just consumers` for the desktop rows. No new fixture.
  - The MCU row holds its three thresholds. The default desktop's
    ceilings are 2,916,422 B of `.text`, 28,127 kB idle and 0.860 ms.
  - The X11-only row equals the default on all three quantities, since
    no feature drops anything. The nearest GPU-only build is 2.39 times
    the default's `.text` and has 36 more crates.
  - **The GPU row's idle RSS was not measured**: the reference GPU's
    driver was not loaded. T92.100 owed it; it was taken on 2026-11-27,
    190,076 kB against the gpu build's 190,392 kB
    (`docs/results-consumers.md`, "The GPU row on the reference GPU").
  - **One ceiling as stated here cannot be met.** A GPU-only build's
    RSS cannot come "strictly under the default desktop's figure",
    because an opened context costs about 174 MB
    (`docs/results-gpu.md` §5). T92.22 should judge that one quantity
    against the gpu build before the feature.
  - The task names no ceiling for crate count or build time. The count's
    ceiling is the count (99). The build time has none.

**Close group 0: Phase 0.**

### Phase A — fonts

The largest item in the framework's own memory, and the first thing a
consumer on any new platform hits. Root cause: `FontStack::system()` has
four call sites outside tests (`Offscreen::with_shaping` and
`Local::with_stack` in the shell's session, the window slot, and the
headless shot path) and nothing accepts a stack.

**T92.10 — a font source a consumer supplies** (R-g-mem-3, R-g-trait-2,
R-g-text-1, R-g-mob-3).
- Fix: `Program` takes a font source, and all four sites take their
  stack from it. Under D4 no site keeps a silent `system()` of its own:
  `system()` is what `Program` passes when the consumer says nothing.
- The candidate list gains Android and iOS paths and an environment
  override. A bundled fallback face ships behind a feature that is off
  by default (D2, decided); its licence must allow redistribution, and
  its size is recorded in `docs/results-embedded.md`'s desktop table.
- Hot reload: the program lives in the library and the renderer in the
  loader (`session::abi_fields`: no `FontStack` crosses the seam
  today). The source crosses as T92.4 decided, through two required
  `Session` methods: the source out as owned data, and one shared fonts
  object in. So a hot session has one stack and `FontStack` is not a
  stamped type. No concrete `FontStack` goes on `Session` or `Backend`,
  or T92.16 rewrites both.
- Show 1: a headless `Program` host given a stack built from the pinned
  test face measures and paints with it. It runs inside
  `scripts/fonts_masked.sh`'s pinned leg, so the alternative is block
  metrics on every machine: the pinned face is DejaVu Sans, which is
  also a system candidate, and without the mask a host that ignored the
  stack would pass wherever Noto is absent. Red today: no entry point.
- Show 2, two injections by name: `Local` ignores the stack (red on
  width); `Offscreen` ignores it (red on ink).
- Show 3: with the system paths masked and no source supplied, the
  session reports the block fallback through the agent. Today it is one
  stderr line from the window slot.
- Show 4 (rule 4): `Hot` does not forward the method; `just
  hot-window-drive` on `fixtures/hot-window` goes red.
- Depends: T92.4.
- **Built 2026-11-18.** `Program::fonts` takes a `fonts::FontSource`; a
  session is built with no stack and is lent one by whoever drives it
  (`fonts::lend`, `Offscreen::for_session`); `Session::shaping` is
  replaced by the source's mode. `docs/seams-decision.md` §4 has the
  names and the four things its sketch lacked.
  - The feature is `bundled-font` (the shell's, forwarded by the window
    crate): DejaVu Sans, the committed test face, whose licence file is
    beside it. Its cost is in `docs/results-embedded.md`, "The desktop".
  - The override is `FULGURITE_FONT`, with `FULGURITE_FONT_BOLD`.
  - Show 1 and Show 3 are `tests/font_source.rs`, a row of
    `scripts/fonts_masked.sh`'s pinned leg. Show 2's two injections and
    two more are in the commit. Show 4 is step 1 of the hot leg of
    `just hot-window-drive`.
  - **Not shown on a target:** the Android and iOS paths. None exists
    on this machine, so R-g-mob-3 and the mobile half of R-g-text-1
    close `fixed-unshown`; T92.50's emulator is where the Android paths
    are first read. The Fedora, Arch and openSUSE paths are unchecked
    too.
  - **What building found.** A session nobody lends fonts to measures
    with the block stand-in. `tests/one_path.rs` caught the first such
    site at once: a session booted by `hot::boot` and never lent drew a
    different frame from the in-process one. Forty sites in tests,
    examples and fixtures gained a lend.

**T92.11 — one stack per process** (R-g-mem-1, R-g-desk-2, R-g-text-3).
The session and the window slot each build a stack, and windows share
nothing.
- Arm: a same-content fixture (both windows show the same Latin and
  Arabic text) under the counting allocator of the shell's
  `tests/font_heap.rs`, with a parse counter keyed by face path and
  index. It prints faces parsed and font heap per window. `windows-rss`
  cannot be the arm: it reads VmRSS only, and its fixture's second
  window is the only one that lays out Arabic, so its second window
  loads fallback faces the first never needed
  (`docs/results-windows.md` records +74.5 MB for that reason).
- Fix: the session's stack is the window's (one `Arc`), and a second
  window clones it. In a hot session, whichever of T92.4's two answers
  holds is stated here with its measured heap.
- Kill: the second window parses any face the first already parsed
  (count above 0), or its counted font heap exceeds 10% of the first's.
  Stated per path: in-process, and hot.
- Gate: the arm's two figures, bounded, in `just ci`; and font heap
  before and after one hot swap, bound 0 growth.
- `windows-rss` is re-read after the fix and recorded, not judged.
- Depends: T92.10.
- **Built 2026-11-18. The kill did not fire on either path.**
  `docs/results-text.md` ("one stack per process") owns the figures.
  - In process: the second window parses 0 faces and adds 0.0% of the
    first's font heap, where it parsed every face again and added 100.0%
    with a stack per call.
  - Hot: T92.4's answer C holds. The library's session is lent the
    loader's stack and parses nothing, and the loader parses each face
    once over six swaps. The measured heap is in the same section.
  - The fix is `FontStack::shared`: the process's stack for a source,
    held weakly, so it is freed with its last session and renderer. A
    source that differs only in its mode takes a clone that shares
    every parsed face.
  - The gate is three tests in `tests/font_sharing.rs`, run by `just
    fonts`, which `just dev-shape` runs; its system arm is in
    `scripts/fonts_masked.sh`'s system list. The hot path's is
    `fonts_gate` in `scripts/hot_window_drive.py`, in `just live`.
  - **The heap bound across a swap cannot tell the two builds apart in
    process.** A stack per swap replaces one stack with an equal one, so
    the live heap is the same before and after either way. The parse
    count is the bound that fires; the heap bound stays as a check on
    accumulation.
  - `windows-rss`, software leg only, in `docs/results-windows.md`:
    +74.5 MB to +29.4 MB for the second window. The GPU legs were not
    re-read then, since the reference GPU's driver was not loaded; they
    were on 2026-11-27, and K89b's GPU share holds at 2.2 MB, 13%
    (`docs/results-windows.md`, "The GPU legs re-read").

**T92.12 — a fallback question does not parse a face** (R-g-mem-2,
R-g-text-2). `fallback_for` fully parses each face in list order to
answer one coverage question.
- Arm: heap and time for a label holding one CJK character, one emoji,
  and one codepoint no face covers.
- Fix: answer coverage from the face's character map alone, and parse
  only the face that covers it. `ttf-parser` 0.25 is what fontdue
  builds on and is already an optional dependency of the shell; its
  lazy face parse and glyph lookup need no heap. No patched fontdue
  (R-close-5's ruling).
- Kill: the coverage read's heap or its time exceeds 10% of that face's
  full parse (both printed), or it needs `unsafe`.
- Gate: the arm's heap figure, bounded at a number set from the
  baseline, in `docs/results-text.md`.
- **Built 2026-11-18. The kill did not fire.** `docs/results-text.md`
  ("a fallback question") owns the figures.
  - The baseline: a label of a CJK character, an emoji and a private-use
    codepoint parsed all ten installed fallback faces on the reference
    machine and kept 478.8 MB, in 1.83 s. A question was a parse.
  - The fix is `Coverage` in the shell's `text.rs`: a face file's table
    directory and `cmap` table are read, and nothing else. The label now
    parses the two faces that draw it. The eight that were only asked
    keep 323,683 B between them.
  - The kill's figures, worst face: a question peaks at 0.38% of that
    face's parse heap and takes 1.68% of its time. No `unsafe`.
  - The bounds, set from the baseline: one question keeps at most 1% of
    its face's parse, and the system label's questions at most 1 MiB.
  - **What building found.** The map had to answer exactly as fontdue's
    parsed face does, or a character moves to another face. A test over
    every codepoint found two differences in the first build: glyph 0
    in a subtable, and U+FFFF.
  - The shell's `truetype` now names ttf-parser directly. It was
    fontdue's already, so the graph gains no package.
  - A character no face has still walks the whole list on every run
    that holds it. Each step is a table lookup now, so no miss memo was
    built.

**T92.13 — face bytes held once** (R-g-text-8).
- What is true: in the default `truetype` build no byte copy outlives
  the parse, except the bold face's bytes kept until first use. The
  duplicates exist under `shaping` (bytes interned, re-read on each hot
  swap) and `vector-text` (an `Arc<[u8]>` per stack), both off by
  default.
- Arm: `tests/font_heap.rs` with `--features shaping,vector-text` and a
  large face, after one Complex run. The default build's row is the
  unparsed bold bytes only, recorded as such.
- Fix: one shared `Arc<[u8]>` handed to fontdue, rustybuzz and
  ttf-parser. No mmap: it needs `unsafe`, which the shell forbids.
- Kill: closes as `measured` if the live duplicate under
  `shaping,vector-text` is under one file size per face (K81c already
  allows one copy plus 64 KiB under `shaping` alone).
- **Built 2026-11-18. The kill did not fire.** `docs/results-text.md`
  ("face bytes held once") owns the figures.
  - The baseline under `shaping,vector-text`, above the application's own
    buffer and the parse: a face file held 2.06 file sizes where 1 is
    needed, and a buffer the application shares 2.06 where 0 is.
  - **"What is true" above was true of files only.** In the default
    build a stack over bytes the application already holds, shared or
    static, copied its bold face and kept the copy until the first bold
    run.
  - The fix: one buffer per face. The bold face, the outlines and the
    shaper hold the buffer the stack was given, and a face file is one
    buffer per process. The shaper leaks a reference, not a copy. After:
    1.06 for a file, 0.06 for shared or static bytes (the 0.06 is the
    shaper's own 44 KB).
  - **R-g-close-18, shown and fixed:** four sources over one static face
    held 4.00 file sizes, and hold 1.00 through the new
    `FaceRef::from_static`. `FaceRef::bytes` takes an `Arc` only. Not
    zero: a face reference stays owned, as `docs/seams-decision.md` §4
    decided, so one copy per process is the cost of a source that can
    cross a hot library's boundary.
  - K81c's test asserted, as its setup, the duplicate this task removes;
    it holds the tighter bound under `vector-text` now. Nothing had run
    `font_heap` with both features.
  - Not measured: the per-swap re-read. It follows from T92.11's hot
    gate, since the shaper's table is the loader's.

**T92.14 — how often text is re-shaped: the arm.** Every run meeting a
damage region is re-shaped on every raster call.
- Arm: a text-heavy frame with one damaged region, counting shape calls
  per raster, and a ceiling by M26 Phase D's method: what removing the
  re-shape could save at most.
- Show: the arm moves under its own injection (shape twice).
- Closes nothing by itself. T92.15 and T92.69 read its baseline.
- **Built 2026-11-18.** `docs/results-text.md` ("how often text is
  re-shaped") owns the figures.
  - The count is a test in the shell's `tests/banded.rs`, and the times
    are `benches --bin reshape`. Both moved under the injection.
  - The baseline: 1.00 placements per run per raster that meets it, on
    the first frame and on the next, where nothing changed. Placing
    alone is 22% of a full text frame's raster and 31% of one damage
    region's, 1.1 to 1.8 us a run.
  - The ceiling is outside the arm's spread on every row, so nothing
    closes as `measured` here.
  - The canvas keeps 24,370 B of placements per 1,000 visible glyphs,
    until the next raster.

**T92.15 — placements cross from layout to paint** (R-g-raster-5). A
prototype with a kill rule, not a fix.
- Fix: keep the placements layout computed and hand them to paint.
- Kill: K81a's rows (`docs/results-text.md`) leave the parent's
  eight-run spread; or bytes kept per 1,000 visible glyphs exceed a
  bound set from T92.14's baseline before the prototype is built; or
  T92.14's ceiling is inside its own spread.
- **The byte bound, set 2026-11-18 from T92.14's baseline, before the
  prototype: 48,740 B kept per 1,000 visible glyphs**, on the full-frame
  row of `benches --bin reshape`. That is twice what the canvas holds
  for one frame today (`docs/results-text.md`).
- Gate: T92.14's shape-call count at 0 for an unchanged run.
- Fallback: T92.69's memo work does not depend on this task.
- **Built 2026-11-18. No stop of the kill rule fired, and it ships, in
  another shape than the Fix above.** `docs/results-text.md`
  ("placements are kept") owns the figures.
  - **The premise was half true.** Layout computes no placement paint
    can use: a measure keeps a box only, lays out at the offered width
    where paint lays out in the run's own box, is not told the pitch,
    and a `TextArea` measures a document where paint asks for a line.
  - What was built is the finding's other fix: the canvas keeps each
    run's placements across rasters, found again by text, size, weight,
    pitch and width. The first raster that meets a run lays it out.
  - The gate: 0 runs laid out for an unchanged run, by a second region
    and by the next frame; 1 for an edited label; the pixels are a cold
    canvas's.
  - The stops: K81a's rows stay in the parent's spread; the store keeps
    26,726 B per 1,000 visible glyphs against 48,740; the ceiling was
    outside its spread.
  - A full text frame's raster went from 768.9 us to 596.5 (taken loaded), and one
    damage region's from 81.9 to 55.1.
  - Not done: the GPU renderer still lays out every run each frame.
  - For T92.69: an unchanged run costs paint a lookup now, so a widget
    memo has only the measure side left to save.

**T92.16 — a text seam on the paint side** (R-g-trait-3, R-g-text-4).
Measuring is a trait; painting is welded to fontdue's `FontStack`, and
`Backend` names it.
- Fix: the paint-side trait T92.4 designs, so `Backend` no longer names
  `FontStack`. Built whether or not T92.15 ships.
- Show (rule 4): a second implementation over `BakedFace` in a fixture,
  and a wrapper backend that does not forward the text call, red.
- Kill: K81a's rows and the frame arm, one-sided.
- Fallback: if no shape passes the kill, R-g-trait-3 and R-g-text-4
  close as `decided-against` with the measurement, and T92.26 follows.
- **Built 2026-11-18 and 19. The kill fired on the first two shapes and
  not on the third, which ships.** `docs/results-text.md` ("a text seam
  on the paint side") owns the figures, and `docs/seams-decision.md` §5
  what building changed.
  - The frame arm's `+render (damage)` row read 72.25 and 72.45 us
    against parent ranges ending at 72.0 and 71.5. Neither cost was the
    trait's: a rule moved to the core was no longer inlined, and then
    the arm's LTO inlined the raster's loops larger. With the miss paths
    out of line it reads 71.85 inside 69.6..72.3.
  - **That last reading was taken loaded** (load 16 to 9.5, after more
    than twenty minutes of other agents' builds). A quiet re-run of the
    arm is owed.
  - The trait is the core's `TextPaint`; both renderers draw through
    it; the fonts object hands out a measurer and a painter; `Backend`
    names that object.
  - The shell's `truetype` is split into `session` and `truetype`. The
    shell's `session` build, the fixture's graph and the GPU crate's
    own graph hold no font library.
  - Rule 4: `fixtures/text-paint`, a painter and a fonts object over
    `BakedFace`. A wrapper backend that does not forward `set_font`, a
    wrapper painter whose generation is a constant, and a canvas that
    does not read it each go red.
  - **R-g-close-17**, shown and fixed: an absent face is a value of
    `Backend::set_font`. Red under the parent's condition: the backend
    was told nothing and kept its face while the label measured 320 px
    against the face's 298.
  - Found on the way: a measurer handed out by a fonts object must
    answer its own generation, or a session keeps the stand-in's boxes.
  - For T92.26: the window crate and its shot path still name the
    fontdue stack (`FontStack::shared`, `FontMetrics`), behind the
    shell's `truetype`. For T92.42: the fixture's placer is the one to
    promote.

**Close group 1: Phase A.**

### Phase B — features a consumer can actually turn

**T92.20 — windowing back ends are the consumer's choice** (R-g-deps-1,
R-g-feat-2, R-g-desk-5, R-g-mem-4, R-g-trait-10, R-g-api-10). `winit`
and `softbuffer` are taken with default features.
- Fix: take both with `default-features = false`. Always enable winit's
  `rwh_06`: without it the crate does not build. Forward as
  `fulgurite-winit` features: winit's `x11`, `wayland`,
  `wayland-dlopen` and `wayland-csd-adwaita`, and softbuffer's `kms`,
  `x11`, `x11-dlopen`, `wayland` and `wayland-dlopen`.
- Take `accesskit_winit` with `default-features = false` too: its
  defaults turn `winit/x11` and `winit/wayland` back on, and `a11y` is
  the showcase's default.
- Two leaks are named, not hidden: `arboard` pulls x11rb into a
  Wayland-only build through the default `clipboard` feature, and
  wgpu-hal depends on wayland-sys until T92.21.
- The Android activity features may be forwarded for T92.50's example.
  `scripts/mobile_check.sh`'s `winit/...` form keeps working either way.
- Show, three written-out rows, each red today:
  1. `cargo tree -p fulgurite-winit --no-default-features --features
     x11 -e features` lists no Wayland crate, no tiny-skia and no
     ab_glyph.
  2. The same with `--features x11,a11y`: still none.
  3. The same with `--features wayland` and no clipboard: no x11rb.
- Measure: `.text` and clean build time for X11-only, Wayland-only and
  both, into T92.5's table.
- Gate: `check-extra` builds each single-back-end set, and the X11-only
  set runs `live-gate` under Xephyr. The Wayland-only set is compiled,
  not run, unless D17 installs a compositor.
- Depends: the default set is D7. The task's last commit, which sets
  the default, waits on it.
- **Built 2026-11-19.** `docs/results-consumers.md` ("The windowing
  sets") owns every figure.
  - The features are `x11`, `x11-dlopen`, `wayland`, `wayland-dlopen`,
    `wayland-csd-adwaita` and `kms`. The three rows went from 12
    Wayland, 4 decoration and 4 DRM crates in the narrowest build that
    existed to 0 of each, and row 3 lists no x11rb.
  - **D7's open half is decided on the measurement: the decoration
    stack leaves the default.** It is 383,360 B of `.text` (13.3% of the
    old default) and 9 crates. The cost is a Wayland window with no
    title bar where the compositor draws none. **Reversed by the owner
    on 2026-11-20** (§4, D7): the decorations are in the default again.
  - The stop rule's gate is `scripts/check_backend_sets.sh`, in `just
    static`, with four plants. `just backends` (`check-extra`) builds,
    lints and links each set. `just live` runs the tally built for X11
    only under Xephyr and built for Wayland only on a headless weston
    the leg starts itself, so the Wayland set is run, not only compiled.
  - **Three things the task did not foresee.** A Linux build with no
    back end fails inside softbuffer with E0392, so the window crate
    gained a build script that names the features. K2's gate read a
    removal as a leak, so it bounds added crate names now. And
    `scripts/drive_window.sh` ended any drive that had no X server.
  - R-g-close-6: `agent` turns the widgets' `observe` on, and
    `--all-features` builds.
  - **The clean build times were not measured**: the machine was never
    quiet. `just consumers build` takes them, and they are owed.

**T92.21 — GPU back ends likewise** (R-g-gpu-6, R-g-feat-11). `wgpu` is
taken with default features, so every back end is compiled in.
- Fix: `default-features = false`, and wgpu's back-end features
  forwarded under the names wgpu 30 gives them.
- Show: `cargo tree -p fulgurite-wgpu -e features` for a Vulkan-only
  build lists no GLES or WebGPU back-end crate. Red today.
- Gate: a Vulkan-only build passes `gpu-test` under lavapipe.
- **Built 2026-11-19.** The GPU crate forwards `vulkan`, `gles`,
  `metal` and `dx12`, all four by default; the window crate keeps `gpu`
  as all four and adds `gpu-vulkan`, `gpu-gles`, `gpu-metal` and
  `gpu-dx12`. wgpu's web back ends are not forwarded (D6).
  - Red: the default graph lists `glow`, `khronos-egl` and the `webgpu`
    feature. Green: a Vulkan-only build lists 0 of them
    (`scripts/check_backend_sets.sh`, rows 10 and 13).
  - The gate is in `just gpu`: the suite's 43 tests on the Vulkan-only
    build under lavapipe, and the adapter line must name Vulkan.
  - GLES costs 461,568 B of `.text` over Vulkan alone
    (`docs/results-consumers.md`). Nothing was measured on the
    reference GPU, whose driver was not loaded. On 2026-11-27 the
    Vulkan-only build's suite passed on the RTX 4070, 57 of 57.
  - It closes the second leak T92.20 names: an X11-only build with
    `gpu-vulkan` lists no Wayland crate, where one with `gpu` lists
    wayland-sys.

**T92.22 — a window without the software presenter** (R-g-raster-11,
R-g-deps-7).
- What the feature removes: softbuffer and the `Software` backend in
  the window crate's `surface.rs`. The canvas stays: `Offscreen`, the
  shot path and `ui.screenshot` use it without softbuffer. Keeping the
  fallback beside `gpu` is a recorded choice in the window crate's
  manifest, which a default-on feature respects.
- Fix: a `software` feature, on by default. Without it a failed GPU
  start is an error the caller sees. Neither `software` nor `gpu` is a
  `compile_error!`.
- `session::abi_fields` and `process_features` name features as strings
  inside `cfg!`. A new or renamed feature moves there in the same
  commit, and `just abi-stamp` is shown red on a pair that differs in
  it. A stale name there evaluates false in silence.
- Show: `cargo tree -p fulgurite-winit --no-default-features --features
  gpu,x11` lists no softbuffer. Red today.
- Gate: both single-backend builds in `check-extra`; `present-rate`
  runs on each.
- Depends: nothing. The fontdue half is T92.26.
- **Built 2026-11-19.** `docs/results-consumers.md` ("Without the
  software presenter") owns the figures.
  - The feature is `software`, in the window crate's default set.
    softbuffer is optional behind it, and the display-server features
    forward to it with `?`. Red: the `gpu,x11` graph listed 1 softbuffer
    crate. Green: 0 against a bound of 0
    (`scripts/check_backend_sets.sh`, row 14, which the stop rule reads).
  - **`run` and `Run::run` return `Result<(), RunError>` in every
    build** (D4), so no caller changes shape with a feature. Without
    `software`, a window whose GPU does not start is not opened and the
    caller gets `RunError::NoBackend`. `FULGURITE_BACKEND=software` gets
    the same there. Every example and fixture `main` moved.
  - Neither feature is a `compile_error!`: a build with neither compiles
    and serves a program's own backend.
  - **The stamp did not move, and `just abi-stamp` was not run.**
    `software` is the window crate's feature. `abi_fields` and
    `process_features` are the shell's and read the shell's features, and
    nothing `software` gates crosses the reload seam: the backend stays
    in the loader.
  - Gates: `just backends` builds, lints and tests both single-backend
    sets and reads each binary's symbols. `just present-rate` runs each
    leg on a build with that one backend, and has a third leg, the
    refusal.
  - **What the task did not foresee.** The showcase could not be built
    without the presenter, so it takes the window crate without its
    defaults and has a `software` default feature of its own. K90c's
    measurement names it beside `--no-default-features` and builds what
    it built before. The single-server sets name `software` too
    (`x11,software`).
  - **The GPU-only row meets none of its ceilings and cannot**: the GPU
    renderer alone is larger than the default desktop. The feature
    saves 96,848 B of `.text` and 4 crates against the gpu build that
    keeps the presenter. Its RSS was not measured (no driver).

**T92.23 — features add, they do not reshape** (R-g-api-7, R-g-feat-4,
R-g-feat-9, R-g-widgets-8, R-g-trait-8).
- First, read the window crate's `a11y.rs` and the core's `observe.rs`
  end to end: results §5 lists both as unread. What is found is filed
  as `R-g-close-n`.
- R-g-api-7, a live defect: the showcase's `NavRow` and `StatusChip`
  gate `observe` on the showcase's `agent` feature, and its default is
  `a11y`, so the default screen-reader build says nothing for its own
  navigation.
  - Show: a showcase test on the default feature set that reads
    `Session::a11y_tree()` (present in every build) and asserts a
    sidebar row and the status chip each carry a role and a name. It
    asserts `cfg!(feature = "agent")` is false, so it cannot pass by
    feature unification. Red today. M57/D7's drive cannot be the gate:
    it reads the tree over the agent socket and counts only leaves
    inside the demo's bounds. No bus leg is added: `a11y_drive.py`
    compares the bus with the agent and needs the agent's port.
- R-g-feat-4: `observe` adds a required `Node` method.
  - Show: a fixture crate with one hand-written `impl Node` that omits
    `node_count!()` on purpose. It builds without the core's `observe`
    and fails with it. Red today on one of the two.
  - Fix (D4): `node_count` is required in every build. It enters the
    `no_std` vtables, so `just firmware-delta` is the stop; if K4
    fires, the alternative is an always-present associated const.
- R-g-feat-9: a third-party widget mirrors the core's feature state by
  hand.
  - Fix: export the core's hidden `a11y` and `observe` item macros and
    use them in `fulgurite-widgets` in place of its own cfgs.
  - Show: a fixture widget crate with its own `a11y` off, in a graph
    with the core's on, reads as a generic container in a snapshot
    test. Red today.
- R-g-widgets-8: public fields that exist only under `a11y` become
  private, with accessors present in every build. Show: the review's
  `Toggle` literal compiles with and without `a11y`.
- R-g-trait-8: `#[non_exhaustive]` is decided per enum and recorded
  here, not applied wholesale. `Key`, `Request`, `Answer`, `Action`,
  `Role` and `Cursor` take it. `Cmd` and `Event` are argued in the
  task: a wildcard arm in a renderer or wrapper drops a new variant in
  silence, which is the `Deferring` defect AGENT.md records. Either
  they stay exhaustive, or rule 4's wrapper injection covers them.
- **Built 2026-11-19.** `docs/results-widget-crate.md` ("One feature
  seam") has what was removed, and `docs/results-embedded.md`
  ("`node_count` in every build") the firmware figures.
  - R-g-api-7. Red on the default feature set: 0 named sidebar tabs, 0
    named headings, and `#readout` of role `GenericContainer` with no
    value. Green: 18 named tabs, 2 headings, role `Label`, value
    "value: 0.00". The test is compiled only where the showcase's `agent`
    is off, which is stronger than asserting it.
  - R-g-feat-4. Red: the fixture's impl without `node_count!()` built
    (exit 0) without the core's `observe` and was E0046 with it. Green:
    E0046 both ways. **K4 did not fire**: +40 B of `.text` and +44 B of
    `.rodata` on `firmware_interactive` against 550, and +0 on the other
    four. The associated-const alternative was not built.
  - R-g-feat-9. The macros are `a11y_items!` and `observe_items!`, and
    the hidden names are gone (D4; the derive emits the public one).
    `fulgurite-widgets` uses them at 53 `observe` impls and 18 `probe`
    or `stats` overrides; its `a11y` and `observe` are forwards, its two
    const assertions are deleted, and it no longer depends on accesskit.
    Red: `fixtures/widget-ext` with its `observe` behind a feature of
    its own read role `GenericContainer`, value `None`. Green: role
    `Meter`, value 0.25.
  - **Three things the task did not foresee.** The window crate
    depended on the widgets crate only to forward its `a11y`; that
    dependency is removed, and `agent` names nothing beside itself. A
    widgets build with no `alloc` of its own in a graph with the core's
    `observe` on had 29 unresolved `alloc::` paths, a graph the old
    assertion had refused before anyone saw them; the core re-exports
    `alloc` under `observe` for it. And the plant that removed the
    agent's `fulgurite-widgets/observe` and expected the refusal
    (`agent-alone`) cannot go red any more, which is the fix; two plants
    on `scripts/check_feature_seam.sh` replace it.
  - R-g-widgets-8. The twelve names are `fulgurite::widget::SpokenName`,
    a string with the core's `a11y` and zero-sized without it, with
    `set_label` and `label` (or `set_alt` and `alt`) in every build.
    **The Show as written cannot hold and the plan's fix would have
    broken every toggle**: with a private field the review's literal is
    refused in both builds, and so is `Toggle { on, on_toggle,
    ..Default::default() }` outside the crate (E0451), which is how a
    toggle is written. So eleven are private and `Toggle`'s, whose other
    fields are all public, is a public field of the one type. Red on the
    parent: the review's three-field literal built without `a11y` and
    was E0063 with it. Green: a four-field literal builds both ways
    (`widget_ext::muted`), and the three-field one is E0063 both ways.
  - R-g-trait-8, decided per enum. `Key`, `Request`, `Answer`, `Action`,
    `Role` and `Cursor` take `#[non_exhaustive]`. **`Event` takes it
    too**: applied as a probe it broke 0 matches in the workspace, so
    exhaustiveness was protecting nothing and no wildcard arm is forced
    that was not already written. **`Cmd` stays exhaustive**: the same
    probe broke 4 matches before the first dependent crate stopped
    compiling (the software rasteriser, the SVG writer, two tests), each
    a place where an unhandled command must be a build error. Three
    matches outside the core needed a wildcard, and none drops in
    silence: a host refuses an unknown `Request` that carries a tag; a
    menu shows an unknown `Key` by its variant name; and an unknown
    `Cursor` is the default arrow, which `Cursor::ALL` turns into a
    failing test in the window crate (shown red by deleting one arm:
    "NotAllowed maps to Default, not NotAllowed").
  - The read of `a11y.rs` (120 lines) and `observe.rs` (487) found no
    defect in what they do and four gaps in what a screen reader is
    told, none shown red. A scroller publishes no clip, no offset and no
    scroll action, so content scrolled out of it is in the tree at
    bounds outside the viewport, unhidden, and an assistive technology
    cannot scroll to it. `action_of` drops a text `SetValue` and every
    scroll action. An action on a repeater row's control is routed only
    when it is the default action. And `instance_id` asserts the
    container index in debug builds only, and the row and template
    fields never. They are reported for filing.

**T92.24 — the platforms nothing builds** (R-g-feat-7, R-g-deps-5,
R-g-desk-12, R-g-mob-7).
- `dialogs`, and winit without the clipboard, are compiled by no
  recipe. Add both to `check-extra`. Show: a type error planted under
  `#[cfg(feature = "dialogs")]` leaves `just ci` green today.
- A cross-target type-check tier in `just ci`. Targets are declared in
  `rust-toolchain.toml`, not discovered:
  `scripts/check_toolchain_targets.sh` refuses an undeclared
  `--target`. Declare one Windows target, one
  Apple desktop target, `aarch64-apple-ios` and `x86_64-linux-android`.
  `just mobile-check` already type-checks Android by hand; it joins the
  tier and gains the iOS triple.
- A skip is per crate configuration whose build script cannot run for a
  target, exits 77, and is listed by name in the allow list. It is not
  per target.
- Show: a `compile_error!` planted under `#[cfg(windows)]` in the
  window crate leaves `just ci` green today, and red after. T92.3's
  probe says which rows are clean at the start.
- R-g-mob-7: `cargo tree --target aarch64-apple-ios -p fulgurite-winit`
  lists x11rb twice today. Gate `arboard` on the desktop targets. Show:
  the count reads 0.
- R-g-desk-12's second half: the surface read-back the live gates use
  does not exist on Wayland. One Wayland live leg under a headless
  compositor compares canvas hashes instead. It needs D17; without it
  the row closes `fixed-unshown`.
- This does not prove those platforms work. It proves their `cfg` arms
  compile, which nothing does today.
- **Built 2026-11-19.** `docs/results-consumers.md` ("Cross-target
  type-checks") owns the figures.
  - `just cross-check` (`scripts/cross_check.sh`, in `check-extra`):
    for `x86_64-pc-windows-msvc`, `aarch64-apple-darwin`,
    `aarch64-apple-ios` and `aarch64-linux-android`, the three library
    crates and the window crate with no optional feature, its defaults,
    every feature of its manifest alone (read from `cargo metadata`, 30
    today, floor 20) and all of them: 144 rows, 144 ok. `just
    mobile-check` is its two phone targets, and the old script is gone.
    The four are declared, and `x86_64-linux-android` beside them for
    T92.50's emulator.
  - Red: a `compile_error!` under `#[cfg(windows)]` in the window
    crate. No recipe compiled a Windows arm, so nothing could see it;
    with the tier, "x86_64-pc-windows-msvc: fulgurite-winit, no default
    features: FAILED". It is a build-tier plant, with two more: a build
    script that cannot run is `SKIP(77)` and refused, and an allow-list
    entry whose row builds is stale. The allow list is empty.
  - **`dialogs` was not red.** T92.22's `--all-features` row already
    compiles it: a type error planted under `cfg(feature = "dialogs")`
    failed `cargo check -p fulgurite-winit --all-features` (E0308)
    before this task. The window crate without the clipboard is T92.20's
    `x11,software` row. What this task adds is `--features dialogs`
    alone, as a row of `just backends`.
  - R-g-mob-7 and R-g-close-5. Red: an iOS build's graph with the
    default features listed 2 X11 crates, and `dialogs` failed for iOS
    and Android inside `rfd`. `arboard` and `rfd` are dependencies of
    the desktop targets only; on a phone the clipboard is the no-op and
    `Dialogs` answers `None`. Green: 0 X11 crates, and `dialogs` is one
    of the 36 rows that pass on each phone, so no row needs allowing.
    `scripts/check_backend_sets.sh` rows 17 to 22 hold the graphs, with
    two plants. These are graph reads and type-checks: nothing was
    linked or run for a phone.
  - R-g-desk-12's second half, shown on a headless weston. The Wayland
    leg of `just live` could not make `presented` and made no check of
    its pixels. It now compares the window's canvas, byte for byte, with
    the frame the same binary draws headless
    (`scripts/canvas_parity.py`): 0 bytes of 440x520 differ, and the
    control frame at the next count differs by 11,405. Red by injection,
    the live backend built without the face its session measured with:
    13,234 bytes differ, leg exit 1. **The first injection stayed green
    and was the injection's fault**: a page colour changed in the live
    path only, which the tally's root background covers. **It does not
    see the copy into the compositor's buffer or the commit**; nothing
    on Wayland does.
  - R-g-deps-5's hosted half is not built. A `windows-latest` job, or a
    gating macOS job, would be a gate that has never run, and no run of
    the workflow on GitHub is recorded at all. Its header said the
    repository has no remote; it has one, and the header says what is
    known.

**T92.25 — the small ones** (R-g-feat-8, R-g-feat-14, R-g-feat-5,
R-g-deps-6, R-g-api-14, R-g-trait-13).
- R-g-feat-8: feature names that do not say what they gate (D8). Under
  D4 a rename has no alias. The stamp's feature strings move in the
  same commit (T92.22's rule). Show: `just abi-stamp` red on a pair
  that differs in the renamed feature.
- R-g-api-14: six test hooks are read from the environment by every
  release window: the shot, profile, profile-click, window-position,
  window-inactive and scale variables. They go behind a feature named
  for what it gates, and `just live` builds with it.
  - A build without the feature that sees one of the six set exits
    non-zero and names it. Otherwise a leg that sets the scale variable
    runs at scale 1 in silence, which is M91's R-scripts-gates-3 again.
  - The feature appears in `app.diagnostics` and in the launcher's
    `--expect-features` list, which today tracks the shell's features
    only.
  - `FULGURITE_SHOT` in every program is M32's recorded choice
    (`docs/plan-program.md`). This narrows it, and that doc says so in
    the same commit. `FULGURITE_BACKEND` stays in every build.
  - Show: a selftest plant, a live leg run against a build without the
    feature, red by name. And `nm` on a release `minimal`: the shot and
    profile symbols at 0, added to `release-window-shape`'s zero list.
- R-g-feat-5 and R-g-deps-6: the dev-profile overrides that make a
  debug build usable reach no consumer. A book snippet, included by
  anchor from this workspace's manifest. And one CI leg that runs the
  shell's tests with debug-assertions on for the shell package, the
  configuration every consumer's dev build gets and no gate builds.
  Show: that leg's first run, whatever it finds.
- R-g-feat-14: `proc-macro2/span-locations` for every consumer. Show:
  clean build time of `examples/minimal` with and without it, eight
  runs. Kill: inside the spread, it closes as `measured`.
- R-g-trait-13: the derives hard-code `::fulgurite::`. Fix: a
  `crate = path` argument on the derive attributes, and the derives
  behind a default-on `derive` feature of the core. Show: a fixture
  that renames the dependency. Red today: unresolved `::fulgurite`.
- **Built 2026-11-19**, one commit a finding.
  - R-g-feat-8 (`598d9e15`). The names are D8's, from the coordinator:
    the shell's `truetype` is `fonts`, its `agent` is `lint` and its
    `live-agent` is `agent`, with no alias. `agent` was read before it
    was named: all 15 of its `cfg`s gate the stylesheet lint's findings
    and nothing else. Both agent renames and every user moved in one
    commit, because `agent` changes meaning. Red on `just abi-stamp`
    with the three `cfg!` names left stale: 3 of 3 new legs exit 101.
    Green: each pair is refused by its word. A stale name is not quite
    silent, as T92.22's rule has it: rustc's `unexpected_cfgs` warns.
    Plans and results dated before this keep the old names;
    `docs/results-consumers.md` ("The shell's feature names") has the
    table.
  - R-g-api-14 (`576a3b20`). The feature is the window crate's
    `test-hooks`, which its `agent` turns on. Red: a release `minimal`
    with no feature wrote 153,615 B for `FULGURITE_SHOT` and exited 0,
    and linked 3 symbols of the shot path. Green, in
    `just release-window-shape`: 0 symbols, and with any one of the six
    set it refuses to start, naming it, 6 times of 6. The default
    window's `.text` fell by 38,256 B (`docs/results-embedded.md`).
    - The launcher expects `test-hooks` of every leg, because it places
      every window through the hooks, so no leg names it. `--shipping`
      is the exception, for a leg that launches a consumer's build.
    - **What the task did not foresee.** `process.features` is the
      session's list, and the feature is the window's, so the window
      adds it to the reply. `just consumers`' RSS legs launch builds
      without the hooks and could not be placed; they take `--shipping`
      and need a nested display on a desktop with two monitors.
      `FULGURITE_FRAME_REPORT` is a seventh variable every window reads;
      the finding does not name it and it is left.
  - R-g-trait-13 (`d10cb86c`). `crate = path` on a container's
    `#[widget]`, `#[app]` or `#[reload]`; any one serves every derive on
    the type. Red: `fixtures/renamed-dep`, 9 errors, 4 of them E0433 on
    `::fulgurite`. Green: its tree, its generic component, its enum, its
    application and its reloadable types derive and run.
    - It is a rewrite of the finished tokens, not a parameter through
      320 `quote!` sites, so a site added later cannot forget it.
    - `derive` is a default feature of the core. Red: 6 proc-macro
      crates in the core's graph without its defaults. Green: 0
      (`scripts/check_backend_sets.sh`, rows 23 to 25, with a plant).
      `fixtures/embedded` names it back. K4 did not fire: −6 B on
      `firmware_interactive` against 550.
    - **`include_lss!` has no `crate = path`.** A consumer that renames
      the core writes its rules by hand. Reported for filing.
  - R-g-feat-5 and R-g-deps-6 (`0f3b6ddb`). The lines are between
    `dev_profile` anchors in the root manifest and the book's first page
    includes them. Outside the workspace they are worth about 27x on the
    pixel stages of a small window (`docs/results-frame-cost.md`, "A
    consumer's dev build"; taken on a loaded machine, so the ratios are
    the reading). A window whose shell was built with debug assertions
    says so once at start.
    - **The leg's first run found nothing**: `just
      shell-debug-assertions`, 740 tests, 740 passed, with the shell at
      Cargo's dev defaults. Its setup is asserted by a test that reads
      the shell's own flag; with the profile key misspelt, that test
      fails and the leg exits 1.
  - R-g-feat-14: `measured`, and its kill fired. Eight clean release
    builds of `examples/minimal` a side: 9.95 s median with
    `span-locations` (9.7 to 13.0) and 10.0 s without (9.6 to 11.0).
    Nothing is built. `docs/results-consumers.md` ("Clean build time,
    with and without `span-locations`") has the runs and the load
    beside them.
  - R-g-api-10's third half closes with the rename: the shell's
    `session` has no font library and `fonts` adds one (T92.16 made the
    split, this task named it). fontdue in the window crate is T92.26's.

**Close group 2: Phase B.**

### Phase C — one portable frame loop

Reported from six areas. The pass primitives are in the core; the loop
that calls them in order, with its timers, pacing and deferred work,
exists only in the std `Host` and in winit's callbacks. The firmware
re-assembles it by hand, and so would a mobile or custom host.

**T92.31 — timers below std** (R-g-critic-2). First in the phase: the
driver's "next deadline" needs it.
- What is true. `Timers`, `Outbox` and `Subs` are fixed arrays, but
  they are not std-gated by placement alone:
  1. the six `App` hooks that expose them are each `#[cfg(feature =
     "std")]` on the trait;
  2. a fired timer only pushes a `Descriptor`, and the host turns it
     into a message through `job_for`, a spawner and the inbox, which
     are `mpsc`, `Mutex` and `Arc`;
  3. a subscription is a long job on its own thread;
  4. no firmware has a clock: the four `firmware*` binaries are
     straight-line scripts, and only `fwq` runs, under qemu.
- Show 1 (the review's own): a firmware whose `App` names
  `Timers::every` does not resolve today. After the move it builds, and
  `just firmware-delta` prints what the table costs.
- Fix: move `Descriptor`, `Outbox`, `Subs`, `Timers` and `Advanced` to
  an ungated module; un-gate the `timers` hook; build the path T92.4
  designs from a fired `Descriptor` to the application without the
  inbox. Rewrite the millisecond conversion and `earliest` without
  `f64`: T92.4's probe found `round` absent below std (E0599 on
  thumbv7em), and the firmware gate holds soft-`f64` at zero. `Subs` moves as data. Nothing below std starts a
  subscription: that is D11.
- Show 2: the fixture library's host test, on a fake clock: over 3,000
  simulated ms one 120 ms timer runs its handler 25 times, printed
  beside the bound. Then the same under qemu in `fwq`. Injection: never
  advance the deadline; the count reads 0.
- Gate: `scripts/check_text.sh` bounds `fulgurite::(inbox|spawn)::`
  symbols at 0 in every firmware, and moving the types would blind it.
  It counts by type instead (`Timers`, `Outbox`, `Subs`, plus the inbox
  and spawner), bound 0 on the four existing binaries and a floor of 1
  on the new timer firmware.
- Kill: an unused table costs any existing firmware more than K4, or
  the delivery path needs `alloc`. Then timers stay std, R-g-critic-2
  closes as `decided-against` with the number, and T92.30's driver
  takes its deadline from the host.
- **Built 2026-11-18. The kill did not fire.** `docs/results-embedded.md`
  ("A timer, below std") owns the figures.
  - The tables are in `fulgurite::deferred`, with the two frame steps a
    host calls, `deferred::fire` and `deferred::drain`; the hook is
    `App::now`. `Host` runs on the same two functions, so the std path
    and the firmware's are one. The `outbox` hook lost its gate with
    `timers`, as `docs/seams-decision.md` §3 has it.
  - Show 1 was red as written (E0433, "could not find `spawn` in
    `fulgurite`") and is `firmware_timer` now, the fifth gated binary.
    The four existing firmwares moved by +0, −4, +0 and +4 B.
  - Show 2 reads 25 on the host and under qemu. "Never advance the
    deadline" needed stating exactly: a timer handed a `dt` equal to
    its remainder is due whatever is written back, so the injection
    that reads 0 is the timers never advanced at all.
  - **What the plan did not foresee:** the first build of the timer
    firmware linked 2,598 B of library routines nothing else calls
    (`memmove`, 64-bit division, a `u64`-to-`f32` conversion). The
    outbox is a ring and the arithmetic is 32-bit where it fits, for
    that reason.
  - **A test of mine that could not fail:** the host test for the
    drain's change flag wrote its label from `update`, whose own report
    marks the tree, so it stayed green with the flag dropped. It writes
    from `apply` now.
  - Not built: derive keys for `timers`, `outbox` and `now`, so an
    application with a timer is a hand-written `impl App`
    (`fixtures/embedded`'s `Clock`).

**T92.36 — capacities are the consumer's** (new; results §3 theme 6).
Fixed capacities chosen as module constants, with silent truncation.
- The rule, for every item below: a capacity is a const generic or a
  constructor argument with no defaulted alias (D4); a refused push or
  a truncation is counted and readable by the host, never silent.
- Built here: `Outbox`, `Subs` and `Timers` take their capacity as a
  const generic, and the `App` hooks hand out a capacity-erased view
  over the table, so the trait names no capacity (`App::outbox` and
  `App::timers` return the concrete types today). The worker cap
  (`MAX_WORKERS`) is settable from
  `Program`. A refused push stays counted and the agent publishes it.
- Show: a firmware with a one-slot timer table has a lower `just stack`
  peak than one with eight, by the printed amount; `just
  firmware-delta` for `.text`. A host test fills a two-slot outbox and
  reads the refused count: 1.
- Built elsewhere, under this rule, and the task says so: wrapper
  tables (T92.91), option and tree caps (T92.92), the glyph cache and
  image caps (T92.71), `Cluster.line` (T92.70).
- No new RAM budget: `scripts/check_bss.sh`'s zero and `just stack`
  already are the stops.
- Depends: T92.31. If its kill fired, the three types are made generic
  where they stand.
- **Built 2026-11-18.** `docs/results-embedded.md` ("Capacities are the
  application's") and `docs/results-tasks.md` (M92/T92.36) own the
  figures.
  - The tables are `Outbox<N>`, `Timers<N>` and `Subs<N>`, and the
    erased views the hooks hand out are `AnyOutbox`, `AnyTimers` and
    `AnySubs`: the same struct with a slice where the array was, so a
    sized table dereferences to its view and every method is written
    once. `deferred::fire`, `deferred::drain` and `Host` name no
    capacity, which is the shape T92.30's driver is written against.
  - The pool's two caps are `Threads::new(workers, long)`, with no
    default in the core. `Program::workers` sets them. Unset, the
    window takes 2 to 4 workers by the machine and twice the
    application's own subscription capacity.
  - What a table refused: `deferred::refusals`, `Host::refusals`, and
    the `deferred` block of the agent's `app.diagnostics`.
  - **The stack Show did not read as written at first.** A one-slot
    application's peak was 1,388 B *higher* than an eight-slot one's,
    because the fixture's by-value constructor left a copy of one
    application on the stack and not the other. Built in place, the
    one-slot peak is 200 B lower for a 280 B table: the recipe holds
    the 280 exactly and the peak only as lower, and prints both.
  - Not built here, and candidates for the same rule: `Requests`
    (the platform-request queue, a constant 8 in the core) and the
    size of `Host`'s input queue.

**T92.30 — the driver, on a firmware** (R-g-emb-5). A prototype with a
kill rule.
- Build: the driver T92.4 designs, and `firmware_interactive` ported
  onto it as a twin binary beside the hand-assembled one. The
  hand-assembled twin first gains the steps it omits today (tick, focus
  publication, overlay settle), so the two do the same work.
- Kill:
  - the driver twin's `.text` exceeds the completed hand-assembled
    twin's by more than K4;
  - `just stack` fails without refitting `STACK_BASE_BYTES`, or the
    sweep's depth-3 to depth-6 differences change from the parent's
    printed lines (the measured cold frame has 112 B of slack under the
    model, so the base is what will trip).
- Gate: a new std package under `fixtures/`, kept apart from
  `embedded` so `FULGURITE_REQUIRE_NOSTD=1 cargo test -p embedded`
  still builds the core `no_std`. It depends on the fixture library and
  the shell, and runs one scripted session through the driver with the
  fixture's host parts.
  - The tree has a Switch, a Popup and two focusables. The script: a
    first frame, a press and release, one typed character, one
    `#[bind]` update, a popup opened and dismissed, focus moved.
  - Both sides measure with `BakedFace` and paint into one command
    recorder through the wrapper T92.4 names.
  - It prints "frames F, commands C, handled H of N (bound N)". Setup
    assertions: every event was handled, and each frame's stream
    differs from the one before.
  - Injections, each red by name: update before dispatch, tick skipped,
    overlay settle skipped.
  - On the device the claim is weaker and said so: the firmware on the
    driver folds the same session to a checksum, and `fwq` under qemu
    reports it equal to the fold of the fixture's own `no_std` build
    run on the host (the core's square root is not bit-exact with
    std's, so a std host's fold is not the comparison).
- Fallback: if the kill fires, the firmware keeps its hand-assembled
  loop and R-g-emb-5 closes as `decided-against` with the number.
  T92.43 then uses `pass::` directly, T92.45 says the loop is
  hand-assembled, and rule 4's second implementation is T92.35's host.
- Depends: T92.4, T92.31.
- **Built 2026-11-18. The kill fired, on both clauses, and the fallback
  is taken.** `docs/results-embedded.md` ("The frame driver, on a
  firmware") owns the figures.
  - **`.text`:** the driver twin is 44,068 B and the completed
    hand-assembled twin 40,028 B on `size`: **+4,040 B against a bound
    of 550.** By removing parts of the driver and re-measuring: 1,446 B
    is `Recording` (linked through the painter's vtable even when the
    retention observes nothing), 1,052 B the touch promotion and the
    three gesture clocks, and 1,542 B the sequence itself. The last
    alone is 2.8 times the bound.
  - **Stack:** a cold frame through the driver is 1,480 B under qemu,
    256 B over the hand-assembled 1,224 B and 152 B over the model, so
    `just stack` would fail on it without refitting `STACK_BASE_BYTES`.
    The sweep's four lines did not move.
  - **So:** no gated firmware runs on the driver, `firmware_interactive`
    is as it was (its loop still omits the steps), and R-g-emb-5 closes
    as `decided-against`. T92.43 uses `pass::` directly and T92.45 says
    the loop is hand-assembled.
  - **What ships:** the driver, in the core (`fulgurite::driver`), for
    T92.34; its replay entry; the digest retention; and
    `Retention::observe_dep` required (R-g-close-15: a wrapping
    retention without it left 1,842 px stale under two panels, and is
    E0046 now).
  - **The twins are separate binaries**, `firmware_twin_hand` and
    `firmware_twin_driver`, not `firmware_interactive` ported in place.
    Completing the hand loop costs 3,160 B, which on the gated binary
    would have broken K4 for work no gate asked of it. A test holds
    the twins' folds equal, and `just driver-twins`, in `just firmware`,
    re-measures them and fails if the difference comes within the
    bound.
  - **The gate** is `fixtures/driver-gate` (the `std` package) and
    `fixtures/embedded/tests/driver.rs` (the same session on the
    `no_std` core). It prints "session fold …, frames 9, commands 117,
    handled 6 of 6 (bound 6)". The three injections are each red by
    name: `update` before dispatch ("a change reached the screen a
    frame late", 3 steps), the tick skipped ("the 120 ms timer did not
    fire once"), the overlay settle skipped ("the popup opened and
    focus did not move into it"). Under qemu the same line is held
    equal to the host's `no_std` build by `just stack`.
  - **Three of my own checks that could not fail at first.** "Each
    frame differs from the one before" stayed green with `update` run
    before dispatch, because a press changes the pressed shade whatever
    the bindings do; each step now also paints an echo frame with no
    input, which must equal it. The final focus stayed right with the
    settle skipped, because dispatch settles on its own way in; the
    focus is read after the popup opens. And the replay test stayed
    green with the overlay phase skipped while the popup was the tree's
    last node, where inline order and overlay order are one order.

**T92.34 — `Host` runs on the driver** (new; theme 1).
- Fix: `Host::pump_with` becomes the driver plus the host's parts.
- Kill: any frame-arm row above its parent's spread (one-sided);
  `just idle-count` above its bounds; a non-zero `alloc_gate.rs` arm.
- Gate: T92.30's package gains a second arm, `Host` on the same
  driver, and compares the two command streams per frame. Injection:
  swap update and layout in the driver; red on the frame after the
  press. The shadow oracle and the invalidation oracle stay green under
  both strategies.
- Fallback: if the kill fires, `Host` keeps its loop, theme 1 stays
  open with two loops and the number is recorded. T92.50 builds its
  Android entry on `Host`, and T92.62 edits `Host::pump_with` directly.
  If T92.30's kill fired as well, the stop rule (§3) fires.
- Depends: T92.30.
- **Built 2026-11-18. The kill did not fire**, so the stop rule's
  clause does not either: T92.30's kill fired and this one did not.
  `docs/results-frame-cost.md` ("One frame loop") owns the figures.
  - `Host::pump_with` and `Host::tick` are the driver's `pump` and
    `tick`. The host lends the application, the arrays and the input
    state, passes the frame list as the sink, and its own steps (the
    inbox and the spawner, subscriptions, the menu and key hooks, the
    keyed sheet, the visibility watch, the stage clock, the shadow
    oracle) are the driver's eleven hooks, in
    `crates/fulgurite-shell/src/hooks.rs`. `Host::driver` is public;
    `Host::input` did not move.
  - **Timing:** none of the eleven frame-arm rows has a median above
    its parent's maximum, eight runs a side at loads of 0.94 to 1.04.
    The three rows that run the host: `pump: idle` 4.5 against 4.8 µs,
    `pump (Host)` 64.3 against 64.7, `ALL rows: pump (Host)` 1,211.3
    against 1,251.8.
  - **Wakes:** `just idle-count`, every leg inside its bounds (0
    frames still; 1,000 frames for 500 periods of the timer).
    **Allocations:** `alloc_gate.rs`, 19 tests, every arm 0.
  - **Size**, not in the kill: `examples/minimal`'s release `.text` is
    +3,440 B (0.12%).
  - **The gate's second arm** is `Host` on the same session,
    compared frame by frame with the fixture's arm: equal on all eight
    steps and their echoes. The injection, `update` moved after layout
    in the driver, is red in both arms, and from the first frame, not
    from the frame after the press: the bound label's first text is
    already a frame late. A second injection shows the comparison
    itself can fail on one side: `Host::tick` dropping its `dt` fails
    the host's arm on the timer and leaves the fixture's green.
  - The shadow oracle's tests and the invalidation oracle's are green,
    and the workspace's tests under the shadow oracle judged 1,703
    frames with no divergence.
  - T92.50 builds its Android entry on the driver through `Host`, and
    T92.62 edits the driver's order, not `Host::pump_with`.

**T92.35 — pacing without winit's types** (R-g-trait-6). `dyn Session`
has 40 required methods, plus 4 on its supertrait `FrameSource`, and
one driver. The pacing policy (`next_frame`, `soonest_wait`,
`control_flow_for`) is written on winit's `ControlFlow` and `Instant`.
- Fix: the policy moves onto plain durations, beside the driver, so a
  second windowing host is writable. `dyn Session` keeps its shape: it
  is what lets static and hot applications share one handler.
- Show (rule 4): a headless second host on a fake clock. Over 3,000
  simulated ms with one 120 ms timer it records 25 frames, printed
  beside the bound. Injection: never ask for a frame on a deadline
  wake; it reads 0.
- Gate: `present-rate`, `motion-present` and `idle-count` unchanged.
- Depends: T92.34, or `Host` as it stands if that kill fired.
- **Built 2026-11-18.** `docs/seams-decision.md` §1 ("Built — T92.35")
  says where the module differs from the sketch.
  - The policy is `fulgurite::pacing`, in the core: `next`, `woke`,
    `sooner`, `deadline`, `elapsed_ms`, and the three present decisions.
    The window crate keeps what only it can do: add a duration to its
    own `Instant` and fold its windows.
  - **The Show reads 25**, in `fixtures/driver-gate/tests/pacing.rs`,
    run by the workspace's tests: a headless host on a fake clock,
    built on `driver::Driver` directly with the fixture's parts. It is
    rule 4's second implementation of the driver as well as of the
    pacing, as T92.30's fallback has it. The injection (`pacing::woke`
    never answers a frame) reads 0 frames and 0 runs of the handler.
  - A second test holds M91's rule that a poll is a wake and not a
    frame: a 50 ms poll beside the timer is 50 polls and still 25
    frames. Answering a frame for a due poll reads 75 frames.
  - **What the plan did not foresee:** the conversion from the frame
    clocks' `f32` milliseconds had to become exact. Through seconds,
    120 ms is not 120 ms, and a host that sleeps exactly to a deadline
    ticks a hair short of it; a window never noticed, because a real
    sleep overshoots.

**T92.32 — `Program`'s seams reach the top** (R-g-trait-7, R-g-api-8).
The spawner and retention seams stop at `Host`, and a run-time theme
switch cannot be reached from application code in a `Program` window.
- Fix: `Program` takes a spawner and a retention, required at the type
  level where that is the stronger form (D4), and a palette keyed on
  state as `style_by` is. The worker cap is T92.36's.
- Show: a headless `Program` host with a counting spawner sees N spawns
  for N jobs (red today: no method). A handler flips a flag, and a
  palette-role label's colour changes on the next frame (red today: no
  route short of calling the host from outside the application).
- **Built 2026-11-18.**
  - **The spawner** is `Program::spawner(make)`: a maker called once per
    host with the caps that host would give its own pool. A boxed
    object, as `Host` already holds it; a type parameter would name a
    type nothing downstream can use. The Show reads 3 spawns for 3 jobs
    on a headless host and on a session; with the install dropped it
    reads 0, and with the session installing its pool regardless, 0 of
    3 results land.
  - **The retention is the type-level one**: `Program<A, I, R>`, with
    `Program::retention::<R>()` beside `invalidation`, and `Local`,
    `Live`, the saver and the hot boot generic over it. The session
    module's fixed alias is gone; the default is `DefaultRetain`. A session over a retention
    of the test's own ends its frames on it.
  - **`Spawner::run_pending` is required**, which is where D4's
    stronger form applied. It was provided on the reasoning that
    nothing wraps a spawner, and a program's spawner usually does: the
    test's counting wrapper around the queue ran 0 of 3 jobs under the
    provided body.
  - **The palette** is `Program::palette_by(key, palette)`, asked in
    the driver's after-update hook before the sheet's key, at boot and
    for an adopted application. The frame the click lands in is drawn
    under the new palette (288 px of the label in the dark accent, 0
    left light), and Boundaries agrees with Everything.
  - **What it needed in the core:** `driver::Parts` lends the palette
    mutably, so a hook can replace it mid-frame as it can the sheet.
  - **Two of my own checks could not fail at first.** With the mark
    after the palette's cascade deleted, the test stayed green: its
    label is bound to the state the click changes, so it was marked
    anyway. A tree with a subtree the click does not touch reads 480 px
    stale. And asking the sheet's key before the palette's is not a
    fault at all (the palette's cascade runs second and repairs it), so
    the test's claim to catch it was removed.
  - **Not built: the page.** `Program::page` is a constant the window
    reads once into its slot, so a theme switch leaves the clear colour
    as it was (R-g-api-8's last sentence). Filed as a candidate; a
    theme paints its own root background meanwhile. The OS theme change
    is not mapped to an event either.

**T92.33 — direction and translation reach a host, or leave the claim**
(R-g-critic-3). `Direction`, `Catalogue` and `mirror_styles` are called
by no host, and mirroring does not reverse a row.
- Show (the review's): a two-child row under right-to-left; child 0's x
  is not greater than child 1's. And mirrored padding does not survive
  a palette change.
- Waits on D13. On the withdraw branch the book says they are parts,
  not a feature; R-g-critic-3 closes as `decided-against` with the
  queued milestone named; §5 gains the line. On the wire branch this
  task becomes its own milestone plan.
- **Done 2026-11-18, on the withdraw branch (D13).** Nothing was wired.
  - Both of the review's showings are red on the code as written: a
    mirrored row has child 0 at x 0 and child 1 at x 16, and padding
    mirrored to (2, 8) is (8, 2) again after `Host::set_palette`.
  - The claim is withdrawn where it was made: the `fulgurite::i18n`
    module's rustdoc (it promised a loadable catalogue and "a mirrored
    Arabic UI"), `mirror_styles`' own, and the book's text chapter,
    which now says right-to-left layout is not available from a window.
  - The two limits are held by tests as they stand, so the milestone
    that wires a direction finds them: `crates/fulgurite/tests/i18n.rs`
    and the shell's `tests/palette_host.rs`.
  - **The queued milestone has no number yet.** §5 names what it must
    build; the coordinator gives it an id in AGENT.md's queue.

**Close group 3: Phase C.**

### Phase D — embedded produces pixels

The firmware ceiling (§1) prices layout plus a display list drawn by a
checksum painter, on one MCU class.

**T92.40 — 3.7 KB of panic formatting** (R-g-emb-3). Verified on the
existing artifact by symbol. Independent of the rest of the phase, and
may be done any time after T92.2.
- Gate: a bound-0 class in `scripts/check_text.sh`, beside the float
  formatting class, forbidding exactly `core::str::slice_error_fail`,
  `core::unicode::printable::is_printable` and `char::escape_debug_ext`.
  Red today, with a plant. `Formatter::pad` is recorded before and
  after, not gated.
- Fix: follow the symbol diff, not the reading. After each `get`
  rewrite re-run `nm`; if `slice_error_fail` is still linked, the next
  caller is found and fixed in the same task.
- Accepting direction: the paint-only `firmware`, which links none of
  the three today, still passes.
- **Built 2026-11-19.** The class is in `scripts/check_text.sh`
  ("str-panic symbols"), counted in both builds, with
  `scripts/selftest/plants/build/text-str-panic.sh` as its plant. Red
  at 6 on `firmware_interactive` (4 names-build symbols, 2 stubs on
  `size`), 0 on the other four. The symbol diff named two callers,
  `prev_boundary` and `printable` in the widgets crate's `edit.rs`; no
  second round was needed. `firmware_interactive` falls 140 B on the
  gated `size` column and 3,598 B of `.text` with 2,794 B of `.rodata`
  on `release` (`docs/results-embedded.md`, "What T92.40's symbols are
  worth under LTO"). The premise as amended by T92.2 held: on the gated
  column this is a property, not a saving.

**T92.46 — `Renderer` carries damage and resources** (R-g-trait-12).
`Renderer` cannot express damage or resources, and no `Program` setter
accepts one.
- Fix (D4): the damage- and resource-carrying method is required, not
  provided. `Canvas`, the SVG renderer and `Gpu` move in one commit.
- Show: a toy `Renderer` used from a `Program` window (red today: no
  setter). Injection (rule 4): a wrapper renderer that ignores the
  damage it is handed, red.
- Half (b), `Invalidation` forcing a range list: closes as documented.
  The trait's rustdoc says it is closed to other representations, and
  one out-of-core implementor that embeds `Boundaries` keeps the seam
  honest in a test.
- Lands before T92.41 (rule 5).
- **Built 2026-11-19.** `docs/seams-decision.md` §6 ("Built — T92.46")
  has the shape and where it differs from the sketch.
  - The trait: `Renderer::render_scene` takes a `Scene` (list, size,
    damage, page, the frame's image store, a text painter lent `&mut`)
    and is required. A provided `render(list, w, h)` was kept as the
    shorthand for a whole frame with nothing lent; T92.47 removed it
    (R-g-close-39), because a wrapper that forwards it is wrong.
  - **The window goes through it.** The software backend is a
    `Raster` (the shell's: `Renderer` plus `resize` and `rgba`) behind
    a softbuffer surface and lends the window's images and painter in
    each scene; `Offscreen` and the GPU backend hand their renderers
    the same value. The premise ("the window path does not go through
    it") is now false by construction, not only for a third renderer.
  - The setter is `Program::renderer_with`. The showing is
    `fixtures/renderer-seam`: a toy `Raster` outside the core and the
    shell, a program on it, four headless tests and a live leg
    (`just renderer-seam`, in `just live`) whose window says
    "software (softbuffer), the program's renderer", whose first frame
    is the same renderer's headless one to the byte, and whose partial
    redraw after a click equals a full repaint.
  - Rule 4's injection: a wrapper that calls the old `render` is asked
    for 9,600 px where the region is 3,844, with no page, no images
    and no text. Two more on the live leg (the window lends no painter:
    2,850 bytes; hands over no page: 1,358 bytes after a partial
    redraw).
  - **Two tests were vacuous as first written** and say so where they
    stand: under a painter of solid boxes "4" and "5" were the same
    pixels, so a renderer that never cleared its page passed; and on a
    three-node tree a strategy that dropped every `mark` passed,
    because the host also marks everything on a click.
  - Half (b) is documented on `Invalidation`, with `Coarse` in the
    fixture as the out-of-core implementor.
  - Not done here: `FULGURITE_SHOT` still draws with the shell's canvas
    whatever `renderer_with` names (filed as a close finding).

**T92.41 — a canvas a device can own** (R-g-raster-12, R-g-feat-10;
results §3 theme 3). `Canvas` is std-only, RGBA8, with owned storage,
and its vectorised rows are tied to the RGBA byte order.
- T92.4 has recorded, before this starts: generic or separate; where
  the kernels live; RGB565 and the storage borrowed from the caller;
  the device tier's command set. D1 puts it in its own crate.
- Arm, first: `benches --bin stores` (`clear` and `blit_0rgb` at 1080p
  and 4K) and `just profile`'s full and damaged frames, eight runs a
  side, recorded in `docs/results-wide-stores.md`, which today holds
  single figures with no spread.
- T92.4 chose the separate small renderer up front, so the generic
  form is not prototyped. Kill, for sharing the scalar kernels with the
  desktop canvas: any of those rows' medians above the parent's
  maximum. Then the kernels are transcribed, not shared, and the parity
  test holds them equal.
- Gate: a parity test between the device canvas and the desktop canvas
  on the commands they share, the measured difference printed beside
  its bound. Rule 4: the device canvas is the driver's second sink,
  beside the list; it implements `Renderer` only under its own alloc
  feature, since `Renderer` names `DisplayList`, which the leaf tier
  lacks (`docs/seams-decision.md`, decision 6).
- R-g-raster-12: T92.4's answer is built or documented: an opaque
  destination as a stated limit of the software backend, or a
  premultiplied target mode.
- R-g-feat-10: if the device renderer is separate, its glass, path and
  gradient arms are capability features there. If the generic form
  ships, the row closes as `decided-against` (the reviewer's own "not
  urgent on desktop").
- Depends: T92.4, T92.46.
- **Built 2026-11-19.** `docs/seams-decision.md` §6 ("Built — T92.41")
  has where it differs from the design; the figures are in
  `docs/results-embedded.md` ("The device canvas") and
  `docs/results-wide-stores.md` ("The arm, with its spread").
  - The crate is `fulgurite-device`: `Band`, a `Painter` over rows the
    caller lends, generic over `Pixel` (`Rgb565` and `Rgba8` ship), no
    allocator, `Renderer` under its `alloc` feature.
  - The kernels are the core's `raster` module, generic over a `Math`
    (`floor`, `ceil`, `sqrt`), and the shell's canvas uses them.
    **The kill did not fire**: no row's candidate median is above its
    parent's maximum in two interleaved runs of eight, both taken
    loaded and marked so. The stronger evidence is that the minima
    agree and the canvas's code is the same code, 60,764 B against
    60,803 B with no kernel out of line. Two rows of the profile read
    a higher candidate median in both runs; pinned to one core they do
    not.
  - **The parity gate's bound is 0, not a level.** The design expected
    the two square roots to show at antialiased corners. Measured, they
    do not: 0 px on every scene, and 0 of 93,664 corner pixels in the
    core's own test.
  - Shown on its target: `fwq` under qemu paints the fixture's
    interactive tree into an 8-row line buffer of RGB565, thirty bands,
    and its fold equals the host's (`just stack`). Text is not drawn
    there: the only painter with no allocator is T92.42's.
  - R-g-feat-10: `shadow`, `line` and `image` are capability features
    of the device crate. **A gradient is not one**: its axis needs
    `cos` and `sin`, which the core has only with `std`, so it is
    counted with paths and glass.
  - R-g-raster-12: the opaque destination is stated at `Backend`,
    `Program::page`, `Raster` and in the device crate. No premultiplied
    target was built.
  - What T92.42 and T92.43 need: a band copies a run's placements to
    the stack sixteen at a time, because `TextPaint::place` lends them
    only until the next call; one band's walk uses 1,104 B of stack on
    the `size` profile; and `Band::within` is the damage clip a partial
    update paints under.

**T92.47 — the window's second framebuffer** (R-g-raster-3, R-g-mem-7).
- What is true (both verifiers): the retained canvas is what keeps
  raster work to one frame's damage while the surface's buffers age,
  and it is the read-back path for screenshots, glass and the
  byte-identity gates. The copy is of damaged rows. The real cost is
  resident memory.
- Arm: per-window RSS with and without the canvas in the window's
  native byte order, and the blit's share of a frame.
- Fix, if T92.41's generic form shipped: the retained canvas in the
  surface's format, so the copy is a plain row copy.
- Kill: default (rule 2). If the canvas stays as it is, both rows close
  as `measured` with the per-window figure.
- T92.66 assumes a retained canvas. If this task drops one, T92.66 is
  re-read before it starts.
- **Built 2026-11-20: closes `measured`, and the canvas stays.**
  `docs/results-frame-cost.md` ("The window's second framebuffer") owns
  the figures. T92.41's generic form did not ship, so the fix was not
  built.
  - Arm: `just window-canvas-rss W H` reads a resized tally's private
    memory and softbuffer's segment apart in smaps, so "without the
    canvas" is a subtraction, not a prototype. The canvas is 4 B a pixel:
    7.91 MiB of 66.8 at 1080p, 31.64 MiB of 114.0 at 4K. On X11
    softbuffer keeps one resident buffer, so the canvas doubles the
    window's framebuffer memory.
  - `just profile` prints a floor under each blit row (a plain copy of
    the same rows). The conversion is about 43 µs of a 326 µs whole
    frame and 2.2 µs of a 12 µs damaged one, in three sets of eight runs.
    Its injection (the floor copies one row) reads 0.0 µs.
  - T92.66 is unaffected: the retained canvas stays.

**T92.48 — index arithmetic that wraps on 32 bits** (R-g-robust-7).
- Show: under `i686-unknown-linux-musl`, by `just wire32`'s setup and
  its "ran on a 32-bit usize" assertion: `insert(id, 65536, 65536,
  vec![vec![]])` on the image store is accepted today, and refused
  after. Only the core is built for that target now, so the first step
  is a build check of what the test needs.
- Fix: `checked_mul`, refusing on overflow, in the image store and in
  the canvas's constructor.
- **Built 2026-11-20.** The shell builds and links its tests for
  `i686-unknown-linux-musl` with `just wire32`'s setup, so the showing
  is the shell's own: `crates/fulgurite-shell/tests/index_width.rs`,
  run there in debug and in release by `just index32` (in
  `check-extra`), which counts four tests at a 32-bit `usize`.
  - Red on i686, all four. Debug: "attempt to multiply with overflow"
    at each site. Release: `insert(65536, 65536, vec![vec![]])` is
    `true` and `replace` is `Some`; a source answering that size with
    four bytes passes the canvas's guard and the draw panics at "range
    start index 1073758208 out of range for slice of length 4";
    `Canvas::new(65536, 16384)` and `resize(32768, 32768)` hold 0
    bytes.
  - **The constructor's wrap was not a 32-bit one.** `Canvas::new`
    multiplied in `u32`, so `new(65536, 16384)` held no pixels in a
    release build on this machine too. And the example in the Show is
    refused on a 64-bit target already (0 is not 2^34), which is why it
    has to run where it wraps.
  - The fix: one `byte_len` for images (`None` when `w * h * 4` does
    not fit a `usize`), asked by the store's `insert` and `replace` and
    by the canvas's guard; and `Canvas::byte_len`, whose bound is
    `u32::MAX` bytes on every target, so `new` and `resize` refuse by
    name before allocating. That bound is what keeps the raster's own
    `u32` index products from wrapping, so they are not widened.
  - Two more wraps of the same product, found by looking for it. The
    canvas's image sample offset was `u32`: past 2^30 pixels the last
    rows were drawn from the first (shown on 64 bits with a zeroed
    65,536 x 16,385 image: 0 of 1 marked pixels, then 1). The device
    canvas's was too, and there a wrapped offset is a small one a short
    source holds: 1 px drawn where the bound is 0
    (`crates/fulgurite-device/tests/parity.rs`).
  - Not shown, so not changed: the same unchecked product in the tray
    icon's length check, the image decoder's canvas, the GPU renderer's
    guard and the GPU window's shot. None of them builds for a 32-bit
    target today.

**T92.42 — the baked face draws** (R-g-emb-10, R-g-text-11).
- Fix: a blitter for `BakedFace` onto T92.41's canvas that reuses the
  shaper's line breaking, so measure and paint cannot disagree; and a
  baker a consumer can run on their own face and glyph ranges.
- A run at the baked size blits coverage 1:1. At any other size T92.4
  picks one of two answers (nearest-scale the bitmap, or draw at the
  baked size and stop the measurer scaling), and the fixture bakes a
  second face at 18 px or drops its 18 px rule.
- Gate: T13.7's comparison against fontdue at the baked size; and one
  frame at 18 px whose title ink lies inside its laid-out box, the
  overhang printed beside a bound of 0.
- The glyph record (24 B, about 1.1 KB of padding by the reviewer's
  count) and a packing below 8 bpp. Arm: `.rodata` by `size -A` before
  and after. Kill: the default rule for the record; a 4-bpp blob breaks
  T13.7's byte comparison, so it is a quality trade recorded as
  `decided-against` unless the arm shows more than K4.
- Depends: T92.41.
- **Built 2026-11-20.** `docs/results-embedded.md` ("The baked face
  draws") owns the figures and `docs/seams-decision.md` §6 ("Built —
  T92.42") the shape.
  - **It does not implement `TextPaint`.** That trait lends a slice of
    placements, and a painter with no allocator has nowhere to keep
    one. The face's placer (`BakedFace::place`, in the core) hands each
    glyph to a closure instead, and `Band::baked` blends it there. So
    the stack copy and the re-placing T92.41 recorded are not on that
    path, and a run of any length is placed once.
  - **Shown on the target.** `fwq` under qemu draws the fixture's
    labels: 5,162 px inked, 520 of them by text alone, fold equal to
    the host's, held by `just stack` with a text count that must be
    above 0. One band's walk is 1,248 B of stack with the labels,
    1,104 B without.
  - **T92.4 had not picked the off-size rule; this task did:** the
    bitmap is scaled to the nearest source pixel, and the measurer
    keeps scaling. No laid-out box moved, the fixture keeps its 18 px
    rule and bakes no second face. The gate reads 0 px of overhang at
    18 px and at 12. **18 px alone could not fail the way the plan
    meant**: a painter that does not scale draws a 16 px glyph inside
    an 18 px box. So the gate also asserts the title is not at the
    baked size, and repeats at 12 px, where an unscaled glyph is
    outside (1 px past the box, 25 px of ink).
  - **The record: 24 B to 16 B**, shipped: `.rodata` −752 to −756 B on
    each of the five firmwares and `.text` −8 B (`just firmware-delta
    9dde0daa`; a section has no spread). 12 B was not taken: a
    fixed-point advance breaks T13.7's bit comparison.
  - **Depth: the arm showed more than K4, so it is built**, as the
    face's choice: 9,010 B at 8 bits, 4,770 at 4, 2,635 at 2, 1,676 at
    1. The fixture's face stays at 8, which keeps T13.7 byte for byte
    and means no gated firmware is smaller for it. A second gate holds
    every sample of a packed bake to the live render at its depth.
  - **The baker** is a library and a command with `--chars`, `--bpp`
    and `--name`. It stays under `fixtures/` (publishing is out of
    scope, D10). The committed face is held to the baker's output.
  - **Gates:** T13.7's comparison, unchanged, plus the four above in
    `fixtures/embedded/tests/baked_face.rs` (`just thumb`, and the
    workspace run); the three-painter parity in
    `crates/fulgurite-device/tests/parity.rs` (`just thumb`, ten tests
    counted); `just stack`.
  - For T92.43: `Band::baked(px, width, y0, face).within(damage)` is
    the whole text path of a partial update. `fwq` grew 1,592 B of
    `.text` for it on `size`, which is the figure a gated firmware
    should expect to pay.

**T92.43 — partial update on a device, assembled** (R-g-emb-4). No
firmware links `Streaming` or `Recording`, and `Recording` learns the
damage only after drawing.
- Build `firmware_partial` on the paint-only `firmware` tree plus one
  label that changes and a caret. It redraws only what changed into a
  line buffer, on T92.41's canvas. Damage is known only at `finish()`
  and `pass::paint` takes no region, so the fixture paints twice (once
  into a null sink, once clipped), and the task says so.
- Measure: flash, with the rasteriser's share printed by crate; static
  RAM and peak stack; pixels sent to the panel for one label change and
  for a caret toggle. It runs on the host and in `fwq` under qemu.
- Kill, in the units measured (confirmed by the owner 2026-11-17):
  - the tree, `Streaming<N>` (N sized to the busiest frame) and the
    line buffer together exceed the 24 KB RAM row, or the stack exceeds
    the 4 KB row, of `docs/results-embedded.md`, each printed;
  - pixels sent for one label change exceed 10% of the panel's 76,800.
  Either fired, `docs/plan-embedded.md`'s claim is corrected and
  retention is documented as a desktop mechanism.
- The caret toggle is recorded. `Streaming` answers a length change
  with `Damage::All`, so it may read 100%; that is filed as
  `R-g-close-n`, not fixed here.
- Gate: the fixture joins `just firmware` and the firmware ceiling
  (§1: 46 KB on the `size` profile since D15). Over
  the ceiling is a stop that goes to the owner, with the rasteriser's
  share beside it.
- Fallback: if T92.30's kill fired, the fixture calls `pass::`
  directly.
- Depends: T92.41, T92.42.
- **Built 2026-11-20. The kill did not fire.**
  `docs/results-embedded.md` ("Partial update, assembled") owns the
  figures. T92.30's kill had fired, so the fixture calls `pass::`
  directly, as the fallback says.
  - `firmware_partial` joins the gated set (`scripts/lib/firmware.sh`):
    36,978 B of `.text` on `size`, 10,126 B under the ceiling. The
    rasteriser's share is 4,980 B there (the device crate and the core's
    kernels, an LTO floor) and 12,366 B on the names build, printed by
    `scripts/check_text.sh`, which refuses its `.text` unless
    `Recording`, `Streaming`'s comparison and `Band` are linked. The five
    others move +0 B (`just firmware-delta da3b85c4`).
  - Two walks, as written: into a painter that draws nothing under
    `Scaled(Recording(_, Streaming<18>))`, then a band at a time per
    damaged region, under the same scale wrapper (R-g-close-16).
  - The kill, under qemu on `size`: a label change sends 209 px of
    76,800 (bound 7,680); the tree, `Streaming<18>` and the line buffer
    hold 9,432 B on the target (bound 24,576); one update's stack is
    2,168 B, or 2,280 B when it is the whole panel (bound 4,096). So
    `docs/plan-embedded.md`'s claim stands, and holds on the device.
  - The caret: 19 px changed, 76,800 px sent, as predicted. Filed as
    R-g-close-48, not fixed.
  - Gates: `fixtures/embedded/tests/partial.rs` holds the panel's memory,
    written only by what was sent, to the frame painted whole after every
    step (0 px; 93 px with the damage not sent); `just stack` holds
    `fwq`'s lines equal to the host build's and each quantity to its
    bound; `just firmware` judges the binary.
  - R-g-close-24 is decided against: the one firmware that paints through
    the wrapper retains, the other five link no `Recording`, and the
    wrapper is unconditional only on the driver. Measured beside it:
    2,260 B of `Recording`'s 5,008 B on `size` hash commands this tree
    never paints, because the wrapper is reached through a vtable.

**T92.44 — what a small tree pays for** (R-g-emb-7, R-g-widgets-5,
R-g-emb-12).
- R-g-emb-7: one text field is about a quarter of the firmware by the
  reviewer's reading. First record the editing symbols' summed size in
  `firmware_interactive` by `nm -S`.
  - Fix: word movement, Shift selection, Home and End, select-all,
    double-click word select and the clipboard go behind an additive
    feature that `alloc` and `std` imply. It adds, as T92.23 requires;
    the leaf tier keeps insert, Backspace, Delete, Left and Right.
  - Show: `firmware_interactive` builds without it; `just
    firmware-delta <parent> print` records the negative delta (the
    script bounds growth only, so the number is read, not gated).
  - Gate: a forbid pattern in `scripts/check_text.sh` holds those
    symbols at 0 in that firmware, with a plant that enables the
    feature and goes red by name. A host test with the feature on:
    select-all selects all. A leaf test without it: the key is ignored
    and not consumed.
- R-g-widgets-5: `Tree`, `Pagination` and `RangeSlider` need `alloc`
  only for their a11y bodies. Move the three to ungated modules and
  keep those bodies behind `a11y`. Show: a leaf-tier fixture tree that
  names all three links for `thumbv7em`, with `firmware-delta`
  recorded. The pickers do allocate, in paint and in their text
  accessor; they move only after T92.72 rewrites that onto stack
  buffers, or they stay behind `alloc` and the row says so.
- R-g-emb-12: `InlineText` re-validates UTF-8 on every read. Fix: keep
  the invariant in the type (validated at mutation). No `unsafe`. Show:
  `firmware-delta` and the validation symbol's call count on a frame.
  Kill: default.
- **Built 2026-11-20.** `docs/results-embedded.md` ("What a small tree
  pays for") owns the figures.
  - R-g-emb-7: the feature is the widgets crate's `editing`, implied by
    `alloc`, on `TextInput`. The editing symbols were 4,112 B of
    `firmware_interactive`'s names build; the delta is −2,358 B of
    `.text` and −2,188 B of `.rodata` on `size`, the other five +0.
    `TextArea` keeps its keys in every tier, because gating it gates
    `crate::edit` itself, which T92.96 was editing: R-g-close-50. The
    host test is `clipboard.rs`'s, through a `Host` (the editor test the
    first one tried, `editor_keys.rs`, stayed green with the field's
    select-all arm compiled out: the editor's input is a `TextArea`).
  - R-g-widgets-5: `DataGrid` moved to `grid.rs` (behind `alloc`) and
    `RangeSlider` to `range.rs`, so `data.rs` and `range.rs` are in every
    tier. Their accessible bodies were already behind the core's `a11y`.
    The six gated firmwares +0 B; the leaf tree that names the three links
    as `firmware_data` (10,228 B, a record). The pickers wait on T92.72.
  - R-g-emb-12: **decided against; the fix as written cannot be built.**
    Without `unsafe` the only way from bytes to a `&str` is
    `core::str::from_utf8`, so "validated at mutation" still validates on
    every read. Measured: 3 validations per band walk on the device tree
    (90 calls, 3,690 B for a whole 30-band frame), and the validator is
    368 B on `size`. The finding's fallback, one audited `unsafe` in a
    crate of its own, is the owner's to allow.

**T92.45 — say what the embedded tier is** (R-g-emb-13, R-g-robust-4).
- Docs only. The red is the contradiction: the FPU requirement and
  "bring your own renderer" are in a plan doc while the book presents
  embedded as the home target. The book says what is true as of this
  phase's close, including whether the loop is the driver's or
  hand-assembled, and what T92.3's second-MCU probe found.
- R-g-robust-4: the `alloc` tier's behaviour on heap exhaustion is
  stated where the tier is described. Show: a host test with a capped
  allocator and a repeater sized past it, recording what happens today
  (an abort). Whether frame-path growth degrades instead is filed as
  `R-g-close-n` with the measurement; it is not designed here.
- **Built 2026-11-20.**
  - R-g-emb-13: the book's embedded chapter ends with "What you must
    bring, and what has been proven": one gated target, qemu only and
    no board, the FPU assumed by the figures and not needed to build,
    the frame loop hand-assembled from `pass::` because no firmware runs
    on the driver (T92.30's +4,040 B against K4's 550; R-g-close-25's
    1,052 B of gesture steps named), what the firmware brings, and what
    has been shown under qemu. Its opening no longer calls embedded the
    target the design is built around without that qualification. The
    red was the contradiction, as written.
  - R-g-close-1 and R-g-close-2 are cited there as built and linked,
    never run, and not a claim of the ceiling.
  - R-g-robust-4: `fixtures/embedded/tests/heap_exhaustion.rs`, in
    `just thumb`. Under a 64 KB cap a 4,096-row window asks 786,768 B and
    the child ends on SIGABRT, "memory allocation of 360448 bytes
    failed"; a 16-row window peaks at 3,408 B and completes. Stated in
    the core's manifest, the book's tier section and
    `docs/results-embedded.md` ("When the heap runs out"). Degrading
    instead is R-g-close-53.
  - R-g-close-50, which T92.44 left here: fixed, since T92.96 had
    landed and `crate::edit` could take the gate. `TextArea`'s desktop
    keys and `edit::{WORD, JUMP, word_at, line_at}` are the `editing`
    feature's; red by `tests/leaf_editing.rs`'s new case ("Ctrl+A was
    consumed by the leaf tier's text area").

**T92.49 — the embedded comparison arm** (R-g-critic-1's embedded
half; D5). Last in the phase, because before T92.43 the firmware draws
no pixels and any ratio against a pixel renderer proves nothing.
- LVGL on the same panel size, pixel format and screens as
  `firmware_partial`, both under qemu mps2-an386: flash, RAM, pixels
  sent per change.
- Needs D16, a C toolchain for thumb. Without it the arm closes
  `fixed-unshown`, and the book states that no embedded comparison
  exists. A host-simulator build of LVGL is not a substitute for the
  flash and RAM columns.
- Fallback: if T92.43's kill fired, the arm compares full redraw only
  and says so.
- **Built 2026-11-20.** `docs/results-competitive.md` §9 owns the
  figures; `benches-competitive/lvgl/run.sh` is the method.
  - `just compare-embedded` measures and writes §9's block with the SHA
    and the date; `just compare-embedded-smoke` asserts and writes
    nothing, in `check-extra`. Without the C toolchain, qemu or the
    thumb target it exits 77 (`scripts/probe.sh armgcc`, new).
  - LVGL v9.6.0 is vendored, not fetched: the 409 files this
    configuration compiles or includes, as one xz tarball (479,044 B),
    each file's SHA-256 checked against the release before anything is
    compiled. MIT, checked before vendoring; `vendor.sh` holds the pin
    and remakes the subset. It is built `-Os -flto` with
    arm-none-eabi-gcc 13.2.1 and linked with `fwq`'s memory map, so it
    runs on the board `just stack` uses.
  - **The same scene is checked, not claimed.** LVGL draws in the
    fixture's own baked face, converted to its font format and held to
    it byte for byte (`fixtures/embedded/tests/lvgl_face.rs`); the host
    build of each side writes its panel after the session, and ink one
    side has with none of the other's within a pixel is counted each
    way, bound 16: 0 and 0. The exact pixel difference (856) was the
    wrong quantity: sub-pixel pens move every glyph of the title while
    none is missing. Injections on the arm's first run: a blank title
    read 520 (red by name in the script), a button with no label 177,
    the bound label unbound 152, the box at zero height 1,186. A file
    of the subset changed is refused by its checksum.
  - T92.43's kill did not fire, so the fallback is not taken: the arm
    compares the partial update step by step.
  - **What it found:** fulgurite's image is less than half of LVGL's,
    RAM is close, LVGL's stack is higher on every update and its first
    frame is 4,000 B, and LVGL sends 496 px for the caret where
    fulgurite sends the whole panel: R-g-close-48, which the row will
    show fixed.
  - Not measured: time. qemu is not cycle-accurate and has no
    instruction-count plugin here.

**Close group 4: Phase D.**

### Phase E — mobile starts

After A (fonts), B (features) and C (the loop). §0 lists what the
machine has. D3: try the emulator when T92.50 starts.

**T92.50 — the window starts on Android** (R-g-mob-1, and R-g-mob-4's
typing half). The event loop is built without the handle Android
requires, and no entry point accepts one.
- First commit: the packaged example alone, so the panic before the
  first frame is shown red.
- What the leg needs, none of it optional:
  - `x86_64-linux-android` declared in `rust-toolchain.toml` (the
    installed image is x86_64);
  - the drive script sets the two SDK variables itself, uses its own
    AVD, boots headless with a bounded wait and its own step timeout,
    and exits 77 when the SDK, the image or `/dev/kvm` is missing;
  - the manifest carries the INTERNET permission: the agent's socket
    needs it even on loopback. The address comes from `Program`.
  - identity (M42's rule): the leg asserts the endpoint's reported OS
    is Android and its pid equals `adb shell pidof` for the package,
    so it cannot be driving a leftover host window on the port.
- Show: the example reaches its first frame on the emulator, driven
  through the agent over a forwarded port.
- Then type: focus the example's `TextInput` through the agent, send
  `adb shell input text hello`, read the value: `hello`. Then one
  delete key: `hell`. An empty value is a finding fixed here, in the
  window crate's key translation. winit's Android back end emits no
  composition events, so the book records that CJK entry on Android
  waits on winit or a text bridge.
- Gate: a mobile-drive leg in `just live`, listed in `scripts/live.sh`.
- Built on whichever of the driver or `Host` the window runs on after
  T92.34.
- If no emulator runs, the row closes `fixed-unshown` (D3).
- **Built 2026-11-20. It ran on the emulator**, so R-g-mob-1 closes
  `fixed`, not `fixed-unshown`.
  - Red (`054075fc`, the package alone): `examples/mobile` started on an
    android-34 x86_64 emulator, and logcat read "An `AndroidApp` as
    passed to android_main() is required to create an `EventLoop` on
    Android" 0.4 s after the process started; the task closed.
  - The seam is `Run::run_android(app)`, compiled for Android, and
    `fulgurite_winit::android::AndroidApp`. `run` on Android answers
    `RunError::NoActivity` (a variant in every build) instead of the
    panic. The window crate's `android-native-activity` forwards winit's.
    Injection: `android_main` calling `run` again; the leg fails with "no
    answer from the agent ... within 60 s" and logcat names the refusal.
  - `just mobile-drive` (`scripts/mobile_drive.sh`, `mobile_drive.py`;
    in `scripts/live.sh`'s list): about a minute, boot about 20 to 35 s.
    It reads the endpoint's `os` "android" and its pid against
    `adb shell pidof` (the process block gained `os`; a desktop
    `examples/mobile` on `:73` is refused by name), a first frame of
    2,592,000 px, a real `adb shell input tap` taking the count to 1, and
    `input text hello` then one KEYCODE_DEL reading "hello" then
    "hell". **The typing was not empty**, so `translate.rs` needed no
    change: winit's Android back end gives each key its text.
  - It exits 77 with the SDK hidden (`ANDROID_HOME=/nonexistent`, and
    with no ANDROID_HOME and an empty home), and with an SDK that has
    no system image.
  - **What the plan did not foresee.** (a) T92.95 made the endpoint
    answer only for a run that sets `FULGURITE_AGENT_ADDR`, and an APK
    has no environment, so on Android the window reads a system
    property named for its own package (`agent_property`:
    `AGENT_PROPERTY` and the package) in its place. The first version
    read one device-wide name; a security review found that it switched
    the unauthenticated endpoint on for every fulgurite application on
    the device until cleared (R-g-close-56, fixed within this task).
    The leg sets the package's property, clears it on every exit, and
    then starts the package again with another package's property and
    the old name set: 0 listeners on 9230 and "agent: not served"; with
    the window reading the old name instead (the injection), 1 listener
    and the leg fails by that id.
    (b) `adb forward` accepts on the host whether or not the device
    listens, so the leg waits for an answer, not a connection. (c) A
    fresh boot relaunches the foreground activity for a while, and **a
    relaunch hangs the window**: R-g-close-55, not fixed here; the leg
    starts once the configuration has been still for 6 s and fails by
    that id if one happens. (d) Clippy with warnings denied failed on
    every Android target (R-g-close-54), fixed here. (e) cargo-apk 0.10
    needs `--lib` beside a desktop binary, and `--no-incremental` on
    install, which otherwise streams for minutes.
  - On the target, beside the task: the system's Roboto is read (T92.10's
    Android path, first read); every frame damages the whole 1080×2400
    surface (R-g-mob-6); the keyboard is asked for at launch and Android
    ignores the request because NativeActivity's view is not an editor
    ("Ignoring showSoftInput() ... is not served", `mInputShown=false`),
    which T92.52 should read before it decides what to show.
  - The consumer row is measured (`docs/results-consumers.md`, "Android
    app"), and the book's backends chapter has the entry and the
    composition limit.

**T92.51 — hover is cleared** (R-g-mob-8). A tapped control keeps its
hover shade after the finger lifts, and so does a control the pointer
left the window over.
- Show 1, the touch case the finding is about: in the shell's
  `tests/touch_as_pointer.rs`, a touch begins and ends on a Button. It
  asserts the hover landed first, then that it is cleared. Red today:
  `promote_touch` emits only a release.
- Show 2: a host-level pointer-left input (new; the window crate
  translates winit's cursor-left to it), which dispatch turns into the
  existing `Event::Leave` for the hovered node. No second leave variant.
- Show 3: a pixel check on the shade, taken after the hover blend's
  duration (M86), under both strategies.
- `size_of::<Event>()` stays 16 B, asserted.
- **Built 2026-11-21.** R-g-mob-8 is `fixed`, shown headless and on the
  emulator.
  - The input is `Event::PointerLeft`, no payload (`Event` is still 16 B;
    `tests/modifiers.rs` and `tests/gesture.rs` assert it). Dispatch turns
    it into the hovered node's `Event::Leave` through the path a move off
    a node takes (`track_hover`, whose pointer is now an `Option`); a
    captured pointer keeps its hover until the capture ends. The window
    translates `CursorLeft` to it (not input for latency), and
    `promote_touch` follows the primary touch's release or cancel with it.
  - Red at the parent, each assertion by name: Show 1 (`touch_as_pointer.rs`
    `a_tap_leaves_no_hover_behind`) "hovered Some(1) (want None), the
    button's bit true"; Show 2 (`hover_leave.rs`
    `a_trees_highlight_clears_when_the_pointer_leaves_the_window`) "hovered
    now Some(1), the tree's bit true", 9 commands against 8 at rest, and
    `translate.rs` "CursorLeft -> [] (want [PointerLeft])"; Show 3, the
    fill 300 ms after a tap (the 150 ms blend run out), [32, 96, 160]
    against the rest [40, 120, 200] under both `Boundaries<256>` and
    `Everything`. Green: None, false, 8 commands, [PointerLeft], and the
    rest under both.
  - On the target: `just mobile-drive` reads `#tap`'s hovered state after
    the real tap: False. With the release's `PointerLeft` removed
    (injection) the leg fails "read True, want False after 10.0 s".
  - K4: `firmware_interactive` +270 B of `.text` against 550, the other
    five +0 (`just firmware-delta`, `size`).

**T92.52 — the input method follows focus** (R-g-desk-4, R-g-mob-4).
The window calls `set_ime_allowed(true)` once at open, so a shortcut
typed at a button can be captured into a composition, and the soft
keyboard is up at launch. The session's answer is already right
(`Session::caret_rect` is `None` without a focused caret); the defect
is the call.
- Fix: a pure function from "the focused node accepts text" to the
  wanted state, a recorded last-sent value, and the window calls
  `set_ime_allowed` only on a change. The reset `place_ime` does after
  a composition (M91/T91.27), which fires only when a text field
  already had focus, is skipped on Android and iOS, where it is
  hide-then-show of the keyboard.
- Show: a recording fake window. Focus moves Button, text field,
  Button: the recorded calls are false at open, then true, then false.
  Red today: one call, true.
- The window publishes the last-sent value in `app.diagnostics`. One
  live leg under Xephyr reads it after the agent moves focus; no input
  method is needed for that.
- A read-only field's answer is asserted as current behaviour, both
  ways (the widget drive already checks its area is null).
- **Built 2026-11-21.** R-g-desk-4 is `fixed` (headless and live under
  Xephyr) and R-g-mob-4's soft-keyboard half is `fixed`, on the emulator.
  - The seam is `fulgurite_winit::ime`: `ime_wanted`, `Ime` (the last
    value sent, the area and the focus) and `ImeWindow`, which winit's
    `Window` and the test's recorder implement. `open_window` sends
    `false`; `place_ime` is `Ime::place`, which sends on a change only.
    The T91.27 reset runs only between two fields, and not on Android or
    iOS (`RESET_BETWEEN_FIELDS`).
  - Red at the parent's behaviour (the old open and reset put back in
    `Ime`): `tests/ime_focus.rs` "the window allowed an input method
    with nothing focused", calls `[true, false, true]` against `[false,
    true, false]` (the T91.27 toggle, on focus leaving the field). Green:
    `[false, true, false]`, a read-only field `false` with nothing sent,
    and one area placed.
  - Live (`just panic-drive`, both strategies, `:73`): `ime_allowed`
    false at launch, true on `#fuse`, false on `#go`, and not true under
    the panic screen. It reads `null` at the parent, which has no field.
  - On the target (`just mobile-drive`): at launch `ime_allowed` false,
    `showSoftInput` 0 times in the system log, `mInputShown` false; with
    `#field` focused `mInputShown=true`; after a tap on `#tap`, false.
    With the old open put back (injection) the log names `showSoftInput`
    once at launch and the leg fails. **What T92.50 read was not a limit
    of NativeActivity**: the request at launch was declined because no
    view had focus yet ("not served"); asked when a field takes focus,
    the keyboard rises.

**T92.53 — insets** (R-g-mob-5). Layout fills the whole screen, under
the status bar, the cutout and the soft keyboard.
- Source: on Android, `content_rect()` from winit's Android extension,
  read on resize and on resume, converted to edges against the inner
  size. winit 0.30 has no safe-area call.
- Fix: a required `Session` method taking four insets in physical
  pixels. The root is laid out with limits reduced by them and placed
  at (left, top); the page colour fills under them. The popup viewport,
  pointer coordinates, `caret_rect`, a11y bounds and agent coordinates
  all move with the root. `Style` does not grow.
- Show, headless, at insets (0, 48, 0, 96): the root's rect is
  [0, 48, w, h-96]; a click at the first child's reported centre lands
  (`handled`); a popup stays inside the reduced viewport; the caret
  rect and the agent's bounds include the offset. Injection: place at
  the origin; the click test goes red.
- On the emulator: the first child's top is at or below
  `content_rect().top`, which is above 0, both printed.
- **Built 2026-11-21.** R-g-mob-5 is `fixed`, headless and on the
  emulator.
  - The core: `Parts::insets` and `Cx::insets` (physical, `[l, t, r, b]`),
    `driver::area` (where the root is placed and what it is laid out
    under), and `LayoutCx::viewport_at` beside `viewport`, which
    `with_viewport(at, size)` now takes; `Popup` clamps to it. The shell:
    `Host::set_insets` and the required `Session::set_insets`, forwarded
    by `Hot` and carried across a swap; the shadow oracle lays out in the
    same area. The window: `insets_from` and `platform_insets`, read at
    open and before every frame (winit 0.30 drops Android's
    content-rect change), and `insets` in `app.diagnostics`. `Style` does
    not grow; `firmware_interactive` +4 B (`just firmware-delta`, `size`),
    `just stack` green.
  - Headless, `tests/insets.rs` at (0, 48, 0, 96) on 400 × 600: the root
    at (0, 48) under limits 400 × 456; `#first`'s bounds [0, 48, 60, 88];
    a click at the centre of where it must be drawn lands (1 click); the
    caret at y 102; popups pinned to the window's top and bottom at y0 48
    and y1 504; the pixel above the button in the top inset is the page,
    and the button's colour without insets. Injections: the root placed at
    the origin, "a click at the button's place below the inset did not
    land" (0 clicks); the popup's corner left at the origin, "a popup
    pinned to the window's top is drawn under the top inset" (y0 0).
    `Hot` forwarding nothing: `hot::forwards`, "`Hot::set_insets` did not
    reach the session it wraps".
  - On the target (`just mobile-drive`): insets [0, 128, 0, 63] px, and
    `#value`'s top at 128.0 px. With `Host::set_insets` ignoring them
    (injection) the leg fails "its top 0.0 px is above the inset 128".
    **The content rect started below the theme's action bar** ([0, 275,
    0, 63]): NativeActivity's surface covers the whole window, so that bar
    is never drawn; `examples/mobile` names a theme without one.
  - **Not covered: the soft keyboard.** With the keyboard up
    (`mInputShown=true`, T92.52's step) the content rect still reads
    [0, 128, 0, 63]: NativeActivity's content rect does not shrink for the
    keyboard on this image, so a field under it is not moved into view.
    winit 0.30 drops android-activity's insets event as well; a keyboard
    inset waits on that or a JNI call.

**T92.54 — lifecycle, and errors instead of aborts** (R-g-mob-9,
R-g-mob-12, R-g-desk-9, R-g-robust-3).
- The seam first (rule 5): the four softbuffer calls in the software
  present path go behind a small trait returning `Result`. Softbuffer
  is one implementation and a test stub the second (rule 4). T92.66
  uses the same seam.
- Show: the stub fails `buffer_mut` once. Red today: an `expect`
  panic. Green: one dropped frame counted in `app.perf`, and the next
  frame presented whole.
- `run` returns a `Result` (D4): no panicking wrapper is kept. Show:
  with no display, `examples/minimal` exits with an error value, not
  101.
- Lifecycle: suspend, resume and low memory reach the session through
  a required method and the application through a `Program` handler.
  Show: through the existing test-resume hook the handler counts
  suspended then resumed, 1 and 1; the memory warning is called on the
  window in a unit test and reaches the handler. Injection: `Hot`
  forwards nothing; the hot-window leg reads 0. The new method bumps
  the ABI stamp.
- R-g-mob-12's gate half is T92.24's tier and T92.50's leg.
- **Built 2026-11-21.** R-g-desk-9, R-g-robust-3, R-g-mob-9 and
  R-g-mob-12's present-path half are `fixed`; R-g-close-55 stays `open`.
  - The seam: `surface::PresentSurface` and `PresentBuffer` (resize, the
    next buffer, its age, the present, each a `Result`), `Softbuffer` the
    window's, and `Surface<S>` over either; `tests/surface_drop.rs`'s
    swap chain in memory is the second. A failed call drops the frame
    (`Frame::dropped`, one stderr line a streak) and the next frame is
    drawn whole (age 0); `app.presents` counts drops (`dropped`), the
    window's counter beside `presents`. `Software::new`/`with_raster` and
    `Surface::new` answer `SurfaceError`. Red (the parent's `expect` put
    back): "acquire surface buffer: SurfaceError { call: \"buffer\", .. }"
    panics. Green, for a failed buffer and a failed present: dropped, then
    20,000 of 20,000 px damaged into a buffer two presents old, holding
    the whole frame. With the drop's age-0 forgotten (injection): 3,416 px,
    "the next frame was not drawn whole".
  - `run`: `RunError::Platform { call, reason }` (no longer `Copy`) for an
    event loop, a window or `run_app` the platform refuses. With no display
    `examples/minimal` exits 1 with the reason; with the parent's `expect`
    put back, 101.
  - Lifecycle: `program::Lifecycle`, `Program::on_lifecycle`,
    `Host::lifecycle`/`lifecycle_seen`, the required `Session::lifecycle`
    (guarded; forwarded by `Hot`), `lifecycle` in `app.diagnostics`. The
    window tells it from `suspended` (before the backends go),
    `memory_warning` (winit's, which the handler dropped) and the
    `resumed` after a suspend (never at launch). The unit test
    (`the_lifecycle_reaches_the_program_hook`): [0, 0, 0] at launch,
    [1, 0, 0] after a suspend, [1, 1, 0] after two resumes, [1, 1, 1] after
    a memory warning; with the suspend telling nobody, "a suspend did not
    reach the program's hook". `hot::forwards`: with `Hot::lifecycle`
    forwarding nothing, told 0 of 3. **The hot-window leg could not carry
    the injection**: its builds are release and `FULGURITE_TEST_RESUME` is
    a debug hook, so `Hot` is held to it in process. `fixtures/miri-reload`
    has its own stand-in trait, not the shell's, and no new pointer shape
    to exercise.
  - Live, `resume-drive`'s two software legs on `:73`: `lifecycle`
    {suspended 1, resumed 1} after the round trip, {0, 0} on the still leg.
  - On the target (`just mobile-drive`): HOME, then the activity started
    again, tells the session 1 and 1, and a tap counts after it; with
    `tell_lifecycle` doing nothing (injection) the leg fails "Resumed told
    after the activity came back: read 0". `LowMemory` is not shown on the
    emulator (nothing in `am` calls onLowMemory); the unit test is its
    showing. The test hook was not split (R-g-mob-12's third clause): the
    emulator's HOME round trip delivers real events between the two.
  - **R-g-close-55 is not fixed, and needs a dependency decision.** winit
    0.30.13 and winit's master (read 2026-11-21) both drop
    android-activity's destroy event with the same TODO, and android-activity exposes
    no destroy flag; a JNI call on the activity would need `unsafe`, which
    only the reload crate may hold. A patched or forked winit (D1 allows
    crates; no fork was vendored) or GameActivity are what remain. The
    leg's 6 s settle and its failure by that id stay.

**T92.66 — raster follows our damage, not the buffer's age**
(R-g-desk-1). The canvas is the framework's own retained frame, yet one
answer, taken from the surface buffer's age, sizes both the raster into
the canvas and the copy to the buffer.
- Fix: raster follows the frame's own damage; only the copy follows
  the buffer's age.
- Show: a model swap chain on T92.54's seam: N separate buffers cycled
  at ages 0 to 3. Pixels rastered for a caret blink at age 0: red
  today, the whole window. The test calls the function the window's
  present calls, not `Offscreen`, which has its own copy of the loop.
- Gate: each presented buffer is byte-equal to a full render.
  Injections: copy only the raster region at age 2 (red: a stale
  buffer); revert the split in the window's present only (red).
  M91/T91.2's host-level gate stays, and does not cover the copy.
- Kill: none; this is a correctness split with a cost showing.
- Depends: T92.54, and T92.47's outcome.
- **Built 2026-11-21.** R-g-desk-1 is `fixed` headlessly, through the
  function the window presents with; macOS and Wayland, where the ages are
  0 and 2, are not on this machine. `docs/results-frame-cost.md` ("Raster
  follows the frame's damage") owns the figures.
  - `Surface::present` rasters the host's age-1 answer (age 0 the first
    time it draws through its renderer, or at a new size) and copies the
    union of this frame's damage and the `age - 1` presents before it,
    which the surface keeps itself; age 0, past four or after a drop is a
    whole copy. `Frame::copied_px` reports the copy.
  - Red (the parent's one answer put back in `Surface::present` only): a
    caret at age 0 rastered 28,000 px of 28,000 where its damage is 1,995;
    at age 3, 3,915. Green: 1,995 at every age, every presented buffer
    byte-equal to a full render. The copy following the raster at age 2:
    1,264 px stale.
  - Not the core's retention: the host's ring stays, for the GPU backend
    (always age 1) and the headless screens. `tests/surface_drop.rs`'s
    T92.54 case now asks the copy, not the raster, to be whole after a
    dropped frame.
  - R-g-close-48 (the appendix maps it here) is the core's `Streaming`,
    not the window: it answered a length change with `Damage::All`, so a
    caret shown on a device sent 76,800 px for 19. It compares position
    by position now, with its one buffer, and the caret sends 7,653 px,
    held to the label's 10% bound by `partial.rs` and `just stack`
    (`docs/results-embedded.md`, "Partial update, assembled").
    `firmware_partial` +356 B; the other five +0.

**T92.55 — the backend on a phone** (R-g-mob-6, R-g-mob-10, R-g-gpu-1).
- R-g-mob-6. Show: a backend wrapper that reports age 0 every frame
  around the existing damage test; damaged pixels equal the surface on
  a one-label change. Red until T92.66. What T92.66 cannot fix is
  softbuffer's own whole-buffer conversion on Android, which is not our
  code: it is recorded as a limit, and the book says `gpu` is the
  backend for a phone.
- R-g-mob-10 and R-g-gpu-1. Show: a unit test of adapter acceptance
  with zero storage buffers per stage expects a refusal; and a headless
  device request at the WebGL2-class limits expects `None`, not a
  validation panic. Red today.
- Fix: refuse such an adapter before pipelines are built, and wrap
  their creation in an error scope, so the fallback holds. A data
  texture path for such devices is a recorded follow-up.
- The GPU half on the emulator is tried with the emulator's software
  GPU mode before it is called unshown.
- Depends: T92.66.
- **Built 2026-11-21.** All three rows `fixed`, each shown on the
  emulator as well as headless.
  - R-g-mob-6: T92.66 is the fix (the raster follows the frame's damage);
    its age-0 swap chain in `tests/surface_drop.rs` is this task's
    wrapper. On the target `just mobile-drive` now reads what a tap's
    frames rasterised: 54,214 px in all over 6 frames, bound one screen
    (2,592,000); with T92.66's split reverted in `Surface::present`
    (injection) 5,184,000 and the leg fails by that id. softbuffer's own
    whole-buffer swizzle stays, recorded in the book's backends chapter,
    which names the GPU renderer as the backend for a phone.
  - R-g-mob-10 and R-g-gpu-1: `accept_adapter` takes the limits and
    refuses fewer than `STORAGE_BUFFERS_NEEDED` (2) fragment storage
    buffers; `GpuContext::open` puts every creation under a validation
    scope. Headless under lavapipe (`tests/downlevel.rs`, a device asked
    for WebGL2's limits): refused; with the check skipped, `None` from the
    scope; with the scope removed too, wgpu's panic. Unit test: 0 and 1
    refused, 8 accepted, red by name with the check removed.
  - The emulator's GPU, tried as the task asks (`-gpu
    swiftshader_indirect`; `examples/mobile`'s new `gpu` feature under
    `Prefer::Gpu`, `MOBILE_GPU=1 just mobile-drive`): its GLES adapter,
    "Android Emulator OpenGL ES Translator (Google SwiftShader) (Gl)",
    has 0 storage buffers per stage. At the parent's behaviour (check and
    scope removed) the application panics in `create_bind_group_layout`
    ("limit is 0, count was 2"); with the fix it is refused, falls back,
    and the drive passes on the software canvas. With Vulkan built in
    too the emulator process segfaulted on the first shader:
    R-g-close-61, not ours, recorded. So the GPU renderer has not drawn a
    frame on Android here.

**T92.56 — touch sizes, and two phone constants** (R-g-widgets-7,
R-g-mob-11). Row and cell metrics are private constants under a 44 to
48 px touch target.
- Fix: a density the host sets. The `Style` option is closed: it is at
  its 84 B stop. The resolved row height is stored on the widget at
  layout, because the hit arithmetic runs in `on_event`, where there is
  no layout context. The scrollbar width and the drag slops become
  fields.
- Show: at the host's touch density every row and cell in the drive is
  at least the target size, printed beside the bound; at density 1.0
  every golden is byte-identical and `just firmware-delta <parent>`
  reads +0 on the four firmwares. And the review's own: a `Tree` at
  font size 28 has rows that do not overlap. Red today.
- R-g-mob-11's pacing half: where the platform reports no refresh
  rate, pacing takes the backend's vsync. Show: T92.35's fake-clock
  host with no rate. Unshown on a device unless the emulator runs.
- **Built 2026-11-21.** R-g-widgets-7 `fixed`; R-g-mob-11 `fixed` in
  headless and unit form (its device half needs a GPU frame on Android,
  which the emulator cannot give: T92.55); R-g-close-40 (the appendix
  maps it here) `fixed`.
  - The density: `LayoutCx::with_density`/`density`, `Driver::set_density`,
    `Host::set_density`, `Program::density`, and
    `fulgurite::cx::TOUCH_DENSITY` (1.75). Only with `alloc`: a leaf build
    keeps no field and answers 1.0, so the firmwares cannot move. Each
    row-metric widget resolves its extent at layout (`row_extent`: the
    desktop metric times the density, never under a line of the face plus
    6 px) and keeps it for `on_event`: `Tree`, `OptionList` (and its
    choosers), `CommandList` and the menu bar, the pickers' cells, header
    and month arrows (a cell's width scales too), `DataGrid`'s header (its
    body rows are the application's `row_extent`). The audit's probe
    (`Agent::set_density`) and the shadow oracle lay out at the frame's
    density, or they would leave desktop rows behind them.
  - Show (`crates/fulgurite-shell/tests/touch_density.rs`): at 1.75 the
    tree row 45.5, option row 52.5, grid header 49.0, date cell 45.5 x
    52.5, each bound 44; a press at the centre of tree row 3 chooses 3 and
    a release on option row 2 picks 2. Red with `row_extent` answering the
    constant: "rows under a finger's 44 px at the touch density: tree row
    26.0, option row 30.0, grid header 28.0, date cell height 26.0", and
    the tree at font size 28 overlaps its rows' text by 3.8 px (now -2.4,
    bound 0). With the tree's hit test on the constant: "a press at row
    3's centre chose another row" (None). Density 1.0: 26, 30, 28, 26, 30,
    the desktop metrics. The audit (`crates/fulgurite-agent/tests/
    probe_restores.rs`): without the density the selected row's fill moves
    from y 99 to 60 after the probe.
  - The bar and the slops: `ScrollView::bar` is a field (8 by default),
    replacing the `BAR` constant. The drag slops already were fields
    (`Drag::threshold`, `LongPress::slop`); the window's multi-click slop
    stays its constant.
  - Pacing: `fulgurite::pacing::interval(rate, vsync)` and a required
    `Backend::vsync` (software false, GPU true; the glasswall wrapper and
    the text-paint fixture's forward it, and the fixture's
    `a_wrapper_backend_forwards_its_vsync` fails by name when one answers
    for itself). With no rate a vsynced backend's frame waits 0 and any
    other 16.667 ms; with a rate, the rate on both. The fake-clock host of
    T92.35 has no moving frame to pace, so the showing is
    `pacing::tests::with_no_rate_a_vsynced_backend_paces_itself`, red with
    `vsync` ignored ("a moving frame waited Some(16.667ms)").
  - **Reversed 2026-11-21 (R-g-close-66, the coordinator's ruling after
    M91's R-close-7).** Trusting a backend to pace itself was wrong: on
    Xephyr, which reports no rate and sends no vblank, `present-rate`'s
    GPU leg presented 208.5 times a second against its bound of 75.
    `pacing::interval` takes the rate alone, and with none every backend
    waits `FALLBACK_INTERVAL`. `Backend::vsync` and its implementors are
    gone (D4), since nothing but pacing read it. The window's fixture's
    vsync test went with it. The pacing test is
    `with_no_rate_a_moving_frame_waits_sixty_hertz`, red with T92.56's
    rule put back ("a moving frame waited Some(0ns)"). Live
    (`just present-rate`, `:73`, llvmpipe's Vulkan): 208.5 presents a
    second, then 55.4. On a phone with no reported rate the GPU now paces
    at 60 Hz, which R-g-mob-11's device half has to re-read.
  - R-g-close-40: `FULGURITE_SHOT` asks the program's renderer, handed a
    target with no window, and the canvas draws only when there is none
    or it answers `None`. `fixtures/renderer-seam/tests/shot.rs`: 0 of
    51,200 px differ from the renderer's frame; with no factory handed
    over (injection) 795.

**Close group 5: Phase E.** If D3 leaves no emulator, the group closes
with T92.50 and the on-device halves of T92.53 and T92.55 as
`fixed-unshown`, and says so in its row.

### Phase F — work proportional to the change

Each task builds its arm first (rule 1). Any may close as `measured`.
Where a task writes no Kill, rule 2's default is the kill.

**T92.60 — a size change in a column** (R-g-frame-1). The one S2 on the
frame path. A child's main-axis maximum is what earlier siblings left,
so one size change makes every later sibling's limits differ, and the
relayout boundary and the text memo both miss.
- The first draft's fix was unsound. "Skip when the cached size is
  under both the old and the new maximum" is wrong in three layouts,
  and each becomes a required test before any fix is built:
  1. two Flexible children: `[Flexible 80, Flexible 400]` is 80/150 in
     300 px and 80/200 in 400 px. 230 is under both maxima.
  2. width: a wrapping label 90 px wide in two lines under a 100 px
     maximum is one 150 px line under 200.
  3. a wrap or grid axis breaks at the main maximum: three 40 px items
     are 80 px wide under 100 and 120 under 130.
- Arm: a column of 100 labels whose first gains a line, in a window
  tall enough that the last label's offered height exceeds its own
  before and after (asserted and printed); a second row in a 600 px
  window, where labels past the fold are offered 0 both times; a
  Button row. Each prints "siblings whose limits changed N", measure
  calls, and layout time under `Boundaries` and `Everything`.
- Oracle legs, before the fix, each asserting its setup: two Flexible
  children in a nested column whose offer grows; a row whose first
  child shrinks beside a column of wrapping labels; a wrap container
  whose offer grows. The naive rule is the injection: each leg goes
  red under it, with the differing size printed.
- Fix, a candidate to be held to those legs: skip only when both
  minima and the maximum width are bit-equal, only the maximum height
  differs, the cached height is strictly under both, and the subtree
  recorded at its last layout that nothing in it consumed the maximum
  height. That record is one `NodeState` flag bit, set by the derive
  for a Fill or Flexible portion on a vertical main axis, a vertical
  wrap or grid break, or a clamp that fired.
- The memo: `MeasureKey::new` takes a wrap width, and the maximum
  height only where overflow clips or elides. Every call site is a
  compile error until it names its width (D4): `Button`, `Labelled`,
  the three trim widgets, the navigation strip and two showcase
  widgets build their key from raw limits today.
- Kill: any oracle leg red under either strategy; no free flag bit
  inside `NodeState`'s 88 B (then it closes as `measured`); K4 or
  `just stack`, since emitted layout code changes; the arm's
  unchanged-frame row above its parent's maximum. It ships only if
  re-measured siblings on the first arm row fall to those whose own
  text changed.
- **Built 2026-11-21. The memo ships; the boundary's candidate was
  built, its kill fired, and it is not shipped.**
  `docs/results-frame-cost.md` ("A size change in a column") owns the
  figures.
  - **The arm** is `benches --bin growth`, its four rows (`tall`,
    `fold`, `buttons`, and `rows`, a column of two-label rows, added
    because the first three hold leaves only and no boundary could move
    them). The machine was loaded (4.1 to 4.4) for every reading.
  - **The memo**: `MeasureKey::new(cx, wrap_w, max_h, style)` keys on
    the width the text wraps at, and on the maximum height only where
    the style clips or elides. Every call site names its width, and two
    named the wrong one: `Labelled` measured in the room beside its
    control and keyed on the whole offer, and `Avatar` measured at no
    width at all. The first arm row's measure calls fall from 100 to
    **1**, the label whose text changed, which is the ship condition.
  - **The boundary's candidate** skipped a clean subtree whose every
    node sat under its own maximum by the amount the offer shrank, with
    no `Fill` or `Flexible` height in it. It needed no flag bit: both
    facts are in the state and style arrays. It held the three legs and
    took 2 µs off the `rows` row, and **a fourth leg went red**: the
    first leg's pair inside a `List`, whose arena the state array does
    not hold (330 px where the oracle laid out 380). The plan's flag,
    set by the derive for table nodes, is blind there too. So the skip
    is not shipped; the four legs stay in the invalidation oracle as
    its gate.
  - **Kill**: legs green under both strategies with the memo; K4,
    `just stack`, and the unchanged-frame rows below their parent's
    maxima (`Boundaries` 0.01 µs both, `Everything` faster).
  - **R-g-close-31**: `just grid` has `scroll` and `scroll/split` rows.
    T92.90's kill read again with them was loaded too (7.6 to 8.2); the
    layout rows hold, and the narrowed frames read outside the parent's
    spread in `paint`, which is recorded rather than believed
    (`docs/results-damage-precision.md`, "M92/T92.60").

**T92.61 — many marks** (R-g-frame-2, plausible). `is_clean` scans up
to 256 unsorted ranges per clean container.
- Arm: `benches --bin invalidation`, 1, 16, 64, 128 and 255 disjoint
  marks against the `Everything` row, the range count printed.
- Kill: build only if a crossover exists below the cap.
  `tests/invalidate_model.rs` gates either fix.
- **Built 2026-11-21.** `docs/results-frame-cost.md` ("Many marks") owns
  the figures. The crossover existed (64 marks 0.95x the whole walk, 128
  marks 1.44x), so the sorted form was built: `mark` keeps the disjoint
  ranges sorted, and `is_clean` halves them past eight and scans up to
  eight. **The search alone read 2.5 µs slower on the frame arm's
  one-change row**, twice, so the scan below eight is the response, and
  with it every frame-arm median is inside its parent's spread. 128
  marks are 0.95x the walk now and 255 are 0.88x. The model test gained
  a set large enough to reach the search; the six-slot one could not
  see an injection there.

**T92.62 — an event that changes nothing** (R-g-frame-3, R-g-frame-4,
R-g-api-3). Three items, each with its arm and its stop.
- (a) Hover (R-g-frame-3). Show: two plain Labels; moving between them
  adds a paint and a place today. Fix: mark a hovered node only when
  its style can show hover or its kind declares it reads the bit.
  Accepting legs that must still repaint, under the shadow oracle: two
  Buttons; a `Tooltip` over a plain Label (it reads its content's
  `hovered`); a transition mid-blend; the agent's `hovered` after a
  skipped frame. Kill: any of the four fails.
- (b) An unsplit application (R-g-frame-4). Show: a modifier key marks
  everything today; a wheel over a `ScrollView` with no handler marks
  more than the scroller. Fix: dispatch reports whether an application
  handler ran. Accepting leg: a Button click with a handler still reads
  `all`.
- (c) A value widget polled in `after_update` (R-g-api-3). Arm: on the
  grid fixture (`benches --bin grid`), a `Slider` polled in
  `after_update` against a Button writing the same field through
  `#[bind]`. The fix is a change notification, which reopens M57's
  `Slider::on_change` and decision B8 of
  `docs/text-and-scrolling-decisions.md`: it waits on D14, and must say
  what the `alloc` and `no_std` tiers get, since the route it would use
  is std-gated. Inside the arm's spread it closes as `measured`.
- Depends: T92.34's outcome (it says where the marks are made).
- **Built 2026-11-21, (a) and (b).** `docs/results-frame-cost.md` ("An
  event that changes nothing") owns the counts and the grid's rows.
  - **(a)**: the driver marks a hovered node only where
    `driver::shows_hover` says something shows it, and the idle skip
    compares the pointer state without the hover. A hover between two
    plain labels was 1 place and 1 paint and is an idle frame. A
    container always counts (its hit may be a repeater's row), and an
    ancestor's `NodeDesc::READS_HOVER` (new; `Tooltip` sets it) is
    the declaration the plan named. All four accepting legs hold under
    both strategies, each red by name under its own injection.
  - **(b)**: `pass::Consumed::ran` says an application handler ran, and
    only then is an unsplit application's whole tree marked. The pass
    sets it at activation, a gesture's action, a radio's arrow and a
    dismissed overlay's owner; the driver for a key hook, a menu
    (`Hooks::claimed` answers whether one ran, a break, D4), an
    application event and what `after_dispatch` ran. A modifier key
    marks nothing and is an idle frame; a wheel marks the scroller; a
    click with a handler still marks everything. The grid's unsplit
    scroll frame fell from 94.9 to 54.6 µs, what a split one costs.
  - **(c), the arm only.** `just grid`'s `slider/polled` row (the split
    twin with a `Slider` an `after_update` hook copies into state) reads
    84.2–86.4 µs a frame against `button/bound`'s 39.1–40.3, the same
    field written through `#[bind]` on the same application. **Outside
    the spread, so D14 reopens `Slider::on_change` and B8.** The arm also
    found the polled value reaching the bar a frame late (the hook runs
    after the bindings; R-g-close-64). **The change notification is not
    built here, and R-g-api-3 stays open**: a `Slider` is not generic
    over the state, so a change handler typed `fn(&mut S, &EventCtx)` makes it
    `Slider<S>` at its 55 placements, and the five other widgets the
    finding names need their own action mapping; the route it would take,
    `Node::take_action`, is `std`-gated, so the `alloc` and `no_std`
    tiers would get no notification and keep polling. That is a task of
    its own, with D14's condition now met.

**T92.63 — the rest of the frame path** (R-g-frame-6, R-g-frame-7,
R-g-frame-9). Each gets a ceiling by M26 Phase D's method: what
removing it could save at most, on a probe that can exhibit the effect,
eight runs.
- Three nested `dyn Painter` wrappers: `benches --bin paint_sink`,
  2,000 commands, dyn stack against static composition. `just
  firmware-delta`, since generic wrappers can add text.
- `List` being O(N): a 10,000-row list with one row changed, counting
  row bodies entered; `benches --bin invalidation` for hit.
- The cascade: `benches --bin cascade` with the sheet swept over 10,
  50, 100 and 400 rules.
- Kill: a ceiling inside its arm's spread closes that row as
  `measured`. A fix that ships changes M62's K62 baselines, and says so.
- **Built 2026-11-21.** `docs/results-frame-cost.md` ("The rest of the
  frame path") owns the figures; every reading was loaded (7.1 to 14.6).
  - **Paint sink: `measured`.** The probe composes three forwarding
    wrappers through `dyn` and statically, so the two differ in the
    indirect calls alone: 254 ns a frame of 2,000 commands at the
    medians, inside the spread (the static maximum above the `dyn`
    minimum). The wrappers stay `dyn`.
  - **`List`: two of three fixed.** A label beside a clean 10,000-row
    list cost 30 µs and costs 0.03 (the derive's relayout boundary, with
    the item count and gap it last laid out so a pushed row is laid
    out); a move over its last row cost 13 µs and costs 0.04 (`hit` and
    the paint cull halve to the first row). **A marked list still re-lays
    every row** (261 µs at 10,000): an application can mark only the
    list, and a row mark is an API this task does not add.
  - **The cascade ships.** A node with no id skips the `Id` level and
    one with no classes the `Class` level, and the lower rules are
    walked from a list of their positions: 100 rules 114.6 → 18.9 µs on
    Ten10, 400 rules 365 → 20.2. It changes M62's K62 baselines, which
    read the cascade against today's figure.
  - The frame arm: no median above its parent's maximum.

**Close group 6: T92.60 to T92.63.**

**T92.64 — blending by rows** (R-g-raster-4, R-g-raster-8). The S2 in
the renderer. Translucent fills, gradients, images, glyphs and path
masks go one bounds-checked pixel at a time; the row form exists only
for shadows.
- Arm: a full-window alpha-128 fill, a paragraph on a real face and an
  opaque axis-aligned image, at 1080p.
- The first draft's kill proved nothing: the four goldens are opaque
  and built without real glyphs, and `parity.rs` is the GPU's test with
  bounds. So the per-pixel path is kept as a test-only reference, as
  the shadow's reference is, and a differential test renders both:
  - the three arm scenes, a translucent gradient, a tinted scaled
    image and a stroked path, at scales 1 and 1.5, banded and unbanded;
  - a generated set: each command kind at alpha 0, 1, 128, 254 and
    255, at widths 0, 1, 2, 7, 8 and 9 px, clipped at each edge and
    under a damage rect that cuts the span;
  - it prints "cases N, spans through the row kernel S (bound above 0
    per command kind), differing bytes D (bound 0)".
  - Injections, each red by name: end the row one pixel short; change
    the kernel's rounding.
- Kill: any differing byte; `banded.rs` no longer splits (its own
  band assertion); or, per command kind, the arm does not improve by
  more than its eight-run spread. Then that kind keeps the per-pixel
  path and is recorded as `measured`. The verifier expects about the
  shadow's 1.26x, not more.
- `just gpu-parity` stays in `just ci` as it is; it is not this rule.
- **Built 2026-11-21.** `docs/results-wide-stores.md` ("Blending by
  rows") owns the figures; all were taken loaded (load1 4 to 8) and are
  marked so.
  - The arm is `benches --bin raster_rows`, one scene per command kind
    at 1080p; it moves under its own injection (`Surface::blend`
    computing every channel twice) on every row that blends, and not on
    the opaque fill.
  - Shipped: row kernels for the translucent span, the image (a texel
    row a row, a white tint skipped, an opaque texel stored) and the
    gradient (the stop sample memoised on the parameter's bits). The
    rect at alpha 128 is 2.26x faster, an unscaled opaque image 3.23x, a
    vertical gradient 9.77x.
  - **The kill fired for glyphs and path masks**, and again on the
    re-read: their candidate's runs overlap the parent's. Both kinds keep
    the per-pixel path and close that half as `measured`; their cost is
    the per-glyph work and the mask, not the blend.
  - The reference is `Canvas::per_pixel` under `raster-counters`, and
    `tests/blend_rows.rs` the differential test (`just simd`, `just
    threads`): 5,048 cases, 0 differing bytes, every kernel's row count
    above 0, and both injections red by name (the span one pixel short,
    its rounding to nearest), with three more on the image and the
    gradient. The verifier's "about 1.26x" was low for the span and the
    gradient, whose cost was the per-pixel sample, not the blend.

**T92.65 — the renderer's smaller costs** (R-g-raster-2, R-g-raster-6,
R-g-raster-7, R-g-raster-9). Ceiling first, as in T92.63; each row
keeps its bytes.
- An image store turning threading off for every frame: `banded.rs`
  with an empty store and no image command asserts a band worker ran.
  Red today.
- Overdraw: pixels written against pixels damaged on the showcase's
  full redraw. Any skip must respect glass and clip scopes.
- The border ring: a stroked rounded rect against the same box filled.
  `tests/border_pixels.rs` holds the bytes, which `gpu-parity` shares.
- The blur's column pass: the sigma 2 and 4 rows of the glass cost
  bench, with identical output.
- **Built 2026-11-21.** `docs/results-wide-stores.md` ("The smaller
  costs") owns every figure; each ceiling was taken before its fix, all
  under the bench lock and most loaded.
  - R-g-raster-2 `fixed`: the list decides (`unbandable`, a glass or an
    image command) for the splitter and `bands_for_list` alike. Ceiling
    4.47 ms on one thread against 1.19 banded for 120 cards with a store
    and no image; with the fix 1.08. `banded.rs`'s new case counts the
    workers' strips (`band_strips_drawn`, test-only): red "strips drawn
    by workers 0" beside "bands_for_list 8".
  - R-g-raster-6 `measured`: `examples/showcase --overdraw` writes 2.96x
    to 3.00x the damaged pixels on a full redraw, but no frame of the 53
    probed has an opaque rect over the whole region, so the review's
    backward scan has a ceiling of 0. A per-region occlusion pass is not
    designed.
  - R-g-raster-7 `fixed`: a corner row is two corner ranges and one span
    (`flat_run`), exact to the bit; `stroke` 2543 to 124 µs, 20.5x.
    **`tests/border_pixels.rs` stayed green when the run was widened by
    one column**; the bytes are held by `tests/blend_rows.rs` (which
    draws the ring both ways) and the device parity test, both red.
  - R-g-raster-9 `fixed`: row-major column sums and an exact reciprocal;
    σ 2 12.5 to 9.0 ms and σ 4 12.7 to 9.3 on the panel, of a ceiling of
    about 6.6 ms in the passes.

**T92.67 — pacing knows whether anyone is looking** (R-g-desk-6,
R-g-desk-7, R-g-desk-10).
- R-g-desk-6. An unmapped X11 window never receives `Occluded`: winit
  emits it only for a mapped window that another fully covers. So the
  showing covers the window.
  - Show: on the private Xephyr display `present_rate.sh` opens a
    second override-redirect window over the animating one. Setup
    assertion: the fixture reports through the agent that it received
    the occlusion, with the count printed. Then presents over 5 s are
    0. Red today: the display rate. Accepting direction: the cover is
    removed, presents resume, and the first frame is a full present.
    Timers still fire while covered (the 120 ms leg, covered).
  - If T92.3 found Xephyr does not deliver the notification, the leg
    is `fixed-unshown` and a unit test of the pacing decision is the
    only showing. Minimised windows and Wayland close `fixed-unshown`.
- R-g-desk-7 (plausible). Arm first: a 1 kHz synthetic pointer over a
  Slider for 1 s, presents counted. Fix only if they exceed the display
  rate plus one. Kill: an isolated click's latency in `app.perf` rises.
- R-g-desk-10: the expose workaround forces a whole-window present on
  every move and focus event, on every platform. Show: presents
  counted across ten synthetic moves. Fix: only where it is needed.
- Depends: T92.35.
- **Built 2026-11-21.** `docs/results-frame-cost.md` ("Covered", "A
  pointer moving over nothing", "A drag at 1 kHz") owns the figures.
  - R-g-desk-6 `fixed` on X11 (live, Xephyr). A minimised X11 window
    and Wayland, which report nothing, were recorded `fixed-unshown`
    here, and nothing in the code acts on either: they are `open` since
    M94/T94.22 (R-h-platform-4, D5), with Windows, which winit 0.30 does
    not tell of an occlusion either.
    `pacing::Asked` and `present_needed` carry `visible`; covered, a
    moving frame waits for its deadline only and nothing presents.
    `present-rate`'s software leg: 293 presents in 5 s covered before, 0
    after (occlusions 1, asserted), 58.9 a second uncovered and the first
    present the whole surface. `idle-count` runs its 120 ms timer phase
    covered too. `scripts/live/xcover.py` is the cover.
  - R-g-desk-10 `fixed` on X11; the platforms where the saving is larger
    are not on this machine. The force is kept for `CursorEntered` and
    `Focused`, on X11 only. **The show needed synthetic events**: winit
    reports `Moved` only for a synthetic ConfigureNotify, which no window
    manager sends on Xephyr, so `motion-present` sends ten, as a window
    manager does: 10 presents before, 0 after.
  - R-g-desk-7 was plausible and is **confirmed and `fixed`**: a 1 kHz
    drag presented 844 to 956 times a second against a bound of 61;
    `pacing::input_wait` paces a pointer's frames by the last present,
    and it reads 60. The kill (an isolated click's latency) did not fire
    in two interleaved rounds a side, loaded.
  - **Found on the way: R-g-close-66.** `present-rate`'s GPU leg fails at
    this task's parent (216.5 presents a second on llvmpipe, bound 75):
    T92.56 gives a vsynced backend with no refresh rate no wait, and
    Xephyr sends no vblank.

**T92.68 — the window loop's own costs** (R-g-desk-11, R-g-desk-13).
- The per-frame allocation is in the window's event-loop callback,
  which no headless test enters. So the arm drives a `Session` through
  the calls the window makes after each frame (title, cursor, next
  deadline, requests) for 100 still frames and asserts zero
  allocations. Red today: at least one a frame, from the title,
  printed. Injection after the fix: restore the owned copy.
- Diagnostics go through a hook on `Program`, not straight to stderr.
- The clipboard: opened on first use, not at start-up. Show: thread
  count of `examples/minimal` before first use, one fewer. A read from
  an owner that never answers blocks the loop for about 4 s today;
  show it with `app.perf`, then answer through the request path.
- **Built 2026-11-21.** `docs/results-allocation.md` ("What a window
  asks after each frame") and `docs/results-frame-cost.md` ("The
  clipboard") own the figures.
  - R-g-desk-13 `fixed`. The arm is `tests/alloc_gate.rs`'s
    `session_after_frame`: 100 still frames through the calls the window
    makes after each read **200** allocations (two a frame: the title's
    copy and `caught`'s fallback string, built on every call), 0 with
    `Session::title` a `Cow<'static, str>` and the window comparing in
    place; the owned copy restored reads 100. Diagnostics go through
    `Program::on_diagnostic` (stderr by default, on `Config::diagnostic`),
    shown by `tests/diagnostic_hook.rs` in a child with no display; one
    line each in `surface.rs`, `gpu.rs` and `tray.rs` still prints
    directly.
  - R-g-desk-11, its start-up half `fixed`: the clipboard opens on first
    use, and `examples/minimal` runs 1 thread where it ran 2. **The read
    half is `open`**: shown, not fixed. A CLIPBOARD owner that never
    answers blocks the loop on Ctrl+V for 24.01 s (the next agent reply);
    `app.perf` cannot show it, because the read is in the key handler and
    no frame contains it, so the plan's "show it with `app.perf`" does
    not hold. The worker read answered through the request path, with a
    paste delivered by a loop wake, is not built.

**Close group 7: T92.64, T92.65, T92.67, T92.68.**

**T92.69 — text widgets that redo their work** (R-g-widgets-1,
R-g-widgets-2, R-g-widgets-3, R-g-text-10).
- Arm (a), seven widgets with no memo: `benches --bin bindings` rows
  for a five-item tab strip and for chart axes, layout unchanged, with
  a counting measurer asserting zero calls on the second layout. Red
  today: one per label.
- Arm (b), the document: `benches --bin markdown -- 64` gains an
  unchanged-layout row and a paint row inside a 600 px `ScrollView`
  that prints painted spans against visible spans. That count is the
  primary quantity: machine load cannot move it. K87's figures are for
  an append and are guards here, not a baseline.
- Kill for culling off-surface spans: damaged pixels per scroll step of
  the 64 KB document, by `tests/cull_damage.rs`'s method, exceed the
  unculled figure. A changing command count makes the retention answer
  `Damage::All`, which is why K85c decided container culling against.
  Then culling is not shipped and those rows close as `measured`.
- **Built 2026-11-21.** `docs/results-text.md` ("M92/T92.69") owns the
  figures.
  - **R-g-widgets-1, fixed.** The seven widgets measured 5 to 45 times
    over five still frames and measure 0 (`tests/text_memo.rs`, which the
    plan's counting measurer is): the core's `text::FoldedKey` asks
    whether a `text::Fold` of what the labels depend on, under the
    `MeasureKey` they are measured at, moved, and the widths stay in the
    widget. Arm (a)'s two `--bin bindings` rows are in the results doc.
  - **R-g-widgets-2, fixed.** `RichText` counts its edits, folds only when
    they, the size, the scale or the generation moved, and keeps the last
    kept layout's placements under them and the inner width.
  - **R-g-widgets-3 and R-g-text-10: `measured`, K92.69 fired.** The
    paint row reads 10,086 text commands against 224 visible; a cull
    painted 224, and under `cull_damage.rs`'s method 5 of 10 scroll steps
    damaged 2,304 px more than without it. The cull is not shipped;
    `cull_damage.rs` holds the document to one command count.
  - **R-g-close-22: `measured`.** A miss costs a re-measure of such a
    run, never a still frame; no miss memo.
- Depends: T92.15's outcome, for the memo's shape.

**T92.70 — a large document's bookkeeping** (R-g-text-9, R-g-widgets-10,
R-g-mem-10, R-g-text-6).
- The overflow is a correctness fix. Show: a 70,000-line document; the
  last cluster's line reads 4,463 or 4,464 today. Fix under T92.36's
  rule: the line index widens where the storage is heap-backed and
  saturates, counted, on the inline tier. `just firmware-delta` is the
  stop.
- The duplicate cluster buffer. Arm: live bytes around a 1 MB Latin
  layout, and `size_of` of an inline text area against a text input in
  the embedded size test. Kill: default.
- **Built 2026-11-21.** `docs/results-text.md` ("M92/T92.70") and
  `docs/results-frame-cost.md` ("A marked list's rows") own the figures.
  - **R-g-text-6, R-g-mem-10: fixed.** The last of 70,000 lines read
    4,464 and reads 70,000, the area's caret with it; `BakedFace`
    panicked in debug and saturates. The index is `cx::LineIx`, a `u32`
    with the core's `alloc` and a saturating `u16` without; an inline
    store refuses clusters long before the saturation, which is the count
    T92.36's rule asks for. `Cluster` is 16 B on the heap tier, 12 B on
    the leaf.
  - **R-g-text-9, R-g-widgets-10: fixed.** The reline's buffer is
    `TextBuffer::Scratch`, freed after use and zero-sized inline: a mixed
    document under `Complex` held 2.39 cluster sizes per byte and holds
    1.23, and an inline text area is 776 B smaller. The "keep only line
    starts" redesign the finding also names is not built: it is the
    keystroke-reshape decision's, not this task's.
  - **R-g-frame-7's open half: fixed.** `List::mark_row(k)`: one row of
    10,000 changed and named lays out 1 row (10,000 with none named); a
    named row that grows lays out the rows below it, whose offer moved.
  - **Found: R-g-close-67** (the measurer keeps fontdue's layout of the
    last text, 184 MB after 880 KB), filed, not fixed.

**T92.71 — caches with a knob** (R-g-text-7, R-g-mem-9, R-g-robust-6).
Under T92.36's rule: the limit is the consumer's, on the store or on
`Program`.
- The glyph cache. Show: 5,000 distinct CJK glyphs at 32 px, rendered
  twice; `resets` rises every frame and the warm frame rasterises
  again. Fix: a settable capacity, and band-side fallbacks counted in
  the stats. The reset-everything policy is a recorded decision and
  stays unless the arm shows eviction by frame is cheaper.
- Animated images. Show: a 120-frame 480x270 GIF holds 62,208,000 B.
  Fix: decode on demand into at most two retained frames. Kill: the
  default (rule 2), on a playback row the arm adds.
- The decode limit. Show: an 8192x8192 solid PNG under the counting
  allocator; peak bytes printed beside the documented 256 MiB. Fix:
  the limit is an argument, and it bounds the peak, not only the
  output.
- **Built 2026-11-21.** `docs/results-text.md` ("M92/T92.71") and
  `docs/results-images.md` ("M92/T92.71") own the figures.
  - **R-g-text-7: fixed.** `Canvas::set_glyph_capacity` (a window's
    canvas through `Program::renderer_with`) and
    `CacheStats::fallbacks`, the bands' glyphs drawn from the painter.
    The default cache over a 4,606-glyph frame: the warm frame rasterises
    4,606 again and its bands fall back 3,586 times, counted now; given
    room, 0. The reset policy stays.
  - **R-g-robust-6: fixed.** Both decoders take the limit (D4: no
    constant remains) and it bounds the peak: the 8192 × 8192 PNG peaked
    at 448 MiB and peaks at 256 MiB plus the decoder's 413 KB; a GIF whose
    frames fit but whose peak did not is refused.
  - **R-g-mem-9: `decided-against`, K92.71 fired** on `--bin
    gif_playback`'s playback row: decoding on demand costs at least
    170 µs a 480 × 270 frame against 6.5 ns from the frames decoded whole
    (62,208,000 B). Not built; the limit now bounds what the whole decode
    may hold.

**T92.72 — widget odds** (R-g-widgets-6, R-g-widgets-9, R-g-widgets-12,
R-g-widgets-13).
- R-g-widgets-6: pickers allocate in paint. Show: an `alloc_gate.rs`
  arm with a `DatePicker` open and the pointer crossing cells; at least
  30 allocations a frame against 0. Fix: format into stack buffers. The
  64-name file table moves to the file kind only: `size_of` printed.
- R-g-widgets-9: a toast countdown runs at display rate. Show: frames
  until a 3,000 ms toast hides, stepping 16.67 ms: about 180. Fix: the
  toast reports its remaining time, and the deadline wake uses it: 1.
- R-g-widgets-12: three dropdown lists with duplicated keyboard code
  that allocates. Fix: one row-list core. Show: the three widget drives
  byte-identical before and after, and an allocation arm on the
  keyboard step at 0.
- R-g-widgets-13: a tick drawn as thirteen rects. Fix: two lines with
  round caps. Kill: the firmware has no line rasteriser worth its
  bytes (`just firmware-delta` over K4); then `decided-against`.
- **Built 2026-11-21.** `docs/results-frame-cost.md` ("Widget odds")
  owns the figures.
  - **R-g-widgets-6: fixed.** An open `DatePicker` allocated 33 times a
    frame and allocates 0; the file table was already the file kind's
    (T92.92). The pickers still allocate in `text()`, which answers a
    `String`, so they stay behind `alloc` (T92.44's row).
  - **R-g-widgets-9: fixed.** `Toast::remaining_ms`: 180 wakes to count
    three seconds down become 1. The showcase uses it.
  - **R-g-widgets-12: fixed in part.** One stepping rule, `step_rows`,
    for the three dropdowns; a keyboard step allocates 0 (80 over forty
    steps before). Their layout, paint and hit tests stay three.
  - **R-g-widgets-13: fixed; the kill did not fire.** Two strokes; the
    firmware's `.text` fell (the figures are in the results doc).
  - **R-g-close-64: fixed.** The bindings run again when the hook
    answers `true`; a hook's write is bound in the same update.
  - **R-g-api-3: fixed for `Slider`.** `Slider<S>` with
    `on_change: Option<fn(&mut S, &EventCtx)>` (T92.99's shape; not a
    `W1014` control, since an unwired slider still moves), run through
    `Node::take_action` with the value, which `slider::changed_to` reads.
    `S` defaults to `()`, which every tree's handlers accept, so the
    placements did not move; a slider wired to state `S` is `Slider<S>`.
    **`std` only**: the route is `std`'s, so on the `alloc` and leaf
    tiers the field does not exist and an application reads `value()`.
    `RangeSlider`, `Strip`, `Chooser`, `Picker` and `TextInput` keep
    their polling and stay open under R-g-api-3. Building it found
    **R-g-close-68**: an arrow key consumed by the focused node never
    reached `take_action`, now fixed.
  - **R-g-close-42: fixed.** A pill's shadow row blended a column twice
    in both canvases; the second run now starts where the first ends.
    `tests/simd_shadow.rs`'s pill case read 84 bytes off its per-pixel
    reference, scalar and SIMD, and reads 0; the device's parity stays 0.
  - **Filed by the coordinator: R-g-close-69, fixed.** With the decode
    limit the caller's, the GIF compositor's pixel offsets were `u32`
    and wrapped past 2³⁰ pixels; they are `usize` now and an image whose
    bytes do not fit a `usize` is refused (`docs/results-images.md`).

**Close group 8: T92.69 to T92.72.**

### Phase G — the GPU backend

Costs are measured on the reference GPU. A CPU rasteriser's figure is
recorded and not judged (K83a's ruling; its record says llvmpipe).

**T92.80 — device loss** (R-g-gpu-2). No handling, and no run-time path
back to the software canvas.
- wgpu 30 can force a loss on any adapter: destroying the device fires
  the lost callback. The callback must be `Send`, and the context is
  shared by `Rc` and serves every window, so the callback only sets a
  flag, and a loss moves all windows.
- Show: a debug-only hook, as the drop-first hook is, destroys the
  device after n presents. Headless, in `fulgurite-wgpu`: drawing and
  presenting return an error and do not panic (red today; record which
  failure it is). Live, under lavapipe with `examples/two-windows`:
  after the loss both windows' next frame is non-blank and `app.perf`
  names the software backend.
- Without the `software` feature (T92.22), `run` returns the error.
- Depends: T92.22, T92.54.
- **Built 2026-11-21, on lavapipe only** (the reference GPU's driver was
  not loaded). R-g-gpu-2 `fixed`; R-g-close-34 was already fixed by
  T92.54 (`examples/minimal` with no display exits 1 with "the platform
  refused the event loop", re-run here). `docs/results-gpu.md` §6 ("A
  lost device moves every window") owns the figures.
  - The hooks: the context installs the device-lost callback and the
    uncaptured-error handler, each setting one flag (`Gpu::lost`,
    `GpuContext::lost`). The switch is `FULGURITE_GPU_LOSE_AFTER=n` in a
    debug build, or `Gpu::lose_after`: `destroy` after n presents of any
    surface on the context.
  - **Drawing does not return an error, and the plan said it would.**
    120 call sites draw, the window's through the core's
    `Renderer::render_scene`, which returns nothing. A lost device draws
    nothing instead, a readback answers no pixels, and `present` answers
    `Result<bool, DeviceLost>` (D4).
  - Red (only the switch added): draw and present answered `true`, and
    the readback panicked in wgpu's default handler ("In
    Buffer::map_async / Buffer with 'readback' label is invalid"). Green
    (`tests/device_lost.rs`): `Err(DeviceLost { reason: "Destroyed" })`,
    0 bytes, no panic. Injection, the callback not installed: "the lost
    callback set nothing".
  - **`destroy` does not run the callback**: wgpu runs it from the next
    maintenance. A loss the driver reports runs it inside the failing
    call, so the frame path polls nothing, and the switch polls for itself.
  - The window: a required `Backend::lost`, asked after each present.
    Every window whose backend answers it moves to the software canvas,
    images first (`Win::move_off_lost_device`), and every window opened
    later starts there. Rule 4: `fixtures/text-paint`'s wrapper, red by
    name when it answers `false` for itself.
  - Live (`just device-lost`, in `just live`, on `:73` under lavapipe):
    `examples/two-windows`, two surfaces on one context, the switch at 40
    presents. It fired after 34 clicks. Both windows then read
    `software (softbuffer)` in `app.presents`, the idle detail included.
    Each is 12-20% inked with its own `#swatch` colour, and a click
    changes 91 px. With the window's check removed (injection): 0 windows
    moved, both still on the GPU, and the click changed 0 px.
  - A GPU-only debug showcase (no `software`), the switch at 2: exit 1,
    "the GPU device under the window was lost (...), and this binary was
    built without the `software` feature".
  - Not shown on the reference GPU, and not with a real driver reset.
    **Shown on the RTX 4070 on 2026-11-27** (`DISPLAY=:73 just
    device-lost`): the same outcome, the switch at 34 clicks and both
    windows moved and drawn. Still not a real driver reset.

**T92.81 — the consumer's device and settings** (R-g-gpu-3, R-g-gpu-5,
R-g-gpu-12).
- Fix: an options value on `Program` for backends, power preference,
  memory hints, present mode and frame latency, and constructors that
  build `Gpu` on a caller's device and draw into a caller's texture
  view. Latency 1 becomes the default (D4).
- Show: an example that owns a device and draws a display list into
  its own texture, checked by reading the texture back. Red today: no
  constructor. Rule 4 does not apply: these are values, not a trait.
- Measure, by `docs/results-gpu.md` §5's method: idle RSS under three
  separate one-line changes (memory hints, one backend, low power). A
  default changes only if it saves memory with the frame arm unmoved.
- **Built 2026-11-21, on lavapipe only** (the reference GPU's driver was
  not loaded). R-g-gpu-3, R-g-gpu-5 and R-g-gpu-12 `fixed`.
  `docs/results-gpu.md` §5 ("The program's device and surface options")
  owns the figures.
  - `Program::gpu` takes the shell's `GpuOptions`: APIs, power, memory
    hints, present mode and frame latency, in the shell's own names (the
    shell names no wgpu). It reaches the GPU constructors in
    `BackendTarget::gpu`. The device options are read when a context is
    made, and the present options per surface.
  - **The latency is 1 by default** (D4). Live, in `just device-lost`'s
    setup: both surfaces read `AutoVsync, latency 1` in their backend
    lines. With the option not applied (injection), `latency 2`, wgpu's,
    which is the parent's.
  - The caller's device: `GpuContext::from_device`, `Gpu::on_context` and
    `Gpu::blit_to`. It installs no lost callback on a caller's device,
    because that slot is the caller's. The Show is a test, not an example
    (`tests/own_device.rs`), so `just gpu` runs it. Red: it did not
    compile at the parent (no such constructor). Green: 1,024 red and
    1,600 blue px in the caller's texture, and 0 px differ from the
    renderer's readback. With `blit_to` drawing nothing (injection),
    0 red px.
  - `the_options_choose_the_graphics_api`: Vulkan alone gives a Vulkan
    adapter and GLES alone a GL one. GLES finds none in a Vulkan-only
    build. With the set ignored (injection), "asked for GpuApis(2) alone
    and got ... (Vulkan, Cpu)".
  - Measured, lavapipe's figures and none of the reference GPU's: idle
    RSS 198.2 MB, memory hints 198.0, low power 198.0, Vulkan alone
    166.9. **No default changed**: two of the changes are inside the
    spread, and the third is a platform choice. The frame arm was not
    read, since nothing moved. RSS and committed VRAM on the reference
    GPU were owed.
  - **On the RTX 4070 (2026-11-27)**, the same method on a private
    Xephyr display: idle RSS 187.2 MB with the defaults, 187.4 with
    `MemoryUsage`, 164.3 with Vulkan alone, 187.3 with low power; and
    committed VRAM **203 MiB, 23 MiB with `MemoryUsage`**, 200 and 203.
    The frame does not move with the hint (`gpu_costs hints`: a 1080p
    text page and full-screen glass, every pair's spreads overlapping).
    So `MemoryUsage` meets this task's rule for a default change; **the
    change was not made** in the measuring pass. **Made 2026-11-28**:
    `GpuOptions::DEFAULT` takes `MemoryUsage`, and the default reads
    23 MiB of VRAM against the parent's 203 with the frame unmoved.
    `docs/results-gpu.md`, "The program's device and surface options", owns the
    figures.
  - **R-g-close-80**, found by the same run: `own_device.rs`'s GLES case
    fails on the RTX 4070, because wgpu 30 opens no device on NVIDIA's GL
    (it asks a 3.3 context, and its own indirect-validation compute
    pipeline then fails). `just gpu` is red on the reference machine.
    **Settled 2026-11-28 as a known limit, the gate fixed**: wgpu-hal 30
    asks every EGL for a 3.3 core context and NVIDIA's gives exactly that
    (GLSL 330, no storage buffers). With wgpu's indirect-call validation
    off the device opens and the shapes shader then loses it, so that
    flag is no fix, and the test now draws as well as names (the
    injection: 0 of 64 red px, by name). `just gpu` runs the GL-alone case
    under Mesa's EGL where NVIDIA's is installed. A real fix is a patched
    or upgraded wgpu-hal, an owner's decision. `docs/results-gpu.md`,
    "NVIDIA's GL is a known limit", owns it.
  - Not done: R-g-gpu-3's last clause, the window's shared context handed
    to a `BackendFactory`. The verifier recorded that as a decided design
    (`docs/plan-windows.md`, M13).
  - **R-g-close-70**, found by the measurement: under `Prefer::Auto` on
    this machine, a window that refuses llvmpipe and draws in software
    holds 136.4 MB. With `FULGURITE_BACKEND=software` it holds 19.1 MB.

**T92.82 — GPU costs** (R-g-gpu-4, R-g-gpu-8, R-g-gpu-9, R-g-gpu-10,
R-g-gpu-13). Ceiling first; rule 2's default kill on each.
- Atlas churn: a label beside an animating path for 60 frames; atlas
  resets printed (0 on an idle frame). Fix: path masks get their own
  atlas.
- Glass scratch: only the capture-sized scratch remains of this
  finding. Clipping the blur to damage was decided against on
  measurement (M50/T50.9) and is not reopened. Show: scratch bytes
  after one small panel on a 4K target.
- Adaptive tint: the glass bench with and without it; `glass_parity`
  unchanged.
- Two submissions a frame, and the 96 B instance: profile first.
- **Built 2026-11-21, on lavapipe only** (the reference GPU's driver was
  not loaded): the atlas half and R-g-close-61. The other rows follow
  below.
  - R-g-gpu-4 `fixed` in structure; its frame time is owed on the
    reference GPU. The arm is `tests/atlas_churn.rs`: a label and an
    image beside a moving 300×200 wave, 60 frames. These are counts, so
    lavapipe's figures stand. Red: 8 resets, 192 glyph rasterisations and
    8 image uploads (131,072 B). Green: 0 of each, and 8 path-atlas
    resets. With the path overflow resetting the others too (injection):
    192 and 8 again.
  - The fix is the plan's: path masks get their own R8 atlas (binding 6,
    `KIND_PATH`), made on the first path. Each atlas is reset alone, which
    is the finding's "at minimum" as well. This is K82d's fallback, built
    for another reason (`docs/plan-paint-vocabulary.md`).
  - The kill: the frame arm (K3's `fulgurite-frame`) links no wgpu, so it
    cannot move. A reset frame's GPU time is a reference-GPU figure and
    was not taken.
  - **R-g-close-61 `fixed`, and the cause was ours.** A debug build's
    `InstanceFlags::DEBUG` makes naga write an OpSource instruction naming WGSL (10), and
    the emulator's translator crashed on it. The GPU crate leaves the
    flag out on Android. Red (`MOBILE_GPU=vulkan`, the flag kept): the
    emulator segfaulted and its log named "Invalid source language" 2
    times. Green: 0 times, no crash, and **the GPU renderer drew on
    Android**: SwiftShader's Vulkan, the first frame, a tap's 6 frames
    at 54,214 px, typing and the lifecycle. T92.55's "the GPU renderer
    has not drawn a frame on Android here" is no longer true.
    `examples/mobile` gains `gpu-vulkan`. `gpu` stays GLES alone because
    of R-g-close-71: in 2 of 3 runs a tap after the HOME round trip did
    not count.
  - **R-g-gpu-8 stays `open`.** The arm, on lavapipe (bytes, so it is the
    structure's): one 240×60 FROSTED panel on a 3840×2160 headless target
    leaves 66,355,200 B of scratch, two whole targets, where the panel's
    own pixels are 115,200 B before the blur's reach.
    `glass_parity.rs`'s `the_blur_scratch_is_made_on_the_first_glass_command`
    already pins "two surface-sized targets". The fix was not built. A
    capture-sized scratch needs each pass mapped to it: every pass shares
    one `globals.viewport` and samples its source at `q / viewport`. So
    the writes need a viewport offset, and each panel's source needs its
    own origin and size, a dynamic-offset uniform in group 1 per panel.
    `glass_parity` must then hold every material unchanged. It is owed,
    with its VRAM figure on the reference GPU.
  - **R-g-gpu-9, R-g-gpu-10 and R-g-gpu-13 stay `open`**: each arm is
    GPU time. Those are the glass bench with `adapt` 190 against 0, a
    profile of the two submissions and the blit, and a profile of the
    96 B instance. Lavapipe's timings are not recorded (§1's rule and
    K83a's ruling), and the reference GPU's driver was not loaded. No fix
    was built ahead of its arm (rule 1). The structure is known by
    reading: a presented frame is two `queue.submit`s, `draw`'s and
    `present`'s blit, and 36 extra backdrop taps a fragment with `adapt`
    set.
  - **The arms were taken on the RTX 4070 on 2026-11-27**
    (`crates/fulgurite-wgpu/examples/gpu_costs.rs`, eight interleaved
    runs a side, load 0.4 to 0.6; `docs/results-gpu.md`, "The GPU-time arms on
    the reference GPU", owns the figures). **Each cost is outside its
    arm's spread, so by rule 1 each fix is justified; none was built**,
    and all three stay `open` with their arms taken:
    - R-g-gpu-9: `adapt` 190 is +0.17 to +0.18 ms (+28%) of a
      full-screen 1080p LIQUID frame; +0.01 ms (9 to 10%) on a 400×200
      panel at 720p.
      **Built 2026-11-28**: the mean is taken once per panel, in the
      vertex stage; the full-screen cost +0.006 to +0.009 ms, inside the
      spread, and `glass_parity` B1 unchanged (0 px over 8).
    - R-g-gpu-10: the second submission is +0.012 ms of a 0.044 ms
      small-damage 1080p frame (+27%); the blit with it +0.023, and four
      of them (the arm's injection) +0.092.
      **Built 2026-11-28**: the draw's encoder is left pending and the
      blit, `blit_to` or readback records into it, one submission a
      frame (`tests/submissions.rs`, a count); −0.006 ms (−8%) of a draw
      and its blit, outside the spread in four sessions of six.
    - R-g-gpu-13: a 64 B instance saves at most 0.038 to 0.040 ms of a
      1.1 ms 1080p text page (3.5%); **placing glyphs is 0.85 ms** of
      that frame's 1.02 ms CPU half, against 0.167 ms to walk and upload
      the same count of instances as rects. The finding's second clause,
      the placed-glyph cache, is the larger cost by twenty times.
      **Design note, 2026-11-28, before the build.** The arm splits the
      0.854 ms once more: the painter's `place` for the page's 180 runs
      alone is **0.560 ms**, so the per-glyph walk (`pen_of`, the
      atlas's key lookup, the quad) is the other ~0.29. Two caches were
      weighed:
      - **Placements per run** (the finding's): keyed on the run's
        content, size, weight, line pitch, alignment and wrap width,
        valid while the painter's generation stands (`TextPaint`'s
        contract names exactly this use). It saves at most the 0.56 ms,
        and it is exact: the walk runs unchanged on the same
        placements, so no pixel can move.
      - **Finished quads per run**, the walk included: at most ~0.85,
        but a quad's column comes from `pen_of(rect.x + g.x)`, which
        rounds half away from zero, so a run moved by a whole pixel
        across zero lands differently; the cache would need the rect's
        fractional origin in its key, the atlas's epoch for its uv, and
        a re-clip per glyph anyway. More state for at most another
        0.29 ms.
      Built: the placement cache, bounded (entries a frame did not use
      are dropped once it holds more than a cap), cleared with the
      glyph atlas whenever the painter or its generation changes. Its
      kill rule is rule 2's default on the arm above ("as text", draw
      to the submit, eight interleaved runs): outside the spread, or it
      is reverted. The 64 B instance stays `measured` (3.4% of the
      frame, inside the frame's own spread in one session of four).
      **Built 2026-11-28**: the CPU half 0.98 to 1.02 ms with every run
      placed against 0.44 to 0.46 kept (−55%), outside the spread in four
      sessions of four; `tests/run_cache.rs` holds the count and the
      pixels. With the frame halved the 64 B instance's 0.039 ms is 6.9%
      of it, outside its spread now; measured, not built
      (`docs/results-gpu.md`, "Placed runs, kept").
    - R-g-gpu-4's reset frame: 0.258 ms against a moving frame's 0.195
      (R-g-gpu-4 stays `fixed`).

**T92.26 — a window without fontdue** (R-g-gpu-11).
- Fix: the shell's `truetype` is split by T92.16 into its session half
  and its fontdue half (it also gates the session and backend modules
  today); the window crate's use of the fontdue half becomes a feature,
  on by default, so a custom backend built on T92.16's seam
  links no fontdue. The shipped `Gpu` backend still needs it.
- Show: a fixture backend that paints text from a baked face, in a
  graph where `cargo tree` lists no fontdue. Red today.
- Fallback: if T92.16 closed `decided-against`, so does this row, with
  the same measurement.
- Depends: T92.16, T92.22.
- **Built 2026-11-21.** R-g-gpu-11's font-library half `fixed`. The
  softbuffer half was already fixed at `df2c2ae5`.
  - The window crate takes the shell with `session` alone, and its new
    `fonts` feature (default-on) is the shell's fontdue stack. A program
    lends its own fonts object with `Program::fonts_with` (the shell's
    `fonts::FontLender`). The window lends through `fonts::lend_with` at
    launch, per window and after a hot swap, and the shot through
    `fonts::fonts_for`. So the shot names no `FontStack` and no
    `FontMetrics` now (T92.16's note). The windowless agent screen draws
    with the slot's lent object.
  - **Not "a fixture backend", and the plan's wording was looser than the
    seam.** No new backend was needed: the software backend draws with
    the painter of whatever object was lent (T92.16). `fixtures/
    baked-window` is the window crate without `fonts`, and a program
    lending `fixtures/text-paint`'s `BakedFonts` over the embedded baked
    face.
  - Gate: `scripts/check_backend_sets.sh` (`just static`, so `just ci`).
    Rows 26 and 27 count fontdue, ttf-parser and rustybuzz: the window
    without `fonts` reads 0 / bound 0, and `baked-window` 0 / bound 0.
    Row 28, the default window, reads 2 (above 0), the positive control.
    Red: before T92.26 the window named the shell's `fonts`
    unconditionally. That is the plant
    `backend-sets-window-names-fonts`, which reads "2 fontlib crates in
    baked-window [], bound 0: fontdue ttf-parser".
  - Show (`fixtures/baked-window/tests/shot.rs`): the window's own shot
    (`FULGURITE_SHOT`) is the baked face's frame, with 0 bytes differing,
    against 3,015 for the block stand-in's. With the window ignoring the
    program's lender (injection, `fonts_for` answering `None`), 3,015
    differ and it is red by name.
  - Found on the way: `examples/minimal` and `examples/mobile` took the
    window crate without its defaults and drew with fontdue only through
    the dependency line T92.26 narrowed. They lost every face, 0 fontdue
    in their graphs, which no test caught. Both name `fonts` on that line
    now, so the consumer rows stay like for like. So does
    `benches-competitive`'s lean arm.
  - The shipped `Gpu` backend still draws through a fontdue stack only
    because the window lends one. The GPU crate's own graph holds none
    (T92.16).

**Close group 9: Phase G.**

### Phase H — the consumer's API

**T92.90 — a row bind reaches application state** (R-g-api-1). The S2 in
the API. A repeater's bind is `fn(&mut T, usize)`, so the showcase
itself uses a thread-local, which the `alloc` tier does not have and two
windows of one program share.
- Design first. A bind runs inside layout, which has no state
  argument; `LayoutCx` is concrete by a recorded decision; an unsplit
  application's state contains the tree, so a shared reference cannot
  exist while the tree is laid out. Candidates: a split borrow for
  split applications; an erased reference on `LayoutCx`; a bind pass
  before layout. The design says what an unsplit application, a
  hand-built `LayoutCx` (about a hundred construction sites, the
  firmware fixtures among them) and the audit's probe get.
- This is `docs/events-decision.md` rule 2's territory: a bind cannot
  capture, and state passed as an argument keeps hot reload's
  re-supply.
- Show: the showcase's sidebar without its thread-local; and two hosts
  of one program in one thread whose lists differ, where host A's bind
  is forced to run again after host B wrote (a clean repeater under
  `Boundaries` may not re-bind, which would make the test green today
  by accident, so the re-bind is asserted).
- Kill: T29.5's arm
  (`a_repeater_whose_bind_writes_text_allocates_nothing`) reads the
  state it is handed and stays at zero, and its `format!` injection
  still fires; `just grid`'s click and scroll rows inside the parent's
  spread; the `alloc` tier builds the two-host test without std;
  `just stack` and K4.
- Depends: T92.34's outcome.
- **Built 2026-11-19. No kill fired.** `docs/events-decision.md` ("A
  row bind is lent the state") has the design.
  - **The design is an erased reference on `LayoutCx`, lent by a split
    borrow.** The bind is `fn(&mut T, usize, &S)` on a `Repeat<T, S>`.
    `App::layout_parts` answers with the tree beside the state (the
    derive writes it for a `#[state]` application), the driver and the
    shadow oracle put it on the context, and the repeater finds it by
    type. `Select` and `DataGrid` gained the same parameter, apart from
    the handler state they already named.
  - **An unsplit application** has nothing to lend and uses
    `Repeat<T, ()>`; `()` is always lent. **A hand-built `LayoutCx`**
    lends with `with_state`, and its hundred-odd sites did not change:
    they lay out `()` repeaters or none.
  - **A pass lent no `S` binds nothing** where every slot still holds
    the row the last lent pass bound, and panics, naming both types,
    where one does not. **The audit's probe** turned out not to reach a
    repeater at all (it probes leaves, and a repeater is a container),
    so that rule is for any caller that lays out between frames.
  - **`App::layout_parts` is provided, not required.** The stronger
    form was weighed: a hand-written split application that omits it
    fails its first frame by name, so the omission is not silent, and
    there are 79 hand-written impls.
  - **The Show.** Two hosts of one program in one thread read
    `["row cy", "row di"]` in host A, host B's data, while the data
    path was a global, and `["row ada", "row bo"]` now, with A's
    re-bind asserted. The showcase's sidebar has no thread-local.
    Injections: the driver lending nothing (two tests red by the
    refusal's name); the pass that cannot bind consuming a moved
    `generation` (a row 24 px wide where 144 was wanted).
  - **The kill.** The T29.5 arm reads the lent state: 0 allocations a
    frame, and 21 with `format!`. The `alloc` tier:
    `fixtures/embedded/tests/row_state.rs`, in `just thumb`, against
    the `no_std` core. K4: +32 B of `.text` on `firmware_interactive`
    (bound 550). The stack: a cold frame is 1,232 B, +8.
  - **`just grid` was read loaded** (load 13 to 15), and **it has no
    scroll row**. Every median with the change is inside the parent's
    spread on the click rows and on the row that binds
    (`docs/results-damage-precision.md`, M92/T92.90).

**T92.91 — wrapper tables sized to their content** (R-g-trait-1).
Hand-written wrappers pad their const tables to 256 entries.
- A table sized from the child's `NODE_COUNT` inside a generic impl
  needs an unstable feature. The repository recorded this for `Either`
  (`docs/either-reopened.md`) and chose padding.
- First commit: a firmware fixture identical to `firmware` plus one
  `ScrollView<Label>` and one `Card<Label>`, and the same pair in
  `binsize`; record the `.rodata` delta per instantiation. That also
  shows whether the linker keeps the whole padded array.
- Then choose a mechanism that compiles on stable, and name it: (a)
  the wrappers gain an explicit const count, asserted equal to one plus
  the child's, written by the user or by a macro (a break, D4); (b) the
  derive emits the wrapper's table where the wrapper is a field of a
  concrete struct; (c) the bound becomes a crate feature.
- Kill: the measured cost per instantiation is under K4 (§1: 550 B on
  the `size` profile since D15; closes as `measured`). It ships only if the fixture's delta falls to
  within 2x of the entries actually used, printed beside the bound.
- **Built 2026-11-19, with the premise corrected by the fixture.**
  `docs/results-embedded.md` ("Wrapper tables") owns the figures and
  `docs/either-reopened.md` ("Fitted tables") the mechanism.
  - **The fixture as written here reads under K4**: `firmware`'s tree
    with one `ScrollView<Label>` and one `Card<Label>` as fields adds
    136 B of `.rodata` for the pair, on `size`. A wrapper that is a
    field never paid the padding: the derive splices its table into
    its own exact one at compile time and the padded array is not
    emitted. By the kill's first sentence that case is `measured`.
  - **The cost is where a pass reads the wrapper's own tables**: a
    tree's root, and a repeater's or a list's row template. The same
    tree *inside* a `ScrollView` adds **12,600 B** of `.rodata` for a
    table of 15 entries (780 B), and on a `Card` 12,612 B. That is the
    13 KB the review estimated, for the cases that pay it, and it is
    what was fixed. On the host two wrappers as row templates cost
    12,584 B of `.rodata` and 16,552 B of relocated data.
  - **The mechanism is none of (a), (b) or (c), and breaks no API.**
    An array length cannot depend on a type parameter, but which
    constant a generic constant refers to can:
    `fulgurite::widget::Fitted` holds one constant array per length on
    a ladder (every length to 8, then steps of a quarter or less, to
    256), filled from the wrapper's padded slice at compile time, and
    publishes a slice of the smallest that fits. Only that array is
    emitted. All nineteen padded tables publish through it, `Either`'s
    included. (a) and (c) would have put a length in the user's type.
  - **The kill's second sentence holds**: a root `ScrollView` adds
    120 B and a root `Card` 132 B, against the bound of twice the
    entries, 1,560 B. `scripts/wrapper_tables.sh`, in `just firmware`,
    holds it; with `Fitted` handing the padded slices back it reads
    12,600 B and fails. `.text` did not move.
  - **For T92.98:** a generic derive that builds a padded table can
    publish it through `Fitted` and pay its entries, not the padding.
    The wrappers' bounds (256, 64, 8) are compile-time lengths now and
    cost no bytes to raise, up to the ladder's last rung.
  - **Not built:** nothing checks that a *new* wrapper publishes
    through `Fitted`; the firmware gate holds the two it links.
  - **R-g-close-20, in part.** `Requests<N>` is a const generic with no
    default and an erased `AnyRequests` for the hook, and its refusals
    are the fifth count in `deferred::refusals` and `requests_refused`
    in `app.diagnostics`. `InputQueue`'s capacity lost its default of
    64. **Left open: `Host`'s own input queue**, 64 in `HostDriver`. Its
    drops were already counted and published; the capacity needs a
    const parameter threaded through `Host`, `Local`, `Live`, the saver
    and `Program`, as the retention was, and `session.rs` was being
    rewritten for the text seam the same day
    (`docs/results-embedded.md`, "Capacities are the application's").

**T92.92 — options that are data** (R-g-api-4, R-g-widgets-4). Option
widgets take `&'static str` only and truncate at small caps. Under
T92.36's rule.
- Fix (D4, the stronger form): label storage generic over the text
  storage trait, as `Label` and `Button` already are, and capacities as
  const generics with no defaulted alias. A lint alone still truncates.
  Where a fixed array buys an allocator-free tier (the navigation
  strip), overflow is counted and a lint reports it.
- Show: a pick list of 20 options counts 20 (16 today); a file picker
  lists names read at run time (a borrow error today); a tree of 40
  branches counts 40 (32 today).
- Gate: `just firmware-delta` on the tiers that keep fixed arrays.
- **Built 2026-11-19.** `docs/results-embedded.md` ("Capacities are
  the application's", the T92.92 paragraph) owns the figures.
  - **Six widgets, not three.** The Show names the pick list, the file
    picker and the tree; R-g-widgets-4 also names the strip, a grid's
    columns and a chart's series, and all six are under the rule now:
    `Tabs<N, S>`, `PickList<N, S>`, `Tree<N, S>`, `FilePicker<N, S>`,
    `DataGrid<R, D, C, H>` and `BarChart<N>`, each with no default
    capacity. The storage parameter is the `TextStorage` a `Label`
    takes and defaults to `&'static str`, as `Label`'s does.
  - **The Show.** A pick list of 20 counts 20 (16), a tree of 40 counts
    40 (32), a strip of 12 counts 12 (8), a series of 100 counts 100
    (32); a file picker over names read from a directory compiles and
    lists them (E0597 before).
  - **Counted, and the lint is `W1013`.** Every one of them counts what
    it was handed beyond its capacity (`dropped()`), and the agent's
    audit asks each node through `NodeStats`. The plan asked this of
    the tier that keeps an array for want of an allocator; every tier
    keeps the array, so every widget counts. `Host::refusals` does not
    carry a widget's count: it reads the application's deferred tables,
    and a walk of the tree in a build with no agent would be a new
    required `Node` method for a number the widget already answers.
  - **Options reach a chooser by `set_options`**, called by the
    application where it already writes its tree (`after_update`, a
    binding's `with`), and not through the state a `LayoutCx` lends: a
    chooser paints, filters and type-ahead-matches its options outside
    layout, so it has to hold a copy whichever road brought it. A
    dropdown over rows the application binds from its state is still
    `Select`, on T92.90's road.
  - **A getter's lifetime is the widget's.** `label`, `option`,
    `file_at` and `column` answered `&'static str` and answer a borrow
    of the widget now; a caller that kept the answer across a later
    mutable borrow copies it.
  - **Constructors take an iterator of anything that converts into the
    storage**, so an array by value or an iterator of `String`s. A
    `&[&str]` no longer converts by itself (`&&str` is not `Into<&str>`);
    such a caller writes `.iter().copied()`. Twelve call sites did.
  - **The gate.** `just firmware-delta`: no firmware fixture links any
    of the six, 0 B on every tier.
  - **Live.** `just widget-drive` for the twelve changed widgets that
    have an inventory, under `Everything` and `Boundaries`: 45 actions,
    0 failed, each leg. The showcase's file picker holds `String`s.
  - **Not built:** `Pagination`'s nine slots are a window on a page
    count it holds whole, not a capacity, and `CommandList` and
    `MenuBar` already refuse an entry beyond their mask by name.

**T92.93 — horizontal scroll** (R-g-trait-11). `Event::Scroll` carries
only `dy`, and translation drops the horizontal delta.
- Fix (D4): the event gains `dx`; the window crate forwards it. No
  widget has a horizontal axis yet, so nothing consumes it.
- Show: a translation test feeds a horizontal wheel line and asserts a
  non-zero horizontal delta. Red today. `size_of::<Event>()` printed
  beside its 16 B bound; over it is a stop.
- **Built 2026-11-19, with two of its sentences corrected.**
  - **The stop fired on the fix as written, and the fix changed shape.**
    `Scroll { x, y, dy }` is the variant that makes `Event` 16 B, so
    `dx: f32` makes it 20 B and `InputQueue<64>` 1,304 B where it is
    1,048 (measured: `tests/gesture.rs` read 20 against 16). `dx` is a
    `Pan`: sixteenths of a logical pixel in an `i16`, in the padding
    beside the tag, as `Touch`'s id is a `u32`. `size_of::<Event>()` =
    16 B (bound 16), printed by
    `a_scroll_carries_both_axes_in_sixteen_bytes`. One event spans
    ±2,047.9 px; beyond it `Pan::from_px` clamps and the agent's
    `input.scroll` refuses.
  - **"No widget has a horizontal axis yet" is false**, in the plan and
    in the finding's verifier note: `ScrollView::horizontal` is one. It
    scrolled on `dy` and nothing else. It reads `dx` when the gesture
    has one and `dy` when it has not, and a vertical scroller reads
    `dy` only, so a sideways pan passes through a vertical page to the
    strip inside it and is declined at the strip's end
    (`crates/fulgurite/tests/scroll_view.rs`). `Repeat`, the option
    list, the grid and the pull-to-refresh match `{ dy, .. }` and
    decline a wheel with no vertical half, as they did.
  - **The Show.** A horizontal wheel line of 1.0 translated to
    `Scroll { x: 5.0, y: 6.0, dy: 0.0 }`, the 1.0 lost; it carries 20 px
    of `dx` now, a pixel delta's horizontal half goes through the
    logical conversion (9 physical at scale 2 is 4.5), and a diagonal
    pan is one event. With the translation zeroing the delta the test
    reads "the 1.0 is lost".
  - **The agent.** `input.scroll` takes `dx`; the reply carries what
    the event holds.
  - **A defect on the way (R-g-close candidate, fixed here).** A file
    picker's list counted "at least one row" from any wheel, so a wheel
    with `dy` 0, which is what a horizontal wheel line translated to
    before this task as well, scrolled it up a row and consumed the
    event. It declines one now
    (`crates/fulgurite-shell/tests/picker_b16.rs`).
  - **Not built:** `Event` is not `#[non_exhaustive]` (the finding's
    last clause). Under D4 a later variant is a free break, so the
    attribute buys nothing here, and the plan's Fix does not ask for it.

**T92.98 — the derive accepts generic structs** (R-g-api-2). A
feature, not a signature break.
- Scope: type parameters that reach only handler state. A prototype
  first.
- A generic derive cannot have an exactly sized table on stable, so it
  pays T92.91's padding unless T92.91's mechanism covers it. Its
  `.rodata` is measured by T92.91's fixture.
- Show: the pinned trybuild refusal (`fail_generic.stderr`) turns into
  a passing case.
- Kill: the padding per generic instantiation exceeds K4 and T92.91
  found no mechanism. Then `decided-against`, with the number.
- Depends: T92.91.
- **Built 2026-11-19. The kill did not fire.**
  `docs/results-embedded.md` ("Wrapper tables", the T92.98 paragraph)
  owns the figures.
  - **A struct takes type and const parameters**, and the derive
    bounds each field's type `Widget` on its impls, so a parameter may
    be the handler state (`Row<S> { check: CheckBox<S> }`, the finding's
    case), a capacity, or a child itself (`Panel<W> { body: W }`). The
    scope written above was the state alone; nothing in the lowering
    distinguishes the three.
  - **The tables are T92.91's**: built in arrays of 256 inside a hidden
    padded type, published fitted. A concrete struct keeps its exact
    arrays and its item-level assertions; a generic one makes the same
    assertions inside the constant, per instantiation.
  - **The Show.** `fail_generic.rs` is `pass_generic.rs`: one `Row<S>`
    under two state types, three nodes each, a handler reached through
    it, and its kept state across a save and a restore. The assembly is
    `crates/fulgurite-shell/tests/generic_component.rs`: one stepper
    hosted by two applications with different state types and clicked
    in each, and its frame equal to a concrete twin's.
  - **The kill's figure.** The control's tree as a generic struct, as a
    firmware's root: +8 B of `.rodata` over the same tree derived
    concrete (bound: K4, 550 B), and +244 B of `.text`.
    `scripts/wrapper_tables.sh`, in `just firmware`, holds the first;
    with the derive publishing its padded slices it reads +12,600 B.
  - **`Reloadable` follows**, for a struct that is not an application,
    or a generic component could not sit in a kept subtree.
  - **Still refused, each by a pinned sentence:** a lifetime parameter
    (`fail_lifetime.rs`), a generic enum (`fail_generic_enum.rs`), and
    `Reloadable` on a generic application.
  - **What the plan did not say:** the standard `#[derive(Default)]`
    asks `S: Default`, so a component generic in a state type writes
    its `Default` by hand. An instantiation of more than 256 nodes
    fails to build, by name; that refusal has no pinned case, because
    its compiler output quotes the fitted ladder's source.

**T92.99 — one wiring convention, and a lint for the unwired**
(R-g-api-11). Widget construction follows four conventions, and a
control left on its placeholder handler is silently inert.
- Fix (D4): one convention across the widgets crate, a rename in every
  widget, example and chapter in one commit; and a `ui.lint` finding
  for an interactive node still on the placeholder.
- Show: a default tree with one Button lints. Red today: no finding.
- **Built 2026-11-19, with the four findings filed against it
  (`docs/results-review-d06e7bec.md` §7).**
  - **R-g-close-21: an application with a timer derives.** The derive
    takes `timers`, `outbox` and `now`, each a path typed at the hook
    like the keys before them; `now` needs `msg`, as `jobs` does. The
    red was the derive's own refusal of the key
    (`tests/ui/pass_app_timer.rs`); green, that case runs a 120 ms
    timer through `deferred::fire` and `deferred::drain` for 3,000 ms
    and counts 25. Both hand-written fixtures are derived now:
    `fixtures/embedded`'s `Clock` (`firmware_timer` moved by 0 B) and
    `fixtures/hot-window`'s panel (the drive's `windows` leg passes).
    One thing the conversion showed: writing `Clock`'s readout with a
    `#[bind]` cost `firmware_timer` 164 B of `.text` and 416 B of
    `.rodata`, because a binding marks the node it wrote and that reads
    the tree's table at run time. `Clock` keeps a hook for it;
    `src/bin/firmware_bind.rs` is the fixture that pays for a binding.
  - **R-g-close-30: a new wrapper is held to the fitted form.**
    `scripts/check_fitted_tables.sh`, in `just static`: a table
    constant sliced off an array sits in a `Padded` impl, and every
    `Padded` impl is read through `Fitted` (20 impls, 42 constants
    today). The red was the gap itself: with `Glass` publishing its
    padded slice, `scripts/wrapper_tables.sh` answers `ok`, because no
    firmware links a `Glass`. Two plants, both red by name.
  - **R-g-close-32: intended, and a lint already says it.** A
    default-styled strip inside an overflowing vertical page is 0 px
    tall because `Fill` on an unbounded axis takes what the scroller's
    viewport has left, which is the rule as written
    (`LayoutCx::fill_extent`). The finding read that nothing reports it;
    the strip's content is squeezed to 0 with it, so every leaf in it is
    `W1001`. No new lint was built. What was missing is held now: a test
    of that nesting in three cases (collapsed: both leaves reported;
    given a height, and in a page that fits: none), which goes red if
    `W1001` is ever exempted under a scroller as `W1002` is, and the
    sentence in `ScrollView::horizontal`'s rustdoc and the book. Not
    built: a strip that takes its content's height. Its axis is a field
    and a kind's defaults are its type's, so that is a const parameter
    on `ScrollView` and a scroller that is no longer rigid on its cross
    axis, for a case one style rule answers.
  - **R-g-close-20, the half T92.91 left open: the std host's input
    queue is the program's.** Not by the route named, a const parameter
    through `Host`, `Local`, `Live`, the saver and `Program`: `Host`'s
    parameters have defaults, so a const after them needs one, and a
    defaulted capacity is what T92.36's rule forbids. The queue's slots
    became the parameter: `InputRing<S>`, with `InputQueue<CAP>` its
    inline-array form and a `Vec` in the std host, sized by
    `Program::input_queue` (64 unset). A burst of 200 loses 136, 0 and
    184 at capacities 64, 256 and 16. The agent chunked a burst against
    half of the old constant and asks the host now, through a required
    `AgentHost::input_capacity`; with the chunk left at 32, 52 of 100
    characters reach a queue of 16. Neither kill fired: +0 B on all five
    firmwares, and no frame-arm row above its parent's spread, read at a
    load of about 4 (`docs/results-embedded.md`, "Capacities are the
    application's").
  - **The convention, for handlers: an `Option`.** Every handler in the
    widget crate is a public field `on_` and the event, of type
    `Option<fn(&mut S, &EventCtx)>`, `None` until assigned. The finding
    proposed a no-op default and a lint that compares the pointer with
    it; an `Option` needs no placeholder and no pointer comparison, and
    `Chip` already had the shape. `Button`, the toggles, `Select`
    (`on_dismiss`), `Pop` (`on_view`), `Video` and a linked `Markdown`
    moved; `ignore_click` is gone; `Pop::new` and `Markdown::linked`
    take no handler. `Video` lost its `on_toggle`: its play button is a
    `Button` and is wired as one (`video.play.on_click`), as a select's
    trigger is. 191 assignments were rewritten by script, across every
    example, fixture, bench, test and chapter.
  - **What that changes at run time.** A press on a control nobody
    wired is not consumed, where the no-op used to answer `handled`;
    and such a control publishes no `Click` to a screen reader
    (`tests/a11y_roles.rs` found the first: it announced an action it
    then ignored).
  - **The lint is `W1014`**, asked through `NodeStats::unwired`, which
    names the field. The Show: a default tree read no finding, and reads
    seven now (a button, a checkbox, a select and its trigger, a video
    and its play button, a linked document), none on a chip or a pop,
    and none once each is wired
    (`crates/fulgurite-agent/tests/lint.rs`). With `Button` not
    answering, the test names the three it lost. The showcase holds
    itself to it: 1,565 visible nodes over 65 entries, none unwired, in
    `dev-shape`; one demo button left unwired reads 25. Not seen: a
    repeater's rows, which are off the table.
  - **The convention, for text.** A widget that holds text reads it
    with `as_str()` and writes it with `set_str` or `set`, each
    answering whether the text changed. `Chooser::text` and
    `RichText::text` are `as_str`; `TextInput`, `TextArea` and
    `Markdown::set_str` and `Label`, `Badge`, `Chip` and `Avatar::set`
    answer a `bool`. `Label::set` compares first now, as its `set_str`
    always did, so setting the text it holds no longer dirties it; one
    test used that to force a re-measure. A picker's `text()` stays: it
    formats a colour or a date and answers an owned `String`.
  - **Not built:** the finding's field attributes
    (`#[widget(label = .., on_click = ..)]`), which the plan's Fix does
    not ask for. A tree is still built by `Default` and wired after it;
    what changed is that the unwired state is visible.
  - **Live.** `just widget-drive` for the eighteen changed widgets that
    have an inventory, under `Everything` and `Boundaries`: 65 actions,
    0 failed, each leg; 19 of 19 entries byte-identical to a headless
    render.

**Close group 10: T92.90 to T92.93, T92.98, T92.99.**

**T92.94 — the documents an extender needs** (R-g-api-12, R-g-trait-9,
R-g-raster-13).
- The custom-widget chapter cannot be followed to a compiling widget.
  Fix: the chapter's widget is included by anchor from a real leaf and
  compiled by `just book`. Show: the chapter's signatures copied into a
  crate do not build today.
- Navigation by enum switch gets its section in the containers chapter.
- R-g-trait-9: a hand-written container needs hidden helpers. Fix: a
  supported wrapper kit, which is T92.91's mechanism made public. Show:
  a one-child wrapper written from documented items only.
- R-g-raster-13: docs only. `software.rs`'s header still calls the
  default backend a stand-in. The red is the quoted sentence.
- **Built 2026-11-20.** Three §7 findings were filed against it and
  closed with it (R-g-close-26, -44, -46, each in its own commit).
  - **R-g-trait-9: the kit is `fulgurite::wrapper_tables!`**, which
    writes both tables of a wrapper with one child and publishes them
    through T92.91's `Fitted`, and six items that were
    `#[doc(hidden)]` are documented as its parts (`splice_child`,
    `splice_seeds`, `table_is_well_formed`, `hide_subtree`,
    `within_own_size`, `inner_limits`). The flow helpers stay hidden:
    several children along an axis is the derive's. `Pin` takes its
    tables from the macro. The Show is `fixtures/widget-ext`'s `Framed`,
    a one-child container held to the documented surface by
    `scripts/check_extender_surface.sh`; written before the kit, it named
    six hidden items.
  - **What the finding did not list**: a hand-written container must
    answer `kind_name` and `defaults` itself (`leaf_common!` writes them
    for a leaf). The provided `"widget"` is half of how the agent tells a
    node from a stand-in for its parent. `Framed` lacked both, and a test
    that every node's instance kind is its seed's caught it.
  - **R-g-api-12**: the custom-widget chapter builds the meter and the
    frame by anchor from `fixtures/widget-ext`, compiled by `just book`;
    the chapter's old signatures, copied into a crate and placed in a
    derived tree, fail with E0046 (`node`, `node_mut`, `node_count`) and
    E0277 (`Widget`, `Handlers<Demo>`). The containers chapter has a
    tested three-screen enum switch, and a new chapter lists every
    extension point with where each is implemented outside its crate.
    README's two sentences are corrected.
  - **R-g-close-44's commit left `just static` red**: its sheet,
    `fixtures/renamed-dep/src/ui.lss`, was read one way only
    (`check_lss_coverage.sh`). A test reads it both ways now.
  - **Not built**: a derive for a hand-written container
    (`#[widget(custom)]`, the finding's other option). `Pixel` has no
    implementation outside `fulgurite-device`, and the chapter says so.

**T92.95 — the agent endpoint in a shipped binary** (R-g-robust-1,
R-g-robust-2). It binds loopback only (M39), so this is local exposure.
- (a) `Program::agent(addr)` only names the default address. The
  window serves only when the address variable is set for that run. No
  build-profile gate: the live gates drive release binaries.
- (b) `scripts/check_agent_env.sh` gains a check, with a plant, that
  every example reaches `fulgurite-winit/agent` only through an
  optional feature. Five examples are red today.
- (c) `app.copy` returns clipboard text only when a second variable is
  set, and otherwise answers whether the copy matched. Every drive
  script that copies or pastes sets it in the same commit.
- Show: `agent_transport.rs` puts a sentinel on the clipboard, calls
  `app.copy` with nothing selected and asserts the reply lacks it (red
  today); a release tally started with no variable has no listener.
- **Built 2026-11-20.**
  - **(a)** `FULGURITE_AGENT_ADDR` is the switch: unset, no endpoint and
    one stderr line naming the program's address; `default`, the
    program's address (`Program::agent`); anything else, that address.
    `agent_transport.rs`: a program naming an address, run without the
    variable, journaled 3 frames and served at the parent commit, and
    journals 0 with the note now. Live, on `:73`: a release tally built
    `--features agent` and started with no variable owns no listener;
    with an address, `scripts/agent_client.py` clicks and quits it; with
    `default` it listens on 127.0.0.1:9230.
  - **(b)** The five examples (`counter-window`, `daemon`, `tasks-demo`,
    `tray`, `two-windows`) have an `agent` feature, off by default as the
    showcase's is, and every drive that builds one names it. The check
    read 5 dependency lines turning it on at the parent, 0 now, with a
    plant. A tally that writes `FULGURITE_SHOT` names
    `fulgurite-winit/test-hooks`, which the window crate's `agent` used
    to bring.
  - **(c)** `app.copy` answers `{copied, matches, set, error}`; the text
    as `clipboard` only with `FULGURITE_AGENT_CLIPBOARD=1`. The sentinel
    case was in the reply at the parent (`"clipboard":"fulgurite-T92.95-
    sentinel-7f3a"`, `copied: null`) and is not now; with the variable it
    reads back.
  - **What the task did not list: the paste half.** An application's
    `ClipboardRead` that an agent's input caused was answered from the
    desktop's clipboard, which a drive could then read off the tree. The
    window refuses it (`Unsupported`) without the same variable.
    `tasks_drive.sh`'s windows set it; the widget drive checks `matches`
    and needs no text.
  - **R-g-close-47, from a security review of that commit.** The refusal
    judged by the drain site: a read the application raised on the frame
    after the agent's press was drained on the frame path and answered,
    and the sentinel reached `ui.getTree`. `Win::clipboard_reads` decides
    instead: while an endpoint is served, every application read is
    refused without the opt-in. With it, the same press reads the
    sentinel; a window with no endpoint answers every read.

**T92.96 — robustness odds** (R-g-robust-5, R-g-robust-8, R-g-robust-9,
R-g-robust-10).
- R-g-robust-5: hot reload frees across the library boundary. Show: a
  checking global allocator in `fixtures/hot-window`; `just
  hot-window-drive` fires on the first boot. Fix: ownership round-trips
  for the handles the reload crate controls, and the stamp carries an
  allocator marker both sides emit, so a mismatch is a refusal.
- R-g-robust-8: an allocation sized by the library before the stamp is
  checked. Show: a stamp reporting 1 GiB under a counting allocator.
  Fix: a cap, and a refusal.
- R-g-robust-9: an infinite `dt`. Show: one tick with infinity; the
  playback freezes and asks for a frame every 0 ms. Fix: treat it as
  the NaN arm does.
- R-g-robust-10: non-finite layout is caught only in debug. Show: a
  measurer returning NaN in a release test; the frame is blank with no
  signal. Fix: sanitise at the seam and count repairs where the host
  can read them.
- **Built 2026-11-20.** Each id in its own commit, red shown first.
  - **R-g-robust-9, -8, -10 fixed.** An infinite `dt` is refused as NaN
    was. The loader refuses a stamp or panic report over 1 MiB
    (`raw::READ_CAP`) before allocating it. A measurer's answer is held
    finite and non-negative in every build by `cx::Finite`, the measurer
    `LayoutCx::text` now is, and each repair is counted
    (`Host::layout_repairs`, `app.diagnostics`' `layout_repairs`). The
    frame arm was not read: the load was 4 to 18 throughout.
  - **K4 nearly fired.** With `Finite`'s checks inlined, the task read
    +788 B on `firmware_interactive`, over the 550 B cap. Out of line it
    reads +470 B (`just firmware-delta cd086b1e`;
    `docs/results-embedded.md` has all five binaries). The first
    R-g-close-49 fix, a `&'static str` on every `TextInput`, stopped on
    `fixtures/embedded`'s 1,216 B `Ui` assertion. The kind is a
    zero-sized type parameter now.
  - **R-g-robust-5 is open.** The handles' round trip is about thirty
    lines in `hot::Hot`, but its showing needs a two-image harness: a
    loader with a checking allocator that boots and drops a real window
    library, with no frame in between, since every owned value a
    `Session` method returns also crosses. No code can tell whether its
    image's global allocator is `System`, so a stamp marker would be on
    the consumer's word. Half a day.
  - **The §7 ids this task owned.** R-g-close-27 (the video job takes a
    `video::Clock`, and the gate steps one), -28, -35, -36, -37 (two
    commits: the instance id, then the mapping, which moved into the core
    as `observe::action_of` so the role table reads the window's own),
    -41 and -45 are fixed. **R-g-close-38 is open**: the audit's findings
    are keyed by main-table index, and nothing enumerates an arena's
    materialized rows from outside the owner, so walking them needs a
    seam on `Node` and a finding key with a row. About a day. *(Fixed
    by M102/T102.3, `92ad0b58`.)*
  - **R-g-close-49**, filed here from T92.94's author, is fixed. Its check
    over the role table's catalogue found `SearchField`'s field answering
    `textinput` against a `searchinput` seed.

**T92.97 — publishable** (R-g-api-13, R-g-deps-8, R-g-deps-9,
R-g-deps-11, R-g-deps-4, R-g-deps-10). Whether to publish is D10; these
are worth doing either way.
- Show, one command each, red today: `cargo metadata` reports no
  `rust-version` for any workspace package; `cargo package --list`
  shows no licence file; `cargo deny check licenses bans sources`
  fails on an empty policy.
- Fix: licence texts, `rust-version`, `[workspace.dependencies]`, and
  a deny policy for licences, bans and sources, with the advisory scope
  set explicitly.
- R-g-deps-10 reopens `rfd`'s `gtk3` choice on changed facts (D12).
  Arm: the dependency and size delta of each dialog backend over a
  graph that already has `a11y` or the tray.
- **Built 2026-11-20.** Four commits, held by `scripts/check_manifests.sh`
  (new, in `just static`) and `scripts/check_deny.sh`, each with plants.
  - The licence texts ship, and each crate under crates/ links both. Each
    library crate has a description and a repository, and a version
    beside every internal path. `counter.ppm` is untracked. No docs.rs
    metadata was added (D10).
  - `rust-version = "1.94"`, inherited by all 46 packages.
  - `[workspace.dependencies]` for the eight shared crates. The feature
    graph is unchanged, compared package by package against the parent.
  - `deny.toml` now reads every feature of every member. It allows a
    named list of licences, admits crates.io only, warns on duplicate
    versions, and accepts the three gtk3 ids.
  - **D12, measured:** the portal backend costs +37 crates over `a11y`
    and +36 over the tray, against gtk3's +10, so gtk3 stays. The
    figures are in the window crate's manifest, beside `dialogs`.
  - **Not done:** R-g-deps-5's hosted jobs. Nothing here reaches a hosted
    runner.

**Close group 11: T92.94 to T92.97.**

### Phase I — did the goals move

**T92.100 — the five consumers and the comparison, measured again.**
- Re-measure T92.5's table at the closing SHA, every figure beside its
  ceiling and its baseline.
- Re-run T92.1's comparison recipe and T92.49's arm at the same SHA.
  Both tables are kept in `docs/results-competitive.md`.
- Gate: a figure over its ceiling is a stop that goes to the owner.
- **Built 2026-11-21**, measured at `cd910692` (the code of every later
  commit of the task; the comparison names `6cbbc9eb`, which changed a
  script only). `docs/results-consumers.md` ("At M92's close") owns the
  consumer table, `docs/results-competitive.md` §8 and §9 the two
  comparisons. **The machine never got quiet**: the owner's desktop held
  the load at 2 to 11, and by the owner's instruction the last timings
  were taken at once and marked LOADED; the comparison ran at 25 to 72.
  - **The gate fired on two timings, both loaded**, and goes to the
    owner with no ceiling changed: the default desktop's input latency,
    2.460 ms at worst against 0.860 (one launch of eight carries it; the
    median is 0.770), and the Android first frame, 178 ms median against
    156. Every size, count and memory figure holds its ceiling. The
    GPU-only row holds against the gpu build with the presenter, as
    T92.22 asked, and not against the default as T92.5 wrote it; its
    GPU-in-use RSS was not measured (the NVIDIA driver was not loaded).
    Measured 2026-11-27 on the RTX 4070, it holds: 190,076 kB against
    the gpu build's 190,392 kB (`docs/results-consumers.md`, "The GPU row
    on the reference GPU").
  - The windowing sets' clean build times, owed since T92.20, are taken,
    each build started under a load of 1.0.
  - **Fixed on the way**, one commit each: R-g-close-62 (`7aca0df5`,
    clippy on every Android target, and `just mobile-clippy`),
    R-g-close-51 (`c354df9a`, the core's leaf-tier docs, held in
    `check-extra`), R-g-close-72 (`3cc32716`, a reply handed over before
    the window ends reaches the wire), R-g-close-67 (`e119ecbe`, the
    measurer drops a large document's layout), and R-g-close-73
    (`6cbbc9eb`, `just consumers rss` had been broken since the
    decorations returned). R-g-close-65 is explained (`cd910692`): the
    1,904 B is `compiler_builtins`' `memmove`, linked once.
  - **The quiet re-reads, loaded (2.6 to 3.4):** T92.16's kill holds
    (R-g-close-29; `docs/results-text.md`); T92.90's narrowed frames do
    not reproduce as slower (R-g-close-63;
    `docs/results-damage-precision.md`); the hand-assembled frame rows'
    loss since September is confirmed and larger than §8 said
    (R-g-close-13; `docs/results-competitive.md` §8, "Reading it"), and
    is not bisected: another agent's busy loops held the load at 70 when
    the bisect began.
  - **2026-11-22, the owner's ruling on the two stops: judge a timing by
    its median and p90, not its maximum.** `docs/results-consumers.md`
    ("The timing rule") owns the rule and the figures. Every click and
    every launch is kept (`just consumers latency`, 80 clicks; the new
    `just consumers first-frame`, 20 launches), and each ceiling is the
    baseline commit's own figure, re-measured beside `c2f8a505`
    interleaved in one session, plus 10% on the median and 25% on the
    p90. Both sessions LOADED (7.8 to 20.2). **Both timings hold**:
    latency median 0.4145 ms against 0.433 and p90 0.778 against 0.931
    (`aaa8fb8e` beside: 0.394, 0.745); first frame median 172.5 ms
    against 199 and p90 203 against 250 (`977284d2` beside: 181, 200).
    No bisect was owed. The baseline commits themselves read over the old
    ceilings on the same day (a worst click of 3.424 ms against 0.860; a
    median first frame of 181 ms against 156), so those were facts about
    the day they were taken. Each judgement was shown red under a fixed
    delay (1 ms in the click handler; 60 ms in the mobile boot) and green
    without it.

**T92.101 — the verdict table, from figures.** Docs only.
- Re-write results §2's seven verdicts, each judged from figures a
  task recorded and named beside it: speed from T92.60, T92.64 and
  T92.66's arms and the comparison; resources from T92.11, T92.12 and
  the consumers' RSS; embedded from T92.43 and T92.49; mobile from
  T92.50's result or its `fixed-unshown`; desktop from T92.24's tier;
  the two modularities from T92.5's trimmed builds, T92.10 and the
  driver's adoption.
- A goal whose figure does not exist is written as "not judged", with
  the reason. No verdict is a reading.
- **Built 2026-11-21.** `docs/results-review-d06e7bec.md` §2 holds the
  seven, as a table, each with the figures and the document that owns
  them; the review's readings are kept below it. Speed is met on the
  desktop arms and not judged on a device or a phone; resources met on
  the software paths, the GPU's footprint not judged; embedded met on
  one MCU class under qemu, time not judged; mobile partly met (an
  emulator, no phone, iOS not run); desktop met on Linux/X11, Wayland on
  one headless leg, Windows and macOS not judged; traits met on the
  host, not on the firmware; features met for the back ends and the
  presenter. The section says which figures are LOADED, and names the
  machine (R-g-close-14): an i9-14900K for every M92 figure, the change
  from the i9-13900KF unconfirmed by the owner. *(Confirmed on 2026-11-22,
  after this was written: the CPU was replaced a few days before
  2026-11-18; M100/T100.40.)*

**Close group 12: Phase I. This closes M92.**

## 3. Order and closes

Each group closes on its own `just ci-verify <sha>`, run on a quiet
machine (T92.0 says why), and its row records the SHA. **The run without
`--allow-skip` every row below owed is `just ci-verify 364b4592`, green
2026-11-28** (38 steps, 0 failed, 0 skipped, the NVIDIA driver loaded). A green close
lands on `main` by compare-and-swap, as in M91.

| Group | Tasks | Depends on | Close |
|---|---|---|---|
| 0 | T92.0 to T92.5 | — | `just ci-verify --allow-skip 31aaee0c` green, 2026-11-18: 32 steps, 0 failed, 3 skipped. The skips are the GPU legs (the NVIDIA driver is not loaded) and the two allowed zero-test binaries. A run without `--allow-skip` is owed when the driver is back |
| 1 | A: T92.10 to T92.16 | 0 | `just ci-verify --allow-skip a303c5f7` green, 2026-11-21: 37 steps, 0 failed, 3 skipped (the GPU step and leg, the NVIDIA driver not loaded; the allowed zero-test binaries). A run without `--allow-skip` is owed when the driver is back |
| 2 | B: T92.20 to T92.25 | 0; D7 for T92.20's default | `just ci-verify --allow-skip a303c5f7` green, 2026-11-21: 37 steps, 0 failed, 3 skipped (the GPU step and leg, the NVIDIA driver not loaded; the allowed zero-test binaries). A run without `--allow-skip` is owed when the driver is back |
| 3 | C: T92.31, T92.36, T92.30, T92.34, T92.35, T92.32, T92.33 | 0; D13 for T92.33 | `just ci-verify --allow-skip a303c5f7` green, 2026-11-21: 37 steps, 0 failed, 3 skipped (the GPU step and leg, the NVIDIA driver not loaded; the allowed zero-test binaries). A run without `--allow-skip` is owed when the driver is back |
| 4 | D: T92.40, T92.46, T92.41, T92.47, T92.48, T92.42 to T92.45, T92.49 | 0, 1, 3; D16 for T92.49 | `just ci-verify --allow-skip a303c5f7` green, 2026-11-21: 37 steps, 0 failed, 3 skipped (the GPU step and leg, the NVIDIA driver not loaded; the allowed zero-test binaries). A run without `--allow-skip` is owed when the driver is back |
| 5 | E: T92.50 to T92.54, T92.66, T92.55, T92.56 | 1, 2, 3, 4 | `just ci-verify --allow-skip c7ea1573` green, 2026-11-21: 37 steps, 0 failed, 3 skipped (the GPU step and leg, the NVIDIA driver not loaded; the allowed zero-test binaries). GPU-time arms of T92.82 and reference-GPU memory figures are owed when the driver is back; taken 2026-11-27 (T92.81 and T92.82). A run without `--allow-skip` is still owed; `just gpu` is green on the RTX 4070 since R-g-close-80 was settled (2026-11-28) |
| 6 | F: T92.60 to T92.63 | 3; D14 for T92.62 (c) | `just ci-verify --allow-skip c7ea1573` green, 2026-11-21: 37 steps, 0 failed, 3 skipped (the GPU step and leg, the NVIDIA driver not loaded; the allowed zero-test binaries). GPU-time arms of T92.82 and reference-GPU memory figures are owed when the driver is back; taken 2026-11-27 (T92.81 and T92.82). A run without `--allow-skip` is still owed; `just gpu` is green on the RTX 4070 since R-g-close-80 was settled (2026-11-28) |
| 7 | F: T92.64, T92.65, T92.67, T92.68 | 3, 4 | `just ci-verify --allow-skip c7ea1573` green, 2026-11-21: 37 steps, 0 failed, 3 skipped (the GPU step and leg, the NVIDIA driver not loaded; the allowed zero-test binaries). GPU-time arms of T92.82 and reference-GPU memory figures are owed when the driver is back; taken 2026-11-27 (T92.81 and T92.82). A run without `--allow-skip` is still owed; `just gpu` is green on the RTX 4070 since R-g-close-80 was settled (2026-11-28) |
| 8 | F: T92.69 to T92.72 | 1, 3 | `just ci-verify --allow-skip c7ea1573` green, 2026-11-21: 37 steps, 0 failed, 3 skipped (the GPU step and leg, the NVIDIA driver not loaded; the allowed zero-test binaries). GPU-time arms of T92.82 and reference-GPU memory figures are owed when the driver is back; taken 2026-11-27 (T92.81 and T92.82). A run without `--allow-skip` is still owed; `just gpu` is green on the RTX 4070 since R-g-close-80 was settled (2026-11-28) |
| 9 | G: T92.80 to T92.82, T92.26 | 1, 2, 5 | `just ci-verify --allow-skip c7ea1573` green, 2026-11-21: 37 steps, 0 failed, 3 skipped (the GPU step and leg, the NVIDIA driver not loaded; the allowed zero-test binaries). GPU-time arms of T92.82 and reference-GPU memory figures are owed when the driver is back; taken 2026-11-27 (T92.81 and T92.82). A run without `--allow-skip` is still owed; `just gpu` is green on the RTX 4070 since R-g-close-80 was settled (2026-11-28) |
| 10 | H: T92.90 to T92.93, T92.98, T92.99 | 3 | `just ci-verify --allow-skip a303c5f7` green, 2026-11-21: 37 steps, 0 failed, 3 skipped (the GPU step and leg, the NVIDIA driver not loaded; the allowed zero-test binaries). A run without `--allow-skip` is owed when the driver is back |
| 11 | H: T92.94 to T92.97 | 2, 10 | `just ci-verify --allow-skip a303c5f7` green, 2026-11-21: 37 steps, 0 failed, 3 skipped (the GPU step and leg, the NVIDIA driver not loaded; the allowed zero-test binaries). A run without `--allow-skip` is owed when the driver is back |
| 12 | I: T92.100, T92.101 | all | `just ci-verify --allow-skip c3c9e02e` green, 2026-11-22: 38 steps, 0 failed, 3 skipped. **CLOSED, and M92 with it.** The two timings T92.100's gate first stopped on are judged since `c3c9e02e` by their median and p90 against ceilings re-measured beside their baselines (the owner's instruction), and both hold (`docs/results-consumers.md`, "The timing rule") |

- No group depends on a later one. The order is 0 to 12.
- Groups 1, 2 and 3 are independent of each other after group 0 and may
  run in any order. Groups 6, 8 and 10 may run any time after their
  dependencies; 7 and 9 likewise.
- Inside a group the order is the order listed. T92.31 comes before
  T92.30, T92.46 before T92.41, T92.54 before T92.66 before T92.55, and
  T92.91 before T92.98.
- An open decision blocks only the task named beside it. A group whose
  decision is still open at its close leaves that task's rows `open`
  and says so in its row.
- T92.4's record is written in group 0, before any seam is built.

**Read after group 3, 2026-11-21: no gate missed, so the plan goes on
unrevised.** (1) T92.11's sharing gate and T92.12's heap bound are green
in `just ci a303c5f7` (`just fonts`). (2) `scripts/check_backend_sets.sh`
row 1 lists 0 Wayland crates for the X11-only build and row 14 0
softbuffer for the build without `software`. (3) T92.10's Show 1 passes,
and `Host` runs on the driver (T92.34); the firmware's kill fired with
its number recorded (T92.30), which the rule counts as no miss.

**Stop rule for the whole plan.** After group 3 these are read, each
from a gate a task already made. Any one missed, the plan is revised
before group 4.

1. Resources: T92.11's gate (the second window re-parses no face, and
   its font heap is within 10% of the first's) and T92.12's heap bound
   are green in `just ci`.
2. Modularity by features: T92.20's X11-only build lists no Wayland
   crate, and T92.22's build without `software` lists no softbuffer.
3. Modularity by traits: a consumer's font stack reaches a `Program`
   window (T92.10's Show 1), and the driver is adopted by at least one
   of `Host` and the firmware. A kill fired on one of them, with its
   number recorded, is not a miss. A kill fired on both is.

Speed, embedded, mobile and desktop are not judged at that point: their
causes are in groups 4 to 9. T92.101 judges all seven at the end.

## 4. Decisions — all DECIDED

D1 to D5 were taken 2026-11-16. D6 to D18 were taken 2026-11-17, each
as recommended. D13 to D18 were added by the plan's review. Two leave
something for later: D8's names are chosen in T92.25, and D16 and D17
are packages the owner installs, which T92.3's probes check for.

- **D1 — may this plan add a crate?** **DECIDED: yes, add crates where
  needed.** So the device canvas (T92.41) is a crate, and the driver
  lives in the core unless T92.30's kill says otherwise. D1 is about
  workspace crates, not external dependencies.
- **D2 — a bundled fallback face behind a feature** (T92.10).
  **DECIDED: yes, behind a feature that is off by default.**
- **D3 — Android showing.** **DECIDED: try the emulator when T92.50
  starts.** If none runs, the on-device rows close `fixed-unshown`.
- **D4 — API breaks.** **DECIDED: breaks are of no consequence. Make a
  breaking change even where it offers only a slight improvement.** No
  alias, no batching, no weaker fix kept for compatibility (§1).
- **D5 — the comparison harness** (T92.1, T92.49). **DECIDED: in the
  repository, outside the default workspace members; LVGL as the
  embedded arm.**
- **D6 — is the web a target?** No manifest names it and no doc decides
  against it. **DECIDED 2026-11-17, as recommended: record it as out of scope for M92.**
- **D7 — the default windowing set after T92.20.** D4 removed the old
  reason for leaving it alone, so it is argued on the goals: today's
  default links both display stacks, an Adwaita decoration stack with a
  second rasteriser, and KMS. **DECIDED 2026-11-17, as recommended: X11 and Wayland with their
  dlopen forms stay on; KMS leaves the default; the decoration stack's
  place is decided on T92.20's measured size, since a Wayland window
  may have no title bar without it.** T92.20 measured it and left it
  out; **the owner reversed that on 2026-11-20 and put the decoration
  stack back in the default**, after the tray gate (K90c) fired on the
  smaller default (`docs/results-desktop-integration.md`, "K90c: the
  decorations return"). KMS stays out.
- **D8 — feature renames** (`truetype`, `agent` in the shell; T92.25).
  D4 settles how: outright, no alias. Only the names are open.
  **DECIDED 2026-11-17, as recommended: the names say what they gate, chosen in the task.**
- **D9 — recommend a release profile** (T92.2). A library cannot ship
  one, so it reaches a consumer as a book snippet included by anchor.
  **DECIDED 2026-11-17, as recommended: yes, a size profile and a speed profile, both in the
  workspace and in the book.**
- **D10 — is publishing a goal?** T92.97's hygiene is worth doing
  either way. **DECIDED 2026-11-17, as recommended: not in M92.**
- **D11 — a `Future` seam for background work** (T92.31), which is
  also what a subscription below std would need. **DECIDED 2026-11-17, as recommended: not
  built; recorded with what it would need.**
- **D12 — reopen `rfd`'s `gtk3` choice** on the reviewer's changed
  facts (R-g-deps-10, plausible). **DECIDED 2026-11-17, as recommended: measure once in T92.97,
  decide on the number.**
- **D13 — direction and translation** (T92.33): wire them through
  `Program` with a showcase entry and a drive, which is a milestone, or
  withdraw the claim. **DECIDED 2026-11-17, as recommended: withdraw it in M92 and queue the
  wiring as its own milestone.**
- **D14 — reopen `Slider::on_change` and decision B8** (T92.62 (c)).
  M57 recorded the first as not built, with reasons. **DECIDED 2026-11-17, as recommended: arm
  first; reopen only if the slider-drag frame is outside the arm's
  spread against a field written through `#[bind]`.**
- **D15 — which profile the firmware gates judge on** (T92.2): the
  80 KB ceiling, K4 and `just stack`. Today's is one no consumer ships
  (results §3 theme 7), but every earlier record is on it.
  **DECIDED 2026-11-17, as recommended: the size profile from group 1 onward, its ceiling and
  K4 set from T92.2's figures, the opt-3 column kept as a non-gating
  row.**
- **D16 — a C toolchain for thumb** (T92.49). LVGL is C, and this
  machine has none for the target. **DECIDED 2026-11-17, as recommended: the owner installs the
  distribution's arm-none-eabi gcc and newlib packages; otherwise the
  embedded comparison closes `fixed-unshown`.**
- **D17 — a headless Wayland compositor** (T92.20, T92.24). None is
  installed, so the Wayland-only build is compiled and never run.
  **DECIDED 2026-11-17, as recommended: install one, for one live leg.**
- **D18 — a review round over what nobody read** (the derive
  generator, the agent crate; §5). M91 had two such rounds.
  **DECIDED 2026-11-17, as recommended: one round after M92, by T91.58's method; in M92 only
  T92.23's read of the two a11y files.**

## 5. What this plan does not do

- **It does not fix the 30 findings the skeptics set aside** (results
  §6), nor reopen what AGENT.md records as decided against on
  measurement. Two recorded decisions that were reasoned, not measured,
  are put to the owner instead: D12 and D14.
- **It does not prove Windows, macOS or iOS work.** T92.24 makes their
  code compile in CI. Running them needs machines this repository does
  not have. Wayland is compiled and, with D17, run on one leg.
- **It does not answer the critic's open questions** on energy,
  input-to-photon latency against other frameworks, a screen reader end
  to end, 100,000-node trees or compile time as a tree grows. Each
  needs its own measurement.
- **It does not review what nobody read**, beyond T92.23's two files:
  the derive generator and the agent crate had no reviewer (results
  §5). That is D18.
- **It does not build a GLES 3.0 path, a horizontal scroll axis,
  subscriptions below std or CJK composition on Android.** Each is
  named in its task as a recorded limit.
- **It does not wire direction or translation through a host** (D13,
  T92.33). The claim is withdrawn and the wiring is queued as its own
  milestone, not yet numbered or planned. It must build: a direction
  held by `Host` and `Session` with a setter on `Program`; mirroring
  applied inside the cascade, so a stylesheet or palette change keeps
  it; a row placed from its trailing edge under right to left; a
  locale a program can switch at run time; and a catalogue that can be
  loaded, or the decision that there is none. It needs a showcase entry
  and a drive under both strategies. The two tests T92.33 added hold
  today's limits and go red when it lands.
- **It does not touch M62 to M64**, the `.lss` milestones, which stay
  queued as they are. T92.63's cascade row moves a baseline M62 reads.

## 6. What the review of this plan found

**Reviewed 2026-11-16 and applied the same day.** Seven lenses, a
skeptic each: 93 findings, none refuted (14 blocking, 67 should-fix, 12
nits). `docs/results-plan-review-m92.md` has every finding with its
evidence. Of the 93, 82 are applied and 11 applied in part; none is
declined whole. Where a part was not taken, the row says why. The
reviewers were told D6 was decided and D2 open; nothing below leans on
that.

**What the first draft got wrong, in shape:**

- **Ten tasks could not go red and green as written.** Their showings
  read a quantity the defect was not in (T92.11, T92.13, T92.52), used
  an instrument that could not run (T92.23, T92.67), stated a kill in
  no unit (T92.43), rested on a false premise (T92.31), proposed an
  unsound fix (T92.60), or held byte identity with scenes that never
  reach the new code (T92.64). T92.1's embedded arm compared a pixel
  renderer with a checksum.
- **Order.** Group 5 waited on group 6, and T92.31 followed the task
  that needs it. Now no group depends on a later one.
- **Size.** T92.14, T92.30 and T92.41 were each a milestone in one
  task, with no fallback if a kill fired. Each is split, and every
  dependent says what it does on a fired kill.
- **The stop rule could not fire.** It re-ran a judgement. It is three
  gates now, and T92.101 judges the goals from figures.
- **No acceptance per goal.** T92.5 and T92.100 measure five consumers.
- **D4 was not carried through.** D7's reason was the one D4 removed,
  and several fixes kept an alias or a provided default.
- **The appendix did not parse**, and thirteen ids were mapped by
  keyword to a task that never mentioned them.

**Where two findings disagreed, and what was chosen:**

- T92.66's new home: Phase E (P-goal-5, P-struct-2), group 3
  (P-pf-11), or a reordered close (P-pc-9). Phase E, because it shares
  T92.54's surface seam and mobile is what waits on it.
- The ledger script: flags (P-struct-1) or a table of pairs (P-pa-5).
  The table, so the pair, its headings and its floor are in one place.
- T92.43's bounds: three reviewers gave three sets. The RAM and stack
  rows `docs/results-embedded.md` already states are used, with the
  10% bus bound two of them agreed on, all marked provisional.
- `Session`'s method count: 44 (P-pc-3) or 40 (P-struct-8). Both: 40
  on `Session` and 4 on `FrameSource`.
- Which profile gates: the size profile (P-goal-12) or the one the
  ceiling was set on (the kill lens's "sound" list). It is D15; until
  taken, nothing moves and both figures are printed.
- Theme 6: amend T92.31 (P-goal-6's skeptic) or one task. One task,
  T92.36, which also states the rule the other four cite.
- Acceptance: no new fixtures (P-goal-2's skeptic) or a task per
  archetype. T92.5 uses the artifacts other tasks build, and adds a
  fixture only where none exists.

**Every finding, and what it changed.** Levels: B blocking, S
should-fix, N nit.

| finding | level | task | disposition | what changed, or why a part was not taken |
|---|---|---|---|---|
| P-goal-3 | B | T92.1, T92.49 | applied | The embedded arm is T92.49, last in Phase D, under qemu on `firmware_partial`'s screens; D16 for the toolchain |
| P-kill-4 | B | T92.43 | applied in part | The kill is in the units measured, and names the fixture's tree. The reviewer's 16 KB and 7.2 KB figures are not taken: they were invented |
| P-pa-1 | B | T92.23 | applied | The gate is a default-features test on `Session::a11y_tree()`; the bus leg is dropped |
| P-pa-2 | B | T92.13 | applied | Measured under `shaping,vector-text`, bound relative to file size; the default row recorded as the bold bytes only |
| P-pc-1 | B | T92.31 | applied | Rewritten around what is std-gated; "timer", not "subscription"; a fake clock; a kill and a fallback |
| P-pc-4 | B | T92.43 | applied in part | One unit per bound; two paint walks stated; the caret's 100% filed, not fixed. Its 8 KB figure gives way to the results doc's rows; no T92.31 dependency |
| P-pc-5 | B | T92.52 | applied | A pure function and a recording fake window; T91.27's reset skipped on mobile |
| P-pf-1 | B | T92.60 | applied | The three counterexamples are oracle legs first; the fix is a candidate with a flag bit, and may close as measured |
| P-pf-3 | B | T92.64 | applied | A test-only per-pixel reference and a differential test over the arm's scenes |
| P-pf-5 | B | T92.67 | applied | The window is covered, not unmapped; the occlusion is asserted first; minimised and Wayland close unshown |
| P-show-1 | B | T92.11 | applied | A same-content fixture, a parse counter, the counting allocator; the kill is "re-parses no face" |
| P-show-2 | B | T92.52 | applied | The recorded last-sent value is what the showing reads, and the agent publishes it |
| P-show-3 | B | T92.67 | applied | T92.3 checks Xephyr delivers the notification; otherwise a unit test and `fixed-unshown` |
| P-show-4 | B | T92.23 | applied | The test asserts the showcase's `agent` feature is off, and looks at the navigation |
| P-goal-1 | S | §3 | applied | Three gates; a fired kill on one host is not a miss; T92.101 judges the rest |
| P-goal-12 | S | T92.2 | applied | T92.40's symbols under all three profiles; the book snippet; D15 |
| P-goal-2 | S | T92.5, T92.100, T92.101 | applied in part | Acceptance tasks per archetype, as the brief asks; the skeptic's "no new fixtures" is kept where an artifact exists |
| P-goal-4 | S | T92.1, T92.100 | applied | Vendored or pinned competitors, the `Host::pump_with` row, a recipe, a re-run at the close; no static SHA check |
| P-goal-5 | S | §3, T92.66 | applied | T92.66 is in Phase E, before T92.55 |
| P-goal-6 | S | T92.36 | applied in part | One task and one rule for theme 6, not an amendment to T92.31; no new RAM budget, as the skeptic showed |
| P-goal-7 | S | T92.30, T92.34, T92.35 | applied | Split four ways with T92.31 first; every dependent has a fallback |
| P-goal-8 | S | T92.14, T92.15, T92.16, T92.41 | applied in part | Split; the bound is set from the baseline. The "16 B per glyph" figure and the group 4 dependency are not taken (the skeptic refuted both) |
| P-kill-1 | S | §1 | applied | The frame arm is K3's, with rows, base and one-sided reading; the "5% of median" rule is not taken |
| P-kill-10 | S | §3 | applied | The three goals the early groups serve are named with their gates |
| P-kill-2 | S | §1, Phases F, G | applied | Rule 2 has a default kill; T92.64 has a speed row |
| P-kill-3 | S | T92.11 | applied | As P-show-1; `windows-rss` is a record |
| P-kill-5 | S | T92.31 | applied | The firmware gate counts by type, with a floor of 1 on the timer firmware |
| P-kill-6 | S | T92.30 | applied | `firmware_interactive` is the ported fixture; the stack clause is the model's own slack. The 64 B allowance is not taken |
| P-kill-7 | S | T92.41 | applied | The bench is named and its eight-run baseline is recorded first |
| P-kill-8 | S | T92.69 | applied | Painted against visible spans is the quantity; K87 is a guard |
| P-kill-9 | S | T92.44 | applied | The delta is read with `print`; a forbid pattern holds the symbols at 0; no size threshold |
| P-pa-10 | S | T92.22, T92.26 | applied | The softbuffer half has no dependency; the fontdue half is T92.26 in Phase G |
| P-pa-11 | S | T92.2 | applied | A profile parameter; the competitive manifest's column reused; the gate is on `examples/minimal` |
| P-pa-12 | S | T92.25 | applied | A build without the feature refuses the variables; the launcher tracks it; M32's doc is narrowed; each listed id has a bullet |
| P-pa-3 | S | T92.20 | applied | `rwh_06`, the dlopen and KMS features, `accesskit_winit`, and three written-out rows |
| P-pa-4 | S | T92.0 | applied | The leg is named; both counters and timestamps printed before any fix |
| P-pa-5 | S | T92.0 | applied | Five hard-wired places listed; the floor is 146. A table of pairs, not flags |
| P-pa-6 | S | T92.1 | applied | The harness is in the repository; the competitors are not; the commit count is taken at the start |
| P-pa-7 | S | T92.10 | applied | The showing runs in the masked leg; all four sites; two named injections |
| P-pa-8 | S | T92.10, T92.11 | applied | The direction across the boundary is named, the stamp covers it, and `Hot` is rule 4's wrapper |
| P-pa-9 | S | T92.11 | applied | `tests/font_heap.rs`'s allocator is the instrument |
| P-pc-10 | S | T92.51 | applied | Three tests; the touch case first; `Event` stays 16 B |
| P-pc-11 | S | T92.53, T92.54 | applied | `content_rect()` as the source; what moves with the root; the softbuffer calls behind a trait; a lifecycle showing |
| P-pc-12 | S | T92.50 | applied | A character is typed and deleted on the emulator; the composition limit goes in the book |
| P-pc-2 | S | T92.30 | applied in part | A tree and injections that make each step visible; one stream. The claim that the firmware cannot run is not taken (`fwq` does) |
| P-pc-3 | S | T92.30, T92.35 | applied in part | Twin binaries doing the same work; pacing is its own task with a fake clock. The count stays 44, as 40 plus 4 |
| P-pc-6 | S | T92.50 | applied | The target, the SDK variables, the AVD, the timeout, the permission, packaging first |
| P-pc-7 | S | T92.41, T92.47, T92.48 | applied | The desktop half is T92.47 and may close measured; the wrap example is corrected |
| P-pc-8 | S | T92.44 | applied | The editing set is named and additive; three widgets move; the pickers wait on T92.72 |
| P-pc-9 | S | T92.55, T92.56, §3 | applied | Both tasks have showings; density is the only option; T92.66 moved instead of reordering the closes |
| P-pf-10 | S | T92.62 | applied | Three items, each with accepting legs or a kill; (c) reopens two decisions and waits on D14 |
| P-pf-11 | S | §3 | applied in part | Groups 6, 7 and 10 now depend on 3 and 4. T92.66 went to Phase E, not group 3 |
| P-pf-12 | S | T92.69 | applied | An arm for the seven widgets; a damage kill for culling |
| P-pf-2 | S | T92.60 | applied | The arm asserts the offered height; the memo key takes a width at every site |
| P-pf-4 | S | T92.66 | applied | A model swap chain on T92.54's seam; an injection on the copy; T92.47's outcome is a dependency |
| P-pf-6 | S | T92.90 | applied | Design first; rule 2 cited; the kill covers the `alloc` tier, the stack and K4 |
| P-pf-7 | S | T92.91 | applied | A fixture first; three stable mechanisms; a kill at K4 |
| P-pf-8 | S | T92.98, T92.46 | applied | The generic derive is its own task after T92.91; `Renderer` changes before the device canvas |
| P-pf-9 | S | T92.80 | applied | The device is destroyed by a debug hook; the callback sets a flag; every window moves |
| P-show-10 | S | T92.60 | applied | Two arm rows, each printing how many siblings saw their limits change |
| P-show-11 | S | T92.64 | applied | The generated edge set, two injections, a speed stop per command kind; `parity.rs` leaves the rule |
| P-show-12 | S | T92.51 | applied | The pointer-left input becomes the existing leave; the pixel check waits out the blend |
| P-show-13 | S | T92.50 | applied | The leg resolves the SDK itself and proves identity by OS and pid |
| P-show-14 | S | T92.10, T92.44, T92.68, T92.90, T92.49 | applied | Five edits: the masked leg; `print`; a session-level arm; an asserted re-bind; no host-simulator substitute |
| P-show-15 | S | all | applied | Every task has a Show or says docs only; the stop rule is gates |
| P-show-5 | S | T92.66, T92.54 | applied | The seam is extracted first, and the test calls what the window calls |
| P-show-6 | S | T92.43 | applied | Bounds marked provisional, then confirmed by the owner 2026-11-17; the 25% and 2,048 B figures are not taken |
| P-show-7 | S | T92.0 | applied | (a) and (b) close it; (c) is recorded only if its setup holds |
| P-show-8 | S | T92.30 | applied | A separate std package, so the fixture's own tests stay `no_std` |
| P-show-9 | S | T92.31 | applied | The gate is named in the task; the timer firmware has a floor |
| P-struct-1 | S | T92.0, appendix | applied in part | Markers, header and a "Found while closing" section. A table of pairs instead of three flags (P-pa-5) |
| P-struct-10 | S | §3 | applied | Thirteen closes; D9 no longer blocks group 0; T92.31 first; `Renderer` before its users |
| P-struct-11 | S | §1 | applied | One root cause per commit; every thin task has a Show per id |
| P-struct-12 | S | §3, T92.1, D18 | applied in part | The stop rule and T92.1 as above; the index row is fixed. A second review round is not demanded: it is D18 |
| P-struct-2 | S | §3, T92.26 | applied | The independence sentence is true now; a fired T92.16 kill has a stated end |
| P-struct-3 | S | several | applied | Each of the thirteen ids has a sentence, a task of its own (T92.99, T92.48) or a stated `decided-against` |
| P-struct-4 | S | T92.10, T92.11 | applied | The hot path is in both tasks' fixes, kills and showings |
| P-struct-5 | S | T92.62, D14 | applied | D14; the arm is the review's own on the grid fixture |
| P-struct-6 | S | T92.23 | applied | The fixture omits the macro on purpose; fixes stated; `#[non_exhaustive]` per enum |
| P-struct-7 | S | T92.20, T92.22, T92.25, D7 | applied | D7 re-argued; D1 no longer cited as open; the stamp's feature strings move. Forwarding the Android features is optional, as the skeptic showed |
| P-struct-8 | S | T92.93, T92.46, T92.98, T92.99, T92.35 | applied in part | Required methods, one bullet per id, the wiring rename as a task. Splitting `Session`, a generic `Program` and deleting the font default are not taken: the skeptic found them preferences, not findings |
| P-goal-10 | N | T92.3 | applied | Probes are in Phase 0; §5 says what Wayland lacks |
| P-goal-11 | N | T92.23, D18 | applied | The two a11y files are read first; the rest is D18 |
| P-goal-13 | N | T92.33, D13 | applied | D13, and the withdraw branch's status |
| P-goal-9 | N | T92.4 | applied | One record for the three seams, in group 0 |
| P-kill-11 | N | T92.56 | applied | The density showing, with goldens and firmware at +0 |
| P-kill-12 | N | T92.12, T92.15, T92.90 | applied | Each kill names its unit |
| P-pa-13 | N | T92.24 | applied | Targets are declared; `mobile-check` joins the tier; a skip is per crate configuration |
| P-pa-14 | N | T92.12, T92.14, T92.15 | applied | Bounds set from the baseline; the premise reworded |
| P-pc-13 | N | T92.40, T92.42 | applied | Exactly three symbols; the fix follows the diff; the off-size rule |
| P-pf-13 | N | T92.95 | applied | Three concrete parts and a sentinel test |
| P-pf-14 | N | T92.68 | applied | A session-level arm for the window's per-frame calls |
| P-struct-9 | N | T92.4 | applied | Where the kernels live, and feature or crate, are design questions; no crate is named in §4 |

**Two things in the review that do not hold**, found while applying it:
P-kill's sound list places the repeater allocation test in the core's
tests; it is in the shell's `tests/alloc_gate.rs`. And P-struct-4's
"six call sites" counts two in test code; four is right, as its own
skeptic said.

## Appendix — every finding, its task and its status

Statuses are M91's: `open`, `fixed`, `fixed-unshown`, `not-reproduced`,
`measured`, `decided-against`, `split`. A fixed row carries its commit.
`scripts/check_review_ledger.py` holds this table to the results doc
(pair `m92`, since T92.0).

<!-- ledger:start -->
| finding | severity | task | status | note |
|---|---|---|---|---|
| R-g-frame-1 | S2 | T92.60 | split | memo half fixed at `e0a2a02b` (a size change in a column measured 100 times, 1 now, and layout 72.46 to 4.97 us, loaded); boundary half decided-against, its kill fired: a List holding the pair drew 330 against 380 px |
| R-g-frame-2 | S3 | T92.61 | fixed | `10df4e75`; past 64 marks the scan cost more than everything (1.44x at 128); sorted, scanned to 8 and halved past, 0.95x at 128; the search-only form fired its kill |
| R-g-frame-3 | S3 | T92.62 | fixed | `c003cb65`; a hover between two plain labels placed and painted a frame; 0 and 0, skipped |
| R-g-frame-4 | S3 | T92.62 | fixed | `a389b405`; a modifier key and a wheel marked everything in an unsplit app; nothing and one range; the grid's scroll frame 94.9 to 54.6 us |
| R-g-frame-6 | S3 | T92.63 | measured | `00165102`; the paint sink's dynamic dispatch is at most 254 ns a frame of 2,000 commands, the spreads overlap; it stays dyn |
| R-g-frame-7 | S3 | T92.63 | fixed | `67be9eeb`, `2ad89023`; a clean list keeps its box, and a named changed row lays out 1 row of 10,000 (257.38 to 18.56 us) |
| R-g-frame-9 | S3 | T92.63 | fixed | `6ee58339`; a cascade of 100 rules 114.6 to 18.9 us, 400 rules 365 to 20.2; this moves M62's K62 baselines |
| R-g-mem-1 | S2 | T92.11 | fixed | `15999616`; second window parsed 2-3 faces and 100% of the font heap, now 0 and 0%; hot: each face parsed once over 6 swaps |
| R-g-mem-2 | S2 | T92.12 | fixed | `06b5b559`; a system label parsed 10 fallback faces and 479 MB, now the 2 that draw it and 128 MB |
| R-g-mem-3 | S2 | T92.10 | fixed | `ae56faae`; a program names its faces; no entry point before, pinned face measured and inked after |
| R-g-mem-4 | S3 | T92.20 | fixed | `a1b38205`; the narrowest build listed 12 Wayland crates of 91; an X11-only build lists 0 of 54 |
| R-g-mem-5 | S3 | T92.2 | fixed | `e2f4f28f`; the minimal window is sized per profile and gated |
| R-g-mem-7 | S3 | T92.47 | measured | `93b1dfa9`; the same; on X11 softbuffer keeps one resident buffer, not two or three |
| R-g-mem-9 | S3 | T92.71 | decided-against | `b4de9765`; decoding on demand costs at least 169,896 ns a frame against 6.5 ns played from whole frames; the kill fired |
| R-g-mem-10 | S3 | T92.70 | fixed | `2ad89023`; the baked face panicked past 65,535 in debug builds; it saturates |
| R-g-mem-11 | S3 | T92.2 | fixed | `e2f4f28f`; the shipping profiles exist and are measured |
| R-g-emb-3 | S2 | T92.40 | fixed | `907595c1`; the interactive firmware linked 6 str-panic symbols against a bound of 0; 0 now; 140 B on the gated column, 3,598 B on release |
| R-g-emb-4 | S2 | T92.43 | fixed | `74c17130`; no gated firmware linked retention, the scale wrapper or the device canvas; a gated partial firmware sends 209 of 76,800 px for a label change under qemu (bound 7,680) |
| R-g-emb-5 | S3 | T92.30 | decided-against | `b4802955`; kill fired: the driver twin is +4,040 B over the completed hand twin (bound 550) and 152 B over the stack model; firmwares keep their loops, `Host` runs on the driver (`26353513`) |
| R-g-emb-7 | S3 | T92.44 | fixed | `0fd5714c`, `936a7220`; a text field's desktop editing is a feature the leaf tier does not take: 2,358 B of text and 2,188 B of read-only data off the interactive firmware |
| R-g-emb-9 | S3 | T92.2 | fixed | `e2f4f28f`; firmware built under the size profile; D15 switch is group 1 |
| R-g-emb-10 | S4 | T92.42 | fixed | `286e8898`; the baked face draws: under qemu 5,162 px inked, 520 of them text, fold equal to the host; no glyph ink outside its box |
| R-g-emb-12 | S4 | T92.44 | decided-against | `17957982`; true (90 validations a whole frame), but without unsafe the only route from bytes to str validates; an audited unsafe is the owner's call |
| R-g-emb-13 | S4 | T92.45 | fixed | `d9576d2e`; the book says what the embedded tier is: one gated target, run under qemu, a hand-assembled loop |
| R-g-mob-1 | S2 | T92.50 | fixed | `977284d2`; the packaged window panicked before its first frame; it starts on the emulator, and a real tap counts, driven by `just mobile-drive` |
| R-g-mob-3 | S2 | T92.10 | fixed-unshown | `ae56faae`; shown headlessly; no Android or iOS path on this machine, T92.50 reads it |
| R-g-mob-4 | S3 | T92.52 | fixed | `977284d2`, `0c5e736c`; typing reaches a field on the emulator, and the soft keyboard rises when a field takes focus and not at launch |
| R-g-mob-5 | S3 | T92.53 | fixed | `38119288`; layout ran under the status bar; the root sits inside the platform insets, at 128 px on the emulator |
| R-g-mob-6 | S3 | T92.55 | fixed | `ce4319c1`, `f2aa3a67`; on the emulator a tap rasterised 5,184,000 px over 6 frames; 54,214 now |
| R-g-mob-7 | S3 | T92.24 | fixed-unshown | `455e6130`; the iOS default graph listed 2 X11 crates, now 0; a graph read and a type-check, nothing ran on iOS |
| R-g-mob-8 | S3 | T92.51 | fixed | `7f43c391`, `8368bdc9`; a tapped control kept its hover; a lifted finger and a pointer leaving the window clear it, both strategies and on the emulator |
| R-g-mob-9 | S3 | T92.54 | fixed | `e411cc46`; suspend, resume and a memory warning reached nobody; the application is told, and on the emulator a HOME round trip reads 1 and 1 |
| R-g-mob-10 | S3 | T92.55 | fixed | `f2aa3a67`; the emulator adapter (0 storage buffers) panicked the app; it is refused and the window falls back to software |
| R-g-mob-11 | S4 | T92.56 | fixed | `4b946e49`; the scroll bar width and the frame wait without a rate are the program's; unit level only, no GPU frame on the emulator |
| R-g-mob-12 | S3 | T92.54 | fixed | `e411cc46`; the present path's half: a failed present drops the frame instead of aborting |
| R-g-desk-1 | S2 | T92.66 | fixed | `ce4319c1`; a caret at age 0 rastered 28,000 px where its damage is 1,995; raster follows the damage and the copy follows the age, 1,995 at every age; macOS and Wayland unshown |
| R-g-desk-2 | S2 | T92.11 | fixed | `15999616`; second window parsed 2-3 faces and 100% of the font heap, now 0 and 0%; hot: each face parsed once over 6 swaps |
| R-g-desk-4 | S2 | T92.52 | fixed | `0c5e736c`; the window allowed an input method with nothing focused (calls true, false, true); it follows focus, false, true, false |
| R-g-desk-5 | S3 | T92.20 | fixed | `a1b38205`; the narrowest build listed 12 Wayland crates of 91; an X11-only build lists 0 of 54 |
| R-g-desk-6 | S2 | T92.67 | split | X11 fixed at `699c2186` (a covered window presented 293 times in 5 s, 0 now); a minimised X11 window, Wayland and Windows report nothing and nothing acts on them, open since M94/T94.22 (R-h-platform-4, D5: the unshown status no code backed is withdrawn, and pacing them is a later task gated on presents per second) |
| R-g-desk-7 | S3 | T92.67 | fixed | `191f0ab8`, `206660ee`; a 1 kHz drag presented 844 to 956 times a second (bound 61); 60, and an isolated click is not delayed |
| R-g-desk-9 | S3 | T92.54 | fixed | `e411cc46`; a failed surface buffer panicked; the frame is dropped and the next one damages the whole buffer |
| R-g-desk-10 | S4 | T92.67 | fixed | `e41c41b2`; ten synthetic moves presented 10 times on X11; 0 |
| R-g-desk-11 | S3 | T92.68 | split | start-up half fixed at `d65136e3` (the clipboard opens on first use, one thread instead of two); a clipboard owner that never answers blocks the loop 24 s on paste, open, T92.100 |
| R-g-desk-12 | S3 | T92.24 | fixed | `455e6130`, `04ea9a72`; Windows and macOS type-check in CI; the Wayland leg compares its canvas with a headless frame, 0 bytes differ, 13,234 under the injection |
| R-g-desk-13 | S4 | T92.68 | fixed | `5abc652f`, `366937f2`, `f644a1ef`, `5d07d252`; a still frame allocated the title twice, 0 now; the window's diagnostics go through the program's hook |
| R-g-raster-2 | S3 | T92.65 | fixed | `2e2ea557`; a frame banded only when a store was registered (0 worker strips); the list decides, 32 strips, 4.47 to 1.08 ms |
| R-g-raster-3 | S3 | T92.47 | measured | `93b1dfa9`; the second framebuffer is 4 B a pixel, 7.91 of 66.8 MiB at 1080p; converting costs 13% of a whole frame; it stays, as the generic canvas did not ship |
| R-g-raster-4 | S2 | T92.64 | split | spans, images and gradients fixed at `e4ecb7aa` (a translucent rect 2.26x, an image 3.23x, a gradient 9.77x faster, loaded); glyphs and path masks measured, their kill fired twice |
| R-g-raster-5 | S3 | T92.15 | fixed | `e143b026`; an unchanged run was laid out again on every raster (6, 4, 7, 10 runs), now 0; the canvas keeps placements, layout hands none over |
| R-g-raster-6 | S3 | T92.65 | measured | `25ec3e35`; overdraw reads about 3x, but no showcase entry has an opaque rect covering the window, so the backward scan's ceiling is 0 |
| R-g-raster-7 | S3 | T92.65 | fixed | `60f237fa`; a border ring blended per pixel, 2,543 us; two corners and a span, 124 us, bytes unchanged |
| R-g-raster-8 | S3 | T92.64 | split | the same: rows fixed at `e4ecb7aa` for spans, images and gradients; glyphs and path masks measured on a fired kill |
| R-g-raster-9 | S3 | T92.65 | fixed | `5ccd494a`; the blur walked columns and divided per pixel, 12.5 ms at sigma 2; rows and a reciprocal, 9.0 ms, outputs identical |
| R-g-raster-11 | S4 | T92.22 | fixed | `df2c2ae5`; a GPU build listed softbuffer 1 against a bound of 0; without the presenter feature it lists 0 |
| R-g-raster-12 | S4 | T92.41 | fixed | `96c056a2`; an opaque destination is a stated limit; a no_std device canvas paints 4,642 px under qemu, fold equal to the host, 0 px from the desktop canvas |
| R-g-raster-13 | S4 | T92.94 | fixed | `672b0629`; the software renderer says what it is in its own module |
| R-g-gpu-1 | S3 | T92.55 | fixed | `f2aa3a67`; every creation sits under a validation scope; a downlevel adapter is refused headless and on the emulator |
| R-g-gpu-2 | S2 | T92.80 | fixed | `ede28008`; a lost device panicked in the readback; present answers device-lost and every window moves to the software canvas, under lavapipe and live |
| R-g-gpu-3 | S3 | T92.81 | fixed | `14a16764`; a program could not draw into its own device; the renderer draws into the caller's texture, 0 px off its own readback |
| R-g-gpu-4 | S3 | T92.82 | fixed | `bac37f04`; a moving path reset every atlas, 192 glyph rasterisations and 8 uploads over 60 frames; only its own atlas, 0 and 0; on the RTX 4070 (2026-11-27) a reset frame is 0.258 ms against a moving one's 0.195 |
| R-g-gpu-5 | S3 | T92.81 | fixed | `14a16764`; the program sets APIs, power, memory hints, present mode and latency; on the RTX 4070 (2026-11-27) `MemoryUsage` holds 23 MiB of VRAM against 203 with the frame unmoved; the default since `34713c6e` (the window reads 23 MiB, the parent 203) |
| R-g-gpu-6 | S3 | T92.21 | fixed | `5b117774`; the default graph listed GLES, EGL and the web features; a Vulkan-only build lists 0 of each in 67 crates |
| R-g-gpu-8 | S3 | T92.82 | fixed | `095162fd` (M102/T102.7): the scratch is the largest capture's size, written at the capture's offset in the shader; 66,355,200 B -> 358,400 B for the 4K panel; K102.2 +0.65% |
| R-g-gpu-9 | S3 | T92.82 | fixed | `7f846e4f`; `adapt` 190 cost +0.17 to +0.18 ms (+28%) of a full-screen 1080p LIQUID frame; the mean once per panel, in the vertex stage: +0.006 to +0.009 ms, inside the spread in 3 sessions of 3; B1 parity 0 px over 8 |
| R-g-gpu-10 | S4 | T92.82 | fixed | `63292393`; every presented frame was two submissions; one now (a count, `tests/submissions.rs`), −0.006 ms (−8%) of a draw and its blit, outside the spread in 4 sessions of 6 |
| R-g-gpu-11 | S4 | T92.26 | fixed | `f2aa3a67`, `0c3fe1c3`, `d43c8aef`; a window without fontdue lists 0 font crates (bound 0), and a baked-face window's shot is 0 bytes off its frame |
| R-g-gpu-12 | S4 | T92.81 | fixed | `14a16764`; frame latency defaults to 1, read live from both surfaces |
| R-g-gpu-13 | S4 | T92.82 | split | fixed `cb24294e`: the placed-run cache, the 1080p text page's CPU half 0.98 to 1.02 to 0.44 to 0.46 ms (−55%), apart in 4 sessions of 4; measured: the 64 B instance saves 0.039 ms, 6.9% of the halved frame, not built |
| R-g-feat-2 | S3 | T92.20 | fixed | `a1b38205`; the narrowest build listed 12 Wayland crates of 91; an X11-only build lists 0 of 54 |
| R-g-feat-4 | S3 | T92.23 | fixed | `e2e8da51`; an impl without a node count built in one feature set and not the other; E0046 both ways |
| R-g-feat-5 | S3 | T92.25 | fixed | `0f3b6ddb`; a consumer dev build cleared in 468 to 533 us, 4 to 6 with the profile lines (ratios; taken loaded); the shell is tested with debug assertions on |
| R-g-feat-7 | S3 | T92.24 | not-reproduced | T92.24: a type error under the dialogs feature already failed an existing row; the feature alone is added to `just backends` at `455e6130` |
| R-g-feat-8 | S4 | T92.25 | fixed | `598d9e15`; the shell features are `fonts`, `lint` and `agent`; a stale name in the stamp fails 3 of 3 legs |
| R-g-feat-9 | S3 | T92.23 | fixed | `e2e8da51`; a third-party widget behind its own feature published nothing; role and value now, in a fixture outside the crates |
| R-g-feat-10 | S4 | T92.41 | split | shadow, line and image fixed at `96c056a2` as capability features of the device crate; gradient decided-against there: its axis needs cos and sin, which the core has only with std |
| R-g-feat-11 | S3 | T92.21 | fixed | `5b117774`; one GPU back end is nameable; 43 GPU tests pass on a Vulkan-only build under lavapipe |
| R-g-feat-14 | S4 | T92.25 | measured | `6208f668`; clean build 9.95 s median with span locations, 10.0 s without, inside the spread; nothing built |
| R-g-trait-1 | S2 | T92.91 | fixed | `c1980b8f`; a wrapper that is the tree cost +12,600 B of tables, now +120 B; as a field it never paid |
| R-g-trait-2 | S2 | T92.10 | fixed | `ae56faae`; the session is lent its fonts through two required methods; second implementation in the test |
| R-g-trait-3 | S3 | T92.16 | fixed | `ad9e66e7`; text paints through a trait in the core; second implementation over the baked face; kill fired on two shapes and passed on the third, read under load |
| R-g-trait-6 | S3 | T92.35 | fixed | `d7c081f0`; pacing is on plain durations in the core; a headless second host on the driver records 25 frames in 3000 ms, 0 under the injection |
| R-g-trait-7 | S3 | T92.32 | fixed | `ce76de0d`; a program carries its spawner and its retention; 3 spawns for 3 jobs, 0 with the install dropped |
| R-g-trait-8 | S3 | T92.23 | fixed | `19744566`; seven enums are non-exhaustive, the paint command is not, with the reason; a missing cursor row fails by name |
| R-g-trait-9 | S3 | T92.94 | fixed | `91af8d85`; a container written outside the framework used 6 hidden names, 0 with the wrapper kit; a static check holds it |
| R-g-trait-10 | S3 | T92.20 | fixed | `a1b38205`, `5b117774`; windowing and GPU back ends are features; a Vulkan-only build lists 0 GLES and 0 web features |
| R-g-trait-11 | S3 | T92.93 | fixed | `679c3e50`; a horizontal wheel line was lost; the event carries both axes in 16 B and a horizontal scroller reads its own |
| R-g-trait-12 | S3 | T92.46 | fixed | `e8ff8a51`; a window presents through the renderer trait with damage and resources; a toy renderer outside the crates draws the window frame, 0 bytes from headless |
| R-g-trait-13 | S4 | T92.25 | fixed | `d10cb86c`; a renamed dependency gave 9 errors; the derives take a crate path and are a default feature of the core |
| R-g-api-1 | S2 | T92.90 | fixed | `643d2336`; two hosts of one program read each other's rows through a thread-local; a row bind is lent the state; the grid kill was read under load |
| R-g-api-2 | S3 | T92.98 | fixed | `4caccd8a`; the derive refused a generic struct; a row generic over state builds under two types, +8 B over its concrete twin |
| R-g-api-3 | S3 | T92.62 | split | slider fixed at `8ffec13f` (a change handler, the frame 44.63 us against 84.32 polled, std tier only); range slider, strip, chooser, picker and text input still poll, open, T92.100 |
| R-g-api-4 | S3 | T92.92 | fixed | `40daaa34`; options read at run time did not build (E0597); a file picker lists three names read from a directory |
| R-g-api-7 | S2 | T92.23 | fixed | `e2e8da51`; a default showcase published 0 named tabs and a generic container; 18 tabs and a label now, with no widget-crate feature to forget |
| R-g-api-8 | S3 | T92.32 | fixed | `ce76de0d`; a palette keyed on state: 288 px in the dark accent on the click frame, 0 with the key not asked |
| R-g-api-10 | S3 | T92.20 | fixed | `a1b38205`, `df2c2ae5`, `598d9e15`; windowing, softbuffer and the font library are each a feature a consumer turns |
| R-g-api-11 | S3 | T92.99 | fixed | `c2db9281`; every handler is an optional field, and a lint names the seven controls nobody wired; 0 in the showcase |
| R-g-api-12 | S3 | T92.94 | fixed | `86ca797c`; the chapter's four signatures failed with 16 errors; the leaf and the frame are included from a fixture and compiled by the book |
| R-g-api-13 | S4 | T92.97 | fixed | `5aa6f87a`; every library crate has a description, a repository and a version beside each internal path |
| R-g-api-14 | S3 | T92.25 | fixed | `576a3b20`; a release window wrote a shot for the variable; the six hooks are a feature, 0 symbols without it, and such a build refuses 6 of 6 by name |
| R-g-text-1 | S2 | T92.10 | split | desktop half fixed at `ae56faae` (environment override found with fonts hidden); mobile paths fixed-unshown at `ae56faae`, first read is T92.50 |
| R-g-text-2 | S2 | T92.12 | fixed | `06b5b559`; three coverage questions parsed 3 faces and 57 MB, now 0 and 21 KB |
| R-g-text-3 | S2 | T92.11 | fixed | `15999616`; second window parsed 2-3 faces and 100% of the font heap, now 0 and 0%; hot: each face parsed once over 6 swaps |
| R-g-text-4 | S3 | T92.16 | fixed | `ad9e66e7`; a shell build without a font library exists: 9 crates, no fontdue |
| R-g-text-6 | S3 | T92.70 | fixed | `2ad89023`; the last of 70,000 lines read line 4,464; it reads 70,000 and the caret follows |
| R-g-text-7 | S3 | T92.71 | fixed | `b4de9765`; a glyph cache too small reset and fell back 3,586 times uncounted; its capacity is the program's and both are counted |
| R-g-text-8 | S3 | T92.13 | fixed | `781947a3`; face bytes held 2.06 file sizes above the parse under both text features, now 1.06 for a file and 0.06 for a shared buffer |
| R-g-text-9 | S3 | T92.70 | fixed | `2ad89023`; a mixed document held 2.39 cluster sizes per byte; 1.23 |
| R-g-text-10 | S3 | T92.69 | measured | `d5221a27`; the same measurement as R-g-widgets-3 |
| R-g-text-11 | S3 | T92.42 | fixed | `286e8898`; the same; the glyph record is 16 B where it was 24, 752 B less read-only data on each firmware |
| R-g-widgets-1 | S3 | T92.69 | fixed | `d5221a27`; seven widgets re-measured their text on still frames (Tabs 25, Pagination 45 calls); 0, through a folded-key memo |
| R-g-widgets-2 | S3 | T92.69 | fixed | `d5221a27`; a still 64 KB Markdown laid out in 192.97 us; 0.03 us |
| R-g-widgets-3 | S3 | T92.69 | measured | `d5221a27`; a paint draws 10,086 text commands for 224 visible spans, but culling them damaged 2,304 px more on half the steps; the kill fired, reverted |
| R-g-widgets-4 | S3 | T92.92 | fixed | `40daaa34`; a pick list of 20 held 16 in silence; capacity is the type's, and what does not fit is counted and linted |
| R-g-widgets-5 | S3 | T92.44 | fixed | `ae73aa30`; a leaf tree naming the tree, pagination and range slider did not build; it does, and a record firmware links |
| R-g-widgets-6 | S3 | T92.72 | fixed | `773fd412`; an open date picker allocated 33 times a frame; 0 |
| R-g-widgets-7 | S3 | T92.56 | fixed | `4b946e49`; rows were 26 to 30 px against a 44 px touch target; at touch density 1.75 every row is over 44 |
| R-g-widgets-8 | S3 | T92.23 | fixed | `e2e8da51`; a widget literal built with one feature set and not the other; the same answer both ways (fields private with setters, not as the plan wrote it) |
| R-g-widgets-9 | S3 | T92.72 | fixed | `773fd412`; a toast counting down three seconds woke the loop 180 times; once |
| R-g-widgets-10 | S3 | T92.70 | fixed | `2ad89023`; an inline text area kept a second buffer, 1,744 B; 968 B |
| R-g-widgets-12 | S4 | T92.72 | split | stepping rule fixed at `773fd412` (one rule for the three dropdowns, 0 allocations a step against 80); their layout, paint and hit tests stay three, open, T92.100 |
| R-g-widgets-13 | S4 | T92.72 | fixed | `773fd412`; the tick is two lines, and firmware text fell |
| R-g-robust-1 | S3 | T92.95 | fixed | `2f230292`; a program naming an address served 3 frames without asking; a run must set the variable, 0 frames otherwise |
| R-g-robust-2 | S3 | T92.95 | fixed | `2f230292`; five examples turned the agent on by default, 0 now; the copy reply returned the clipboard, not without the opt-in |
| R-g-robust-3 | S3 | T92.54 | fixed | `e411cc46`; a window with no display exited 101; it returns a platform error and exits 1 with the reason |
| R-g-robust-4 | S3 | T92.45 | fixed | `36c5d3bc`, `2b4b6e63`; the alloc tier's answer to an exhausted heap is recorded and stated: an abort, shown under a 64 KB cap |
| R-g-robust-5 | S3 | T92.96 | fixed | `ff9acd5e` (M102/T102.5): `Hot` keeps the library's pointer and hands the same one to `fulgurite_drop`; a side-tagged checking allocator in the reload crate's unit tests reads 0 foreign frees, 2 with the old take-and-give; the loader-side allocator rule is stated beside the library's |
| R-g-robust-6 | S3 | T92.71 | fixed | `b4de9765`; an 8192 square PNG peaked at 448 MiB; the limit is an argument and bounds the peak, 256 MiB |
| R-g-robust-7 | S4 | T92.48 | fixed | `9dde0daa`; a byte length wrapped on i686 and a 65536-wide canvas held 0 bytes on x86_64; refused where it wraps, checked at a 32-bit width |
| R-g-robust-8 | S4 | T92.96 | fixed | `d3655fdc`; a 1 GiB read was handed to the writing call; anything over 1 MiB is refused as oversized |
| R-g-robust-9 | S4 | T92.96 | fixed | `f4c0f161`; after an infinite dt the deadline read 0 ms and the next tick moved nothing; 70 ms, and the next tick shows a frame |
| R-g-robust-10 | S4 | T92.96 | fixed | `fbc650a5`, `2ee97456`; a NaN measurer left 6 of 6 states non-finite and the click missed; 0 non-finite, and the repair is counted and published |
| R-g-deps-1 | S2 | T92.20 | fixed | `a1b38205`; the narrowest build listed 12 Wayland crates of 91; an X11-only build lists 0 of 54 |
| R-g-deps-2 | S3 | T92.2 | fixed | `e2f4f28f`; profiles in the root manifest, `just profile-sizes` |
| R-g-deps-3 | S3 | T92.2 | fixed | `7ba41c55`; `simd` on a default build is SSE2, counted and re-measured |
| R-g-deps-4 | S3 | T92.97 | fixed | `8d6e635d`; licences failed with 383 errors and three advisories were hidden; all four checks pass over every feature |
| R-g-deps-5 | S3 | T92.24 | split | local tier fixed at `455e6130` (144 cross-target type-check rows in `just ci`, a planted error fails by name); hosted jobs open, T92.97 |
| R-g-deps-6 | S3 | T92.25 | fixed | `0f3b6ddb`; the same: a CI leg builds the shell as a consumer dev build does, 740 of 740 on its first run |
| R-g-deps-7 | S3 | T92.22 | fixed | `df2c2ae5`; softbuffer is optional: 96,848 B and 4 crates leave a GPU-only build |
| R-g-deps-8 | S3 | T92.97 | fixed | `9af90a78`; 0 of 46 packages stated a rust-version; 46 of 46 |
| R-g-deps-9 | S3 | T92.97 | fixed | `5aa6f87a`, `9aa487e5`; 22 licence files and 41 metadata problems missing; 0, held by a static check with six plants |
| R-g-deps-10 | S4 | T92.97 | measured | `8d6e635d`; the portal back end adds 37 crates over the window with a11y, gtk3 adds 10; gtk3 kept and its advisories accepted in deny.toml (D12) |
| R-g-deps-11 | S4 | T92.97 | fixed | `9daba010`; six crates' versions were written in several manifests; once, in the workspace, with one version each of the coupled pairs |
| R-g-critic-1 | S2 | T92.1 | fixed | `39834d97`, `879959be`; desktop half by `just compare`; embedded half against LVGL under qemu (results-competitive section 9): flash 49,804 against 106,450, a label change 209 px against 378 |
| R-g-critic-2 | S3 | T92.31 | fixed | `d7b555e9`; no deferred-work module below std before; a firmware timer fires 25 times in 3000 ms under qemu |
| R-g-critic-3 | S3 | T92.33 | decided-against | `cc248e03`; D13: the claim is withdrawn in rustdoc, the book and the handoff; two tests pin the limits; the milestone is queued in §5 |
| R-g-close-1 | S4 | T92.45 | measured | `3b470a9a`; T92.3 probe, clean: thumbv6m builds and links; +2,630 B without an FPU |
| R-g-close-2 | S4 | T92.45 | measured | `3b470a9a`; T92.3 probe, clean: riscv32imc builds and links; not runnable here |
| R-g-close-3 | S4 | T92.24 | measured | `3b470a9a`; T92.3 probe, clean: Windows type-checks, 21 of 21 |
| R-g-close-4 | S4 | T92.24 | measured | `3b470a9a`; T92.3 probe, clean: macOS type-checks, 21 of 21 |
| R-g-close-5 | S3 | T92.24 | fixed-unshown | `455e6130`; dialogs failed for iOS and Android inside rfd; it type-checks on both, nothing ran on a phone |
| R-g-close-6 | S3 | T92.20 | fixed | `a1b38205`; agent with a11y exited 101; it builds, and so does every feature at once |
| R-g-close-7 | S4 | T92.67 | measured | `3b470a9a`; T92.3 probe, clean: Xephyr delivers VisibilityNotify |
| R-g-close-8 | S4 | T92.49 | measured | `3b470a9a`; T92.3 probe, clean: thumb C toolchain installed, D16 met |
| R-g-close-9 | S4 | T92.24 | measured | `3b470a9a`; T92.3 probe, clean: weston headless installed, D17 met |
| R-g-close-10 | S4 | T92.49 | measured | `3b470a9a`; T92.3 probe, clean: fwq runs under qemu |
| R-g-close-11 | S4 | T92.50 | measured | `3b470a9a`; T92.3 probe, clean: KVM usable, SDK complete, not on PATH |
| R-g-close-12 | S4 | T92.24 | measured | `3b470a9a`; T92.3 probe, clean: mdbook and lavapipe present |
| R-g-close-13 | S3 | T92.100 | measured | M102/T102.1, 2026-12-15: bisected from `d1e17a39` (the first commit whose locks match): layout +5.15 µs and +paint +7.10 µs at 3,000 rows are spread across M80 to M82's line height, ellipsis, shaper and fill table, 1 to 3 µs each, so no commit carries half the step and K102.1 cannot be met (`docs/results-measured-regressions.md`, T102.1) |
| R-g-close-14 | S4 | T92.101 | fixed | `e31243a2`; every M92 verdict names the machine its figures were taken on (an i9-14900K); the owner has not confirmed when it changed. *(Note, M100/T100.40: the owner confirmed on 2026-11-22 that the CPU was replaced a few days before 2026-11-18; figures from 2026-11-18 on are the i9-14900K's, `docs/results-competitive.md` §8.)* |
| R-g-close-15 | S3 | T92.30 | fixed | `b4802955`; a wrapper that did not forward read 1842 px differing; the hook is required, the wrapper no longer compiles |
| R-g-close-16 | S3 | T92.43 | fixed | `74c17130`; both walks paint under the scale wrapper and the stream goes through recording |
| R-g-close-17 | S3 | T92.16 | fixed | `ad9e66e7`; a backend told nothing kept its face (320 px against 298); the setter takes an option |
| R-g-close-18 | S3 | T92.13 | fixed | `781947a3`; four sources over one static face held 4.00 copies, now 1.00 per process (owned by decision, not zero) |
| R-g-close-19 | S4 | T92.100 | fixed | `c774e464` (M102/T102.14): windows-rss opens the list again; a second window +1.3 MB software, +5.4 MB GPU, K89b's share 23% (`docs/results-windows.md`) |
| R-g-close-20 | S3 | T92.91 | fixed | `605b5ca1`, `a84cf264`; the request queue and the std host input queue are the program's: a burst of 200 lost 136 at the fixed 64, 0 at 256 |
| R-g-close-21 | S3 | T92.99 | fixed | `d23711b0`; the derive refused a timer key; a derived application applies a 120 ms timer 25 times in 3000 ms |
| R-g-close-22 | S4 | T92.69 | measured | `d5221a27`; a missing codepoint costs 1,008 ns to re-measure against 348, and a still frame measures neither; no memo built |
| R-g-close-23 | S4 | T92.100 | fixed | `281e4b0c` (M102/T102.6): `FaceBuffer` boxes the bytes, so the table's weak reference keeps two words and the copy goes with its last user; `font_heap.rs` reads 1,048,720 B -> 128 B after a dropped 1 MiB face, no lookup since |
| R-g-close-24 | S3 | T92.43 | decided-against | `74c17130`; the one firmware that paints through the wrapper retains with streaming and needs every observation; the others link none |
| R-g-close-25 | S3 | T92.45 | measured | `589a8548`; M102/T102.8 built the steps behind a feature: every firmware +0 B, since none runs on the driver, and the driver twin -976 B; K102.3 fired, nothing shipped |
| R-g-close-26 | S3 | T92.94 | fixed | `05036c93`; the page colour follows the state, and the desktop theme is an event |
| R-g-close-27 | S4 | T92.96 | fixed | `d5e657a5`; with a 23 ms host delay the wall-clock gaps failed; the video job takes a clock, and on the stepped clock every gap is 100.000 ms |
| R-g-close-28 | S4 | T92.96 | fixed | `4f5fe0fd`; two builds ran after the first leg; 0, every leg built first |
| R-g-close-29 | S3 | T92.100 | measured | `2d64e727`; re-read at load 2.6 to 3.4 (LOADED): the text seam's damage row 69.85 inside its parent's 67.50 to 74.90; the kill holds |
| R-g-close-30 | S4 | T92.99 | fixed | `ce8c9aee`; a wrapper publishing its padded slice passed; a static check with two plants names it |
| R-g-close-31 | S4 | T92.60 | fixed | `705c7a63`; the grid bench has scroll rows; T92.90's layout rows re-read inside the spread |
| R-g-close-32 | S4 | T92.99 | decided-against | `d5688e59`; intended, and an existing lint already fires on the strip's content; a test holds it |
| R-g-close-33 | S2 | T92.25 | fixed | `8f68abd8`; the tray gate read 3,301,048 B against 3,300,000; the owner put the decorations back in the default, and it reads 3,281,768 B with the bound unchanged |
| R-g-close-34 | S4 | T92.80 | fixed | `e411cc46`; a window with no display exits 1 with the platform's reason; no standing gate |
| R-g-close-35 | S3 | T92.96 | fixed | `e1bf8162`; the scroll view published no clip, offset or action and left row 11 unhidden; it publishes all three, hides row 11, and a scroll request scrolls |
| R-g-close-36 | S3 | T92.96 | fixed | `549a85b5`; rows advertised 12 actions and 2 were routed; rows advertise only what is routed, 2 of 2 |
| R-g-close-37 | S4 | T92.96 | fixed | `6b7916c5`, `facad252`, `6e86c7f8`; two instance ids collided in both builds and 50 of 55 nodes took a text set-value; ids assert every field in every build, 55 of 55 |
| R-g-close-38 | S3 | T92.96 | fixed | `92ad0b58` (M102/T102.3): `Node::arena_rows` behind `observe`, a finding keyed with its row; W1013 and W1014 per row |
| R-g-close-39 | S3 | T92.47 | fixed | `7922d210`; a wrapper forwarding the old render was asked for 9,600 px where the region is 3,844; the trait has one method |
| R-g-close-40 | S3 | T92.56 | fixed | `4b946e49`; the shot drew with the shell canvas; it draws with the program's renderer, 0 of 51,200 px differ |
| R-g-close-41 | S3 | T92.96 | fixed | `e2800751`; the edit walk panicked inside the segmentation crate; the offset is snapped to its character |
| R-g-close-42 | S4 | T92.72 | fixed | `60a83899`; a pill shadow read 84 bytes off the reference in both canvases; 0, and the device parity stays 0 |
| R-g-close-43 | S3 | T92.100 | measured | `8889b060`; re-timed three times; one row read one print unit over on a function with byte-identical code, ruled not a firing; every changed row inside |
| R-g-close-44 | S4 | T92.94 | fixed | `5fd0aab7`, `083d6ada`; the stylesheet include follows a renamed core, and the sheet is read both ways |
| R-g-close-45 | S4 | T92.96 | fixed | `12872ba8`; a release window with the frame-report variable panicked; it refuses it, 7 of 7 variables |
| R-g-close-46 | S4 | T92.94 | fixed | `a9c5fa0b`; the core docs build on the alloc tier, and a recipe builds them |
| R-g-close-47 | S3 | T92.95 | fixed | `5f070714`; an agent press got the desktop clipboard back through the tree; with an endpoint served, application clipboard reads are refused unless the run opts in |
| R-g-close-48 | S3 | T92.66 | fixed | `aac701c8`, `feaca709`; a caret on a device sent 76,800 px; the streaming retention aligns a length change, 7,653 (bound 7,680) |
| R-g-close-49 | S4 | T92.96 | fixed | `c52d8e95`, `f84a3cd4`; one node of 129 answered another kind than its seed; every node answers its seed's kind, and a test holds the crate to it |
| R-g-close-50 | S4 | T92.45 | fixed | `927973ca`; a leaf text area took the desktop keys; behind the editing feature, 3,094 B of text and 2,188 B of read-only data off a one-area firmware |
| R-g-close-51 | S4 | T92.100 | fixed | `c354df9a`; the core rustdoc on the leaf tier had 30 unresolved links; 0, and check-extra builds it |
| R-g-close-52 | S4 | T92.100 | fixed | `5286621f` (M102/T102.13): 13 scripts, not 7; every leg's binary is built first (`scripts/live/leg_bins.sh`), hot-window-drive builds from a snapshot, and `check_builds_before_legs.py` in `just static` read 13 of 18 red, 0 after |
| R-g-close-53 | S3 | T92.100 | fixed | `61d44a5a` (M93/T93.3): the consumer caps the window (`Repeat::with_window_cap`) and reads its exact worst case (`Repeat::heap_bound`); 4,096 rows aborted, capped at 170 rows the frame completes at 31,364 B, the bound to the byte; uncapped still aborts, the policy |
| R-g-close-54 | S4 | T92.50 | fixed | `73b80c28`; clippy with warnings denied failed on every Android target inside std's thread-local expansion; allowed on Android only, with the reason |
| R-g-close-55 | S2 | T92.54 | open | T92.50, T92.54: an Android activity relaunch hangs the window; winit 0.30 and its master drop the destroy event; the owner decided on 2026-11-22 to leave it documented for now, neither a patched winit nor GameActivity |
| R-g-close-56 | S2 | T92.50 | fixed | `4a087d52`; one device-wide property switched on the endpoint of every fulgurite app; one property per package, cleared by the drive |
| R-g-close-57 | S2 | T92.95 | fixed | `50ff01f3`; under load a journal read queued behind a click answered from the frame before it (12 of 40 reads empty); reads draw the owed frame first, 0 of 40 |
| R-g-close-58 | S4 | T92.100 | fixed | `d0305c17` (M102/T102.18): reproduced 1 of 40 (loaded); a standing W1003 on every open sheet, because the veil clipped its bleed without answering `clips_children`; `veil_clips.rs` red 2 and 1, green 0 and 0 |
| R-g-close-59 | S4 | T92.53 | fixed | `38119288`; the content rect began under an invisible action bar (275 px against 128); the example names a theme without one |
| R-g-close-61 | S4 | T92.82 | fixed | `bac37f04`; the cause was ours: a debug flag put the WGSL source language into SPIR-V; dropped on Android, and the GPU draws on the emulator |
| R-g-close-62 | S4 | T92.100 | fixed | `7aca0df5`; clippy on the Android test targets read 10 errors; 0, and a recipe holds it |
| R-g-close-63 | S4 | T92.100 | not-reproduced | `2d64e727`; re-read LOADED: the narrowed frame 37.95 against 38.80, paint 31.07 against 31.92 |
| R-g-close-64 | S3 | T92.72 | fixed | `8ffec13f`; a polled value reached its label a frame late; the bindings run again when the hook says it changed |
| R-g-close-65 | S4 | T92.100 | measured | `cd910692`; the 1,904 B is the memmove the copy links for the first time, plus 252 B of start code; nothing to change |
| R-g-close-67 | S3 | T92.100 | fixed | `e119ecbe`; the measurer kept 184,025,068 B after its text area was dropped; 172 B, or 253,924 B under complex shaping |
| R-g-close-68 | S3 | T92.72 | fixed | `8ffec13f`; an arrow key consumed by the focused node never reached the action route; it does |
| R-g-close-69 | S3 | T92.72 | fixed | `60f108f5`; GIF offsets were u32 and wrapped (byte 2,105,032,700 for 6,399,999,996); usize, and an image too large to index is refused |
| R-g-close-70 | S3 | T92.81 | split | the GL half fixed at `6e066383` (M93/T93.2: a refusal under Auto starts only Vulkan, GL instances 1 to 0, idle VmRSS 136.5 to 76.4 MB); the Vulkan half measured: 57.5 MB over software is the Vulkan adapter listing itself, since lavapipe stays loaded after the instance drops (`docs/results-gpu.md` §5) |
| R-g-close-66 | S3 | T92.82 | fixed | `5cd816a5`, `489c3e75`; the GPU leg read 208.5 presents a second (bound 75); with no rate every backend waits 60 Hz, 55.4 |
| R-g-close-71 | S3 | T92.82 | open | M102/T102.19 (2026-12-17): the drive's, not upstream's. Android's dispatcher drops a tap during the activity's opening transition and names the drop three ways; the drive knew one. Instrumented copies of winit and android-activity showed the tap never reached the queue, overturning the known-limit ruling of 2026-12-16 before any upstream report. Fixed by the drive commit after `36ca34e0` (the status moves with its SHA): 0 of 40 on the Vulkan GPU, half under load, against 15 of 40 |
| R-g-close-72 | S4 | T92.100 | fixed | `3cc32716`; a reply handed over as the window ended reached the wire as 0 B; the transport is drained, the full reply arrives |
| R-g-close-73 | S4 | T92.100 | fixed | `6cbbc9eb`; the consumers record launched a build that size no longer made; it reads the build that exists |
| R-g-close-74 | S3 | T92.100 | fixed | `a0df46bb` (M93/T93.0): nothing was deferred; the click presented inside its own agent request, which `app.presents` did not count; red: "in the request 0 (want 1)" on a quiet machine; it counts `in_requests` now |
| R-g-close-75 | S4 | T92.100 | not-reproduced | M102/T102.15, 2026-12-15: 0 SIGSEGV in 40 runs of `downlevel` alone (20 quiet, 20 under 64 busy loops, core dumps on) |
| R-g-close-76 | S4 | T93.1 | fixed | `06cb46e0` (M102/T102.11): `run`'s tail is `ended`, and a unit test holds a reply in flight |
| R-g-close-77 | S4 | T62.0 | fixed | `ff2c00bc` (M97a, R-k-close-12): every test in `font_coverage.rs` holds one lock, shown red there as an order (13 maps looked for against 3, 3 faces parsed against 0); found already fixed by M102/T102.12 |
| R-g-close-78 | S4 | T62.6 | not-reproduced | M62/T62.6: showcase with agent failed clippy since c2db9281; M102/T102.0 re-ran `cargo clippy -p showcase --features agent -- -D warnings` at `00e49034`, clean; the fixing commit was not looked for |
| R-g-close-79 | S4 | T62.6 | fixed | M102/T102.2 `a77ca33c`: the two tests moved to fixtures/reload-tests, which names `reload` on core and the widgets; `just core-all-features` (check-extra) holds it, red with the old placement (4 errors) |
| R-g-close-80 | S3 | T92.81 | split | fixed `d211897e`: `just gpu` runs the GL-alone case under Mesa's EGL where NVIDIA's is installed, and the test draws as well as names (red with indirect-call validation off: 0 of 64 px); measured: NVIDIA's GL is wgpu-hal 30's 3.3 core context (GLSL 330, no storage buffers), a known limit until wgpu asks for more |
| R-g-close-81 | S4 | T92.1 | fixed | 2026-11-28, `bd3fb1b8`: `just compare` puts a GL or wgpu arm's idle RSS in the GPU's column only when `nvidia-smi pmon`/`--query-compute-apps` lists the arm's pid on all three launches (`measure.sh` `MEASURE_ON_CARD=1`); otherwise the row reads "not on the card" with the figure beside it (`rss_offcard`). Red on `:73` with the old gate: Qt 96.9, GTK 209.0, Slint 121.0 MB recorded as the GPU's; green: all three "not on the card" (0/3), iced's 213.8 MB kept; with `NVIDIA_SMI=false`, iced goes "not on the card". The owed desktop figures are in `docs/results-competitive.md` §8 (`04ef5ba3`) |
| R-g-close-82 | S3 | T92.100 | fixed | 2026-11-28, `9d6a77b1`: instances are created under a process-wide lock (`INSTANCE_LOCK`), creation only. Red with the lock removed: `tests/instance_race.rs` 20, 20, 19 of 20 child processes crashed (four threads opening and dropping six instances each); `tests/downlevel.rs` 52 of 200 SIGSEGV. Green: 0 of 20 in four runs, `tests/downlevel.rs` 0 of 200. Lavapipe alone never crashed, so R-g-close-75 is not shown to be the same (`docs/results-gpu.md`, "Instances are created one at a time") |
<!-- ledger:end -->
