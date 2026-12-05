# M97 — fixing the review at `a24949d4`

> **Written 2026-12-05.** The review is `docs/results-review-a24949d4.md`
> ("R6"): 42 findings, no S0 or S1, 9 S2, 23 S3, 10 S4. This plan fixes all
> of them in four groups, each closing on its own `just ci-verify`. **R6's
> Q1–Q8 and this plan's Q9–Q13 were DECIDED 2026-12-05, all as
> recommended (§4).** Q14, raised by the plan's own review (§6), was
> DECIDED 2026-12-05 as recommended, (a).
> **M97a DONE 2026-12-05: `just ci-verify 02ff0e2b` green** (38 steps, 0
> failed, 0 skipped). The run at `fdc8f049` failed `selftest-build` on one
> plant a T97.7 part node blinded (R-k-close-13).
> **M97b DONE 2026-12-05: `just ci-verify d8f6c0f7` green** (38 steps, 0
> failed, 0 skipped). The run at `bc89a2ae` failed `dev-shape` on one
> `agent_transport` window that never answered and left no reason
> (R-k-close-16: it says why now).
> **M97c DONE 2026-12-05: `just ci-verify 189f7a25` green** (38 steps, 0
> failed, 0 skipped). Its first run failed `present-rate`'s nested Xephyr,
> which could not open the host display: CI's `:73` had held 42,652 render
> device handles since 2026-12-03, and the same commit passed on a fresh one.
> **M97d DONE, and M97 with it, 2026-12-06: `just ci-verify 4259113b`
> green** (38 steps, 0 failed, 0 skipped). Ledger: 61 fixed, 1 not
> reproduced (R-k-gates-4), 0 open. The run at `d2225522` failed
> `test-crates` on a `fonts`-gated binary with no crate-alone allowance
> (R-k-close-20).
> **Revised 2026-12-05 after an adversarial review of this plan: 25
> findings, 7 blocking, 12 should-fix, 6 nits (§6).**

## 0. Where it stands

- **The review built nothing.** Its probes are under
  `target/review-probes/r6-*` and are not committed.
- **The appendix is the ledger**, held by
  `python3 scripts/check_review_ledger.py m97` in `just static`, which
  prints its counts by status.
- **What R6 says about M96:** no M96 fix reopened. But six of the family
  gates M96 added are regex scans, and a regex enumerates spellings, not
  behaviour (R6 §3 A). Each scan's positive control notices only an
  existing site disappearing, so a new member written another way passes.
  The behavioural catalogue sweeps (`wrapper_contract`, `boundary_keys`,
  `consumers_marked`, `style_reads`) are the gates that went red under
  injection.
- **The second cause is the event-variant axis** (R6 §3 B). Pointer, Key,
  Text, Compose, Action and Paste each carry their own copy of the modal
  trap, live focus, reveal, re-hover, input filtering and key ownership,
  and one path is always missed. No gate enumerates the variants.
- **Six findings were confirmed by reading only**: R-k-widgets-other-5,
  R-k-gpu-5, R-k-agent-reload-macros-4, R-k-gates-4,
  R-k-embedded-docs-goals-3 and R-k-critic-1 (the last not seen by a
  skeptic). Each is shown red before it is fixed, or recorded as
  `not-reproduced`. Their tasks say so.
- **Groups (§3):** M97a the event-variant matrix and the user-facing
  defects it closes; M97b behavioural gates in place of the spelling-bound
  scans, `just gpu`'s fonts, and the stack model, beside M97a; M97c hostile
  implementations of the public seams, and parsers and derives that accept
  what they ignore; M97d costs, each with a kill rule.
- **Base: `a24949d4`**, the review's commit. AGENT.md's M97 entry names it
  as `**Base: `a24949d4`**`, which is what `scripts/check_default_crates.sh`
  (K2) reads when `main` contains the commit under test.

## 1. The protocol every task follows

M96's §1, unchanged: red first, one finding per commit, both directions in
one session, no wall-clock or idle-machine dependence, docs current in the
same commit, two placement controls for any instruction-count kill rule,
and a sibling sweep that is an assertion, not a list. R6 adds three rules.

1. **A family gate is behavioural where it can be.** Its members are
   enumerated from what the program does: the catalogue's nodes, the
   widget kinds, the event variants, a renderer's heap. That is the shape
   of `wrapper_contract`, `boundary_keys` and `style_reads`, which went red
   under R6's injections. A regex over source is a last resort, for a rule
   that has no runtime property.
2. **A structural scan is shown red on a member in a new spelling.** Its
   plant must be written differently from every member the scan already
   counts (another binding form, another receiver, a wrapper type, a
   multi-line call), not only by deleting a counted site. The scan prints
   the spellings it recognises beside its count. If no spelling outside
   its pattern can be planted red, the scan's claim is narrowed in its
   header to the spellings it holds.
3. **A cell of a matrix is shown red on its own.** Where a gate crosses
   two axes (event variant × rule), each cell that applies is shown red on
   a planted miss of that cell, and each cell that does not apply says why
   in the gate's data. A matrix with one red cell proves one cell.

A member a gate finds that is not already a finding is filed as
`R-k-close-<n>` in the review's §7, with a ledger row here.

## 2. The tasks

### M97a — the event-variant matrix, and the defects it closes

**T97.0 — the matrix gate.** One catalogue-wide test,
`crates/fulgurite-widgets/tests/event_matrix.rs`, over every node of
`tests/catalogue`, closed and open, under both strategies.

- *Variants:* pointer (down, up, move, wheel), key, text, compose
  (preedit, commit), paste, action (default, focus), and the host's
  resize, scale, inset and density changes.
- *Rules:* the modal trap (no input, targeted at a node or bubbled from
  inside the topmost modal, changes the state of a node outside its span:
  the states outside the span are compared before and after, so a key
  that bubbles out of the panel to the page's scroller is a member, as
  R-k-widgets-other-3 is);
  live focus (a disabled or hidden focus answers nothing, `caret_rect`
  included); reveal (input a focused node consumes brings it into view);
  re-hover (content that moves under a still pointer re-tracks hover); the
  single-line filter (no control character reaches a single-line value);
  key ownership (an owned arrow or navigation key never leaves the
  control); own-box layout and own-box paint; the consumer marked (every
  consumed input is recorded, so the shadow oracle agrees under
  `Boundaries`); and reach (a control with a pointer path has a keyboard
  and an action path).
- *Data:* the cells are a table in the test. A cell that does not apply
  names why (a resize carries no text). The test prints the cells judged,
  the cases per cell and the failures per cell (bound 0).
