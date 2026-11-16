# M91 — verifying and fixing what the 26ff183 review found

> **Written 2026-10-14** on branch `review-26ff183` at `d888d79`.
> **Revised the same day** after a five-lens review of this plan (49
> findings; 5 blocking, 37 should, 7 nits, 1 refuted). §6 records what it
> found and where each correction went. Three of the five blocking
> findings were the vacuous shapes this plan exists to prevent, inside
> its own showing steps.
> **DONE 2026-10-15**: all seven close groups green, the last at
> `just ci-verify 976c407`. 153 findings fixed, each shown red first; 1
> fixed-unshown (R-shell-text-6, no macOS face here); 1 decided-against
> (R-agent-7, D12, a documented limit); 1 measured (R-close-5, the
> fontdue slowdown, accepted as measured by the owner 2026-11-12).
> **Open: 0.** Round 2's 39 S3/S4 findings (T91.74), which T91.58's
> stop rule had recorded for later, were fixed 2026-11-12 on the owner's
> word, each shown red first (192 fixed in all). Building it found 9 defects no finding named (R-close-1..9) and
> sixteen in the unread GPU code (R-wgpu-1..16), all fixed.
>
> **What this covers:** every finding in
> `docs/results-review-26ff183.md`, which is 116 distinct findings plus
> the critic's R-critic-1. It also covers:
> - the two cross-cutting risks the critic named but nobody verified;
> - the open half of R-widgets-text-1;
> - the surfaces the review never read.
>
> **The review was read-only.** Its 125 findings drew one refutation,
> and its 50 S2s drew none in 150 more votes (§6 of the results doc).
> That rate is a fact about readers, not about the code. **So every
> finding here is verified before it is fixed:** a test or an injection
> has to show it, by name, on the code as it stands. A finding that
> cannot be shown is recorded as not reproduced, with what was tried. It
> is never fixed on the strength of the reading alone.

## 0. Where it stands

Six findings were fixed on this branch on 2026-10-14. Each fix was shown
red first (results doc §7).

| finding | commit | state |
|---|---|---|
| R-core-pass-1 / R-core-event-1 | `e999b32` | fixed |
| R-core-event-2 | `552212d` | fixed |
| R-shell-text-1 | `b1568f4` | fixed |
| R-widgets-text-2 | `17ff1aa` | fixed |
| R-widgets-text-1 | `39f66fd` | **panic half fixed**; the focus-loss half is T91.27 |
| R-core-data-1 | `33b8051` | fixed |

**Building those six found three things this plan builds on:**
1. **The first test for R-widgets-text-2 passed with the defect in
   place.** Its setup (Ctrl+A) produced a state that could not show it.
   §1's verify step therefore asserts its setup, every time.
2. **`truetype` is off by default in `fulgurite-shell`**, so a bare
   `cargo test -p fulgurite-shell` compiles every `truetype` test to
   nothing. Every task names the features its gate needs, and T91.1
   makes a missing feature visible.
3. **A gate existed for R-core-event-2 and asserted the wrong
   quantity.** For each finding, the first question is which existing
   test should have caught it, and why it did not.

**What is left:**

| | count |
|---|---|
| findings open | 111, plus the focus-loss half of R-widgets-text-1 |
| unverified cross-cutting risks | 2 (T91.3, T91.9) |
| surfaces never reviewed | wgpu internals (T91.34); the rest of the critic's list (T91.58) |
| refuted findings kept as optional hardening | 1 (R-scripts-gates-R1, T91.53) |

## 1. The protocol every task follows

### 1.1 Verify, then fix

Each finding goes through four steps, in this order, and its commit
body records each step's number.

1. **Ask which existing test should have caught it.** Name the test or
   gate, and why it did not fail: wrong quantity, missing setup, never
   runs, or no test at all. If such a test exists, the fix extends that
   test rather than adding a new one beside it.
2. **Show it.** How depends on the finding's category (§1.2). The
   showing **asserts its own setup landed**: the press hit the node you
   meant, the anchor is where the scenario needs it, the window is at
   the scale the leg claims. Each quantity is printed beside its bound.
3. **Fix it.** The fix goes in the framework, never as a workaround in
   an example. Docs move in the same commit (AGENT.md's doc-currency
   rule).
4. **Show it fixed.** The same test goes green. A gate that refuses bad
   input is also shown to accept good input, in the same session.

### 1.2 What "show it" means, by category

| category | showing it | then |
|---|---|---|
| defect | a test that fails by a named assertion on the code as it stands | fix; the same test goes green |
| security | a reproduction with a counting allocator, a timeout or a size ceiling, never an unbounded run | fix; the bound is asserted |
| vacuous test or gate | apply the finding's injection and watch the **existing** gate stay green: that is the finding | fix the gate; the same injection goes red; restored, green |
| perf | measure the named arm **8 runs a side** (M26 Phase D: four could not separate a real effect twice) | build only if the delta is outside the arm's spread; otherwise close as measured, with the numbers |
| doc drift | quote the doc and the code it contradicts | fix the doc; where the class recurs, a static check (§1.4) |
| api | state the contract the rustdoc gives, and show the code breaks it | fix the code, or the contract if the owner decides so (§4) |

### 1.3 When the showing fails

A finding that will not go red is the commonest way for this plan to go
wrong in either direction. In order:

1. **Suspect the showing.** Check that its setup asserted what the
   scenario needs. This is the R-widgets-text-2 lesson.
2. **Run the finding's own failure scenario literally**, from its entry
   in the results doc.
3. If it is still green, **record it as NOT REPRODUCED** in the appendix,
   with what was tried and the quantities seen. Never weaken the showing
   until it fails, and never fix the code anyway.

**Some showings need hardware or a platform this machine lacks**: a
32-bit `usize`, a macOS face, Wayland's scale changes, a real input
method. Such a finding's fix lands as `fixed-unshown`, with the reason
and what was shown instead. That status is for missing hardware only,
never for a showing that ran and stayed green.

A NOT REPRODUCED finding goes in the closing doc's refuted table, beside
the review's own. The verifiers refuted 1 vote in 291 (141 in the
first pass, 150 in the second), and this number is set beside that
one.

### 1.4 Rules for the work

- **One finding per commit**, with its id in the subject:
  `fix(M91, R-…): …`. Merged findings (`A / B`) are one commit. A
  task's findings can share a gate file, but each commit is its own
  red/green.
- **Features named.** A gate that needs `truetype`, `shaping`, `image`,
  `threads` or `agent` says so, and its commit shows the command that
  ran it.
- **Budgets are stops, not trade-offs:**
  - K91a: no growth in `Style` (84 B) or `NodeState` (88 B) over the
    merged `main`'s sizes. This is `docs/plan-iced-roadmap.md`'s D4,
    not this plan's. Print the sizes beside the bound.
  - K91b: `firmware_interactive` +1,000 B per task (K4). Check with
    `just firmware-delta <parent>`.
  - K91c: any change to emitted layout code runs `just stack` (M85's
    lesson).
  - K81a: Complex shaping stays within 1.5× of Basic on
    `--bin textarea` (`docs/plan-shaped-paint.md`). It binds T91.28.
  - K91d: T91.30's rounding costs no more than the 29.46 µs
    ties-to-even figure plus its arm's spread. Its fallback is written
    in the task.

  A fix that crosses a budget stops and goes to the owner.
- **Goldens change in one place.** Only T91.30 may change rendered
  goldens. All of them are re-recorded in one commit, with the before
  and after pixel counts.
- **The machine is unstable.** A rustc SIGSEGV or SIGILL, an LLVM
  "Invalid record" or a heap abort is re-run in isolation before it is
  debugged (`host-cpu-instability`).
- **Live drives open windows on the owner's desktop.** Warn before a
  full drive. Prefer single-widget drives. Windows open on the
  secondary monitor through `scripts/drive_window.sh`.
- **`main` moves under this branch.** Before each close, merge the
  current `main` in and fix what the merge breaks. Move `main` only
  with `git update-ref refs/heads/main <new> <old>`.

### 1.5 Closing

The phases close in seven groups. Each group closes on a green
`just ci-verify <sha>` for the commit that closes it, and its row in §3
cites that SHA (AGENT.md: a milestone is not done until then).

**A green close lands on `main`**, through
`git update-ref refs/heads/main <new> <old>`, after merging the current
`main` in. **Group 4 (Phase H) lands before M62 starts**, and M62's §6
re-check is then run again against it: T62.1 rewrites the
`Patch.padding` shape that T91.44 touches, and M62's grammar extends
the parser T91.4 fixes.

## 2. The tasks

Each task lists its findings, how to show them (**Show**), the fix
(**Fix**), and where the gate lives (**Gate**). Findings' full claims,
locations and scenarios are in the results doc. They are not repeated
here, so a corrected claim has one place to be corrected.

### Phase A — the ground the other phases stand on

These go first because later phases verify through them. A fix
"verified" by a gate that cannot fail is the shape AGENT.md warns about.

**T91.0 — the ledger, and re-running what is fixed.**
- Show: re-run the six fixed findings' gates at the branch tip, with
  their features, and record them green.
- Fix: add `scripts/check_review_ledger.py` to `just static`.
- **What it reads.** Only the appendix's first table, between the ledger
  markers.
- **What it checks.** Every finding id in
  `docs/results-review-26ff183.md`, and in the follow-up findings
  sections T91.34 and T91.58 add there, appears in exactly one row.
- **Row grammar** (`status | note`; the note is free text):
  - the status cell is one word from {`open`, `fixed`, `fixed-unshown`,
    `not-reproduced`, `measured`, `decided-against`, `split`};
  - `fixed` and `fixed-unshown` carry a SHA that must resolve
    (`git cat-file -e`);
  - `split` names its rows' halves, as R-widgets-text-1 does.
- **Sequencing.** A fixing commit cannot cite its own SHA, so the
  status is filled by the next ledger commit, and the checker accepts
  `open` until then.
- Gate: a planted self-test in `scripts/selftest/`, per M43. It plants
  three refusals (an id missing, an id listed twice, a status outside the
  set) and the accept direction (the real ledger). Each prints which
  row it refused.
- **Done 2026-10-14, `fcf6cd8`.** The six fixed findings' gates are
  green at `0edbaf1` (12 tests, `truetype` named). What building found:
  - **The selftest copy cannot resolve the ledger's SHAs.** It is a
    one-commit repository of its own, so the checker takes
    `--repo DIR` and the plants pass `--repo ../../..`, the tree the
    copy was made from.
  - **"Finding ids" needed a definition.** The results doc mentions ids
    in prose, the refuted table and the fixed table. Only a bold
    `**<ids>:` line or a table row's first cell inside "Surviving
    findings", "Critic's own finding" or a "Follow-up" section defines
    one. That gives 125, the review's own count. A floor of 100 keeps a
    renamed heading from turning the check into a check of nothing.
  - A fourth plant, an unresolvable SHA, joins the three the task named.

**T91.1 — font-dependent tests stop passing without a font**
(R-scripts-gates-1 / R-tests-vacuous-3).
- **How fonts are hidden.** `FontStack::system()` probes fixed paths
  under `/usr/share/fonts` and never asks fontconfig, so fonts are
  hidden the way `scripts/selftest/plants/build/fonts-hidden.sh` hides
  them: `unshare -rm` with a tmpfs mounted over `/usr/share/fonts`.
- Show:
  - list the tests by name first, from a grep for `FontStack::system`
    and its skip lines;
  - run them in that mode, asserting in the same run that
    `ls -A /usr/share/fonts` is empty;
  - count the "no system font; skipping" lines and require that count
    to equal the list. The tests pass, which is the finding.
- Fix:
  - Move each test to the pinned face. A test that shapes under
    Complex uses `FontStack::from_static(pinned::bytes(), ..)`, because
    `from_bytes` keeps Basic.
  - **The pinned face is regular-only.** Tests that assert a bold face
    (markdown_m69, `program.rs`, `agent_audit_face`, `scale_memo`) stay
    on the system face behind a hard `FULGURITE_REQUIRE_FONTS` failure,
    exported for nextest as well. Committing DejaVuSans-Bold under the
    regular face's licence is the alternative, if the bold tests should
    run everywhere.
  - Correct the justfile's claim that only `font_discovery` needs a
    font.
  - Make a bare `cargo test -p fulgurite-shell` print how many tests
    `truetype` compiled out.
- Gate: the same masked run, with the skip count at 0 and each test's
  `--list` count unchanged. Print both numbers.
- **Done 2026-10-14, `bfce90e`.** `scripts/fonts_masked.sh`, in
  `just fonts`. Masked, the old tests printed 18 skip lines over 20
  tests and passed 48 of 48; now the committed-face leg runs 22 of 22
  with 0 skips, and 11 system-face tests fail by name on the
  requirement. What building found:
  - **The list was 20 tests, not 13**, and two of them skipped without a
    line: `banded.rs` fell back to block glyphs, and
    `a_basic_program_is_drawn_as_before` returned bare. A skip count
    cannot see a silent fallback, so the system leg names its tests and
    requires each to fail.
  - **`markdown_bullet`'s x-height test cannot move to the committed
    face.** On DejaVu the dot is 1.5 px off (bound 1.0), because
    `BULLET_DROP` is a constant for Noto Sans, as `rich.rs` already
    says. It joins the system-face tests behind the requirement; its
    wrap test moved.
  - **`test-fast` does not export the requirement.** The GitHub runner
    has no CJK face, which `font_fallback` requires. `dev-shape`, which
    `just ci` runs, does.
  - The `truetype`-off count is a test that exists only in that build,
    `tests/truetype_off.rs`: 110 tests in 46 files at `bfce90e`.

**T91.2 — damage tests that cannot see the union**
(R-tests-vacuous-1, R-tests-vacuous-2).
- Show: delete the ring-union loop. Both buffer-age > 1 tests stay
  green.
- **The trailing `dilate` matters only when a merge makes a box that
  newly crosses a glass source.** Disjoint changes never merge
  (`Regions::push`), so the arm must be built to exercise it:
  - a glass panel whose source lies between two changes;
  - frame N damages a rect left of the source, and frame N+1 damages
    one that overlaps it on the right;
  - their merged box crosses the source, which neither touches alone;
  - print each banked region and the merged one, as setup;
  - compare an age-3 partial redraw with a full render, pixel by pixel,
    as `an_aged_buffer_redrawn_from_its_union_matches_a_full_render`
    does;
  - with `dilate` deleted, require a nonzero differing-pixel count,
    printed.
- **R-tests-vacuous-2.** The test already discards its probe
  (`let _ = v`), so "discard the probe" is not an injection. The
  assertion is new: every pixel of the value label's `NodeState` rect is
  covered by some rect in `damage().regions()`, not by `clip_to`'s
  bounding box. The injection is in code: `Diffing::finish` drops its
  last region. The new assertion fires by name.
- Fix: the arms above, and the newer-against-older disjoint arm for the
  union loop.
- **Done 2026-10-14**, `6081f88` and `843bd5c`. What building found:
  - **"Drops its last region" was not an injection the old test
    missed.** The frame has one region, so dropping it empties the set,
    and the old `clip_to(..).unwrap_or_else(panic)` fired, on a message
    about something else. The injection used replaces the last region
    with a 1 px rect at the origin: the old test stayed green, and the
    new assertion names 578 of 578 label pixels.
  - **The glass arm needs the merged box to cut through the panel, not
    only its source.** A box that holds the whole panel and stops inside
    the source redraws the panel from raw backdrop beyond it, which is
    still correct. The stale pixels come from the panel's own previous
    output outside the box, so the arm asserts the box ends inside the
    panel.

