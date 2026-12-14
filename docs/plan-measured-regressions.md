# M101: the two regressions T100.41 measured

> **Written 2026-12-13.** M100/T100.41 measured speed, embedded and mobile
> again after M100's close (`a6c45244`) and left **two open items for the
> next round**, outside Q9's cap by T100.41's rule. This plan covers both.
> **M101a** handles the sizes: the default desktop's `.text` and the
> Android package are over their ceilings. **M101b** handles the three
> stage rows of the frame arm that fail the timing rule. Each half finds
> the commits that caused the growth before it changes any code, removes
> what is accidental under a kill rule written first, and gives what is
> left to the owner to rule on. **No ceiling moves without an owner
> ruling.** **Q1–Q6 DECIDED 2026-12-13, all as recommended** (§4); the
> owner set `kernel.perf_event_paranoid=1` the same day, so instruction
> counts are available. **The one ceiling moved, by the owner's ruling
> of 2026-12-13:** the frame arm's `+paint +observe` median at plus 15%
> beside `6cbbc9eb` (T101.10).
> **M101a and M101b DONE 2026-12-14: `just ci-verify 0ccb4b0a` green**
> (40 steps, 0 failed, 0 skipped), one record for both. **T101.12 done
> 2026-12-14** at `1b70adcf`: every size and timing holds, the frame arm
> judged pinned on the owner's ruling of the same day; `+paint +observe`
> at 100 rows (`agent` builds only, +12.5 to +18.5%) is covered by the
> row's ceiling, the owner's ruling of the same day
> (`docs/results-competitive.md` §8, "T101.12").
> **Base: `2f242306`**, M100's last commit (K2's milestone base, M95/T95.12).

## 0. Where it stands

The figures are stated once, in their results docs. This plan cites them.

- **Sizes** (`docs/results-consumers.md`, "At M100's close"):
  - The default desktop's `.text` is **2,938,214 B**, over its ceiling of
    2,916,422 B by **+21,792 B**.
  - The Android package is **930,147 B**, over its ceiling of 869,369 B by
    **+60,778 B**. Its library grew from 2,281,880 to 2,421,056 B.
  - **Both are one growth.** Built at every milestone close from
    `c2f8a505`, the two numbers move at the same closes: mostly M62, M64
    and M94–M98, then M99, with little anywhere else. That code is in the
    shared crates every consumer links. No single commit has been named.
- **Speed** (`docs/results-competitive.md` §8, "T100.41"). Beside
  `6cbbc9eb`, at 3,000 rows:
  - `pump (Host)` is **+4.3%**, which holds.
  - `+paint +observe` is **+19.3%**, `+render (damage)` **+18.3%**, and
    `+paint` **+9.9%**, which passes by 0.1 point. At 1,000 rows `+paint`
    is +11.9%.
  - The per-close table puts the growth in **three steps with no drift**
    between them:
    - **M63:** `+paint` +12%, and the pump +4 µs;
    - **M98:** `+render (damage)` +7%;
    - **M99:** `+paint +observe` +8%.
- **Why two gates stayed green while the sizes grew:**
  - **The desktop gate is a ratchet.** `scripts/check_minimal_size.sh`
    holds `examples/minimal` to **±2% of a headline**, and the headline
    is re-recorded each time the gate fires (`docs/results-embedded.md`,
    "The desktop size is gated now"). M62 to M64a moved it +51,232 B in
    steps that each stayed inside 2%. Today the binary is +1.08% over
    the M64 headline, so the gate is green, while the absolute ceiling
    in `results-consumers.md` is exceeded. That ceiling is judged only
    by `just consumers`, which is a recipe.
  - **Nothing gates the Android package at all.** `just mobile-drive`
    builds the package and drives it, but never reads its size.
  - This is the third failure shape in AGENT.md, "the gate never runs",
    applied to a quantity that is **deterministic**. A size depends on
    neither load nor the clock, so nothing prevents it from being judged
    in `just ci`.
- **This machine cannot count instructions today.** `perf_event_paranoid`
  is 4, `perf stat -e instructions:u` is refused, and valgrind is not
  installed. M97d recorded the same thing (`docs/results-costs-m97d.md`).
  Q1 asks the owner to choose. Until then, M101b bisects on the thread's
  CPU clock, with the arms interleaved (§1 rule 4).

## 1. The protocol every task follows