- *How each variant arrives.* Pointer, key, text and action go through
  `Host::post`; compose through `Host::compose` and paste through
  `Host::paste_taken_with`, which reach the focused node **with no
  dispatch in between** (`lib.rs`'s `live_focus` note). So a rule that
  lives in `pass.rs` or `driver.rs` (the modal trap, reveal, re-hover)
  does not see compose or paste at all, and those cells judge the `Host`
  entry point, not the pass.
- *The consumer-marked column needs no feature.* `fulgurite-widgets`'
  tests never build `fulgurite-shell/shadow-oracle` (only
  `consumers_marked`, `shadow` and `shadow_masking` do, in `dev-shape`),
  so a column that asked the oracle would compile to nothing in every
  recipe. It drives a `Boundaries` host and an `Everything` host with the
  same inputs and compares `NodeState` with `state_divergence`, which is
  what the oracle does; the test asserts it compared more than zero
  frames.
- *The reach column's members* are nodes where a pointer press is
  consumed **and** changes application-visible state. Its data lists each
  exempt kind with the reason (a scrollbar thumb, a text selection by
  drag), so the column does not file what M44 already decided as
  `R-k-close` members against Q8's 15.
- **Red.** Each cell is shown red alone. A cell with a known member is red
  on it (the table in T97.1–T97.8). A cell with none is red on a planted
  miss: the rule's check deleted on that variant's path, or, once a fix
  has made the check shared, that variant left out of its predicate. The
  commit body lists every cell with its injection and its count. A cell
  shown red with a plant that is its known member's defect re-planted
  does not need a second plant.
- **Stop (Q8).** If the matrix files more than the owner's number of new
  `R-k-close` members, M97a closes on what it found and the rest is
  re-planned as M97a′, as M94b did.

**T97.1 — the modal trap on every variant: R-k-core-frame-1,
R-k-widgets-other-3.**

- **Red.** R-k-core-frame-1: `Event::Action{Default}` on a Delete button
  behind an open `Modal` runs its handler (deleted 1 → 2), and
  `Action::Focus` moves focus to Some(1). R-k-widgets-other-3: PageDown
  and End on a button inside an open `Modal` in a `ScrollView` scroll the
  page (0 → 180, 0 → 1390).
- **Fix.** The Action arm of `dispatch_at` asks `top_active` and refuses a
  target outside the modal's span. The `Veil` consumes Home, End, PageUp
  and PageDown that bubble from its panel while open, as it does the
  wheel.
- **Siblings.** The matrix's modal-trap column, every variant, in both
  directions: targeted at a node outside the span, and bubbled out of the
  panel. The keys the veil consumes are the keys an enclosing scroller
  takes (`ScrollView::on_event`'s list today: Home, End, PageUp,
  PageDown), read from that one list rather than restated, so a key a
  scroller learns later is consumed too.
- **Gate.** T97.0's modal-trap column.

**T97.2 — reveal and re-hover on every variant: R-k-core-frame-3,
R-k-core-frame-4.**

- **Red.** R-k-core-frame-3: `Event::Text{'a'}` into a field scrolled out
  of a 100 px `ScrollView` leaves the scroll at 140, under both strategies;
  the Backspace control returns it to 0. R-k-core-frame-4: an
  `Action{Focus}` that scrolls leaves `input.hovered` at Some(3) while the
  node under the pointer is Some(5).
- **Fix.** `reveal_owed` reads "the focused node consumed this input",
  whatever the variant that goes through dispatch: key, text, and action.
  **Compose and paste do not go through dispatch** (`Host::compose` and
  `Host::paste_taken_with` call the node directly), so `reveal_owed`
  never sees them: those two entry points owe the reveal themselves when
  the node answers that it changed, through the same request the pass
  makes. `rehover` is owed whenever positions moved under the pointer: a
  consumed scroll, a reveal (whichever entry point asked for it), and
  `Host::resize`, `set_scale`, `set_insets` and `set_density`. Neither
  stays a hand-written `matches!`.
- **Siblings.** The resize half of R-k-core-frame-4 is a reading. The
  matrix shows it red, or the ledger note says it held.
- **Gate.** T97.0's reveal and re-hover columns. `docs/reveal-decision.md`
  §2 item 2 is made true, not narrowed.

**T97.3 — live focus, the input filter and the caret: R-k-shell-1,
R-k-widgets-text-1, R-k-widgets-text-4.**

- **Red.** R-k-shell-1: after `Patch::disabled(true)` on a focused
  `TextInput`, `caret_rect` answers Some([24, 6, 25, 25.2]) while
  `compose` refuses. R-k-widgets-text-1: `compose(Commit("line one\nline
  two\t!"))` leaves both control characters in a `TextInput`.
  R-k-widgets-text-4: a `SearchField` squeezed to 3.5 px at scale 2
  answers a caret at x 48 for a box at 40..43.5.
- **Fix.** `caret_rect` goes through `live_focus`. `TextInput::compose`
  applies the filter `paste` applies (`edit::printable(text, false)`), to
  `Preedit` as well as `Commit` (the fuzz reached the state from
  `Preedit("\t")`).
  `caret_rect` holds x inside the box in both `TextInput` and `TextArea`
  (the skeptic found `TextArea`'s final `.max` puts it back outside; Q11).
- **Siblings.** Every entry point the window reaches with no dispatch in
  between goes through `live_focus`, enumerated by the matrix's live-focus
  column. Every single-line field in the catalogue gets a commit carrying
  control characters.
- **Gate.** T97.0's live-focus and filter columns; `tests/caret_rect.rs`
  re-run at widths 40, 90 and 151 and scales 1 and 2.

**T97.4 — key ownership, as data: R-k-widgets-other-1,
R-k-widgets-other-2, R-k-gates-1.**

- **Red.** R-k-widgets-other-1: Up at a `DataGrid`'s row 0 moves focus
  1 → 10, and Left on a `Tabs` strip's first tab moves it 4 → 3.
  R-k-gates-1: with `DataGrid`'s PageUp and PageDown dropped,
  `boundary_keys`, `own_keys_in_scroll` and `keyboard_rows` all stay
  green. R-k-widgets-other-2: `owns_arrows.rs` is a list of eight.
- **Fix.** `DataGrid` and `Strip` answer `owns_arrows()` true. Each kind's
  keys become data **in the test**, one row per kind: the keys its rustdoc
  documents. The M27 drive inventories (`scripts/drive/widgets/*.py`) are
  not that source: they are Python the Rust test cannot read, and
  `data.py`'s `DataGrid` entry drives no PageUp, PageDown or arrow at all,
  so a table read from them could not exhibit R-k-gates-1. The table is
  checked both ways: every key in a row is consumed by some press of the
  kind (so dropping one is red), and every key some press consumed is in
  the row (so an undocumented key is red too). `boundary_keys` judges
  every listed key, not only keys some press consumed, so a control that
  drops a key is judged.
  `owns_arrows.rs` is replaced by the matrix's arrow cells over every
  focusable node.
- **Siblings.** Every focusable kind in the catalogue has a row, or a
  line saying it takes no navigation key; a kind with neither is a
  failure, so the enumeration comes from the catalogue, not from presses
  (a kind that drops every arrow would never be found by pressing, which
  is R-k-gates-1's own shape).
- **Gate.** T97.0's key-ownership column. Its plants: `DataGrid`'s paging
  dropped, and `Tree::owns_arrows` deleted, each red by name.

**T97.5 — own-box layout and paint: R-k-core-frame-2,
R-k-widgets-other-4.**

- **Red.** R-k-core-frame-2: `List` and `Dyn` at Fixed(100) in a 400 px
  window lay row 0 out at 0..400; `Repeat`, the control, at 0..100.
  R-k-widgets-other-4: at width 90 the colour pad paints 24 commands up to
  41 px past its box, and `Selectable` a 120 px tint in a 90 px box; at 40,
  `Video` 44 px over.
- **Fix.** `List` and `Dyn` resolve their own box before laying children
  out, as `Repeat` does. `Pad` paints the cells its box holds and clips
  the rest. `Selectable` and `Video` are filed as `R-k-close` members if
  the gate shows them, and fixed in their own commits.
- **Siblings.** `wrapper_contract.rs` gains core's hand-written containers
  (`List`, `Dyn`, `Repeat`, `Either`, `Option`). `check_wrappers.sh` reads
  `crates/fulgurite/src` too and matches any `<binding>.layout(`, with a
  plant through a destructured binding (rule 2).
- **Gate.** T97.0's own-box columns: every node's own paint commands,
  outside clips and overlays, inside its box by 0.5 px, at widths 40, 90
  and 800.

**T97.6 — a disabled container fades what it holds: R-k-core-style-lss-1
(paint half; Q5).**

- **Red.** `#form { disabled: true }` leaves `#go` inside it at bg alpha
  255, while `#solo`, disabled itself, reads 102.
- **Fix.** Paint fades a node when `disabled_at` holds, so input,
  announcement and paint read the same ancestor walk. `record_painted`
  (`ops.rs`) takes no table and no parent today, and it is called from
  derive-generated layout code, so the fade reaches it either as a flag
  layout carries down (a disabled ancestor's state is recorded before its
  children are laid out) or through a changed signature; the task names
  which before building. **Under `Boundaries` a container whose
  `disabled` flips must mark its subtree**, or its clean children keep
  their unfaded `NodeState`: the gate flips it at run time, not only at
  build. A `Repeat` or `List` row is not on the main table's parent
  chain, so the rows of a disabled owner are a case of their own. It
  changes emitted layout code, so `just firmware-delta` (K4, 550 B) and
  `just stack` are its stop. T64.6's limit stays: `:disabled` does not
  match through an ancestor (Q5).
- **Siblings.** Every consumer of "disabled" (hit, focus, activation,
  a11y, agent, paint) is judged by behaviour in the gate below, one
  catalogue kind at a time, not by a grep (rule 1).
- **Gate.** A case in `crates/fulgurite-shell/tests/disabled.rs` beside
  `a_button_inside_a_disabled_container_is_announced_disabled`, over every
  catalogue kind placed in a disabled column, with the column disabled at
  build and disabled after the first frame, under both strategies.

**T97.7 — a control with a pointer path has a keyboard and an action
path: R-k-widgets-other-5.** Read only: **shown red first, or
`not-reproduced`.**

- **Red.** A closable `Toast` shown with no duration publishes no action,
  and `Host::post(Event::Action{node, Click})` leaves it shown.
- **Fix.** Q12's answer.
- **Gate.** T97.0's reach column.

**T97.8 — window state across the panic screen: R-k-platform-1.**

- **Red.** After a panic, a pointer move and R, a click with no motion
  lands at the pre-panic position (`#ticks` stays 0; the control run reads
  0 → 13).
- **Fix.** `while_failed` passes `CursorMoved`, `CursorLeft` and `Touch`
  through to the slot, as T91.37 and T95.1 do for the rest of the
  window's own state, or the retry posts the current position.
- **Siblings.** The family is enumerated by behaviour, not by a list of
  fields (the plan's first draft named five by hand): the slot state
  `translate::window_event` writes (cursor, mods, and whatever else it
  keeps) moves into one plain value a unit test can build without a
  `Window` or a `Session`; the test feeds one event of each `WindowEvent`
  kind to the writer, diffs the value, and requires every event that
  changes it to be Pass or Hold under `while_failed`.
- **Gate.** That unit test, and a live leg in `just panic-drive`. The
  leg needs real X input: an agent click posts a host event and never
  touches `slot.cursor`, which is how the review re-armed its site
  without disturbing the finding. The review's probe used python-xlib's
  XTEST, which no script in the repository uses yet, so it is added as a
  prerequisite the launcher checks (exit 77, not a silent pass), and the
  leg waits on conditions with a hang ceiling, never a fixed sleep.

### M97b — behavioural gates in place of spellings (beside M97a)

Each task here replaces a scan with a behavioural gate where the rule has
a runtime property, and hardens the scan by rule 2 where it does not
(**Q4**, **Q9**).

**T97.9 — every dispatch answer is used: R-k-gates-2.**

- **Red.** `let _ = self.dispatch_now(..)`, `_ = deliver(..)` and a
  multi-line bare call each leave `check_dispatch_marks.sh` at "11 calls,
  9 used, 2 allowed".
- **Fix.** `dispatch_now`, `deliver`, `dispatch_overlaid_into` and
  `request_context_at` (the four the scan names) are `#[must_use]`, and
  the crates that call them deny `clippy::let_underscore_must_use`. **That
  covers two of the three spellings, not all three** (probed under
  `target/review-probes/m97-plan/lint`, cargo 1.94): a bare multi-line
  call is rustc's `unused_must_use` warning, which `just ci`'s clippy
  lines deny with `-D warnings`; `let _ = f()` and `let _: bool = f()`
  are the clippy lint; but **`_ = f()` and `let _x = f()` pass both
  silently**. So the scan is kept (Q9: it holds a site the behaviour
  cannot reach, a new call outside the catalogue's paths), rewritten over
  statements rather than lines (Q4 allows `syn` here), and refuses `_ =`
  and `let _<name> =` with rule 2's plants. The two allowed bare sites
  (`paste_as_typing`, `tell_focus`) become explicit discards with
  `#[allow]` and their reason, or the lint refuses them. The matrix's
  consumer-marked column holds the behaviour.
- **Gate.** The lint and `-D warnings`, shown red on `let _ =`, `let _:
  bool =` and the multi-line bare call; the scan, shown red on `_ =` and
  `let _x =`; all in one session.

**T97.10 — a release always has its cancel: R-k-gates-3.**

- **Red.** A planted `if let Event::PointerUp { x, y, button } = *ev`
  receiver with no cancel arm is not listed (release sites 20 → 21, not
  22).
- **Fix.** A catalogue sweep: press every node, move, post
  `PointerCancel`, then release elsewhere; the node's `NodeState` and the
  application's messages equal a run that pressed, moved and cancelled
  **and never released**. (Not a run that never pressed: a press
  legitimately moves focus and places a caret, so that comparison is red
  on correct code.) This replaces the `// cancel: <Type>` free-text
  marker for every catalogue receiver.
- **Siblings.** `fulgurite::drag::Drag<T>` and `gesture.rs` are release
  receivers no catalogue widget uses (no `Drag<` in `fulgurite-widgets`
  or the catalogue), so the sweep cannot reach them: they keep their own
  behaviour cases, and the scan is kept for them per Q9.
- **Gate.** The sweep, red on a catalogue receiver with its cancel arm
  deleted (`Slider`, and `SplitPane`'s divider); `Drag`'s own case red
  on its cancel arm deleted; the scan per Q9, with the `if let` and
  `let … else` plants.

**T97.11 — the topmost overlay, by behaviour: R-k-gates-5.**

- **Red.** A new focus rule reading `overlays.len().checked_sub(1)` in a
  new function passes `check_overlay_top.sh`.
- **Fix.** The matrix's modal-trap column runs every cell a second time
  with a passive tip open over the modal. That is the shape of
  R-j-frame-2 and -3, so a rule reading the topmost overlay instead of
  the topmost non-passive one is red by behaviour.
- **Gate.** That pass, red on `top_active` replaced by the plain last
  entry; the scan per Q9, with the `saturating_sub`, `checked_sub`,
  `rev()` and different-receiver plants.

**T97.12 — what a renderer retains, counted: R-k-shell-2.**

- **Red.** `planted_set: HashSet<u64>`, `planted_vec: Vec<(u64, Vec<u8>)>`
  and `planted_lock: Mutex<HashMap<..>>` in `GlyphCache` leave
  `check_cache_bounds.sh` at "7 maps (7 say their bound)".
- **Fix.** A churn gate for the canvas and the GPU: a counting allocator
  reads the live heap after warm-up and after 10,000 frames of changing
  text, images and paths; the bound is the warm figure times a factor
  written before the run. Statics are counted only where the churn feeds
  them: frames of text, images and paths never add to `Bytes::forever`
  (one entry per font buffer) or to `lss.rs`'s `KEPT` and `NAMES` (live
  sheet reloads), so the churn also loads and drops faces and reloads a
  live sheet, or the gate's header says it does not hold those statics.
  A counting allocator sees the CPU heap only: on the GPU it reads
  `atlas_stats()` and the atlas sizes as well, since R-k-gpu-1's 1 GiB
  was texture memory. The counter is process-wide, so the gate is a
  binary of its own with one test, or `harness = false` with its count
  printed (the parallel-test race M92 met).
- **Gate.** The churn gate, red on a planted map that never evicts; the
  scan per Q9, with the three plants above.

**T97.13 — the frame path frees nothing: R-k-shell-3.**

- **Red.** R-j-shell-2's defect re-planted as `mem::replace(..,
  Vec::new())` leaves `check_frame_take.sh` at "9 takes" and green.
- **Fix.** `alloc_gate.rs` gains one arm per variant the matrix drives, in
  steady state, each held at 0 allocations and 0 frees. Steady state is
  defined per arm, because some variants allocate by design: typing grows
  the value's `String`, so a text arm types into a field whose capacity
  was reserved, or replaces a character; a paste and a commit hold a
  string of their own. The scan is per Q9, with the `mem::replace`,
  `use`-imported `take`, `split_off(0)` and `drain(..).collect()` plants.
- **Gate.** R-j-shell-2's site (`hooks.rs`' `view_pending`) runs only on
  a frame that carries a visibility change, so the `mem::replace` plant
  there turns only `a_frame_carrying_a_visibility_change_allocates_nothing`
  red, which already exists. Each new arm is red on a take-and-free
  planted on **its own** variant's path; the commit body names the plant
  per arm. The scan is red on the four spellings above.

**T97.14 — an empty arena owner still shows its template:
R-k-core-style-lss-5.**

- **Red.** A tail `None` and a `.first().map(..)` `arena_mut` pass
  `check_arena_mut.sh` ("8 owners"); `arena_count` is not scanned.
- **Fix.** A catalogue sweep: every arena owner built empty and built
  filled; `W1010`'s findings and the templates the lint reaches are equal.
  `arena_count` is judged the same way.
- **Gate.** The sweep, red on both plants written into a real owner
  (`List::arena_mut` rewritten in the tail-`None` and `.first().map`
  forms), not the scratch `bad.rs` the review fed the scan; the scan per
  Q9.

**T97.15 — `just gpu` requires fonts: R-k-gates-4.** Read only: **shown
red first, or `not-reproduced`.**

- **Red.** `just gpu` with system fonts hidden (`scripts/fonts_masked.sh`)
  and no `FULGURITE_ALLOW_SKIP`: the step stays green and the record shows
  no skip.
- **Fix.** The recipe exports `FULGURITE_REQUIRE_FONTS` through
  `scripts/requirement.sh`; `parity.rs`'s `canvas()` and `gpu_sized()`
  assert under it.
- **Siblings.** Every recipe that runs a test reading `FontStack::system()`
  sets the requirement, held by `check_ci_env.sh`. In `fulgurite-wgpu`
  that is `parity.rs` and `alloc.rs` today.
- **Gate.** A slow-tier plant with fonts masked, red by name.

**T97.16 — the stack model, swept to depth 16: R-k-embedded-docs-goals-1,
-2, -3 (Q3).** R-k-embedded-docs-goals-3 is read only: **shown red first,
or `not-reproduced`.**

- **Red.** -1: the cold frame reads 304 B a level on `size`, over the
  model from depth 6, and 4,296 B at depth 13 while
  `assert_stack_budget!(D13, 4096)` compiles. -2: the partial path's first
  frame reads 2,896 B at depth 6 against 2,736. -3: a slope fitted to
  `check_stack.sh`'s current lines (1,248, 1,552, 1,856, 2,104) reads 285
  against the rustdoc's 272.
- **Fix.** `fwq` and `fwq_deep` sweep depths 3 to 16 under qemu, and the
  partial sweep measures the first frame. Each slope is set at or above
  the largest measured one (Q3: one constant for every profile). The
  rustdoc, README and `book/src/embedded.md` follow. The intercept alone
  is not moved.
- **Gate.** `check_stack.sh` judges every depth's line, and fits the slope
  of its lines and fails when it exceeds the constant.
- **Stop.** If honest slopes fail an in-tree `assert_stack_budget!` or the
  4 KB row, the task stops and reports to the owner. No budget is moved to
  make it pass.

### M97c — the seams, and what parsers and derives accept

**T97.17 — a hostile second implementation of each public seam, then
R-k-gpu-1.** A test crate implements `TextPaint` and `ImageSource`,
each answering the edges its contract allows (an empty bitmap, a zero
size, a re-inserted id), and both renderers (canvas and GPU) are held to
parity on them. The other two seams are not traits a test implements:
`blit_to`'s target is a `wgpu::Texture` (T97.18 drives every format
class), and a `Reloadable` widget enum with a code half is T97.21's
fixture.

- **Red.** R-k-gpu-1: one glyph answered with `f(0, 0, &[])` drops the
  run (0 px of ink against the canvas's 246), raises the glyph atlas to
  32768² and resets it every frame.
- **Fix.** `glyphs()` treats w or h 0 from `coverage` as "draws nothing"
  and goes on; it is never overflow.
- **Gate.** `parity.rs` with the hostile painter: ink equal to the
  canvas, `atlas_stats().give_ups` 0 and resets 0 over ten frames.

**T97.18 — `blit_to` refuses what it cannot write: R-k-gpu-2 (Q6).**

- **Red.** An Rgba8Uint, a 4-sample Rgba8Unorm and a Depth32Float texture each
  panic on a `from_device` context; plain `Rgba8Unorm` answers Ok.
- **Fix.** Q6's answer: validate format class, sample count and aspect up
  front, each a `BlitError`.
- **Gate.** `own_device.rs`, every refused class and the accepting case,
  in one session.

**T97.19 — re-inserting an image id: R-k-critic-1.** Unverified and read
only: **shown red first, or `not-reproduced`.**

- **Red.** Insert id 1 as red 4×4, draw, `store.insert(ImageId(1), ..
  blue)`, draw: the GPU and a damaged canvas read red.
- **Fix.** Q14's answer (DECIDED 2026-12-05, (a)): `insert` answers the
  frame to paint at, as `replace` does. **The first draft's fix cannot work**:
  `replace` bumps a version *and answers it*, and the widget paints that
  number as its `frame`, which is what changes the `Cmd::Image` (so the
  journal damages it) and the GPU's `(id, frame)` key. `insert` answers a
  `bool` and nothing it stores reaches a command, so a version kept in
  the store changes neither.
- **Gate.** A case beside `app_images.rs` on both renderers, and the
  hostile `ImageSource` of T97.17.

**T97.20 — the GPU image limit the example still teaches: R-k-gpu-3.**

- **Red.** The tallimg probe draws all 631,800 px of the 540 × 1170 image
  `examples/glasswall` says vanishes.
- **Fix.** The rustdoc and the `GPU_IMAGE_ATLAS` assert go.
- **Siblings.** `check_retired_claims.py` reads `examples/` and
  `fixtures/` too, with the 1024 px claim as a plant.
- **Gate.** That plant.

**T97.21 — a restored widget enum keeps one construction path:
R-k-agent-reload-macros-1 (Q2).**

- **Red.** `Page::Settings(open_settings())` saved and restored onto
  `Page::Home` reads `on_click` None and label "".
- **Fix.** Q2's answer. Under (b), the booted variant is kept and the
  saved one dropped with a log line; `book/src/hot-reload.md` is amended.
- **Gate.** `reload_widget_state.rs`'s `Page` gains a `Button<S>` with a
  wired handler in the variant that is saved but not booted. Under (b)
  the test asserts what (b) promises: the swapped tree shows the booted
  variant, its own handlers wired; the saved variant is gone; and the
  restore log names the dropped variant. It is red today on the variant
  (the saved one shows, built from `Default`).

**T97.22 — derive attributes refused, not ignored:
R-k-agent-reload-macros-2, -3.**

- **Red.** `#[reload(keep)]` and `#[reload(utter_nonsense = 5, fresh)]` on
  a struct compile. `#[widget_class(dynamic("pos"), "pos")]` and
  `#[widget_class("")]` compile.
- **Fix.** Struct-level `#[reload]` accepts `crate =` only and refuses
  the rest. `parse_classes` checks a static name against earlier dynamic
  ones and refuses empty names and names with whitespace.
- **Siblings.** Every attribute every derive declares gets a trybuild case
  for an unknown key, a duplicate and an empty value, enumerated from the
  derives' `attributes(..)` lists; an attribute that takes no value (a
  bare flag) says so in the list instead of an empty-value case.
- **Gate.** Those UI tests.

**T97.23 — `TestApp::press` reports a key nothing took:
R-k-agent-reload-macros-4.** Read only: **shown red first, or
`not-reproduced`.**

- **Red.** `app.press("Enter")` on a tree with no focusable node answers
  Ok.
- **Fix.** `press` refuses `handled: false`, as `click` does. A test whose
  correct outcome is that a key does nothing needs a way to say so, so
  `TestApp` gains the refusing form's twin (an `expect_unhandled` step)
  rather than tests falling back to the raw agent call.
- **Siblings.** Every `TestApp` input method, enumerated from the impl.
- **Gate.** A harness test per method.

**T97.24 — `.lss` refuses what it would ignore: R-k-core-style-lss-2, -3,
-6 (Q13).**

- **Red.** -2: `# { background: #f00 }` styles every unnamed node live and
  fails `include_lss!` with a misleading message. -3: `.a {..} /* note
  .b {..}` compiles to one rule. -6: `width: -10px`, `fixed(-10px)`,
  `pressed-dim: 7`, `hover-dim: -3`, `font-weight: -400` and
  `line-height: -2` compile.
- **Fix.** An empty id is refused like an empty class. An unterminated
  comment is an error at its line and column. Out-of-range numbers are
  handled per Q13.
- **Siblings.** Not a differential of the two lowerings: both call
  `fulgurite_lss::compile`, and -2's disagreement came from
  `include_lss!`'s tree check, which `load_str` has no tree to run, so a
  differential over the parser agrees on every case and cannot go red.
  Instead: every name-bearing part of the grammar (id, class, state,
  token, theme, `@sheet` block) gets an empty-name case, and every row of
  `lower::PROPERTIES` whose `Takes` is numeric (`Length`, `Number`, and
  the edge forms) gets an out-of-range case, both enumerated from the
  parser's part kinds and the table, so a property added later is judged.
- **Gate.** That test, and one parser case per finding.

**T97.25 — a retyped number is the number typed: R-k-widgets-text-2.**
R6's grouping (§6) names no group for it; it is placed here.

- **Red.** `NumberInput::new(2.499, ..)`, Ctrl+A, "2.50", Enter: `value()`
  reads 2.499.
- **Fix.** An `edited` flag set by any edit and cleared by `set_value`.
- **Gate.** That case, and R-i-text-2's (focus passing through keeps
  1.234) in the same session.

### M97d — costs, each with a kill rule

Every task writes its arm, bound and kill rule before building. A count
is used where one captures the claim. A time is on the thread's CPU clock,
arms interleaved a run at a time, eight runs a side, judged against a
control: the base's binary again for CPU-clock rows, two inert rebuilds
for instruction counts. Nothing here enters `just ci` as a time.

**T97.26 — descendant matching stops when it cannot match:
R-k-core-style-lss-4.**

- *Arm:* a depth-32 chain of `.a` against `.x .a .a .a .a .a .a .a .a`,
  counting `compound_matches` calls; depths 8 to 48. Base: 253 ms per
  cascade at depth 32, 12.06 s at 48.
- *Fix:* the descendant loop returns false globally once the rest failed
  after reaching the root (or a memo per node and step).
- *Gate in `just ci`:* the call count bounded by depth × steps × a
  constant written before the fix, printed beside the bound. Nothing
  counts `compound_matches` calls today, and the core is `no_std` with
  `unsafe` forbidden, so the counter is a test-only hook (a feature the
  firmwares never turn on, shown at +0 B by `just firmware-delta`), or the
  gate counts a quantity the matcher already returns. A memo per node and
  step needs storage the firmware cascade does not have; the early exit
  is the first shape tried.
- *Kill rules:* K62.1 and K62.2's `benches --bin cascade` rows inside the
  base's spread; `just firmware-delta` within K4 (550 B); `just stack`
  unchanged.

**T97.27 — `TextArea` paints the selection it shows:
R-k-widgets-text-3.**

- *Arm:* a 62 KB `TextArea` (1,000 lines) in a 300 px box, select-all,
  paint into a `DisplayList`. Base: 1,021 commands, 1,000 rects; 15.17 ms
  per 100 paints against 60.9 µs unselected. Focused with the caret at the
  end: 1.71 ms per 100.
- *Fix:* the selection pass walks the visible lines only; the caret's
  cluster is found by a line index, not a scan. `TextInput::x_of` the
  same.
- *Gate in `just ci`:* rect commands at most the visible lines plus 2.
- *Kill rule:* the unselected paint arm and a typing arm inside the base's
  spread; `alloc_gate.rs`'s text arms at their bounds.

**T97.28 — the panic screen shows its location and hint:
R-k-shell-5 (Q10).**

- *Arm:* the 257,827-byte `assert_eq!` message at 800 × 600. Base: 2,653
  commands where about 27 lines fit.
- *Fix:* Q10's answer. The location and the retry hint are always on
  screen; the message is wrapped only as far as the window shows. The
  visibility half ships whatever the kill rule says.
- *Gate in `just ci`:* commands at most the lines that fit plus the fixed
  lines; the location and hint inside the window, at 800 × 600 and
  320 × 240.
- *Kill rule:* the cost half ships only if a short message's frame is
  inside the base's spread.

**T97.29 — the placed-run cache walks once per eviction: R-k-gpu-5.** Read
only: **shown red first, or `not-reproduced`.**

- *Arm:* a counter of `retain` walks on `Runs`. 5,000 distinct runs for
  100 frames. The finding predicts 100 walks against about 1.
- *Fix:* the count term gets the same hysteresis as the byte term.
- *Gate in `just gpu`:* walks at most 2 over the 100 frames.
- *Kill rule:* T96.11's steady-page arm (c) inside the base's spread, and
  it places no run again.

**T97.30 — the kept-run store comes back down: R-k-shell-4 (Q7).**

- *Arm:* 50 small labels, one 200,000-character frame, then 20,000 small
  changing frames. Base: 17,250 → 5,017,298 → 5,722,000 B.
- *Fix (Q7):* a decaying `high`, measured.
- *Gate:* bytes within 2× the pre-spike figure after the decay window.
- *Kill rule:* fires if the changing-label arm re-rasterises more runs
  (a count) or leaves the base's CPU spread. If it fires, the retention is
  documented in the rustdoc and `docs/results-costs-m95d.md` and the row
  closes `measured`.

## 3. Order and closes

| Group | Tasks | Depends on | Closes on |
|---|---|---|---|
| M97a | T97.0–T97.8 | Q5, Q8, Q11, Q12 (decided); first | `just ci-verify` |
| M97b | T97.9–T97.16 | Q3, Q4, Q9 (decided); beside M97a | `just ci-verify` |
| M97c | T97.17–T97.25 | M97a; Q2, Q6, Q13, Q14 (decided) | `just ci-verify` |
| M97d | T97.26–T97.30 | M97b's arms; Q7, Q10 | `just ci-verify` |

M97a and M97b may run side by side (Q1). T97.9, T97.11 and T97.13 use the
matrix (T97.9 leaves the behaviour to its consumer-marked column), so they
land after T97.0. Closes may share one record when each group's
last commit is an ancestor of the green run's commit. Each queue entry
cites its record's SHA.

## 4. Questions for the owner — Q1–Q14 DECIDED

Asked 2026-12-05, each with a recommended answer. **Q1–Q8 are R6 §6's;
Q9–Q13 are this plan's. All thirteen were DECIDED 2026-12-05, all as
recommended**: the recommended answer is the decision, and the tasks that
cite them build it. **Q14 was raised by the plan's review (§6) and was
DECIDED 2026-12-05 as recommended, (a).**

| | Question | Recommended (Q1–Q13: decided) |
|---|---|---|
| Q1 | Order: correctness first (M97a), or gates first, as M96b was? | M97a first, with M97b alongside: the top of the gate chain held, and the weak gates are family scans the matrix replaces |
| Q2 | R-k-agent-reload-macros-1: when the saved variant differs from the booted one, (a) build it from `Default` (today), (b) keep the booted variant and amend the book, or (c) require a per-variant constructor? | (b), the only option with one construction path (M31's rule); (c) can follow if keeping the page across a swap matters |
| Q3 | Stack model: one slope for all profiles, or one per profile? | One constant at or above the largest measured slope; `assert_stack_budget!` names no profile |
| Q4 | May a structural gate use a Rust parser (`syn`) instead of a regex? | Behavioural tests first; `syn` only for structural rules with no runtime property |
| Q5 | R-k-core-style-lss-1: keep T64.6's limit (`:disabled` does not match through an ancestor) and fix paint only? | Yes |
| Q6 | R-k-gpu-2: validate format class, sample count and aspect up front, or narrow the rustdoc? | Validate up front; the `Result` already implies it |
| Q7 | R-k-shell-4: keep T95.25's ratcheting bound, or measure a decaying one under a kill rule? | Measure it; if the kill rule fires, document the retention |
| Q8 | M97a's stop: how many new `R-k-close` members before the group closes and the rest is re-planned? | 15 |
| Q9 | Once a behavioural gate holds a family, is its regex scan retired or kept? | Kept only where it holds a site the behaviour cannot reach (a new site outside the catalogue), with rule 2's plants; retired otherwise, its plants removed with it |
| Q10 | R-k-shell-5: how does a long panic message fit? | The title, location and retry hint always shown; the message cut to the window with a "… N more lines" line |
| Q11 | R-k-widgets-text-4: a box narrower than its padding: clamp the caret into the box, or answer no caret? | Clamp into the box in both `TextInput` and `TextArea`, never past the right edge |
| Q12 | R-k-widgets-other-5: how does a keyboard or AT user close a closable toast? | The × is focusable when the toast is closable, and the toast publishes and accepts a click action |
| Q13 | R-k-core-style-lss-6: refuse out-of-range numbers, or accept them with a warning? | Refuse, as negative padding is (R-lss-5) |
| Q14 (DECIDED 2026-12-05: (a)) | R-k-critic-1: how does a re-inserted image reach the renderers? (a) `insert` answers the frame to paint at, as `replace` does, its frames stored past the id's last answered frame (an API break, D4); (b) `ImageSource` gains a required per-id generation the GPU keys on, and the host marks the nodes painting that id; (c) `insert` refuses an id the store has ever held, and the rustdoc points at `replace` or a new id. | (a): one mechanism, the one `replace` already uses, and the only one that changes the `Cmd`, so damage and the GPU's key both move without a new seam method |

## 5. What this plan does not do

- **No new feature milestone before M97a and M97b close** (R6 §6).
- **No more regex family scans as the primary gate.** A scan that stays
  is held by rule 2.
- **No stack-model fix that only moves the intercept**, and no budget
  moved to make a measurement pass (T97.16's stop).
- **No whole-repository review next.** A targeted round over R6 §5's
  unread list follows M97a: `inbox.rs` and `spawn.rs`, `driver.rs` and
  `pacing.rs`, `retain.rs`'s damage, the hot-swap path end to end, the
  seven unchecked GPU tests, and the five seams between areas.

### Known open, not in scope

These stay open and are listed so they are not lost.

- **R-g-close-55:** an Android activity relaunch hangs the window, because
  winit drops the destroy event. Owner decision pending since M92.
- **R-h-platform-2:** open; no Mac to show it on.
- **R-i-platform-3:** not reproduced (X11 reports no theme).
- **R-g-desk-6's other half:** Wayland, minimised and Windows are open
  (M94c split it).
- **Mobile, Wayland, Windows and macOS** were not judged by R6.
- **From M96 §6:** a `request_device` failure on an accepted adapter is
  still a silent `None`; the `PYTHONOPTIMIZE` and `RUSTC_WRAPPER`
  doc-identifier allow entries stay; no widget publishes a caret or a
  selection (it needs accesskit text runs); `ui.fill` posts a Backspace
  press without its release; one unreproduced `W1005` on `#search-field`
  in widget-drive's oracle leg; `just gpu-parity` cannot share its
  display with another run.
- **From M64:** live reload misses `@fills` and `@media`; run-time
  classes reach leaves only; K64.6 reads 1.450× of 1.5×.
- **From R6 §5:** with focus on the catalogue's `Chip`, Up cleared
  `Selectable`'s seeded selection in the critic's widened probe. Likely
  an artefact of focus set by assignment; left unexplained, not filed.
- **K84b:** `fulgurite-video` stays deferred until the GStreamer
  development libraries are installed.

## 6. What the review of this plan found (2026-12-05)

One adversarial reviewer read the plan, R6 and the code each task names,
and probed where a probe settled it (`target/review-probes/m97-plan/`,
not committed). **25 findings: 7 blocking, 12 should-fix, 6 nits.**
Corrections are made in place in the tasks named; this list is the
record of what the first draft got wrong. Separately, the owner decided
Q9–Q13 on 2026-12-05, all as recommended, and the header, §3 and §4 say
so; the review added Q14, which was OPEN and was DECIDED 2026-12-05 as (a).

**Blocking.**

- **T97.9: the lint does not read every spelling.** Probed: `_ = f()`
  and `let _x = f()` pass both `#[must_use]` and
  `clippy::let_underscore_must_use` silently, and `_ =` is one of the
  three spellings the finding names. The scan is kept for them (Q9), and
  the four dispatch functions, not two, become `#[must_use]`.
- **T97.10: the sweep could not go red on its named plant, and its oracle
  was red on correct code.** `Drag<T>` is used by no catalogue widget, so
  a catalogue sweep never reaches its cancel arm; and "equal a run that
  never pressed" fails wherever a press moves focus or a caret. The
  control is now a run that cancelled and never released; the plant is a
  catalogue receiver; `Drag` keeps its own case.
- **T97.13: the plant turned only an existing arm red.** The
  `view_pending` site runs only on a visibility-change frame, which
  `alloc_gate.rs` already holds; the per-variant arms could not see it.
  Each new arm now has a plant on its own path, and steady state is
  defined for the variants that allocate by design.
- **T97.4: the key data's source could not exhibit R-k-gates-1.** The M27
  inventories are Python, and `DataGrid`'s drives no PageUp, PageDown or
  arrow. The data is a table in the test, checked both ways, and its
  enumeration comes from the catalogue, not from presses (which is
  R-k-gates-1's own blind spot).
- **T97.2: compose and paste never reach `reveal_owed`.** `Host::compose`
  and `paste_taken_with` call the node with no dispatch. Those entry
  points now owe the reveal themselves, and T97.0 says which cells judge
  the `Host` entry point.
- **T97.0: the consumer-marked column would not have run.** The shadow
  oracle is behind `fulgurite-shell/shadow-oracle`, which no
  `fulgurite-widgets` test is built with in any recipe. The column now
  compares a `Boundaries` host with an `Everything` host directly and
  asserts it compared frames.
- **T97.19: the fix could not change what the renderers see.** A version
  kept in the store reaches no command; `replace` works because it
  answers the frame the widget paints. Q14 asked how (DECIDED 2026-12-05: (a)).

**Should-fix.**

- **T97.0 / T97.1:** the modal-trap rule covered a target outside the
  modal, not a key bubbling out of it, which is R-k-widgets-other-3. The
  rule now compares the state outside the span, and the veil's keys are
  read from the scroller's own list.
- **T97.0:** the reach column would have filed M44's pointer-only
  decisions (a scrollbar thumb, a drag selection) against Q8's 15. Its
  data now lists exemptions with reasons.
- **T97.0:** once a fix centralises a check, "deleted on that variant's
  path" has nothing to delete; the plant leaves the variant out of the
  shared predicate instead.
- **T97.3:** the compose filter applies to `Preedit` too; the fuzz
  reached the state through one.
- **T97.6:** `record_painted` has no table or parent to walk; a
  container's `disabled` flipped at run time under `Boundaries` would
  leave its clean children unfaded; arena rows are off the parent chain;
  and the change is to emitted layout code, so `firmware-delta` and
  `just stack` are its stop. Its sibling sweep was a grep (rule 1); it is
  behavioural now.
- **T97.8:** the sibling test listed five fields by hand, the shape M96's
  protocol replaced; it now diffs a plain slot value per event kind. The
  live leg needs XTEST, which nothing in the repository has, as a checked
  prerequisite, and condition waits.
- **T97.9:** the scan names four dispatch functions and the plan two;
  the two allowed bare sites need an explicit discard.
- **T97.12:** the named statics are not fed by frames of text, images and
  paths, so the churn could not exercise them; a counting allocator
  cannot see texture memory; and a process-wide counter needs a binary of
  its own.
- **T97.21:** the gate asserted "the handler after the swap" on a variant
  that (b) drops. It now asserts (b)'s outcome.
- **T97.24:** the differential test could not go red (both lowerings
  share `compile`; -2 came from the macro's tree check). It is replaced
  by cases enumerated from the grammar's name-bearing parts and
  `lower::PROPERTIES`; the red list gains `fixed(-10px)` and
  `line-height: -2`.
- **T97.26:** nothing counts `compound_matches` calls, and the core
  forbids `unsafe`; the counter must be a test-only hook at +0 B on the
  firmwares.
- **§3:** T97.9 depends on the matrix too.

**Nits.**

- T97.14's plants go into a real owner, not the scan's scratch file.
- T97.15's sibling list names `alloc.rs` beside `parity.rs`.
- T97.17 offered to implement `blit_to`'s target and a `Reloadable` enum
  as seam traits held to renderer parity; they are T97.18's and T97.21's.
- T97.22's empty-value case does not apply to a bare flag.
- T97.23 left no way to test a key whose correct outcome is nothing.
- T97.0's cell count makes its red step long (one plant per applicable
  cell); a cell whose known member's defect is the plant needs no second
  one.

**Checked and held:** the `Host` methods the matrix needs (`post`,
`compose`, `paste_taken_with`, `caret_rect`, `resize`, `set_scale`,
`set_insets`, `set_density`) exist, `Host` is generic over its
invalidation, and `fulgurite-widgets` already depends on
`fulgurite-shell` for tests, so the matrix is buildable on the
`boundary_keys.rs` pattern; `Video` is in the catalogue; the
`assert_stack_budget!` uses in tree (`pass_stack_budget_shallow` at 16 KB
for depth 39, `DeviceUi` at 2 KB) hold at 304 B a level, so T97.16's stop
is not expected to fire on them; `ScrollView` takes exactly the four
navigation keys T97.1 names; nothing in the plan contradicts Q1–Q13.

## 7. What building found

- **T97.0: the matrix lands with six of its nine rules.** Key ownership,
  own-box layout and paint, and reach are each owned by the task that
  first has a member (T97.4, T97.5, T97.7) and land as that task's column,
  in the same file: shown red by a plant before T97.4's defects are
  fixed, they would need the gate and the fix in one commit, which the
  protocol forbids. The matrix's header names them.
- **T97.0: the consumer-marked column does not call `state_divergence`.**
  It is `pub(crate)` behind `shadow-oracle`, which no widgets test builds
  (the plan says so for the oracle and missed that the comparison is
  behind it too). The column compares each node's `NodeState` by its
  `Debug` text across the two hosts, which names every field; shown red
  by dropping `mark_handled` (Key 9 of 41, Text 3 of 6) and the pointer
  focus marks (Down/Up/Move 8 of 10 each), among others.
- **T97.0: a modal with nothing focusable is not judged.** M44/T44.9
  decided such a modal leaves focus where it was, so a key reaches the
  page behind it by design; judging it would file a decision as a defect.
  The trap is driven from two modals that hold a button: one stacked over
  the page (`Modal` at the tree's top) and one in flow inside the page's
  `ScrollView`, which is R-k-widgets-other-3's shape.
- **T97.0: the reveal rule follows the focus.** "Input a focused node
  consumes brings it into view" is judged on the node focused *after* the
  input when the ring moved with it (an arrow through a radio group moves
  focus), and on the focus that took it otherwise; a key a scroller took
  from a declining control owes nothing (`docs/reveal-decision.md` §2).
- **T97.0 filed R-k-close-1**: an activation (Enter, Space, a Default
  action) of a focused control scrolled away runs its handler in pass 2,
  which records no taker, so `reveal_owed` never sees the control take it.
  The plan's T97.2 had reveal judged on typed text and compose only.
- **R-k-close-1's fix records the taker without marking it.** Pushed into
  `Consumed`, the activated node was marked on every click, and
  `repeat_data.rs`'s accept leg (a click that changes no data marks
  nothing, M29/T29.6) went red at one range. `Consumed::took` sets the
  taker `reveal_owed` asks and leaves the marked set alone.
- **Two of R-k-close-1's 18 Key cases were the judge's, not the pass's.**
  Space on a `Collapsible` was revealed (pass 1 consumed it) and then
  grew by its own expansion past the page's edge. A reveal is computed
  from the last layout (`docs/reveal-decision.md` §1), so the matrix
  judges an owed node at the height it had when it took the input.
- **Marked x ActDefault does not apply, found by asking what the cell
  contained.** No plant on a marking path (the consumers, the pointer
  focus bits, the bindings) turned it red, so the test was asked whether a
  default action changed anything: of 33, none changed a node's state.
  No widget takes `Action::Default` in `on_event`; it reaches an
  application handler, which writes application state. The cell is
  `Na` with that reason, and 57 cells are judged, not 58.
- **T97.3's "the filter paste applies" cannot reach the leaf firmware.**
  `edit::printable` is the `editing` feature's, and `check_text.sh`
  forbids it in `firmware_interactive` and `firmware_partial`; applied
  unconditionally it linked there and moved two headlines past 1%. With
  `editing` compose strips as paste does; without it, a composition
  carrying a control character is refused whole.
- **T97.3 found `TextArea::compose` keeping a tab** (R-k-close-2), the
  review's finding's multi-line sibling, filed and fixed in its own
  commit. `caret_rect.rs`'s catalogue widths never offer a `TextArea`
  less than its padding, so its half of R-k-widgets-text-4 is shown red
  by a hand-laid box beside the sweep.
- **T97.4: the key table is per kind *and state*.** A picker's trigger
  holds its arrows and lets Home and End go closed, and walks its pad by
  all of them open; one row per kind could not say both. The rows are
  `(kind, open)`, and the column walks every opener's open state (the
  first of Enter, Space or Down that opens, and the `Menu` and `Select`
  from code, which nothing else opened: `boundary_keys.rs` never judged
  an open `Select`).
- **T97.4: the column filed two members in the open states**:
  R-k-close-3 (an open `Select`'s list lets its page keys bubble at an
  end, in core's `Repeat`, which T96.3 never reached) and R-k-close-4 (a
  reveal from inside a popup scrolls the page behind it a few pixels a
  press). Neither shows in `boundary_keys.rs`, whose host has no
  scroller and never opened a `Select`.
- **T97.4: three of the matrix's known members share one cell.** Each
  `KNOWN` line now carries a text its failures carry (a kind and author
  id), so each member is judged alone, and a failure no line's text
  matches fails the cell as any other. The plants were chosen so their
  failures carry no member's text: a dropped `DataGrid` key is red as
  "`datagrid`: PageUp is in its row and no press of it consumed it".
- **T97.5: the gate the plan named is one of two columns.** Its own-box
  paint (every node's own commands inside its box at widths 40, 90 and
  800) cannot see R-k-core-frame-2: a `List` row laid out past its owner
  paints inside its *own* box. So a layout column sits beside it: every
  catalogue field and core container (`List`, `Dyn`, `Repeat`, `Either`,
  `Option`, which the matrix's page now holds) at a box narrower than its
  offer, its in-flow nodes and arena rows inside that box. That column
  filed R-k-close-5..7 at the narrow size (`Video`, the choosers' field,
  the pickers' trigger), none of which `wrapper_contract.rs`'s one size
  (200 in 400) reaches, because each holds a part whose own width fits.
- **T97.5: the gate does not show `Selectable`.** The review's 120 px
  tint in a 90 px box was measured under the block stand-in, where
  "selectable text" is one line; under the matrix's face the label wraps
  at 40 and 90, and every tinted row is inside the box. `Video` does show,
  in both columns, and is filed as R-k-close-5.
- **T97.8: the family is two fields, and the click counter is left out
  on purpose.** Fed every `WindowEvent` kind a test can build (20), the
  writer (`translate::window_input`) changes its value on two: a pointer
  move and a modifier change. `CursorLeft` and `Touch`, which the plan
  named, write nothing the window keeps (a touch's primary is the
  session's, which a failed session refuses, so passing them would
  change nothing). The click counter stays outside the value: a press
  the screen swallows must not count toward a double click after R. A
  move is `Track`, not `Pass`: the ordinary handler also stamps input
  latency and asks a paced frame. The retry does not post the pointer
  position to the host: `Host::recover_from_panic` releases the hover,
  and the next real move re-tracks it (the review's skeptic). The live
  leg needs a display with no window manager, since XTEST moves that
  display's real pointer; with one it exits 77.
- **T97.0/T97.7: the reach column is a judgement of the frame, not of
  handlers.** A member is a press point (a node's middle and 6 px in from
  its right edge, where a ×, a clear or a remove sits; the middle alone
  never found the toast) whose press and release are handled and change
  the rendered display list, read with nothing focused and nothing
  hovered, so a focus ring or a caret is not counted as what an input
  did. The first draft read the frame with focus left in place and
  passed a planted `Action::Focus`-only action list on all but two of 48
  cases; read unfocused, the same plant fails 40 of 48, and a key list of
  only Escape fails 48 of 48. Two kinds are exempt with reasons
  (`colorpad`, a picker's popup whose keyboard is its trigger's;
  `selectable`, M44's pointer selection). It filed R-k-close-11.
- **T97.7: a toast is two nodes now.** Focusability is a static table
  flag, so "the × is focusable when the toast is closable" (Q12) is a
  part that lays out at no size without `closable`, the way an absent
  node is expressed everywhere else; no dynamic hook was added to the
  focus walk. Building it found R-k-close-10: Tab closed a window toast
  as if it were a menu, so no Tab could have reached the ×.
- **T97.7: R-k-close-11's five kinds are one node each, so a reader
  steps them.** A press picks an item by position, and the table has no
  node per tab, page, row or title for a reader to press, so each kind
  takes the press's effect as actions on its own node: `Increment` and
  `Decrement` step the selection, page or roving title as the arrows do,
  a click chooses a tree's row or opens a menu bar's menu as Enter does,
  and the menu bar's `Expand` and `Collapse` open and close it. Each is
  published only where it acts, which `every_published_action_is_handled`
  holds. Two things the results' claim had not quite right: `MenuBar` and
  `Tree` do publish item children with bounds (`MenuItem`, `TreeItem`),
  which the window's `click_for_platform` would turn into a press at
  their centre, but advertise no click on them, so a reader is never told
  it can; and `NavigationRail`, `Strip`'s third kind, had the defect too
  without being a member of the reach column, and is fixed by the same
  commit. Giving the item children a `Click` would be the press itself;
  it is not built here, and would want its own leg through
  `Session::a11y_action`, as a repeater's rows have in
  `fulgurite-winit/tests/a11y_tree.rs`.
  **A tree's one step is enough for the cell**: with nothing selected
  either step selects the first row, so removing `Increment` alone left
  the reach cell green and only `every_published_action_is_handled`
  went red; the reach injection removes both.
- **M97a's close: a counter read across a span is a counter its siblings
  can move (R-k-close-12).** `cargo test` runs a binary's tests on
  threads; nextest, which `just dev-shape` uses, gives each its own
  process, so a race of this shape is invisible there and live under
  `scripts/test_crates.sh`. Swept by reading every test that reads a
  process-wide counter (`text_counters`, `glyphs_rasterised`,
  `face_files_read`, `coverage_reads`, `faces_parsed`, `glyphs_drawn`,
  `band_strips_drawn`, and the walk counter): two raced, the walk count
  and `font_coverage.rs`, and both were shown red as an order. The rest
  hold an equality or upper bound only under a lock every advancing
  sibling also takes (`banded.rs`, `subpixel_phase.rs`,
  `textarea_visible.rs`, `font_heap.rs`, `alloc_gate.rs`'s truetype and
  complex arms), are alone in their binary (`selectable_idle.rs`), read
  a counter no sibling advances (`basic_placements.rs`'s `complex`,
  `markdown_m69.rs`'s `measured`: its siblings measure with
  `BlockMetrics`), or bound it only from below (`font_fallback.rs`,
  `glyph_placement.rs`, `text_align.rs`, `line_height.rs`,
  `text_containment.rs`, `text_decoration.rs`, `damage_scale.rs`,
  `parity.rs`), which a sibling can only help.
- **M97a's close, second run: a part node that is not a `Widget`
  writes `node_count` by hand (R-k-close-13).** T97.7's `ToastClose`
  has no `NODE_COUNT` for `node_count!()` to read, so it writes the
  method out; `seam-node-count-gated`, which puts the trait method back
  behind `observe` to show the seam check names an omitted line, then
  failed to compile `fulgurite-widgets` with E0407 before the check could
  speak, and `selftest-build` read it as red for another reason (`just ci
  fdc8f049`). The plant gates the hand-written impl as the old trait would
  have. It is the only one (`grep 'fn node_count(&self)' crates/*/src`
  outside `ops.rs`); another would fail the plant the same loud way, not
  pass it.
- **T97.6: the fade reaches the node through the cascade, neither of the
  plan's two routes.** A flag layout carries down needed every
  hand-written leaf's `record_painted` to see it (no `LayoutCx` there),
  and a changed signature touched every widget. The cascade already has
  the table and resolves parents first: after every rule (and after
  `:disabled`'s second walk, so Q5's limit holds) it carries `disabled:
  true` down (`style::inherit_disabled`, only for a sheet that disables
  anything). Each node's `record_painted` then fades itself, input and
  paint read one answer, it reaches a firmware's cascade unchanged
  (`firmware-delta` +0 everywhere), and no emitted layout code moved
  (`just stack` unchanged). **Boundaries' flip was already covered**: a
  sheet change marks every node (`apply_sheet`), and the gate's "after a
  frame" leg and its "enabled again" check show it. An arena's rows,
  off the main table, are faded by their owner (`ops::fade_rows` in
  `List`, `Dyn`, `Repeat`): `DataGrid`'s rows were the gate's one member
  in that case.
- **T97.6: the gate filed what a directly disabled node does too.**
  R-k-close-8 (shadows) and R-k-close-9 (nine kinds' own colours) are not
  the container half: they read the node's own `disabled` and never
  faded. The gate judges every coloured command a node draws against the
  same node enabled, which no earlier test of `disabled` did (they read
  `NodeState::bg`).
- **T97.5: `check_wrappers.sh`'s wider match met a probe.** Matching any
  `<binding>.layout(` found five widgets whose `probe` calls
  `self.layout(` (their own layout, not a child's); the match excludes
  it and `cx`. Read over core, it found the five containers the plan
  named and no other, and three slotted ones (`List`, `Repeat`,
  `Either`) that needed a forwards case: `List` and `Repeat` share
  `DataGrid`'s arena press, now `arena_forwards`.
- **T97.5: `arena_node` answers only for an arena that can defer an
  overlay**, so the layout column reads `List` and `Repeat` rows through
  their own accessors (`item_state`, `row_state`); a generic walk saw no
  rows and judged a `List` green.
- **T97.1: the trap is in `overlaid`, not `dispatch_at`'s Action arm.**
  `dispatch_at` is handed no overlay list, and `overlaid` is where Tab
  already asks [`top_active`]; an action refused there never reaches the
  pass, so neither pass 1 nor the activation handler runs. A refused
  action answers unhandled.
- **T97.9: rustc and clippy close three of the five spellings, not all.**
  With the dispatch entries `#[must_use]` and `let_underscore_must_use`
  denied, `let _ =`, `let _: bool =` and a bare multi-line call are red at
  compile time; `_ =` and `let _x =` stay green under both lints, which is
  the plan's probe reproduced. So the scan stays (Q9) and reads statements,
  not lines. Denied crate-wide in core, the lint fired on 28 unrelated
  `Result` discards, so it is denied in core's `pass` and `driver`, and
  crate-wide in the shell.
- **T97.10: the plan's named plants have nothing to plant in.** `Slider`
  and `SplitPane`'s divider have no release or cancel arm of their own; the
  receivers a dead cancel arm turns red are `PullToRefresh` (2) and
  `Toast`'s × (4). The sweep's press points cannot reach a scrollbar's
  thumb (`DataGrid`, `ScrollView`) or `SearchField`'s × (inside its
  padding), which stayed green with their arms deleted, so their
  `// cancel: <Type>` markers stay. The sweep's control filed R-k-close-14.
- **T97.11: the rule is judged where it can differ.** With one overlay the
  topmost entry and the topmost active one are the same node, so the trap
  column runs every case a second time with a passive tip open inside the
  modal; a `top_active` that answers any kind is red only in that pass.
- **T97.12: a warm-up shorter than a store's cap measures it filling.**
  The GPU leg's first reading, 500 warm frames, fired at 5.06x on the
  placed runs: `runs.rs` evicts past 4,096 entries, so the warm figure was
  a store still growing to its bound, not a defect. The warm-up is twice
  the cap, and the churn 20,000 frames, because a store that never evicts
  grows linearly and over a long warm-up read 2.29x, a hair over 2x. Both
  legs read the heap above what was live before the renderer existed:
  the face and the images, 19.8 MB on the canvas, would otherwise have
  hidden a few bytes a frame. The widened scan found six stores with no
  `bound:` line and no defect among them. Its longer `just gpu` output
  then exposed R-k-close-15: the selftest judge piped a long log into
  `grep -m1` under `pipefail`, so an early match could read as a miss.
- **T97.13: "changed a frame" is read from the damage, not `pump`'s
  answer.** `pump` answers whether an event was consumed, and a wheel over
  a repeater with no viewport was consumed and moved nothing. The arm
  scrolls a 120 px viewport over rows whose bind writes text, and each arm
  reads the frame's damage outside the count; all eleven damage 40 of 40.
  The widened scan (78 files, five spellings) required a reason at twelve
  sites, none a frame buffer; `spawn.rs`'s `run_pending` allocates one
  batch `Vec` per call with spawns pending, which its reason says.
- **M97b's close: a window child that never answered left no reason
  (R-k-close-16).** `just ci bc89a2ae` failed `dev-shape` on one
  `agent_transport` case, "window up false" after the whole 60 s ceiling,
  with the child's output discarded, no core dump and no kernel trap; the
  binary passed 4 of 4 alone. The failure is not attributed. What is fixed
  is that the next one will be: the wait ends when the child exits, and its
  exit status and stderr tail are printed with the failure.
- **T97.14: the owners are found, not listed.** `arena_owners.rs` takes
  every type with a `fn arena_mut` body from the source (six) and refuses
  one with no row; the scan skips the trait's own default (`_a`).
- **T97.15: not reproduced.** With the fonts hidden as
  `scripts/fonts_masked.sh` hides them (an empty tmpfs over
  `/usr/share/fonts`, 0 entries asserted) and `FULGURITE_REQUIRE_GPU=1`,
  `parity` and `alloc` ran 36 tests on the RTX 4070 and failed 6 by name
  on `.expect("a real face")`: `just gpu`'s first nextest line goes red,
  so its fonts are already required by the tests that read them. Nothing
  was changed.
- **T97.16: a slope raised alone is not the fix.** With 304 B a level and
  the old intercepts, depth 3 held 96 B (cold) and 640 B (partial) the
  model did not need, and the partial path's 512 B-local plants passed
  under that headroom. Both intercepts are refitted to keep depth 3 at
  what M52 and M95 judged (416 and 1,512). The partial path's real slope
  is 281 to 294 B, not 104; the constant is the cold one, 304. The stop
  rule did not fire.
- **T97.17: the hostile seams have their own file.** `parity.rs` holds
  the renderers to each other through the shell's own `TextPaint`, which
  never answers an empty bitmap; the second implementations (a painter
  with four holes, an image source with zero sizes and a missing id) are
  `crates/fulgurite-wgpu/tests/hostile_seams.rs`, each case held to the
  canvas's ink over ten frames with the atlas neither reset nor given up.
  A half guard (`w == 0 && h == 0`) passed `Empty` and failed `NoRows`,
  which is why every side is a case.
- **T97.18 filed R-k-close-17.** Checking the format and the sample count
  up front, the sibling sweep asked what else a texture can be: a mipmap
  chain, an array layer or a 3D texture each panicked inside wgpu, 3 of
  10 classes. `BlitError::NotOneImage` refuses them before any encoding.
- **T97.19: the frame `insert` answers is past every frame asked for.**
  `insert` answers `Option<u32>` (Q14 (a)), the frame to paint at; it
  moves past the last frame the renderer asked of that id (a per-entry
  atomic high-water mark, updated by `image()`), and a removed id keeps
  its mark, so an insert after a remove cannot answer a frame a GPU atlas
  still holds. A fresh id answers 0, as before.
- **T97.20: the scan holds three spellings, not the idea.**
  `check_retired_claims.py` now reads `examples/` and `fixtures/` as well
  as `crates/*/src`, refuses a run with fewer than seven phrases or a
  missing directory, and its three plants are the glasswall comment
  rebuilt and two hand-written variants (one in a fixture, broken across
  two lines; one in an example's code comment). A row first matched a true
  sentence in `lib.rs` ("larger than the atlas: it grows"); the rows stop
  at a colon or a semicolon.
- **T97.21: the restore matches on (saved variant, booted variant).**
  Only the same variant restores; a different known variant is logged
  ("saved variant `X` dropped: this build booted `Y`") and the booted one
  stands. The test needed a page enum whose variants hold `Button<u32>`
  wiring, so a variant built from `Default` is visible as unwired.
- **T97.22: the attribute matrix found four more (R-k-close-18).** Every
  attribute of the three derives was given an unknown-key, a duplicate
  and an empty case: `#[widget_class()]`, `dynamic()`, a field's
  `#[reload()]` and `#[app()]` compiled and were ignored. A container's
  own `#[widget_class("card", "card")]` was the field fix's sibling and
  went in its commit. `scripts/check_derive_attr_cases.py` holds the 24
  cells, the attributes read from the derives' own `attributes(..)`
  lists.
- **T97.23: `fill` has no unhandled twin.** Its read-back refuses a
  control that did not take the text, and a fill that should change
  nothing is a value assertion. `expect_unhandled` takes a press or a
  click; the harness test reads `harness.rs` for every `pub fn` sending
  an `input.*` request and requires each to have a landing test.
- **T97.24: three commits, one per finding, and two sweeps.** The
  empty-name sweep enumerates `Part` and `Item` by exhaustive match (ten
  cases, the bare `#` the only one that compiled); the numeric sweep walks
  `lower::PROPERTIES` through an exhaustive match on `Takes` (31 rows, 75
  values, 12 compiled at the base). `Takes::Number` is split into `Dim`,
  `Weight` and `LineHeight` on its four rows and stays for `@fills`
  stops. An unclosed `"` was checked and is not silent: no value lowers a
  string, and its block never closes. K1 +0 B on all six firmwares; K2 not
  re-measured (per-value filters and one token pass, no tree check).
- **T97.25: an edit is what the field took, not whether the text
  changed.** At zero decimals 2.499 shows "2", and "2" typed over it
  leaves the text as it was; a text-comparison flag would miss it. A
  number character the field takes is an edit; any other event is one
  when the text changed; a committed composition and a paste are; a
  preedit is not, since a cancel takes it back.

- **`just check` found two pins the M97c commits missed.** Renamed-dep's
  `a_renamed_core_derives_reloadable` asserted the enum behaviour Q2 (b)
  retired (the fixture is outside the workspace, `519e923c`); and
  `set_str_resets_ranges` showed a composition a focus loss keeps is an
  edit the first `edited` rule did not count (`ac209eb4`).

**API breaks in M97c** (D4): `BlitError` gains `NotFloatColor`,
`Multisampled` and `NotOneImage`; `ImageStore::insert` and
`insert_decoded` answer `Option<u32>`, the frame to paint at (was
`bool`); a restored widget enum keeps its booted variant; a type-level
`#[reload(..)]` other than `crate = path`, an empty attribute list and a
duplicate, empty or spaced `#[widget_class]` name are compile errors;
`TestApp::press` fails on an unhandled key, with `harness::Input` and
`TestApp::expect_unhandled` new; `.lss` refuses a bare `#`, an unclosed
`/*`, and the out-of-range numbers above, and `lower::Takes` gains `Dim`,
`Weight` and `LineHeight`.

**M97d: every arm, bound and kill rule is written in
`docs/results-costs-m97d.md` before its fix, a section a task**, and the
verdicts land there; what building found is below.

- **T97.26: the arm is a count, not a clock.** `compound_matches` calls
  per cascade, through a per-thread counter under `cfg(test)` only, so no
  firmware links it and no feature has to be turned on for the gate to
  run: 255 at depth 8 and 431,909 at 20 at the base, against a bound of
  nodes × (depth + steps + 1) written before the fix.

- **T97.26: an inert rebuild must move what it controls for.** The
  first fix read +2.0% on a simple-sheet row that never calls the
  matcher, outside the base's spread, with two "inert" controls inside
  it; those controls were unused functions the linker dropped, so every
  address stayed where it was. Controls that move the hot cascade loop
  (a never-taken branch in `steps_from`, putting `cascade_range` at the
  fix's address and 64 B past it) move the simple rows by −7.0% to +3.8%,
  and the fix lies inside them on every row: the kill rule holds against
  placement, not against the base's binary alone, which on
  `showcase-shaped` reads +2.3%. Recorded in
  `docs/results-costs-m97d.md` with all four sides, for the owner to read
  as a ruling on the rule's wording.

- **T97.27–T97.30's arms landed together, before any of their fixes**:
  `benches --bin costs-m97d` (the text area, the panic screen, the
  kept-run store, with `RunStats::held` added so the store's capacity is
  read, not only its lengths) and a walk counter on the GPU's `Runs`.
  T97.29's read-only finding is shown red by its arm: 99 walks in 100
  frames. T97.30's kill rule is made precise before building: the
  no-large-frame and partial-raster arms may lay out no more runs than
  the base, and the large-frame arm no more than the no-large-frame arm;
  that it lays out more than the base's large-frame arm is the trade Q7
  measures, not a firing.

- **T97.27: a kill-rule row that measured the allocator.** The keystroke
  row ran after the select-all paint and read +34% with the fix, which
  executes none of its code there. The 1.1 ms was glibc's dynamic mmap
  threshold, raised by the base's large display lists and never by the
  fix's; pinned, the two agree. The row now runs first on its own host.
  An arm's earlier rows are part of its later rows' setup, and the
  allocator's state is not reset between them.

- **T97.28–T97.30 shipped on their kill rules**; each verdict in
  `docs/results-costs-m97d.md` also records the readings outside a
  spread that the rule does not time. They are: T97.28's short message,
  0.4% over the control's maximum (the base's spread is widened by one
  58.9 µs run); T97.30's partial-raster arm, 1.1% over the base's
  maximum. T97.29's arm put the read-only finding red before the fix
  (99 walks in 100 frames).

- **T97.30's checks found R-k-close-19, a gate that held only on an idle
  machine.** `tests/alloc_gate_threads.rs` failed 10 runs of 60 at the
  base beside twice the core count of busy loops. The cause: the
  scheduler decides which strips a band worker draws, so a worker could
  meet its heaviest strip late and grow its own scratch then. The
  pool's scratch is levelled after each frame. Its first version used
  `reserve`, which rounds up to twice the old capacity and raised the
  pool's largest every frame (33 allocations against 25); `reserve_exact`
  does not. Two runs that read 41 a frame on a quiet machine were the
  gate's own documented shape: they were run without `--nocapture`.
- **M97d's close: a new `fonts`-gated test binary had no crate-alone
  allowance (R-k-close-20).** `just ci d2225522` failed `test-crates` on
  `area_selection_paint`, which runs under `dev-shape`; R-j-close-10's
  shape, which the M97d brief named and the agent's checks (nextest and
  `cargo test -p` with the crate's features) could not see.

## Appendix — every finding, its task and its status

<!-- ledger:start -->
| finding | severity | task | status | note |
|---|---|---|---|---|
| R-k-core-frame-1 | S2 | T97.1 | fixed | `1006a6aa`: an AT action behind a modal; T97.0 Trap x ActDefault/ActFocus 132/132 to 0 |
| R-k-core-frame-2 | S2 | T97.5 | fixed | `ffe4eaae`: `List` and `Dyn` laid out across their offer; T97.5 Layout x Resize 8 to 0, `check_wrappers.sh` reads core |
| R-k-core-frame-3 | S2 | T97.2 | fixed | `a4223418`: typed text never reveals its field; T97.0 Reveal x Text/Preedit/Commit/Paste to 0 |
| R-k-core-frame-4 | S3 | T97.2 | fixed | `567eac2e`: re-hover after an action, an edit or a resize; the resize half shown red by T97.0 (Resize/Scale/Insets/Density 2/2, 2/2, 2/2, 8/8) |
| R-k-core-style-lss-1 | S2 | T97.6 | fixed | `14c5bbce`: paint half (Q5); the cascade carries `disabled` down; T97.6 gate 142 to the two members it filed |
| R-k-core-style-lss-2 | S3 | T97.24 | fixed | `4157a57a`: a bare `#` refused; empty-name sweep 1 of 10 to 0 |
| R-k-core-style-lss-3 | S3 | T97.24 | fixed | `ab743776`: an unclosed `/*` an error at its line and column |
| R-k-core-style-lss-4 | S3 | T97.26 | fixed | `7f7c01fa`: a descendant step stops once the rest walked to the root; depth 16 50,642 calls to 136 (bound 400); kill rule held against placement controls |
| R-k-core-style-lss-5 | S3 | T97.14 | fixed | `79aa7f43`: arena_owners.rs builds every owner empty and filled (six, found from the source); three plants in `List` red there and in the scan |
| R-k-core-style-lss-6 | S4 | T97.24 | fixed | `80b5a163`: out-of-range numbers refused (Q13); numeric sweep 12 of 70 to 0 of 75, K1 +0 B |
| R-k-widgets-text-1 | S3 | T97.3 | fixed | `563ce8ed`: compose skips the single-line filter; T97.0 Filter x Preedit/Commit 10/12 to 4/12 (the rest R-k-close-2) |
| R-k-widgets-text-2 | S3 | T97.25 | fixed | `914b2486`, `ac209eb4`: an `edited` flag; 10 of 10 retypes to 0, R-i-text-2's cases held |
| R-k-widgets-text-3 | S3 | T97.27 | fixed | `3e3a5fe7`: the tint windowed to the painted lines, `caret::at` bisects; 1,000 rects to 17 (bound 19); kill rule held |
| R-k-widgets-text-4 | S4 | T97.3 | fixed | `87da0a57`: Q11; `TextArea` shared the gap, both shown red by `caret_rect.rs` |
| R-k-widgets-other-1 | S2 | T97.4 | fixed | `125c0988`: `DataGrid` and `Strip` own their arrows; T97.4 Own x Key 254 + 3 x 270 to 0 |
| R-k-widgets-other-2 | S3 | T97.4 | fixed | `5c24a46b`: `owns_arrows.rs`'s eight replaced by T97.0's key-ownership column over 31 focusable kinds; plants `Tree::owns_arrows` deleted (256) and a `Button` owning arrows (864) |
| R-k-widgets-other-3 | S3 | T97.1 | fixed | `98f89117`: veil passes navigation keys; T97.0 Trap x Key 12/112 to 0 |
| R-k-widgets-other-4 | S4 | T97.5 | fixed | `44870475`: a pad painted its cells past a narrow box; T97.5 Paint x Resize 4 to 0 |
| R-k-widgets-other-5 | S3 | T97.7 | fixed | `69633ebd`: shown red at `67254732` (an action on a closable toast: handled false, shown); the × is a focusable part (Q12); reach Key and ActDefault to 0 on it |
| R-k-shell-1 | S3 | T97.3 | fixed | `c566e511`: `caret_rect` skips `live_focus`; T97.0 Live x Caret 24/132 to 0 |
| R-k-shell-2 | S3 | T97.12 | fixed | `2caab115`: churn gates on the canvas (1.001x; 5.406x with the run store never evicting) and the GPU (heap 0.967x, runs 0.940x; 3.310x and 3.600x); three plants red by name |
| R-k-shell-3 | S3 | T97.13 | fixed | `0d340017`: alloc_gate's eleven per-variant arms, 0 and 0 both strategies; each red alone on a take-and-free on its own path (320 and 320); four spellings red by name |
| R-k-shell-4 | S4 | T97.30 | fixed | `859e015c`: the bound decays over 256-raster epochs, a reset shrinks oversized buffers; 5,394,298 B to 41,140 (bound 82,280); kill rule held |
| R-k-shell-5 | S4 | T97.28 | fixed | `963af172`: the message gets the rows the location and hint leave, cut with a count; 2,656 commands to 24 (bound 26); kill rule held |
| R-k-platform-1 | S3 | T97.8 | fixed | `d0e48358`: a pointer move is tracked under the panic screen (`WindowInput`, `WhileFailed::Track`); unit 1 to 0, live cursor leg red to green on Xephyr |
| R-k-gpu-1 | S2 | T97.17 | fixed | `ae4163ef`: an empty glyph bitmap read as a full atlas; GPU 0 px of the canvas's 246 to 246 for four holes, resets 10 to 0 |
| R-k-gpu-2 | S4 | T97.18 | fixed | `8753ea2b`: `blit_to` refuses a non-float or multisampled target up front (Q6); 5 of 7 to 0 |
| R-k-gpu-3 | S3 | T97.20 | fixed | `5fae0a95`: glasswall's 1024 px claim removed; `check_retired_claims.py` reads examples and fixtures, three plants |
| R-k-gpu-5 | S4 | T97.29 | fixed | `51f650a7`: the count term waits for twice what it kept; 99 walks in 100 frames to 1 (bound 2); kill rule held |
| R-k-agent-reload-macros-1 | S2 | T97.21 | fixed | `e67f9c0b`, `519e923c`: a restored enum keeps the booted variant and logs the dropped one (Q2 (b)) |
| R-k-agent-reload-macros-2 | S3 | T97.22 | fixed | `c96119f8`: a type-level `#[reload(..)]` takes `crate = path` only; 4 UI cases |
| R-k-agent-reload-macros-3 | S4 | T97.22 | fixed | `3f728f23`: `#[widget_class]` refuses a duplicate, an empty or a spaced name; 4 UI cases |
| R-k-agent-reload-macros-4 | S4 | T97.23 | fixed | `b1f7eb90`: `TestApp::press` fails on `handled: false`; `expect_unhandled` its twin |
| R-k-gates-1 | S3 | T97.4 | fixed | `d63709b6`: `boundary_keys` judges every page key a row lists; the review's plant red there (PageUp 0/24, PageDown 0/12) and in the matrix |
| R-k-gates-2 | S3 | T97.9 | fixed | `89d09903`: the four dispatch entries are `#[must_use]`, `let_underscore_must_use` denied; the scan reads statements; five spellings red by name, HEAD's scan green on each |
| R-k-gates-3 | S3 | T97.10 | fixed | `e36cf673`: event_matrix's `cancel` sweep (218 cases); a dead cancel arm red in PullToRefresh (2) and Toast's x (4); the scan reads `if let` and `let .. else` |
| R-k-gates-4 | S3 | T97.15 | not-reproduced | fonts masked by `fonts_masked.sh`'s mechanism, `FULGURITE_REQUIRE_GPU=1` on the RTX 4070: `parity` and `alloc` 6 of 36 FAILED on `.expect("a real face")`, so `just gpu` goes red, not green |
| R-k-gates-5 | S4 | T97.11 | fixed | `e527ca68`: the trap column runs with a passive tip open over the modal; `top_active` answering any kind red, Key 16, ActDefault 132, ActFocus 132; six spellings red by name |
| R-k-embedded-docs-goals-1 | S2 | T97.16 | fixed | `d1d84094`: depths 3-16 swept cold and partial; cold 4,288 B at depth 13 against 4,048 modelled; slope 304 for both |
| R-k-embedded-docs-goals-2 | S2 | T97.16 | fixed | `d1d84094`: the partial path's slope is 304, not 104 (fits 281-294 B a level); intercept 1,512 |
| R-k-embedded-docs-goals-3 | S3 | T97.16 | fixed | `d1d84094`: HEAD's four gate lines fit 287 B a level against the rustdoc's 272; reproduced, now fitted and held by `check_stack.sh` |
| R-k-critic-1 | S3 | T97.19 | fixed | `c62ed4eb`: `insert` answers the frame to paint at (Q14 (a)); a re-inserted id drew its old pixels on both renderers, now its new ones |
| R-k-close-1 | S3 | T97.2 | fixed | `d69b2cf4`: pass 2's activation records no taker; T97.0 Reveal x Key 18/82, ActDefault 16/18 to 0 |
| R-k-close-2 | S3 | T97.3 | fixed | `998d44f1`: `TextArea::compose` keeps a tab; T97.0 Filter x Preedit/Commit 4/12 to 0 |
| R-k-close-3 | S3 | T97.4 | fixed | `d3fcb217`: an open `Select`'s list let the page keys bubble at its ends; T97.4 Own x Key 272 to 0 |
| R-k-close-4 | S3 | T97.4 | fixed | `63c6806d`: a reveal walked past a popup into the page's scroller; T97.4 Own x Key 162 to 0 |
| R-k-close-5 | S4 | T97.5 | fixed | `73d2df7f`: `Video` laid its controls out and painted its time past a narrow box; T97.5 Layout x Resize 2, Paint x Resize 4 to 0 |
| R-k-close-6 | S4 | T97.5 | fixed | `b1c905f1`: a chooser laid its field out across its offer; T97.5 Layout x Resize 4 to 0 |
| R-k-close-7 | S4 | T97.5 | fixed | `2c7e4e8a`: a picker laid its trigger out across its offer; T97.5 Layout x Resize 8 to 0 |
| R-k-close-8 | S4 | T97.6 | fixed | `d04c86f5`: a disabled node's shadow was drawn at full strength; T97.6 gate 24 to 0 |
| R-k-close-9 | S4 | T97.6 | fixed | `fe5c9081`: nine kinds painted colours their faded state did not carry; T97.6 gate 44 to 0 |
| R-k-close-10 | S3 | T97.7 | fixed | `67254732`: Tab dismissed a window-anchored popup (a toast) as if it were a menu |
| R-k-close-11 | S3 | T97.7 | fixed | `0a8377f9` (Tabs, BottomNav, NavigationRail), `ff0fb703` (Pagination), `d514661d` (Tree), `af75d949` (MenuBar): each publishes and takes the actions a press's effect has (steps, a click, Expand and Collapse), only where they act; reach x ActDefault 16 to 0, `KNOWN` empty |
| R-k-close-12 | S4 | M97a | fixed | `ff2c00bc`: process-wide counters read across a span their binary's sibling tests advance: the walk count (per thread now) and `font_coverage`'s maps and parses (its tests serialised) |
| R-k-close-13 | S4 | M97a | fixed | `1087bb9b`: `seam-node-count-gated` gates `ToastClose`'s hand-written `node_count` as the old trait would; red for another reason (E0407) to red by name |
| R-k-close-14 | S4 | T97.10 | fixed | `b6ff05a4`: the release seeks only when it takes its own press's preview; the sweep's control 4 to 0, `CANCEL_KNOWN` empty |
| R-k-close-15 | S4 | T97.12 | fixed | `82004274`: the judge reads a file, not a pipe; reproducer 20 of 20 missed to 0, `build/gpu-hidden` red by name |
| R-k-close-16 | S4 | M97b | fixed | `3313a3f0`: `agent_transport`'s window child: the wait ends when it exits, and its exit status and stderr tail are printed; injection 63.0 s and no reason to 3.2 s with exit 3 and its message |
| R-k-close-17 | S4 | T97.18 | fixed | `9d161498`: a mipmapped, layered or 3D `blit_to` target refused; 3 of 10 to 0 |
| R-k-close-18 | S4 | T97.22 | fixed | `4c7dea29`: empty attribute lists refused; `check_derive_attr_cases.py` holds 24 cells |
| R-k-close-19 | S3 | T97.30 | fixed | `5f2f9c1f`: every band worker's scratch levelled to the pool's largest; under load 10 of 60 to 0 |
| R-k-close-20 | S4 | M97d | fixed | `8a5f6aca`: `area_selection_paint` allowed in `scripts/zero-tests-alone.allow`; `test-crates` for the shell unallowed 1 to 0 |
<!-- ledger:end -->