**T91.3 — does a relayout hide a stale leaf cache from the oracle?**
(R-agent-7, and the critic's second cross-cutting risk.)
- **The risk, stated so it can be tested.** The audit (`natural()`,
  M57/A3) re-lays out live **leaves**, writing geometry only into
  scratch. What it can repair is a leaf's own cache: a text memo or
  cached glyph positions. The shadow oracle's `shadow_check` also
  re-lays out the live widgets after every frame it judges. So the risk
  is **a stale leaf cache repaired by some relayout before the frame on
  which it would first show**, and it is not specific to the agent.
- **Container geometry cannot be masked this way.** Phase D's findings
  (R-core-pass-4, R-macros-1, R-macros-3) are container geometry. Phase
  D therefore verifies them by comparing `Boundaries` with `Everything`
  directly, and does not wait on this task.
- Show:
  - **The injection.** An unmarked change whose visible consequence
    lands on frame N+1, not frame N. For example, remove the mark
    M41/T41.1 added for an IME compose, or set a Label's text through a
    path that does not mark.
  - **Three headless arms**, all `--features shadow-oracle`, built the
    way `tests/shadow.rs` is: no relayout but the oracle's own; the
    oracle plus the audit's `natural()`; and an `Agent` attached and
    `frame_done` called per frame.
  - **Positive control first.** The arm with the least relayout must
    go red, with `Shadow::first` naming the node. If no arm goes red,
    record "injection not exercised", never "risk not real", and pick
    another injection.
  - **Outcomes:** every arm diverges (no masking); only the
    least-relayout arm diverges (masking is real, and the arms say by
    which relayout).
- Fix, if real:
  - Prefer running the oracle leg with the audit disabled.
  - If `shadow_check`'s own relayout masks, judge with
    `FULGURITE_SHADOW_TALLY` from a pass that lays out into scratch
    widgets as well as scratch states, and size the cost.
  - **Not** "restore only what the probe disturbed": that reverses
    M57/A3, re-opens `docs/widget-audit.md` X1, and would change the
    contract T91.46's `probe` override is written against.
- Gate: the injection, caught by the arm the sweep now runs.
- **Investigated 2026-10-14, `bcc4b03`: masking is real, and the fix is
  not built.** `tests/shadow_masking.rs`, with a probe leaf whose
  cache is written unmarked on frame N and first drawn on N+1.
  - **Ground truth, no oracle:** frame N+1 paints the stale offset
    (Boundaries 0, Everything 20; lists differ). The injection is
    exercised.
  - **Positive control, every arm:** the same write, visible on N, is
    named on N at the leaf (`(2, 3, "paint")`).
  - **The deferred write, every arm** (the oracle alone; the oracle and
    `Agent::frame_done`; a `Local` session with the agent attached): the
    leaf holds 20 entering N+1, and nothing is named. It is 20 already
    after pump N: **`shadow_check`'s own relayout repairs it on the
    write's frame.** The audit is not needed for the masking.
  - **The audit alone, no oracle:** 20 entering N+1, and the bounded
    frame equals the whole-tree frame. R-agent-7 holds as stated.
  - **Why no fix:** the preferred option, the oracle leg with the audit
    off, is shown useless by the oracle-alone arm. The alternative, a
    pass laid out into scratch widgets, needs a snapshot of every
    widget, and widgets are not `Clone`. That is a design change for the
    owner. M57/A3 is untouched.
  - The file stands as the record: it asserts the positive controls and
    the ground truth, and pins the masking as measured, so a change to
    it fails and points here.
  - **Phase D is unaffected in method** (it compares `Boundaries` with
    `Everything` directly), but any `shadow-oracle` sweep is blind to
    defects of this shape, which is worth knowing when reading its
    silence.

**T91.59 — the live gates later phases close through check their setup**
(R-scripts-gates-3, R-scripts-gates-4). In Phase A, because group 2 and
group 3 close through `widget-drive`'s scale-2 leg and `gpu-parity`.
- Show:
  - D6 run at scale 1 passes as the scale-2 leg.
  - A software leg running on the GPU backend passes.
  - drop20 with 0 drops passes.
- Fix:
  - `shot['scale'] == 2.0` in the scale-2 leg.
  - A backend line checked per `gpu-parity` leg.
  - `tried >= 4` for the drop legs.
- Each injection goes red.
- **Done 2026-10-14**, `0630bd3` and `56da895`. What building found:
  - **Only the scale-2 leg can declare a scale.** The launcher does not
    pin the display's scale for the other legs, so asserting 1 there
    would fail on a HiDPI monitor for a reason that is not the leg's.
    The refusal applies only to a leg that declares a scale.
  - **The checks have their own selftests in `just static`**
    (`run.py --selftest-scale`, `gpu_parity.sh --selftest`) and three
    plants, so the gates can be shown red without opening a window.
  - The backend lines were checked against real windows (one GPU, one
    software, one software with the variable misspelt, which logged the
    GPU and was refused). The full `gpu_parity.sh` was not run.

### Phase B — crashes and hostile input

**T91.4 — `.lss` parser loops to OOM on `!` inside parentheses** (R-lss-1).
- **The 1,399 fuzz inputs are not in the repository**, and `REFUSED`
  rows each pin an exact message and `line:col`.
- Show: an **integration** test (not the in-crate module), so a
  `#[global_allocator]` with a 64 MiB ceiling can be installed. It
  parses `width: fixed(12px !important)` on a worker thread joined with
  a 2 s deadline. The deadline or the ceiling fires, by name.
- Fix: the argument loop stops on `Bang`, and any iteration that does
  not advance `pos` bumps it.
- Gate:
  - The canonical input goes into `REFUSED` with its `line:col`.
  - Regenerate the corpus with a seeded mutator, minimise it to one
    input per distinct cause (a token kind that does not advance), and
    commit it.
  - The integration test parses every corpus input under the ceiling
    and the deadline, and asserts "terminates and returns an error",
    not a `line:col`.
  - A fuzz arm with a fixed seed and a printed iteration count, with a
    floor.
- Injection: remove the no-advance bump **and** the `Bang` stop, so one
  cannot hide the other. The integration test goes red.
- **Done 2026-10-14, `5e77444`.** What building found:
  - **A ceiling the test can observe is a frozen thread, not a refused
    allocation.** An allocator may not unwind, and returning null aborts
    the process. The worker that crosses the ceiling sleeps inside the
    allocator, holding at most the ceiling, and the test names it.
  - **One cause, one input.** The seeded mutator found 17 of 100,000
    inputs looping, and all 17 minimised to a stall on `Bang`
    (`{h:d(!`). The corpus files are `.input`, not `.lss`, because
    `check_lss_coverage.sh` holds every `.lss` to both lowerings.
  - The bump alone terminates the corpus (the `Bang` stop removed, the
    test stays green), so either half is enough; both removed, it goes red.

**T91.5 — a 35-byte GIF allocates 17 GB** (R-shell-raster-3, `image`).
- Show: a counting allocator records the largest request against the
  268 MB limit.
- Fix: `too_large(w, h, 1)` before the canvas allocation, as
  `decode_png` does.
- Gate: the counting-allocator test, run with `--features image`.
- **Done 2026-10-14, `e66a995`**, in `tests/image_decode.rs` (the
  decoders' gate, which had never reached `TooLarge`). Largest request
  17,179,344,900 B before, 8,192 B after, against 268,435,456. What
  building found: **the review's 35 bytes need a frame.** A header-only
  GIF is refused by `read_info` before the canvas, so the test encodes a
  1 x 1 frame on the huge screen (49 bytes) and asserts the answer.

**T91.6 — an inverted shadow rect panics in `f32::clamp`** (R-shell-raster-4).
- Show: through `wire::decode` or raw `cmds`, on both backends. The GPU
  arm needs an adapter, or exits 77 per M43.
- Fix: `max(0).min(half)` on both backends.
- **Done 2026-10-14, `aef9fe2`.** Software in `clip_test.rs`'s
  `an_inverted_rect_draws_nothing` (now every command with a rect, 10),
  GPU in `parity.rs`. What building found:
  - **The GPU culls a shadow whose reach is clipped away**, so a small
    spread never reaches the clamp: the first GPU run was green. The test
    asserts the reach is a real rect (spread 60).
  - **The order is `min(half).max(0)`**, not the plan's
    `max(0).min(half)`, which gives a negative radius for an inverted
    rect. Both backends then ink 0 px, as every other command does.

**T91.7 — `ui.regionHash` with x0 > x1 panics** (R-agent-4).
- `TestApp` cannot send `ui.regionHash`; its `call` is private. And
  `hostile.rs`'s `Bare` does not render, so the method answers "this
  host does not render" before it reaches the slice.
- Show:
  - give `Bare` a `frame()` returning a small RGBA buffer;
  - call `agent.dispatch_input(&mut h, ..)` with `rect: [10,0,0,10]`;
  - the panic is caught and asserted by name.
- Fix: reply -32602 with a sentence.
- Gate: the reversed rect answers -32602, and a well-formed rect still
  hashes a nonzero number of pixels (the accept direction).
- **Done 2026-10-14, `1896cf7`.** Red: `[10,0,0,10]` panicked ("slice
  index starts at 40 but ends at 0"); green: -32602. What building
  found: **y0 > y1 never panicked, it answered 0 pixels**, a success for
  a request that meant nothing. Both orders are refused now; an empty
  rect (`[5,5,5,5]`) still answers 0 pixels.

**T91.8 — `wire::decode` range sums overflow on 32-bit** (R-core-data-8).
- A 64-bit host cannot overflow `at as usize + len as usize`, so a host
  test of the real function is green before and after the fix. Testing
  a copy of the arithmetic is not allowed.
- Show, in this order of preference:
  1. `cargo test -p fulgurite --target i686-unknown-linux-gnu` on a
     crafted buffer that calls `wire::decode`, after declaring the
     target in `rust-toolchain.toml` (`check_toolchain_targets.sh`
     accepts it). This needs a 32-bit linker.
  2. `cargo miri test` with that target. The justfile marks miri's
     tooling as broken, so this may not run.
- Fix: `checked_add`. The test asserts `None`, not a panic in `els_of`.
- If neither route runs on this machine, the fix lands as
  `fixed-unshown` with the reason, per §1.3.
- **Done 2026-10-14, `842b95f`, shown on a real 32-bit build.**
  Neither planned route ran: `gcc -m32` has no 32-bit crt here, and
  miri fails on the core's build script ("outdated or invalid JSON",
  with a fresh target dir too). **A third route did:**
  `i686-unknown-linux-musl`, linked with rust-lld and the target's own
  crt objects, needs no 32-bit C toolchain, and `rustup target add` took
  seconds. What it found:
  - **The text range was not safe in a debug build.** It panicked on
    the overflowing add; only release reached the boundary check the
    review credited. Release then refused the text and passed the path.
  - The gate is `just wire32`, in `check-extra`, and it fails unless both
    range checks print 32 bits. The target is declared in
    `rust-toolchain.toml`.

**T91.9 — IME and paste ordering, and the cross-cutting panic risk**
(R-core-event-4, R-core-event-5, and the critic's first risk.)
- Show:
  - `post(Text('a'))` then `Commit("b")` gives "ba".
  - `post(Tab)` then `Commit("c")` lands in the old field.
  - A field disabled after focusing accepts "XY".
  - **The panic sequence, for TextInput and for TextArea:**
    - `compose(Preedit("abc"))`, which applies at once;
    - `post(Backspace)` three times, then pump;
    - assert, as setup, that the text is "" and `preedit()` is still
      `Some(0..3)`;
    - then `compose(Preedit("x"))`.

    `backspace`, `delete` and `insert` never touch `preedit`, so the
    next step's `remove_range(stale)` panics. Catch it and assert by
    name.
- Fix:
  - Drain the queue before `compose` and `paste_taken_with`, or queue
    them in order with the events.
  - One `live_focus` check shared by `compose`, `paste_taken_with` and
    `copy`.
  - **Any keyboard edit with a live preedit commits it first (D1)**, so
    no edit can leave a range pointing past the text.
- Gate: each sequence, through a `Host`.
- **Done 2026-10-14.** R-core-event-4 `df1f331` (`tests/ime_order.rs`),
  R-core-event-5 `c17f51c` (`tests/disabled.rs`), risk 1 `7cc3e05`
  (`tests/set_str_resets_ranges.rs`, `ime.rs`). What building found:
  - **Draining means the pump's head, not a copy of it.** The pump's
    input loop is `Host::intake` now, and `Host::intake_now` runs it
    outside a pump with the marks a pump would make. `compose` answers
    `true` when the drain handled something, so a window redraws.
  - **Hidden fails as disabled does**: a field styled invisible after
    focus took "XY" too. `Host::live_focus` is dispatch's own test.
  - **Risk 1 is real, and needs no reordering to reach**: Backspace x3
    after `Preedit("abc")` left 11..14 in 11 bytes, and the next step
    panicked. `commit_preedit()` is public on both widgets, so T91.27's
    commit-on-blur calls the same thing.
  - `copy` is `&self` and is not reordered; it only reads.

**Close group 1: Phases A and B.**

### Phase C — input and dispatch

**T91.10 — `Event::Action` ignores `disabled`** (R-core-event-3).
- Show: `Action::Default` on a disabled button increments its counter,
  and `Action::Focus` focuses it.
- Fix: `|| disabled_at(...)` in the guard.
- Gate: two legs in `disabled.rs`.
- Also: accesskit should not advertise Focus on a disabled node.

**T91.11 — Escape that closes a passive tooltip restores a stale focus**
(R-core-pass-3).
- Show: tooltip opens on F0, Tab to F2, Escape; focus jumps to F0.
- Fix: `settle_overlays`' rule. Restore only when focus is inside the
  overlay or gone.
- Gate: an arm in `overlay_focus.rs`.

**T91.12 — Tab inside a modal never reaches the focused widget**
(R-core-event-7).
- Show: a `RangeSlider` in a `Modal` cannot Tab to its high handle.
- Fix: offer Tab to `input.focus` before the trap.
- Gate: RangeSlider and SplitPane in a Modal.

**T91.13 — a press moves `hovered` without `Event::Leave`** (R-core-event-8).
- Show: `input.click` (down/up, no move) leaves a Tree row lit.
- Fix: route the PointerDown arm through `track_hover`.

**T91.14 — touch: a full queue drops `End`, and a second finger's long
press spends the primary** (R-core-event-6, R-shell-host-3).
- Show:
  - 64 `Touch{Move}` events then `End`; a later `Begin` is ignored.
  - A long press by finger 2; finger 1's release becomes
    `PointerCancel`.
- Fix:
  - Merge or evict touch moves as pointer moves are.
  - Spend only when the long press's id is the primary's.

**T91.15 — winit input** (R-winit-3, R-winit-4).
- Show:
  - With a `|x,y| (x/2, y/2)` conversion, a `PixelDelta` scrolls twice
    the distance.
  - A plain "v" calls the clipboard fetch; count the calls.
- Fix:
  - Convert the delta.
  - Check modifiers and focus before fetching.
- R-winit-4 is filed as perf, but its harm is a stall on a hung
  clipboard owner. It is shown by the call count, not timed.

**T91.16 — `Drag::take()` can never succeed after a release** (R-critic-1).
- **Unverified; verify first.**
- Show:
  - assert `payload().is_some()` before the release, as setup;
  - feed `PointerUp`, then `take()`; the answer is None, asserted by
    name.
- Fix, per D6. `DragPhase::Ended` is a public enum addition, noted in
  the commit.
  - It is entered only from `Active`, on a release.
  - `take()` accepts it once.
  - The next `feed` of any event, a `press` or a `cancel` returns it to
    `Idle`, which is "exactly that frame" in the existing test's words.
  - `payload()` answers `Some` in `Ended`.
  - `over()` stays move-only.
  - A move after the release must not update `at` or ask for a
    repaint.
- Gate:
  - `a_release_ends_the_drag_but_does_not_drop` now expects `Ended`,
    then `Some(5)` from `take()`, then `Idle`.
  - A new arm: an `Ended` nobody took is `Idle` after the next event.
  - The click arm (Pending, then release, then `take()` is None) and
    the second-`take()` arm already exist and stay.

### Phase D — layout and invalidation completeness

Verified under **both** strategies, by comparing `Boundaries` with
`Everything` directly. These findings are container geometry, which no
relayout of a leaf can hide (T91.3), so they do not wait on T91.3's
answer.

**T91.17 — derived visibility** (R-macros-1, R-macros-3, R-macros-2).
- Show:
  - A hidden enum's text is still painted, and its active variant is
    Tab-focusable.
  - Two FILL panels with one hidden: the visible one gets about 396 px
    of 800.
  - Hiding the middle of three buttons doubles the gap.
- Fix:
  - The enum derive returns `hide_subtree`.
  - Gap and Fill counts take only visible children, in the derive and
    the flow lowering.
- Gate:
  - Assertions on rects and on the absence of paint commands.
  - `style_reads` gets an enum fixture that tells "hides its subtree"
    from "zeroes its own slot" (R-macros-2).
- **Built 2026-10-14** (`ff36368`, `424339e`, `72d3eeb`, `8b9b4d1`).
  What building found:
  - **The gap check cannot read `style[at].visible` alone.** An
    `Either`'s own node ignores `visible` by design, so a row that
    trusted the style closed the gap over a branch still drawn there.
    `ops::takes_space` reads the child kind's root seed instead, which
    `style_reads` holds to the kind's real behaviour.
  - **R-macros-2's gate found a defect on its first run** (R-close-3):
    a hidden `Button` painted its label, because it centres the label's
    measured box and clamps the offset at zero.
  - Hiding an enum now stamps the active variant's constraints, which is
    T26.1's shape; `enum_relayout.rs` pins hide-then-show under both
    strategies.
  - Budgets: `firmware_interactive` +612 B (R-macros-3) and +20 B
    (R-close-3), under K4's 1,000 each; `just stack`'s cold frame
    1216 → 1264 B, under the model's 1328 B, with the per-level slope
    unchanged.

**T91.18 — hits nobody should take** (R-macros-5, R-core-pass-2 /
R-core-data-2).
- Show:
  - A transparent enum layer in a stack swallows clicks meant for the
    content beneath.
  - `Dyn::new(Toolbar{save, quit})`: a click on Save runs nothing.
- Fix:
  - The enum returns `inner` alone.
  - `Dyn` unwraps `sel.inner` as `List` and `Repeat` do.
- Gate: rebuild `a_dyn_island_routes_a_handler`, which queries a
  `NodeSel` shape the pass never produces, as a two-button island
  driven through `hit_test` and a pump.
- **Built 2026-10-14** (`1fcdd6f`, `5db8840`). Once the enum stopped
  claiming hits, `style_reads` measured its `cursor` as unread, so the
  enum's seed no longer declares it and W1010 now reports a cursor rule
  on an enum.

**T91.19 — the relayout boundary ignores `fill_span`** (R-core-pass-4).
- Show: a FILL `ScrollView` whose viewport changes under loose limits.
  The footer's rect differs between `Boundaries` and `Everything`.
- Fix, **without per-node storage**.
  - The scroller is the only `with_fill_span` publisher. It keeps the
    span it published last, and when that span changes it lays its
    content out under `Changed::ALL`.
  - Folding the span into every node's skip key would store an
    `Option<Size>` per `NodeState`, which crosses K91a (88 B, asserted
    exactly in `tests/focus.rs`). That route goes to the owner.
- Measure: `benches --bin invalidation` and the `grid` layout column, 8
  runs a side (not `cascade_deep`, which is the style cascade), plus
  `just stack` (K91c) and the `NodeState` size print.
- **Built 2026-10-14** (`214fd15`), the storage-free way: a `published`
  field on the scroller. Every measured delta is inside its arm's
  spread, and neither bench lays out a `ScrollView`, so neither could
  have moved (the commit has the figures).

**T91.20 — grid and stack** (R-macros-6, R-macros-7).
- Show:
  - A dead `spacing` rule on a stack draws no W1010.
  - A 0/50/50 grid at spacing 8 places its last column ending at 116
    in a box 108 wide.
- Fix:
  - A per-axis seed mask.
  - Skip spacing after empty columns in `place`.
  - `style_reads` probes stack, wrap and grid.

**T91.21 — Collapsible lays out across its offer** (R-widgets-other-3).
- Show: a 200 px Collapsible draws a 372 px slider.
- Fix: `inner_limits(within_own_size(..))`.
- Gate: add the widget to `wrapper_own_size.rs`.
- The review's "pressable overflow" was refuted, so the gate asserts
  the drawn overflow only.

**T91.22 — negative spacing passes the cascade unrepaired** (R-core-style-3).
- Show: `spacing: -50px` places a child outside its parent with no
  W1012.
- Fix: `ok_edge` for spacing.

**T91.23 — Repeat's hit uses raw `scroll`; place and paint use the
clamped offset** (R-core-data-4).
- Show: a 1,000-row DataGrid scrolled to the end and then made taller.
  A click selects a row 10 below the pointer.
- Fix:
  - `Repeat::hit` uses `offset(viewport)` and `reachable_rows()`.
  - DataGrid's PointerDown clamps through the public `max_scroll` and
    `reachable_rows`. `offset` is private to core and does not need to
    become public.
  - `Node::scroll_offset` returns the clamped offset as well, or its
    rustdoc says why it stays raw.
- **Built 2026-10-14** (`eef44c2`). The finding's "made taller" is a
  sheet that sizes the grid in the gate, since a resized window left the
  grid at its own fixed height. Each half was shown on its own: the
  grid's half only shows on the last rows, where the raw row passed the
  end and the grid declined the press.

**Close group 2: Phases C and D.**

### Phase E — text editing and shaping

**Order inside the phase:** T91.28 before T91.25, because T91.28 moves
where Basic clusters sit and T91.25 snaps pointer offsets from them. And
T91.27 after T91.9, whose sequences it re-runs.

**T91.24 — NumberInput swallows an empty Preedit** (R-widgets-text-3).
- Show: cancel "1" in the IME; "5.001" stays.
- Fix: forward the empty case.

**T91.25 — a click or drag puts the caret inside a grapheme**
(R-widgets-text-4).
- Show: click mid-🇳🇴 then Backspace, and half a flag is left; or
  "ex\u{301}a".
- Fix: snap pointer offsets with `crate::edit`, in TextInput, TextArea
  and Selectable.

**T91.26 — two vacuous or wrong editing tests** (R-widgets-text-5,
R-widgets-text-6).
- Show:
  - `ime.rs` "typing over a composition" commits first. Delete the
    replace-the-preedit step; the test stays green.
  - Ctrl+B with no selection leaves the caret after `****`, and the
    typed text is plain.
- Fix:
  - Drop the Commit step, so the test types over a live preedit.
  - Move the caret back by `marker.len()`.

**T91.27 — focus loss mid-composition leaves the provisional text**
(the open half of R-widgets-text-1).
- Decided by D1: commit.
- **The platform IME never sees a blur inside the window.** It is
  enabled once (`set_ime_allowed(true)`) and never reset when focus
  moves between nodes. So after the widget commits, the IME still holds
  the composition, and its next `Commit` can deliver "abc" again into
  the newly focused field.
- Show:
  - leg 1: `Preedit("abc")`, click another field; "abc" stays in the
    first, uncommitted;
  - leg 2, the duplicate: after the blur, deliver `Commit("abc")` as the
    window routes it (to the new focus).
- Fix:
  - On `Event::Focus{gained:false}`, TextInput, TextArea and
    NumberInput commit the preedit.
  - **The window resets the platform IME on a focus move out of an
    editable node** (`set_ime_allowed(false)` then `true`), so the IME
    drops its composition.
  - State, and assert, whether the blur-commit fires `on_change`; it
    should, because it is an edit.
- Gate:
  - Leg 1: "abc" committed once.
  - Leg 2: the old field holds "abc" exactly once, and the new field
    holds only what was sent to it.
  - **Re-run T91.9's ordering and panic sequences** with a live preedit
    across the blur.
- No real input method is confirmed on the reference machine. The
  IME-reset half is recorded as NOT CHECKED against IBus or fcitx unless
  one is available.
- **What building it found** (2026-10-15, `49d9229`):
  - The blur-commit does **not** fire a change, and that is right: the
    provisional text is already in the value, so no byte changes, and
    neither a composition step nor a `Focus` delivery runs a handler.
    The test asserts the value is unchanged by the blur.
  - The field does not consume the blur, so a `Combobox` whose part the
    field is still closes its list.
  - The window needed the focused node: `Session::focus` is new.
  - IME reset: NOT CHECKED, as above.

**T91.28 — measure and paint shape differently**
(R-shell-text-2, R-shell-text-4).
- Show:
  - Under Complex (`--features shaping`), the caret before "dog" is at
    329.77 and the glyph is painted at 355.
  - Under Basic, the end caret lies past the measured box.
  - Show with a Latin-only TextArea and a mixed-script one in the same
    window.
- Fix, per D5 as amended (§4).
  - **One rule per widget:** the widget measures its carets and wrap
    line by line, with the same per-string `complex()` decision paint
    makes for each line it paints.
  - This needs no change to `Cmd::Text`, `Painter` or the wire, keeps
    K81a's per-string response intact, and keeps `basic_placements.rs`
    pinned.
  - Basic clusters take the pen, rebuilt as `extent_by` does, not the
    floored ink origin.
- Measure: `--bin textarea` with a Latin document and a mixed one,
  Complex against Basic at 1 KB and 100 KB, 8 runs a side. K81a's 1.5×
  bound is a stop (§1.4).
- Gate:
  - Painted-caret parity at both modes, measured from pixels as
    `ime_area.rs` does.
  - `basic_placements.rs`, including its Complex-corpus constant, stays
    byte-identical.
- **What building it found** (2026-10-15):
  - The widget cannot see the paint decision, so it asks the measurer:
    `TextMeasure::lines_differ`, provided `false`. That is a measurer
    method, not a paint channel, so D5's "no change to `Cmd`, `Painter`
    or the wire" holds.
  - Shaping every painted line again cost +46% / +69% on a mixed
    document. Only lines the measurer lays out by another rule are
    shaped again, which is +7% / +12%.
  - K81a is defined on Latin, and holds at 1.01x / 1.04x. A mixed
    document was already 1.76x at 1 KB before this task, and is 1.89x
    after (`docs/results-text.md` M91/T91.28).
  - Found and not fixed: a `TextArea` with a `Fixed` width narrower than
    its offer shapes at the offer. And `Basic`'s multi-face path costs
    350 ms a keystroke on the 100 KB mixed document.

**T91.29 — faces** (R-shell-text-3, R-shell-text-5, R-shell-text-6).
- Show:
  - A `.ttc` fallback at index 2 draws face 0's glyphs.
  - `Gpu::set_font` keeps the old face's cap shift.
  - Helvetica.ttc index 0 serves bold too.
- Fix:
  - Carry the collection index through `FaceSource`.
  - Reset `ShapeScratch` on a stack change.
  - Give each system candidate an index.
- R-shell-text-6 needs a macOS face to show red. On Linux it is shown
  with the candidate table, and the commit says so.
- **What building it found** (2026-10-15):
  - `FaceSource::bytes` answers (bytes, index), and the shaper keeps a
    parsed face only for the same bytes *and* index: two slots of one
    `.ttc` share a buffer.
  - R-shell-text-5 was real on both paths the finding named.
    `FontMetrics::set_stack` mattered only under `vector-text`, because
    `outline` is the one measurer path that reads the cap-shift table.
  - `FontStack::from_collection_files` is new and public. A collection's
    regular and bold need an index each, and `from_files` could not
    carry one.
  - Helvetica's bold being face 1 is Apple's order. It is not checked
    here.

### Phase F — raster fidelity and GPU parity

**T91.30 — one rounding rule for every snapped path**
(R-core-style-1, R-core-style-2).
- Decided by D2 (as amended in §4): one rule, half-up, if half-up can be
  had at `nearest`'s cost.
- **Why this needs a measurement.** `nearest` is ties-to-even because
  the floor-based half-up cost 2.6× on the 2,000-rect arm
  (`docs/results-gpu.md` §2a; `docs/plan-physical-damage.md` T40.3).
- Show:
  - `rect([0,10.5,40,11.5])` inks 2 rows, and `[0,11.5,40,12.5]` inks
    1.
  - A gradient fills outside its snapped border at `.5` edges.
  - **The injection is in `display.rs`, not in the tests:** switch
    `Scaled::rect` between `nearest` and a half-up form. `pixel_snap.rs`
    and `fractional_ink.rs` stay green under both, which is the gate
    finding.
- Measure **first**, with the kill rule written before the build.
  - K91d: the half-up `rect` on results-gpu §2a's isolated 2,000-rect
    `Scaled(1.0)` arm costs no more than the 29.46 µs ties-to-even
    figure plus that arm's spread, 8 runs a side.
  - The candidate is `nearest` plus a tie fix-up, keeping the
    add-and-subtract trick.
  - **If K91d fires, the plan unifies on ties-to-even instead**: move
    `rounded_rect`, `stroked_rect`, `text_spaced` and `gradient` onto
    `nearest`. That also gives D2's one rule, at no cost.
- Fix:
  - One function for `rect`, `rounded_rect`, `stroked_rect`,
    `text_spaced` and `gradient`.
  - In the same commit, amend `nearest`'s rustdoc,
    `docs/plan-physical-damage.md` T40.3 and `docs/results-gpu.md` §2a.
  - **Rewrite `fractional_ink.rs`'s oracle** (`round_ties_even` at its
    lines 41 and 111) to the chosen rule, saying why.
  - Run `just firmware-delta`, since `Scaled` is core code.
- Gate:
  - New `pixel_snap.rs` arms: `Painter::rect` at even and odd half-pixel
    y, a rect and a rounded rect sharing an edge, and a gradient.
  - They go red, by name, when `rect` alone is reverted, with inked row
    counts printed (2 against 1).
- **What moves.** The four committed `.ppm` goldens are painted without
  `Scaled` and should not move. The tests whose expectations move are
  listed in the commit with before and after counts: at least
  `fractional_ink.rs`, `parity.rs`'s fractional-scale hairline arms and
  `pixel_snap.rs`. This is the one task allowed to move them (§1.4).
- **Built 2026-10-15 (`0b4211d`). K91d fired**, measured before the
  build: half-up as `nearest` plus a tie fix-up cost 29.55 → 34.18 µs on
  the arm, and a second candidate, `nearest(x + 2⁻¹⁰)`, 29.54 → 29.75 µs;
  both outside the ties-to-even spread (`docs/results-gpu.md` §2a). The
  fallback shipped: ties to even on every path. Building it found three
  things the plan did not say:
  - **The collapse rule had to be unified too.** A rounded rect whose
    edges rounded together kept its exact sub-pixel extent, a rect one
    whole pixel; under ties to even a 1 px rounded rect at 11.5 collapses
    and inked two soft rows where the rect inked one. `Scaled::snapped`
    is now the one function, and `snap_pair` is gone.
  - **The fallback is not "at no cost"** (D2's amendment): M57/A15's
    centred divider at 10.5 inks two whole rows at scale 1 again (it
    inked one, half-up); at 11.5 it inks one. That is `pixel_snap.rs`'s
    one moved expectation. No golden moved, and `fractional_ink.rs` and
    `parity.rs` did not move.
    **Decided 2026-11-12: dividers snap to whole pixels.** `Divider`
    alone paints its thin axis as origin and extent
    (`fulgurite::display::snap_extent`), so a 1 px divider inks
    `max(1, nearest(scale))` rows at any position; `nearest`, `snap_axis`
    and `Scaled::snapped` are untouched, so K91d's arm cannot move. The
    commit is `fix(M91, T91.30): a divider inks its own thickness at any
    position`; `pixel_snap.rs` holds it at scales 1, 1.25, 1.5 and 2.
  - **`fractional_ink.rs` was not green under the injection**: its
    oracle restates the `rect` rule, so switching `rect` alone to half-up
    turned it red. What no gate did was hold two paths to one rule.

**T91.31 — double-blended columns** (R-shell-raster-1, R-shell-raster-5).
- Show, in a software unit test:
  - a translucent 21 px circle's centre column reads 63 against
    neighbours at 127;
  - a narrow stroked rect reads `[127,63,144,63,127]`.
- Fix: the second range starts at `max(right, min(x1, left))`.
- Gate:
  - The unit test.
  - Arms in `crates/fulgurite-wgpu/tests/parity.rs` at those sizes, with
    a **region-local** bound printed beside the measured difference.
    `gpu_parity.sh` runs one fixed binary, and its window-wide 1% bound
    cannot see one column.

- **Built 2026-10-15** (`30ae996`, `2ebce72`). The parity arm's regions
  are the circle's centre column (its rim ramps differently by design)
  and each narrow box, with 0 px over 8 levels as the bound. Building it
  found R-close-6 (T91.84): an odd-width box whose border is clamped to
  fill it keeps its middle column at half coverage, on both backends.

**T91.32 — a ninth nested clip is dropped** (R-shell-raster-6).
- Show: 9 nested clips; content paints outside the ninth.
- Fix: intersect into the top slot.
- Gate: `clip_depth.rs`, whose comment calls dropping "conservative",
  asserts containment at depth 9 and 12.
- **Built 2026-10-15** (`dc0da41`). Not "into the top slot": the top
  slot is a real list scope and could not be restored when the deep
  scopes close, so one extra slot holds the intersection of every scope
  past the eighth. A sibling drawn between two deep scopes' closes is
  over-clipped until the outer one closes; the rustdoc says so.
  `alloc_gate_threads.rs` fails without `--nocapture` (41 allocations a
  frame against 25: libtest's output capture is inherited by each
  spawned worker). `just threads` passes `--nocapture`, so this is the
  recipe's known condition, not a regression; run it that way.

**T91.33 — banded frames allocate scratch per worker per frame**
(R-shell-raster-2, `--features threads,raster-counters`).
- **Hoisting is not enough.** The scratches are built inside the strip
  loop, inside each spawned worker closure. Hoisting them above the loop
  still builds one per worker per frame, and the gate asserts a worker
  allocates exactly zero.
- Show: `alloc_gate_threads.rs` with a Path and a glass panel added to
  `scene()`.
  - As setup, keep its `bands >= 2` assertion, and assert that the
    path's strip is not the frame thread's.
  - Print the strip count beside the allocation count.
  - The 128 extra allocations per frame at 1080p are the red.
- Fix: keep one `(GlassScratch, PathScratch)` per worker index on the
  `Canvas`, across frames, and move it into the worker for the scope.
- Gate: the extended scene. The frame is measured after warm-up, so the
  first frame's growth is not counted, and `worker == 0` is kept
  exactly.
- **Built 2026-10-15** (`f2ba44e`). The red was 224 a frame on this
  scene (32 strips), not the review's 128. **No glass panel**: a list
  with one never bands, so the `bands >= 2` setup refuses it. The gate
  needs `--nocapture` (as `just threads` runs it): under libtest's
  capture each spawned worker inherits it, and the frame thread reads 41
  against 25.

**T91.34 — review the unread GPU internals.**
- About 2,000 of `fulgurite-wgpu`'s 2,629 lines were never read:
  collect, glyphs, image_slot, submit, the glass splits, gradients, the
  path mask, and its parity, alloc and shader tests.
- Method: a focused review in the M38/M91 shape, run after T91.30.
  Every finding carries the showing §1.2 asks for. Two questions lead:
  - does the GPU snap hairlines and shared edges as the software now
    does?
  - can `gpu-parity`'s bound see a one-row disagreement? Inject one and
    print the measured difference beside the bound.
- **Deliverable:** the findings themselves. They go in a new
  "Follow-up: wgpu" section of `docs/results-review-26ff183.md`, with
  ids `R-wgpu-n`, so the T91.0 checker holds them.
- Their tasks are **T91.60–T91.69**, and they are fixed in **close
  group 7**.
- Group 3 closes on the review doc plus T91.30–T91.33, not on the
  findings' fixes.
- Needs an adapter. Without one, the arm exits 77 per M43.
- **Done 2026-10-15.** Three readers, one slice each, then the reviewer
  of record re-ran what could be re-run. **Sixteen findings**
  (R-wgpu-1..16: 6 S2, 6 S3, 4 S4), four of them vacuous gates. The lead
  questions: snapped paths agree on both backends (a new `parity.rs`
  arm, 0 px over 8 at 1.0/1.25/1.5, red at 813–1,239 px with an
  unsnapped rounded rect), but clips, lines and text-run edges do not,
  since `Scaled` leaves them fractional and the two backends round them
  differently (R-wgpu-1); and `gpu-parity` cannot see a one-row
  disagreement: run live with every rounded rect one row low on the GPU
  it passed at 198 px against 512 (R-wgpu-4). The findings are in the
  results doc's "Follow-up: wgpu" and their tasks in Phase M.

**Close group 3: Phases E and F**, on T91.30–T91.33 plus T91.34's
review document. T91.34's findings are fixed in group 7.

### Phase G — tasks, reload and panic recovery

**T91.35 — subscriptions can occupy every worker** (R-core-data-3).
- Decided by D3: dedicated threads, with the mechanism below.
- Show: two never-returning subscriptions on a 2-worker pool. A timer
  never fires, and `waitSettled` never settles.
- Fix:
  - `Job` gains `long: bool`. It is a field, not a provided trait
    method, so no wrapper inherits a wrong default.
  - Only `diff_subscriptions` sets it, and `Descriptor` (the three
    `u64`s the reload boundary holds) does not change.
  - `Threads` starts a named thread for a long job.
  - `Immediate` and `Queued` run it as they run any job. A never-returning
    body already hangs `Immediate`; the rustdoc says so.
  - **Bound live subscription threads**, not declared ones.
    `Subs::CAPACITY` counts declared subscriptions, so a stop-ignoring
    body over repeated declare/undeclare cycles must not grow threads
    past the bound.
  - Correct the host's "one spawn path, not two" comment, and the
    `docs/results-frame-cost.md` and `docs/results-tasks.md` rows that
    say a pool worker was started by a subscription's first job.
- Gate:
  - The 2-worker timer test.
  - The declare/undeclare bound test.
  - An injection that routes a long job back through the pool, which
    turns the timer test red.
  - `--bin spawn`, 8 runs a side, so the task path is shown not to
    regress.
- `spawn` is `cfg(feature = "std")`, so there is no firmware cost.
- **Built 2026-10-15** (`cc72adf`). The bound is
  `Threads::MAX_LONG` = 2 × `Subs::CAPACITY` (32): every declarable
  subscription runs, with room for as many stopped bodies finishing their
  last iteration. Past it a subscription is refused as
  `Failure::NotStarted`. No `docs/results-tasks.md` row credited a
  subscription with starting a worker; the one that did is in
  `docs/results-frame-cost.md`'s Idle section, corrected in place but
  not re-measured.

**T91.36 — inbox and timers** (R-core-data-5, R-core-data-6,
R-core-data-7).
- Show:
  - Spawn, cancel, then `reissuable()` lists the cancelled job.
  - A stopped producer looping tightly makes one drain pop more than
    `PER_FRAME` messages. Count the pops and assert the cap.
  - `every` twice then `cancel` leaves one timer firing.
- Fix:
  - Carry the epoch into `unsettled`.
  - Count every pop toward the cap.
  - Replace a duplicate (kind, key), and remove tasks-demo's
    workaround.
- Measure: `benches --bin crossover`'s drain rows, 8 runs a side, so the
  counting change is shown not to cost the empty drain anything.
- **Built 2026-10-15** (`453fcd6`, `9f1aa41`, `e52c095`). The cap's
  showing needed a stopped job's sender minted *after* the cancel:
  minted before it, its results are dropped as stale, since the drain
  checks the epoch first. `drain_at_most` now answers `Drained
  { applied, popped }`, and the host's "more waiting" reads `popped`, so
  a frame that only dropped asks for the next. A duplicate timer is
  replaced, not refused: its period is the second call's.

**T91.37 — the panic screen's leftovers** (R-shell-host-1,
R-shell-host-2 / R-winit-2, R-winit-1 / R-shell-session-4,
R-shell-session-5).
- **`panic-drive` has no headless half**: `scripts/panic_drive.sh` is
  live throughout. And the modifier and scale swallowing sits in the
  winit loop's `failed()` branch, which no headless host reaches. The
  cases split two ways.
- **Headless, on a `Host` or `Session`.** Fail it, then:
  - a touch held across the panic, then retry: later taps do nothing;
  - two tray Menu events and an A11y action posted while failed replay
    after retry;
  - a request answer delivered while failed vanishes without a word.
- **winit.** The first commit extracts the failed branch's filter into a
  pure function (event → pass, retry, or swallow), with a unit test per
  event kind in `crates/fulgurite-winit/tests`. ModifiersChanged and
  ScaleFactorChanged are shown red there. Xephyr cannot raise a scale
  change, so the scale leg is unit-only on this machine. The modifier
  leg can also run live (an `xdotool keyup` under the screen), after
  warning the owner.
- Fix:
  - `recover_from_panic` resets `primary_touch`, `touch_spent` and
    `long_press`.
  - ModifiersChanged and ScaleFactorChanged pass through the filter.
  - Menu and A11y events are refused while failed, and `retry` clears
    the queue.
  - Dropping answers is documented.
- The agent part of R-winit-1 was refuted (`input.*` is refused while
  failed). It is not re-fixed.
- **Built 2026-10-15** (`06e5fb5`, `48e19dc`, `0048a23`, `dc46684`,
  `ae6a602`). The touch leg extends `tests/touch_as_pointer.rs`; the
  Menu, A11y and answer legs are a new `tests/panic_queue.rs` on the
  `Local` a window holds. **The digest is the testable half**: a winit
  `KeyEvent` and a `ScaleFactorChanged` cannot be built outside winit,
  so `panic_screen::seen` digests an event and `while_failed` decides
  from the digest. **Refusing the posts and clearing the queue overlap**:
  with the session refusing, the clear was not exercised, and an
  injection removing it stayed green until the test also posted to the
  `Host` directly. Since the queue is cleared, the passed-through
  modifier change lives in the window's slot, and R re-posts it as
  `Event::Modifiers`. Not changed: `a11y_tree` still publishes the
  application's tree under the screen. The live modifier leg was not
  run.

**T91.38 — the agent's `input.paste` runs app code unguarded**
(R-shell-session-1, `--features live-agent,truetype`).
- Show: an `input.paste` arm in `agent_panic.rs`. The process exits 101
  instead of showing the screen.
- Fix: route through `run_guarded`.
- **Built 2026-10-15** (`0a2ae31`). The screen is drawn by one helper
  shared with the pump (`Live::show_failure`); the `AppPanic` marker
  stays around the guarded call, so `Crashing` still unwinds.

**T91.39 — `source_root` is None at a workspace root** (R-shell-session-2).
- Show: a fixture crate whose `main.rs` is `src/main.rs`, relative.
- Fix: treat a leading `src/` as root `.`.
- **Built 2026-10-15** (`5bfa917`). The fixture is a scratch crate, run
  once red and once green, not committed: a crate with its own
  `[workspace]` builds the shell again in its own target. The gate is
  `program::source_root_of`, a pure function with a table of spellings.
  **The root `.` needed the panic report too**: `app_frame` looked for
  `./src/` in absolute paths, so it now looks for `<cwd>/src/`.

**T91.40 — reload** (R-reload-1, R-reload-2, R-reload-4, R-reload-5).
- Show:
  - A refused multi-session swap still runs its re-issued jobs.
  - The crossing-type list misses `A11yTree`'s accesskit field.
  - `target/reload/` grows by one cdylib per swap.
  - hot-host ignores `usize::MAX`.
- Fix:
  - Defer `reissue` until every boot succeeds.
  - Derive the crossing list from `Session`, and correct the claim.
  - Unlink copy N-2. The library is mapped, so unlinking is safe on
    Linux; say what other platforms need.
  - Handle the sentinel.
- **Built 2026-10-15** (`e0391f5`, `8d02d4f`, `6207eea`, `c56e5ae`).
  **Deferring the re-issue needed a `Session` method**: the boot cannot
  know whether the swap goes ahead, and `swap_all` reads only `reissued`
  and the restore log from a new session. `start_carried` is appended
  last, so no earlier slot moves; the stamp hashes the source anyway.
  **The crossing list cannot be derived by reflection**, so it is
  derived from the seam's source text: `A11yTree`'s field reads as the
  core's (`fulgurite::observe::accesskit::TreeUpdate`, a re-export), and
  the gate finds the external crate as a path segment. **The copy gate
  was vacuous on its first run**: copy numbers restart in every
  process, so this run's copies took an earlier run's names, and a
  set-difference counted 0. Refused and superseded copies are unlinked
  at once, as well as copy N-2. The sentinel's fixture is a null tree,
  which answers the same `usize::MAX` as a panicking save.

**T91.41 — presentation pacing** (R-winit-5, R-winit-6).
- Decided by D7: a display-interval deadline for the software backend.
- Show:
  - **The quantity is presents per second of a tick-driven animation**
    on the software backend: the showcase toast countdown, or an M86
    transition. Print it beside a bound near the display rate. Before,
    it is far above.
  - `motion_present` has no tick-driven animation, so it is a
    non-regression check here, not the evidence.
  - One extra present after a resize.
- Fix:
  - `next_frame` takes "presented on a vsynced backend". Its rustdoc
    ("A frame that presented is paced by its present") and the unit
    assertion at `fulgurite-winit/src/lib.rs:3056` change in the same
    commit.
  - Fix the `&&` short-circuit.
- Gate:
  - After the fix, at most about one present per display interval.
  - An accept leg on the GPU backend, unchanged.
  - CI's live tiers run software under Xephyr, so their drive timings
    change; say so in the commit.
- **Built 2026-10-15** (`a4ae21d`, `f7d0ec1`). Whether a present waits is
  `Backend::paced`, a required trait method, since nothing else knew
  which backend a window has. The gate is a new live script, `just
  present-rate`, in `scripts/live.sh`'s list. **The GPU accept leg could
  not be measured here**: on Xephyr the window falls back to software,
  and the leg says NOT MEASURED. Xephyr reports no refresh rate, so the
  window paces by 60 Hz. The `&&` fix needed the two flags extracted as
  `take_own`, a pure function, to be shown at all. *(Overturned by
  T91.85, R-close-7: the GPU leg was never run on a GPU, and run, it
  failed. The deadline applies on every backend now, and the method is
  gone.)*

### Phase H — `.lss`

**T91.42 — names that exist only in a row template are refused at build**
(R-macros-4 / R-lss-2).
- Decided by D4 (as amended in §4): a const, for `Repeat` and `List`
  only.
- Show: `#cell { width: fill }` on `Repeat<Row>` is a build error
  saying "names no node".
- Fix:
  - A **required** associated const on `Widget`, ARENA_NAMES, with no
    default, as `SEEDS` and T27.1's `Painter::stroked_rect` are. The
    compiler then names every impl, hand-written or derived, and a
    wrapper cannot silently inherit an empty list.
  - `Repeat<T>` and `List<W>` publish their template's names.
    `include_lss!` checks against the union of `SUB_TABLE` and
    ARENA_NAMES.
  - **`Dyn` is type-erased.** Its rows' names cannot be known at compile
    time, so they stay with W1010 at run time. That limit is written in
    `docs/plan-lss.md` §2.3 and in `include_lss!`'s rustdoc, with a pin
    for the Dyn case.
- Gate:
  - A `.stderr` pin for the refused direction, and a compiling sheet for
    the accepted one, with a `Repeat` under a `ScrollView` and under a
    `Popup`.
  - An injection in which one wrapper (Labelled or ScrollView) forwards
    an empty list. The accepted-sheet test fails.
  - Remove the showcase's kind-selector workaround.
  - K1 (zero firmware bytes, byte-identical) and K2 (warm-build time on
    the showcase sheet) re-measured. M61 found the const-eval walk near
    K2's bound once.
- **Size:** about 78 `impl Widget` sites. The largest task in Phase H.
- **What building found (2026-10-15):**
  - **83 sites, not 78**: 56 in `fulgurite-widgets`, 6 in the core
    (`Repeat`, `List`, `Dyn`, `Option`, `Either`, `Vacant`), the derive's
    struct and enum, and 19 hand-written leaves in tests, examples and
    fixtures. The fix commit's body says 78; this count is the right one.
  - **An arena inside a row template is not styled at run time**
    (`cascade_arenas` does not descend into a template), so `Repeat<T>`
    publishes `T`'s table and not `T::ARENA_NAMES`. Accepting such a name
    would have accepted a rule that styles nothing; it is refused and
    pinned (`tree_fail_nested_arena`).
  - **The type is a tree, not a list.** A `const` built from generic
    children cannot flatten their slices into one, so `ArenaNames` holds
    a template and the children's answers, and `contains` walks it.
  - **K2's margin shrank to 30 ms** (`docs/results-lss.md`): naming
    `ARENA_NAMES` in an assertion evaluates every widget type's, once per
    crate, and the lazy `||` does not avoid it.
  - **The showcase's workaround was a template-root problem, not only a
    check problem.** A root carries no name of its own (an attribute
    lives on a parent's field), so the sidebar's rows became
    `Repeat<NavItem>` with a classed `row` field. Shots byte-identical.

**T91.43 — a saved `.lss` reaches neither an idle window nor a hot or
second one** (R-lss-3, R-shell-session-3).
- Decided by D10: poll on a `WaitUntil` deadline.
- Show:
  - save `app.lss`; nothing changes until the pointer moves;
  - `hot::boot` and `OpenProgram::session` skip `live_lss`.
- Fix:
  - While `live_lss` is on (dev builds only), the window sets a
    `WaitUntil` deadline 250 ms ahead and checks the file's mtime.
  - Liveness becomes part of building a session, so a hot or second
    window has it too.
- Measure: idle wakeups per second with `live_lss` on, from
  `idle-count`, printed beside a bound of 4/s. With `live_lss` off, the
  existing idle figures are unchanged.
- Gate:
  - Headless: the deadline is asked for, and a changed mtime restyles
    the next frame.
  - Live: `fixtures/hot-window` gains an `app.lss` through `style_lss`
    (it has none today, so the leg could not show the defect). The leg
    asserts with `ui.regionHash` that the colour changed with **no input
    sent**. Its release build enables live reading through
    `Program::live_lss`, as the counter-window does.

- **What building found (2026-10-15):**
  - **A flag could not carry liveness to a second window.** Its session
    is built behind `OpenProgram`'s vtable, so a `bool` would have
    compiled the `.lss` reader into every release window with a window
    table (K3). The window hands a `fn` pointer (`lss::Reader`) or
    `None`, and hot-window, which has a table, links 0 reader symbols in
    release.
  - **The first build fired D10 on the quantity idle-count measures.**
    It folded the poll into the host's deadline, and a deadline is a
    frame: 3.98 polls a second, but 8.12 loop-thread wakes against the
    bound of 4, two a poll. The poll is now separate from the deadline
    (`Session::poll_ms`, `Session::poll`, `WindowSlot::poll_at`): it
    checks the modification time without a frame and asks for one only
    when the file changed. 243 wakes in 60 s against a bound of 243, 0
    frames; the `lss-still` leg asserts on wakes, and under an injection
    that makes the poll ask for a frame it reads 482 and fails
    (`docs/results-frame-cost.md`).
  - **The live leg needed a read that does not pump.** Every agent
    request asks for a frame, so the leg reads `ui.regionHash` once
    after 2 s of silence, and asserts no swap or build happened, so the
    new colour cannot be a new boot's.

**T91.44 — lowering** (R-lss-5, R-lss-6, R-lss-7).
- Show:
  - Negative padding compiles.
  - A token defined in two `@tokens` blocks is silently overwritten.
  - An error prints `../app.lss:12:5`.
- Fix:
  - Refuse in `Takes::Edges`.
  - Check duplicates in `Lower::define`.
  - Print the resolved path.
- Gate: `.stderr` pins. R-lss-5's font-size half was not established
  and is not fixed.
- **What building found (2026-10-15):** no pin could see R-lss-7, because
  every case's sheet sat beside its `.rs`, where the written and the
  resolved path are one string; `fail_path_resolved` reaches its sheet
  through `../`. The resolved path made the shell's refusal parity
  (`tests/lss_parity.rs`) stop matching its cases, which keyed on
  `error: <name>:`, so it keys on the path's tail now.

**T91.45 — `.lss` parity gates** (R-lss-4, R-scripts-gates-8). **The
first task of Phase H**, because T91.42 and T91.44 change the lowering
these gates check.
- Show:
  - Swap `Danger` and `OnDanger` in the lowering; parity stays green.
  - Rename the env var K1 reads; it compares a sheet with itself.
- Fix:
  - A sheet that uses every enum variant and every role.
  - **K1's marker lives outside the compared bytes.** The embedded
    fixture's `build.rs` emits `cargo:warning=lss-sheet` when it sees
    `FULGURITE_SHEET=lss`, and `check_lss_parity.sh` reads it from
    `--message-format=json`. A build without the marker is refused.
    `.text` and `.rodata` do not change, so K1's byte-identity holds.
- Gate: both injections go red by name.
- **What building found (2026-10-15):**
  - **A `cargo:warning` is not in `--message-format=json`.** It goes to
    stderr as plain text, and `-q`, which the firmware builds pass, drops
    it. The marker is instead the `cfgs` list of cargo's
    `build-script-executed` record, which the JSON carries for a fresh
    build and a cached one alike. That cfg is what selects
    `include_lss!` in the fixture, so the gate reads the mechanism, not a
    proxy beside it. `scripts/lib/firmware.sh` exports it as
    FIRMWARE_SHEET, and both sides are checked: the hand side refuses
    a leaked `FULGURITE_SHEET=lss` too.
  - **Coverage is asserted on effective values.** A setter called twice
    in one rule is overwritten in the `Patch`, so the every-variant
    sheet gives each value its own rule, and its test counts only the
    last call of each method per rule.

**Close group 4: Phases G and H.**

### Phase I — widgets and the agent's reach

**T91.46 — OptionList** (R-widgets-other-1, R-widgets-other-2; Chip and
Toast share the second).
- Show:
  - In an agent build, a long Combobox never scrolls past one notch.
  - With `padding-top: 12px`, a click picks the next row.
  - With `padding-right: 24px`, a Chip's × runs `on_click`.
- Fix:
  - A `probe` override that saves and restores `scroll`.
  - The resolved padding, kept from layout, in all three widgets.
- Gate: the audit sweep gets a non-empty OptionList.
- **Built 2026-10-15** (`f801aa1`, `2bf5d75`). The sweep needed more
  than a non-empty list: a `Shrink` list in a tall column is as tall as
  its rows, so a probe's 1e6 px box changes nothing about its clamp. The
  sweep holds it in a 60 px column and scrolls it by a wheel, asserting
  both. The probe keeps `scroll`, `height` and `content_h`; the audit's
  re-layout (M57/A3) restores the box, not a scroll already clamped, so
  the override is the contract's "layout decides something a probe must
  not" case and M57/A3 is unchanged. The padding showings each needed a
  styled padding: the default agrees with the literal (list) or differs
  by too little for the press the old test made (chip, toast).

**T91.47 — picker keyboards** (R-widgets-other-4, R-widgets-other-5).
- Show:
  - PageDown on a DatePicker leaves the month unchanged.
  - Arrow keys stop at FilePicker's eighth file, and OptionList's
    highlight leaves the view.
- Fix:
  - PageUp/PageDown, and arrows past the edge, call `shift_month`.
  - Scroll with the lit item.
- Gate: single-widget drives, after warning the owner.
- **Built 2026-10-15** (`4d0be42`, `3f44548`). A file list's keys step
  through the whole list and the window follows (`Pad::file_key`); a
  month's arrows cross into the neighbouring month on the same date;
  `OptionList::reveal` scrolls after every keyboard move. The DatePicker
  drive gained an action (PageDown then Enter), shown red under its
  injection on the Boundaries leg. The showcase's file list has seven
  files, so no live drive can exhibit the FilePicker half; the headless
  arm holds twelve.

**T91.48 — PaneGrid and Labelled** (R-widgets-other-6, R-widgets-other-7).
- Show:
  - Re-entering PaneGrid by Tab starts at divider 2.
  - `Labelled<Slider>`: a label click sets the slider to its maximum.
- Fix:
  - A `Focus{gained}` arm, as RangeSlider has.
  - Per D8, narrow `labelled.rs`'s rustdoc: `Labelled<Slider>` does not
    map a label press, and a label press delivers label-relative x.
- **Built 2026-10-15** (`3f06fd4`, `4823697`). The PaneGrid showing
  needed a re-entry by Tab between two focusable neighbours; the old test
  set focus by hand once. The Labelled showing was a scratch host test
  (slider at 0.25 → 1 on a label press), not committed, since D8 keeps
  the behaviour and only the claim moved.

**T91.49 — agent selectors and fill** (R-agent-1, R-agent-2, R-agent-3,
R-agent-5).
- Show:
  - `#grid > %3` on the showcase's DataGrid answers -32002.
  - `TestApp::fill` with an unknown selector returns Ok.
  - Filling "one\ntwo\nthree" gives "new\nthree".
  - Nested duplicate ids draw no W1011.
- Fix:
  - `Term::Row` matches only a row's root (`(id & 0xFFF) == 0`).
  - `fill` routes to `input.fill`.
  - Fill selects everything and deletes.
  - Lint on resolution ambiguity.
- Gate: `rows.rs` with multi-node rows.
- **Built 2026-10-15** (`88b557e`, `cf35798`, `a4e5990`, `31d42a6`).
  What building found:
  - **`%k` matching only the root removes `%3 ~text`**, which narrowed
    to a cell by matching every node of the row. A row's root is now a
    descendant step's owner for the rest of its instance:
    `#grid > %3 > ~name`. No drive used `%k` before; the DataGrid drive's
    row press used box arithmetic and now uses `%1`.
  - **R-agent-3 could not show under the block stand-in**: with no
    clusters, every click in a text area put the caret at the end, so the
    first version of the test was green on the defect. `FormHost` lays
    out with a clustered measurer.
  - **`input.fill` cannot write a multi-line value**: it types `\n` as
    `Event::Text`, which a text area does not take. Not fixed; no finding
    names it, and the test sets the value through the model.
  - **W1011 through the resolver costs** 0.2 → 2.1 ms a lint on the
    showcase, asking only about ids the table holds twice (10.8 ms when
    every id was asked).

**T91.50 — refusal threads are unbounded** (R-agent-6).
- Show: a drip-feeding loopback client holds a refusal thread past any
  wall-clock bound.
- Fix: a deadline per connection, and a cap on refusal threads.
- The "holds a slot" part was refuted and is not fixed.
- **Built 2026-10-15** (`f8669e1`). The drain ends at `REFUSE_FOR`
  in all, and at most `MAX_REFUSALS` threads refuse at once; past it a
  connection is dropped unanswered. Both showings are loopback on port 0
  through `transport.rs`'s `server()`, with the drip on the test's own
  thread. A process-wide count (`transport::refusing`) is what makes the
  cap testable.

**T91.51 — showcase** (R-examples-2, R-examples-3).
- Show:
  - The veils' "confirmed" counts every button press.
  - The DataGrid bind allocates 4 Strings per row per frame: an
    `alloc_gate`-style count.
- Fix:
  - A separate counter.
  - `format_into`.
- **Built 2026-10-15** (`0a63ed9`, `0694bca`). The allocation count is
  in the showcase's own test binary (`grid_bind_allocs`), since
  `alloc_gate.rs` cannot name a binary's bind; it counts per thread, so
  the tests beside it do not move it. DataGrid and Modal drives green on
  both legs on :73.

### Phase J — gate hygiene

**T91.52 — live gates check their own setup** (R-scripts-gates-2, -7).
R-scripts-gates-3 and -4 moved to T91.59, in Phase A.
- Show, each by its own injection:
  - zero Buttons passes `ui_check`;
  - a read-back error passes "presented";
  - idle-count's window phases assert nothing.
- Fix:
  - A floor on the Button count.
  - "Not checkable" exits 77.
  - Bounds for idle-count, or remove it from `live`.
- Each injection goes red.
- **Built 2026-10-15** (`8681d69`, `6e5d737`), on :73. What building
  found:
  - **A third vacuous shape in `presented`.** A misspelt source
    (`"surfacex"`) is read by the endpoint as the canvas, so the check
    compared the canvas with itself and passed. The reply names the
    source it read, and `ui_check` now refuses a reply for another one.
  - The floor is judged once, before the checks, so a single check run
    by hand (`ui_check.py centring`) has it too. `ui_check.py selftest`
    (in `just static`) judges six canned endpoints both ways.
  - idle-count's bounds: still 0 frames and 2 + one a 30 s wakes; the
    timer one to two frames a period; the daemon timer a floor of half
    a period's frame. It stays in `live`.

**T91.53 — static gates** (R-scripts-gates-5, -6, -9; optionally the
refuted R-scripts-gates-R1).
- Show:
  - A crate leak in a non-closing commit passes K2.
  - A reworded fixture line makes `just stack`'s depth sweep read 0
    lines and pass. The frame loop already requires 4.
  - Eight static checks have no planted self-test.
- Fix:
  - **K2's base is `git merge-base HEAD main`**, or an explicit
    `ci-verify` argument recorded per close in §3. The
    parentless-selftest-copy fallback is kept, and the plant puts the
    leak in HEAD^, not HEAD.
  - The sweep loop requires at least 4 lines.
  - Plants for the eight, or correct AGENT.md's claim.
  - The standing plant for `check_observe_inlining.sh` is optional
    (S4).
- **Built 2026-10-15** (`1c676bf`, `e0a93f0`, `fe5d117`, `ec19d92`).
  What building found:
  - **The leak plant needs a `main`.** The selftest copy is a
    one-branch repository with no `main`, so the plant puts `main` at
    the copy's base, and `run.sh`'s reset now deletes every branch but
    the current one, so a planted `main` cannot reach the next baseline.
  - **Plants, and a correspondence check.** All eight got a one-line
    plant, and `scripts/check_static_plants.sh` (in `just static`, with
    its own plant) reads the recipe against the plants, so the claim
    cannot drift again. AGENT.md's sentence names it. The two python
    selftests judge canned replies both ways and are listed as such.
  - The static tier is 51 plants and about 63 s now, over
    `docs/plan-gate-hygiene.md` §5's 30 s budget, which it already
    exceeded at 41 plants (53 s).
  - R1's plant is in the build tier: 31 s.

**T91.54 — tests that prove nothing** (R-examples-4, R-examples-5,
R-agent-8).
- Show:
  - A planted loop in `app.rs` stays green.
  - The announced set is never read.
  - A changing frame allocates `Vec<Change>` and the gate never builds
    one.
- Fix:
  - Scan `app.rs` minus its test module, with an accept direction.
  - Map child ids to rows.
  - A changing leg, or narrow the "zero" claim to idle frames.
- **Built 2026-10-15** (`532747a`, `acd88cb`, `49ac207`). What building
  found:
  - **R-agent-8 is fixed in the framework, not narrowed.** The changing
    leg read 1.00 allocation a call, so the journal keeps every frame's
    changes in one ring whose capacity stays; the "zero" claim now holds
    idle or changing.
  - **R-examples-5's showing is the filter inverted**: `Repeat::observe`
    announcing exactly the overrun row and none on screen passed, 1 < 6.
  - R-examples-4's accept direction is a planted text the scan must
    answer, and a blind scanner fails it.

### Phase K — doc currency

Pure doc drift. Drift that a code fix causes is fixed in that fix's
commit, never here.

**T91.55 — spec and book** (R-docs-1, -2, -3, -6, -7).
- Book `frame.md` and `damage.md`: handlers and bindings narrow since
  M29/M53.
- Spec §2.1: re-mark the RIGID clause DEFERRED.
- Spec §6: AMENDED for `Reloadable::fresh`, plus the five rustdoc
  sites.
- The 4K figure: name its features.
- The sheet lint's cost: cite T26.17.
- **Built 2026-10-15** (`fc35f0b`..`e819434`). Every finding was still
  true at HEAD. Two things beyond the findings: the book's frame and
  damage chapters also gave a handler's type as `fn(&mut App, &EventCtx)`,
  which M33 changed to the state, and the spec carried `fresh()` in four
  more places than its line 574 (the container rule, the swap sequence,
  the REFINED events paragraph, the enum-migration fallback). Each got an
  AMENDED note rather than a silent rewrite.

**T91.56 — the two READMEs** (R-docs-4, R-docs-5).
- Remove `--headless`, list all ten crates, and point the work queue at
  AGENT.md.
- Regenerate `docs/README.md`, and add a static check that it indexes
  every `docs/*.md`, with a plant.
- **Built 2026-10-15** (`ce38259`, `f89dd37`). The README had more
  drift than the finding named: its sample imported `Label` and `Button`
  from core (M30 moved them), and its status still read "Milestones
  M0–M9 are complete". The index's new rows say their reproducibility
  was not re-audited, rather than claim it. The plant's path is built
  from parts: `check_doc_paths.sh` reads scripts and refused the literal
  name of a document that does not exist.

**T91.57 — rustdoc and example docs** (R-core-pass-5, R-core-pass-6,
R-core-style-4 / R-shell-host-4, R-core-data-9, R-widgets-text-7,
R-reload-3, R-shell-host-5 / R-docs-8, R-examples-1, R-examples-6,
R-examples-7, R-examples-8).
- Each sentence is corrected against the code it describes.
- R-core-style-4 first: following that doc would re-introduce R1-F1.
- R-examples-1: measure a frame that changes, and correct
  `results-glass.md`.
- R-examples-7, per D9 (delete the claim). In the same commit:
  - remove the form's unused `AboutTab`, its About button and the
    no-op tab handlers;
  - rewrite book `containers.md`:41-43 to point at T27.6's `Tabs`, and
    check `input-widgets.md`:14;
  - add an AMENDED note to `docs/plan-widgets.md` T11.4 if it claims
    the form;
  - run `scripts/check_book_includes.sh` and `just book`.
- **Built 2026-10-15** (`ba725bf`..`1a00d2b`). Every finding was still
  true at HEAD, in whole or in part:
  - R-core-style-4's `Scaled` sentences in display.rs were already fixed
    by T91.30 (`0b4211d`); the other sites were not, and the book's
    frame chapter and the spec's M40 marker carried the same claims.
  - R-core-pass-5's "`Label` has no `probe` override" is not true; the
    orphaned paragraph and its contradiction with `probe`'s rule are.
  - R-core-pass-6 was a codegen change as well as a doc one:
    `hide_subtree` lost the `#[inline]` meant for `rect_of`, and every
    firmware shrank (−204 to −320 B); `just stack` stays green.
    `docs/results-embedded.md`'s headline is dated to the group 2 close
    and is left for this group's re-measure.
  - R-shell-host-5's stale sizes were in seven places, not three.
  - R-examples-8's `--press` default was a behaviour defect, not only
    drift: it pressed a Divider, which has no control.
  - Not a finding: `.claude/skills/verifying-apps/SKILL.md` said text
    fields have no select-all, stale since R-agent-3 (`74d10ff`).

**Close group 5: Phases I, J and K.**

### Phase L — what the review never read

**T91.58 — a second review over the critic's unread list**, except wgpu,
which is T91.34. The list:
- core: `cx`, `observe`, `desc`, `i18n`, `menu`, `inline`, `font`,
  `reload`, and the non-impl half of `invalidate`;
- widgets: toggle, slider, indicator, glass, vector, shader, image,
  chart paint, scroll, reload, and trim;
- shell: contrast, golden, image encode, svg, shader, backend;
- agent: `png`, `trace`;
- winit: `agent`, `cursor`, and the dnd half of `translate`;
- the benches crate and the embedded fixtures;
- the check scripts and drives the critic named;
- the book chapters it named.

Method:
- The M91 review's shape: area finders, adversarial verify, a critic.
- **Every finding carries the showing §1.2 asks for**, so its
  verification is a test and not a vote. Two read-only passes drew 1
  refuting vote in 291, so a vote is not evidence.

**Stop rule:**
- One finder per area, up to 10 findings each.
- S0–S2 findings are fixed, as tasks **T91.70** onward, in close group
  6.
- S3/S4 findings are recorded, not fixed. They go in a "Follow-up:
  round 2" section of the results doc with ids `R-l-n`, the T91.0
  checker holds them as `open`, and they wait for a later milestone.

**Round 2's findings** (T91.58, `docs/results-review-26ff183.md`
"Follow-up: round 2"). 53 findings, none refuted. Under the stop rule:

**T91.70 — core** (R-l-1, R-l-2, R-l-3, R-l-4, R-l-5). Arena ids nesting, inherited
`disabled` in the a11y/agent tree, `restore_keep`'s map merge,
`InlineClusters` capacity, and RTL vertical alignment.
**Done 2026-10-15**, five commits `b1766c0`..`4db406f`. What building
found:
- **R-l-2's Focus half was wrong in the finding.** Focus was advertised
  under a disabled container too: the derive's static walk hands each
  field its own table, so `disabled_at` in `emit_node` cannot see an
  enclosing struct's container. The fix is a pass over the finished tree
  (`observe::emit_root`), which also covers arena rows.
- **R-l-1 changes only nested ids.** A top-level instance id is
  unchanged, so no pinned id moved; a nested one sets bit 62
  (`observe::INSTANCE_NESTED`), and the agent's `%k` refuses it.
- **R-l-4's fix is the run's width, not `N + 1` clusters**, which needs a
  const expression stable Rust lacks; a mixed-direction full buffer still
  loses more than its end, and the doc says so.
- **R-l-5 needed the axis, which nothing at run time carried.** `Seed`
  gained `align_vertical` (in padding, .rodata +0); `mirror_styles` takes
  the seeds. Reversing a row's order and a Host hook that re-applies the
  mirror after a re-cascade are not built.

**T91.71 — widgets** (R-l-10, R-l-11, R-l-12, R-l-13, R-l-14). A hidden VectorText, the
chart tooltip's clamp panic, `Fit::Cover` overflow, the skeleton shimmer
past ~1020 px, and Chip's role.
**Done 2026-10-15**, five fixes `f97ab50`..`6ac8a0a`. What building
found:
- **R-l-10 could not be shown in `style_reads.rs`.** Laying the probe
  out shown and then hidden stays green there: `BlockMetrics` has no
  outlines, and the fallback's text in a 0x0 rect inks nothing. The
  showing is in the shell's `vector_text.rs`, on the pinned face.
- **R-l-11's pill still overhangs a chart narrower than it** (10 px on
  a 30 px chart), as a tooltip; the fix removes the panic only.
- **R-l-12's crop is a display-list clip in the widget**, not a
  renderer clip as R-close-2's: an image command's rect is the placed
  one, so no renderer knows the box. glasswall, the one program using
  `Cover`, renders byte-identical.
- **R-l-14 changed the live role table**: `scripts/drive/roles.py`
  says `Button` for Chip. The live Chip drive was not run.

**T91.72 — shell, SVG** (R-l-8, R-l-9). Sibling clip ids, and
linear gradient endpoints.
**Done 2026-10-15**, `af3f2f0` and `65feb99`. No SVG rasteriser is
installed, so both showings read the SVG text: the clip ids, and each
linear endpoint mapped back through the canvas's own `GradAxis::t`.
Linear gradients are now written in user space, as radials have been
since M82/T82.2. No golden holds SVG output.

**T91.73 — scripts** (R-l-6, R-l-7). Two static checks that
match too loosely to fail.
**Done 2026-10-15**, `8b5e958` and `4596961`, each with a new plant in
`scripts/selftest/plants/static/` that stayed green before its fix.
Both checks now read code, not text: lss-coverage resolves both paths
and needs a code-level `lss::load(` in the file that holds the
`include_lss!`, which also moved each sheet's credit to the one file
that really compares it; derive-attrs counts only `#[a]` and
`cfg_attr(.., a)`, the second needed by two `#[bind]` uses.

**T91.74 — round 2's 39 S3/S4 findings.** Recorded, not fixed, under
the stop rule, until the owner asked for them on 2026-11-12.
- **Fixed 2026-11-12, all 39, one commit each** (the appendix has each
  SHA), by four area agents working in one checkout. Each was shown red
  first; a wrong comment's red is the code that contradicts it.
- **Five findings were wrong in a detail** and are corrected in their
  entries in `docs/results-review-26ff183.md`: R-l-17 (the session
  already released the hover; only the window's failed branch kept the
  cursor), R-l-18 (the split-twin gate was not vacuous), R-l-33 (the
  first run was wrong as well as the cached one), R-l-39 and R-l-46
  (an error name and an error code), and R-l-50 (a bare `Label` holds
  `&'static str`).
- **What it cost:** R-l-30, a newline in the baked face, is +68 B of
  `.text` on each firmware (`docs/results-embedded.md`). Nothing else
  moved a budget.
- **Two book lists are now held to the code** by existing checks:
  `layout.md`'s modes and lengths (`check_attr_table.sh`) and
  `agent.md`'s selector terms (`check_agent_methods.sh`).
- **Closed: `just ci-verify d06e7bec` green** (31 steps, 0 failed, 0
  skipped), 2026-11-16, on its third run. The first two failed
  `idle-count`'s live-`.lss` leg at 64 wakes against 63 while a review's
  agents were running; three standalone runs read 62, and the quiet run
  63. The leg counts involuntary context switches, so it moves with
  load.
- **Not gated:** R-l-17's window-side line was shown live three times
  with a one-off script that warps the pointer, so it has no standing
  gate. R-l-22 was shown natively, not under miri.

**Close group 6: Phase L, and the S0–S2 tasks (T91.70 onward) it
produced.**

### Phase M — fixing what the GPU review found

**T91.60–T91.69** are reserved for T91.34's findings (`R-wgpu-n`),
through §1. **T91.34 found sixteen**, more than the ten ids reserved, so
related findings share a task, as T91.31's two do; T91.69 is unused.
Each finding's claim, failure and showing are in the results doc's
"Follow-up: wgpu".

**T91.60 — R-wgpu-1: the GPU clips at pixel centres.** Show: a
`parity.rs` arm with `push_clip([0, 10.75, 64, 20.25])` over a full rect
and a 1 px line at x 10.3, asserting rows 10 and 20 and column 9 agree
(255 and 50 levels apart now). Fix: one convention for a fractional
clip edge on both backends (snap clips and lines in `Scaled`, or cover
`floor..ceil` in the shader), and correct `snap_out`'s and
`tolerance_is_bounded_at_fractional_edges`'s claims. **Done 2026-10-15 (`76f03a6`):
the shader covers `floor..ceil`** -- the canvas's module rule is the
documented one, and snapping in `Scaled` could not have reached a line,
whose clip is its own box. No core change. Building it found the parity
frame's line region's 4 px RTX baseline was this defect (now 0).

**T91.61 — R-wgpu-2, R-wgpu-9: the atlas give-up path.** Show: two
600×600 images in one region and a changed rect in a later one; the
rect stays stale. Fix: a give-up keeps collecting the remaining regions;
an image set that cannot fit stops resetting every frame, and the
message names the image atlas's size. Gate: the frame pair, and
`atlas_stats` steady over a second frame. **Done 2026-10-15**
(`30ca9b0`, `9a66098`, `tests/image_frames.rs`): a give-up is skipped
straight to only when the last frame gave up on images and this build
sampled every resident slot, so a changed set still gets its reset (the
test checks both directions).

**T91.62 — R-wgpu-3: overlapping damage regions and glass.** Show: the
results doc's damage (`[[20,0,180,160], [0,100,200,320]]`) and frosted
panel, partial against full, on both backends (1,538 and 1,546 px).
Fix: `Regions::push` rescans after a merge so regions are disjoint (or
the region order puts a glass source last); correct the "disjoint" and
"same value twice" comments. Gate: `damage_oracle.rs` and `parity.rs`. **Done 2026-10-15
(`af97b8c`)**, by rescanning; the full-set path needed a settle of its own
(its two merges never looked at their neighbours), which only the LCG
case in `damage_regions.rs` exercises.

**T91.63 — R-wgpu-4: the live gate's bound.** Show: the one-row
`RoundedRect` injection, live, green at 198 px against 512. Fix:
region bounds from a measured baseline, as `parity.rs` has since M51,
for `minimal` and both showcase legs. Gate: the same injection red. **Done 2026-10-15 (`36f3149`)**: the
measured baselines are 0 on all three legs, so the total alone now
catches the injection; the row and column counts are what keep a future
non-zero baseline from hiding a one-row shift.

**T91.64 — R-wgpu-5, R-wgpu-12, R-wgpu-15, R-wgpu-16: GPU test gaps.**
Show each by its injection (specular off: B1 4.2% green; `in.local`
constant: shader tests green; empty readback: two comparing parity tests
green; the shadow tie). Fix: B1 from a measured baseline or per-term
regions; a shader test that reads `in.local` and the frame uniform;
`compare` asserts equal lengths (and `read_rgba` fails loudly); the
shadow off its tie row. **Done 2026-10-15** (`fd9d164`, `cd11676`,
`8657827`, `0c57e1a`). Building it found the shadow's tie was hiding a
defect on its own: discarding at `d < -2` read 22 px, *below* the 54 px
baseline, because the injection happened to keep the tie row as the
canvas does. `read_rgba` now reads its map's result and says on stderr
why it answers no pixels; the window's `frame_rgba` already treated an
empty answer as "not checkable".

**T91.65 — R-wgpu-6, R-wgpu-11: the GPU's glass blur.** Show: a FROSTED
case (11.9% over 8) and a panel flush with the window's edge (37
levels) in `glass_parity.rs`. Fix: the GPU's sigma matched at k > 1, and
one edge rule on both backends, with the shader's comment corrected.
**Done 2026-10-15** (`f6a9da1`, `eedee0b`). The canvas is the side that
matches the documented sigma (FROSTED's edge 33 px against a Gaussian's
31.4 at σ 12.25; the GPU's 28), so the GPU moved, to
`software::full_res_windows`. Building it found that matching the
variance is not enough: a search free to choose any three widths left 29
of 56 sigmas red with shapes like `[(2,2), (2,2), (12,12)]`; widths
within two taps of one another made all 56 green. The edge rule is the
canvas's (renormalise); no golden or parity baseline moved.

**T91.66 — R-wgpu-7: images larger than the image atlas.** Show: an
1100×60 image, page on the GPU. Fix: a growing image atlas or a
dedicated texture for large images; or, if the owner decides the refusal
stands, the software canvas refuses too and the rustdoc says so.
**Done 2026-10-15** (`ddf845d`): a growing image atlas, but it grows for
**one image larger than it, not for a set**, so T91.61's give-up gates
(two 600² images that cannot fit together) keep their meaning. The first
image sizes the atlas when it is made; the limit is the device's
`max_texture_dimension_2d`, past which the GPU still refuses (and the
canvas, which has no limit, still draws).

**T91.67 — R-wgpu-8: a target past the texture limit.** Show:
`Gpu::headless(40000, 4)` panics. Fix: `headless` answers `None` and a
resize clamps (or the window falls back), checked against
`max_texture_dimension_2d`.
**Done 2026-10-15** (`782df21`): `Gpu::on` answers `None` past the
device's limit, read from its limits, and `resize` clamps; the window's
constructors were already `Option`, so a window that large keeps the
software canvas with no change in `fulgurite-winit`.

**T91.68 — R-wgpu-10, R-wgpu-13, R-wgpu-14: non-finite input and the
path-mask key.** Show: a NaN-width stroke fills on the GPU; a 20.001
path edge reuses a 10-texel mask; NaN and zero-width raw lines draw 191
px. Fix: the GPU mirrors the canvas's guards, and the path key carries
the tile's size. **Done 2026-10-15** (`83e2e76`, `6572e42`, `a6166b8`).
Building R-wgpu-14's showing found the canvas disagreed with itself: a
zero-width horizontal line drew nothing (no box) and a zero-width
diagonal one a hairline (404 px), so both backends now take
`DisplayList::line`'s rule (NaN or <= 0 draws nothing), the canvas
included. An infinite stroke width draws nothing on either (the canvas's
existing guard).

**Close group 7: T91.60–T91.69.**

### Found while closing

Defects no finding named, found while closing a group. Each is defined in
the results doc's §8 and goes through §1 like any other.

**T91.80 — R-close-1: a window opened at a scale lays out at its
surface.** Found closing group 1: once `9905cfd` made the scale-2 leg
really run at 2 under Xephyr, its first action failed the full-repaint
check (1,913 px of the previous demo left on screen). The window told the
session the surface's size only when the backend said the size changed,
and a backend built at that size never does, so the host laid out at the
program's logical size read as physical pixels: half the window at scale 2.
Fixed in `8d1c5e7`: the session is told every redraw and at
`open_window`. Gate:
`a_window_opened_at_a_scale_lays_out_at_its_surface`
(`fulgurite-winit`), the window's own sequence into an offscreen canvas.

**T91.81 — R-close-2: text drawn past a box shorter than it is never
damaged.** Found while building T91.80's gate.
- Decided by D11: **clip**. A text run paints inside its own rect, which
  makes true the claim `Recording::text_spaced`'s rustdoc already makes
  ("a run's ink stays inside its rect").
- Show: T91.80's gate copied at scale 1, a 160×120 window with the label
  fixed at 20 px. 2,119 px stay stale over [0, 46, 150, 120] after the
  text changes.
- Fix: the text run is clipped to its rect, on both backends and through
  every `Painter` wrapper.
- Gate: that copy committed and green, and a render showing a
  constrained label cut at its box.
- What changes for users: a label sized shorter than its text shows only
  the lines that fit. List every golden and test whose expectations move,
  with before and after counts.
- **Built 2026-10-14** (`b77afeb`). No golden and no test expectation
  moved. Of 65 showcase `--shot` renders, three differ, and only by ink
  that was outside a run's rect: Avatar 5 px (a "J"'s left overhang),
  BarChart and LineChart 6 px each (a "J" descender past the chart's own
  bottom edge, whose label foot is too short; the chart's foot is the
  thing to fix if that matters). The runs' cull is on the bare rect now,
  since the one-em pad existed for overhang drawn outside it. The SVG
  backend is not clipped; it writes one approximate `<text>` line.