M100's protocol (`docs/plan-review-fixes-fc924cb5.md` §1) applies
unchanged: red before green, the injection in the commit body, `just
static` before every commit, docs in the same commit, a commit pair of
`fix` then `docs(...)` where a ledger cites it, and `just ci` before a
half is called closed. These rules are added:

1. **Attribute before changing anything.** No trim and no fix lands
   until T101.0 (sizes) or T101.6 (speed) has named the commit or the
   symbols it targets. The results doc records what that step found,
   including the steps it could **not** pin to one commit.
2. **Each fix has a kill rule written before it is built** (§2). A fix
   whose kill rule fires is recorded as measured and does not ship. The
   written fallback is tried only where the task names one.
3. **Nothing a user can see may change.**
   - A size trim or a speed fix leaves every golden and the catalogue's
     renders byte-identical.
   - It leaves `just widget-drive` green under both strategies.
   - It must not add more than K4 (550 B on `firmware_interactive`,
     `just firmware-delta <parent>`) to any firmware.
   - A fix that needs a visible change is not this plan's. It goes to
     the owner as a question.
4. **Bisects are measurement recipes, not gates** (the owner's rule,
   2026-11-21).
   - **With instruction counts** (Q1 (a) or (b)): a step is judged
     against a **placement control**, a twin build of the parent with an
     inert change. M94d saw an inert change move unrelated arms by 140k
     instructions. A step is blamed only if it moves its row by more than
     twice the control's movement.
   - **On the CPU clock:** each step is the frame arm's binary at the two
     commits, interleaved run by run, eight runs a side, `<bin> <n> 200`
     as `competitors.sh run` invokes it. A commit is blamed when its
     median moves the row by at least half of that milestone's step. The
     two T100.41 sessions agreed within 4 points, and the smallest step
     is 7%, so a half-step threshold separates the two cases.
   - Either way the result is a commit, and its numbers go in the
     results doc.
5. **A ceiling moves only on an owner ruling**, recorded where the
   ceiling is defined, with the attribution table beside it. This
   follows the precedents of K90c (`e446ea2`) and the `examples/minimal`
   re-record at M64b.
6. **Final verdicts use T100.41's method.** The speed rows are judged by
   the timing rule beside `6cbbc9eb`, the sizes against the recorded
   ceilings. That happens in T101.12, not in `just ci`.

## 2. The tasks

### M101a — sizes (first)

**T101.0 — the attribution table.** *(Measurement; builds nothing that
ships.)*

- **What to build.** A recipe, `just size-diff <base> [head]` in
  `scripts/size_diff.sh`, builds the same consumer at both commits and
  folds `.text` symbol bytes by crate and by symbol (`nm --size-sort -C`
  on a build with symbols, as `check_minimal_size.sh` already does on a
  failure). It prints three things:
  - the crates that grew, largest first;
  - within each crate, the symbols that grew;
  - for any generic that grew, the number of instantiations at each
    commit, so a duplicated monomorphisation shows up as a count, not as
    a guess.
- **Which builds:**
  - `examples/minimal`: `-p minimal --release` alone, as its gate builds
    it;
  - the mobile library: the `cargo apk build -p mobile --lib --release`
    library, the build `just consumers size` measures.
- **Range.** `c2f8a505` against `2f242306`, then each close in
  `results-consumers.md`'s table against the one before it.
- **Refusal.** The recipe refuses when either side fails to build, and
  names that side. A diff against a stale binary is the shape M92 found
  in `scripts/lib/firmware.sh`.
- **The record.** Each growth row in M101's results doc (`results-measured-regressions`, which T101.0 creates)
  is classified as one of:
  - **capability**: a milestone shipped it on purpose;
  - **duplicated instantiation**;
  - **leaked**: code only a debug, `observe`, `a11y` or `reload` build
    should carry, present in a release default build;
  - **table**: data, such as Unicode properties, linked more than once.
- **First lead.** At M64b's re-record, `smallvec` was **358,284 B** of
  code, the third-largest crate after `core` and `alloc`
  (`docs/results-embedded.md`, "The desktop size is gated now"). Code
  bytes in a container crate are instantiations, not the container, so
  T101.0 counts them first.
- **Shown working.** Before T101.0 is trusted, the recipe is run over a
  known change: M64b's T64.12 (+6,016 B by the record). It must name that
  commit's symbols and come within 10% of the figure.

**T101.1 — the profile, as a fact.**

