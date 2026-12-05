# M96 — fixing the review at `c2108d4e`

> **Written 2026-12-03, on the owner's word** ("run a new full review after
> M95 … and then plan the next milestone from the review"). The review is
> `docs/results-review-c2108d4e.md` ("R5"): 37 findings, no S0 or S1, 10 S2,
> 17 S3, 10 S4. This plan fixes all of them in four groups, each closing on
> its own `just ci-verify`. **Its §4 questions are open**; no task that
> depends on one starts before it is answered. Nothing is built.

## 0. Where it stands

- **The review built nothing.** Its probes are under
  `target/review-probes/r5-*` and are not committed.
- **The appendix is the ledger**, held by
  `python3 scripts/check_review_ledger.py m96` in `just static`.
- **What R5 says about M95:** its fixes held, but one regressed (R-j-frame-1,
  from T95.10) and about 15 findings are siblings a fix did not reach.
  M95's sibling sweep was a hand-written list in each task, and hand-written
  lists stop short. M94b's catalogue-wide `style_reads` found 25 defects at
  once; that is the shape this plan adopts.
- **Groups (§3):** M96a user-facing defects closed by catalogue-wide
  contract gates; M96b the top of the gate chain, beside M96a; M96c
  resources and costs, each with a kill rule; M96d text, agent, GPU and
  embedded truth.
- **Q1–Q8 decided 2026-12-04, all as recommended (§4).**
- **DONE 2026-12-05.** M96b closed on `just ci-verify c2335015`, M96a on
  `just ci-verify bfbec108`, and M96c with M96d on `just ci-verify
  976f86a6` (38 steps, 0 failed, 0 skipped). Its first run, at `aa25a995`,
  failed two steps: `test-crates` on an unallowed zero-test binary
  (R-j-close-10, fixed) and `selftest-build` on a corrupt cached rlib in
  the selftest copy (the machine's instability, not code). Ledger: 47 of
  47 fixed.

## 1. The protocol every task follows

M95's §1, unchanged (red first, one finding per commit, both directions, no
wall-clock dependence, docs current in the same commit, two placement
controls for any instruction-count kill rule), with one change R5 argues
for:

1. **A sibling sweep is an assertion, not a list.** Where a contract
   applies to a family of widgets or paths, the task writes a gate that
   enumerates the family mechanically (from the showcase catalogue, the
   widget kinds `style_reads` reads, or a grep held by a static check),
   shows it red on a planted member, and fixes every member it finds red.
   A member found this way and not already a finding is filed as
   `R-j-close-<n>`. A hand-written sibling list is still written, but it is
   no longer the evidence.
2. **A vacuous test a finding exposes is repaired in the fix's commit and
   added to AGENT.md's table** of tests found proving nothing.

## 2. The tasks

### M96a — user-facing defects, closed by catalogue-wide gates

**T96.0 — overlays: one "topmost non-passive overlay" rule.**
R-j-frame-2 (a control inside a `Tooltip` draws no focus ring) and
R-j-frame-3 (a passive overlay inside a modal disables the Tab trap) both
look at the topmost overlay, not the topmost non-passive one. One helper,
used by `paint_focus_ring`, `overlaid()`'s Tab rule and every overlay query
a grep finds. **Gate:** every overlay rule passes with a passive tip open,
over every overlay query site.

**T96.1 — consumed events are marked: R-j-frame-1, R-j-frame-4.** T95.10's
re-hover discards `dispatch_now`'s result, so `mark_handled` never runs and
a repeater's `:hovered` row is stale under `Boundaries` — a regression.
Fold its result into `handled`; use `taker_since` at `hooks.rs:625`
(R-j-frame-4). **Gate:** every path that dispatches records its consumer,
held by the shadow oracle under both strategies on a hover-under-scroll
script.