**T91.82 — R-close-4: a `TextArea` with a `Fixed` width shapes at its
offer.** Found by Phase E. Group 3.
- Show: a `TextArea` styled `Fixed(200)` inside a 400 px offer, with a
  paragraph that wraps differently at 200 and at 400. Compare the
  painted lines with the measured clusters' lines, from pixels as
  `ime_area.rs` does. They disagree.
- Fix: shape at the area's own resolved inner width.
- Gate: that test, under both strategies.
- **Built 2026-10-15** (`7b0feb9`). The showing's first oracle, painted
  lines against the clusters' lines, agreed with the defect (one and
  one: paint cut the single line at the box), so the arm also bounds the
  end caret by the box and asserts the paragraph wrapped.

**T91.83 — R-close-5: Basic's multi-face fallback is ~60× the one-face
path per keystroke.** Found by Phase E's bench. Group 3. Category: perf.
- Measure first: `--bin textarea --doc mixed` against `--doc latin` at
  1 KB and 100 KB under Basic, 8 runs a side, under the bench lock.
  Print the ratio beside the bound.
- Kill rule, written before the build: build only if a profile names
  where the time goes, and a fix brings the mixed document within 3× of
  the Latin one at 100 KB. Otherwise close as measured, with the
  profile.
- Gate: the bench arm's figure in `docs/results-text.md`, and the
  allocation gate unchanged.