- **What.** `cargo apk build --release` uses Cargo's default `release`
  profile: opt-level 3, no LTO, 16 codegen units. Every consumer ceiling
  was measured under that profile. T101.1 records the APK and the default
  `.text` under the `size` profile beside it (`just profile-sizes`'
  columns), for information only.
- **This is not a recovery.** Switching the profile a ceiling is judged
  on changes the measuring stick, not the code, so it recovers none of
  the growth. Whether a consumer should ship on `size` is Q4.

**T101.2 — the trims, one commit each.**

**The list, from T101.0** (`docs/results-measured-regressions.md`,
"Classified"):

- **T101.2a.** Pack `ucd::GCB` and `ucd::INCB` (generated by
  `scripts/gen_ucd.py`) into one `u32` per boundary, `(start << 4) |
  class`, with gaps written as class 0 and the lookup a `partition_point`.
  Expected: −11,748 B of `.rodata` in each consumer, and 0 B of `.text`.
  `crates/fulgurite/tests/ucd.rs` still holds the tables to its
  independent oracle.
- **T101.2b.** Drop `#[inline]` from `Patch::apply_to` and from
  `fulgurite_winit::translate::window_input`. Expected: −2,715 B of
  `.text` in each consumer, the copy per codegen unit gone.

**K101.1 is judged per section.** A data trim (T101.2a) must shrink
`.rodata` in both consumers. A code trim (T101.2b) must shrink `.text` in
both. Each must reach half of its expected bytes.

- **Scope.** One task per waste row T101.0 classified as duplicated,
  leaked or table. The task list is written into this section when
  T101.0 lands, before any trim is built, with each row's expected bytes.
- **Kill rule K101.1, for every trim:**
  - it shrinks both the default `.text` and the mobile library, by at
    least half of what T101.0 expected for its row;
  - §1 rule 3 holds: renders byte-identical, the drives green, no more
    than K4 to any firmware;
  - the frame arm's `pump (Host)` gets no slower than +2%, interleaved
    beside the parent. A smaller binary bought with a slower frame is
    the trade this plan does not make on its own authority.
- **Gate.** A trim that removes a leak also gets a gate that would have
  refused the leak, in the style of `check_minimal_size.sh`'s symbol
  counts. The gate is shown red by re-introducing the leak.