**T96.2 — wrappers: own-size layout and handler forwarding.**
R-j-text-1 (`RichTextEditor` and `Labelled` lay children out across the
offer) and R-j-widgets-1 (`PaneGrid` routes no handlers). **Gates**, over
every wrapper in the catalogue: each lays its children inside its own box
(M57/B26's rule, enumerated); each forwards handlers to a probe button
placed in each slot.

**T96.3 — boundary keys: R-j-widgets-2.** `Pagination`, `Tabs`/`BottomNav`/
`Rail` and `Tree` let Home at the first item bubble and scroll the page
(T95.4's shape). **Gate:** every focusable control in the catalogue,
inside a `ScrollView`, consumes its own navigation keys at both ends; the
gate decides `DataGrid`, `Picker` and `OptionList`, which R5 read but did
not show.

**T96.4 — `PointerCancel`: R-j-critic-1, R-j-critic-2.** `Drag` and
`PullToRefresh` ignore it (a cancelled pull refreshes on the next tap).
**Gate:** every widget that handles `PointerUp` handles `PointerCancel`,
over the catalogue and the core's helpers; `DataGrid`'s thumb drag and
`Video`'s seek are shown by it.

**T96.5 — R-j-shell-1: a palette changed by its key never repaints the
page.** `page_from_palette` on the `palette_by`/`on_theme` path.

**T96.6 — R-j-platform-1: Ctrl+X on a selectable label presses
Ctrl+Backspace** into the app's `on_key` and any binding. Cut posts nothing
to a node that cannot delete. Repairs
`clipboard_shortcut.rs::ctrl_x_on_a_selectable_copies_and_deletes_nothing`,
which asserts the very condition that lets it leak.

**Stop condition (Q4):** if M96a's catalogue gates file more than the
owner's number of new `R-j-close` defects, M96a closes at its gates and the
rest are queued as M96a′, as M94b did.

### M96b — the top of the gate chain (beside M96a)

**T96.7 — R-j-gates-1: `ci-verify --allow-skip` passes a truncated run.**
`ci_verify.py` refuses a record with `green` false, a skip the run did not
accept at run time, or a step set that does not match the closure at that
SHA (**Q2**).

**T96.8 — R-j-gates-2, R-j-gates-3: what `just ci` inherits.**
`PYTHONOPTIMIZE` (137 drive asserts silenced), `NEXTEST_*`,
`CARGO_TARGET_*_RUNNER`, `RUSTC_WRAPPER` cleared or refused, each with a
`check_ci_env` plant; the record carries its driver's blob hash, so "the run
takes its driver from the commit it tests" is checked, not remembered.

**T96.9 — R-j-gpu-5: `gpu_skip.sh` files a failed pipeline as "no
adapter".** Separate the two, with a canned self-test log of each.

**T96.10 — R-j-shell-3: the shadow oracle compares part of `NodeState`.**
It names every field (a static assertion against the struct's fields).

### M96c — resources and costs, each with a kill rule

Every task writes its arm, bound and kill rule before building, with a
count where one captures the claim (M95d's practice).

**T96.11 — R-j-gpu-2: the placed-run cache is bounded by count.** +164 MB
for one changing 2,000-character label. Arm first: the cache's bytes
printed beside a budget. Fix: a byte bound (**Q3**: the figure from the
arm). Kill if the steady text frame's arm moves past its spread.

- *Arm* (written and committed before the fix): `examples/gpu_costs.rs
  runs` reads `AtlasStats::run_bytes`, the cache's entries' slots, text and
  placements. (a) A 2,000-character run whose text changes every frame,
  4,100 frames at 800×600: its peak. (b) A 1080p page of 180 *distinct*
  runs: the steady working set. (c) That page unchanged, its draw to the
  submit on the thread's CPU clock, eight runs of 21 frames, and the runs
  it places again (bound 0). Figures: `docs/results-gpu.md`, "The
  placed-run cache's bytes".
- *Budget* (Q3, the figure from the arm): **the bytes [`CAP`] entries of
  the steady page's runs hold**, rounded up to a power of two, so for
  ordinary text the count binds first and nothing a page keeps today is
  dropped; only long runs are cut.
- *Gate in `just gpu`:* `tests/run_cache.rs`, the changing 2,000-character
  run over 400 frames, its peak bytes at most the budget plus one frame's
  entry, printed beside it.
- *Kill rule:* fires if (c)'s fix side lies outside the base's spread, judged
  against a control (the base's binary again, at a path of the same
  length), interleaved a run at a time (`GPU_COSTS_RUNS=1`); or if (c)
  places any run again.

**T96.12 — R-j-shell-2: every visibility change allocates.** An alloc-gate
arm for that frame kind, held at 0; drain in place.

- *Arm* (written before the fix): `tests/alloc_gate.rs`,
  `a_frame_carrying_a_visibility_change_allocates_nothing` — the review
  probe's tree (a `Pop` 140 px down a 100 px `ScrollView`), five warm round
  trips, then 20 wheel steps of 60 px into view and 20 out, three pumps
  each; allocations and frees on the frame thread, printed beside the bound.
  The setup asserts 20 `visible: true` deliveries in the measured loop.
- *Bound:* 0 allocations and 0 frees. A count, so no placement control.
- *Kill rule:* the fix ships only if the arm reads 0 and every other arm in
  `alloc_gate.rs` stays at its bound; a drain that cannot reach 0 is not
  shipped as an improvement.
- *Sibling sweep:* `scripts/check_frame_take.sh` enumerates every
  `mem::take` in the frame path's files and refuses one that neither reads
  a flag, puts the buffer back, nor says why.

**T96.13 — R-j-style-3: the showcase sheet is past `LOW_RULES`.** Arm
first, with the showcase's real 76/54 split. Fix: raise, remove or
restructure the rule-count cliff. Kill rules: K62.1 holds; the change
recovers more than the arm's spread on the 76/54 arm; the cliff at rule 33
is gone. `docs/results-frame-cost.md`'s "showcase-shaped" sheet is
corrected.

- *Arm* (written and committed before the fix): `benches --bin cascade`'s
  `t96.13` rows, on the thread's CPU clock (`bench_cpu`), on `Ten10` (901
  unnamed nodes). `showcase.lss` itself, read by `lss::load_str` and its
  split asserted (130 rules, 76 needing no id, 54 needing one); its 76
  no-id rules alone, the floor a working skip reaches; and the review
  probe's cliff, N `Kind` rules matching nothing and 54 `Id` rules at
  N = 31, 32, 33. Base reading (load 3.5 to 6): 76/54 222.2 µs, 76 no-id
  139.7 µs; cliff 44.3, 45.2, **77.8** µs.
- *Kill rules*, judged on the base, the fix and a control (the base's
  binary again), eight whole runs of the bin interleaved:
  - **K96.13a** — K62.1 holds: each `k62.1` row's fix median inside the
    base's spread (or below it).
  - **K96.13b** — the fix recovers more than the arm's spread on the 76/54
    row: base median − fix median > the base's max − min there.
  - **K96.13c** — the cliff at rule 33 is gone: the 32→33 step costs no more
    than the 31→32 step plus the 32+54 row's spread.
- *Not counted:* these are CPU-clock rows with a spread, not instruction
  counts, so the control is the base's binary run again rather than two
  inert rebuilds. `just stack` and `just firmware-delta` are read, since the
  cascade is in every firmware.

**T96.14 — R-j-style-2: an empty `List` hides its template from W1010.**

### M96d — text, agent, GPU and embedded truth

**T96.15 — text: R-j-text-2, -3, -4.** `TextArea`'s tint and IME underline
at soft-wrapped line ends (`Selectable`'s `line_ends` twin); press-to-offset
and tint under the block stand-in; `NumberInput` reopening R-i-text-2 when
`decimals` changes, and capping it at 3.

**T96.16 — agent and widgets: R-j-agent-1, -2, R-j-widgets-3, -4,
R-j-platform-2.** `ui.probe`/`ui.explain` through the overlay-aware
`hit_at` (closing the known `ui.explain` item); `Recording::replay` compares
recorded error codes (**Q5**); `Tree` publishes selection, expansion and
actions; `Toast::show` with zero or negative duration; a hot window's
`OpenWindow{program:0}` refused (**Q7**).

**T96.17 — GPU: R-j-gpu-1, R-j-gpu-4.** `blit_to` into an sRGB target
(**Q8**); a fontless parity case so the block stand-in's edges are compared
with the canvas, not with the GPU itself.

**T96.18 — embedded and docs: R-j-embedded-1, -3, -4, -6, -7,
R-j-style-4, -5.** The stack model's profile (**Q1**); `check_text.sh`
extended to every row of the binaries table and the flash row; the partial
session's RAM counting `InputState` and `Boundaries`, judged against its own
row (**Q6**); "an empty .bss" and the stale 42.7%; stale arena rustdoc; the
`StateSet::dynamic` shift overflow past four dynamic classes.

## 3. Order and closes

| Group | Tasks | Depends on | Closes on |
|---|---|---|---|
| M96b | T96.7–T96.10 | Q2; first, so the closes after it are trustworthy | `just ci-verify` |
| M96a | T96.0–T96.6 | Q4 (its split point) | `just ci-verify` |
| M96c | T96.11–T96.14 | M96b; Q3 | `just ci-verify` |
| M96d | T96.15–T96.18 | Q1, Q5–Q8 | `just ci-verify` |

M96b and M96a may run side by side; M96b's close should come first.
Closes may share one record when each group's last commit is an ancestor of
the green run's commit (M82a/M82b/M83a's, and M95's, precedent).

## 4. Questions for the owner — DECIDED

Asked 2026-12-03, each with a recommended answer. **Decided 2026-12-04,
all eight as recommended**; the tasks that cite them build that answer.

| | Question | Recommended |
|---|---|---|
| Q1 | `stack_bytes`' model fails on `release` (1,344 B against 1,328): narrow the claim to the `size` profile, or gate `release` too? | Narrow the rustdoc and README to `size` (D15's shipping profile) and record `release` as measured |
| Q2 | Should `ci-verify --allow-skip` also require that the run itself accepted skips and recorded the full step set? | Yes |
| Q3 | The placed-run cache's byte budget? | Bound by bytes, the figure taken from T96.11's arm, not set beforehand |
| Q4 | M96a's stop threshold: how many new defects from the catalogue gates before the milestone splits? | 10, as a split point, not a cap on fixing |
| Q5 | `Recording::replay`: compare recorded error codes, so an identical refusal replays green? | Yes; it changes the documented rule |
| Q6 | Partial-session RAM: its own row per tree size, instead of the 100-node tree's 24 KB? | A separate row, stated for the tree it measures |
| Q7 | `OpenWindow{program:0}` in a hot window: refuse it, as the non-hot build does? | Refuse |
| Q8 | `blit_to` into an sRGB target: refuse, or write through a non-sRGB view? | Write through a non-sRGB view where the format allows; otherwise refuse with a typed error |

## 5. What this plan does not do

- **No whole-repository review next.** R5 found mostly siblings of known
  fixes; the catalogue gates address that more cheaply. A targeted round
  over the critic's unread list (results §5) follows M96a.
- **No cascade tuning before T96.13's showcase-shaped arm exists.**
- **No moving the RAM row or the stack bound to make an embedded finding
  pass**: the claims are corrected, or the profile they name is gated.

## 6. What building found

- **M96b (T96.7–T96.10), built 2026-12-04; closed (header).**
  `ci-verify` now derives the full step set at the commit itself and
  compares the record's driver blob with the commit's, so a record made by
  this branch's `ci.sh` is the first that can verify under those checks;
  older records verify with a note that they name no driver.
- **T96.9's sibling sweep found R-j-close-1**: three GPU legs
  (`tasks_drive.py`, `present_rate.sh`, `device_lost.sh`) read the
  no-adapter words themselves and never asked `gpu_skip.sh`. The sweep now
  lives in `gpu_skip.sh --selftest`.
- **Left as it was:** a `request_device` failure on an accepted adapter is
  still a silent `None`, so it is still filed as "no adapter". That is
  arguably right, since a driver that refuses a device leaves no usable
  adapter, but the window prints no line saying why.
- **T96.10's ten newly compared fields raised no divergence** on
  widget-drive's oracle leg (34,393 frames compared). So R-j-shell-3 was
  about attribution only, as the review graded it.
- The `PYTHONOPTIMIZE` and `RUSTC_WRAPPER` doc-identifier allow entries
  stay, contrary to their own note. The check's token set is Rust code
  only, and no Rust code names either variable.

- **M96a batch 2 (T96.3–T96.6), built 2026-12-04; closed (header).**
  - **T96.3's gate (`tests/boundary_keys.rs`) enumerates every focusable
    catalogue node, closed and opened.** It decided more than the
    finding named: `DataGrid`, the colour, date and time pickers' pads
    and a `Menu`'s open list let an end key bubble too. They are fixed
    under R-j-widgets-2, as its siblings.
  - **T96.4's static check (`check_pointer_cancel.sh`) enumerates every
    release site** (20, 7 of them gesture receivers, each with a
    behaviour case). It filed R-j-close-3 (`Toast`'s ×) and R-j-close-4
    (`SearchField`'s clear). Its first `ScrollView` case passed with the
    cancel arm deleted: a move without capture never reaches the
    scroller, so the case now reads the stale grab through a keyboard
    reveal, which a grab refuses.
  - **T96.5 compares the page with the one last painted, not with the
    key's last answer.** That covers every path that moves the palette
    at once: its key after a handler or `on_theme`, `set_palette`, an
    adopted application.
  - **T96.6's test had been proving nothing** (AGENT.md's table). The
    agent's `ui.fill` also posts a Backspace press without its release.
    It is left as it was: Backspace is not in the held-key mask
    (M57/A10), so nothing reads the missing release.

- **M96c (T96.11–T96.14), built 2026-12-04; closed (header).**
  No kill rule fired.
  - **T96.11**: the budget came out of the arm at 8 MiB (4,096 entries of a
    1080p page's distinct runs hold 6.79 MB), so the count still binds
    first for ordinary text; the changing 2,000-character run peaks at
    8.43 MB instead of 186.8. A frame larger than the budget would have
    walked the map every frame, so an eviction waits for twice what the
    last one kept. Its sweep, `check_cache_bounds.sh`, found no other map
    a renderer keeps that is bounded by count alone.
  - **T96.12**'s sweep (`check_frame_take.sh`) found no other buffer the
    frame path takes and frees.
  - **T96.13 needed three shapes.** The slice-then-list walk recovered the
    showcase's row but cost a sheet whose no-id rules all lead it +8.6%;
    keeping the old list from rule 0 and moving the long walk out of line
    slowed the list path itself by a fifth. The shipped walk returns after
    the slice when nothing follows. Its sweep (`tests/sheet_lists.rs`)
    holds every `.lss` in the repository inside both of the cascade's
    fixed lists, the other being `restyle_states`' 32 state rules, which
    no sheet comes near.
  - **T96.14**'s sweep (`check_arena_mut.sh`) found only `List`: `Dyn` and
    `Repeat` already answered by index, and the widgets crate's three owners
    forward.

- **M96d batch 1 (T96.15, T96.16), built 2026-12-04; closed (header).**
  - **Each sweep enumerates its family from the source or the catalogue.**
    `selection_line_ends.rs` reads every `caret::spans(` call and refuses
    one passing no line ends; `stand_in_press.rs` every `fn offset_at`;
    `agent_overlay_hit.rs` every agent hit test; `a11y_follows_keys.rs`
    every focusable catalogue node, pressed with eight navigation keys.
  - **The a11y sweep found three siblings** (R-j-close-7, -8, -9: the
    pickers' lit cell, `DataGrid`'s active cell, `LinkedMarkdown`'s active
    link). Text editors' caret moves are out of its family by kind and
    counted (25): no widget publishes a caret, which needs accesskit text
    runs. That limit belongs to every text widget at once, and is left as
    it was.
  - **On the leaf tier, `TextArea` keeps only the last cut line's end**
    (`cut_end`, no `Vec`): a soft-wrapped line's last letter is tinted
    with an `alloc` build and not without one. The rustdoc on `cut_end`
    says so.
  - **R-j-agent-2 changed two committed exports.** `missing_selector.rs`
    now renames a recorded click after recording, because a refusal
    recorded as one replays green. `refused.rs` is new.
  - **One intermittent live failure, not reproduced.** A full `just
    widget-drive` at `6887bb71` failed its Boundaries+oracle leg once: after
    "a click reaches the text", `ui.lint` gained W1005 on `#search-field`
    (content 68x34 in a 68x22 box), and the leg's other four SearchField
    actions were then unfiled. The other five legs were green, and so were
    two reruns of that leg alone and two six-leg runs of SearchField alone.
    It is recorded here, not filed, because nothing here shows it again.

- **M96d batch 2 (T96.17, T96.18), built 2026-12-04; closed (header).**
  No new defect: every sweep came back with only its finding.
  - **T96.17's `blit_to` takes the texture, not a view** (D4): only the
    texture can make the non-sRGB view Q8 asks for, and a view format the
    texture was not made with is asked for under a validation scope, so a
    caller's panicking error handler sees a `BlitError` instead. The
    window's surface had the same mechanism where it offers only sRGB
    formats; no machine here offers one, so that half is held by a unit
    test of the format choice and by `blit_for`'s assertion, not by a
    window.
  - **R-j-embedded-1's narrowing reached the partial model too**: on
    `release` the partial path's depth-6 label change is 2,808 B against
    `partial_stack_bytes(6)` = 2,736, which the review did not name.
  - **R-j-embedded-3's first parse read the wrong table**: a history table
    of the same shape further down supplied `firmware_interactive`'s row,
    so the check reads the first table under its header, to its first
    blank line.
  - **R-j-embedded-4 cost `firmware_partial` +108 B** of `.text`: the RAM
    line's extra argument. The other six +0.
  - **Three of four `just gpu-parity` runs on :73 failed while a CI run
    used the same Xephyr**: once on every pixel of the minimal leg, twice
    on rows outside the 1120x760 window (835 and 898), which are other
    windows in the capture. The fourth was green. Recorded, not filed: the
    leg cannot share its display.

## Appendix — every finding, its task and its status

<!-- ledger:start -->
| finding | severity | task | status | note |
|---|---|---|---|---|
| R-j-frame-1 | S2 | T96.1 | fixed | `b23cbdf0`; regression from T95.10 |
| R-j-frame-2 | S2 | T96.0 | fixed | `2c1b9262` |
| R-j-frame-3 | S2 | T96.0 | fixed | `43bee7a9` |
| R-j-frame-4 | S4 | T96.1 | fixed | `17ce116c`; plausible, shown red |
| R-j-style-2 | S3 | T96.14 | fixed | `d2d30b1e`; `check_arena_mut.sh` holds every `arena_mut` |
| R-j-style-3 | S3 | T96.13 | fixed | `dbf99681`; 76/54 222.15 -> 140.53 us; K96.13a-c held (`docs/results-frame-cost.md`, "The showcase's real sheet") |
| R-j-style-4 | S4 | T96.18 | fixed | `ebca8d67`; sweep `check_retired_claims.py` (every comment block under crates/*/src) |
| R-j-style-5 | S4 | T96.18 | fixed | plausible, shown red (debug shift overflow; release bit 0x0001, HOVERED); `fee6b3de` |
| R-j-text-1 | S2 | T96.2 | fixed | `71890f4c` |
| R-j-text-2 | S3 | T96.15 | fixed | `b1b00e10`; sweep `selection_line_ends.rs` (every `caret::spans` caller) |
| R-j-text-3 | S3 | T96.15 | fixed | `31ff2c0b`; sweep `stand_in_press.rs` (every `offset_at`) |
| R-j-text-4 | S3 | T96.15 | fixed | reopens R-i-text-2 in part; `0d9c249c` |
| R-j-widgets-1 | S2 | T96.2 | fixed | `ae528efd` |
| R-j-widgets-2 | S2 | T96.3 | fixed | `d0d2505a`; the gate also decided DataGrid, the pickers and the menu's list |
| R-j-widgets-3 | S3 | T96.16 | fixed | `4c901b76`; sweep `a11y_follows_keys.rs` (every focusable catalogue node) |
| R-j-widgets-4 | S4 | T96.16 | fixed | `1aa03a4b` |
| R-j-shell-1 | S2 | T96.5 | fixed | `9813c1c2` |
| R-j-shell-2 | S3 | T96.12 | fixed | `aa33c0aa`; 40 allocs, 40 frees -> 0 over 40 fold crossings; `check_frame_take.sh` |
| R-j-shell-3 | S4 | T96.10 | fixed | `2c27232b` |
| R-j-platform-1 | S2 | T96.6 | fixed | `31af29c0` |
| R-j-platform-2 | S3 | T96.16 | fixed | Q7 (refuse); `6887bb71`; hot-window-drive step (4b) |
| R-j-gpu-1 | S3 | T96.17 | fixed | Q8 (non-sRGB view, else `BlitError`); `a79d9d19`; `blit_for` refuses sRGB for every way out of the target |
| R-j-gpu-2 | S2 | T96.11 | fixed | `806560ed`; Q3: 8 MiB from the arm; 186.8 -> 8.43 MB peak; kill rule held (`docs/results-gpu.md`) |
| R-j-gpu-4 | S4 | T96.17 | fixed | `b94b5ef0`; 320 px -> 0 over eight sizes and origins |
| R-j-gpu-5 | S3 | T96.9 | fixed | `dc3f3ff4` |
| R-j-agent-1 | S3 | T96.16 | fixed | `c3899efc`; sweep `every_agent_hit_test_asks_the_host` |
| R-j-agent-2 | S4 | T96.16 | fixed | Q5 (compare); `27546c0d` |
| R-j-gates-1 | S3 | T96.7 | fixed | Q2; `870d61f1` |
| R-j-gates-2 | S3 | T96.8 | fixed | `943d74c2` |
| R-j-gates-3 | S4 | T96.8 | fixed | plausible; `930b327e` |
| R-j-embedded-1 | S3 | T96.18 | fixed | Q1 (claim narrowed to `size`, `release` recorded); `bd303c44` |
| R-j-embedded-3 | S3 | T96.18 | fixed | `6944842c`; `check_text.sh` holds every binaries-table row and the flash row |
| R-j-embedded-4 | S3 | T96.18 | fixed | `e15046bc`, §9 regenerated `e9b743d5`; a `const` holds `partial_ram()` to every byte of `Partial` |
| R-j-embedded-6 | S4 | T96.18 | fixed | plausible; Q6 (its own row); `d7c01b45` |
| R-j-embedded-7 | S4 | T96.18 | fixed | `ede33411` |
| R-j-critic-1 | S3 | T96.4 | fixed | `5ba6de9b`; not seen by a skeptic |
| R-j-critic-2 | S2 | T96.4 | fixed | `12179b26`; not seen by a skeptic |
| R-j-close-1 | S3 | T96.9 | fixed | T96.9's sibling sweep; `3276044d` |
| R-j-close-2 | S3 | T96.0 | fixed | `f779dc8b`; found by T96.0's overlay gate |
| R-j-close-3 | S4 | T96.4 | fixed | `f7df254e`; found by T96.4's pointer-cancel gate |
| R-j-close-4 | S3 | T96.4 | fixed | `189905d9`; found by T96.4's pointer-cancel gate |
| R-j-close-5 | S3 | T96.15 | fixed | `dc69c45b`; found by T96.15's stand-in sweep (`stand_in_press.rs`) |
| R-j-close-6 | S3 | T96.15 | fixed | `c0f9b7ea`; found while building R-j-close-5: `style_reads`' hidden probe inked the stand-in's new tint |
| R-j-close-7 | S3 | T96.16 | fixed | `3f267272`; found by T96.16's a11y sweep (`a11y_follows_keys.rs`) |
| R-j-close-8 | S3 | T96.16 | fixed | `1a9279fb`; found by T96.16's a11y sweep (`a11y_follows_keys.rs`) |
| R-j-close-9 | S3 | T96.16 | fixed | `ae8318cf`; found by T96.16's a11y sweep (`a11y_follows_keys.rs`) |
| R-j-close-10 | S4 | T96.16 | fixed | `5749896a`; found by `just ci aa25a995` (`test-crates`) |
<!-- ledger:end -->