- **Measured 2026-10-15; stopped for the owner.** 59.5× at 100 KB
  (350.11 ms against 5.88), 1.5× at 1 KB, eight runs a side
  (`docs/results-text.md` M91/T91.83). The profile names fontdue's
  `Layout::append`, which re-runs `finalize` over every glyph so far on
  each of the multi-face path's ~2,400 appends. A prototype that defers
  `finalize` to the last append measured 5.73 ms (1.0×), so a fix meets
  the rule, **but only through a change to fontdue** (a patched fork
  with `unsafe` in it, or upstream). That is a dependency decision, and
  the task waits on it. A chunked layout that restarts at a wrapped
  line's start is the route without one.
- **Decided 2026-11-12: accepted as measured, for now.** The owner
  takes the slowdown rather than a patched fontdue. The task closes
  under its own kill rule's second branch ("close as measured, with the
  profile"). It reopens if fontdue ships a deferred `finalize`, or if a
  chunked layout is wanted for large mixed-script documents.

**T91.84 — R-close-6: a border clamped to fill an odd-width box leaves
its middle column at half coverage.** Found by T91.31. Severity S4.
Fixed in **close group 7**, with the GPU review's findings, because it is
raster code on both backends.
- Show: `border_pixels.rs`'s
  `a_border_wider_than_half_its_box_blends_each_column_once` prints a
  3 px box with a 1.5 px border at half alpha as `[127, 192, 127]`
  against the filled box's `[127, 127, 127]`. Both backends agree.