**T101.3 — consumer sizes in `just ci`.** *(The gap's fix; Q5.)*

- **What.** `scripts/check_consumer_sizes.sh` holds two absolute ceilings
  stated in `docs/results-consumers.md`'s table:
  - the default desktop's `.text`;
  - the Android library and package.
- **How it judges.**
  - It fails above a ceiling. On a failure it prints T101.0's per-crate
    table against the commit the ceiling was set at, so the growth is
    attributed in the failure itself.
  - It does **not** re-anchor itself. This is the difference from the
    ±2% ratchet, which `check_minimal_size.sh` keeps for its own job
    (catching a stale headline in either direction).
- **Where the package comes from.** The package is read from the build
  `just mobile-drive` already makes in the live step, so no extra
  Android build is added to CI. Where the drive's build is unavailable
  (no `/dev/kvm`, no `cargo-apk`), the check exits 77 like the drive. A
  skip fails unless allowed, by M43's rule.
- **Shown working:**
  - red with a planted growth, for example a plant like
    `minimal-size-a11y.sh` that turns on a feature known to add bytes;
  - green on the tree as it is, after the ruling (T101.5) has set the
    ceilings;
  - `check_static_plants.sh` lists the plant.

**T101.4 — each close prints its growth.**

- The `ci-verify` record prints both consumer sizes against the
  milestone's base (the `**Base:**` marker K2 already reads).
- A milestone that adds 6 KB therefore says so in its own close record,
  even while the ceiling still holds.
- This is a line in the record, not a gate.

**T101.5 — the ruling on what remains.** *(Q2.)*

- After the trims, the growth left is capability that milestones shipped
  on purpose.
- The owner rules on the ceilings, with T101.0's table beside them.
- The ruling and the table are recorded in `results-consumers.md`, where
  the ceilings are defined.
- T101.3's ceilings are then set from the ruling, and M101a closes.

### M101b — the frame arm's stage rows (beside M101a)

**T101.6 — the bisect recipe.**

- **What.** `just stage-bisect <good> <bad> <row>`, in
  `scripts/stage_bisect.sh`, runs `git bisect run` over worktrees under
  `target/` (never `target/ci`).
  - It builds the frame arm's observe build at each step.
  - It judges by §1 rule 4: instruction counts if Q1 made them available,
    the interleaved CPU clock otherwise.
  - It prints the measured quantity beside the threshold at every step.
- **Refusals.** A step whose arm fails to build is reported, not skipped.
  `git bisect skip` would hide a range.
- **Shown working.** It is run over a step whose cause is known before
  it is trusted: the `fix(T100.41)` commit `8fc559a8` against its parent,
  over the vello arm. That arm does not build at the parent, so the
  recipe must refuse there and say so. Then, on the frame arm, a planted
  slowdown (a spin added to `+paint`'s closure in a scratch commit) must
  be named as the culprit.

**T101.7 — three bisects.**

| step | range | row |
|---|---|---|
| M63 | `37d8f21a`..`2bd17701` | `+paint` (and the pump's +4 µs) |
| M98 | `4259113b`..`7bbd0fbe` | `+render (damage)` |
| M99 | `7bbd0fbe`..`d2dba34f` | `+paint +observe` |

- **The record.** Each named commit goes in
  M101's results doc, with its numbers and the
  mechanism its diff shows.
- **A step that splits across several commits is recorded as split.**
  It is not attributed to the largest piece alone (M29/T29.5's lesson: a
  real number attributed to the nearest plausible mechanism).
- **The candidate mechanisms below are T100.41's reading of the
  milestones, not findings.** T101.8 to T101.10 are written against them
  and are rewritten if T101.7 names something else.

**T101.8 — M98's `+render (damage)`.**

- **Candidate.** M98d makes every raster draw nothing for a non-finite
  command or clip, which is a check on each command, on every raster,
  every frame.
- **Fix, if T101.7 names it.** Check once per command per frame, where
  the command is read, rather than inside a band or span loop. Or, if
  every path to a raster goes through a list the framework built, check
  once when the command enters the list.
- **Precondition for moving the check to list entry.** T101.8 first
  enumerates the paths by which a `Cmd` can reach a raster without
  passing through `DisplayList`'s constructors: public variants, the
  `Painter` seam, replay. This uses the source index (`tools/source-index`).
  If any path exists, the check stays per command, and the fix may only
  hoist it out of loops.
- **Kill rule K101.2:**
  - `+render (damage)` is back within the timing rule beside `6cbbc9eb`
    (median at most +10%, p90 at most +25%) at 3,000 and 1,000 rows;
  - M98d's non-finite tests stay green on every raster;
  - one new test hands a raster a non-finite command by every path the
    enumeration found, shown red with the check deleted.

**T101.9 — M63's `+paint`.** *(Q3.)*

*T101.7 named another mechanism, so the candidate below is not what
was built: §7 and the results doc's T101.9 say what was.*

- **Candidate.** `Style` grew from 84 to 108 B on a host
  (`docs/results-style-capabilities.md`), so the paint walk reads 28%
  more bytes per node. The shadow's offset and colour are among the new
  fields, and almost no node sets them.
- **Fix, if T101.7 names it.** Move the rarely set fields to a cold side
  store that only nodes setting them pay for.
- **This is a layout change** to `Style`, `Patch` and the cascade, and it
  touches every firmware. So **T101.9a is a design note first**, in the
  results doc, with three parts:
  - the bytes per node it would save on a host and on the target;
  - the firmware delta;
  - which fields move.
  The owner rules on it (Q3) before T101.9b builds anything.
- **Kill rule K101.3:**
  - `+paint` is within the timing rule beside `6cbbc9eb` at both row
    counts, and the pump does not get slower;
  - RAM per 100 nodes is no worse on the target (D4's print);
  - `firmware_interactive` grows by no more than K4;
  - every golden is byte-identical.
- **Fallback.** If K101.3 fires, record the result as measured and put
  the step to the owner.

**T101.10 — M99's `+paint +observe`.** *(Q6.)*

- **First, establish one fact:** is the `observe` walk compiled into any
  build a user ships? `a11y` is the candidate to check: it is off by
  default and the showcase opts in.
  - **If no shipped build reaches it,** the cost falls only on the agent
    and dev builds. T101.10 records it as measured, and the owner rules
    (Q6).
  - **If a shipped build reaches it,** it is fixed like T101.8, with
    **kill rule K101.4**: `+paint +observe` within the timing rule beside
    `6cbbc9eb`; M99a's `damage_covers.rs` and container signing stay
    green.

**T101.11 — the stage rows' future.**

- The stage rows stay in the measurement round. They are not added to
  `just ci`: a timing is not a gate (§1 rule 4).
- `just compare` is run at every milestone close and its block
  re-written, so a step is caught at its own close instead of three
  milestones later.
- This is a line in AGENT.md's close checklist, which `ci-verify` does
  not enforce. T100.41 found M63's step six milestones after it landed.

### M101's close — the measurement round again

**T101.12.** After M101a and M101b have closed, run T100.41's recipes
again: `just compare`, `just consumers count size rss latency
first-frame`, `just mobile-drive` and `just compare-embedded`. Use the
same baselines (`6cbbc9eb` for the frame arm, `c2f8a505` for the
consumers) and the same rules. Write the results into R9's §2 addendum as
a dated line. Like T100.41's, its docs land after the last `ci-verify`,
with their own SHA.

## 3. Order and closes

- **M101a goes first.** It is deterministic and quicker to settle, and
  it adds the gate (T101.3) that stops the size growth from recurring.
- **M101b runs beside it.** Its bisects need the machine for long
  stretches, so it never runs alongside a CI run (M86's lesson: a
  reading taken beside CI was retaken).
- **Each half closes on its own `just ci-verify`**, and its queue entry
  cites that SHA. M101a cannot close before T101.5's ruling, because
  T101.3's ceilings come from it.
- **Ledger.** There is no review, so there are no R ids and no
  `check_review_ledger.py` table. Each task's status is kept in the
  appendix below. A defect found on the way is filed as `R-p-close-N`,
  with M100's rule for such defects.

## 4. Questions for the owner — Q1–Q6 DECIDED 2026-12-13

**All six were decided as recommended**, on the owner's word, the go
included: Q1 (a), Q2 (a), Q3 approve T101.9b after its note, Q4 (a), Q5
in `just ci`, Q6 accept as measured if no shipped build reaches it. The
machine is a hybrid CPU, so a count is read from one pinned P-core
(`taskset`, `cpu_core/instructions/u`); an unpinned run splits between
`cpu_atom` and `cpu_core` and reads either.

- **Q1. Instruction counts for the bisects?**
  - (a) Set `kernel.perf_event_paranoid=1` on the reference machine
    (`sudo sysctl kernel.perf_event_paranoid=1`, plus
    `/etc/sysctl.d/` to keep it across reboots), so `perf stat -e
    instructions:u` works. **Recommended.** It is load-independent, it
    is the method M94d's placement controls were designed for, and the
    repository already has hooks for it (`BENCH_ONLY` in
    `benches/src/lib.rs`).
  - (b) Install valgrind and use cachegrind. This needs no kernel
    setting, but runs about 50 times slower.
  - (c) Neither. Bisect on the interleaved CPU clock (§1 rule 4). This
    works, but takes longer and cannot name a step smaller than about
    4%.
- **Q2. The size growth that turns out to be capability.**
  - (a) After the trims, re-budget the ceilings to the measured figure
    plus the same headroom M92 gave them, with the attribution table
    recorded. **Recommended.** M62, M64 and M99 shipped `.lss` and
    shaping on the owner's word, so the bytes were bought.
  - (b) Hold the M92 ceilings, and put the new capability behind
    features that are off by default until it fits.
- **Q3. Splitting `Style` into hot and cold fields**, if T101.7 names
  `Style`'s growth: approve T101.9b after T101.9a's design note
  (**recommended**), or record the step as measured.
- **Q4. The profile consumer sizes are judged on.**
  - (a) Keep `release`, like-for-like with every recorded ceiling, and
    print `size` beside it. **Recommended.**
  - (b) Move the consumer ceilings to `size`, as D15 moved the firmware
    gates. This resets every consumer figure and fixes none of the
    growth.
- **Q5. Where the consumer size gate runs.** In `just ci` with absolute
  ceilings (T101.3, **recommended**: the quantity is deterministic), or
  in the measurement round only, as today.
- **Q6. M99's `observe` cost, if it reaches no shipped build.** Accept
  it as measured (**recommended**: it is paid by the agent's dev build,
  in exchange for M99a's container signing, which keeps damage honest),
  or fix it under K101.4.

## 5. What this plan does not do

- **It does not move a ceiling, or change the timing rule.** T100.41's
  figures stand until T101.12 measures again.
- **It does not take on the embedded +470 B** that T100.41 measured
  (`docs/results-competitive.md` §9). Every firmware is under its
  ceiling and K4.
- **It does not optimise `pump (Host)` beyond its own rule.** It holds,
  and the stage rows are what failed.
- **It does not rule on the profile a consumer should ship** (Q4 is
  about measurement), and it does not revisit D15.

## 7. What building found

- **T101.4 is a line in the gate, not in the `ci-verify` record.** The
  record keeps every step's log (`target/ci/logs/<sha>/`). Printing the
  growth since the ceiling's figure there needs no build of the
  milestone base, where the plan's form would have needed two.
- **T101.2a frees bytes the package does not count.** Deflate had already
  compressed the old 12-byte rows, so packing them took back 12.6 KB of
  the library as installed and 986 B of the package, below one 4,096 B
  step.

- **T101.0: a target directory shared between two commits' worktrees
  is unsafe.** The head side's build used the base's compiled
  `fulgurite-macros` proc-macro (two path packages, one artifact name) and
  failed on three unresolved macro imports. Had the macro crate's change
  been one that still compiled, it would have measured a mixed binary in
  silence. Both recipes now give each commit its own target directory.
  The first run's figures stand, since each side matched the recorded
  sizes byte for byte.
- **T101.0: the growth has almost no waste in it.** About 66 KB of the
  +72 KB is capability, under 3 KB is duplicated code that a source
  attribute decides, nothing leaked, and 11.7 KB of tables can be packed.
  The largest name in the desktop binary, smallvec's extend at 344 KB, is
  `wayland_backend`'s, and unchanged since M92.
- **T101.6: the frame arm cannot be counted one row at a time.** Its rows
  run one after another in one process, with no switch to start and stop
  a counter, and an old commit cannot be given one: the arm's API calls
  changed at M62 and M99. So the bisect judges by each row's own figure,
  interleaved on one pinned P-core (§1 rule 4's clock arm). The whole
  arm's instructions per frame are printed beside it, so a step the clock
  blames and the count does not see is visible.

- **T101.7: T100.41's reading of M63 was wrong, and so was T101.9's
  premise.** The step is T63.3's text alignment, not `Style`'s growth: the
  commit that grew `Style` reads −0.55 µs. Q3's `Style` split is not built.
  The mechanism was not in any diff either. `d53afcc9` added one byte to
  `Cmd::Text` and moved where LLVM starts a copy, which turned each text
  run's push into a store the CPU could not forward. Instructions rose 5%
  and cycles 23%, so only a cycle profile, and then the CPU's own
  `ld_blocks.store_forward` counter, could name it.
- **T101.9: a sweep of the disassembly is how its siblings were found.**
  Five other recorders and two provided shims had the same odd-offset
  16-byte stack load. One helper serves all of them, and the sweep now
  finds only the driver's once-a-frame copy.
- **T101.8: the precondition was moot.** The check stays per command, so
  no path needs enumerating. Only its order moved, behind a cull every arm
  already made.

## Appendix — tasks and status

| task | half | status |
|---|---|---|
| T101.0 the attribution table | M101a | done 2026-12-13 |
| T101.1 the profile, as a fact | M101a | done 2026-12-13 |
| T101.2 the trims (listed after T101.0) | M101a | done 2026-12-13 (`4223bcf3`, `4ef992d0`) |
| T101.3 consumer sizes in `just ci` | M101a | done 2026-12-13 |
| T101.4 each close prints its growth | M101a | done 2026-12-13 (in the gate's line, not the record's) |
| T101.5 the ruling on what remains | M101a | done 2026-12-13: 2,995,264 B and 948,749 B |
| T101.6 the bisect recipe | M101b | done 2026-12-13 |
| T101.7 three bisects | M101b | done 2026-12-13: `d53afcc9`, `8d011bbd`, `497ae718` |
| T101.8 M98's `+render (damage)` | M101b | done 2026-12-13 (`641693c0`); K101.2 holds |
| T101.9 M63's `+paint` | M101b | done 2026-12-13: a store-forward stall, not `Style`; K101.3 holds |
| T101.10 M99's `+paint +observe` | M101b | done 2026-12-13: agent-only, measured (Q6); the owner moved its median ceiling to +15% |
| T101.11 the stage rows' future | M101b | done 2026-12-13 (a close rule in AGENT.md) |
| T101.12 the measurement round | close | done 2026-12-14 at `1b70adcf` |
