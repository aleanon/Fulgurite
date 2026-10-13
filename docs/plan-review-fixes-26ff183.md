# M91 — verifying and fixing what the 26ff183 review found

> **Written 2026-10-14** on branch `review-26ff183` at `d888d79`.
> **Not started**, except for the six findings already fixed (§0).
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
  - K91a: `Style` 84 B and `NodeState` 88 B at most (index D4).
  - K91b: `firmware_interactive` +1,000 B per task (K4). Check with
    `just firmware-delta <parent>`.
  - K91c: any change to emitted layout code runs `just stack` (M85's
    lesson).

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

The phases close in six groups. Each group closes on a green
`just ci-verify <sha>` for the commit that closes it, and its row in §3
cites that SHA (AGENT.md: a milestone is not done until then).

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
- Fix: add `scripts/check_review_ledger.py` to `just static`. It checks
  that every finding id in `docs/results-review-26ff183.md` appears
  exactly once in this plan's appendix, with a status from {open, fixed
  `<sha>`, not reproduced, measured, decided against, owner}.
- Gate: a planted self-test in `scripts/selftest/`, per M43, with both
  directions: a missing id is refused, and the real ledger is accepted.

**T91.1 — font-dependent tests stop passing without a font**
(R-scripts-gates-1 / R-tests-vacuous-3).
- Show: run the ~13 named tests with no system face (fontconfig pointed at an empty
  config). They pass, which is the finding.
- Fix:
  - Move each test to the committed pinned face
    (`tests/fonts/pinned.rs`).
  - Correct the justfile's claim that only `font_discovery` needs a
    font.
  - Make a bare `cargo test -p fulgurite-shell` print how many tests
    `truetype` compiled out, so the silence of finding 2 in §0 becomes
    a number.
- Gate: the same no-face run; every test now runs and passes.

**T91.2 — damage tests that cannot see the union**
(R-tests-vacuous-1, R-tests-vacuous-2).
- Show:
  - Delete the ring-union loop, then the trailing `dilate`. Both buffer
    age > 1 tests stay green.
  - Discard the "damage covers what moved" probe. It stays green.
- Fix:
  - Make the newer and older frames' changes spatially disjoint.
  - Assert the age-3 damage differs from the newest frame's alone.
  - Add a glass arm at age 3.
  - Assert the moved label's rect is contained in the damage.
- Gate: each injection above goes red; restored, green.