- Fix: when the clamped border fills the box, draw the filled box (or
  give a zero-area inner rect zero coverage in `sd_round_box`'s caller
  on both backends).
- Gate: that arm, holding odd widths to the filled box too.
- **Done 2026-10-15** (`7be8970`): a zero-area inner rect covers nothing, on
  both backends. The parity arm gained a GPU-against-its-own-filled-box
  check, because the backends agreeing was the reason no gate saw it.

**T91.85 — R-close-7: the GPU backend's present is assumed paced.**
Found by the coordinator checking Phase G (T91.41). Group 4.
- Show: `scripts/present_rate.sh`'s GPU leg, built with `gpu` so the
  leg can run on one, and a fallback to software that skips (77) rather
  than passing. On Xephyr `:73` it fails at 106.4 presents a second
  against its 75.0 bound: FIFO waits for vblanks the server never sends.
- Fix: pacing does not rest on what a backend claims about its present.
  The display-interval deadline applies on every backend; on a truly
  vsynced swapchain it is redundant and harmless. `Backend::paced` goes
  or says what it now means.
- Gate: `present_rate.sh` green on both legs on Xephyr, rates printed;
  the software leg within its bound; `motion_present` green. The GPU leg
  once on the real desktop, if that can be done without disturbing the
  owner.
