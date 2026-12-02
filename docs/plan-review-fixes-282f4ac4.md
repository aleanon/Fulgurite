# M94 — fixing the review at `282f4ac4`

> **Written 2026-12-02, on the owner's word** ("all as recommended, write
> it up and plan M94"). The review is `docs/results-review-282f4ac4.md`:
> 45 findings after its skeptics, none refuted, 1 S1 and 13 S2. This plan
> fixes all of them that can be shown, in four groups, each closing on its
> own `just ci-verify`. The owner's five decisions (§4) were taken the same
> day, each as recommended.
>
> **M94 DONE 2026-12-02. M94d: `just ci-verify 1a873d9f` green** (38
> steps, 0 failed, 0 skipped). Its round filed R-h-close-35..58; all are
> fixed but R-h-close-35 (`measured`: the clip-context fix fired its kill
> rule, +0.33% of a `grid` frame; the patch is kept for the owner; **shipped
> in M95/T95.28, `17898440`, on the owner's word**). The
> run before, at `06883efb`, failed `thumb` (the device parity pin, 11 to
> 12 tests) and `selftest` (the m94 heading plant's expectation), both
> stale expectations, fixed one commit each. The ledger: 103 rows, 99
> fixed, 2 measured, 1 not reproduced, 1 open (R-h-platform-2, no Mac).
>
> **M94a DONE 2026-12-02: `just ci-verify aa1634ff` green (38 steps, 0
> failed, 0 skipped), on its first run.** M94a (T94.0–T94.11) was built
> on `review-26ff183`, one finding per commit
> (`cd72e86d`..`90ae9ce4`, `6fca8e17`..`5c4214d7`, then
> `950eee2c`..`a7486a67`). Eighteen findings fixed, R-h-close-1 among
> them (found by T94.3's batch, filed in the results doc's §7), and one,
> R-h-frame-2, closed `not-reproduced`; every M94a row is closed. T94.0's
> open question is built on the owner's recommended answer as D6
> (`d4acbae3`, its own commit so it can be reverted alone) and waits for
> the owner's word. §6 records where the plan was wrong.
>
> **M94b DONE 2026-12-02: `just ci-verify 983dfee1` green (38 steps, 0
> failed, 0 skipped), on its first run**, `agent_transport` among its
> tests for the first time since 2026-10-09 (R-h-close-28): PASS.
>
> **M94b's first batch, T94.12 and T94.17, built 2026-12-02**
> (`6954edf6`..`fe8aa5fa`, on `review-26ff183`). `style_reads` and
> `audit_is_inert`'s sweep are each held to the 81 kind strings read from
> the framework's source. The table measured 33 of them, and the sweep's
> tree held 39. The full table showed 27 widget types' masks wrong:
> R-h-widgets-1's four, and R-h-close-2..24. The full sweep showed two
> kinds not inert: R-h-close-25 and -26. All of them are fixed, one
> commit each.
>
> **M94b's second batch, T94.13–T94.16 and T94.18, built 2026-12-02**
> (`6c393dbe`..`2d07955e`). **M94b is built and awaits its `just
> ci-verify`.** Five findings fixed, and two found on the way:
> R-h-close-27 (`just firmware-delta` never sized `firmware_data`) and
> R-h-close-28 (cargo-nextest never ran `agent_transport`, since
> 2026-10-09). T94.18's kill rule held, so its fix ships. Three new
> static checks (`check_skip_records.sh`, `check_filtered_tests.sh`) and
> three build plants hold the gates. M94c and M94d are not built.

**M94c's first batch, T94.19 and T94.20, built 2026-12-02**
(`8f357bfb`..`57c23d54`, on `review-26ff183`). R-h-widgets-2 to -8,
R-h-text-5 and R-h-text-7 fixed, one commit each, each red first. One
found on the way: R-h-close-29 (a menu row's padding default nothing
reads), which also caught this batch's own R-h-widgets-4 fix making that
padding read. `veil.rs`'s two default-size geometry tests now hold at a
styled size too (`57c23d54`, no finding).

**M94c's second batch, T94.21–T94.23, built 2026-12-02**
(`33d9b3f3`..`d708505c`). **M94c DONE 2026-12-02: `just ci-verify
c5768bcc` green** (38 steps, 0 failed, 0 skipped). The first run, at
`a16b624a`, failed `firmware` and `selftest-build` on one cause: the
paint-only firmware's headline, 1.15% off; one M94 commit moved it
(`994cfc8e`, +48 B), and the headline is re-recorded with that
attribution (`c5768bcc`). R-h-embedded-1 is `measured`, its gate waiting
on an owner decision, since D3's gate would be red on the fixture's own
tree and the plan names no fix (§6); **decided and gated in M95/T95.29,
`0ef12425`**, on a 100-node tree. R-h-platform-2 stays open (no Mac). Fourteen findings
fixed, one commit each, each red first, and five found on the way
(R-h-close-30..34), the panic screen's among them built on a recommended
answer the owner has not given (D7, `b39d04b3`, revertible alone).

**M94d's first batch, the rendering findings, built 2026-12-02**
(`44d10590`..`7af004dd`, on `review-26ff183`). Six of seven fixed, one
commit each, each red first: R-h-close-36 and -50 to -54. **R-h-close-35
is `measured`**: its fix is built and green and fires the kill rule (a
clip context signed into every recorded command costs `retain` 2.10% of
its instructions), so it waits on the owner (§6). Two defects outside the
batch were seen and are reported, not filed (§6).

**M94d's second batch, the wire, spawn and derive findings, built
2026-12-02** (`6f00ddcd`..`fb896a25`, on `review-26ff183`). R-h-close-37
to -43 fixed, one commit each, each red first, and the two the first
batch reported filed and fixed: R-h-close-55 (R1-F8's gate could not
fail; it is a glyph under a fractional `PushClip` now) and R-h-close-56
(`num::sqrt` on subnormals). Each filing is its own commit before its
fix. R-h-close-40 is fixed by not counting a subscription that cannot
deliver, not by retrying it; whether to retry is the owner's (§6). Batch
three (the reload-session findings, R-h-close-44 to -49) is below.

**M94d's third batch, the reload-session findings, built 2026-12-02**
(`a0411865`..`234ce710`, on `review-26ff183`). **M94d is built and
awaits its `just ci-verify`.** R-h-close-44 to -49 fixed, one commit
each (R-h-close-45 in two: its first form's `toml` dependency moved the
ABI stamp, §6), each red first, R-h-close-48 included, which was
plausible. Batch 2's extra item, `subscription_counts` counting a start
`Threads` refuses at its cap, is not filed: the rustdoc defines a start
as a job handed to a spawner and only tests read it; the rustdoc now says
the case (`2a0de570`). Every T94.24 row is closed but R-h-close-35,
`measured` on the owner's decision.

**M94d's fourth batch, the two findings batch three saw, built
2026-12-02** (`4fb3b9be`..`1cb2fcd5`, on `review-26ff183`). Each filed
in its own commit before its fix, each red first: R-h-close-57 (the ABI
stamp's lock hash matched direct dependencies by name, so a name locked
twice refused a library built the same way; it follows the lockfile's
edges now, and `just abi-stamp` refuses a copy locking a direct
dependency one release on) and R-h-close-58 (`fulgurite-reload`'s tests
failed clippy without `window`, which no recipe linted; `just dev-shape`
does now). Every T94.24 row is closed but R-h-close-35, `measured` on
the owner's decision.

## 0. Where it stands

- **The review built nothing.** Its probes are under `target/review-probes/`
  and are not committed. Each task here starts by porting its finding's probe
  into the tree as a test and watching it go red at the commit before the fix.
- **The appendix is the ledger**: one row per finding, its task, its status.
  `python3 scripts/check_review_ledger.py m94` holds it to the results doc
  in `just static`, as it does for M91 and M92.
- **Groups and order (§3):** M94a (correctness, the S1 and every S2 but the
  gate one) first; M94b (gates that list what they claim) may run beside it;
  M94c (widget S3s, docs and statuses) after M94a; M94d (a second review
  round over the critic's unread list) last, before any feature milestone.

## 1. The protocol every task follows

M91's and M92's protocol, unchanged, and AGENT.md's "Tests must be shown to
fail":

1. **Red first.** Port the finding's showing into the tree as a test or a
   gate and run it at the commit before the fix. The commit body names the
   injection or the pre-fix commit and the figure it printed. A finding
   whose showing will not go red at HEAD closes as `not-reproduced`, never
   as fixed on the reading.
2. **One finding per commit**, with its id in the subject (`fix(T94.n,
   R-h-text-1): ...`). Findings a task takes together still land one commit
   each; a task names which.
3. **Both directions.** A check that refuses must be shown accepting good
   input in the same session (R-h-agent-1, R-h-style-1 and every M94b gate
   are this shape).
4. **No pre-commit test depends on wall-clock time or an idle machine**
   (`docs/results-load-independence.md`). Count the work, or set the order
   up; a timing claim goes in a measurement recipe.
5. **Siblings are part of the fix** (the review's theme 1). Before a fix
   lands, list every path the same rule applies to, in the commit body, and
   say for each one whether it already holds or is fixed in the same
   commit. A sibling that is a separate finding keeps its own commit.
6. **Doc currency** in the same commit: the rustdoc of the changed code,
   `docs/00-handoff-static-tree.md` where a design question moves, and the
   results doc that owns any figure the change moves.
7. **The ledger row** is updated in the next ledger commit, since a fix
   cannot cite its own SHA (`open` to `fixed`, with the SHA in the note).

## 2. The tasks

### M94a — correctness

**T94.0 — R-h-shell-2 (S1): a cancel silences every running subscription.**
`hooks.rs:602`. On D1, a cancel ends jobs only: mint a subscription's sender
outside the inbox epoch, or re-mint every live subscription's sender when
the epoch moves, whichever the red test shows is the smaller change; and
`subscriptions_running()` must not count a subscription whose sender is
stale. Red: the probe's `cancel_subs.rs` shape as a count, not a duration
(N ticks sent after the cancel, N applied; it read 0 applied and 146
dropped). Siblings: every other holder of an epoch-stamped sender
(`spawn.rs` chains, timers).

**T94.1 — focus delivery: R-h-frame-1, R-h-frame-2, R-h-gates-4.** Every
focus move goes through one funnel that calls `tell_focus`, marks the old
and new holder, and returns its `Consumed` to the host. The four paths are
`dispatch_overlaid_into`, `settle_overlay_focus`, the intake-head
`settle_overlays` call (`driver.rs:775`) and step 15's (`driver.rs:1197`).
- R-h-frame-1 first: a popup opened from code or the keyboard over a
  composing `TextInput`; red as preedit `Some(0..2)` surviving the move,
  green as committed. The `Modal` control stays green.
- R-h-frame-2: a `Focus` consumer whose change is owed an arena cascade. If
  no consumer can be built whose missing mark shows on screen, it closes
  `not-reproduced` with the reason.
- R-h-gates-4: a test that pins the old-focus mark (delete the mark in
  `mark_pointer_focus`: the test goes red, today nothing does).

**T94.2 — text editing panics: R-h-text-1, R-h-text-2, R-h-text-3.**
- R-h-text-1: caret moves and select-all commit (or cancel) the preedit,
  and `compose` resets the anchor too. Red: the two panics,
  "range end index 8 out of range for slice of length 5", in `TextInput`
  and `TextArea`.
- R-h-text-2: `move_line` refreshes or refuses stale clusters. Red: 'z',
  Down, 'q' queued in one frame panic on `is_char_boundary`.
- R-h-text-3: Up/Down land on a grapheme boundary, as presses do. Red: the
  caret between `e` and U+0301, then Backspace orphaning the mark.
- Siblings: every caret-moving key in `TextInput`, `TextArea`,
  `SearchField`, `NumberInput` and `RichTextEditor`.

**T94.3 — memo keys: R-h-text-4, R-h-text-6.** `RichText`'s width memo keys
on `cx.generation()` (red: placements after a font swap are the old face's,
[(0,0,35),…] against [(0,0,70),…]; `Markdown` too); `TextInput`'s placeholder
width joins `shaped_key` (red: 16 px measured against 224). Siblings: every
memo that holds a measured width — list them with what each keys on.

**T94.4 — R-h-style-1: `:selected` styles main-table nodes.**
`Interaction::holds` refuses a state bit a main-table node cannot carry, and
the lowering and `include_lss!` refuse a `:selected` (and every other
row-only state) on a selector that cannot reach a row. Red: the probe's
label painting (255,0,0) from a hand-built rule and from run-time `.lss`;
both directions: the same rule on a row still applies.

**T94.5 — R-h-style-2: an arena with an empty sheet keeps light roles.**
`cascade_arenas_marked` (or the seed) applies the host palette when the
sheet is empty. Red: a `List` row appearing after `set_palette(DARK)`
paints LIGHT.text (15,23,42); with one unrelated rule it paints DARK.text.

**T94.6 — R-h-shell-4: `restyle_subtree` drops `@media` rules.** It
cascades with the composed sheet, and its debug cross-check compares
against the composed sheet too. Red: font size 30, then 14 after
`restyle_subtree`, with no assertion firing; then the cross-check shown
firing on an injected uncomposed cascade.

**T94.7 — R-h-shell-1: paste presses Enter and never releases it.**
Paste-as-typing sends a newline as a press and a release (or as text, if
the focused widget takes text), and returns what its rustdoc says. Red:
clicks 1→2 on pasting "line\n" into a focused Button, and the next real
Enter swallowed.

**T94.8 — R-h-shell-3: a space in a focused field runs `on_key`.**
`focus_owns` withholds `Key::Space` as it withholds `Key::Char`. Red: the
hook saw Space 1 while the field took "a b". Siblings: every key a text
field consumes as text (list them from the widgets' `on_event`).

**T94.9 — R-h-platform-1: shortcuts on non-Latin layouts.** On D2: when
Ctrl, Alt or Super is held and the logical key is not ASCII, the shortcut
matcher falls back to the physical key, for clipboard keys, accelerators
and widget shortcuts; text entry keeps the logical key. Red: the layout
probe's `ru 'с' -> None` as a translate-level test over synthetic key
events (`us 'c'` stays `Some(Copy)`); and a test that typing 'с' without a
modifier still inserts 'с'. The live xkb leg is a measurement, not a gate.

**T94.10 — R-h-gpu-1, with R-h-gpu-2: the atlas grows for the wrong
image.** `collect` keeps the highest-ranked overflow, so the image atlas is
grown when images overflow it. Red: order [1,2,3] leaves id2 and id3 at
[250,250,250] with `give_ups` 1, 2, 3 and no growth; green as order
[2,1,3] reads today. Run under lavapipe in `just gpu`, and on the reference
GPU once. R-h-gpu-2's rustdoc (the shared atlas T92.82 removed) is
corrected in its own commit, before the fix, since its premise is what the
fix contradicts.

**T94.11 — R-h-agent-1: `expect_absent` passes on any error.** It passes
on NOT_FOUND only and fails on AMBIGUOUS, INVALID_PARAMS and anything
else, naming the code. Red: `#save` on two nodes, `#head >` and `%x` all
returned Ok; both directions: `#head` present once is Err, an absent id is
Ok.

### M94b — gates that list what they claim

**T94.12 — R-h-widgets-1: `style_reads` measures 38 of about 85 kinds.**
The test asserts that every `Widget::KIND` in the workspace appears in its
table (or in a named exemption with a reason), then fixes each mask the
full table shows wrong: BORDER on `RangeSlider`, `SplitPane` and
`PaneGrid`, WIDTH/HEIGHT on `Modal`, and whatever else it finds — each mask
its own commit with its paint or layout shown. Red: the kind-coverage
assertion names every missing kind (about 47).

**T94.13 — R-h-gates-1: `agent_transport` exits 0 with no display.** The
recipes that run it set `FULGURITE_REQUIRE_DISPLAY` unless allow-skip is
set. Red: the test run with `DISPLAY` unset under the recipe exits 0 today.

**T94.14 — R-h-gates-2: an allowed skip is recorded as a pass.** Skips are
reported structurally (a skip file the step writes, read by `ci.sh`),
not by a free-text marker; covers `shell-debug-assertions` and
`dev-shape`. Red: an allow-skip run's record says `pass` where it skipped.

**T94.15 — R-h-gates-3: name-filtered gate lines can run zero tests.**
Every gate line that selects tests by name asserts at least one ran.
Red: rename a test one such line names; the recipe exits 0 today.

**T94.16 — R-h-gates-5: a stale zero-test allowance.** The checker refuses
an allowance whose binary now lists tests or no longer exists, and the
false reason is corrected. Red: the stale entry passes today.

**T94.17 — the critic's item: `audit_is_inert`'s sweep leaves out kinds.**
Not a finding (the critic filed it as a gap). Shown first: list the kinds
the sweep omits; if one is not inert under the audit, file it as
`R-h-close-<n>`. Then the sweep covers every kind, by the same table
T94.12 builds.

**T94.18 — R-h-shell-5: one allocation per pump with a subscription.**
An `alloc_gate` arm with a running subscription, held at 0. Red: 100
allocations over 100 pumps (0 without a subscription). **Kill rule:** the
fix ships only if the arm reads 0 over 100 pumps and the idle frame arm
stays inside its own spread on instruction counts. If either fails, the
arm ships at its measured count with the reason, and the finding closes
`measured`.

### M94c — widget S3s, docs and statuses

**T94.19 — the other widgets' S3s and S4: R-h-widgets-2 to -8.** One commit
each: `Pad` hover on `Event::Hover` (-2); `RangeSlider` takes `Slider`'s
M57/B14 fixes (-3); `Toast` measures at its paint width (-4); a release
below the last row chooses nothing (-5); `MenuBar` clips or shrinks its
titles to its box (-6); `Collapsible` offers its body height minus header
(-7); `PageLabel` keeps the digits a page count can have (-8). Each red
from its probe's figure.

**T94.20 — R-h-text-5, R-h-text-7.** `TextArea` handles the wheel; a
`TextArea` and `RichTextEditor` can be named, and `SearchField`'s name sits
on its focused node. Red: `wheel handled: false`; the a11y tree's missing
name.

**T94.21 — R-h-agent-2, R-h-agent-3, R-h-agent-4.** A `since` beyond the
current frame answers with a `reset` flag (-2); `raw::read` refuses when
the producer grew between its calls (-3); `>` inside a `~text` term is not
a step (-4). Red from each probe.

**T94.22 — the platform statuses: R-h-platform-4, R-h-platform-2,
R-h-platform-3.**
- R-h-platform-4, on D5: M92's ledger row for R-g-desk-6 is re-statused
  `split` (its X11 half as it stands; the Wayland and minimised halves
  `open`), with this finding cited. Building the pacing is a later task
  gated on presents per second, not part of M94.
- R-h-platform-3: shown under Xephyr first (a synthetic focus-in press). If
  it goes red, fix it; if not, `not-reproduced`.
- R-h-platform-2 (macOS Option) stays `open`: no Mac. It is never marked
  `fixed-unshown` without a built fix.

**T94.23 — docs and claims: R-h-style-3, R-h-embedded-1 to -5.**
- R-h-embedded-1, on D3: the RAM gate asserts `UI + NODES × PER_NODE_RAM`
  for the fixture's real tree against the budget scaled to its node count.
  Red: the probe's figure over the scaled budget, or green with the
  margin printed beside the bound.
- R-h-embedded-2, on D4: the book withdraws "too deep does not compile";
  an opt-in `stack_bytes(DEPTH) <= BUDGET` assertion a firmware can name is
  added and shown refusing a 40-deep tree at 8 KB.
- R-h-embedded-3: a gate compares the book's quoted caret and RAM figures
  with the fixture's output (or the book cites the results doc instead of
  quoting); red on today's 9,440 B against 9,832.
- R-h-embedded-4: the tier table is generated from, or checked against,
  the manifest's features.
- R-h-embedded-5 and R-h-style-3: the prose corrected in its own commit,
  with the backticked-identifier and citation checks run.

### M94d — the second review round

**T94.24 — read what nobody read.** Following M91/T91.58, a review round
over the critic's list, in its order of risk: `retain.rs`'s region merge
and age ring under buffer age; a fuzz probe of `wire.rs` decoding;
`spawn.rs` chain indices across a cancel and a swap (R-h-shell-2 suggests
more there); the derive's enum switch and flow and grid lowering under
`Boundaries`. Its findings are filed in the results doc as
`R-h-close-<n>`, each with a ledger row, and every one of them is fixed in
M94d, S3 and S4 included (the owner's word, 2026-12-02), under §1's
protocol. After M94d closes, a new full review of the whole repository is
run at its close and the next milestone is planned from it.

## 3. Order and closes

| Group | Tasks | Depends on | Closes on |
|---|---|---|---|
| M94a | T94.0–T94.11 | nothing | `just ci-verify` |
| M94b | T94.12–T94.18 | nothing; T94.12's mask fixes touch widgets T94.19 touches, so take T94.12 before T94.19 | `just ci-verify` |
| M94c | T94.19–T94.23 | M94a, T94.12 | `just ci-verify` |
| M94d | T94.24 | M94a | `just ci-verify` |

Each close is cited in AGENT.md's queue entry with its SHA, and a `just ci`
run's failures are fixed one commit each, as in every close since M91.
Before a full CI run, a group runs `just dev-shape` and the GPU recipes
locally whenever it changed a function signature in a crate the agent
feature reaches (the lesson of M64b's second red run).

## 4. Decisions — all DECIDED 2026-12-02

| | Question | Decision | Changes |
|---|---|---|---|
| D1 | Does a cancel end running subscriptions? | No: a cancel ends jobs only | T94.0 mints subscription senders outside the epoch |
| D2 | Fall back to the physical key under Ctrl/Alt/Super on a non-Latin layout? | Yes, for shortcuts; text keeps the logical key | T94.9 |
| D3 | Does the 24 KB per 100 nodes budget include widget structs? | Yes | T94.23 asserts the real tree |
| D4 | Enforce a stack budget, or withdraw the book's claim? | Withdraw now, offer an opt-in assertion | T94.23 |
| D5 | Wayland and minimised-X11 pacing now, or re-status? | Re-status now, build later | T94.22 |
| D6 | Does a cancel silence a sender the application holds itself (`Host::sender`)? | **DECIDED 2026-12-02 as recommended** (the owner: "all as recommended"): no, it delivers until the application drops it; a cancel ends the jobs a host spawned | `d4acbae3` mints `Inbox::sender` at `Inbox::LIVE`; kept |
| D7 | Does the panic screen's R fall back to the physical key on a non-Latin layout? | **DECIDED 2026-12-02 as recommended**: yes, as D2 does for shortcuts: a character outside ASCII reads as the physical key's US character, so the key marked R retries on any layout (R-h-close-31) | the commit `fix(T94.22, R-h-close-31): ... (owner, pending)`; kept |

**The questions M94's batches raised, DECIDED 2026-12-02, each as
recommended** (the owner: "all as recommended"):

- **R-h-close-35:** ship the clip-context fix at +0.33% of a `grid` frame;
  it overrides that kill rule for this fix alone. Built as M95/T95.28.
- **R-h-embedded-1:** the RAM budget is judged on a 100-node tree, as it is
  stated, not scaled to the fixture's 11 nodes. Built as M95/T95.29.
- **R-h-close-48:** a library the stamp refuses is closed (§2.5's own three
  conditions); kept.
- **A subscription refused at the cap** is not retried while declared; the
  application is told `NotStarted`. Kept.
- **The four smaller ones, each kept as built:** a pasted newline into a
  `Combobox` acts as Enter; `:selected` beside a `List` is left to W1010;
  the undeclared paddings and `RangeSlider`'s border stay undeclared; a
  `Veil` honours its styled size.
- **The cost rule:** M95's Q8.

## 5. What this plan does not do

- **No speed or optimisation work.** No finding is a speed regression and
  no bench was run; T94.18 is the one cost finding, and it has a kill rule.
- **M86's T86.2–T86.4 and M64's T64.13/T64.14 stay unbuilt.** Their kill
  rules fired and nothing in the review changes those readings.
- **No fix on reading alone**, including R-h-platform-2 and -3.
- **Wayland frame-callback pacing** is not built here (D5).
- **No new feature milestone before M94a closes.**

## 6. What building found

Each task records here where the plan was wrong.

- **T94.0: a cancel still silences `Host::sender()`.** D1 says a cancel
  ends jobs; a subscription's sender is now minted at `Inbox::LIVE`,
  which no cancel reaches. An untracked sender an application holds
  (`Host::sender`, as `examples/wake-gate` uses) is neither a job nor a
  subscription and is still silenced by any cancel. D1 does not say
  which side it is on, so it was left as it was and is a question for
  the owner.
- **T94.1: R-h-frame-2 did not reproduce, and the funnel does not mark
  the consumer.** `Event::Focus` bubbles, so its consumer is the old or
  new holder or an ancestor of one: the holder is under its own mark,
  and an ancestor is on the path layout walks to reach that mark. A
  `Tooltip` losing focus to a `Modal` and a `PickList` opening when a
  `Modal` put focus on its trigger (both consumed at the composite,
  above the focused part) drew the same under `Boundaries` as under
  `Everything` with the consumer mark removed. Recorded rather than
  fixed on the reading (§1 rule 1); `Driver::focus_moved`'s rustdoc says
  so.
- **T94.1: the old-focus mark matters only for layout.** Paint reads the
  focus bit live on every frame that is not skipped, so a ring or a
  larger handle repaints from the new holder's mark alone (a
  `RangeSlider` read 0 pixels different with the old-focus mark
  deleted). What the mark is for is layout that reads the focus bit in
  a node that declines the blur event: a `NumberInput` commits on blur
  from its layout. And the node must sit off the path layout walks to
  the new holder, or it is laid out as a sibling whatever is marked: the
  first version of R-h-gates-4's test, the field beside the next
  control, stayed green under the injection.
- **T94.2: the review's pointer leg for R-h-text-1 was vacuous.** It read
  green because the host's stand-in measurer reports no clusters, so a
  press landed at the end whatever its x. Under a per-character
  measurer, Shift+click during a composition panics like Shift+Home; a
  press commits the composition now too.
- **T94.2: R-h-text-3 had a sibling the plan did not name.** `TextArea`'s
  Home/End on a *wrapped* visual line took the line's first and last
  clusters, which a break inside a run of combining characters puts
  mid-grapheme (End caret 3 in "abe\u{301}xyz" four columns wide). Fixed
  in the same commit.
- **T94.2: R-h-text-2 is refused, not refreshed.** `move_line` has no
  measurer to reshape with; with stale clusters it moves by `\n` line
  and character column.
- **T94.3: the placeholder does not join `shaped_key`.** Built as the
  plan said, it cost 8 B a `TextInput` on the target and tripped
  `fixtures/embedded`'s `Ui` budget, the same 8 B M92/T92.96 removed.
  The field is private behind `set_placeholder`, which clears the memo:
  no byte, and an API break under M92's D4.

- **T94.4: the lowering cannot refuse what the plan gave it.** It sees
  no tree, so it cannot know whether a `:selected` rule reaches a row;
  it already refused every `:selected` that is not row-shaped. The
  run-time reader is covered by the matcher instead: `Interaction::holds`
  refuses any state outside `StateSet::MAIN`, the states a main-table
  node can carry, which also closes the review's unshown sub-claim
  (`:disabled` below `alloc` met by every node). `include_lss!` refuses a
  `:selected` rule whose subject names no id or class only in a tree
  with no row template at all (`ArenaNames::any_template`): a kind is not
  checked against the template's root, and a `List`'s template counts
  as a `Repeat`'s, as `contains_root` already did; `W1010` now reports
  what those let through as unmatched.
- **T94.5: the cascade is skipped under LIGHT with no rule**, not run
  for every empty sheet: the arena's seed is LIGHT's, so the cascade
  would write what it starts from, and the default application pays
  nothing. An arena nested inside a template is still never cascaded (a
  documented limit), so its rows keep LIGHT's roles under any palette.
- **T94.6: "debug builds check" never ran in the shell.** This
  workspace's dev profile builds `fulgurite-shell` with debug
  assertions off (`Cargo.toml`, the rasteriser's speed), so a
  cross-check written in the shell is dead in every test run but `just
  shell-debug-assertions`. The witness is the core's
  (`style::witness_cascade`), which compares every node, the subtree
  included, with a full cascade under the sheet the caller says is in
  force; `cascade_roots`' own witness could never see a wrong sheet,
  since it cascades and compares under the one it is handed. The plan's
  second sibling, the widget-state watch fed the uncomposed sheet, was
  shown red too (`#agree:checked` named only in a media block).
- **T94.7: a press and a release does not close the finding.**
  Activation is on the press, so a pasted line would still click the
  button. A line ending now reaches only a node with a caret or one
  that has taken a character of the paste, and every press is released.
  Every caret widget in `fulgurite-widgets` has its own `Node::paste`,
  so none of them reaches this path: the release is pinned on a
  focusable leaf that types through `on_event`, and a first held test
  on a `TextInput` stayed green with the release removed, its setup
  silently not happening.
- **R-h-close-1 confirmed** (`TextInput::probe` left the placeholder
  out): 16 px probed against 224 laid out, warm and cold.
- **T94.8: the accelerator went red before the key hook did.** The
  review's probe counted `on_key` only; with a Space accelerator in the
  menu, a space typed into a field ran it first (on_menu 2 against 1),
  so the hook's leg is shown with the entry disabled. Ctrl+Space in a
  field is still a shortcut, offered as before.
- **T94.9: the physical key had to reach the translation, not only the
  clipboard.** `translate::keyboard` and `keys::deliver_key` take it now
  (an API break, M92's D4), and `translate::shortcut_key` is the one
  answer both the window's clipboard path and every posted `Key` read.
  Two things outside D2 were seen and left: `key_of` lower-cases ASCII
  only, so a Cyrillic capital typed with Shift is `Key::Char('С')` where
  `Key::Char`'s rustdoc says the windowing layer lower-cases; and the
  panic screen's R (retry) reads the logical key with no modifier, so on
  a Russian layout it is 'к' and only `app.retry` retries. A release
  reads the modifiers held when it arrives, so Ctrl let go before C
  gives a press of `c` and a release of `с`; nothing pairs a character
  key's press with its release.
- **T94.10: the path variant was shown too.** The review named it and
  showed only the images: a 1200² filled path under two 600² images that
  cannot fit left 14 of 25 tile probes undrawn with the path atlas at
  1024² and no growth, on the RTX 4070 and lavapipe alike. The rank also
  keeps the wider of two images wider than the atlas, which last-wins
  did not, so one growth holds both.
- **T94.11: `%x` is not malformed grammar but a row key that is not a
  number.** The agent answers INVALID_PARAMS for it all the same, and
  `expect_absent` now fails on it, naming the code.
- **D6: two older tests used `Host::sender` as a job's sender.**
  `cancel.rs`'s "a sender minted before the cancel stays cancelled" and
  `deferred.rs`'s per-frame drop cap took an application-held sender to
  stand for a job; they take `Inbox::tracked_sender` now, which is what a
  spawner is handed, so both claims still hold. Built as its own commit
  (`d4acbae3`), the last before this ledger, with no finding id.

- **T94.12: the kinds were 81, and the table measured 33.** The review
  counted "about 85" from `const KIND` sites. Read mechanically
  (`fulgurite-widgets/tests/support/kinds.rs`, the literals of every
  `const KIND: &'static str` in the two framework crates), there are 81
  strings. The table measured 33 of them, and its 38 rows included the
  five derived fixtures. 79 are measured now; 80 with `shader`. `vacant`
  is exempt: it is private and no one can place it.
- **T94.12: the probe had two vacuous corners of its own.** Hits were
  asked at the box's centre alone, so a part a node keeps for itself away
  from the centre measured as unread. A `SearchField`'s x is the case, and
  its right mask was called wrong (`b7b7bcbc`, a 9×9 grid now). Two setups
  could not show their field either. A `Selectable` on a line that fits
  has no `overflow` to cut. The linked `Markdown` was never probed, so its
  focus ring could not show (`14011c9d`).
- **T94.12: the full table showed 27 widget types wrong, not four.**
  Twenty of them omitted what every node whose hit lands on itself reads:
  `cursor`, and the dims `record_painted` shades its background by. The
  rest declared a field nothing reads. The decisions, each in its commit:
  - **Honoured:** a border on `SplitPane` and `PaneGrid`, drawn last over
    the panes. `scripts/check_fill_paint.sh` then held both to the fill
    too. Also a `Veil`'s own width and height, through `within_own_size`.
  - **Stopped declaring:** a border on `RangeSlider`, as on `Slider`.
    Padding on `selectrow`, the strips and `DataGrid`. Width and height on
    `ContextMenu` and `Tooltip`, which are their content's box. A cursor on
    `Labelled`, whose hits are the control's. A weight on `Markdown`,
    whose spans carry their own.
- **T94.12: `Modal`'s width looked honoured in the table.** A derived
  column tightens a `Fixed` child's offer, so in `style_reads` the width
  moved the veil. `max-height` showed the defect there, and
  `veil.rs`'s new test shows it alone (400×300 for a 200×150 style).
- **T94.12 and T94.17: each fix showed its red from a pending list.**
  Each test kept the kinds it found wrong on a list a kind could only
  leave by agreeing. A listed kind that agreed failed the test. Each fix
  took its own kinds off, and the last fix removed the list.
- **T94.17: "about ten" was forty.** Held to the same 81 kinds, the
  sweep's tree lacked 40. Thirteen are leaves the audit probes; the rest
  are parents whose leaves it probes in their place. Two of the new leaves
  were not inert. `List` and `Dyn` took the provided `probe`, which is
  `layout`, and wrote the probe's box into their own arena, where paint
  reads it (R-h-close-25, -26). Each now answers from the rows the frame
  laid out, as `Repeat` has since M27/T27.10.
- **T94.13: the gate the finding named had not run at all.** Making
  `dev-shape` require `agent_transport`'s display could not be shown red
  through the recipe: cargo-nextest lists a binary a second time with
  `--ignored`, and the `harness = false` main answered both lists with its
  test, so nextest counted it ignored and never invoked it, display or
  not, from `f8fcd626` on (R-h-close-28). The finding's "exits 0" was true
  of the binary alone. `test-crates` never built it (`agent` is not a
  default feature), contrary to the finding. **Whether it still passes
  after eight weeks unrun is not known here**: no window was opened on
  purpose, and the one run that did open one (by mistake, with the
  desktop's DISPLAY) was not captured. The next `just ci`'s `dev-shape` is
  its first real run.
- **T94.13 and T94.14 change what a display-less `dev-shape` is.** With
  neither DISPLAY nor WAYLAND_DISPLAY it now fails unless
  FULGURITE_ALLOW_SKIP=1, which records `dev-shape: agent_transport's
  window` as a skip. Under an allow-skip `just ci`, `selftest-build` is
  recorded as a skip as well when the checks it runs drop a requirement;
  that is what it ran.
- **T94.14: masking the fonts does not make shell-debug-assertions a
  skip, it makes it fail.** Three tests need a system face whatever
  FULGURITE_REQUIRE_FONTS says (`partial_text_edge` twice and
  `paste_measurer`), so the red was shown unmasked: the requirement
  dropped, the record `pass`.
- **T94.18: the kill rule's first reading was a path length.** The base
  binary ran from a path one character longer and read 6.7 instructions a
  frame lower on every run; a byte-identical control at the fix's path
  length read what the fix did (`docs/results-allocation.md`, "A running
  subscription").
- **T94.15's wrapper broke a caller no check of its own ran.**
  `fonts_masked.sh` fails a leg on any line containing "skip", and
  `tests_ran.sh`'s count line repeats the command's `--skip` arguments;
  `just dev-shape` found it (`2d07955e`).
- **The extra item reproduced.** `firmware_data` was sized by nothing:
  a planted `RangeSlider::paint` growth read +0 on all six gated lines,
  and +156 B on its own once printed (R-h-close-27).

- **T94.19: R-h-widgets-4 was four widgets.** `Badge`, `Chip` and
  `Button` measured their text at the whole offer too; they paint it at
  its measured width, centred, so a long text did not lose a line but
  started inside the left padding (x 0 against 7, 12 and 14). All four
  measure in `ops::text_room` now. That reached the menu row, a
  `Button<_, _, true>` that reads no padding (R-h-close-2), and made its
  padding narrow the room its label wraps in; the extra item's test
  caught it, and `Button::label_room` measures a row in its whole box
  (R-h-close-29).
- **T94.19: the strips had no padding default to remove.** The extra
  item named them beside the menu row; their defaults are
  `Style::default()`'s zero, and so is `DataGrid`'s.
- **T94.19: R-h-widgets-6 is clipped, not shrunk.** Clipping keeps each
  title's hit target the size it is drawn; a title past the edge is
  reached by the keyboard's roving title, and its menu opens clamped to
  the window.
- **T94.19: a `PageLabel` sized for `u64::MAX` on every target cost
  `firmware_data` +214 B**; sized for `usize::MAX` on the target, +32.
- **T94.20: the review's wheel probe could not have gone green.** It
  wheeled down (`dy` -60) over an area whose caret, and so its view, is
  at the end; a fixed area declines that, so the gesture chains. The
  test wheels to the bottom, asserts the decline, then wheels up. The
  host's stand-in measurer puts no caret on a line, so the test shapes
  with the pinned face, and `layout`'s caret-follow had to stop undoing
  the wheel (`TextArea::wheeled`).
- **T94.20: the name check read the container.** The new
  `the_focusable_node_of_a_named_control_carries_the_name` checks every
  focusable node under a named row: the choosers' trigger field was
  unnamed like `SearchField`'s and is fixed with it. A `Select`'s menu
  and a `Menu`'s option list, focusable lists whose rows speak, carry no
  name and are listed (UNNAMED_LISTS); naming them is not this
  finding's fix. A `Select`'s trigger publishes its current option as
  its name, not the control's. All three are R-h-close-34, fixed in the
  second batch, and the list is gone.

- **T94.21: R-h-agent-2 had two siblings.** `app.logs` and `app.perf {
  since }` take a cursor too, and answered one past the frame as an empty
  page and as zero frames; both carry `reset` now. **R-h-agent-3's error
  is a type now** (`raw::ReadError`): a bare size could not say "never
  settled" without the loader's message reading "over the cap".
- **T94.22: R-g-desk-6's open half is three platforms, not two.** winit
  0.30 emits `Occluded` on X11, macOS, iOS and the web only; Windows is
  listed unsupported like Wayland, and the `Occluded` arm's comment said
  Windows reported a minimised window. The re-statused half names it.
- **T94.22: R-h-platform-3 reproduced on Xephyr, after one false
  reading.** Up held through XTest while a dummy X window had focus, then
  the focus moved to the tally: 10 steps, not 1, because the server's
  autorepeat kept pressing the held key into the window that now had
  focus. With autorepeat off for the probe (restored after), 1 step, and
  0 with the fix. A `KeyEvent` cannot be built outside winit, so the
  test pins the decision (`translate::key_reaches`) and no live gate
  holds the four call sites; the probe is the evidence.
- **T94.22: the panic screen's R (R-h-close-31) is D7**, built on the
  recommended answer in its own commit. `translate::latin_key` is D2's
  fallback without its modifier test.
- **T94.23: R-h-embedded-1 is not fixable inside D3.** The fixture's
  real tree on the target is `UI + NODES x PER_NODE_RAM` = 1,184 + 11 x
  200 = 3,384 B, against 24 KB per 100 nodes scaled to 11 nodes, 2,703 B:
  125% of the budget. D3 says the gate asserts that, and the plan says
  only "red, or green with the margin printed", so the gate cannot land
  green and nothing written says what changes: the budget, the fixture's
  `TextInput` (948 of the 1,184 B), or how a fixed cost scales. Left open
  for the owner; nothing was committed for it.
- **T94.23: R-h-embedded-3 cites instead of gating.** The chapter says
  what the partial update does in words and names the results section and
  `just stack`, which print the figures beside their bounds.
- **T94.23: R-h-close-32's edge tests did not need the skip path.**
  `partial_text_edge.rs` said it was pinned to DejaVu Sans and read the
  system's copy; the committed copy (`tests/fonts/`) is the same face, so
  both tests take it and need no system face, and `fonts_masked.sh`'s
  pinned leg runs them. Only `paste_measurer`'s session case, which lends
  the system's face, goes through the requirement. `damage_scale.rs`
  reads the system's DejaVu too and falls back to block glyphs with a
  line on stderr; it passes masked, so it is not this finding, and is
  reported rather than fixed.
- **T94.20 (R-h-close-34): a `Button` gained a name of its own.** A
  `Select`'s trigger is a `Button`, which publishes its text as its name;
  `Button::set_name` makes the text the value instead. The test holds a
  combo box's focusable parts to the control's name and not every
  control's: a video's play button is named "Play", rightly.

- **T94.24 (R-h-close-35): every correct fix is per-command work, so the
  kill rule fires.** A command's hash says what it draws and not which
  clips it is drawn under, so the fix signs each recorded command with
  its clip context (a fold per push and pop, an `xor` per command, 0
  under no clip so an unclipped hash is unchanged). Built, it is green:
  the four minimal cases 1,400/1,400/1,416/0 px to 0, the property sweep
  7 (`Incremental`) and 141 (`Streaming<64>`) of 2,000 sessions to 0. On
  instruction counts (`setarch -R taskset -c 2 perf stat`), `retain`
  read 57,546,046,629 to 051,632 at the base and 59,117,9xx,xxx (+2.73%)
  with the fix; with the push/pop bookkeeping trimmed, 58,756,15x,xxx
  (+2.10%); `grid` +20.4M (+0.33%) either way, against a spread of
  23,194. The `retain` arm records about 120M commands, so no form that
  touches each command can stay inside a 5,003-instruction spread. Not
  committed; the fix and its test are
  `target/review-probes/m94d-retain/fix-r-h-close-35.patch`. **For the
  owner:** ship it at +0.33% of a full `grid` frame, or keep the S2 open
  as measured.
  **Shipped in M95/T95.28 (2026-12-02), on the owner's word over the kill
  rule**, re-measured against a placement control (M95's Q8): the base
  with the same `see` indirection and no clip context. Seven interleaved
  runs each, `setarch -R taskset -c 2 perf stat -e instructions:u`:
  `retain` base 57,546,050,022 (spread 4,351), control 57,354,223,351
  (3,238; the placement alone read -0.33%), fix 58,756,155,358 (6,435):
  **+2.44% against the control**, +2.10% against the bare base. `grid`
  (`GRID_LOOP=3000`) base 5,675,247,533 (755), control 5,675,315,844
  (778), fix 5,693,631,627 (667): **+18.3M, +0.32% against the
  control**. The patch applied to `crates/fulgurite/src/retain.rs`
  unchanged; its test was merged into `tests/retain_property.rs`, which
  T94.24 (R-h-close-36) had since committed with clips off, and gained a
  glass-and-clips sweep (8 and 91 of 2,000 sessions red before, 0 after).
- **T94.24 (R-h-close-51): the root-free step cost the desktop 3.6% to
  5.6%.** Three forms of a step decided on the squared distance were
  measured on `raster_rows cards` (120 shadowed cards; base spread 64
  instructions over ten runs): +4.58%, +5.62% and +3.56%, each firing. The
  shipped fix leaves the desktop's code as it was and gives the device the
  root IEEE rounds (`Math::sqrt_rounded`), which is `f32::sqrt` to the
  bit: the desktop read 3,997,393,786 and 789, inside the base's spread.
  The finding's 4-level line was R-h-close-52's cull (a line at
  x = -0.45, its `width / 2` box left of column 0): 4 levels with only
  the canvas's cull put back, none with the fix. 7 of 30,000 random
  lists still differ by one level (rounded rects, rings, a line), which
  the device crate's rustdoc and `docs/seams-decision.md` now say.
- **T94.24 (R-h-close-53): the real-glyph tests never saw R1-F8.** Their
  doc said a glyph blit truncating a fractional far edge would show
  there. R1-F8's own injection (`blit_glyph`'s far edges by `as i64`)
  left both green, and left `partial_text_edge.rs`, the gate that owns
  R1-F8, green too: since M57/D6 the surface snaps a region outward
  before the blit sees it, so the blit's `ceil` decides nothing. The
  comment says what the tests see; the R1-F8 gate's blindness is
  reported below, not fixed.
- **T94.24 (R-h-close-36): the per-command arms cannot price a branch
  nothing runs.** `grid` (no glass) moved +730k and `glass_damage`
  (blurred panels) -220k under a fix whose changed branch neither
  executes; a control, the base with `black_box(rect)` in that branch,
  moved them +140k and +96k. Across builds these arms carry placement,
  not work (with ASLR off the heap starts after the image). The fix's
  first form, snapping every panel's source in `Recording::glass`, was
  green the same and was not kept: a blurred panel's source reaches 4 px
  past its rect and needs no snap.
- **Seen, not filed** (for the next round; neither is in this batch).
  *Both filed and fixed by M94d's second batch: R-h-close-55 and -56.*
  - `partial_text_edge.rs::a_fractional_far_edge_is_redrawn_through_its_last_row`
    cannot fire on R1-F8: with `blit_glyph`'s `ceil` on both far edges
    replaced by a truncation (`software.rs`, `blit_glyph`), the file reads
    2 passed. The blit's clip arrives whole-pixel from `Surface::render`'s
    snap, so the protection it names is that snap's, not the blit's.
  - `num::sqrt` is far off on subnormals (1.0e-20 for the root of
    1e-45, whose root is 3.7e-23): its bit-halving seed assumes a normal
    exponent, and `sqrt_is_accurate_enough_to_measure_with` sweeps from
    `f32::MIN_POSITIVE` up. Show it with `num::sqrt(f32::from_bits(1))`
    against `f32::sqrt`. `sqrt_rounded` scales subnormals first.

- **T94.24 (R-h-close-43): an address and a size cannot tell a
  single-field parent from its only child.** The finding's fix shape --
  pass the size and answer the outermost node of the exact span -- is
  right for the enum and the struct, and would have moved
  `bind_index.rs`'s "single-field parent" case (`ui.solo.only`) from the
  label to its parent: the two share address and size. Marking the
  parent is safe (its subtree holds the label) but coarser, so the derive
  also passes the target's node count when it is a widget, through an
  autoref `Probe`, and an ancestor always has more nodes. A non-widget
  target (a popup's `open`) keeps count 0 and the outermost answer. The
  static-vs-vtable sweep now asks 109,056 targets (every offset at every
  node's size and count), all agreeing. `List`, `Repeat` and `Dyn` keep
  their children off the inline memory, so they named themselves before
  and after.
- **T94.24 (R-h-close-40): not retried, and why.** The finding allowed
  "retried or not reported running"; the fix does the second.
  `subscriptions_running` now counts a listed subscription only while
  the ledger holds a job for it that may still deliver
  (`JobTrack::is_running`), which also drops a stream whose body
  returned or panicked. Retrying inside the diff would report
  `NotStarted` every frame while the cap is full, and restart a finished
  stream for ever; the application hears `NotStarted` through `failed`
  and can un-declare for a frame. **For the owner:** if a refused
  subscription should start by itself once a slot frees, that needs a
  spawner that says *why* a job ended (refused or returned), which
  `Spawner::spawn` does not today.
- **T94.24 (R-h-close-41): no spawner is retried, no job is not.** A
  subscription refused for want of a spawner is taken back by
  `set_spawner` and starts on the next frame; one whose kind `job_for`
  does not know stays declared and unstarted, since asking again
  answers the same. Neither is counted started, running or stopped.
- **T94.24 (R-h-close-39): a dropped host stops every job, not only
  subscriptions.** `Ledger::stop_all` tells one-shot jobs and chain steps
  too: their inbox is gone with the host, and a swap re-issues them from
  `Host::reissuable`, read before the drop. book/src/events.md and
  `Host::reissuable` said the old worker "is not stopped"; both now say
  it is told to.
- **T94.24 (R-h-close-37): the method name was the same defect.** The
  exporter wrote each recorded method into the assert's format string,
  so a name holding `{` or `"` would have become format syntax; it is an
  argument now, and that is the only change the two committed exports
  carry.
- **T94.24 (R-h-close-56): the obvious range check cost 15%.** On a probe
  timing `num::sqrt` over normals (no bench arm runs the device's
  `Soft`), `!(x >= MIN_POSITIVE && x < INFINITY)` read 46.0 instructions
  a call against the base's 40.0, and an unsigned compare on the bits
  (one subtract, one compare) read 40.0, the same as the base and as a
  placement control. The latter shipped.
- **T94.24 (R-h-close-55): the damage-edge test is held by two
  mechanisms.** With only the blit's `ceil` truncated it is green, with
  only `Surface::render`'s snap removed it is green, and with both it
  fails at 107 px. It stays as the end-to-end case; R1-F8's gate is the
  new clip test, which fires at 107 px in row 173 and 4 in column 100
  under the blit's injection alone.
- **T94.24 (R-h-close-45): the `toml` crate moved the ABI stamp.** The
  first fix (`8838f2b1`) parsed the manifest with `toml`, already in the
  build as `trybuild`'s dependency. As a dependency of
  `fulgurite-reload` it turned `./scripts/abi_stamp.sh`'s workspace-copy
  leg red, refusing a library built the same way (`Cargo.lock` hashes
  `19:..` here and `18:..` in the copy). `direct_lock_hash` hashes every
  locked package whose *name* is a direct dependency, and the lock holds
  two `toml`s (1.1.5 for `trybuild`, 0.8.23 for `system-deps`), of which
  the copy's pruned lock keeps one. That is a stamp defect outside the
  batch, reported, not filed (the fourth batch filed and fixed it as
  R-h-close-57); the fix reads the two keys by hand
  (`manifest_names`, `5bc12f4d`), in every form TOML writes a one-line
  string.
- **T94.24 (R-h-close-48): closing a refused library is §2.5's own
  rule.** `docs/plan-window-reload.md` §2.5 defers unloading until three
  things hold: no thread may run its code, no `'static` of it survives,
  no panic hook points into it. A library `Build::open` refuses meets all
  three (only the stamp call ran, and returned; the stamp is copied; no
  boot, so no hook), so it is closed; an accepted one is not, whatever
  its boot does. §2.5 carries the amendment.
- **T94.24 (R-h-close-46): the loop keeps the unlink of an unchanged
  build.** Whether a build's bytes are the running library's is known
  only on the loop, so the builder thread copies every build and the loop
  unlinks a copy that changed nothing; reload-host's copies-left bound (2)
  holds it.
- **T94.24 (R-h-close-44): a fixed name needed a drop.** With the
  process id in a copy's name, a restarted window no longer writes over
  the last run's copies, so a `Reloader` unlinks the ones it names when
  dropped. A process that dies first leaves its own.
- **Batch 2's extra item is not filed.** `subscription_counts` read
  (2, 1) with a subscription `Threads` refused at its `long_cap`, and
  counts its un-declaring as a stop. Its rustdoc defines a start as "a
  job handed to a spawner", which that job was (the refusal is inside
  `spawn`, heard only as `NotStarted` through `failed`), and only tests
  read the count. The rustdoc says the case outright now (`2a0de570`).

- **T94.24 (R-h-close-57): the lock hash is the edges, with a floor.**
  The stamp now hashes the locked package each `dependencies` entry of
  the hashed path packages resolves to, kept when the manifests name it
  as a normal dependency. Two things the finding did not say. A path
  package's entries list its dev-dependencies too, in the workspace's
  lock and a copy's alike, so a name that is both a normal and a
  dev-dependency at two versions hashes both, consistently. And a direct
  name no edge reaches, though the lock holds it, is hashed at every
  version: a lockfile this cannot read then refuses a library rather
  than hashing nothing, which is the direction that would load a
  mismatched one. The accept direction cannot be a live leg without a
  twice-locked crate in the real manifest, so `tests/lock_hash.rs` holds
  it on canned locks; the refuse direction is both (`just abi-stamp`
  locks `fontdue` at 0.9.5 in its copy). R-h-close-45's hand-written
  reader stays: `toml` would no longer move the stamp, but nothing else
  asks for it.
- **T94.24 (R-h-close-58): the unified build hid the default one.**
  Every `--workspace` clippy line builds `fulgurite-reload` with
  `window`, because `fulgurite-macros` takes it so as a dev-dependency.
  `dev-shape` lints the crate alone now. The other crates under
  `crates/`, each linted alone with its defaults, all pass.

## Appendix — every finding, its task and its status

<!-- ledger:start -->
| finding | severity | task | status | note |
|---|---|---|---|---|
| R-h-frame-1 | S2 | T94.1 | fixed | `47e016ce`; the driver's focus funnel tells both holders |
| R-h-frame-2 | S4 | T94.1 | not-reproduced | plausible; no consumer of `Event::Focus` could be built whose missing mark shows: a consumer is the holder or its ancestor, under the holder's mark or on layout's path to it (§6) |
| R-h-style-1 | S2 | T94.4 | fixed | `6fca8e17`; the matcher refuses it, the lowering cannot see the tree (§6) |
| R-h-style-2 | S2 | T94.5 | fixed | `2226a2e1` |
| R-h-style-3 | S4 | T94.23 | fixed | `09684557`; four more comments gave `NodeState` as 88 B |
| R-h-text-1 | S2 | T94.2 | fixed | `134d55a3`; presses too, whose probe leg was vacuous (§6) |
| R-h-text-2 | S2 | T94.2 | fixed | `5cadf709` |
| R-h-text-3 | S3 | T94.2 | fixed | `d7f16344`; a wrapped line's Home/End too (§6) |
| R-h-text-4 | S2 | T94.3 | fixed | `ab02b44c` |
| R-h-text-5 | S3 | T94.20 | fixed | `e851738c`; the review's probe wheeled down at the bottom, which the fix rightly declines (§6) |
| R-h-text-6 | S3 | T94.3 | fixed | `90ae9ce4`; a setter, not the key (§6) |
| R-h-text-7 | S3 | T94.20 | fixed | `a110b876`; the choosers' trigger too; the two focusable lists it listed are R-h-close-34 (§6) |
| R-h-widgets-1 | S2 | T94.12 | fixed | gate `6954edf6` (`b7b7bcbc`, `14011c9d`); masks `9c2d9817` (RangeSlider, undeclared), `89d33546` (SplitPane, honoured), `095abf60` (PaneGrid, honoured), `07253b19` (Veil, honoured); 33 of 81 kinds measured before, 79 of 81 after (§6) |
| R-h-widgets-2 | S3 | T94.19 | fixed | `8f357bfb` |
| R-h-widgets-3 | S3 | T94.19 | fixed | `86d813a7`; grip, knob span, Up/Down/Page keys, and the a11y step |
| R-h-widgets-4 | S3 | T94.19 | fixed | `994cfc8e`; `Badge`, `Chip` and `Button` too (§6) |
| R-h-widgets-5 | S3 | T94.19 | fixed | `05a8cda4` |
| R-h-widgets-6 | S3 | T94.19 | fixed | `5a299867`; clipped, not shrunk |
| R-h-widgets-7 | S3 | T94.19 | fixed | `0da68f2c` |
| R-h-widgets-8 | S4 | T94.19 | fixed | `2460acbc`; `usize::MAX`'s digits on the target |
| R-h-shell-1 | S2 | T94.7 | fixed | `f597dfb3`; a line ending only for a node that takes text (§6) |
| R-h-shell-2 | S1 | T94.0 | fixed | `cd72e86d`; D1 |
| R-h-shell-3 | S2 | T94.8 | fixed | `950eee2c`; the Space accelerator too (§6) |
| R-h-shell-4 | S2 | T94.6 | fixed | `a7e94972`; the witness is the core's (§6) |
| R-h-shell-5 | S3 | T94.18 | fixed | `ded3c20b`; kill rule held: the arm 1.00 -> 0.00 allocs a pump, the idle floor +0.01 instructions a frame, inside its 0.07 spread (§6) |
| R-h-platform-1 | S2 | T94.9 | fixed | `8096bb7f`; D2, `translate::shortcut_key` (§6) |
| R-h-platform-2 | S3 | T94.22 | open | plausible; needs a Mac: winit's Option text with ALT set was never run, and no fix is built (never `fixed-unshown` without one) |
| R-h-platform-3 | S3 | T94.22 | fixed | `6aa4a3a6`; shown live under Xephyr `:73` (Up held across a focus change stepped the tally once), the decision pinned by a test; no live gate holds the wiring (§6) |
| R-h-platform-4 | S3 | T94.22 | fixed | `3fdafab3`; the defect was the status: R-g-desk-6's Wayland and minimised halves `open` in M92's ledger, with Windows (§6) |
| R-h-gpu-1 | S2 | T94.10 | fixed | `b199a3ec`; the path variant shown too (§6) |
| R-h-gpu-2 | S3 | T94.10 | fixed | `e636fe39`; before R-h-gpu-1's fix |
| R-h-agent-1 | S2 | T94.11 | fixed | `a7486a67` |
| R-h-agent-2 | S3 | T94.21 | fixed | `33d9b3f3`; `app.logs` and `app.perf { since }` too |
| R-h-agent-3 | S3 | T94.21 | fixed | `6d263928`; sized again, `ReadError::Unsettled` after four calls |
| R-h-agent-4 | S4 | T94.21 | fixed | `38bc142b` |
| R-h-gates-1 | S3 | T94.13 | fixed | `82463956`; after R-h-close-28's `de9b5a53`, without which nextest never ran the binary (§6) |
| R-h-gates-2 | S3 | T94.14 | fixed | `6c393dbe`; `scripts/requirement.sh` and a skip record per step, held by `check_skip_records.sh` |
| R-h-gates-3 | S3 | T94.15 | fixed | `92a74ce0`, and `2d07955e` for the one caller that grepped the wrapper's own line; 13 lines, held by `check_filtered_tests.sh` |
| R-h-gates-4 | S4 | T94.1 | fixed | `4761ead1`; pinned by a `NumberInput`'s blur commit (§6) |
| R-h-gates-5 | S4 | T94.16 | fixed | `5e9e55c1`; absent entries too |
| R-h-embedded-1 | S3 | T94.23 | fixed | `0ef12425` (M95/T95.29, on the owner's decision: judged on a 100-node tree, not scaled): 23,992 B on the target against 24,576, asserted at compile time and judged by `just stack`; was `measured`, D3's scaled gate red on the fixture's own tree (3,384 B against 2,703 B, 125%) |
| R-h-embedded-2 | S3 | T94.23 | fixed | `4eb556b8`; D4, `fulgurite::assert_stack_budget!` |
| R-h-embedded-3 | S3 | T94.23 | fixed | `e8c40cec`; the book cites, no gate (§6) |
| R-h-embedded-4 | S3 | T94.23 | fixed | `27d5d417`; held by `check_book_tiers.sh` |
| R-h-embedded-5 | S4 | T94.23 | fixed | `a7bfcf0a` |
| R-h-close-1 | S3 | T94.3 | fixed | `5c4214d7`; found by T94.3's batch, filed in `a6792607` |
| R-h-close-2 | S3 | T94.12 | fixed | `41d39c4c`; found by T94.12's full table, filed in `8385ff48`; undeclared padding |
| R-h-close-3 | S3 | T94.12 | fixed | `3ea17f5e`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-4 | S3 | T94.12 | fixed | `16a1172c`; found by T94.12's full table, filed in `8385ff48`; undeclared cursor |
| R-h-close-5 | S3 | T94.12 | fixed | `9420731c`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-6 | S3 | T94.12 | fixed | `041d3102`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-7 | S3 | T94.12 | fixed | `69b49747`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-8 | S3 | T94.12 | fixed | `f04aa8f0`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-9 | S3 | T94.12 | fixed | `d4e7c84b`; found by T94.12's full table, filed in `8385ff48`; undeclared width and height |
| R-h-close-10 | S3 | T94.12 | fixed | `985a119f`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-11 | S3 | T94.12 | fixed | `4a1fd26c`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-12 | S3 | T94.12 | fixed | `2adc7fd0`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-13 | S3 | T94.12 | fixed | `a7288603`; found by T94.12's full table, filed in `8385ff48`; undeclared padding; dims declared |
| R-h-close-14 | S3 | T94.12 | fixed | `8908f127`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-15 | S3 | T94.12 | fixed | `00db39a3`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-16 | S3 | T94.12 | fixed | `cc77efe4`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-17 | S3 | T94.12 | fixed | `b8d09d8b`; found by T94.12's full table, filed in `8385ff48`; undeclared width and height |
| R-h-close-18 | S3 | T94.12 | fixed | `8a0f4110`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-19 | S3 | T94.12 | fixed | `0e661842`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-20 | S3 | T94.12 | fixed | `8062e64d`; found by T94.12's full table, filed in `8385ff48`; undeclared padding; six declared |
| R-h-close-21 | S3 | T94.12 | fixed | `e99472e0`; found by T94.12's full table, filed in `8385ff48`; undeclared font_weight; one seed per form |
| R-h-close-22 | S3 | T94.12 | fixed | `960a0f01`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-23 | S3 | T94.12 | fixed | `ab2d2425`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-24 | S3 | T94.12 | fixed | `20bdcade`; found by T94.12's full table, filed in `8385ff48` |
| R-h-close-25 | S3 | T94.17 | fixed | `f5d17efd`; found by T94.17's extended sweep, filed in `50d64044`; measured from the frame's rows, nothing written |
| R-h-close-26 | S3 | T94.17 | fixed | `fe8aa5fa`; found by T94.17's extended sweep, filed in `50d64044`; measured from the frame's rows, nothing written |
| R-h-close-27 | S3 | T94.15 | fixed | `dba6dbda`; found by M94b's second batch, filed in `b0d96b11` |
| R-h-close-28 | S3 | T94.13 | fixed | `de9b5a53`; found by T94.13, filed in `b0d96b11`; held by `check_test_counts.sh` |
| R-h-close-29 | S4 | T94.19 | fixed | `67e52aa1`; found by M94c's first batch, filed in `58b44d37`; with 994cfc8e's padding read on a menu row (§6) |
| R-h-close-30 | S4 | T94.22 | fixed | `cef6aacc`; found by M94c's second batch, filed in `c54d72df`; the agent's `input.key` and the accelerator's fold too |
| R-h-close-31 | S3 | T94.22 | fixed | `b39d04b3`; found by M94c's second batch, filed in `7fa25363`; D7, built on the recommended answer, owner to confirm |
| R-h-close-32 | S3 | T94.23 | fixed | `5295bd45`; found by M94c's second batch, filed in `4a9726c4`; the edge tests take the committed face, the session case the requirement (§6) |
| R-h-close-33 | S4 | T94.23 | fixed | `c47bdd40`; found by M94c's second batch, filed in `b733260f`; dated, and `firmware-delta` cited for today's size |
| R-h-close-34 | S3 | T94.20 | fixed | `d708505c`; found by M94c's second batch, filed in `342846a6` |
| R-h-close-35 | S2 | T94.24 | fixed | `17898440` and `d485dd72` (M95/T95.28; the second signs a shader bracket's fallback under its rect alone, shipped on the owner's word over its kill rule): against a placement control `retain` +2.44% and `grid` +0.32% of instructions (§6, T94.24); 0 px in the four cases and 0 of 2,000 sessions on both strategies, from 7 and 141; was `measured` |
| R-h-close-36 | S3 | T94.24 | fixed | `7af004dd`; M94d b1; the bare-rect source grown to whole pixels; 13 and 15 of 2,000 sessions to 0 (§6) |
| R-h-close-37 | S3 | T94.24 | fixed | `7572c082`; M94d b2; strings, integers and the method name as Rust literals; an export of every C0 control and a u64 compiled and replayed |
| R-h-close-38 | S4 | T94.24 | fixed | `6f00ddcd`; M94d b2; the uniform section's empty count too |
| R-h-close-39 | S2 | T94.24 | fixed | `9e0f965f`; M94d b2; `Host`'s `Drop` stops every ledger job; shown by count, no clock |
| R-h-close-40 | S3 | T94.24 | fixed | `ec077299`; M94d b2; counted only while its job may deliver; not retried, owner to decide (§6) |
| R-h-close-41 | S3 | T94.24 | fixed | `3a3d46a3`; M94d b2; no spawner retried by `set_spawner`, no job left unstarted (§6) |
| R-h-close-42 | S4 | T94.24 | fixed | `48ff87a2`; M94d b2; `App::subscriptions` said the same |
| R-h-close-43 | S2 | T94.24 | fixed | `570c937c`; M94d b2; `bind::Target` (span and node count); enum and struct fixed, `List`/`Repeat`/`Dyn`/leaf held; +64 B (§6) |
| R-h-close-44 | S3 | T94.24 | fixed | `a0411865`; M94d b3; the copy's name carries the process id; a dropped `Reloader` unlinks its copies, since a restart no longer writes over them |
| R-h-close-45 | S3 | T94.24 | fixed | `8838f2b1`, `5bc12f4d`; M94d b3; `[lib] name` names the output and a missing library is `Failed`; read by hand, not by `toml`, which moved the ABI stamp's lock hash (§6) |
| R-h-close-46 | S3 | T94.24 | fixed | `92714757`; M94d b3; `hot::stage` on the builder thread; shown as bytes the loop thread reads, 4,194,406 to 102 of a 4 MiB library |
| R-h-close-47 | S3 | T94.24 | fixed | `6e0137aa`; M94d b3; shown in `fixtures/reload-host`, built, failed, then swap |
| R-h-close-48 | S4 | T94.24 | fixed | `9d937203`; M94d b3; plausible, shown: 16 mappings of 4 refused copies to 0; closed under §2.5's own three conditions (§6) |
| R-h-close-49 | S4 | T94.24 | fixed | `234ce710`; M94d b3; `raw::read_with`, all three readers |
| R-h-close-50 | S2 | T94.24 | fixed | `7671f06b`; M94d b1; the GPU held, shown under an injection |
| R-h-close-51 | S3 | T94.24 | fixed | `ea317add`; M94d b1; `Math::sqrt_rounded`, after three root-free forms fired the kill rule at +3.6% to +5.6% (§6); the line half was R-h-close-52 |
| R-h-close-52 | S3 | T94.24 | fixed | `7414cc61`; M94d b1; the core's damage ink too, on every backend (GPU shown) |
| R-h-close-53 | S3 | T94.24 | fixed | `ab2cace9`; M94d b1; the committed face and a glyphs-drawn assertion; the R1-F8 claim corrected (§6) |
| R-h-close-54 | S3 | T94.24 | fixed | `44d10590`; M94d b1 |
| R-h-close-55 | S3 | T94.24 | fixed | `795e99dd`; M94d b2; filed in `355e7a1e`; a glyph under a fractional `PushClip` (§6) |
| R-h-close-56 | S4 | T94.24 | fixed | `fb896a25`; M94d b2; filed in `db8266ab`; one unsigned compare, 40.0 instructions a call as before (§6) |
| R-h-close-57 | S3 | T94.24 | fixed | `c048763c`; M94d b4; filed in `4fb3b9be`; the lockfile's edges from the hashed path packages, every version of a name none reaches; `just abi-stamp` refuses a copy with `fontdue` one release on (§6) |
| R-h-close-58 | S4 | T94.24 | fixed | `1cb2fcd5`; M94d b4; filed in `26ed9591`; `just dev-shape` lints the crate without `window` (§6) |
<!-- ledger:end -->