**T91.3 — is the shadow oracle blind while the agent is attached?**
(R-agent-7, and the critic's second cross-cutting risk.)
- Show:
  - Re-introduce a known missing-mark defect, such as R-core-event-2's
    `consumed.push` removal.
  - Run the shadow-oracle sweep twice: with the agent attached and
    without it.
  - The risk is real if only the unattached run diverges.
- Fix, if real: the audit restores only what its probe disturbed
  rather than re-running `layout` on every live leaf, or the sweep runs
  unattached.
- Measure: the audit's per-frame cost before and after, 8 runs a side.
- Gate: the injection is caught by the sweep as CI runs it.
- **Phase D depends on this.** Its Boundaries fixes are verified
  through the oracle.

### Phase B — crashes and hostile input

**T91.4 — `.lss` parser loops to OOM on `!` inside parentheses** (R-lss-1).
- Show: parse `width: fixed(12px !important)` under a 2 s timeout and a
  64 MiB allocation ceiling. Both are exceeded.
- Fix: the argument loop stops on `Bang`, and any loop iteration that
  does not advance `pos` bumps it.
- Gate:
  - The input, plus the fuzz run's 1,399, go into `REFUSED`, each
    refused at a `line:col`.
  - A bounded fuzz arm runs in `just test`.

**T91.5 — a 35-byte GIF allocates 17 GB** (R-shell-raster-3, `image`).
- Show: a counting allocator records the largest request against the
  268 MB limit.
- Fix: `too_large(w, h, 1)` before the canvas allocation, as
  `decode_png` does.
- Gate: the counting-allocator test, run with `--features image`.

**T91.6 — an inverted shadow rect panics in `f32::clamp`** (R-shell-raster-4).
- Show: through `wire::decode` or raw `cmds`, on both backends. The GPU
  arm needs an adapter, or exits 77 per M43.
- Fix: `max(0).min(half)` on both backends.

**T91.7 — `ui.regionHash` with x0 > x1 panics** (R-agent-4).
- Show: through `TestApp`, which has no `catch_unwind`.
- Fix: reply -32602 with a sentence.
- Gate: an arm in `hostile.rs`.

**T91.8 — `wire::decode` range sums overflow on 32-bit** (R-core-data-8).
- Show: a crafted buffer under `--target i686-unknown-linux-gnu`, if
  the toolchain declares it (`check_toolchain_targets.sh`). Otherwise,
  a unit test on the arithmetic with `u32` sums.
- Fix: `checked_add`.

**T91.9 — IME and paste ordering, and the cross-cutting panic risk**
(R-core-event-4, R-core-event-5, and the critic's first risk.)
- Show:
  - `post(Text('a'))` then `Commit("b")` gives "ba".
  - `post(Tab)` then `Commit("c")` lands in the old field.
  - A field disabled after focusing accepts "XY".
  - Then the critic's risk: a queued event replaces a field's text, an
    out-of-order Preedit arrives, and the result must not be a panic.
    Since `39f66fd` a `set_str` drops the range; the risk is a
    *queued* edit that does not go through `set_str`.
- Fix: drain the queue before `compose` and `paste_taken_with`, or queue
  them in order with the events; and one `live_focus` check shared by
  `compose`, `paste_taken_with` and `copy`.
- Gate: each sequence, through a `Host`.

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
- Show: feed `PointerUp`, then `take()`; the answer is None.
- Fix: decision D6.
- Gate: `a_release_ends_the_drag_but_does_not_drop` asserts `take()`
  after the release.

### Phase D — layout and invalidation completeness

Verified under **both** strategies, and through the oracle that T91.3
leaves able to see.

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

**T91.19 — the relayout boundary ignores `fill_span`** (R-core-pass-4).
- Show: a FILL `ScrollView` whose viewport changes under loose limits.
  The footer's rect differs between `Boundaries` and `Everything`.
- Fix: fold `fill_span` into the skip key.
- Measure: `cascade_deep` and the frame arm, 8 runs a side, because
  this is the derive's hot path.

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
- Fix: `offset(viewport)` and `reachable_rows()` in `Repeat::hit` and
  in DataGrid's PointerDown.

**Close group 2: Phases C and D.**

### Phase E — text editing and shaping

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
- **Decision D1 first.**
- Show: Preedit("abc"), click another field; "abc" stays in the first.
- Fix: per D1, on `Event::Focus{gained:false}` in TextInput, TextArea
  and NumberInput.

**T91.28 — measure and paint shape differently**
(R-shell-text-2, R-shell-text-4).
- Show:
  - Under Complex, the caret before "dog" is at 329.77 and the glyph is
    painted at 355.
  - Under Basic, the end caret lies past the measured box.
- Fix:
  - Decide the shaping mode once per run, and use it for both measure
    and paint (D5).
  - Basic clusters take the pen, rebuilt as `extent_by` does, not the
    floored ink origin.
- Gate:
  - Painted-caret parity at both modes, measured from pixels as
    `ime_area.rs` does.
  - `basic_placements.rs` stays byte-identical.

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

### Phase F — raster fidelity and GPU parity

**T91.30 — one rounding rule for every snapped path**
(R-core-style-1, R-core-style-2).
- **Decision D2 first.**
- Show:
  - `rect([0,10.5,40,11.5])` inks 2 rows, and `[0,11.5,40,12.5]` inks
    1.
  - A gradient fills outside its snapped border at `.5` edges.
  - Inject either rounding into `pixel_snap.rs` and `fractional_ink.rs`;
    both stay green, which is the gate finding.
- Fix:
  - One function for `rect`, `rounded_rect`, `stroked_rect`,
    `text_spaced` and `gradient`.
  - `nearest`'s rustdoc corrected.
- Gate: `pixel_snap.rs` arms for `Painter::rect` at even and odd
  half-pixel y, a rect and a rounded rect sharing an edge, and a
  gradient.
- **The one task allowed to re-record goldens** (§1.4).

**T91.31 — double-blended columns** (R-shell-raster-1, R-shell-raster-5).
- Show: a translucent 21 px circle's centre column reads 63 against
  neighbours at 127. A narrow stroked rect reads `[127,63,144,63,127]`.
- Fix: the second range starts at `max(right, min(x1, left))`.
- Gate: `gpu_parity` arms at those sizes.

**T91.32 — a ninth nested clip is dropped** (R-shell-raster-6).
- Show: 9 nested clips; content paints outside the ninth.
- Fix: intersect into the top slot.
- Gate: `clip_depth.rs`, whose comment calls dropping "conservative",
  asserts containment at depth 9 and 12.

**T91.33 — banded frames allocate scratch per strip** (R-shell-raster-2,
`threads`).
- Show: `alloc_gate_threads.rs` with a Path in its scene; 128 extra
  allocations per frame at 1080p.
- Fix: hoist `PathScratch` and `GlassScratch` above the strip loop.
- Gate: the extended scene, red then green.

**T91.34 — review the unread GPU internals.**
- About 2,000 of `fulgurite-wgpu`'s 2,629 lines were never read: collect,
  glyphs, image_slot, submit, the glass splits, gradients, the path
  mask, and its parity, alloc and shader tests.
- Method: a focused review in the M38/M91 shape, run against T91.30's
  rounding rule. Two questions lead:
  - does the GPU snap hairlines and shared edges as the software does
    after T91.30;
  - can `gpu-parity`'s bound see a one-row disagreement? Inject one and
    print the measured difference beside the bound.
- Findings join this plan as T91.6x, through the same protocol.
- Needs an adapter. Without one, the arm exits 77 per M43.

**Close group 3: Phases E and F.**

### Phase G — tasks, reload and panic recovery

**T91.35 — subscriptions can occupy every worker** (R-core-data-3).
- **Decision D3.**
- Show: two never-returning subscriptions on a 2-worker pool; a timer
  never fires, and `waitSettled` never settles.
- Fix: per D3.

**T91.36 — inbox and timers** (R-core-data-5, R-core-data-6,
R-core-data-7).
- Show:
  - Spawn, cancel, then `reissuable()` lists the cancelled job.
  - A stopped producer looping tightly stretches one drain past
    `PER_FRAME` pops.
  - `every` twice then `cancel` leaves one timer firing.
- Fix:
  - Carry the epoch into `unsettled`.
  - Count every pop toward the cap.
  - Replace a duplicate (kind, key), and remove tasks-demo's
    workaround.
- R-core-data-6 is perf. The drain arm is measured 8 runs a side.

**T91.37 — the panic screen's leftovers** (R-shell-host-1,
R-shell-host-2 / R-winit-2, R-winit-1 / R-shell-session-4,
R-shell-session-5).
- Show, each through `panic-drive`'s headless half where it can be:
  - a touch held across a panic, then R; later taps do nothing;
  - Ctrl released under the screen, then R; "v" pastes;
  - a scale change under the screen;
  - two tray clicks under the screen replay after R;
  - a request answer delivered while failed vanishes without a word.
- Fix:
  - `recover_from_panic` resets `primary_touch`, `touch_spent` and
    `long_press`.
  - ModifiersChanged and ScaleFactorChanged pass through, or both are
    re-read on retry.
  - Menu and A11y events are refused while failed, and `retry` clears
    the queue.
  - Dropping answers is documented.
- The agent part of R-winit-1 was refuted (`input.*` is refused while
  failed). It is not re-fixed.

**T91.38 — the agent's `input.paste` runs app code unguarded**
(R-shell-session-1).
- Show: an `input.paste` arm in `agent_panic.rs`; the process exits 101
  instead of showing the screen.
- Fix: route through `run_guarded`.

**T91.39 — `source_root` is None at a workspace root** (R-shell-session-2).
- Show: a fixture crate whose `main.rs` is `src/main.rs`, relative.
- Fix: treat a leading `src/` as root `.`.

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

**T91.41 — presentation pacing** (R-winit-5, R-winit-6).
- Show:
  - A tick-driven animation on the software backend presents back to
    back; count presents per second.
  - One extra present after a resize.
- Fix:
  - Treat software as unpaced, with a deadline (D7).
  - Fix the `&&` short-circuit.
- Measure: `motion_present`'s numbers before and after.

### Phase H — `.lss`

**T91.42 — names that exist only in a row template are refused at build**
(R-macros-4 / R-lss-2).
- **Decision D4.**
- Show: `#cell { width: fill }` on `Repeat<Row>` is a build error saying
  "names no node".
- Fix: per D4.
- Gate: a `.stderr` pin for the refused direction, and a compiling
  sheet for the accepted one. Remove the showcase's kind-selector
  workaround.

**T91.43 — a saved `.lss` reaches neither an idle window nor a hot or
second one** (R-lss-3, R-shell-session-3).
- Show: save `app.lss`; nothing changes until the pointer moves. Then
  `hot::boot` and `OpenProgram::session` skip `live_lss`.
- Fix:
  - Watch the file, or poll on a `WaitUntil` deadline.
  - Liveness becomes part of building a session.
- Gate: headless for the deadline; the live leg in `hot-window-drive`.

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

**T91.45 — `.lss` parity gates** (R-lss-4, R-scripts-gates-8).
- Show:
  - Swap `Danger` and `OnDanger` in the lowering; parity stays green.
  - Rename the env var K1 reads; it compares a sheet with itself.
- Fix:
  - A sheet using every enum variant and every role.
  - A distinguishable marker in the lss build.
- Gate: both injections go red.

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

**T91.47 — picker keyboards** (R-widgets-other-4, R-widgets-other-5).
- Show:
  - PageDown on a DatePicker leaves the month unchanged.
  - Arrow keys stop at FilePicker's eighth file, and OptionList's
    highlight leaves the view.
- Fix:
  - PageUp/PageDown, and arrows past the edge, call `shift_month`.
  - Scroll with the lit item.
- Gate: single-widget drives, after warning the owner.

**T91.48 — PaneGrid and Labelled** (R-widgets-other-6, R-widgets-other-7).
- Show:
  - Re-entering PaneGrid by Tab starts at divider 2.
  - `Labelled<Slider>`: a label click sets the slider to its maximum.
- Fix:
  - A `Focus{gained}` arm, as RangeSlider has.
  - Map a label press to the control's centre, or correct the doc
    (D8).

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

**T91.50 — refusal threads are unbounded** (R-agent-6).
- Show: a drip-feeding loopback client holds a refusal thread past any
  wall-clock bound.
- Fix: a deadline per connection, and a cap on refusal threads.
- The "holds a slot" part was refuted and is not fixed.

**T91.51 — showcase** (R-examples-2, R-examples-3).
- Show:
  - The veils' "confirmed" counts every button press.
  - The DataGrid bind allocates 4 Strings per row per frame: an
    `alloc_gate`-style count.
- Fix:
  - A separate counter.
  - `format_into`.

### Phase J — gate hygiene

**T91.52 — live gates check their own setup** (R-scripts-gates-2, -3,
-4, -7).
- Show, each by its own injection:
  - zero Buttons passes `ui_check`;
  - a read-back error passes "presented";
  - D6 at scale 1 passes;
  - a software leg on the GPU backend passes;
  - drop20 with 0 drops passes;
  - idle-count's window phases assert nothing.
- Fix:
  - Floors.
  - "Not checkable" exits 77.
  - `shot['scale'] == 2.0`.
  - A backend line per leg.
  - `tried >= 4`.
  - Bounds for idle-count, or remove it from `live`.
- Each injection goes red.

**T91.53 — static gates** (R-scripts-gates-5, -6, -9; optionally the
refuted R-scripts-gates-R1).
- Show:
  - A crate leak in a non-closing commit passes K2.
  - A reworded fixture line makes `just stack` read 0 lines and pass.
  - Eight static checks have no planted self-test.
- Fix:
  - Compare against the milestone base.
  - Require at least 4 lines.
  - Plants for the eight, or correct AGENT.md's claim.
  - The standing plant for `check_observe_inlining.sh` is optional
    (S4).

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

**T91.56 — the two READMEs** (R-docs-4, R-docs-5).
- Remove `--headless`, list all ten crates, and point the work queue at
  AGENT.md.
- Regenerate `docs/README.md`, and add a static check that it indexes
  every `docs/*.md`, with a plant.

**T91.57 — rustdoc and example docs** (R-core-pass-5, R-core-pass-6,
R-core-style-4 / R-shell-host-4, R-core-data-9, R-widgets-text-7,
R-reload-3, R-shell-host-5 / R-docs-8, R-examples-1, R-examples-6,
R-examples-7, R-examples-8).
- Each sentence is corrected against the code it describes.
- R-core-style-4 first. Following that doc would re-introduce R1-F1.
- R-examples-1: measure a frame that changes, and correct
  `results-glass.md`.
- R-examples-7: decision D9.

**Close group 5: Phases I, J and K.**

### Phase L — what the review never read

**T91.58 — a second review over the critic's unread list**, except
wgpu, which is T91.34. The list:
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
- New findings join as T91.6x and go through §1.

**Close group 6: Phase L, and any T91.6x it produced.**

## 3. Order and closes

```
A ──▶ B ──▶ C ─┬▶ D        (D needs T91.3's oracle)
               ├▶ E
               └▶ F ──▶ T91.34 (needs T91.30's rule)
       G, H, I, J, K: after B, in any order
       L: last; it may add tasks
```

| group | phases | closes on | `just ci-verify` |
|---|---|---|---|
| 1 | A, B | T91.9 | — |
| 2 | C, D | T91.23 | — |
| 3 | E, F | T91.34 | — |
| 4 | G, H | T91.45 | — |
| 5 | I, J, K | T91.57 | — |
| 6 | L | T91.58 and its T91.6x | — |

The SHA column is filled when a close is green.

## 4. Decisions for the owner

Each decision blocks only its own task. The rest of the plan proceeds.

| id | task | question | recommendation |
|---|---|---|---|
| D1 | T91.27 | Focus loss mid-composition: commit the provisional text, or cancel it? | **Commit.** Windows and GTK commit on blur. The user saw the text and moved on. |
| D2 | T91.30 | One rounding rule (half-up) re-records every golden. Accept? | **Yes, in one commit.** The alternative is a rect and a rounded rect that disagree at scale 1.0. |
| D3 | T91.35 | Subscriptions: dedicated threads, or a larger pool? | **Dedicated threads.** A subscription never returns, so it should never hold a task worker. |
| D4 | T91.42 | Row-template names in `include_lss!`: check them against a const of template names, or leave them to W1010 at run time? | **The const.** Build-time errors are `.lss`'s whole claim (M61, K1). |
| D5 | T91.28 | The shaping mode decided per run or per widget? | **Per widget.** A document shaped one way and painted line by line another is the defect. |
| D6 | T91.16 | `Drag` after release: an `Ended` phase `take()` accepts once, or document take-before-feed? | **`Ended`.** The rustdoc already promises it. |
| D7 | T91.41 | Pacing for software presents: a display-interval deadline, or `pre_present_notify`? | **The deadline.** softbuffer has no vsync to lean on. |
| D8 | T91.48 | `Labelled` a label press: map it to the control's centre, or narrow the doc? | **Narrow the doc**, unless a `Labelled<Slider>` is wanted. |
| D9 | T91.57 | The form fixture's tab `Either` and About tab: build them, or delete the claim? | **Delete the claim.** |

## 5. What this plan does not do

- **It re-derives no finding.** Claims, locations and scenarios live in
  `docs/results-review-26ff183.md`, and a correction goes there.
- **It does not batch fixes for speed.** The review's verification rate
  makes each red/green the only evidence a finding was real.
- **It does not touch M62–M64.** Those `.lss` plans stay queued. Phase H
  fixes defects in what M61 shipped, and M62 builds on the result.

## Appendix — every finding, its task and its status

Generated from the results doc's ids. `scripts/check_review_ledger.py`
(T91.0) will hold it to them.

<!-- ledger:start -->
| finding | severity | task | status |
|---|---|---|---|
| R-core-pass-1 / R-core-event-1 | S1 | — | fixed `e999b32` |
| R-core-event-2 | S1 | — | fixed `552212d` |
| R-shell-text-1 | S1 | — | fixed `b1568f4` |
| R-core-pass-2 / R-core-data-2 | S2 | T91.18 | open |
| R-core-pass-3 | S2 | T91.11 | open |
| R-core-pass-4 | S2 | T91.19 | open |
| R-core-style-1 | S2 | T91.30 | open |
| R-core-event-3 | S2 | T91.10 | open |
| R-core-event-4 | S2 | T91.9 | open |
| R-core-event-5 | S2 | T91.9 | open |
| R-core-event-6 | S2 | T91.14 | open |
| R-core-event-7 | S2 | T91.12 | open |
| R-core-data-1 | S1 (raised, §6) | — | fixed `33b8051` |
| R-core-data-3 | S2 | T91.35 | owner (D3) |
| R-core-data-4 | S2 | T91.23 | open |
| R-core-data-5 | S2 | T91.36 | open |
| R-macros-1 | S2 | T91.17 | open |
| R-macros-3 | S2 | T91.17 | open |
| R-macros-4 / R-lss-2 | S2 | T91.42 | owner (D4) |
| R-macros-5 | S2 | T91.18 | open |
| R-lss-1 | S2 | T91.4 | open |
| R-lss-3 | S2 | T91.43 | open |
| R-shell-host-1 | S2 | T91.37 | open |
| R-shell-host-2 / R-winit-2 | S2 | T91.37 | open |
| R-winit-1 / R-shell-session-4 | S2 | T91.37 | open |
| R-shell-raster-1 | S2 | T91.31 | open |
| R-shell-raster-2 | S2 | T91.33 | open |
| R-shell-raster-3 | S2 | T91.5 | open |
| R-shell-text-2 | S2 | T91.28 | open |
| R-shell-text-3 | S3 (lowered, §6) | T91.29 | open |
| R-shell-session-1 | S2 | T91.38 | open |
| R-shell-session-2 | S2 | T91.39 | open |
| R-widgets-text-1 | S2 | T91.27 | fixed `39f66fd`; focus-loss half open, T91.27 |
| R-widgets-text-2 | S1 (raised, §6) | — | fixed `17ff1aa` |
| R-widgets-text-3 | S2 | T91.24 | open |
| R-widgets-text-4 | S2 | T91.25 | open |
| R-widgets-other-1 | S2 | T91.46 | open |
| R-widgets-other-2 | S2 | T91.46 | open |
| R-widgets-other-3 | S2 | T91.21 | open |
| R-widgets-other-4 | S2 | T91.47 | open |
| R-widgets-other-5 | S2 | T91.47 | open |
| R-agent-1 | S2 | T91.49 | open |
| R-agent-2 | S2 | T91.49 | open |
| R-agent-3 | S2 | T91.49 | open |
| R-winit-3 | S2 | T91.15 | open |
| R-winit-4 | S2 | T91.15 | open |
| R-scripts-gates-2 | S2 | T91.52 | open |
| R-scripts-gates-3 | S2 | T91.52 | open |
| R-scripts-gates-4 | S2 | T91.52 | open |
| R-tests-vacuous-1 | S2 | T91.2 | open |
| R-core-pass-5 | S3 | T91.57 | open |
| R-core-style-2 | S3 | T91.30 | open |
| R-core-style-3 | S3 | T91.22 | open |
| R-core-style-4 / R-shell-host-4 | S3 | T91.57 | open |
| R-core-event-8 | S3 | T91.13 | open |
| R-core-data-6 | S3 | T91.36 | open |
| R-core-data-7 | S3 | T91.36 | open |
| R-core-data-8 | S3 | T91.8 | open |
| R-macros-2 | S3 | T91.17 | open |
| R-macros-6 | S3 | T91.20 | open |
| R-macros-7 | S3 | T91.20 | open |
| R-lss-4 | S3 | T91.45 | open |
| R-lss-5 | S3 | T91.44 | open |
| R-lss-6 | S3 | T91.44 | open |
| R-lss-7 | S3 | T91.44 | open |
| R-shell-host-3 | S3 | T91.14 | open |
| R-shell-raster-4 | S3 | T91.6 | open |
| R-shell-raster-5 | S3 | T91.31 | open |
| R-shell-raster-6 | S3 | T91.32 | open |
| R-shell-text-4 | S3 | T91.28 | open |
| R-shell-text-5 | S3 | T91.29 | open |
| R-shell-text-6 | S3 | T91.29 | open |
| R-shell-session-3 | S3 | T91.43 | open |
| R-widgets-text-5 | S3 | T91.26 | open |
| R-widgets-text-6 | S3 | T91.26 | open |
| R-widgets-text-7 | S3 | T91.57 | open |
| R-widgets-other-6 | S3 | T91.48 | open |
| R-widgets-other-7 | S3 | T91.48 | open |
| R-agent-4 | S3 | T91.7 | open |
| R-agent-5 | S3 | T91.49 | open |
| R-agent-6 | S3 | T91.50 | open |
| R-agent-7 | S3 | T91.3 | open |
| R-agent-8 | S3 | T91.54 | open |
| R-winit-5 | S3 | T91.41 | open |
| R-reload-1 | S3 | T91.40 | open |
| R-reload-2 | S3 | T91.40 | open |
| R-reload-3 | S3 | T91.57 | open |
| R-reload-4 | S3 | T91.40 | open |
| R-examples-1 | S3 | T91.57 | open |
| R-examples-2 | S3 | T91.51 | open |
| R-examples-3 | S3 | T91.51 | open |
| R-examples-4 | S3 | T91.54 | open |
| R-examples-5 | S3 | T91.54 | open |
| R-examples-6 | S3 | T91.57 | open |
| R-examples-7 | S3 | T91.57 | open |
| R-scripts-gates-1 / R-tests-vacuous-3 | S3 | T91.1 | open |
| R-scripts-gates-5 | S3 | T91.53 | open |
| R-scripts-gates-6 | S3 | T91.53 | open |
| R-scripts-gates-7 | S3 | T91.52 | open |
| R-scripts-gates-8 | S3 | T91.45 | open |
| R-scripts-gates-9 | S3 | T91.53 | open |
| R-tests-vacuous-2 | S3 | T91.2 | open |
| R-docs-1 | S3 | T91.55 | open |
| R-docs-2 | S3 | T91.55 | open |
| R-docs-3 | S3 | T91.55 | open |
| R-docs-4 | S3 | T91.56 | open |
| R-docs-5 | S3 | T91.56 | open |
| R-docs-6 | S3 | T91.55 | open |
| R-core-pass-6 | S4 | T91.57 | open |
| R-core-data-9 | S4 | T91.57 | open |
| R-shell-host-5 / R-docs-8 | S4 | T91.57 | open |
| R-shell-session-5 | S4 | T91.37 | open |
| R-winit-6 | S4 | T91.41 | open |
| R-reload-5 | S4 | T91.40 | open |
| R-examples-8 | S4 | T91.57 | open |
| R-docs-7 | S4 | T91.55 | open |
| R-critic-1 | S2 (unverified) | T91.16 | owner (D6) |

Not findings, tracked here so nothing drops:

| item | task | status |
|---|---|---|
| cross-cutting risk 1: IME ordering with a stale preedit | T91.9 | open, unverified |
| cross-cutting risk 2: oracle blind with the agent attached | T91.3 | open, unverified |
| fulgurite-wgpu internals, unread | T91.34 | open |
| the critic's other unread surfaces | T91.58 | open |
| R-scripts-gates-R1 (refuted): a standing plant for `check_observe_inlining.sh` | T91.53 | optional, S4 |
<!-- ledger:end -->