- **Built 2026-10-15** (`4aaa6d0`). The deadline on every backend, and
  `Backend::paced` removed: nothing else read it, and what it claimed
  was a property of the display server, not of the backend. On Xephyr
  the GPU leg went 110.7 → 59.5 presents a second, software stays at
  60.0, `motion_present` green; the injection (ask at once after a
  present) is red on both legs. **The real desktop could not be
  measured**: the one leg run there read 1.0 a second with and without
  the fix, because the monitors were in DPMS Off and FIFO waited about a
  second per present for a vblank; its setup check refused the run.
  That is worth knowing on its own: on a sleeping monitor a GPU window's
  loop blocks in its present (`app.quit` took 1.1 s there).

**T91.86 — R-close-8: the panic screen publishes the application's
accessibility tree.** The half of R-winit-1 that T91.37 left. Group 4.
- Show: `panic_queue.rs`, with `a11y`: under the screen,
  `Session::a11y_tree` names the application's buttons.
- Fix: a failed session publishes the screen's own tree (the title, the
  message, the location, the retry hint) and the window sends it on the
  frame that shows the screen.
- Gate: that test, with an accept direction: after R the application's
  tree is back.
- **Built 2026-10-15** (`b4be3af`). `recover::failure_tree`, and the
  screen's lines come from one list for the pixels and the tree, so the
  two cannot drift. The window's half, an adapter update on the failed
  frame, is not shown: `update_if_active` builds nothing without an
  assistive technology attached, and no headless test can make an
  adapter. Features: `fulgurite-shell/a11y` (with `truetype`, which
  `panic_queue` requires); the window's half is `fulgurite-winit/a11y`.

**T91.87 — R-close-9: `input.fill` loses a multi-line value's line
breaks.** Found by Phase I. Group 5.
- Show: `input.fill` of "one\ntwo" into a `TextArea` through `TestApp`;
  the value has no line break.
- Fix: fill sends a line ending (`\r\n`, `\r`, `\n`) as `Key::Enter`,
  as `Host::paste_with` already does when it types a paste as keys.
- Gate: that test, plus a single-line fill into a `TextInput`
  unchanged (the accept direction).
- **Built 2026-10-15** (`42e2899`). The test that should have caught it
  was R-agent-3's `fill_replaces_a_multi_line_value`, which set its
  starting value through the model and said why in a comment; it now
  writes that value with `TestApp::fill`. The read-back compares with
  the line endings normalised to `\n`. `input.type` still types a line
  break as `Event::Text`: one JSON character is one event there by its
  own rustdoc, and no finding names it.

## 3. Order and closes

```
A (incl. T91.59) ──▶ B ──▶ C ─┬▶ D
                              ├▶ E   (T91.28 before T91.25; T91.27 after T91.9)
                              └▶ F ──▶ T91.34 (after T91.30) ──▶ M
        G, H (T91.45 first), I, J, K: after B, in any order
        L: last of the review phases; it may add T91.70 onward
```

| group | phases | closes on | `just ci-verify` |
|---|---|---|---|
| 1 | A, B | T91.9, plus R-close-1 (T91.80) and D11/D12 | **`624eb5d` green**: 31 steps, 0 failed, 0 skipped, 2026-10-14. Two earlier runs were red: `7842061` on the scale-2 leg (R-scripts-gates-3 under Xephyr, then R-close-1 behind it), and `c5b079d` on two timing legs that ten standalone runs, four of them loaded, could not reproduce. |
| 2 | C, D | T91.23, plus T91.81 (D11 clip) | **`7aef4c8` green**: 31 steps, 0 failed, 0 skipped, 2026-10-15. The first run, `146de8f`, failed on the firmware headline (its 1% tolerance, after +592 B over the group) and on a ledger plant anchored on a row's text; both fixed in `8736350`/`7aef4c8`. |
| 3 | E, F | T91.33, T91.34's review document (R-wgpu-1..16), and T91.82 | **`48aed78` green**: 31 steps, 0 failed, 0 skipped, 2026-10-15. The first run, `e6416f3`, failed on a public rustdoc link to a private item (T91.30) and on two system-font tests missing from `fonts_masked.sh`'s list (T91.29). K91d fired: ties to even everywhere (T91.30). T91.83 (R-close-5) is measured and waits on a dependency decision. |
| 4 | G, H | T91.44, plus T91.85 (R-close-7) and T91.86 (R-close-8) | **`f08a4df` green**: 31 steps, 0 failed, 0 skipped, 2026-10-15. The first run, `1eaf902`, failed only `book`: T91.43 moved the hot-window fixture onto app.lss, and the chapter that includes it named three consts outside its anchor. Phase H is on `main` before M62 starts (§1.5). |
| 5 | I, J, K | T91.57, plus T91.87 (R-close-9) | **`322245b` green** on its first run: 31 steps, 0 failed, 0 skipped, 2026-10-15. The firmware headline was re-measured before the run (R-core-pass-6 shrank every firmware 204-320 B). |
| 6 | L | T91.58's review, and T91.70–T91.73 | **`976c407` green**: 31 steps, 0 failed, 0 skipped, 2026-10-15. Round 2 found 53 (14 S2 fixed here, 39 S3/S4 recorded as T91.74). The first two runs failed on dead test code and a role column (`2274b76`), then one intermittent live step each (`idle-count` at 4 wakes, read 1-2 standalone; the stranger plant, 3 of 3 standalone), and the stranger plant now says why it fails. |
| 7 | M | T91.60–T91.68, plus T91.84 (R-close-6) | **`3bb8bc5` green** on its first run: 31 steps, 0 failed, 0 skipped, 2026-10-15. All sixteen R-wgpu findings and R-close-6 fixed, each red then green on the RTX 4070 and under lavapipe. |

The SHA column is filled when a close is green. Each green close lands
on `main` (§1.5).

## 4. Decisions — DECIDED 2026-10-14

The owner took every recommendation. Each decision binds its own task.
The plan review then found mechanisms or limits that four of them
left unstated (D2, D3, D4, D5), and one decision that was missing
(D10). The amendments are marked in their rows.

| id | task | question | decided |
|---|---|---|---|
| D1 | T91.27 | Focus loss mid-composition: commit the provisional text, or cancel it? | **Commit.** Windows and GTK commit on blur. The user saw the text and moved on. |
| D2 | T91.30 | One rounding rule (half-up), re-recording every golden? | **Yes, in one commit.** The alternative is a rect and a rounded rect that disagree at scale 1.0. **Amended after the plan review:** half-up was rejected once, on measurement (2.6×). It is taken only within K91d. If K91d fires, the one rule is ties-to-even, which meets D2's purpose at no cost. The four `.ppm` goldens probably do not move; the tests that do are listed in T91.30. |
| D3 | T91.35 | Subscriptions: dedicated threads, or a larger pool? | **Dedicated threads.** A subscription never returns, so it never holds a task worker. **The mechanism** (from the plan review): a `long` field on `Job`, set by `diff_subscriptions`, with live threads bounded. |
| D4 | T91.42 | Row-template names in `include_lss!`: a const of template names, or W1010 at run time? | **The const.** Build-time errors are `.lss`'s claim (M61, K1). **Amended after the plan review:** it covers `Repeat` and `List`, as a new required Widget::ARENA_NAMES const with no default. `Dyn` is type-erased, so its row names stay with W1010; no compile-time const can name them. |
| D5 | T91.28 | The shaping mode: per run, or per widget? | **Per widget.** A document shaped one way and painted line by line another is the defect. **As built** (from the plan review): one rule per widget, in which the widget measures line by line with the same per-string decision paint makes. Carrying a widget-wide mode to paint would need a new `Cmd::Text` field or `Painter` method, and would re-open K81a (2.17×/3.63× against 1.5×). The owner may overrule this reading. |
| D6 | T91.16 | `Drag` after release: an `Ended` phase, or document take-before-feed? | **`Ended`**, which `take()` accepts once. The rustdoc already promises it. |
| D7 | T91.41 | Pacing for software presents: a display-interval deadline, or `pre_present_notify`? | **The deadline.** softbuffer has no vsync to lean on. |
| D8 | T91.48 | A `Labelled` label press: map it to the control's centre, or narrow the doc? | **Narrow the doc.** |
| D9 | T91.57 | The form fixture's tab `Either` and About tab: build them, or delete the claim? | **Delete the claim**, and the two book chapters that repeat it, in the same commit. |
| D11 | T91.81 | R-close-2, text drawn past a box shorter than it: clip the run to its rect, or damage its real ink? | **Clip.** Decided by the owner 2026-10-14. Ink outside a node's box is the underlying defect, and clipping makes the retention layer's existing claim true. |
| D12 | T91.3 | R-agent-7, a relayout between frames hides a stale leaf cache whose first visible frame is a later one: build oracle snapshots of the widgets, or document the limit? | **Document the limit.** Decided by the owner 2026-10-14. Widgets are not `Clone`, so snapshots would be a design change. The limit is stated in `shadow_check`'s and the audit's rustdoc, and `tests/shadow_masking.rs` pins it. |
| D10 | T91.43 | A saved `.lss` reaching an idle window: watch the file (`notify`, today only behind `hot`), or poll on a deadline? | **Poll, every 250 ms, only while `live_lss` is on**, which is dev builds only. No new dependency. The cost is bounded at 4 wakeups/s in `idle-count`. Added by the plan review and decided on the same terms as D1–D9; the owner may overrule it. **Held on loop-thread wakes since 2026-10-15** (T91.43): a poll checks the file without a frame, 243 wakes and 0 frames in 60 s. |

## 5. What this plan does not do

- **It re-derives no finding.** Claims, locations and scenarios live in
  `docs/results-review-26ff183.md`, and a correction goes there.
- **It does not batch fixes for speed.** The review's verification rate
  makes each red/green the only evidence a finding was real.
- **It does not touch M62–M64.** Those `.lss` plans stay queued. Phase H
  fixes defects in what M61 shipped. It lands on `main` before M62
  starts, and M62 builds on the result (§1.5).

## 6. What the review of this plan found (2026-10-14)

Five reviewers, one lens each: feasibility, the rigour of the showing
steps, order and coverage, the decisions, and cost and risk. Each
non-nit finding went to a skeptic told to refute it. **49 findings: 5
blocking, 37 should, 7 nits, 1 refuted.** Corrections are made in place
in the tasks named. This list is the record of what the first draft got
wrong.

**Blocking. The first draft's own showing steps were vacuous:**
- **T91.1** hid fonts through fontconfig, which nothing in the shell
  reads; `FontStack::system()` probes fixed paths. The "no face" run
  would have found DejaVu, passed, and been read as the finding. Now
  the run uses `unshare` and a tmpfs over `/usr/share/fonts`, with the
  emptiness and the skip count asserted.
- **T91.3** injected a container's missing mark. The audit repairs
  only leaf caches, so both arms would diverge alike and the task would
  have concluded "not real". The oracle's own `shadow_check` also
  re-lays out the live widgets, so "unattached" never meant "no
  relayout". Now:
  - the risk is restated as a stale leaf cache;
  - the injection shows on frame N+1;
  - there are three headless arms and a positive control;
  - "injection not exercised" is an allowed outcome;
  - Phase D no longer waits on it.
- **T91.33**'s hoist still built the scratches once per worker per
  frame, so the zero-allocation gate would have stayed red, and the
  likely next step was loosening it. Now the scratches live per worker
  on the `Canvas`.
- **T91.28** cited D5 ("per widget") while prescribing "per run", which
  is the defect itself. It was found by four reviewers independently.
  Now it uses one per-widget rule built without a paint channel, with
  K81a as a stop.

**Should. The decisions left their mechanisms unstated:**
- **D2.** Half-up was rejected once, on a measurement (2.6×). Now there
  is a kill rule, K91d, with a written fallback, and the oracles and
  docs the change moves are listed.
- **D3.** Nothing in `Job` told a subscription apart. Now there is a
  `long` field, a bound on live threads, and an injection.
- **D4.** `Dyn` cannot be named at compile time, and a defaulted const
  would let a wrapper drop names silently (M26 finding 9's shape). Now
  the const is required, and `Dyn` stays with W1010.
- **D1.** The platform IME never sees a blur inside the window and can
  re-deliver the committed text. Now the window resets the IME, with a
  late-`Commit` leg.
- **D7.** `motion_present` has no tick-driven animation, so it could
  not see the change. Now the quantity is presents per second of one.
- **D9.** Two book chapters repeat the deleted claim. They move in the
  same commit.
- **D10** was missing: T91.43 left "watch or poll" open.

**Should. Steps that could not run or could not fail:**
- T91.4: the 1,399 inputs are not committed, and the in-crate tests
  have no allocation ceiling.
- T91.7: `TestApp` cannot send the method, and `Bare` does not render.
- T91.8: a 64-bit host cannot overflow the sum.
- T91.9: no concrete sequence was named, and Backspace under a live
  preedit is the reachable panic.
- T91.37: there is no headless `panic-drive`, and Xephyr cannot raise a
  scale change.
- T91.43: the hot-window fixture has no `.lss`.
- T91.45: a marker in the binary would break K1's byte identity.
- T91.2: disjoint changes never exercise `dilate`, and `clip_to` is a
  bounding box.
- T91.16: the existing `Idle` assertion breaks under `Ended`.
- T91.19: per-node storage crosses K91a.
- T91.0: the checker's vocabulary rejected its own appendix.
- T91.34 and T91.58: colliding `T91.6x` ids, and no close owned their
  findings. Now they have reserved ranges, group 7, and a stop rule for
  T91.58.

**Order:**
- T91.59 moves the scale-2 and backend checks into Phase A.
- T91.45 goes first in Phase H.
- T91.28 comes before T91.25, and T91.27 after T91.9.
- Each green close lands on `main`, and Phase H lands before M62.

**Refuted:** that T91.34 must come before T91.30. T91.30 is gated by
software-only `pixel_snap` arms, and group 3 cannot close before
T91.34's bound question is answered.

## Appendix — every finding, its task and its status

Generated from the results doc's ids. `scripts/check_review_ledger.py`
(T91.0) will hold it to them.

<!-- ledger:start -->
| finding | severity | task | status | note |
|---|---|---|---|---|
| R-core-pass-1 / R-core-event-1 | S1 | — | fixed | `e999b32` |
| R-core-event-2 | S1 | — | fixed | `552212d` |
| R-shell-text-1 | S1 | — | fixed | `b1568f4` |
| R-core-pass-2 / R-core-data-2 | S2 | T91.18 | fixed | `1fcdd6f`; Save/Quit in a pumped island (0,0) → (1,1); the vacuous showcase test rebuilt in place |
| R-core-pass-3 | S2 | T91.11 | fixed | `6c04829` |
| R-core-pass-4 | S2 | T91.19 | fixed | `214fd15`; footer y 196 (Boundaries) vs 180 (Everything) → 180 both; scroller-side, NodeState 88 B; invalidation and grid layout inside their spread, 8 a side |
| R-core-style-1 | S2 | T91.30 | fixed | `0b4211d`; **K91d fired** (half-up 34.18 µs, biased half-up 29.75, against 29.55 ties-even), so ties to even everywhere; rect [10,11] vs rounded [11] at 10.5 → [10,11] both; gap row 10 → none |
| R-core-event-3 | S2 | T91.10 | fixed | `7531073`; also stops accesskit advertising Focus on a disabled node |
| R-core-event-4 | S2 | T91.9 | fixed | `df1f331` |
| R-core-event-5 | S2 | T91.9 | fixed | `c17f51c` |
| R-core-event-6 | S2 | T91.14 | fixed | `31919c7` |
| R-core-event-7 | S2 | T91.12 | fixed | `a1d342d`; the "later dividers" are PaneGrid's |
| R-core-data-1 | S1 (raised, §6) | — | fixed | `33b8051` |
| R-core-data-3 | S2 | T91.35 | fixed | `cc72adf`; a 20 ms timer beside two endless subscriptions on a 2-worker pool landed 0 times in 400 ms, 20 in flight → 19, 0; live long threads 32 of 32 over 40 stop-ignoring cycles, 8 refused; `--bin spawn` inside the parent's spread |
| R-core-data-4 | S2 | T91.23 | fixed | `eef44c2`; grown grid selected 998 under drawn 988 → 988; DataGrid's own half (999,0) → (999,1); scroll_offset clamped; both strategies |
| R-core-data-5 | S2 | T91.36 | fixed | `453fcd6`; spawn, cancel, then `reissuable()` listed [20, 21] → [21]; `Ledger::unsettled` takes the inbox epoch |
| R-macros-1 | S2 | T91.17 | fixed | `ff36368`; hidden enum drew ["WORDS","GO"], button 44x34 and a Tab stop → none, 0x0; hide-then-show equal under Boundaries and Everything |
| R-macros-3 | S2 | T91.17 | fixed | `424339e`; Fill share 398 → 800 of 800, gap 20 → 10 in a row and a wrap, grid cell (0,30) → (30,0); `ops::takes_space` reads the seed so an `Either` keeps its gap; firmware_interactive +612 B, stack cold +48 B |
| R-macros-4 / R-lss-2 | S2 | T91.42 | fixed | `654b278`; D4 decided. 5 of 6 template names refused before ("`#cell` names no node"), accepted after; a ScrollView forwarding `NONE` refuses `#scell` again; K1 identical, K2 showcase +37 → +70 ms of 100 |
| R-macros-5 | S2 | T91.18 | fixed | `5db8840`; click beside a toast hit the enum (2) → the content (1); `CURSOR` left the enum's seed, which `style_reads` then required |
| R-lss-1 | S2 | T91.4 | fixed | `5e77444` |
| R-lss-3 | S2 | T91.43 | fixed | `77f713e`, with the poll made frameless in `7f99e30`; a live host asked for no wake before; live leg on :73: `#value`'s hash unchanged 2 s after an edit with the poll disabled, changed with it; idle-count 243 loop-thread wakes / 60 s (bound 243), 0 frames; 487 and 239 while the poll was a deadline |
| R-shell-host-1 | S2 | T91.37 | fixed | `06e5fb5`; a tap after a panic with a finger down clicked 0 → 1, long-press deadline Some(500.0) → None |
| R-shell-host-2 / R-winit-2 | S2 | T91.37 | fixed | `0048a23`; the filter extracted in `48e19dc` (`panic_screen::while_failed`); ModifiersChanged and ScaleFactorChanged Swallow → Pass, unit-only (the live xdotool leg was not run; Xephyr cannot change scale) |
| R-winit-1 / R-shell-session-4 | S2 | T91.37 | fixed | `dc46684`; the replay half only: after R the menu hook ran [7, 7] → [], a screen reader's action 1 → 0; `Host::retry` empties the queue. The claim's other half, the application's a11y tree published under the screen, is R-close-8 (T91.86) |
| R-shell-raster-1 | S2 | T91.31 | fixed | `30ae996`; 21 px circle at half alpha, centre column 63 against 127 → 127; GPU centre column 15 px over 8 → 0 |
| R-shell-raster-2 | S2 | T91.33 | fixed | `f2ba44e`; worker code 224.00 allocations a frame (8 workers, 32 strips, full-height path) → 0.00; frame thread 25 of 25 |
| R-shell-raster-3 | S2 | T91.5 | fixed | `e66a995` |
| R-shell-text-2 | S2 | T91.28 | fixed | `06152e6`; red caret 27.73 px left of `dog` under Complex, green 2.00 (a bearing); K81a on Latin 1.04x, holds |
| R-shell-text-3 | S3 (lowered, §6) | T91.29 | fixed | `17a2719`; red `直` shaped as face 0's glyph 27873 from a fallback at index 2, green 27874 |
| R-shell-session-1 | S2 | T91.38 | fixed | `0a2ae31`; `input.paste` under `Recovering` with a panicking layout unwound out of the session → answered, `app.failure` set; `Crashing` still unwinds |
| R-shell-session-2 | S2 | T91.39 | fixed | `5bfa917`; a scratch crate at its own workspace root: `source_root` None → Some("."); the panic report's app frame found under `<cwd>/src/` |
| R-widgets-text-1 | S2 | T91.27 | fixed | panic half `39f66fd`; focus-loss half `49d9229` (red: range Some(11..14) kept after blur; green None). The window's IME reset is NOT CHECKED against IBus or fcitx |
| R-widgets-text-2 | S1 (raised, §6) | — | fixed | `17ff1aa` |
| R-widgets-text-3 | S2 | T91.24 | fixed | `7e2a8dd`; red "0.001" kept after an empty preedit, green "0.00" |
| R-widgets-text-4 | S2 | T91.25 | fixed | `ba92a92`; red 0 of 16 presses kept the grapheme whole (Selectable 0 of 4), green 16 of 16 (4 of 4) |
| R-widgets-other-1 | S2 | T91.46 | fixed | `2bf5d75`; the sweep's OptionList scrolled in a 60 px column: paint moved under a probe [optionlist] → [] |
| R-widgets-other-2 | S2 | T91.46 | fixed | `f801aa1`; padding-top 12: a release in painted row 0 chose 1 → 0; Chip padding-right 24: × press (clicks, removes) (1, 0) → (0, 1); Toast padding-right 40: × press left it shown → closed |
| R-widgets-other-3 | S2 | T91.21 | fixed | `9af59a1`; a Fixed(200) section's slider ended at 386 → 186 |
| R-widgets-other-4 | S2 | T91.47 | fixed | `4d0be42`; PageDown's shown month (2026, 9) → (2026, 10); 19 Sep + Down x2 → 19 Sep (blank lit) → 3 Oct; drive action added, DatePicker green both legs on :73 and red under its injection |
| R-widgets-other-5 | S2 | T91.47 | fixed | `3f44548`; Down x11 of twelve files chose h.rs → l.rs; a 16-option list's lit last row drawn None → inside its 150 px panel |
| R-agent-1 | S2 | T91.49 | fixed | `88b557e`; `#sheet > %0` over a two-cell row matched 3 nodes → the root; the DataGrid drive clicks `#d_datagrid_a > %1` (green both legs on :73; 15 matches under the injection) |
| R-agent-2 | S2 | T91.49 | fixed | `cf35798`; `fill("#nosuch")` Ok → Err(-32001); an unfocused field "" → "hello" |
| R-agent-3 | S2 | T91.49 | fixed | `a4e5990`; seven lines filled with "new" → "new\nfour\n…" and "not an editable field" → "new"; needed a clustered measurer to show |
| R-winit-3 | S2 | T91.15 | fixed | `164a24f` |
| R-winit-4 | S2 | T91.15 | fixed | `7ee177c`; shown by read count (3 -> 0), not timed |
| R-scripts-gates-2 | S2 | T91.52 | fixed | `8681d69`; 0 Buttons (role injected away) and a -32601 read-back both passed `live-gate` → "0 Button nodes, floor 5" rc 1 and "NOT CHECKED" rc 77 |
| R-scripts-gates-3 | S2 | T91.59 | fixed | `56da895`; scale-1 window green as the scale-2 leg, now refused by name |
| R-scripts-gates-4 | S2 | T91.59 | fixed | `0630bd3`; a software leg on the GPU and 0 drops were unread, now refused |
| R-tests-vacuous-1 | S2 | T91.2 | fixed | `843bd5c`; union deleted: 0 red, now 1600 px; dilate deleted: 0 red, now 753 px |
| R-core-pass-5 | S3 | T91.57 | fixed | `a16429b`; 34 lines of `probe`'s old doc removed from `content_absent`, merged into `probe`'s as its reason. Not as written: `Label` does override `probe`, at 26ff183 and at HEAD |
| R-core-style-2 | S3 | T91.30 | fixed | `0b4211d`; square gradient over 10.5–20.5 inked 11 rows against its rect's 10 → 10 |
| R-core-style-3 | S3 | T91.22 | fixed | `bae1182`; spacing -50 cascaded as written, no W1012, child at y -30 → repaired to 0, W1012 [spacing]; firmware_interactive +100 B |
| R-core-style-4 / R-shell-host-4 | S3 | T91.57 | fixed | `ba725bf`; `Recording(Scaled(sink))` → `Scaled(Recording(sink))` (retain, overlay), six → eleven provided, `Seed::reads`, "forwarding wrapper at 1.0" (shell, book), spec AMENDED; `Scaled`'s own docs were already fixed by `0b4211d` |
| R-core-event-8 | S3 | T91.13 | fixed | `763a8de` |
| R-core-data-6 | S3 | T91.36 | fixed | `9f1aa41`; one pump over 128 stale + 128 stopped popped 256 → 64 (bound `PER_FRAME`), more-deferred false → true; crossover drain rows inside the parent's range |
| R-core-data-7 | S3 | T91.36 | fixed | `e52c095`; `every` twice then `cancel`: 33 firings in 1 s → 0; tasks-demo's workaround removed |
| R-core-data-8 | S3 | T91.8 | fixed | `842b95f`, shown on i686 musl |
| R-macros-2 | S3 | T91.17 | fixed | `8b9b4d1`; vacuous: R-macros-1's defect left it green; now `Stage` fires (640 px² inked) |
| R-macros-6 | S3 | T91.20 | fixed | `bb2a1e1`; style_reads "Layers: declares unread [spacing]" and W1010 [] → per-axis mask; stack, wrap and grid now probed |
| R-macros-7 | S3 | T91.20 | fixed | `f57ae5d`; 0/50/50 at spacing 8 ended at 116 of 108 → 108 |
| R-lss-4 | S3 | T91.45 | fixed | `b39f510`; `lss_every_variant.lss` sets 62 of 62 values (15 roles, 8 cursors, 4 aligns, 3 overflows, 4 length forms, both bools, every setter); Danger/OnDanger swapped in `lss::role`: green before, rules 13 and 14 differ after |
| R-lss-5 | S3 | T91.44 | fixed | `220530f`; `padding: -4px 8px` compiled before, refused at 1:19 after; the negative font-size half was not established and is untouched |
| R-lss-6 | S3 | T91.44 | fixed | `b5698af`; a second block's `$gap` compiled (last wins) before, refused "defined twice (first at 1:11)" after |
| R-lss-7 | S3 | T91.44 | fixed | `f6745f6`; `../ui-lss/x.lss:1:17` before, `$DIR/tests/ui-lss/x.lss:1:17` after; the tally prints `examples/counter-window/app.lss:85:10` |
| R-shell-host-3 | S3 | T91.14 | fixed | `0377df2`; adds `LongPress::touch()` |
| R-shell-raster-4 | S3 | T91.6 | fixed | `aef9fe2` |
| R-shell-raster-5 | S3 | T91.31 | fixed | `2ebce72`; 2 px box with a 1 px border [63, 63] against the filled box's [127, 127] → equal; GPU regions 108 and 76 px over 8 → 0 |
| R-shell-raster-6 | S3 | T91.32 | fixed | `dc0da41`; 9 nested scopes inked 2116 px against the innermost's 1936 → 1936; 12 deep → 1444 of 1444 |
| R-shell-text-4 | S3 | T91.28 | fixed | `9ecf611`; red 10 of 21 carets outside the box or off the pen, green 0 |
| R-shell-text-5 | S3 | T91.29 | fixed | `1f10e47`; red 503 GPU pixels after `set_font` (RTX 4070) and an outline 3 px low after `set_stack`, green 0 and equal |
| R-shell-text-6 | S3 | T91.29 | fixed-unshown | `14f53ee`; no macOS face here. Shown on the candidate table (Helvetica regular = bold, red; (…, 0)/(…, 1), green), and the index mechanism on Noto Sans CJK |
| R-shell-session-3 | S3 | T91.43 | fixed | `0af58f0`; second-window and hot-library sessions drew the compiled sheet ([1,1,1]) before, the file and its save after; K3 0 symbols in a release window with a window table |
| R-widgets-text-5 | S3 | T91.26 | fixed | `4779cc4` (+ `310d75a`, comment); injection (insert path not committing) left the old test green, red on the rebuilt one: preedit Some(2..4) after typing |
| R-widgets-text-6 | S3 | T91.26 | fixed | `aca66b9`; red caret 4 in "****", green 2 |
| R-widgets-text-7 | S3 | T91.57 | fixed | `bac656d`; "No IME" placed in the M9 cut; "no blur event" corrected (`Event::Focus { gained: false }` since M57/A7); the commit still reads the focus bit, unchanged |
| R-widgets-other-6 | S3 | T91.48 | fixed | `3f06fd4`; a forward Tab re-entry then Right: vertical 0.5 → 0.5 before, 0.5 → 0.55 after; backward entry starts at the last divider |
| R-widgets-other-7 | S3 | T91.48 | fixed | `4823697`; D8, doc only: a label press on a `Labelled<Slider>` (0.25) set it to 1; the rustdoc says such a control is not one to label |
| R-agent-4 | S3 | T91.7 | fixed | `1896cf7` |
| R-agent-5 | S3 | T91.49 | fixed | `31d42a6`; a nested duplicate drew 0 → 1 W1011; `ui.lint` on the showcase 0.2 → 2.1 ms |
| R-agent-6 | S3 | T91.50 | fixed | `f8669e1`; a drip-fed refused connection open 3006 → 350 ms (bound 1000); 48 drip-fed refusals pinned 49 → 16 threads (`MAX_REFUSALS`) |
| R-agent-7 | S3 | T91.3 | decided-against | D12: a documented limit; shown real in `bcc4b03`, stated in `shadow_check`'s and the audit's rustdoc, pinned by `tests/shadow_masking.rs` |
| R-agent-8 | S3 | T91.54 | fixed | `49ac207`; a changing leg (one label flipped a frame): 1.00 → 0.00 allocs/`frame_done`, the journal's changes in one ring |
| R-winit-5 | S3 | T91.41 | fixed | `a4ae21d`; Spinner on software, Xephyr :73: 93.9 → 59.5 presents a second (bound 75.0); `just present-rate`. Its GPU accept leg was never run on a GPU (built without `gpu`, and its fallback exited 0); run, it failed at 110.7: R-close-7 (T91.85) |
| R-reload-1 | S3 | T91.40 | fixed | `e0391f5`; a swap refused by a second session's boot started the new build's step 0 1 time → 0; `Session::start_carried` (vtable appended; ABI stamp and `miri-reload` pass) |
| R-reload-2 | S3 | T91.40 | fixed | `8d02d4f`; the seam's types read from `session.rs`: undeclared, `A11yTree`'s accesskit field fails by name; 24 types classified, 1 third-party path declared; the claim corrected in `build.rs` and `docs/step4-hot-reload.md` |
| R-reload-3 | S3 | T91.57 | fixed | `14e9dea`; the module says `just miri-reload` runs `fixtures/miri-reload` (raw.rs, panic.rs) and nothing runs it under miri |
| R-reload-4 | S3 | T91.40 | fixed | `6207eea`; copies left after 5 (4 swapped, 1 refused): 5 → 2 |
| R-examples-1 | S3 | T91.57 | fixed | `cab4e20`; settled frame `None` (doc said `All`); a frame with one icon pressed: `All`, 100.0% of 1290×2796, and `None` with the press removed; results-glass.md row corrected |
| R-examples-2 | S3 | T91.51 | fixed | `0a63ed9`; three Button-demo presses then the Modal read "confirmed: 3" → "confirmed: 0" |
| R-examples-3 | S3 | T91.51 | fixed | `0694bca`; ten re-binds of one grid row: 40 → 0 allocations, a counting allocator in the showcase's own tests |
| R-examples-4 | S3 | T91.54 | fixed | `532747a`; a loop planted in app.rs: "markers found: []", ok → FAILED naming app.rs: EventLoop, run_app |
| R-examples-5 | S3 | T91.54 | fixed | `acd88cb`; `Repeat::observe`'s filter inverted (announces only the overrun row): ok → FAILED, announced [row 5] vs on screen [rows 0-4] |
| R-examples-6 | S3 | T91.57 | fixed | `7495659`; ci.yml runs no `just fixtures`; the local `just ci` does (via `check` → `test`) |
| R-examples-7 | S3 | T91.57 | fixed | `1a00d2b`; D9: claim, About type, buttons and no-op handlers deleted; nodes 21 → 18, every assertion holds; book containers.md → `Tabs`; plan-widgets T11.4 AMENDED |
| R-scripts-gates-1 / R-tests-vacuous-3 | S3 | T91.1 | fixed | `bfce90e`; 18 skip lines and 48 passes masked, now 0 skips and 11 named failures |
| R-scripts-gates-5 | S3 | T91.53 | fixed | `1c676bf`; a leak committed in HEAD^ (plant `default-crates-leak-in-parent`): delta 0, green → "moved by 4 against" the merge base |
| R-scripts-gates-6 | S3 | T91.53 | fixed | `e0a93f0`; fwq's sweep line reworded: 0 sweep lines read, rc 0 → "read 0 sweep lines, expected 4", rc 1 |
| R-scripts-gates-7 | S3 | T91.52 | fixed | `6e5d737`; a 50 ms stray wake (301 wakes / 15 s), an untoggled timer and a `--still` daemon (0 frames / 125 periods) all passed → each exits 1 |
| R-scripts-gates-8 | S3 | T91.45 | fixed | `3aba922`; renamed variable: exit 0 comparing a binary with itself before, exit 1 "linked sheet 'hand', not 'lss'" after; the marker is cargo's `build-script-executed` cfgs, not a `cargo:warning` (see T91.45) |
| R-scripts-gates-9 | S3 | T91.53 | fixed | `fe5d117`; `check_static_plants.sh` named the review's eight unplanted checks → 27 planted, 2 self-tests, 0 with neither |
| R-tests-vacuous-2 | S3 | T91.2 | fixed | `6081f88`; 578 of 578 label px uncovered, by name |
| R-docs-1 | S3 | T91.55 | fixed | `fc35f0b`; frame.md and damage.md said both steps mark the whole tree → a binding marks its node (T29.3), a split application's click marks its consumers (T29.6), an idle pump returns (T53.3) |
| R-docs-2 | S3 | T91.55 | fixed | `d2cfabc`; "PLANNED, not built" → AMENDED (built by M16, default since M34); the per-axis clause OPEN → DEFERRED on T16.9's own condition |
| R-docs-3 | S3 | T91.55 | fixed | `22ac2cf`; spec §7 AMENDED (no `fresh()`, no `Saved`; `save` returns a `Value`), and the five sites (inbox, spawn, `Button`, `PaintBox`, book events.md) |
| R-docs-4 | S3 | T91.56 | fixed | `ce38259`; `--headless` (an opening count to counter-window, so a window) removed; 5 → 10 crates; the queue → AGENT.md; the sample compiled in a scratch crate |
| R-docs-5 | S3 | T91.56 | fixed | `f89dd37`; 56 of 129 linked (73 unindexed) → 129 of 129; `check_docs_index.sh` in `just static`, red on the old index, plant `docs-index-missing` red by name |
| R-docs-6 | S3 | T91.55 | fixed | `af0f8c0`; 2.50 ms named as `threads`+`simd`, the default 19.73 ms beside it |
| R-core-pass-6 | S4 | T91.57 | fixed | `f492243`; doc line and `#[inline]` moved to `rect_of`; `hide_subtree` no longer inline: firmware_interactive .text −312 B, `just stack` green |
| R-core-data-9 | S4 | T91.57 | fixed | `6c3f975` |
| R-shell-host-5 / R-docs-8 | S4 | T91.57 | fixed | `a8209cc`; the three named sites and four more (desc, invalidate, event, input) put in their time beside the asserted 88 B / 84 B |
| R-shell-session-5 | S4 | T91.37 | fixed | `ae6a602`; documented, as planned; pinned: an answer under the screen is counted 0 (1 when well) and not back after R |
| R-winit-6 | S4 | T91.41 | fixed | `f7d0ec1`; `take_own`: a platform redraw after a resize left `must_present` true → spent |
| R-reload-5 | S4 | T91.40 | fixed | `c56e5ae`; a null tree's save: capacity-overflow panic in the loader → refused by the sentinel |
| R-examples-8 | S4 | T91.57 | fixed | `bfb8577`; counts → `stage::DEMOS` (65); `--press` default Divider (pressed=false) → Button by name (pressed=true); wake-gate exit 0 → 77 |
| R-docs-7 | S4 | T91.55 | fixed | `e819434`; 183 µs placed at T26.18, T26.17 #10's 4.04× cited |
| R-critic-1 | S2 (unverified) | T91.16 | fixed | `2c39bc8`; verified red first (take() after release None); D6's `DragPhase::Ended`, a public enum addition |
| R-close-1 | S2 | T91.80 | fixed | `8d1c5e7`; 2171 px stale, root 80x60 of 160x120 → 0 px; scale-2 leg green live |
| R-close-2 | S2 | T91.81 | fixed | `b77afeb`; D11 clip; 2,119 px stale → 0; both backends shown red alone (2,131 px outside); no golden or test moved; 3 showcase renders lose 5–6 px of out-of-rect ink |
| R-close-3 | S2 | T91.17 | fixed | `72d3eeb`; found building R-macros-2's gate; hidden button drew "GO" (256 px²) → nothing |
| R-close-4 | S2 | T91.82 | fixed | `7b0feb9`; a Fixed(200) area in a 400 px offer: end caret 393 past the box's 200, one line → 41, three lines painted and measured; both strategies |
| R-close-5 | S2 | T91.83 | measured | accepted as measured by the owner, 2026-11-12; profiled 2026-10-15: 59.5× at 100 KB (350.11 ms against 5.88), all 30 samples in fontdue's `finalize` per `append`; a deferred-finalize prototype reads 1.0×, but needs a fontdue change -- owner decision |
| R-close-6 | S4 | T91.84 | fixed | `7be8970`; 3 px box, 1.5 px border, half alpha: software [127,192,127], GPU [125,187,125] (38 px) against the filled box → equal on both |
| R-close-7 | S3 | T91.85 | fixed | `4aaa6d0`; Spinner on the GPU (RTX 4070) under Xephyr: 110.7 → 59.5 presents a second (bound 75.0), software 60.0; every backend on the deadline, `Backend::paced` removed; the leg builds with `gpu` and a fallback skips (77). The real desktop not measured (monitors in DPMS Off: 1.0 a second either way) |
| R-close-8 | S3 | T91.86 | fixed | `b4be3af`; under the panic screen the tree published [boom, count] → the screen's four lines, none of the application's; after R the application's is back. The window's adapter update on the failed frame is not shown (needs a live assistive technology) |
| R-close-9 | S3 | T91.87 | fixed | `42e2899`; found by Phase I (T91.49). `TestApp::fill` of seven lines (all three endings) into a `TextArea`: refused, got "onetwothree…" → the seven lines; a single-line fill unchanged |
| R-l-1 | S2 | T91.70 | fixed | `b1766c0`; two sibling repeaters' inner leaves: one id 0x8000200000000000, 8 distinct ids for 9 nodes → 9 for 9; a nested id sets bit 62, keeps the outermost container and mixes the path into the row field; top-level ids unchanged |
| R-l-2 | S2 | T91.70 | fixed | `776fcfd`; button under `#box { disabled }`: is_disabled false **and Focus advertised** (the static walk's sub-table hides the container, so the finding's "Focus already withheld" was wrong) → disabled, no Focus; agent `ui.resolve` disabled and `getAppliedStyles` state.disabled false → true |
| R-l-3 | S2 | T91.70 | fixed | `e34a4d2`; kept struct's `BTreeMap` saved {"a": 1}: restored {} with no line → {"a": 1}; a saved key a `deny_unknown_fields` struct refuses is dropped and named |
| R-l-4 | S2 | T91.70 | fixed | `4f69a6b`; full `TextInput<InlineText<6>>` select-all tint 40 px → 48 (six 8 px advances); `TextInput` takes a missing end edge from the run's width; firmware +12 B |
| R-l-5 | S2 | T91.70 | fixed | `4db406f`; RTL row's 10 px child y 30 → 0, a column's still mirrors (x 190 of 200); `Seed::align_vertical` from the derive, .rodata +0; row order reversal and a Host re-apply hook not built |
| R-l-6 | S2 | T91.73 | fixed | `8b5e958`; plant `lss-load-dropped-beside-reload` (hot-window's two `lss::load(` lines dropped): stayed green, credited to program.rs's prose and counter-window → red by name, 7 of 8 compared; coverage keyed on resolved paths and a code-level call |
| R-l-7 | S2 | T91.73 | fixed | `4596961`; plant `derive-attr-bare-ident` (`attributes(reload, value)`): `value 27 uses`, green → red by name; attribute syntax and `cfg_attr` only (app 289 → 29, tree 421 → 256 real uses) |
| R-l-8 | S2 | T91.72 | fixed | `af3f2f0`; two sibling clips and a nested pair wrote ids [c0, c0, c0, c1] → [c0, c1, c2, c3]; a counter apart from the depth |
| R-l-9 | S2 | T91.72 | fixed | `65feb99`; 45° square's start at canvas t 0.146 → 0.000 (bound 0.01), end 0.854 → 1.000; userSpaceOnUse from `GradAxis`; a 200x100 box's vector on the axis (cross ≤ 0.005) |
| R-l-10 | S2 | T91.71 | fixed | `f97ab50`; shown then hidden on the pinned face: 1 `Path` (124 elements) at the 0x0 node → 0; `paint` returns on a zero-area box, as Button since R-close-3 |
| R-l-11 | S2 | T91.71 | fixed | `40c4264`; 30 px line chart hovered: core `clamp` panic (min 0.0, max -9.5) → pill at [0, 225, 40, 244], from the box's left; it overhangs the right by 10 px |
| R-l-12 | S2 | T91.71 | fixed | `20edeb1`; 200x100 in a 100x100 box drew [-50, 0, 150, 100] unclipped → clip [0, 0, 100, 100]; glasswall `--shot` byte-identical |
| R-l-13 | S2 | T91.71 | fixed | `1981145`; 1920 px block at phase 0.9: bands [-48, 432, 912] → [-48, 432, 912, 1392, 1872], over [1332, 1452] 0 → 1 |
| R-l-14 | S2 | T91.71 | fixed | `6ac8a0a`; clickable selected chip: Label, no Click, toggled None → Button named "tag", Click handled by `on_click`, toggled True; roles.py says Button |
| R-l-15 | S3 | T91.74 | fixed | `479c6f68`; round 2 (agent-winit), 2026-11-12 |
| R-l-16 | S3 | T91.74 | fixed | `e8cb3707`; round 2 (agent-winit), 2026-11-12 |
| R-l-17 | S3 | T91.74 | fixed | `7c18c470`; session half not reproduced (already released), kept as a gate; round 2 (agent-winit), 2026-11-12 |
| R-l-18 | S3 | T91.74 | fixed | `59b00976`; only the byte gate was vacuous; round 2 (benches-fixtures), 2026-11-12 |
| R-l-19 | S3 | T91.74 | fixed | `0fc5763a`; round 2 (benches-fixtures), 2026-11-12 |
| R-l-20 | S3 | T91.74 | fixed | `e405532a`; round 2 (benches-fixtures), 2026-11-12 |
| R-l-21 | S3 | T91.74 | fixed | `fd0230ee`; round 2 (benches-fixtures), 2026-11-12 |
| R-l-22 | S3 | T91.74 | fixed | `3dcc98ad`; shown natively, miri run broken here; round 2 (benches-fixtures), 2026-11-12 |
| R-l-23 | S3 | T91.74 | fixed | `8af0aa49`; round 2 (book), 2026-11-12 |
| R-l-24 | S3 | T91.74 | fixed | `25ecd2cc`; round 2 (book), 2026-11-12 |
| R-l-25 | S3 | T91.74 | fixed | `1c7d211d`; round 2 (book), 2026-11-12 |
| R-l-26 | S3 | T91.74 | fixed | `3139f912`; check_attr_table holds both lists; round 2 (book), 2026-11-12 |
| R-l-27 | S3 | T91.74 | fixed | `556eaf55`; check_agent_methods holds the table; round 2 (book), 2026-11-12 |
| R-l-28 | S3 | T91.74 | fixed | `bfe0fb59`; round 2 (book), 2026-11-12 |
| R-l-29 | S3 | T91.74 | fixed | `622daffc`; round 2 (core), 2026-11-12 |
| R-l-30 | S3 | T91.74 | fixed | `401262f8`; +68 B .text per firmware; round 2 (core), 2026-11-12 |
| R-l-31 | S3 | T91.74 | fixed | `c60ff785`; round 2 (core), 2026-11-12 |
| R-l-32 | S3 | T91.74 | fixed | `17e47ef2`; round 2 (scripts), 2026-11-12 |
| R-l-33 | S3 | T91.74 | fixed | `ec3ea68a`; the first run was wrong too; round 2 (scripts), 2026-11-12 |
| R-l-34 | S3 | T91.74 | fixed | `f0994406`; fails on the GPU share only; round 2 (scripts), 2026-11-12 |
| R-l-35 | S3 | T91.74 | fixed | `6b758a22`; round 2 (scripts), 2026-11-12 |
| R-l-36 | S3 | T91.74 | fixed | `e0cca608`; round 2 (shell), 2026-11-12 |
| R-l-37 | S3 | T91.74 | fixed | `081ea562`; round 2 (shell), 2026-11-12 |
| R-l-38 | S3 | T91.74 | fixed | `e56ad850`; round 2 (shell), 2026-11-12 |
| R-l-39 | S3 | T91.74 | fixed | `39779d46`; round 2 (shell), 2026-11-12 |
| R-l-40 | S3 | T91.74 | fixed | `b22826ec`; round 2 (shell), 2026-11-12 |
| R-l-41 | S3 | T91.74 | fixed | `f34beb05`; round 2 (widgets), 2026-11-12 |
| R-l-42 | S3 | T91.74 | fixed | `314bff7c`; round 2 (widgets), 2026-11-12 |
| R-l-43 | S3 | T91.74 | fixed | `48ab7bea`; round 2 (widgets), 2026-11-12 |
| R-l-44 | S3 | T91.74 | fixed | `7f2d15e1`; round 2 (widgets), 2026-11-12 |
| R-l-45 | S4 | T91.74 | fixed | `fb8ffdbc`; round 2 (agent-winit), 2026-11-12 |
| R-l-46 | S4 | T91.74 | fixed | `62bd0a7a`, test corrected in 40f2d577; round 2 (agent-winit), 2026-11-12 |
| R-l-47 | S4 | T91.74 | fixed | `f9de2e55`; round 2 (benches-fixtures), 2026-11-12 |
| R-l-48 | S4 | T91.74 | fixed | `c9e75718`; round 2 (benches-fixtures), 2026-11-12 |
| R-l-49 | S4 | T91.74 | fixed | `c899f49b`; round 2 (benches-fixtures), 2026-11-12 |
| R-l-50 | S4 | T91.74 | fixed | `6754c910`; round 2 (book), 2026-11-12 |
| R-l-51 | S4 | T91.74 | fixed | `082cd818`; round 2 (book), 2026-11-12 |
| R-l-52 | S4 | T91.74 | fixed | `64660755`; round 2 (core), 2026-11-12 |
| R-l-53 | S4 | T91.74 | fixed | `f9727341`; round 2 (widgets), 2026-11-12 |
| R-wgpu-1 | S2 | T91.60 | fixed | `76f03a6`; the GPU side was wrong (floor..ceil is the canvas's module rule): the shader rounds the clip outward; clip rows 10/20, line column 79, text row 109: 64/64/46/90 px over 8 → 0 on RTX and llvmpipe; the line region's RTX baseline 4 → 0, bound 10 → 2 |
| R-wgpu-2 | S2 | T91.61 | fixed | `30ca9b0`; every region is built on a give-up; the later region's rect [30,60,220] → [220,30,30] |
| R-wgpu-3 | S2 | T91.62 | fixed | `af97b8c`; `Regions::push` rescans after a merge and settles a full set; overlapping pairs (three, LCG) 1, 2 → 0; partial vs full 1,544 px (software), 1,395 (GPU) → 0, 0; firmware +0; Select drive green on all six legs |
| R-wgpu-4 | S2 | T91.63 | fixed | `36f3149`; live on :73, the one-row `RoundedRect` injection: old gate green at 198 / 1,704 / 1,576 px under 1%; `gpu_compare.py` (total, per row, per column, `2b+2` over baselines of 0) red on all three, clean 0 / 0 / 0 green |
| R-wgpu-5 | S2 | T91.64 | fixed | `fd9d164`; B1 10% (2,400 px) over a measured 0 → `2b+2` = 2 px; specular+Fresnel off 1,016, Fresnel 676, highlight 355, inner shadow 2,201, saturation 180 px: green → red, RTX and llvmpipe |
| R-wgpu-6 | S2 | T91.65 | fixed | `f6a9da1`; GPU side wrong (canvas edge 33 px vs documented 31.4, GPU 28); FROSTED 1,080 px over 8 and 24 of 56 sigmas (4.5–32) red, worst 25 → 0 px at every case, worst 6, RTX and llvmpipe; `full_res_windows` |
| R-wgpu-7 | S3 | T91.66 | fixed | `ddf845d`; 1100×60 and 300×2100: GPU the page at 4 of 5 probes → all equal to the canvas, RTX and llvmpipe; atlas 2048² then 4096²; past the device's limit (32,769 / 16,385) still refused, no panic |
| R-wgpu-8 | S3 | T91.67 | fixed | `782df21`; headless(limit+1) and resize(limit+1): panicked → `None` and a clamp that draws; at the limit made; RTX (32,768) and llvmpipe (16,384) |
| R-wgpu-9 | S3 | T91.61 | fixed | `9a66098`; the same give-up frame again: resets +1, uploads +1 (1.44 MB; the review's 2 / 2.88 MB) → +0, +0; a changed set still resets once and draws; the line names the image atlas's 1024² |
| R-wgpu-10 | S3 | T91.68 | fixed | `83e2e76`; NaN width / NaN radius / inf width: gpu 5,980 / 1,200 / 5,980 px, cpu 0 → 0 / 0, RTX and llvmpipe |
| R-wgpu-11 | S3 | T91.65 | fixed | `eedee0b`; panels flush with the window: 360 / 2,280 / 600 px over 8, worst 30 / 53 / 30 → 0, worst 2 / 3 / 2; the GPU renormalises as the canvas does |
| R-wgpu-12 | S3 | T91.64 | fixed | `cd11676`; constant `in.local` and `scale` before `viewport`: 32/32 green → red (corners [127,127]; [0,20]); `in.local`, rect, scale, viewport read back exact on RTX and llvmpipe |
| R-wgpu-13 | S4 | T91.68 | fixed | `a6166b8`; rect ending at 20.001: masks 0 (a stale hit), column 20 gpu 0 vs canvas 250, 21 px over 8 → 1 mask, 0 px |
| R-wgpu-14 | S4 | T91.68 | fixed | `6572e42`; NaN / 0 horizontal: gpu 384 px, cpu 0; 0 and −2 diagonal: 404 on both → 0 on both (the canvas changed too) |
| R-wgpu-15 | S3 | T91.64 | fixed | `8657827`; empty readback: the two comparing tests green → "not the same size: 172800 and 0 bytes"; `read_rgba` reports a failed map |
| R-wgpu-16 | S4 | T91.64 | fixed | `0c57e1a`; shadow box ends at 109.75: baseline 54 → 0 on both, bound 110 → 2; `d < -2` injection 22 px green → 74 px red |

Not findings, tracked here so nothing drops. `check_review_ledger.py`
reads only the table above.

| item | task | status |
|---|---|---|
| cross-cutting risk 1: IME ordering with a stale preedit | T91.9 | real, fixed `7cc3e05` (Backspace under a live preedit panicked) |
| cross-cutting risk 2: a relayout hiding a stale leaf cache from the oracle | T91.3 | real, `bcc4b03`; the oracle's own relayout masks; not fixed |
| fulgurite-wgpu internals, unread | T91.34 | reviewed 2026-10-15: sixteen findings, R-wgpu-1..16, tasks T91.60–T91.68 |
| the critic's other unread surfaces | T91.58 | open |
| R-scripts-gates-R1 (refuted): a standing plant for `check_observe_inlining.sh` | T91.53 | optional, S4; **built** `ec19d92` (`#[inline(never)]` on Label's layout, red by name) |
<!-- ledger:end -->
