# M98 — fixing the review at `f0cbf519`

> **Written 2026-12-06.** The review is `docs/results-review-f0cbf519.md`
> ("R7"): 43 findings, no S0 or S1, 6 S2, 28 S3, 9 S4. This plan fixes all
> of them in four groups, each closing on its own `just ci-verify`. **R7's
> Q1–Q5 and this plan's Q6–Q13 were DECIDED 2026-12-06, all as
> recommended (§4).**
> **M98a DONE 2026-12-06: `just ci-verify db37929e` green** (38 steps, 0
> failed, 0 skipped) on its first run. Filed R-m-close-1..3 (3 of Q9's 15).
> Its trigger for the targeted round over R7 §5's unread list (§3) fired.
> **M98b DONE 2026-12-07: `just ci-verify 2ccfb4de` green** (39 steps, 0
> failed, 0 skipped) on its first run. Filed R-m-close-4, -5 (5 of Q9's 15
> in all); built M99's T99.21 inside T98.16 (Q11). Ledger: 36 fixed, 12
> open (M98c, M98d).
> **M98 DONE 2026-12-07: `just ci-verify 7bbd0fbe` green** (39 steps, 0
> failed, 0 skipped) on its first run, one record for M98c and M98d.
> Ledger: 51 of 51 fixed (R-m-close-1..8, 8 of Q9's 15). T98.30 (Q5) is
> not built: its fix is what `font_heap.rs` refuses (§7); T98.37 is not
> built (Q4).
> **Revised 2026-12-06 after three adversarial reviews of this plan (red
> showings and gates; mechanisms against the code; completeness and
> process): 71 findings, 11 blocking (9 distinct), 44 should-fix, 16 nits
> (§6).** Every blocking finding is corrected in its task; one nit is
> rejected in part, with the evidence.

## 0. Where it stands

- **The review built nothing.** Its probes are under
  `target/review-probes/r7-*` and are not committed. Several tasks below
  turn a probe into a committed test; the probe is the red reading's
  source, not the gate.
- **The appendix is the ledger**, held by
  `python3 scripts/check_review_ledger.py m98` in `just static`, which
  prints its counts by status. All 43 rows are `open`.
- **What R7 says about M97:** no M97 fix reopened as written. But every
  structural scan M97 kept passed a member spelled another way (R7 §3 A,
  twelve findings), so M97's rule 2 ("a scan is shown red on a member in a
  new spelling") held only for the spellings each scan was taught. Adding
  spellings one at a time does not converge.
- **The second cause is enumeration** (R7 §3 B). The behavioural gates are
  real, but each is fed a hand-written list (the matrix's own 17-variant
  enum, the role table's `named: false` rows, the `selectable` exemption)
  or a fixture that cannot exhibit the case (the cancel sweep never presses
  again; the stack slope is fitted on the one shape the constant came
  from).
- **The third is a rule re-implemented per path** (R7 §3 C, D): the modal
  trap per routing path, M36's guard per `Session` method, the panic reset
  per field.
- **Five findings were confirmed by reading only**: R-m-core-style-lss-3,
  R-m-widgets-other-4, R-m-platform-3, R-m-platform-5 and R-m-critic-2.
  **The critic's two (R-m-critic-1, -2) were seen by no skeptic.** Each of
  these six is shown red before it is fixed, or recorded `not-reproduced`.
  Their tasks say so.
- **Checked against the code at `27f831e1`** (the review's commit plus its
  own doc commit), and again by the plan's reviewers at `1e33453d`: every
  file and line a task cites below was read. Where R7's citation or claim
  does not match the code, the task says so (T98.0, T98.4, T98.33).
- **Groups (§3):** M98a routing, guards, resets and line breaks; M98b gates
  that cannot be spelled around, and the stack model, beside M98a; M98c
  costs, each with a kill rule; M98d the S4 tail, with M98c and after
  T98.7.
- **Base: `f0cbf519`**, the review's commit. AGENT.md's M98 entry names it
  as `**Base: `f0cbf519`**`, which is what `scripts/check_default_crates.sh`
  (M84's K2, a crate count) reads when `main` contains the commit under
  test. M61's K2 (the warm-build time of `include_lss!`) is a different
  gate; T98.7 names which it means.

## 1. The protocol every task follows

M97's §1, unchanged: red first, one finding per commit, both directions in
one session, no wall-clock or idle-machine dependence, docs current in the
same commit, two placement controls for any instruction-count kill rule, a
sibling sweep that is an assertion and not a list, a family gate that is
behavioural where it can be, and each cell of a matrix shown red on its
own. R7 adds five rules, M97's building adds five lessons, and this plan's
review adds three process rules.

**R7's rules.**

1. **An enumeration is mechanical, or it is not an enumeration.** A gate's
   members come from the program (the catalogue's nodes, a heap, a frame),
   from the compiler (an exhaustive `match` or a full trait `impl` written
   where `#[non_exhaustive]` does not apply, so a new member does not
   compile until it is decided), or from a parser over the source (T98.7's
   index, Q2), whose blind spots are stated and asserted. Never from a
   hand list and never from a text regex. Data that must stay by hand (an
   exemption, a reason) is checked by behaviour: a reason that claims a
   behaviour is a test of that behaviour (the `selectable` exemption
   claimed a keyboard path that does not exist, R-m-widgets-text-3).
2. **Allow the shapes that are right; refuse everything else.** A scan
   that lists the shapes of misuse (`let _ =`, `_ =`, `- 1`, `drain(..)`)
   is beaten by the next shape. A scan that lists the shapes of correct
   use (the answer is a branch condition, a binding that is read, a return
   value of a `#[must_use]` function) refuses a new shape by default.
3. **Each remaining scan's plants are R7's planted-mutation set for it**,
   in addition to M97's: the spellings in R7 §3 A's table, each planted
   into a real file in the selftest copy, red by name. A scan that cannot
   be made spelling-independent has its claim withdrawn (its header and
   every doc that cites it narrowed to what it holds) and is paired with a
   behavioural gate, or deleted. **It is never widened by one more
   spelling.**
4. **A gate's input spans the domain its claim quantifies over.** "The
   largest slope, whatever the shape" is swept over several shapes; "every
   receiver ignores a cancel" presses again after it, inside the same
   receiver. The gate prints the domain it covered (the shapes, the
   variants, the kinds, the members) beside its count, asserts the setup
   happened (the press was handled by the node it meant, the drag began),
   and the task asks what the fixture contains, not only whether its
   assertion can fail (M29/T29.0's lesson, again at M97/T97.0's
   `Marked x ActDefault`). A membership taken from the behaviour under
   test is taken instead from an independent answer, with a floor.
5. **A kill rule on instruction counts or the CPU clock is judged against
   the larger of the base's spread and a placement control's spread**
   (Q4, if decided so; M95 set the controls, M97/T97.26 showed why). A
   placement control moves what it controls for: an inert change that the
   linker drops is not one.

**M97's lessons, binding here.**

6. **A plant that rebuilds old code covers its hand-written variants**
   (R-k-close-13), and fails at the site it names: its EXPECT line matches
   the error the gate should give, not the first error the build happens
   to meet.
7. **A child process's failure keeps its reason** (R-k-close-16). A live
   leg or test that waits on a child ends the wait when the child exits and
   prints its exit status and stderr tail; a silent timeout is not a
   reading.
8. **Every new gate is shown under synthetic load** (twice the core count
   of busy loops) as well as quiet (R-k-close-19,
   `docs/results-load-independence.md`). A counter read across a span is
   one its sibling tests may move (R-k-close-12): a test that reads a
   process-wide counter is alone in its binary, holds a lock every sibling
   takes, or reads a per-thread counter.
9. **A test binary gated by a feature or a `cfg` has its crate-alone
   allowance** in `scripts/zero-tests-alone.allow` (R-j-close-10,
   R-k-close-20). nextest and `cargo test -p` with the crate's features
   cannot see the miss; only `just ci`'s `test-crates` step can, so a task
   that adds such a binary runs `scripts/test_crates.sh` for its crate
   before it calls itself done. **Each task below that adds one names it,
   its features and its allowance line** (T98.6, T98.12, T98.25, T98.34).
10. **An arm's earlier rows are setup for its later rows** (M97/T97.27):
    the allocator's state is not reset between them, so a kill-rule row
    runs first on its own host, or says what ran before it. A warm-up is
    longer than any store's cap (M97/T97.12).

**This plan's review adds.**

11. **Every plant names its selftest tier.** A plant that needs a compile
    is `build`; one that needs qemu or a GPU is `slow`; only a check in
    `just static` has a `static` plant. A check that leaves `just static`
    (T98.7's scans) takes its plants with it, and the retired script's
    plants are removed in the same commit. `check_static_plants.sh` also
    reads the recipe the index's scans run from (T98.7), so a scan there
    with no plant is refused as a static check is.
12. **CI's display is fresh for each close.** Before each group's `just
    ci-verify`, `:73` is restarted, or its render-device handle count is
    read and printed and the Xephyr restarted above a few thousand (M97c's
    first run failed on 42,652 leaked handles); nothing else drives that
    display during the run (M96's lesson).
13. **A finding whose fix needs the index lands its index half with
    T98.7.** A task in M98a whose sibling sweep reads the index (T98.4's
    hook list, T98.6's users) ships its behaviour first, and the index
    assertion lands in M98b's close, named in §3.

A member a gate finds that is not already a finding is filed as
`R-m-close-<n>` in R7's §7, with a ledger row here, under Q9's cap.

**Every task that changes core or derive-emitted code** runs `just
firmware-delta <parent>` (K4: 550 B per task on `firmware_interactive`, on
the `size` profile) and `just stack`, and prints both in its commit body.

## 2. The tasks

### M98a — routing, guards, resets and line breaks (first)

**T98.0 — the matrix enumerates `Event`, `Action`, `Key` and the host's
entries: R-m-critic-2 (Q6).** Unverified and read only: **shown red first,
or `not-reproduced`.**

- **Red.** In a scratch copy, add a variant to `fulgurite::event::Event`
  and one to `Action`, with arms in the two matches in core that are
  already exhaustive (`Event::is_focus_input` at `event.rs:626` and
  `Event::position` at `:664`), or core does not compile and the matrix
  never runs. Then `every_cell_is_decided`
  (`crates/fulgurite-widgets/tests/event_matrix.rs:558`) stays green,
  because it walks the test's own `enum V` (`:297`) and `VARIANTS` (`:317`,
  17 hand-listed). Printed beside it: the variants of `Event` (21, at
  `event.rs:265`) and `Action` (9, `:551`) with no row: 14 of `Event`
  (`Touch`, `ContextRequest`, `PointerCancel`, `PointerLeft`, `Hover`,
  `Focus`, `Leave`, `ScrollEnd`, `Linger`, `Reveal`, `Modifiers`,
  `Visibility`, `Menu`, `Theme`) and 7 of `Action` (`Increment`,
  `Decrement`, `SetValue`, `Expand`, `Collapse`, `ContextMenu`,
  `ScrollPage`). R7 counted 8 of `Event`; it listed the ones a person
  sends, and the code has 14.
- **R7's fix shape cannot be built where it says.** "An exhaustive `match`
  from `Event` and `Action` onto `V`, with no wildcard arm" does not
  compile in `fulgurite-widgets`: both enums are `#[non_exhaustive]`
  (`event.rs:264`, `:550`, since M92/T92.23), and outside the defining
  crate a match on one must have a wildcard arm, which is exactly what lets
  a new variant through. Rust 1.94 has no stable lint for omitted patterns.
- **Fix (Q6).** Core gains a kind enum for each of `Event`, `Action` and
  `Key` (call them EventKind, ActionKind and KeyKind), exhaustive and not
  `#[non_exhaustive]`. **Each kind enum and its `ALL` array are written
  from one `macro_rules!` token list**, so neither exists without the
  other (a const assertion over indices catches an insertion but not a
  variant appended at the end, and `variant_count` is unstable).
  `Event::kind()`, `Action::kind()` and `Key::kind()` are exhaustive
  matches inside core. A variant added to `Event` then fails core's
  `kind()`; its kind fails the matrix's `match` on the kind (no wildcard);
  and the row is run because rows iterate `ALL`.
  **The host's entries are rows too.** Nine of `V`'s 17 (Preedit, Commit,
  Paste, Caret, Copy, Resize, Scale, Insets, Density) are `Session` and
  `Host` entries, not events. They are taken from T98.4's compiler-held
  `Session` wrapper, which a macro writes beside a list of its methods'
  names: every required method of the trait must appear, so the list is
  complete, and the matrix requires every name to be a judged row or `Na`
  with a reason.
  The trap keys (`event_matrix.rs:974–989`) become KeyKind's `ALL`, each
  judged or `Na` with a reason, so `Key::Menu` and `Escape` are no longer
  added by hand. The trap fixtures gain the shapes R7's members need: a
  modal whose panel holds one control beside a page with a singly
  focusable sibling (R-m-core-frame-1), a non-passive popup open inside the
  modal (R-m-core-frame-2), an outer `ContextMenu` around the page
  (R-m-critic-1), and the `Veil` under an ancestor that has a handler and
  consumes a press (a clickable `Card`), so a walk that leaves the span has
  somewhere to land (T98.1). Their failures are `KNOWN` entries until
  T98.1, which is T98.1's red showing.
- **Size.** About 21 new event and action kinds, the Key kinds and nine
  host entries, by ten rules: some 300 cells, most `Na` with a reason. The
  applicable ones are estimated at 30–50, each shown red alone under M97's
  rule; a cell whose known member's defect is its plant needs no second.
  The commit body lists every cell with its injection and count.
- **Gate.** The matrix itself. Two `build`-tier plants: one adds a variant
  to `Event` (with the two existing arms) and must fail to compile core at
  `kind()`, its EXPECT line matching `kind` in the error; one appends a kind
  to the macro list without a matrix row and must fail to compile the
  matrix with E0004 at the matrix's match. Both directions in one session:
  the plants red, the tree green.
- **Docs.** The matrix's module doc ("a variant added to the enums below")
  says where each enumeration comes from; `event.rs`'s rustdoc for the
  kinds says why they exist (a test outside core cannot match a
  non-exhaustive enum exhaustively).
- **Checks.** `just firmware-delta` (the kinds are unused by every
  firmware, expected +0) and `just stack`.
- **Stop (Q9).** R7's tasks always complete. New members past Q9's cap
  are not fixed in M98a; they are re-planned as M98a′.

**T98.1 — one trap for every routing path: R-m-core-frame-1,
R-m-core-frame-2, R-m-critic-1 (Q3).** R-m-critic-1 is unverified:
**shown red first, or `not-reproduced`.**

*(Note, 2026-12-09: "every walk" missed one. `dispatch_at`'s own Tab walk
took no trap, and a topmost overlay that was neither the modal nor a menu
Tab closes (a window-anchored snackbar) fell through to it; M100/T100.0,
R-o-core-frame-1, hands every focus walk a `FocusScope`,
`docs/plan-review-fixes-fc924cb5.md`.)*

- **Red.** Each is T98.0's `KNOWN` entry, reproduced from R7's probes as
  committed cases. R-m-core-frame-1: after Right from the modal's only
  button, focus is Some(1) behind it, not Some(5); with Right and Enter in
  one pump the control behind runs once
  (`target/review-probes/r7-core-frame/probe/tests/modal_arrow.rs`).
  R-m-core-frame-2: a press elsewhere on the dialog leaves its menu open,
  two overlays, and the other button ran once (`menu_in_modal.rs`, its
  control passing). R-m-critic-1: a right press on the modal's button and
  `Key::Menu` with focus on it each open the page's context menu
  (`target/review-probes/r7-critic/probe/tests/ctx.rs`).
- **The span is the topmost modal's, not the topmost overlay's.** The
  first draft's routine was "[`top_active`] plus `is_modal`", what the
  Action arm at `pass.rs:654–662` computes. That switches the trap off
  whenever a menu is open above the modal: `top_active` (`:2080`) answers
  the topmost non-passive overlay, a menu `Popup` is non-passive
  (`overlay_takes_focus`), and `is_modal` on the menu is false. So the
  routine is **the topmost entry whose node `is_modal()`, scanning the sink
  in reverse past any non-modal entry above it**, and the Action arm is
  corrected to it (it has the same hole today).
- **Fix.** `overlaid` (`pass.rs:435`) computes that span once and passes
  it into `dispatch_at` (`:1147`, which has no overlay list) as an
  `Option` of a node range; `dispatch` (the firmware path) and every
  caller with no overlays pass `None`. Every ancestor walk that starts
  inside the span stops at the span's root:
  - the arrow group walk's wrapper climb (`:1431–1444`);
  - focus-on-press (`:1648`), pass 1 (`:1800`), the activation redirect
    (`:1870`) and pass 2's handler walk (`:1918`): a `Veil` declines what
    bubbles from its panel (`veil.rs:413–418`), so a press or Enter on
    modal content nothing in the panel takes reaches a page ancestor's
    handler today;
  - `deliver` (`:1080`, its walk at `:1097`);
  - `request_context` (`:845`), which also refuses a start node outside
    the span, so `request_context_at`'s touch route and `secondary`'s
    re-hit cannot begin behind the modal. Context menus inside the dialog
    still open (Q3).
  `dismiss_outside` (`:694`) dismisses the overlays stacked above the
  topmost one the press hit, instead of returning as soon as any overlay is
  hit (a `Veil` hits its whole box, `veil.rs:370–383`). Then `secondary`'s
  re-hit after a dismissal (`:772`, `state.tree().hit(..)`, which ignores
  the overlays still open) is `hit_test_overlaid` over the entries that
  remain.
- **Siblings.** The paths are enumerated by behaviour: T98.0's trap column
  judges every event, action, key and host kind, with the modal open and
  again with a menu open inside it. **The Touch cell holds a primary touch
  and advances the host's clock past the long-press threshold**, so it
  reaches `request_context_at` from `driver.rs:742` (a tap never does), and
  asserts that the request fired; its control does the same long press
  outside the modal and opens the page's menu.
- **Gate.** The trap column and its fixtures, and one plant per path,
  `build` tier, each red by name in the cell that path serves: the span
  check removed from the arrow climb, from pass 1, from pass 2, from
  `deliver` and from `request_context`; the span computed as the first
  draft's `top_active` (red only in the menu-over-modal pass); and
  `dismiss_outside` reverted to returning on any overlay hit (red in
  R-m-core-frame-2's cell, since that fix asks no span).
- **Docs.** `pass.rs`'s rustdoc on the routine and on each walk;
  `docs/00-handoff-static-tree.md`'s modal-trap section if it names the
  paths.
- **Checks.** `dispatch_at` is in every firmware: `just firmware-delta`
  and `just stack`.

**T98.2 — an action a receiver did not aim at: R-m-widgets-other-2.**

- **Red.** An open `Collapsible<Collapsible<Label>>` and an open
  `Collapsible<PickList<2>>`; `Action::Collapse` posted to the closed inner
  node folds the outer section (`outer open = false`,
  `target/review-probes/r7-widgets-other/probe/tests/bubble.rs`).
- **Fix.** `Collapsible`'s Expand and Collapse arms
  (`crates/fulgurite-widgets/src/split.rs:732–733`) take `cx.target ==
  cx.node`, as its pointer and key arms and `SplitPane` and `PaneGrid`
  already do.
- **Siblings.** A matrix column, "bubble": every action kind (T98.0's
  enumeration) posted to every catalogue node; when the target declines
  it, no ancestor's `NodeState` or the application's messages change.
  Two kinds bubble by design and are `Na` with their reasons, each reason
  held by a case: `Default` (pass 2 runs an ancestor's handler) and
  `ContextMenu` (M90/T90.3: `request_context` walks parents, `pass.rs:1255`).
  `ScrollPage` is judged, and the task records whether it bubbles to an
  enclosing scroller by design.
- **Gate.** That column, red on `Collapsible` today and on a plant that
  drops `SplitPane`'s target guard.

**T98.3 — a release is judged where it lands: R-m-widgets-other-1.**

- **Red.** Press a closable `Toast`'s ×, move 150 px down, release: the
  toast hides; the same with a cancel does not (`toast-close ...
  release != cancel`,
  `target/review-probes/r7-widgets-other/probe/tests/mat.rs`).
- **Fix.** `place` stores the ×'s box (only `close_x` is stored today), and
  the captured `PointerUp` arm (`surface.rs:1051–1053`) tests the release
  against it, x and y, both bounds.
- **Siblings.** A matrix column, "drag off": every catalogue node pressed
  at its middle and 6 px from its right edge, then moved off **vertically
  only** and, separately, **horizontally only**, to a point outside both
  the pressed node and the node under the release point; then released or
  cancelled. A release that differs from a cancel fails, except the kinds
  that act on release by design, each with its reason (the pickers' pad,
  R7's two others).
- **Gate.** That column. Plants: the y bound dropped alone (red on the
  vertical drag) and the x upper bound dropped alone (red on the
  horizontal one); the column prints, per plant, which drag turned it red.

**T98.4 — M36's guard covers every `Session` entry: R-m-shell-1.**

- **Red.** `target/review-probes/r7-shell/guard`: a widget panicking in
  `cursor_at` under `Local<_, Recovering>` with the pointer over it;
  `session.cursor()` lets the panic escape (escaped=true, failed()=false),
  while the paint control is caught. Committed as a case beside
  `tests/panic_queue.rs`.
- **R7's claim, corrected.** The window does not ask `session.cursor()`
  while the panic screen is up: `crates/fulgurite-winit/src/lib.rs:1487–1495`
  applies the default arrow and returns before `:1542`. The defect is the
  one shown: a cursor hook's panic in a running window escapes the session
  and kills the process instead of raising the screen.
- **`caught` is not the fix.** The first draft routed `cursor` through
  `caught` (`session.rs:915`), which answers its fallback and records
  nothing, so no screen would ever go up and this task's own gate stays red
  (`deadline()`'s rustdoc at `:946–958` says so). **`Session::cursor`
  takes `&mut self` and goes through `guarded`** (`:905`), with the
  default arrow as its fallback, as `caret_rect` did in M80/T80.5
  (`:242–247`). The ABI stamp moves, which D4 allows; the window, the hot
  module and `fixtures/miri-reload` follow. The cursor is asked after the
  frame, so **when `failed()` flips there the window requests a redraw**,
  or an idle window shows no screen.
- **`resize` and `set_scale` are not guarded whole.** `Host::guard`
  (`lib.rs:977–980`) does not run `f` at all while a failure is kept, so a
  guarded resize during the screen would be dropped: the screen drawn at a
  stale scale and, after R, the application laid out at its old size
  (R-close-1's shape). The size, scale and insets are applied unguarded;
  only the widget-code half is guarded: `view_moved` (`lib.rs:1581`, called
  from the resize at `:1689` and the scale change at `:1892`) runs
  `remedia` (`:1561`) under the guard, or is marked owed and run inside the
  next frame's guarded entry. `set_insets` (`:1905`) is listed with them.
- **Siblings, enumerated by the compiler.** A test-side wrapper implements
  `Session` (and its supertrait `FrameSource`) for a session holding a
  hostile widget (every `Node` hook the host can reach outside a guarded
  frame panics when armed). Every `Session` method is required (the trait
  at `session.rs:215` has no provided method), so the wrapper does not
  compile until a new method is decided. `FrameSource`'s provided methods
  (`frame_rgba`, `fetch_rgba`, `session.rs:50–53`) are not forced, and are
  listed by T98.7's index. A macro writes the wrapper and the list of its
  method names, which T98.0's matrix reads. Each method is declared
  **guarded (raises the screen)** or **caught (a silent fallback, with its
  reason)**, and asserted as such: a guarded one sets `failed()`; a caught
  one answers its fallback and its reason is held by a case (`title`'s
  fallback text is on screen). `copy` is caught today (`:1094`) and is the
  same shape as `cursor`: shown red (a panic in a selection read raises
  nothing), it is filed `R-m-close-<n>` and moves to `guarded` too.
- **Gate.** That test; a case that resizes and changes the scale while the
  screen is up, retries, and reads the host's size and scale equal to the
  last ones given; and a live site in `fixtures/panic-app` (SITE 13, a
  widget whose `cursor_at` panics when armed) driven by
  `scripts/panic_drive.py`, whose site range (`range(1, 13)` at `:83`)
  grows to 13. Red today as a dead window. The leg checks the pid it drove
  and keeps the child's stderr (rule 7). The hostile widget's hook list is
  checked against `Node`'s methods by T98.7's index, in M98b's close (rule
  13).
- **Docs.** `session.rs`'s rustdoc for each entry whose guard changed;
  `docs/plan-panic-recovery.md`'s "one guarded entry" claim if it lists
  entries.

**T98.5 — the panic reset and the window's reset name every field:
R-m-platform-1, R-m-platform-5.** R-m-platform-5 is read only: **shown red
first, or `not-reproduced`.**

- **Red.** R-m-platform-1: `target/review-probes/r7-platform/heldkey`
  committed in `tests/panic_queue.rs`: an Enter-activated handler panics,
  retry, a fresh whole press counts 1, want 2 (Space the same).
  R-m-platform-5: the window's per-window platform mirrors become one plain
  value (below), and a unit test of its reset over a suspend reads
  `cursor_shown` still `Text`, want `Default` (`lib.rs:3132–3145` and
  `open_window` at `:3243` leave `windows.rs:121` alone). The value is
  moved first, in its own commit with no behaviour change, so the test
  needs no live `Window`.
- **Fix.** `Host::recover_from_panic` (`lib.rs:1072–1094`) resets
  `InputState` by struct update from `Default`, naming only what it keeps:
  `focus` **with `focus_published`** (they are coupled: `publish_focus` at
  `pass.rs:2474` clears the old node's `focused` bit only through
  `focus_published`, and the reset loop clears `pressed` and `hovered`,
  not `focused`, so dropping it alone would leave two focus rings after the
  next move), the modifiers and focus visibility. `held`
  (`pass.rs:1270–1275`) and any field added later are reset by default.
  The window keeps the values that mirror the platform window
  (`cursor_shown`, `title_shown` at `windows.rs:124`, and whatever else
  `open_window` sets once) in one value, replaced whole when a window is
  dropped. **On `Focused(false)` the window calls a new `Session` method
  that forgets held keys** (D4 makes the addition free); posting synthetic
  key-ups was rejected because they would reach the program's key hook,
  and X11 already synthesises its own, so a double release would need
  showing harmless. winit's Wayland back end sends no release on focus
  loss.
- **Siblings, enumerated by behaviour, with the setup asserted.** A test
  drives a host into a state where every `InputState` field differs from
  its default, and **asserts that before the panic**: both `Debug` texts
  are split into `name: value` pairs, and every field outside the kept set
  must differ from `InputState::default()`'s, failing by field name. (The
  first draft compared only after recovery, which a field nobody set before
  the panic passes whether it was reset or not; `WriteCount` compares equal
  always, `event.rs:936–938`, so the comparison is by text.) A new field
  then fails the setup until it gets a stimulus or a kept-reason. After the
  panic and recovery, the `Debug` text equals the default plus the kept
  fields, and a focus move after the retry leaves exactly one `focused`
  bit. The window's value is held the same way.
- **Gate.** Those tests. Plant (`build`): the reset written as a hand list
  of fields without `..Default::default()`, minus `held`, red by name at
  `held`. The Wayland trigger is shown by a unit test of the window's
  focus-loss path; driving it on a compositor needs injected keys under
  weston, which no script has, so that half closes as a unit showing and
  the ledger says so.
- **Docs.** `recover_from_panic`'s rustdoc (it lists what it releases);
  `docs/plan-panic-recovery.md` §2.2 if it lists fields.
- **Checks.** `InputState` is core: `just firmware-delta`.

**T98.6 — every line break a measurer makes is one the filters know:
R-m-widgets-text-1.**

- **Red.** `target/review-probes/r7-widgets-text/fuzz/src/bin/ls.rs` and
  `ell.rs` as committed cases: a single-line `TextInput` keeps
  `"hello\u{2028}world\u{2029}X"` (one-line box, caret at line 3's x on
  line 0); an `Ellipsis` `Label` holding U+2028, U+2029 or a lone `\r`
  lays out on two lines, uncut.
- **Fix.** One predicate, in core (reachable from `fulgurite-text`, which
  depends on core), for "this character ends a line", equal to the
  Shaper's `line_separator` (`crates/fulgurite-text/src/lib.rs:276`: LF,
  CR, VT, FF, NEL, U+2028, U+2029), which the Shaper then calls. **There
  are four measurers, not two**: Basic and Complex, and in core
  `BakedFace` (`font.rs:70`, whose rustdoc says only `'\n'` breaks) and
  `BlockMetrics` (`cx.rs:413`). The two core measurers break at the
  predicate's set too, so all four agree. Its users: `edit::printable`
  (`edit.rs:117`) drops them from single-line text and normalises them to
  `'\n'` in multi-line text (CRLF stays one break); `TextInput`'s
  `Event::Text` arm (`input.rs:1168`); `fit::cut` (`fit.rs:53`) ends the
  visible line at the first of them, not only at `'\n'`; `TextArea`'s
  logical-line helpers; and `rich.rs`, `selectable.rs` and Markdown, which
  handle `'\n'` themselves.
- **Siblings, enumerated by behaviour (rule 1).** The predicate is not a
  list someone keeps. For each of the four measurers, one string holds
  every scalar value of the Basic Multilingual Plane and the assigned
  line-break characters beyond it, each between two letters, shaped once;
  a cluster's line index says which characters broke a line. The set that
  breaks must equal the predicate's, per measurer. (Not circular: Complex
  breaks from `unicode_linebreak`'s mandatory class, `lib.rs:353`, and
  Basic from fontdue, not from `line_separator`.) If Basic and Complex
  disagree with each other, that is filed as an `R-m-close` member, not
  absorbed. The matrix's filter column then judges "no character the
  predicate names reaches a single-line value", iterating that set instead
  of `is_control`. The predicate's users are listed by T98.7's index
  (every literal `'\n'`, `split('\n')`, `find('\n')` and `lines()` in the
  widgets crate), each the predicate or a reason, in M98b's close (rule
  13).
- **Gate.** That sweep, red on a plant that drops U+2029 from the predicate
  (and on today's code, where the filter's set is `is_control`); the
  filter column; the `Ellipsis` cases. The sweep needs a real face and the
  Complex measurer: its binary is `fonts`- and `shaping`-gated in the shell
  crate, with its `zero-tests-alone.allow` line (rule 9), and it prints the
  scalars it shaped per measurer.
- **Checks.** `fit::cut` and `BakedFace` are in the leaf firmware, so `just
  firmware-delta` and `check_text.sh` judge them.
- **Docs.** `printable`'s, `cut`'s and `BakedFace`'s rustdoc;
  `docs/results-embedded.md` only if a headline moves.

### M98b — gates that cannot be spelled around (beside M98a)

Each scan R7 planted is replaced by a parser-fed enumeration feeding a
behavioural gate, or narrowed and paired (rule 3). **T98.7 lands first in
this group**; T98.8–T98.16 read its index, and so do T98.23, T98.34,
T98.36 and the index halves of T98.4 and T98.6.

**T98.7 — one source index, parsed (Q2).** Closes nothing alone; every
scan task in this group stands on it.

- **Where.** `tools/source-index`, a workspace member with `publish =
  false`. It is not under `crates/`, so `check_manifests.sh` (which holds
  published crates to licences and a description) and
  `scripts/test_crates.sh` (`crates/*` only) do not reach it, and nothing
  shipping depends on it. **The comparisons live in its own tests**: it
  dev-depends on `fulgurite`, `fulgurite-widgets` and `fulgurite-shell`
  and includes the catalogue by `#[path]`, so no shipping crate's tests
  depend on `syn` and nothing changes `fulgurite-widgets`' or
  `fulgurite-shell`'s own test builds.
- **What.** A small library on `syn` with `full` and `visit` producing the
  index: every `.rs` under `crates/*/src` (recursively, independent of the
  module tree), and `examples/` and `fixtures/` where a scan reads them;
  every `impl` by its trait's last path segment however it is qualified or
  wrapped across lines; `use` renames (`use crate::caret::spans as tint`);
  every call site by function path (resolved through `use`) or method
  name; every macro invocation's tokens, so an identifier inside `matches!`
  is seen; every struct field and function parameter with its declared
  type, aliases resolved within the workspace.
- **What it cannot see, stated and asserted.** Items a `macro_rules!`
  emits with metavariable types (`stateless!`, `widgets/src/reload.rs:500`;
  `no_handlers!`, `widgets/src/ops.rs:977`; `leaf_common!`,
  `fulgurite/src/ops.rs:1597`, which emits `place` inside `Node` impls);
  impls the derives emit through `quote!`; blanket impls on a type
  parameter; `include!` and OUT_DIR code; **and any receiver's type**:
  `syn` has no type information, so a method name alone cannot tell
  `OverlaySink::len` from `Vec::len`. A scan may use a receiver's type
  only where the index can read it declared (a parameter, a field, a
  generic bound). These limits are in the crate's rustdoc and in each
  scan's header, and self-test fixtures the index must report as
  **unseen** (a `macro_rules!`-emitted `impl Node for $t`) make them
  assertions, not discoveries.
- **Self-test.** The index is held to R7 §3 A's whole planted-mutation set
  (each a fixture file under the crate's tests): a qualified
  `fulgurite::widget::Node for`, a rustfmt-wrapped impl header, a
  submodule, an alias, a UFCS call, a `type` alias, a `hashbrown` path, a
  pattern inside a tuple, an `Option` and a `matches!`. Each must be found.
- **How it runs.** A recipe of its own, `just scans`, runs the crate's
  tests; `scripts/ci.sh` gains it as a step, so `ci_verify.py`'s full step
  set grows by one in the same commit. `check_static_plants.sh` reads
  `scans:` beside `static:` (rule 11). Each scan that moves leaves `just
  static` in the commit that replaces it: its script and its `static`
  plants are removed, its new plants are `build` tier, and AGENT.md's
  "They run before any compile" names which checks no longer do.
- **Cost.** The macros crate already depends on `syn` with `full`; `visit`
  is enabled nowhere today, so a workspace build that includes the index
  crate unifies it into the derives' `syn` and rebuilds `syn` and
  `fulgurite-macros` once. M61's K2 (the warm build of `include_lss!` and
  the derives) is measured before and after. If it moves past its bound,
  the crate leaves the workspace with its own lockfile, as
  `benches-competitive` does, and `check_locks.sh` and `just scans` learn
  its path. M84's K2 (`check_default_crates.sh`, the default window's crate
  count) cannot move: no default build reaches the crate.
- **If Q2 is no.** T98.8–T98.16 each withdraw their scan's claim (header,
  `just static`'s comment, every doc that cites it) and keep or add only
  the behavioural gate named in the task. T98.4's and T98.6's index
  halves, T98.23's and T98.36's sibling lists and T98.34's check are hand
  lists instead, each with a behavioural case per member and its claim
  narrowed to the members it lists.

**T98.8 — the catalogue and the arena owners, found by the index:
R-m-gates-2, R-m-core-style-lss-1.**

- **Red.** R-m-gates-2: `node_impls()` (`a11y_roles.rs:229–249`) copied
  verbatim finds `{Card}` of four planted impls (plain, qualified, wrapped,
  in a submodule), `target/review-probes/r7-gates/nodeimpls`.
  R-m-core-style-lss-1: an owner written `impl fulgurite::widget::Node for
  Owner` whose `arena_mut` reads `.first_mut()` and answers `Option::None`
  passes `arena_owners.rs` (`owners_in_source`, `:109`) and
  `check_arena_mut.sh` (7 owners counted, nothing flagged,
  `target/review-probes/r7-core-style-lss/arena`).
- **Fix.** The index's test compares its `Node` impls with the catalogue's
  rows and its `arena_mut` owners with `arena_owners.rs`'s cases (both
  included by `#[path]`); `node_impls()` and `owners_in_source` go.
  `check_arena_mut.sh` is retired (M97 Q9: kept only where it holds a site
  behaviour cannot reach): with the owners found by the parser, every
  owner is in the empty-and-filled sweep, which is the behaviour. Its
  plants are removed with it and rewritten into real owners for the sweep.
- **Gate.** Four `build` plants (qualified, wrapped, submodule, and the
  `.first_mut()` / `Option::None` owner), each red by name; the tree
  green.

**T98.9 — every container, found from the program: R-m-gates-7.**

- **Red.** `Frame2<W>` laying out its child by UFCS
  (`Node::layout(&mut self.inner, ..)`) and `Frame3<W>` by `.layout (`
  leave `check_wrappers.sh` at "containers 31" (`:44`'s `lays`).
- **Fix.** "A body that calls `layout`" is still a spelling: a container
  that lays out its child through a helper (`fulgurite::ops::lay_in_margin`,
  `ops.rs:916`, a public one only the derive uses today) or one the derive
  emits (`macros/src/lib.rs:1801`, `:2680`) is invisible to it. So
  containers are **enumerated from the program**: every catalogue kind,
  and every core container the matrix's page holds, whose instance owns
  more than one table row (its `SUB_TABLE` and parent links). Each is in
  `wrapper_contract.rs`. The index then names the hand-written `Node`
  impls the catalogue lacks; a runtime test cannot build a type from a
  parsed name, so that half is a completeness check of names against
  cases, and says so.
- **Gate.** A new two-row wrapper written by UFCS, by `.layout (` and
  through `lay_in_margin`, each with no case, red by name (`build`).

**T98.10 — a dispatch answer is consumed, by allow-list:
R-m-core-frame-3.**

- **Red.** `let _ = !self.dispatch_now(..)`, `.then_some(())` and `if
  call {}` read as "answer used" (`check_dispatch_marks.sh`, calls 15, used
  12); clippy with `let_underscore_must_use` denied is clean on all three
  (`target/review-probes/r7-core-frame/mu`).
- **Fix (rule 2).** Over the index, a call to one of the four dispatch
  entries (by name, through `use` renames) is used only when it is: an `if`
  or `while` condition whose branch is not empty, or one with an `else`; a
  `match` scrutinee; an operand of `&&` or `||` inside one of those; a
  `let` binding with a name not starting `_` that is read later; or the
  return value of a function that is itself `#[must_use]`, **which then
  joins the scanned set**, transitively (a returning function that is not
  `#[must_use]` lets every caller discard the answer, since `_ = f()`
  passes rustc and clippy, `check_dispatch_marks.sh:19–24`). Anything else
  is refused unless the scan's allow table names the function with its
  reason. The scan's header lists the allowed shapes instead of the
  discarded ones.
- **Gate.** R7's three plants, M97's five, and a non-`#[must_use]`
  wrapper returning the answer, red by name (`build`); the tree green.

**T98.11 — every `Patch` setter has a `.lss` spelling:
R-m-core-style-lss-2.**

- **Red.** A `pub const fn letter_spacing(mut self ..)` in a later `impl
  Patch` block and a non-const `pub fn word_gap(mut self ..)` leave
  `check_lss_setters.sh` at "49 setters ... []" (`:34`'s regex, over the
  first of the three `impl Patch {` blocks in `style.rs`, at `:3438`,
  `:4131`, `:4235`).
- **Fix.** The setters come from the index: every method in any `impl
  Patch` block that takes `self` by value (with or without `mut`, `const`
  or not) and returns `Self` or `Patch`. (The later blocks hold no such
  method today, so nothing is misread.)
- **Gate.** Three plants (later block, non-const, `self` rebound), red by
  name (`build`).

**T98.12 — every text widget tints its last line, by behaviour:
R-m-widgets-text-4.**

- **Red.** `use crate::caret::spans as tint; tint(cl, sel, &[], 0, f)` in a
  new file passes `every_caller_of_caret_spans_has_a_case`
  (`crates/fulgurite-shell/tests/selection_line_ends.rs:196–231`):
  `planted.rs found: False`.
- **Fix.** The behaviour R7 names: every catalogue node that accepts a
  selection is painted with a mid-word wrap and select-all at widths 40
  and 90, and every painted line's last glyph is tinted. **Membership is
  independent of the tint**: a node is a member when Ctrl+A leaves
  non-empty selected text, the members are printed, and they are floored
  at the three known (`TextInput`, `TextArea`, `Selectable`), so a widget
  that stopped tinting altogether is still judged. It runs on the pinned
  face, not the block stand-in (under which a `Selectable` tints nothing,
  R-j-close-5 and -6): its binary is `fonts`-gated, with its allowance line
  (rule 9). The caller scan reads the index (callers through renames, any
  directory) and is kept only for callers outside the catalogue.
- **Gate.** The sweep, red on a plant that passes `&[]` for the ends in
  `Selectable`; the caller scan red on R7's four spellings (alias, bare
  import, subdirectory, const empty slice), all `build`.

**T98.13 — a release receiver names its cancel: R-m-gates-3.**

- **Red.** A plant type whose `feed` matches `(Some(Event::PointerUp { x,
  y, button: _ }), true) =>` and whose `on_event` reads `matches!(ev,
  Event::PointerUp { .. })` with no cancel: `check_pointer_cancel.sh`
  reads 21 sites and exits 0 (`:44`'s `release`).
- **Fix.** A receiver (an `on_event`, a `feed`, or any function taking an
  `&Event`) is a release receiver when its tokens, macro bodies included,
  name `PointerUp` (through `use` renames); it must name `PointerCancel`
  too, or say why. Senders (the translation layer, the driver, the agent)
  are not receivers, so they need no allow entries. Spelling-independent:
  it reads the identifier, not the pattern around it. **The header claims
  "names it", not "handles it"**: `Event::PointerCancel { .. } => false`
  passes. The behaviour is T98.17's sweep, for every receiver it reaches;
  the scan stays for the ones it cannot (M97 Q9: `Drag`, `gesture.rs`).
- **Gate.** R7's three plants (tuple, `Option`, `matches!`) and M97's `if
  let` and `let .. else`, red by name (`build`).

**T98.14 — every reader of an overlay sink is a known caller, where the
index can tell: R-m-gates-4.**

- **Red.** `sink.entry(sink.len() - 1)`, `ov.entry(ov.len() - 1usize)` and
  `(0..ov.len()).map(|k| ov.entry(k)).last()` leave
  `check_overlay_top.sh` at "last-entry reads 1" (`:42`'s receiver and
  minus-one patterns).
- **The first draft's rule could not be built.** "Every call of an
  `OverlaySink` method by method name, any receiver" matches every
  `.len()`, `.entry()` and `.at()` in the crates (813 `.len()` calls in
  `crates/*/src`; `entry` is also `HashMap::entry`), so it refuses good
  code wholesale; the index has no receiver types (T98.7).
- **Fix (rule 2, narrowed).** Enumerate callers, not shapes of misuse,
  where the receiver's type is declared: every call of a sink method
  (`len`, `entry`, `at`, `is_empty`, `defer`, `clear`, `overlay.rs:111–136`)
  whose receiver is a parameter typed `&dyn OverlaySink`, `&impl
  OverlaySink` or a generic bounded by it, or a field whose declared type
  implements it, or a UFCS `OverlaySink::` call, is in [`top_active`], in
  the trap routine (T98.1), in Escape's rule, or in a function listed with
  its case in `tests/overlay_passive_tip.rs`. The members are printed.
  What is unseen (a local of a concrete sink type, a sink reached through
  a method's return value) is stated in the header, and the behaviour that
  holds the rule there is the matrix's trap pass with a passive tip open
  (M97/T97.11), which this scan is paired with.
- **Gate.** R7's three plants and M97's six, each written through a
  parameter typed as a sink, red by name (`build`); a plant through an
  untyped local, recorded as unseen and red in the trap pass instead.

**T98.15 — the frame path frees nothing, by declared type and by arm:
R-m-gates-5, R-m-platform-4.**

- **Red.** `mem::swap(pending, &mut Vec::new())`, `.take()` on an
  `Option<Vec<_>>` field and `drain(0..).collect()` leave
  `check_frame_take.sh` at "33 takes" (`:46`'s spellings,
  `target/review-probes/r7-platform/frametake`); a take put back as
  `self.pending = Vec::new()` counts as "put back" (`:91`).
- **Fix.** Two halves, because a parser cannot see what a call does to
  capacity (Q2's own limit). **The scan reads declared field types, and
  resolves callees through the index**: a buffer field (`Vec`, VecDeque,
  `String`, or an `Option` of one, by its declared type) passed by `&mut`
  to `core::mem::{swap, replace, take}` (however imported), `.take()` on an
  `Option` field of one, and `drain` with any range followed by a collect,
  are takes. A `&mut` pass to a **workspace** function is judged by
  scanning that callee's body, transitively, so in-place reuse (an `_into`
  function that clears and refills, M50's scratch buffers) is not flagged:
  the first draft's "any `&mut` pass is a take" would have refused the 72
  such passes in the four frame crates. A put-back must assign the binding
  the take produced, not a fresh value. A take through a method of an
  external type the index cannot resolve is unseen, and stated.
  **The behaviour:** `alloc_gate.rs` gains an arm per event kind (T98.0's
  enumeration) and per host entry (the `Session` wrapper's list, T98.4),
  each at 0 allocations and 0 frees in steady state, **with a reason
  column**: a cell that allocates by design (a `ContextRequest` or `Menu`
  that opens a popup, a `Theme` that re-resolves the palette) says so and
  is bounded at what it should allocate, not exempted.
- **Gate.** R7's four plants and M97's five, red by name in the scan
  (`build`); one arm per new kind red on a take-and-free planted on its own
  path.
- **Depends on** T98.0 and T98.4 for the arms.

**T98.16 — every store a renderer keeps, by type: R-m-gpu-1,
R-m-gates-8.**

- **Red.** VecDeque<Vec<u8>>, a field typed through `type Kept =
  HashMap<..>`, `hashbrown::HashMap<..>`, a `String` field and a `Vec` of a
  buffer-owning struct leave `check_cache_bounds.sh` at "14 maps" (`:33`'s
  `KIND`), and it reads only `heads` of `RunStore`'s four growing stores
  (`glyphs.rs:258–261`).
- **Fix.** A store is a field whose declared type (aliases followed, any
  path) is a collection, a `String`, or a `Vec` of a struct that owns
  one, transitively, from the index. `RunStore`'s `runs`, `texts` and
  `placed` get their `bound:` lines (bounded today by the byte budget,
  R7). The churn gates (`crates/fulgurite-shell/tests/churn.rs`,
  `crates/fulgurite-wgpu/tests/churn.rs`) also feed glass, gradients,
  shaders and resizes, so a store those feed is exercised.
- **Gate.** R7's five plants, red by name (`build`); a plant store fed only
  by glass that never evicts, red in the GPU churn gate (`slow`).

**T98.17 — the cancel sweep presses again, inside the same receiver:
R-m-gates-1.**

- **Red.** R7's showing stands as the finding's: with `DataGrid`'s cancel
  arm dropped (`grid.rs:646`'s `| Event::PointerCancel { .. }` removed),
  `cargo test -p fulgurite-widgets --test event_matrix -- --exact cancel`
  reads 222 cases, 0 failures (`target/review-probes/r7-gates/ws`).
- **The first draft's plant could not go red.** The sweep's press points
  (a node's middle and 6 px from its right edge) never reach a scrollbar's
  thumb (M97 §7, T97.10), so a third leg cannot diverge on a drag that
  never began; and a third press that lands outside the node never reaches
  the stale drag, since moves reach a widget only under capture.
- **Fix.** `cancel_run` (`event_matrix.rs:2123`) gains a third leg after
  the release: a fresh press and move **at another point inside the same
  node's box** (inside the 50 px `DataGrid` that `cancel_extra` sets),
  with the setup asserted: the third press was handled by that node. The
  two runs compared are press, move, cancel, release, third leg; and press,
  move, cancel, third leg (no release). A receiver that ignores the cancel
  keeps its drag in the second run and diverges at the third leg. **The
  press points gain a thumb point**: 3 px in from the right edge at the
  top, middle and bottom of each node, where a scrollbar thumb sits; the
  sweep prints which nodes began a drag from it and asserts `DataGrid` and
  `ScrollView` are among them. Their `// cancel:` markers then go, and the
  sweep's rustdoc names any receiver it still cannot reach.
- **Gate.** The `grid.rs:646` plant red by name, now that the thumb is
  pressed; if the thumb point cannot reach it, the plant moves to a
  receiver the sweep reaches (`PullToRefresh` or `Toast`'s ×, M97 §7)
  rewritten to ignore the cancel and only clear on release, and the task
  says which.

**T98.18 — the run-time reader's states and schemes are compared:
R-m-core-style-lss-3.** Read only: **shown red first, or
`not-reproduced`.**

- **Red.** In `crates/fulgurite-shell/src/lss.rs`, `state()` (`:409`)
  maps `UNCHECKED` to `StateSet::CHECKED`, or the scheme arm (`:201`) maps
  `Light` to `Dark`: `lss_parity.rs` and the media tests stay green,
  because no compared sheet uses `:unchecked`, `:collapsed`, `:readonly`,
  `:disabled` or `prefers-color-scheme: light`.
- **Fix.** `lower::STATES` is a table of strings (`lower.rs:1043`), so
  nothing can match it exhaustively: the test **iterates `STATES`** and
  requires every entry to load through the run-time reader and compare
  with `include_lss!`'s lowering, and `lss_every_variant.lss` carries
  every state. The scheme stays an exhaustive match over the lowering's
  enum, and `lss_media.lss` carries both schemes. `state()` answers an
  error, not `unreachable!` (`:423`): a state the core knows and the shell
  does not is a load error a live window reports, not a panic.
- **Gate.** The two injections red by name; a plant that adds a row to
  `STATES` with no shell arm, red as a load error, not a panic.

**T98.19 — a role that requires a name can be given one:
R-m-widgets-other-4 (Q8).** Read only: **shown red first, or
`not-reproduced`.**

- **Red.** A role-driven column in `a11y_roles.rs`: every node whose
  **published** role (read from the emitted tree at run time, not the
  row's declared one) is in the name-required set must carry a non-empty
  label. The set is a `match` on `accesskit::Role` written with **every
  variant** and no wildcard (the type is not `#[non_exhaustive]`, about
  170 variants), so a role added upstream is decided. Red on `Modal`,
  `Sheet`, `Drawer`, `Tree`, `DataGrid`, `Pagination`, the three `Strip`
  kinds and `MenuBar` (rows at `a11y_roles.rs:103–132`), **and on three
  more the first draft missed**: `OptionList` (ListBox, `:85`), `Pad`
  (Grid, `:97`) and `CommandList` (Menu, `:119`).
- **Fix (Q8).** Each gains `set_label`, published as the node's name; the
  catalogue builds them named.
- **Gate.** The column.

**T98.20 — the `selectable` exemption is true: R-m-widgets-text-3
(Q7).**

- **Red.** Focus a `Selectable("hello world")` beside a `Button`, press
  Shift+Right: selection None and focus on the button
  (`target/review-probes/r7-widgets-text/fuzz/src/bin/sel.rs`).
  `Selectable::on_event` (`selectable.rs:426–462`) has no arrow arm.
- **Fix (Q7).** (a) `Selectable` extends its selection with Shift and the
  arrows, Home and End while focused, owning only the shifted keys, so
  plain arrows still walk the group; or (b) the exemption's reason is
  rewritten to what is true and the gap recorded as decided.
- **Gate.** Under (a), the reach column with the exemption row deleted;
  under (b), a test of the reason's claim (rule 1).

**T98.21 — a hit answers a node that contains the point, in its own frame:
R-m-widgets-other-5.**

- **Red.** A matrix column, "hit": a grid of points over every catalogue
  node at widths 800, 90 and 40, closed and with each popup open; every
  answer with no inner part must contain the point, and `Hit::local` must
  be the point minus the answered node's position. Red on `toast-close`
  (local in the toast's frame, `surface.rs:980–985`).
- **Fix.** `Toast::hit` re-bases `local` onto the × node. `Labelled`
  (documented) and `SearchField`'s icon answering its input are allowed by
  reason, each reason held by a case.
- **Gate.** The column; the grid is coarse (node centres, corners and a
  few interior points per node), not 2 px, so the sweep's size is printed.

**T98.22 — a derive attribute where the derive does not read it is
refused: R-m-agent-reload-macros-1.**

- **Red.** The five placements of
  `target/review-probes/r7-agent-reload-macros/attrs` compile: field-level
  `#[widget(column)]`, field-level `#[app(after_update = f)]`,
  struct-level `#[state]` and `#[bind(..)]`, variant and variant-field
  `#[reload(keep)]` on a `Reloadable` enum (`expand_reloadable_enum`,
  `crates/fulgurite-macros/src/lib.rs:2400`, reads no attribute).
- **Fix.** Each derive scans every position of the item it is given
  (struct, field, variant, variant field) for its own helper attributes,
  and refuses one in a position it does not read, with a spanned error.
- **Gate.** `scripts/check_derive_attr_cases.py` gains a fourth cell,
  `misplaced`, per attribute and per position the derive does not read,
  enumerated from the derives' `attributes(..)` lists, each a trybuild
  case; a plant that drops one refusal is red by name (`static`, as the
  script's other plants are).
- **Checks.** Derive-emitted code: `just firmware-delta` and `just stack`
  (expected +0: only refusals change).

**T98.23 — a raw identifier field: R-m-agent-reload-macros-2.**

- **Red.** `#[derive(StaticTree)] struct Ui { r#type: Label }` panics the
  derive ("`\"r#type\"` is not a valid identifier"), from `syn::Ident::new`
  over `to_string()` (`lib.rs:855–871`).
- **Fix.** The expansion keeps the field's own `syn::Ident`, not a string
  rebuilt into one.
- **Siblings.** Every derive the macros crate declares gets a trybuild
  pass case with a raw-identifier field (and a raw variant for
  `Reloadable`'s enum), enumerated from the `proc_macro_derive` list; and
  T98.7's index lists every `Ident::new` in the crate fed from a string,
  each with a reason. **Strings that keep `r#` are left alone**:
  `Reloadable`'s save key (`:2242`) and variant names (`:2411`) are only
  ever compared with strings made the same way, and R7's own control
  (`g_raw_ident2`) saves `{"r#type":5}` and restores it.
- **Gate.** The pass cases; the `StaticTree` one red today.
- **Depends on** T98.7 for the `Ident::new` list.

**T98.24 — the stack model per derived type: R-m-embedded-docs-goals-1,
-2 (Q1).** Moved here from R7's M98a: see §3.

- **Red.** `target/review-probes/r7-embedded-docs-goals/stackprobe` on the
  `size` profile under qemu: a sibling-bearing `{ a: Label, inner, b:
  Label }` row reads 4,424 B at depth 12 against a model of 4,064, and
  `fulgurite::assert_stack_budget!(R12, 4096)` compiles. `check_stack.sh`'s
  4c (`:42–44`) fits only `fwq`'s and `fwq_deep`'s single-child series, so
  no change to a sibling-bearing level can turn it red (-2).
- **Fix (Q1).** First measure, then model. A level's frame varies with
  its number of children inside one kind (R7's own figures), so a cost per
  kind set from the swept counts is beaten by the next count: the model is
  **per derived type, affine in its number of children** (a base and a
  per-child term per layout shape), and a level's cost is **its own plus
  the maximum over its children of their summed costs** (as `DEPTH` takes a
  maximum: a shallower path of expensive levels can exceed the deepest path
  of cheap ones). `fwq` and `fwq_deep` sweep depths 3–16 over single-child
  and sibling-bearing columns and rows with 1, 2, 4, 8 and 16 children,
  `stack`, `wrap`, `Card` and `ScrollView`; the per-child term is set at or
  above the largest measured, and the sweep shows it flat or bounded past
  16. **Leaves cost too**: the deepest frame ends in a leaf's layout. The
  derive emits the cost beside `DEPTH`; **on a hand-written `Widget` it is
  required, not provided** (AGENT.md: a provided method is right for a
  leaf and wrong for a wrapper; about 57 hand-written impls carry `DEPTH`
  today, M26 finding 9 counted 54), and a wrapper forwards its child's.
  The partial path is swept on the same shapes (R7 did not measure it;
  `PARTIAL_STACK_BYTES_PER_LEVEL` is `STACK_BYTES_PER_LEVEL`,
  `desc.rs:350`).
- **Stop.** If the affine model cannot bound every measured series, or an
  honest model fails an in-tree `assert_stack_budget!` or the 4 KB row,
  the task stops and reports. No budget is moved to make a measurement
  pass. The fallback is Q1's: the claim that a firmware "can refuse a tree
  deeper than its budget" is withdrawn from `README.md`,
  `book/src/index.md` and `desc.rs`, and the figure is an estimate.
- **Gate.** `check_stack.sh` fits each series against its shape's terms and
  judges every line; it prints the shapes and child counts it swept (rule
  4). A plant that adds a 64 B local to the sibling-bearing level only is
  red (`slow`: it needs qemu).
- **Docs.** `desc.rs` (`:240`'s "the largest slope measured, whatever the
  profile"), `docs/results-embedded.md`'s Stack row and its "depth 12"
  claim, `book/src/index.md`, `README.md`.
- **Checks.** Derive-emitted consts: `just firmware-delta` (expected +0)
  and `just stack`.

### M98c — costs, each with a kill rule (after M98a)

Every task writes its arm, bound and kill rule before building, in a
results doc of its own for this group (`results-costs-m98c.md`, created by
the first task here and indexed in `docs/README.md` in that commit), a
section a task. A count is used where one captures the claim. A time is on
the thread's CPU clock, arms interleaved a run at a time, eight runs a
side, judged per rule 5. Nothing here enters `just ci` as a time.

**T98.25 — `place_line` is linear in a line's runs: R-m-widgets-text-2.**

- *Arm:* a count of unit visits in `place_line`'s bidi arm, over 3, 6, 13
  and 26 KB of `abc שלום ` unwrapped under Complex shaping; the CPU-clock
  row beside it. Base per R7: 1.8, 4.9, 18.3, 70.7 ms (about 4× per
  doubling). The counter is per thread under `cfg(test)`, as T97.26's,
  read by **a unit-test module inside `fulgurite-text/src`** that includes
  the pinned face by `#[path]` (as `tests/shaper.rs:23` does):
  `fulgurite-text` has no unit tests today, and its integration tests
  cannot see a `cfg(test)` item of the library.
- *Fix:* `place_line` (`crates/fulgurite-text/src/lib.rs:635–650`) finds
  each visual run's units by bisection on the units' byte order instead of
  `filter` and `rposition` over the whole line.
- *Gate in `just ci`:* visits per byte within 2× across the four sizes,
  printed beside the bound.
- *Kill rule:* the wrapped arm and a pure-Hebrew arm inside rule 5's
  spread; `alloc_gate.rs`'s Complex arms at their bounds.

**T98.26 — the glyph and path atlases give back a peak: R-m-gpu-2.**

- *Arm:* `atlas_stats()` after one 3840×2160 frame with a full-window path
  and 400 px text, then 1,000 small-label frames. Base per R7: glyph 2048,
  path 4096 (20 MiB of R8 held). A thrash arm alternates big and small
  text at the quiet window's period and counts grow and shrink cycles.
- *Fix:* the image atlas's quiet-draw shrink (M95/T95.27,
  `crates/fulgurite-wgpu/src/lib.rs:216`) carried to `grow_glyph_atlas`
  and `grow_path_atlas` (`:2307`, `:2323`). **Quiet is judged over what is
  live on screen, not what one draw touched**: under partial damage a draw
  touches few glyphs, and a shrink judged on it would regrow on the next
  full repaint.
- *Gate in `just gpu`:* both back to their start size after the quiet
  window.
- *Kill rule:* remaking an atlas empties it, so the steady page's glyphs
  and paths are drawn again once after a shrink by construction: **at most
  one refill of the page's glyphs and path masks per shrink, and none
  after** (counts); the thrash arm at most one cycle per quiet window; the
  frame arm inside rule 5's spread. If it fires, the retention is priced in
  `docs/results-gpu.md` and the row closes `measured`.
- **Docs.** `AtlasStats`'s rustdoc (`:554`, "never shrinks").

**T98.27 — a glass panel's window search runs once per blur: R-m-gpu-3.**

- *Arm:* calls to `full_res_windows` per frame and their CPU time, one
  `FROSTED` panel at scale 1, 2 and 3, and σ 40. Base per R7: 50.7 µs per
  panel per call at σ 40.
- *Fix:* the search (`crates/fulgurite-shell/src/software.rs:2690`) visits
  `q` in `p − 2 ..= p + 2` only, kept odd, at least 1 and at most `max`,
  which is the same answer by construction (pairs with `|p − q| > 2` are
  skipped already, so the same candidates in the same order give the same
  strict-`<` winner). The search is then linear in `max`, not quadratic;
  the GPU's `collect` (`crates/fulgurite-wgpu/src/lib.rs:2500–2501`) keeps
  the plan per `(k, d)`, so it runs once per blur value, not per frame.
- *Gate in `just ci`:* the narrowed search equals the old one, kept in the
  test, for every σ from 0 to 200 in steps of 0.5 and every scale 1–3;
  `glass_parity.rs` unchanged.
- *Kill rule:* `glass_parity.rs` byte-identical; the glass frame arm
  inside rule 5's spread.

**T98.28 — a `NumberInput` step allocates nothing: R-m-gates-6.**

- *Arm:* `target/review-probes/r7-gates/allocprobe` as `alloc_gate.rs`
  arms: Increment and Decrement, SetValue, and Up and Down on a focused
  `NumberInput`. Base: 40 allocations and 40 frees over 40 events each.
- *Fix:* `set_value` (`crates/fulgurite-widgets/src/field.rs:174`) formats
  into a fixed buffer through `core::fmt::Write` instead of `format!`
  (`format_fixed`, `:234–241`), compares, and writes into the value's own
  `String`.
- *Siblings:* the per-widget step arms are enumerated: every catalogue
  kind that publishes a step action (T98.0's kinds `Increment`,
  `Decrement`, `SetValue`, `Expand`, `Collapse`, `ScrollPage`) or takes an
  arrow, each at 0 and 0, or with a reason in T98.15's reason column.
- *Kill rule:* none on time; the gate is the count. **Depends on** T98.0.

**T98.29 — a selector error names the selector once:
R-m-agent-reload-macros-3.**

- *Arm:* reply bytes over request bytes for `#first > #mid > <100 KB
  kind>`. Base per R7: 2.00× bare, 3.00×, 4.00×, 5.00× for one to three
  steps.
- *Fix:* `resolve_one`'s recursion (`crates/fulgurite-agent/src/lib.rs:3378`,
  `:3413`) carries the step index, not the remaining selector; the
  outermost level names the selector once and the refusal at `:3429` names
  only the bad term.
- *Gate:* `a_descendant_error_names_the_selector_once`
  (`crates/fulgurite-agent/tests/descendant.rs:183`) with one to four steps
  and the long tail, the ratio at most 2.0 plus a constant, printed.
- *Kill rule:* none; no hot path.

**T98.30 — a `TextArea` keystroke reuses its buffers (Q5).** Not an R7
finding: M97/T97.27's recorded cost, queued only if Q5 says so.

- *Arm:* the keystroke row of `costs-m97d` with glibc's mmap threshold left
  to rise and pinned, both; the per-keystroke layout's allocations counted.
  Base per `docs/results-costs-m97d.md`: about 1.1 ms of mmap churn per
  keystroke on a 62 KB area when the threshold has not risen.
- *Fix:* the per-keystroke layout's buffers are kept and reused.
- *Kill rule:* the typing arm and the unselected paint arm inside rule 5's
  spread; `alloc_gate.rs`'s text arms at their bounds. If it fires, the
  task is dropped and the cost stays recorded.

**T98.37 — if Q4 is ruled otherwise, T97.26's fix is reverted.** Not an
R7 finding; built only on that ruling. Judged against the base's binary
alone, T97.26's descendant early exit reads +2.3% on `showcase-shaped`,
which is a firing. The early exit from `7f7c01fa` is reverted, its
call-count gate goes with it (its bound would fail), and M97's ledger row
for R-k-core-style-lss-4 moves from `fixed` to `measured`, citing this
task. M98c's own kill rules are then judged against the base alone.

### M98d — the S4 tail (with M98c, after T98.7)

**T98.31 — the stand-in's end caret: R-m-widgets-text-5.**

- **Red.** `target/review-probes/r7-widgets-text/fuzz/src/bin/stand.rs`:
  `"éééé"` under `BlockMetrics`, the caret at the end reads x 72, want 40.
- **Fix.** `x_of` (`crates/fulgurite-widgets/src/input.rs:723–742`) answers
  the end by the same character column as every other offset. The field's
  width stays the stand-in's byte measure, which is `BlockMetrics`'s
  documented model, and the rustdoc says so.
- **Gate.** `tests/caret_rect.rs` with multi-byte text, every offset's x
  equal to its column.

**T98.32 — the panic screen on a short window: R-m-shell-2 (Q12).**

- **Red.** `target/review-probes/r7-shell/guard` bin `screen`: at 400×160
  and 400×140 no message line and no marker; at 400×120 the hint's bottom
  at 124.
- **Fix (Q12).** Lines are laid out by priority until the window is full:
  the title, the location, the "… N more lines" marker (shown even when no
  message line fits), the hint; anything that does not fit is left out
  whole, never drawn past the edge. `recover.rs:288`'s `if room > 0` no
  longer guards the marker. The full message stays in the reader's tree.
- **Gate.** At 400 × 200, 160, 140, 120 and 40, every text rect inside the
  window, and **the set of lines shown equal to what the priority order
  gives for that height**, computed by the test from `MARGIN` (24),
  `TITLE_PX` (22, `recover.rs:205–206`) and the line heights, and printed.
  At 40 px not even the title fits, so the expected set is empty (nothing
  past the edge); the first draft's "the message or its marker present" at
  40 could not hold.
- **Docs.** `failure_frame`'s rustdoc (`recover.rs:239`): "never silent"
  and "always on screen" become the priority order.

**T98.33 — non-finite geometry draws nothing, clips included, on every
raster: R-m-shell-3, R-m-gpu-4 (Q11).**

- **Red.** R-m-shell-3: `push_clip([NaN, NaN, 50, NaN])` and a full rect
  ink 25% of a 200×150 canvas (`target/review-probes/r7-shell/raster`).
  The push is at `crates/fulgurite-shell/src/software.rs:1726` in the
  band's walk (R7 cited `:1531`; `:256` is the retained pass's). R-m-gpu-4:
  `RoundedRect { radius: -inf }` inks 6,000 px on the canvas and 0 on the
  GPU; a radial `Gradient` with a NaN geometry the reverse
  (`target/review-probes/r7-gpu/p1` bin `nonfinite`).
- **There are three rasters, not two**: the canvas, the GPU, and the
  device crate's `Band` (`crates/fulgurite-device/src/lib.rs:200`, the
  firmware's raster), which pushes clips raw too.
- **Fix (Q11).** At the list: `DisplayList::push_clip` (`display.rs:1818`)
  turns a clip with a non-finite edge into an empty one, which keeps push
  and pop balanced and covers every backend; `DisplayList::rounded_rect`
  refuses a non-finite radius as it refuses an empty area. In each raster,
  a guard for commands built directly or decoded from the wire: a command
  whose geometry holds a non-finite value draws nothing, and a non-finite
  clip admits nothing. The GPU's `RoundedRect` arm
  (`crates/fulgurite-wgpu/src/lib.rs:2427–2433`) and gradient arm follow.
- **Siblings.** `parity.rs`'s `inked_on_either` loop runs every `Cmd`
  variant through an exhaustive match whose **patterns name every field,
  with no `..`** (`Cmd` is not `#[non_exhaustive]`), so a new command or a
  new float field is decided; with NaN, inf, −inf, negative and huge in
  each float field and every clip case. **Each backend is asserted to draw
  zero ink on its own**, as well as the backends being compared with each
  other: if both ink the same wrong region, parity alone stays green.
  `liquid refraction inf` (3,084 px apart in R7's probe) is judged there
  too. A canvas-only case in the shell crate holds R-m-shell-3 without a
  GPU (`parity.rs` skips with no adapter), and the device crate's
  `parity.rs` holds `Band`.
- **Gate.** Those loops, red on both findings today.
- **Checks.** `DisplayList` is core and `Band` the firmware's: `just
  firmware-delta`, the device crate's included.

**T98.34 — the window's diagnostics go through the hook:
R-m-platform-3.** Read only: **shown red first, or `not-reproduced`.**

- **The first draft's showing could not run.** `tray` is not a default
  feature of the window crate (`Cargo.toml:138`, `:329`), no `just ci`
  test binary is built with it, and `diagnostic_hook.rs` runs its child
  with `DISPLAY` and `WAYLAND_DISPLAY` removed (`:77–78`), so the event
  loop never opens and `Tray::start` (called only from `start_tray` at the
  first `resumed`) never runs either way.
- **Red.** The tray's start-up error reporting is moved, in its own
  commit, into a function that takes the hook; a unit test under
  `cfg(all(test, feature = "tray"))` hands it a failed start and reads the
  hook: 0 lines, and one on stderr. `just ci` gains a step that tests the
  window crate with `--features tray` and DBUS_SESSION_BUS_ADDRESS
  cleared, and the binary has its allowance line (rule 9). The live half
  (a real `resumed` on Xephyr with no session bus, `app.tray` reading an
  error) is a leg of the live tier, with the setup asserted: `resumed` was
  reached.
- **Fix.** `Tray::start` and the two backends `pick_backend` builds take
  the program's diagnostic hook; `tray.rs:67`, `surface.rs:297` and
  `gpu.rs:247` call it. **The K82d line keeps its exact text**: it is
  parsed by `scripts/gpu_parity.sh:164` (`^fulgurite: path masks`), and
  `stderr_diagnostic` (the default hook) prints it unchanged; a case pins
  the text.
- **Siblings.** Window-time lines in the shell crate bypass the hook too:
  the live `.lss` error (`program.rs:252`) and the font fallback lines
  (`text.rs:950`, `:1034`). The gate's scope is the window crate and the
  shell crate's window-time code; `profile.rs`, a measurement tool that
  prints by design, is excluded by reason. A sibling shown red is filed as
  an `R-m-close` member.
- **Gate.** A check over the index: no `eprintln!`, `eprint!`, `println!`
  or write to `std::io::stderr()` in that scope outside `cfg(test)`, the
  macro matched by its last path segment. Plants (`build`): the three
  sites and a `std::eprintln!`, red by name. Child tests keep their stderr
  (rule 7).
- **Docs.** `Program::on_diagnostic`'s rustdoc; the tray's rustdoc ("it
  reports on stderr").
- **Depends on** T98.7.

**T98.35 — `Gpu::draw`'s damage and page: R-m-gpu-5 (Q10).**

- **Red.** `target/review-probes/r7-gpu/p1` bin `drawapi`: with damage
  `None` and a page rect, pixel (70, 70) stays white (clipped to the page
  rect); with full damage and a small page rect it turns blue (the whole
  damage cleared). `crates/fulgurite-wgpu/src/lib.rs:2014`:
  `damage.or(page.map(|(_, r)| r))`.
- **Fix (Q10).** Under (a), the code follows the rustdoc: `None` damage is
  the whole surface, and the page clears its rect inside the damage;
  `parity.rs`'s caller that relied on the old reading passes its damage
  explicitly. Under (b), the rustdoc states what the code does.
- **Gate.** The two pixel readings, both ways, on the GPU.

**T98.36 — one case fold for every search: R-m-widgets-other-3 (Q13).**

- **Red.** `target/review-probes/r7-widgets-other/probe/tests/fold.rs`:
  `filter("öl")` over Ölberg, Zürich, Oslo shows 0, `filter("ZÜR")` 0,
  while `find_prefix('ö')` answers Some(0).
- **It reverses a recorded decision.** `contains_fold`'s rustdoc
  (`choose.rs:353–358`) records ASCII-only as "a limit rather than an
  oversight", tied to `docs/plan-embedded.md`'s tiering. The evidence for
  reversing it (Q13): `find_prefix` (`:297`) already calls
  `char::to_lowercase`, so the case tables are already linked wherever a
  chooser is; and no firmware links a chooser (no `PickList`, `Combobox`,
  `OptionList` or `Chooser` under `fixtures/embedded` or
  `fixtures/binsize`).
- **Fix.** `contains_fold` (`:359`) and `find_prefix` (`:293`) share one
  fold that compares character by character, each by its `to_lowercase`
  sequence; a character whose lowercase is several (İ) matches only the
  same sequence, and the byte-length guard goes, since folded lengths
  differ. The rustdoc at `:353–358` is withdrawn in the same commit and
  the one at `:171` stays true; `docs/plan-embedded.md` is amended if it
  names the filter.
- **Siblings.** The index lists every call of `eq_ignore_ascii_case`,
  `to_ascii_lowercase` and `to_lowercase` in the widgets crate; each is
  the shared fold or says why it is ASCII by contract.
- **Gate.** The fold cases and the sibling list.
- **Checks.** `just firmware-delta` (expected +0: no firmware links a
  chooser). **Depends on** T98.7 and Q13.

## 3. Order and closes

| Group | Tasks | Depends on | Closes on |
|---|---|---|---|
| M98a | T98.0–T98.6 | Q3, Q6, Q9; first | `just ci-verify` |
| M98b | T98.7–T98.24 | Q1, Q2, Q7, Q8, Q9; beside M98a; T98.7 before T98.8–T98.16 and T98.23; T98.15 after T98.0 and T98.4 | `just ci-verify`; carries the index halves of T98.4 and T98.6 |
| M98c | T98.25–T98.30, T98.37 if Q4 is ruled otherwise | M98a (T98.28 reads T98.0's kinds); Q4, Q5 | `just ci-verify` |
| M98d | T98.31–T98.36 | T98.7 (T98.34, T98.36); Q10, Q11, Q12, Q13; with M98c | `just ci-verify` |
| R7's unread list | a targeted review round | M98a's close | its own results doc, before M98's last close |

M98a and M98b may run side by side. In M98b, T98.7 lands before the tasks
that read its index (T98.8–T98.16, T98.23), and T98.17–T98.22 and T98.24
do not need it. **M98a ships the behavioural halves of T98.4 and T98.6;
their index assertions (rule 13) land after T98.7 and are carried by
M98b's close**, whose queue entry names them. M98d's T98.34 and T98.36
read the index, so M98d starts its index work only after T98.7 lands; its
other tasks need nothing from M98b. Closes may share one record when each
group's last commit is an ancestor of the green run's commit. Each queue
entry cites its record's SHA. Before each close's `just ci-verify`, CI's
display is fresh (rule 12).

**The round over R7 §5's unread list is queued, not promised.** M97 §5
promised one and the next review was a whole-repository pass. Its trigger
is M98a's close; it reads what R7 §5 lists (`crates/fulgurite-reload` end
to end with a real swap, the agent's `audit.rs`, `session.rs` and
`trace.rs`, `crates/fulgurite-shell/src/text.rs`, the core frame
internals, the unplanted gates) and R7's five seams, three of which
(scale ≠ 1 against widgets, the agent audit's probe against widget
caches, a live `.lss` under `Boundaries`) nothing in this plan covers. It
writes its own results doc; M98 does not close its last group until the
round has run. Its findings are a new review's, not `R-m-close` members.

**Where this plan departs from R7 §6's grouping, and why.**

- **The stack model (R-m-embedded-docs-goals-1, -2) is in M98b, not
  M98a** (T98.24). It shares no code with M98a's routing and guards; its
  red showing is a new fixture series under qemu, which is a gate's input
  (R7's theme B); and it depends on Q1, whose fallback is a doc
  withdrawal. M98b runs beside M98a, so it is not delayed.
- **R-m-critic-2's fix moves into core** (T98.0): `Event` and `Action` are
  `#[non_exhaustive]`, so the exhaustive match R7 proposes cannot be
  written in the widgets crate's test.
- **The parser is a task of its own** (T98.7), not part of each scan, so
  R7 §3 A's whole mutation set is its self-test once and each scan's
  plants are its own.
- **R7's paired views of one gate are one task each**: T98.8
  (R-m-gates-2 with R-m-core-style-lss-1), T98.15 (R-m-gates-5 with
  R-m-platform-4), T98.16 (R-m-gpu-1 with R-m-gates-8). Each finding is
  still its own commit where the fixes differ.
- **T98.30 and T98.37 are added**, for Q5 and Q4; they close no R7
  finding and have no ledger row.

## 4. Questions for the owner — Q1–Q13 DECIDED

Asked 2026-12-06, each with a recommended answer. **Q1–Q5 are R7 §6's;
Q6–Q13 are this plan's**, Q13 added by its review. **All thirteen were
DECIDED 2026-12-06 by the owner, each as recommended**; the "If otherwise"
column is kept as the record of what was declined. T98.37 is therefore not
built (Q4).

| | Question | Recommended | If otherwise |
|---|---|---|---|
| Q1 | The stack model: one slope, or a cost per derived type, affine in its number of children, summed as a maximum over children (leaves included, the const required on every hand-written `Widget`)? | **Per derived type, affine in children** (R7 asked "per kind"; a level's cost varies with its child count inside one kind, so a per-kind constant is beaten by the next count). If it cannot bound the measured series, the "a firmware can refuse a tree deeper than its budget" claim is withdrawn from the book and the README and the figure is an estimate | One slope: T98.24 raises it to the largest slope its wider sweep measures, which R7 shows failed on the next shape once already; the withdrawal stays the fallback |
| Q2 | May the structural scans move to one `syn`-based dev tool (`tools/source-index`, its own `just scans` step in `just ci`, its plants `build` tier)? | **Yes** (R7): the regex scans fail on paths, wrapping, submodules, aliases and UFCS, which a parser removes in one step; what it cannot see (receiver types, macro-emitted items, what a call does to capacity) is stated, and goes to behavioural arms | T98.7 is not built; T98.8–T98.16 withdraw their scans' claims and keep only their behavioural gates; the index halves of T98.4, T98.6, T98.23, T98.34 and T98.36 are hand lists with a case per member and narrowed claims |
| Q3 | A context request inside a modal: stop at the modal's span? | **Yes** (R7): menus inside the dialog still open; the page's never does | The bubble goes on to the page and the trap column records `ContextRequest` as `Na` with that reason |
| Q4 | Judge an instruction-count or CPU-clock kill rule against the larger of the base's spread and a placement control's? | **Yes, and write it into the protocol** (R7; rule 5) | T97.26's early exit fires (+2.3% on `showcase-shaped` against the base alone): T98.37 reverts it and its gate, and M97's R-k-core-style-lss-4 row becomes `measured`; M98c is judged against the base alone |
| Q5 | Queue `TextArea`'s allocator churn (M97/T97.27)? | **Yes, as T98.30**, with a kill rule; dropped if it fires (R7) | T98.30 is not built; the cost stays recorded in `docs/results-costs-m97d.md` |
| Q6 | Where does the enumeration of inputs live? (a) public kind enums in core for `Event`, `Action` and `Key`, each written with its `ALL` from one macro list, plus the host entries from the compiler-held `Session` wrapper; (b) the completeness check moves into core's own tests, over lists core exports | **(a)**: the only shape where a new variant, key or host entry fails to compile the matrix itself; the kinds are an API addition (D4 makes that free) and unused by every firmware | Under (b) a variant added to `Event` fails core's test, not the matrix, and the matrix's rows are checked against exported lists |
| Q7 | `Selectable` by keyboard: (a) Shift and the arrows, Home and End extend the selection while it is focused, plain arrows still walk the group; (b) keep it pointer-only and make the exemption's reason true | **(a)**: Ctrl+A and copy already exist, so today a keyboard user can copy all or nothing; owning only shifted keys keeps the group walk | Under (b) the reach gap is recorded as decided and the exemption's reason is held by a test that it is what happens |
| Q8 | Accessible names: a `set_label` on `Veil`, `Tree`, `DataGrid`, `Pagination`, `Strip`, `MenuBar`, `OptionList`, `Pad` and `CommandList`, and the catalogue built named? | **Yes**: WAI-ARIA requires a name for dialog, tree, grid, listbox, tablist, menu and menubar; `set_label` is the API `SplitPane` and the sliders already have | Under no, the role column records each as unnamed with the reason, and a reader announces "dialog" alone |
| Q9 | Stop rule: R7's tasks always complete; how many **new** `R-m-close` members before a group stops fixing new ones, closes, and re-plans the rest as a primed group? | **15 for M98a, 15 for M98b, 5 for M98c and M98d together.** M97a filed 13 members over about 58 judged cells, about one per four or five; M98a adds an estimated 30–50 applicable cells, so 7–11 are expected and 15 leaves room without letting the group run open. M98b's index enumerates every existing site for the first time, but a site that lacks only a `bound:` or reason line is an edit, not a member | A lower cap re-plans sooner; a higher one lets a group run long on what its gates find. Either way R7's 43 are fixed in their groups |
| Q10 | `Gpu::draw`'s `None` damage: (a) the code follows the rustdoc (the whole surface; the page clears its rect inside the damage); (b) the rustdoc states what the code does | **(a)**: the documented reading is the one a caller expects, and the one caller in tree that relies on the other passes its damage explicitly | Under (b) only the rustdoc changes |
| Q11 | Non-finite geometry: does every command with a non-finite value draw nothing on every raster (the canvas, the GPU and the device crate's `Band`), and a non-finite clip admit nothing, with the list itself turning such a clip empty? | **Yes**: the rule T91.68 set for strokes and lines, carried to every command, every raster and clips | Under no, each raster's current answer is documented per command, and parity holds them to each other only |
| Q12 | The panic screen on a window too short for its fixed lines: which give way? (M97's Q10 said the title, location and hint are always shown) | **Priority order: title, location, the "… N more lines" marker, hint**; what does not fit is left out whole and stays in the reader's tree | Under another order, T98.32's gate holds that order instead |
| Q13 | The combobox filter's fold: reverse the recorded ASCII-only decision (`choose.rs:353–358`) and fold per character as type-ahead does? | **Yes**: `find_prefix` already links the case tables, so the reversal costs nothing new, and no firmware links a chooser | Under no, `filter`'s public rustdoc (`:171`) is narrowed to ASCII, type-ahead is folded to ASCII to agree with it, and R-m-widgets-other-3 closes `decided-against` |

## 5. What this plan does not do

- **No new feature milestone before M98a and M98b close** (R7 §6: no
  feature work while an S2 routing family is open).
- **No regex widened by one more spelling** (rule 3), and no scan kept as
  a family's only gate where a behavioural one can exist.
- **No stack budget moved to make a measurement pass** (T98.24's stop).
- **No whole-repository review next.** The targeted round over R7 §5's
  unread list is queued in §3, with its trigger.

### Known open, not in scope

These stay open and are listed so they are not lost.

- **R-g-close-55:** an Android activity relaunch hangs the window, because
  winit drops the destroy event. Owner decision pending since M92.
- **R-h-platform-2:** open; no Mac to show it on.
- **R-i-platform-3:** not reproduced (X11 reports no theme); R7's
  platform-2 was this, and is not re-filed.
- **R-g-desk-6's other half:** Wayland, minimised and Windows are open
  (M94c split it).
- **Mobile, Wayland, Windows and macOS** were not judged by R7; Touch had
  no matrix row until T98.0.
- **From M96 §6 and M97 §5:** a `request_device` failure on an accepted
  adapter is still a silent `None`; no widget publishes a caret or a
  selection (it needs accesskit text runs); `ui.fill` posts a Backspace
  press without its release; one unreproduced `W1005` on `#search-field`;
  `just gpu-parity` cannot share its display with another run.
- **From M64:** live reload misses `@fills` and `@media`; run-time classes
  reach leaves only; K64.6 reads 1.450× of 1.5×.
- **K84b:** `fulgurite-video` stays deferred until the GStreamer
  development libraries are installed.

## 6. What the review of this plan found (2026-12-06)

Three adversarial reviewers read the plan, R7 and the code each task
names, at `1e33453d`, each with one lens: (A) whether each red showing and
gate can go red; (B) the mechanisms against the code; (C) completeness,
process, and what building will trip over. None built anything. **71
findings: 11 blocking (9 distinct, two pairs reported twice), 44
should-fix, 16 nits.** Every blocking and should-fix correction is made in
place in the tasks named, each checked against the cited code; this list
is the record of what the first draft got wrong. One nit is rejected in
part, with the evidence. Where two reviews proposed different corrections,
the one chosen and why is said.

**Blocking.**

- **T98.4: `caught` raises no screen** (A1, B1). `caught`
  (`session.rs:915`) answers its fallback and records nothing, so the
  task's own gate and SITE 13 could never go green. `Session::cursor`
  takes `&mut self` and goes through `guarded`, as `caret_rect` did; the
  window requests a redraw when `failed()` flips there; `panic_drive.py`'s
  site range grows. A asked for a guarded/caught declaration per method,
  which the wrapper now makes, and `copy`, the same shape, is filed if
  shown red.
- **T98.4: a guarded `resize` or `set_scale` is dropped while the screen is
  up** (B2, C1). `Host::guard` (`lib.rs:977–980`) does not run `f` while a
  failure is kept. Size, scale and insets are applied unguarded and only
  `view_moved`'s `remedia` is guarded; a case resizes during the screen and
  reads the size after the retry. Both reviews proposed this; the plan
  takes it as written.
- **T98.1: the trap turns off with a menu open above the modal** (B3).
  `top_active` answers the topmost non-passive overlay, which is the menu.
  The routine is the topmost entry that `is_modal()`, and the existing
  Action arm is corrected with it; the trap column runs with a menu open
  inside the modal.
- **T98.0: `ALL` could drift from the kind enum** (A4). A const assertion
  over indices misses an appended variant. Each kind enum and its `ALL`
  come from one macro list; the plant appends.
- **T98.5: the `Debug` sweep was vacuous for a new field** (A3, and C's
  nit 21). It compared only after recovery, where a field nobody set
  passes either way. The setup is asserted before the panic, field by
  field, by text (`WriteCount` compares equal always); and C's plant (a
  hand list of fields without `..Default`) is added, since the struct
  update is the real guarantee.
- **T98.34: the showing and the gate never ran** (A2). `tray` is not a
  default feature, no `just ci` test builds with it, and the hook test's
  child has no display, so `Tray::start` never runs. The error reporting
  moves into a function taking the hook, unit-tested under the feature in
  a new `just ci` step with its allowance; a live leg holds the rest. A
  offered either; both are kept, the unit test as the red showing and the
  live leg as the assembly.
- **T98.17: the named plant cannot go red** (C2). The sweep never presses
  a scrollbar thumb (M97 §7). The press points gain a thumb point with the
  setup asserted; if that cannot reach it, the plant moves to a receiver
  the sweep reaches. A's should-fix 10 (the third press inside the same
  node, asserted handled) is applied with it.
- **T98.14 and T98.15: receiver types `syn` cannot give** (C3, with A14
  and A15). Matching sink methods by name refuses every `.len()`; the
  first draft's take rule would have refused 72 in-place reuses. T98.14 is
  narrowed to receivers whose sink type is declared and paired with the
  trap pass; T98.15 reads declared field types and resolves callees through
  the index, scanning workspace callees transitively (A's correction,
  chosen over C's "withdraw" because the declared-type half is decidable).
- **T98.7: the scans left `just static` with no home and no plant holder**
  (C4, A12). The crate's path (`tools/source-index`, outside `crates/`),
  its `just scans` step in `ci.sh`, the `build` tier of the moved plants,
  the removal of the retired scripts' static plants, `check_static_plants.sh`
  reading `scans:`, and AGENT.md's "before any compile" are now named. The
  index's blind spots are stated and asserted as "unseen" fixtures.

**Should-fix.**

- **T98.0** (A5, B16, C6, C10, and nit C19): the red showing needs arms in
  `is_focus_input` and `position`, which are already exhaustive; the plant's
  EXPECT line matches `kind`. Nine of `V`'s rows are host entries, now taken
  from T98.4's wrapper; the trap keys come from a Key kind enum (`Key` is
  `#[non_exhaustive]` too, and its hand list is how `Key::Menu` was missed).
  The size is estimated (about 300 cells, 30–50 applicable). R7's count of
  eight rowless `Event` variants against the code's 14 is noted.
- **T98.1** (A7, A8, B4, B5, B6, C7, and nit C20): `dispatch_at` has no
  overlay list, so the span is computed in `overlaid` and passed in, the
  firmware path passing `None`, with `firmware-delta` and `stack` added;
  five more walks cross the `Veil` (pass 1, the activation redirect, pass
  2, focus-on-press, `deliver`) and are bounded too, with a fixture whose
  `Veil` sits under a clickable ancestor; `secondary`'s re-hit uses the
  overlays that remain, and `request_context` refuses a start outside the
  span; the Touch cell ticks past the long-press threshold; the
  `dismiss_outside` plant reverts its own fix rather than a span check;
  R-m-critic-1 says "shown red first, or `not-reproduced`".
- **T98.2** (B14, C8): `Default` and `ContextMenu` bubble by design and are
  `Na` with reasons held by cases; `ScrollPage` is judged and recorded.
- **T98.3** (A9): vertical-only and horizontal-only drags, and the column
  prints which drag reddened each plant; `place` stores the × box (B's
  note).
- **T98.5** (A6, B16, C9): `focus_published` is kept with `focus`, or a
  retry would leave two focus rings; the window's Wayland mechanism is a
  new `Session` method, not synthetic key-ups (which would reach the key
  hook); the cursor test needs no live `Window` once the mirrors are one
  value, moved first.
- **T98.6** (B9, C9, and nit A25): four measurers, not two; the two in
  core adopt the predicate; the users are listed by the index (rule 13);
  the sweep is one shaped string per measurer, `fonts`- and
  `shaping`-gated with its allowance; a Basic/Complex disagreement is filed,
  not absorbed. A confirmed the sweep is not circular.
- **T98.9** (A11): containers are enumerated from the program (instances
  owning more than one table row), since a helper (`lay_in_margin`) or a
  derive hides a layout call from any parser; the index half is a
  completeness check of names, said so.
- **T98.10** (A13): a returning function is allowed only if it is
  `#[must_use]`, and joins the scanned set.
- **T98.12** (A16, C9): membership comes from Ctrl+A leaving selected
  text, floored at three; the sweep runs on a real face with its allowance.
- **T98.15** (A15, B21, nit C23): the alloc arms carry a reason column for
  cells that allocate by design; host entries come from the wrapper's list,
  not a hand list.
- **T98.18** (B8, C11, nit A22): `STATES` is a string table, so it is
  iterated, not matched; the scheme keeps its exhaustive match.
- **T98.19** (B7, nit A23): three more rows (`OptionList`, `Pad`,
  `CommandList`) have name-required roles, added to Q8; the match covers
  every `accesskit::Role` variant; the published role is read at run time.
- **T98.24** (A17, B13, C13): the model is per derived type and affine in
  child count, a maximum over children, with leaf costs, a required const
  on hand-written impls, and a sweep to 16 children. Q1 is re-worded.
- **T98.25** (A18): the counter is read by a unit-test module inside
  `fulgurite-text/src`, which has none today.
- **T98.26** (A19, nit B20): the kill rule allows one refill per shrink;
  a thrash arm counts cycles; quiet is judged over the live set.
- **T98.32** (A20): the expected lines per height are computed from the
  priority order; at 40 px nothing fits.
- **T98.33** (A21, B10, nit C22): zero ink per backend as well as parity;
  `Cmd` patterns without `..`; the device crate's `Band` is the third
  raster, so the list turns a non-finite clip empty; a canvas-only case
  in the shell. Q11 covers all three.
- **T98.34** (B12, C9): the K82d line's text is pinned
  (`gpu_parity.sh:164` parses it); the shell's window-time lines are in
  scope; the tray binary's step and allowance are named.
- **T98.36** (B11, C12): it reverses a recorded decision, so it is Q13 with
  the evidence (the tables are already linked; no firmware links a
  chooser); the fold is per character, since `to_lowercase` can expand.
- **§3** (B15, C5): T98.23, T98.34 and T98.36 read the index; M98d waits
  for T98.7; Q2's fallback covers every index user; M98b's close carries
  T98.4's and T98.6's index halves.
- **§1** (C9, C10, C16): rule 9 is applied per task; every plant names its
  tier (rule 11); CI's display is fresh before each close (rule 12).
- **Q4** (C14): its consequence is T98.37. **Q9** (C15): R7's tasks always
  complete, and the cap is re-reasoned from the matrix's size.
- **§5** (C17): the round over R7 §5's unread list is a queued item with a
  trigger, not a promise.
- **T98.7** (B19, C18): M61's K2 (warm build) and M84's K2 (crate count)
  are told apart; the index's comparisons live in its own tests, so no
  shipping crate's tests depend on `syn`.
- **T98.4** (nit C25): the wrapper also covers `FrameSource`, whose
  provided methods the index lists.

**Nits.**

- T98.13 (A24, C24): the scan is scoped to receivers and claims "names
  it", not "handles it"; T98.17's sweep is the behaviour.
- T98.27 (B18, and A's check): the title said "a constant"; the search is
  linear in `max` once narrowed, and the narrowed `q` stays odd, at least 1
  and at most `max`.
- C25: `results-costs-m98c.md` is indexed in the commit that creates it;
  three copied script lines were off by one or two (`check_lss_setters.sh`
  `:34`, `check_wrappers.sh` `:44`, `check_cache_bounds.sh` `:33`), now
  corrected.
- **Rejected in part: T98.23's `unraw` for strings** (B17). B asked that
  the `Reloadable` save key (`macros/src/lib.rs:2242`) and variant names
  (`:2411`) drop the `r#` with `unraw`. They are only compared with strings
  made the same way, and R7's own control (`g_raw_ident2`) saves
  `{"r#type":5}` and restores it, so nothing is wrong; changing the key
  would change every saved state's format for no defect. The task now says
  why they are left alone.

**Checked and held** by the reviewers: every file and line the first draft
cited (A, B, C); T98.2's guard gap, T98.6's non-circular sweep, T98.8,
T98.11 (no later `impl Patch` method is misread), T98.16, T98.20, T98.21,
T98.22, T98.23's panic, T98.27's "same answer by construction", T98.28's
one `format!` per step, T98.29, T98.30, T98.31, T98.35 and T98.36's
`to_lowercase` in core; the ledger (43 ids, 43 rows, every severity equal
to R7's); and that none of Q4–Q7, Q9 and Q10 contradicts a recorded
decision.

## 7. What building found

- **T98.0: the matrix is 39 rows by 10 rules, 390 cells: 90 judged, 300
  `Na` with a reason** (it was 17 by 10, 62 judged). The rows are
  `EventKind::ALL` (21), `ActionKind::ALL` (9) and nine host entries; the
  trap's keys are `KeyKind::ALL` (18), Escape excused as the modal's own
  dismissal. Before the kinds, `Event::Planted` (with its arms in
  `is_focus_input` and `position`) left `every_cell_is_decided` green at
  "cells 170 = 10 rules x 17 variants; judged 62", which is R-m-critic-2
  shown red. The host entries are a test-local `HostEntry` until T98.4's
  `Session` wrapper exists; `host_row`'s exhaustive match is the hook it
  replaces.
- **T98.0: no stock widget is an ancestor that takes everything**, so a
  walk leaving the outer modal's span had nowhere to land and could not
  be seen. The fixture wraps that modal in a test-local `Catch`, which
  takes every event but a key's release and a focus change (a card is
  told neither) and counts what it took; the walk then reddens the trap
  as "the catch-all took". The inner modal's walks land on the page and
  its lone sibling instead.
- **T98.0: R-m-critic-1 is shown red**, so it is verified, not
  unverified: in the inner modal a right press, a posted request, the Menu
  key, Shift+F10, `Action::ContextMenu` and a held touch each open the
  page's `ContextMenu` (48 of 84 ContextRequest cases, 36 of 84 Touch).
- **T98.0: the trap with a menu open inside the modal is B3 as the plan
  said**: Shift+Tab walks out, and a `Default`, `Focus`, `ContextMenu` or
  `ScrollPage` action behind the modal is delivered, because the Action
  arm's `top_active` answers the menu. Those members are filed under
  R-m-core-frame-1 (the trap's span), not R-m-core-frame-2 (the menu's
  dismissal), since one routine fixes them.
- **T98.0: three planned cells cannot exhibit their rule and are `Na`.**
  Trap × PointerLeft: it tells the one hovered node and walks nothing.
  Trap × ScrollEnd: `deliver` starts at the node that took the wheel, and
  inside a modal that is the `Veil`, which takes what is aimed at itself.
  Marked × Increment, Decrement and SetValue: a value is the widget's own
  field, which no `NodeState` carries; with `mark_handled` emptied they
  stayed green (Expand and Collapse went red, 6 of 7 each). Trap × Focus
  is `Na` too: `tell_focus` delivers it through `deliver`, the walk the
  Linger cell judges.
- **T98.0: a combobox's `Expand` and `Collapse` are its owner's.** The
  reveal column judged "handled" as "taken by the focus", and the
  `Chooser` above the focused trigger takes them, which rule 2 of
  `docs/reveal-decision.md` owes no reveal. The cases name the owner
  (`TAKEN_BY_ITS_OWNER`, asserted still to match) rather than reading the
  pass's own taker, which would make the column agree with the code by
  construction. Every disclosure in the catalogue starts open, so an
  `Expand` case first collapses.
- **T98.1: the span is passed to every walk, and one walk was missing
  from the plan's list.** `overlaid` computes `modal_span` once (the
  topmost entry that `is_modal`, past any entry above it that is not) and
  hands it to `dispatch_at`, `tell_focus` and the reveal; `dispatch` and
  every caller without an overlay list pass `None`. Each walk ends at the
  modal's root only when it starts inside the span (`walk_root`): a modal
  with nothing focusable leaves focus behind it by M44/T44.9's decision,
  and a walk from there is unchanged. With the plan's walks bounded, the
  matrix still had 42 red cases on the outer modal, every one
  `Event::Reveal` from `reveal_owed` reaching the catch-all: filed as
  R-m-close-1 and fixed in its own commit.
- **T98.1: with a menu open in a dialog, Tab took the menu's branch, not
  the modal's.** `top_active` answers the menu, so the Tab rule dismissed
  it and stepped through the whole table. The step now walks inside the
  modal's span when one is open; Shift+Tab out of a dialog with its menu
  open is green (B3).
- **T98.1: a press elsewhere in a dialog never closed the dialog's
  menu** (R-m-core-frame-2). `dismiss_outside` returned on any overlay
  hit, and a `Veil` hits its whole box. It now dismisses only the
  overlays stacked above the topmost one hit. A press that closes only
  passive overlays answers handled, so `Boundaries` repaints what closed
  (a tip's label stayed on screen otherwise); `secondary` no longer
  re-hits the bare tree after a dismissal, since nothing it dismissed was
  hit.
- **T98.1: a context request ends at the modal's root, and the
  refusal the plan named is not built** (R-m-critic-1, Q3). The first
  build also refused a request starting outside the span; with that
  refusal deleted the matrix stayed green, because a pointer inside an
  open modal always hits the modal's box, and the only start outside it
  is the focus left behind a modal with nothing focusable, which every
  other walk leaves unbounded by M44/T44.9's decision. So it was removed
  rather than kept unshown.
- **T98.1's API breaks (D4).** `pass::deliver` and `pass::tell_focus`
  take the open modal's span (`Option<Range<usize>>`, `None` with no
  overlay list), and so does `pass::reveal` (R-m-close-1); `pass::modal_span` is new and public, for a host that
  delivers outside the pass (the driver's clocks and focus funnel).
- **T98.2: the bubble column reads the taker from the pass, and its
  first build judged nothing inside the split.** `Host` does not publish
  who took an event, so the column calls `pass::dispatch_overlaid_into`
  (the call `Host::pump` makes) with its own `Consumed`. With
  `SplitPane`'s target guard deleted it stayed green: the catalogue lays
  the split out 0 px tall, and the pass refuses an action aimed at a node
  with no area (`pass::gone`), so its panes were never targets. The
  column now gives the split a height, prints what it skips as gone, and
  asserts that something the split holds is a target. `Focus` is `Na`:
  the Action arm focuses its target or nothing and returns before any
  node is asked; what it pushes is the reveal's scroller. `ScrollPage`
  bubbles by design to the enclosing scroller (172 cases, the page): a
  scroller declines the other axis's page so an outer one takes it.
- **T98.2: only `Collapse`'s guard is built.** An `Expand` cannot bubble
  to a `Collapsible`: it is taken only when the section is shut, and what
  a shut section holds is hidden, which the pass refuses as a target. No
  case could show it, so the arm is unchanged.
- **T98.3: the release is judged against the band `hit` answers, and
  the column found the band and the ×'s box disagreeing.** The toast
  keeps `close_box` (the ×'s column to its right edge, its height) and the
  captured release must land inside it, both axes, both bounds. The
  drag-off column then still had one red case: the × pressed at its own
  right edge and dragged 8 px past its 20 px box lands in the right
  padding, which `hit` answers with the × too. Filed as R-m-close-2.
  The column's by-design members are R7's two others: the pickers (set
  aside: a release over a picker's trigger with no press toggles its pad,
  as in the cancel sweep) and the video's seek track
  (`RELEASE_OFF_ACTS`: a drag's release seeks where it reached, as a
  slider's does).
- **T98.3: R-m-close-2 is fixed by widening the ×'s box to the band,
  not by narrowing the band.** The showcase's drive clicks the toast 6 px
  in from its right edge, in the padding (`scripts/drive/widgets/surface.py`,
  "its × closes it"), and a wider box is a larger target; the focus ring
  and a reader's bounds now cover what takes the press.

- **T98.4: the guard's entries are the compiler's.** `tests/support/session_entries.rs`
  holds `Session`'s and `FrameSource`'s 47 methods as one token list;
  `tests/session_guard.rs` implements both traits from it (neither has a
  provided method, so a method missing from the list does not compile)
  and decides each exhaustively: 13 guarded, 4 caught with a reason, 30
  unreached under `session` alone (14, 6 and 27 with `agent` and `a11y`).
  Each is asserted on a fresh session whose application and widget hooks
  all panic, once, when armed: a guarded entry must reach a hook and
  fail, a caught one reach a hook and not fail, an unreached one reach
  none. Before the fix `cursor`, `resize` and `set_scale` each let the
  panic escape (`cursor_at`, and `style_state` asked by the `@media`
  queries' widget-state watch). The event matrix reads the same list:
  `host_row`'s hand-listed `HostEntry::ALL` is `entry_rows` over
  `SessionEntry::ALL` now, 7 of 47 entries driving its 8 session rows and
  `Density` a host-only row (`Program::density`, not a session entry).
- **T98.4: the window's redraw after a cursor panic was invisible to the
  first live leg.** Every agent request renders a frame, so the agent's
  screenshot drew the screen whether or not the window asked; and a
  pointer move arms the 500 ms hover-intent deadline, whose frame drew it
  too. With the redraw request deleted both stayed green. So site 13
  fires only once the pointer has rested (`Event::Linger`, whose frame
  arms nothing), and `scripts/panic_cursor.py` step 6 moves the real
  pointer and reads the window's own pixels (an X GetImage request) with no agent
  call: deleted, it hangs on "the window to present the panic screen by
  itself" (60 s); kept, the screen is drawn in about 530 ms.
- **T98.4's API breaks (D4).** `Session::cursor` takes `&mut self`;
  `Host::resize_deferred`, `Host::set_scale_deferred` and
  `Host::settle_view` are new (`Host::resize` and `Host::set_scale` keep
  their behaviour). `fixtures/panic-app`'s job trigger is 14, its window
  600 px wide.

- **T98.4: `copy` is guarded too, filed as R-m-close-3.** Declared
  guarded, the sweep reported "copy (Guarded): reached `selection` and
  raised no screen". `Session::copy` takes `&mut self` (API break, D4) and
  runs in `guarded`; `keys::clipboard_shortcut` answers `true` when the
  read failed the session, so the window's caller asks for the frame that
  draws the screen. Three entries stay caught, each with its reason held:
  `images`, `title`, `save` (and `agent`, `a11y_tree` with their features).
- **The plan's `FrameSource` claim was wrong.** It said `frame_rgba` and
  `fetch_rgba` (`session.rs:50–53`) were provided methods the wrapper
  would not force; those are `Backend`'s, in the window crate.
  `FrameSource` has four methods and no provided one, so the compiler
  holds its list as it does `Session`'s, and T98.7's index has nothing to
  add there.

- **T98.5: five fields outlived the panic reset, not one.** The field
  sweep, set before the panic, found `clicks`, `state_writes`,
  `overlay_return`, `held` and `pointer` all surviving the hand-listed
  reset; only `held` had a symptom anyone had shown. The struct update
  resets all five, and `state_writes` (a diagnostic count) restarting at
  zero after a retry is the cost.

- **T98.5: R-m-platform-1's Wayland trigger, as a unit showing.** On
  `WindowEvent::Focused(false)` the window calls `keys::window_focus`,
  which calls the new `Session::forget_held_keys` (API addition, D4; it
  runs no application code, so the guard sweep has it unreached and the
  event matrix gives it a reason). Shown by `tests/key_text.rs`
  `focus_loss`: Enter down, focus lost and back with no release, then a
  whole Enter: presses 1 with the call removed, 2 with it. Not driven on
  a compositor: no script injects keys under weston, so the window arm's
  call to `window_focus` is held by reading, as `deliver_key`'s is.

- **T98.6: the two desktop measurers already agreed with the predicate;
  the two core ones did not.** The sweep (`crates/fulgurite-shell/tests/line_ends.rs`)
  shaped all 63,488 BMP scalars, each as `"a{c}a"` rather than in one
  string (a run of 63,488 characters through bidi and the shaper would
  make one character's break depend on its neighbours): Basic and Complex
  broke at exactly the seven, `"a\r\na"` once; `BakedFace` at `'\n'`
  only, and `BlockMetrics` at none. No `R-m-close` member: Basic and
  Complex do not disagree. The core predicate is
  `fulgurite::text::ends_line` (API addition, D4), which the Shaper's
  `line_separator` now calls; `BlockMetrics` now lays out a line per hard
  break (a behaviour change every stand-in measurement of a text with a
  newline sees; the workspace's 2,551 tests did not move). A `TextArea`
  takes a typed U+2028 or U+2029 as `'\n'`, and a typed control
  character stays refused (a newline is typed as Enter). The firmware
  cost is +68 B of `size` (+88 on `firmware_interactive`), under K4's
  550; four rows of `docs/results-embedded.md` were re-recorded.
- **T98.6's index half is M98b's** (rule 13): every literal `'\n'`,
  `split('\n')`, `find('\n')` and `lines()` in the widgets crate listed
  by T98.7's index, each the predicate or a reason. Known today and left
  for it: `rich.rs`'s two `split('\n')` (Markdown source and rich text),
  `TextArea`'s logical-line helpers (correct while its value holds only
  `'\n'`, which the filters now guarantee), `edit.rs`'s line bounds, and
  `PickList`'s type-ahead `Event::Text` arm.

- **T98.7: the index, and `just scans`.** `tools/source-index`
  (`fulgurite-source-index`, `publish = false`) parses every `.rs` under
  `crates/*/src` with `syn` (`full`, `visit`): 136 files, 64 `impl Node`,
  4,624 functions, 24,905 calls. Its self-test finds R7 §3 A's spellings
  (qualified, wrapped, submodule, renamed trait and function, UFCS and
  `.layout (`, aliases, `hashbrown`, `VecDeque`, a release in a tuple, an
  `Option` and `matches!`, a call inside `assert!`), and reports what it
  cannot read as **unseen**: in the tree, eleven sites, three
  `macro_rules!` (`wrapper_tables`, `no_handlers`, `stateless`, `wraps`)
  and seven `quote!` impls in the derives. Injections: a walk that does
  not recurse misses `Inner`; a trait named by its first segment misses
  `Qualified` and `Renamed`; macro arguments unparsed miss the call in
  `assert!`; each red by name, and three `build` plants keep them.
  **`just scans` is in `check`'s closure**, so `just ci`'s step set grows
  from 38 to 39 (`ci.sh` and `ci_verify.py` both derive it from the
  justfile). **K2 cannot move, by construction**: `syn`'s `visit` reaches
  a build only when it selects this crate; `cargo tree -p counter-window`
  and `-p showcase` (the K2 arms of `scripts/lss_build_cost.sh`) show no
  `visit`, `--workspace` shows it. M84's K2 is a default window's crate
  list, which no default build reaches either. **`check_static_plants.sh`
  reads `scans:` and, since the targeted round's report, every recipe
  either one depends on** (`just --dump`'s graph): a `static: dep` whose
  dependency ran an unplanted check had read "0 with neither". Two new
  `static` plants hold both. `syn`, `quote` and `proc-macro2` moved to
  `[workspace.dependencies]`, which `check_manifests.sh` asks of a version
  two manifests write.

- **T98.8, R-m-gates-2: the catalogue's rows, read as data.** The plan
  had the index include `a11y_roles.rs` by `#[path]`; that file is
  `a11y`-gated, `mod catalogue;` resolves beside it, and its tests would
  have run twice. So the index reads `ROWS`'s initializer instead,
  evaluating each row's constructor against the `Row { .. }` its body
  builds (`row(wid, impl_name, ..)` takes `impl_name` from its argument,
  `toggle(..)` from its literal), and the index crate needs no
  dev-dependency on the framework. A row behind `#[cfg(feature =
  "shader")]` is read in every build, so `FEATURE_GATED` and its excusal
  went with `node_impls`. 58 impls, 58 rows' names. Red: three undeclared
  files (qualified, wrapped, in `src/sub/`) left the old
  `every_node_impl_has_a_row` green at "Node impls: 58 (57 covered)"; the
  index names all three.

- **T98.8, R-m-core-style-lss-1: `check_arena_mut.sh` retired, its five
  plants became four behaviour plants and two index plants.** The index
  finds seven `arena_mut` bodies, the six owners and none else; `OWNERS`
  is read from its initializer as `ROWS` is. Red: R7's owner (`impl
  fulgurite::widget::Node for Owner`, `.first_mut()`, `Option::None`)
  planted in core's src left `check_arena_mut.sh` at "7 owners (3
  forward), 8 counts", rc 0, and the sweep's `owners_in_source` without
  `Owner`; the index names it. With every owner in the sweep, the sweep
  is the rule: the `?` guard, `.first().map(..)`, a tail `None` and a
  count read from the rows each make the empty `List` disagree with the
  filled one (`[(0, 1, [None])] against [(0, 1, [Some(["fixed"])])]`; the
  count `[(0, 0, ..)]`), so those plants edit `hatch.rs` against the
  sweep instead of a regex.

- **T98.9, R-m-gates-7: `check_wrappers.sh` retired; containers from the
  program, core and slots from the index.** The catalogue half lives in
  `a11y_roles.rs`, beside `ROWS` (a row's `impl_name` is the case's
  name): a row whose node owns another table row or an arena is a
  container. It finds 24, and one the scan never had: **`Toast`**, whose
  × is a second row; its new `own-size` case passes (200 px, the × inside,
  0 past its edge), so it is an edit, not an `R-m-close` member. The
  scan's `NumberInput`, `Markdown` and `Selectable` own no table row (their
  parts are not nodes) and keep their cases. The index half holds core's
  five `impl Node`s (`Vacant` listed with its reason) and every self type
  taking a `Widget`-bound parameter: 20 slots, one more than the scan's 19,
  **`Option<W>`**, which it skipped for want of a `pub struct` in the
  workspace; its new `forwards` case passes (1 probe, its handler ran).
  Red: R7's `Frame2` (UFCS) and `Frame3` (`.layout (`) left the scan at
  "containers 31 (own-size cases 31), slotted 19", rc 0; the index names
  both for want of a `forwards` case (and `catalogue_rows` for want of a
  row). Plants: `Pin` re-spelled by UFCS, by `.layout (` and through
  `lay_in_margin`, its marker dropped, each red in the catalogue half as
  "Pin (#Pin: 1 child rows, 0 arenas)"; the scan's three plants rewritten
  for the index.

- **T98.10, R-m-core-frame-3: `check_dispatch_marks.sh` retired; the
  index lists the shapes of use and refuses the rest.**
  `tools/source-index/tests/dispatch_answers.rs` (in `just scans`) finds
  every call of the four entries, by method, path, `use` rename or inside a
  macro's arguments, and accepts it only as an `if`/`while` condition with
  a live branch (through `!`, parentheses, `&&`/`||`/`|`/`&`), a `match` or
  `if let` scrutinee, a binding (or assignment) to a name read later, a
  field store, an `assert!`, or the return of a `#[must_use]` function,
  which then joins the set transitively. Everything else is refused unless
  its allow table names the function (`paste_as_typing`, `tell_focus`, the
  reasons the script carried) and the discard is spelled
  `#[allow(clippy::let_underscore_must_use)] let _ =`. **A return without
  `#[must_use]` is refused too**, which the script never asked: it found
  `pass::dispatch_overlaid`, which returns `dispatch_overlaid_into`'s
  answer unmarked; it hands that call a fresh `Consumed` and drops it, so
  no caller can mark from it, and the scan's return table lists it with that reason
  rather than adding `#[must_use]` (its callers are tests and the firmware
  fixture). The `.nodes().len()` rule moved with it, as a parsed method
  chain. Red: R7's three spellings (`let _ = !f()`, `f().then_some(())`,
  `if f() {}`) beside a plain `let _ = f()` in a planted file: the script
  "dispatch calls 15 (answer used 12, allowed 2)", naming only the plain
  one; the index refuses all four by name. Plants: the script's six
  static plants as build plants on real call sites, R7's three, and a
  non-`#[must_use]` relay, each red by name.

- **T98.11, R-m-core-style-lss-2: `check_lss_setters.sh` retired; both
  sides parsed.** `tools/source-index/tests/lss_setters.rs` (in `just
  scans`): a setter is a `pub` method of any inherent `impl Patch` under
  `crates/fulgurite/src` taking `self` by value and returning `Self` or
  `Patch`; a declaration is the string of a `setter:`, `also_setter:` or
  `role_setter: Some(..)` field in a module-level `const` of `lower.rs`.
  **Only `const` items count**: four `Property` literals built inside
  functions (palette roles, `@fills`) carry `setter: ""`, which the
  script's `\w+` skipped by accident and the first parse read as a
  declaration naming no setter. The mirrors are every `mirror!` in
  `lower.rs` (nine today, found, not listed), each against the one core
  enum of its name, in order. Red: `letter_spacing` (a `const` setter in
  the third `impl Patch` block), `word_gap` (non-`const`) and `tab_gap`
  (`self` rebound, returning `Patch`) left the script at "Patch has 49
  setters, the .lss table names 49 ... []", rc 0; the index (52 setters) names all three. Plants: those three, the script's two (moved
  to `build`), and a drifted `Align` mirror, each red by name.

- **T98.12, R-m-widgets-text-4: the caller scan is the index's, and the
  behaviour is a pixel sweep over the catalogue.**
  `crates/fulgurite-shell/tests/selection_tint_sweep.rs` (`fonts`-gated,
  not with the shell's `shader`, as `disabled.rs`; its allowance line is
  in `scripts/zero-tests-alone.allow`) focuses every catalogue node and
  presses Ctrl+A: **8 of 135 nodes** are members (`TextInput`, `TextArea`,
  `NumberInput`, the search field, both chooser triggers, the editor's
  input, `Selectable`), floored at the three known. Each is painted alone
  (its own display list, so a chooser's chevron and a neighbour's ink are
  not judged) at widths 40 and 90 under the pinned face at 24 px, an
  editable one holding a 52-letter word, focus taken away so no caret is
  drawn; per tint rect, the middle third of its rows (where no
  neighbour's ascender or descender reaches) must hold no ink past the
  tint's right edge by more than 2 px, and every row with ink must lie in
  a tint rect. **Clean: at most 1 px past** (DejaVu's overhangs);
  `Selectable` with `&[]` for its ends: 4 to 13 px on 4 of its 6 lines at
  40, 12 px at 90; `TextArea` with `&[]`: 28 rows of ink no tint rect
  spans, and it no longer wraps into separate rects. The pixel reference
  was chosen over the display list's text rects because a run's rect
  holds the whole run, not where its last glyph ends.
  `tools/source-index/tests/caret_spans.rs` replaces M96's
  `every_caller_of_caret_spans_has_a_case`: 4 callers found through the
  index, each judged by rule 2's shapes (a field, a non-empty array, a
  local binding that is no `const`); a caller outside the catalogue (no
  `impl Node` in the widgets crate for its owner) needs a `CASES` entry,
  and there are none. Red: R7's aliased caller in a planted file left the
  old test green ("callers: textarea.rs 1001, 1006, selectable.rs 233,
  input.rs 821"); the index names it twice (empty ends, no case). Plants:
  R7's four spellings (alias, bare import with `&[][..]`, a subdirectory
  with `[].as_slice()`, a `const` empty slice in `Selectable`), and the
  sweep's `&[]` in `Selectable`, all `build`.

- **T98.13, R-m-gates-3: `check_pointer_cancel.sh` retired; a receiver
  is found by what it is handed, a release by its name.**
  `tools/source-index/tests/pointer_cancel.rs` (in `just scans`): a
  receiver is an `on_event`, a `feed`, a function with a parameter whose
  type holds an `Event` anywhere (`Option<&Event>` included, renames
  followed), or a method of `Event` taking `self`; it receives a release
  when its tokens, macro bodies included, name `PointerUp` or a rename of
  it. It finds the script's 22 sites exactly (13 name a cancel, 9 say why
  not, 7 typed receivers with 7 cases). Red: R7's `Plant` in `drag.rs` (a
  `feed` matching `(Some(Event::PointerUp { x, y, button: _ }), true)`, an
  `on_event` reading `matches!(ev, Event::PointerUp { x: _, y: _, button:
  _ })`) left the script at "22 release sites", rc 0; the index names
  both. **Its first build missed an `Option<&Event>` parameter**: the
  plant `settle(ev: Option<&Event>)` stayed green, because a parameter was
  read by its type's last segment (`Option`); a type now counts when any
  identifier in it is `Event`. Plants: R7's three (tuple, `Option`,
  `matches!`), M97's `if let` and `let .. else`, and the script's arm,
  case and new-release plants, all moved to `build`; the script's five
  `static` plants went with it.

- **T98.14, R-m-gates-4: `check_overlay_top.sh` retired; the index lists
  readers whose sink type is declared.**
  `tools/source-index/tests/overlay_readers.rs` (in `just scans`) judges
  a call of a sink method (`len`, `entry`, `at`, `is_empty`, `defer`,
  `clear`, `refused`) by its receiver: a parameter or typed `let` whose
  type holds `dyn`/`impl OverlaySink`, an implementing type or a
  sink-bounded generic (the function's or its `impl`'s), a field of
  `self` or of a parameter whose struct declares it so, or a UFCS
  `OverlaySink::` path. Of 1,374 calls of those names in `crates/*/src`,
  29 are on a declared sink, in 10 functions: `top_active`, `modal_span`,
  `overlaid` (its `site:` case), and seven of the overlay machinery that
  walk every entry (`paint_overlaid`, `hit_test_overlaid`,
  `dismiss_outside`, `settle_overlays`, `overlays_unsettled`,
  `Deferring::defer`, `Host::open_overlays`). **The plan's "listed with
  its case in `overlay_passive_tip.rs`" was not followed for those
  seven**: none decides by which entry is on top, so each is allowed in
  the scan with its reason and the test that exercises it, which the
  scan checks exists. The script's second half stays: each of the four
  askers of `top_active` has a `site:` case. Red: R7's three
  (`sink.entry(sink.len() - 1)`, `- 1usize`, `.map(..).last()`) in
  `drag.rs` left the script at "last-entry reads 1 (Escape 1)", rc 0; the
  index names all three. Plants: those three and M97's six, each through
  a declared sink, `build`; and a read through an untyped local in the
  Tab rule, which the scan cannot see (and `overlaid` is cased anyway),
  red in the matrix's trap pass: "Trap x Ev(Key): 16 failures, first:
  .. key Tab .. (Over modal, Tip)".

- **T98.15, R-m-platform-4: `check_frame_take.sh` retired; takes are found
  by declared type.** `tools/source-index/tests/frame_take.rs` (in `just
  scans`) reads a buffer place by its declared type (a field reached
  through the index's structs, or a `&mut` parameter or typed `let`; `Vec`,
  `VecDeque`, `String`, an `Option` of one), and **widens the plan's
  buffer to a non-generic workspace struct with such a field**,
  transitively: the frame path's takes of `ShadowScratch`, `GlassScratch`,
  `PathScratch` and the GPU's `FrameScratch` are takes of buffers, and a
  `Vec`-only rule would not have seen them. A take is `mem::take`,
  `mem::replace`, `Option::take` (by any path or import), `.take()` on an
  `Option` of one, a `mem::swap` with anything not another buffer place,
  a collected `drain(<any range>)`, a `split_off`, or a `&mut` pass to a
  workspace function that takes its parameter, transitively. Clean: 16
  takes, all put back or reasoned; 26 `&mut` passes, all to in-place
  reuse (the plan's "72" counted every `&mut` pass, not only buffers'); 1
  exchange of two kept buffers. Two `Option::take`s the script never read
  (`OpenProgram::spec`'s and `run_program`'s agent address, once per
  window) carry reasons. Red: R7's three in `after_dispatch` left the
  script at "33 takes", rc 0; the index names each.

- **T98.15, R-m-gates-5: a put-back is the binding the take produced.**
  The script, and the index scan's first commit, counted any assignment
  to the taken place as a put-back, so `let t = mem::take(p); *p =
  Vec::new();` passed and freed the buffer all the same. A take now
  passes only when the binding its `let` gave it (or the local it was
  swapped with) is assigned, swapped or replaced back into the same place
  elsewhere in the function (`place = v`, `place = Some(v)`). Clean: the
  same 16 takes pass. The fresh-put-back plant, green under the first
  commit's rule, is red.

- **T98.15, the behaviour half: an alloc arm per event kind and per host
  entry.** `alloc_gate.rs`'s variant arms now cover every kind of core's
  `EventKind::ALL` (21; the test fails by name on a kind with none) with a
  reason column: posted directly (10), synthesized through the input the
  arm counts (Hover, Focus, Leave, Reveal, Visibility: none of these is
  enqueued by a host, so the arm counts the move, press, key or scroll
  that produces it), or quiet with its reason and held at zero frames
  changed (ScrollEnd, Linger, Modifiers, ContextRequest, Menu, Theme: a
  bare `Host` follows no theme). Every arm reads 0 and 0 under both
  strategies. The **host entries** are `Session`'s and `FrameSource`'s 46
  methods from T98.4's list, each on a fresh session, 40 calls counted:
  43 read 0 and 0; three allocate by design and are bounded at what they
  allocate, not exempted: `copy` (1 and 1 a call, the text it hands
  over), `agent` (1 and 1 without `agent`, the refusal; 764 and 764 with
  it, `ui.getTree`'s JSON), `a11y_tree` with `a11y` (50 and 50, the tree
  the platform asked for). **The plan's examples of cells that allocate
  by design (a `ContextRequest` or `Menu` opening a popup, a `Theme`
  re-resolving the palette) did not arise on this tree**: nothing here
  opens on them, so they are quiet rows, and a tree that opens a popup on
  a context request is the event matrix's case, not this gate's. Plants
  (build): a take-and-free on `PointerCancel`'s path in `pass.rs` (red
  "boundaries: PointerCancel: allocs 40 frees 40"), one in
  `Session::next_deadline_ms` (red at "allocs 40 frees 40, bound 0 and
  0"), and an arm that stops delivering `Touch` ("event kinds with no
  alloc arm: [Touch]").

- **T98.16, R-m-gpu-1: `check_cache_bounds.sh` retired; stores are found
  by declared type.** `tools/source-index/tests/cache_bounds.rs` (in `just
  scans`) reads every struct field in the renderers' sources whose type,
  through `type` aliases and wrappers (`Mutex`, `RefCell`, `Option`,
  `Arc`, ..) by any path, is a map, a set, a `VecDeque`, a `String`, a
  `Vec` whose element owns a buffer (through tuples and any workspace
  struct), or a struct declared outside these sources that holds one
  (core's `DisplayList`, the agent). **A borrowed field (`&'a mut Vec`)
  is its owner's** and is not read; **a struct-level `bound:` line covers
  every field of a value or a scratch struct cleared whole**, which the
  plan did not say and 19 structs use. Clean: 44 stores, all bounded;
  the bound lines were written for every store the wider rule of the next
  commit reads (95), so both commits pass on the clean tree. Red: R7's
  five planted in `GlyphCache` left the script at "14 maps (14 say their
  bound)", rc 0, each; the index names each with its kind. Plants
  (build): those five and M96/M97's five, moved from `static`.

- **T98.16, R-m-gates-8: a `Vec` is a store whatever its element.** The
  plan's rule (a `Vec` only of buffer owners) would still have read two
  of `RunStore`'s four growing stores, since `runs` and `placed` are
  `Vec`s of plain values that grow with its index. Every `Vec` field is a
  store now: 95 in the renderers' sources, all bounded (the bound lines
  landed with R-m-gpu-1's commit). Red: `RunStore.placed` with its
  `bound:` line dropped stayed green under R-m-gpu-1's rule and is named
  now.

- **T98.16 builds M99's T99.21 (R-n-gates-1, Q11): the churn gates bound
  the growth a frame.** As planned (16 B a frame by least squares, a window
  at least as long as everything before it, the ratio printed), with two
  departures the clean tree forced. **A sample is the least live heap of
  its block of frames**, not the heap at the block's end: the GPU's heap is
  a sawtooth (its placed-run store fills about 750 B a frame and empties
  every ~4,000 frames), and a fit through instantaneous samples read 6.9 B
  a frame or -9.4 depending on where they fell; a store that never evicts
  raises every trough. **The GPU's window is 40,000 frames** (was 20,000),
  so each of its eight blocks holds a whole tooth. Clean: canvas 0.150 B a
  frame, GPU 0.944 (quiet) and 0.150 / 0.641 under 64 busy loops. Plants:
  one 64 B box a frame reads 75.9 B a frame on the canvas (`build`) and
  78.1 on the GPU (`slow`); twice the warm heap passed both (1.200x,
  1.319x). The atlases keep the 2x ratio bound.

- **T98.4's index half (rule 13), carried by M98b.**
  `tools/source-index/tests/hostile_hooks.rs` (in `just scans`) reads
  `trait Node`'s 43 methods from the core and holds `session_guard.rs`'s
  `impl Node for Hostile` to them: each is overridden with a body calling
  `fire("<its name>")`, or written by `leaf_common!` (read through the
  macros it invokes: 8). Red: at the parent the hostile left 25 hooks to
  their provided bodies (`on_event`, `is_modal`, `content_absent`, the
  arena accessors, ..), each named; with them overridden, `session_guard`
  is green under `session`, `session agent` and `session agent a11y`, so
  no entry reached a widget hook unguarded. `probe` and `stats` sit behind
  the core's `observe`, which a test outside the core cannot name: the
  core's build script prints `cargo:observe=1` beside `cargo:shader=1`
  and the shell's turns it into `cfg(fulgurite_observe)` (no shipped code
  reads it). Plants (build): a dropped hook, a new trait method, an
  override firing another name.

- **T98.6's index half found R-m-close-4.** Its reason for `TextArea`'s
  `'\n'`-only line helpers was "the value holds only `'\n'`", which the
  input filters guaranteed for typing, paste and composition and nothing
  guaranteed for the application's `set_str`, `new` and `insert`. Fixed by
  `edit::line_breaks`, which keeps the field's line breaks only (`'\n'` in
  an area, none in a single-line field) and every other character as
  given; `printable` stays typing's and paste's. **API change**: a value
  set with `\r\n`, a lone `\r` or another `ends_line` character reads
  back with `'\n'` (an area) or without it (a single-line field).

- **T98.6's index half found R-m-close-5.** The Markdown parser's reason
  for splitting at `'\n'` was to be "CommonMark's lines", and CommonMark
  has a lone `\r` too. `rich::source_lines` splits at all three and is
  the one reader for the parser and `link_target`.

- **T98.6's index half (rule 13), carried by M98b.**
  `tools/source-index/tests/line_breaks.rs` (in `just scans`) reads the
  predicate's set from `ends_line`'s own body and lists every literal in
  `crates/fulgurite-widgets/src` (outside `#[cfg(test)]`) that is or holds
  one of its characters, in an expression, a pattern or a macro's tokens,
  and every `.lines()` call: 31 sites in 13 functions, each now with a
  `// line-break:` reason in its function (`printable` and `line_breaks`
  are the filters; `TextArea`'s helpers and `line_at` read a value that
  holds only `'\n'`; the Enter arm and `Markdown`'s published value write
  one; `rich::source_lines` splits at CommonMark's three). The plan's
  list of 15 `split`/`find`/`lines`/`==` matches was the spelling count;
  the literal count is twice it. Writing the reasons found R-m-close-4
  (the area's reason was false for an application's `set_str`) and
  R-m-close-5 (Markdown's was false for a lone `\r`), each fixed rather
  than excused. Plants (build): a `split('\n')`, a named separator
  const, a `.lines()`, a CR LF in `matches!`, a dropped reason.

- **T98.17, R-m-gates-1: the thumb points reached neither scrollbar until
  the sheet moved them.** The sweep presses each node at `At`'s five
  points (the middle, 6 px in from the right, 3 px in at the top, middle
  and bottom) and adds a third leg: a fresh press at another point in the
  same box (60% across, three quarters down) and a move. Both thumbs were
  still out of reach on the first run, for reasons the plan did not
  foresee: **the catalogue's `DataGrid` and `ScrollView` are 800 px wide,
  so their bars lay under the page scroller's own bar**, which took every
  right-edge press; and at 50 px the grid's thumb filled its whole track
  (`MIN_THUMB` 24 against a 22 px body), so a drag could not move it. The
  cancel sheet now gives both a 300 px width and the grid 70 px. The
  third point is in the grid's second column because a press on column 0
  of a new row is not consumed (the rows record the row first, so the
  grid sees nothing moved) and so takes no capture. The setup is asserted
  and printed: a drag began on a `datagrid` (from `Right`, `ThumbMiddle`)
  and a `scrollview` (`Right`, `ThumbTop`, `ThumbMiddle`), and a third
  press went back to a grid holding one in 4 cases. Red: `grid.rs`'s
  cancel arm dropped, 222 cases and 0 failures before; 2 failures after,
  one per strategy, on the grid's `Right`/`Back` case (`build` plant
  `cancel-grid-thumb`). Clean: 398 cases, 0 failures; the test runs 181 s
  against 93. `DataGrid`'s and `ScrollView`'s `// cancel:` markers moved
  from `fulgurite-shell/tests/pointer_cancel.rs` onto the sweep, whose
  rustdoc names what it still does not reach (a `Toast`'s ×, `Drag`,
  `gesture.rs`).

- **T98.18, R-m-core-style-lss-3: shown red, then fixed.** Both of the
  review's injections were green before (`lss_parity` 3 of 3,
  `lss_media` 3 of 3, re-run here). `lss_every_variant.lss` now names all
  eleven states, each in a rule of its own; **`:selected` could not go on
  `#title`**, since the lowering refuses it outside a row template's root,
  so the sheet's tree is a new `Every` (`Ui`'s nodes and a `#list` whose
  template root carries `.row`). The every-variant test iterates
  `lower::STATES` (111 values wanted, it was 100), `lss_media.lss` gains a
  `prefers-color-scheme: light` block and its test asserts every scheme
  but `any` is named, and a third test loads one rule per `STATES` row
  through `lss::load_str`. `state()` answers an error, and `rule`,
  `simple` and `intern_complex` carry it to the reader's `LssError` as
  `file:line:col`. Red after: `:unchecked` to `CHECKED` differs at
  `lss_every_variant.lss` rule 87; `Light` to `Dark` differs at
  `lss_media.lss` block 3; a planted `("planted", "PLANTED")` row was an
  `unreachable!` panic in `lss.rs` before and is a load error naming
  `:planted` now. Plants (build): `lss-state-arm-swapped`,
  `lss-scheme-arm-swapped`, `lss-state-no-arm`.

- **T98.19, R-m-widgets-other-4: the column reads every emitted node, and
  found the parts too.** `a11y_roles.rs`'s `name_required` is a `match`
  over all 182 `accesskit::Role` variants of 0.25 with no wildcard; its
  set is Q8's: the dialogs, the grids (`Grid`, `TreeGrid`, `ListGrid`),
  `Tree`, `ListBox`, `Table`, `TabList`, `Menu` and `MenuBar`. A control's
  name stays the `named` column's, so `Image` and the input roles are not
  in it. Red: 19 unnamed nodes, the twelve the plan named and **seven
  parts**: the four pickers' pads (`picker-pad`, a `Pad`), the context
  menu's list and the menu bar's list (each a `CommandList`), all of
  kinds Q8 already names, so they are this finding's and not new members.
  Each kind gains `set_label` (Strip's and Tree's getter is `name()`,
  since `label(i)` is a row's), and the owners name their parts:
  `Picker::set_label` names its pad, `ContextMenu::set_label` its list,
  and `MenuBar` names its list by the title it opens (the first until
  one opens). The catalogue builds all of them named: 23 name-required
  nodes, 0 unnamed. Plant (build): `a11y-name-required-veil`, the veil's
  label set and not published, red on `Modal`. `Application` and
  `TextRun` left `scripts/doc-identifiers.allow`, live tokens now.
  **Naming the bar's list by its title made `~=File` name two nodes**
  (the title's `MenuItem` and the list), which only the live widget drive
  could see: `just check`'s `live` step failed MenuBar under every
  strategy, "selector `~=File` matched 2 nodes". A reader hearing the
  open menu as "File" is right, so the name stays and the drive
  addresses a title by row and text (`> %0 ~=File`); `MenuBar`'s
  rustdoc says so.

- **T98.20, R-m-widgets-text-3: Q7 (a), and the reach column could not
  see it until it asked who took the key.** `Selectable` extends its
  selection with Shift and Left, Right, Up, Down, Home or End while
  focused (`Selectable::moved`: a grapheme, the row's ends, the nearest
  offset a row away at the caret's x, all through `offset_at`); only the
  shifted keys are its, so a plain arrow still walks the group
  (`tests/selectable.rs`, `the_keyboard_extends_a_selection_and_arrows_still_walk`,
  holds both). **Deleting the exemption row left the column green with
  the arm deleted too**: the Key cell asked only that some key changed the
  frame, and a plain Up walked focus off the selectable, whose selection
  clears on blur. So the cell now tries each key alone and with Shift
  (`REACH_MODS`) and passes a key only if the pass records the control
  as its taker (the catalogue node or the focused node's owner, with its
  parts: a toast takes the Enter its × was sent) and focus stays in the
  control or goes nowhere (`reach_key`). With the arm deleted that is 4
  failures, the selectable at both press points under both strategies;
  with it, 0 of 54. **A departure:** with the row gone the Act cell went
  red on the selectable (no `Action` selects text; the core has no
  selection variant), so `REACH_ACT_EXEMPT` holds that by reason, and an
  entry whose action starts changing the frame fails as stale. Plant
  (build): `reach-selectable-shift`.

- **T98.21, R-m-widgets-other-5: the hit column, and how it opens a
  popup.** `event_matrix.rs`'s `hit` sweeps 25 points over every drawn
  catalogue node at widths 40, 90 and 800 (the page scrolled by half a
  view at a time), and again with each popup open, over that overlay's
  nodes and the page: 26,241 points on a side, 52,482 cases, in about
  45 s. Red: 570 answers, all `toast-close` with `local` in the toast's
  frame (for example (10.0, 0.5) where its own origin gives (6.0, 0.5)).
  `Toast::hit` now frames `local` at the node it answers. `HIT_ALLOWED`
  holds `labelled` and `searchfield` by reason, and an entry no case
  meets fails (a planted stale entry added one failure). **A departure in
  the opening:** the plan said "with each popup open" and named no way
  to open them. `Action::Expand` on a focusable node or its parent opens
  the choosers, the pickers and the menu bar; `ContextMenu` opens the
  page's menu (from every node, so a popup set already swept at a width
  is not swept again); the `Select` and the three veils are opened as an
  application does (`DIRECT_OPENERS`), and the tooltip by a resting
  pointer and the host's `Linger`. Thirteen popups a width, every one of
  the catalogue's. The column is `Rl::Hit`, judged on the PointerDown
  row; the other pointer rows are `Na` (same hit test, or a capture),
  and every non-pointer row says it is routed by no point. Plant
  (build): `hit-toast-local`.

- **T98.22, R-m-agent-reload-macros-1: one refusal for every derive, and
  the matrix reads its positions from the derive.** `refuse_misplaced`
  (`crates/fulgurite-macros/src/lib.rs`) takes, per attribute a derive
  declares, the positions it reads (type, field, variant, variant field)
  and a sentence saying where it goes, and runs after the derives' own
  position checks (`refuse_struct_wid`, `refuse_enum_attrs`,
  `refuse_type_level_reload`, whose sentences are kept). Red: at the
  parent, `fail_misplaced_app.rs` and `fail_misplaced_reload.rs`
  compiled and `fail_misplaced_static_tree.rs` was missing its
  field-level error; the enum cases already failed, `StaticTree`'s by
  `refuse_enum_attrs` and `App`'s whole. The matrix's `misplaced` cell
  reads each derive's position lists from its `refuse_misplaced` call:
  22 cells over 8 lists, each naming a case that writes the attribute
  and has a `.stderr`, and a position the derive reads must name none.
  Plant (static): `derive-attr-misplaced-dropped`. Firmware +0 on all
  seven binaries; `just stack` green and unchanged.

- **T98.23, R-m-agent-reload-macros-2: two sites, and both were
  `StaticTree`'s.** `call_child` and `call_child_ref` rebuilt each field's
  identifier from `to_string()`; they take the field's `syn::Ident` now.
  `pass_raw_ident.rs` holds every derive to a raw field (`StaticTree`
  plain and `fuse`, `Reloadable` on a struct and on an enum with a raw
  variant, `App` with raw `#[tree]`, `#[state]` and `#[bind]` fields and
  a raw bind path); red at the parent, "proc-macro derive panicked ...
  `\"r#type\"` is not a valid identifier", twice. Nothing else
  panicked: `Reloadable` and `App` already kept their tokens.
  `check_derive_attr_cases.py` requires an item per declared derive in
  that case (plant, static: `derive-attr-raw-missing`). The `Ident::new`
  list is `tools/source-index/tests/ident_from_string.rs` in `just
  scans`: every `Ident::new` (resolved through renames) and
  `format_ident!` in the macros crate carries an `// ident:` reason; six
  sites, all names from the derive's or the lowering's own tables (plant,
  build: `ident-from-string`, the old rebuild). The save keys that keep
  `r#` are left alone, as the plan says; the pass case's `Saved` derives
  one. Firmware +0.

- **T98.24, R-m-embedded-docs-goals-1, -2: the model stands, per derived
  type, and the claim is kept.** Measured first, on `size` under qemu,
  over columns and rows with 1 to 32 children, `stack`, `wrap` and `grid`
  to 16, a derived enum, every hand-written container and every widget
  as a tree of its own (`docs/results-embedded.md`, "The stack model per
  derived type"). Red under the one slope: a three-child column 4,496 B
  at depth 12 against 4,064, a sixteen-child one 7,464 B at 13 against
  4,368; R7's `assert_stack_budget!(R12, 4096)` compiled. The affine
  terms bound every series (288 + 24 B a child for a row or column, 288 +
  2 for the rest, 304 B a hand-written container, 240 B a leaf), so the
  stop did not fire and nothing was withdrawn: the in-tree asserts hold
  (`DeviceUi` 1,496 B at 2 KB; `L39` 14,072 B at 16 KB, refused at 8) and
  R12 is refused at 4 KB now. `Widget::STACK` is required; the derive
  emits it, every hand-written impl names its terms (a script added the
  line after each `DEPTH` and the multi-child ones were read by hand), and
  three widgets that measured over the leaf term declare their own.
  `stack_bytes(depth)` and the two per-level constants are gone for
  `tree_stack_bytes::<W>()` and `partial_tree_stack_bytes::<W>()` (an API
  break, D4). **Departures from the plan**: the plan's per-shape terms
  collapse to two per-child figures, because `stack`, `wrap`, `grid` and
  an enum grow at most 2 B a child; `fwq`'s sweep states live in `.bss`,
  since 219 nodes of state and style overflowed the stack below a 16-deep
  frame and read garbage; and the alloc-tier leaves were measured by a
  probe outside the tree, once, because the firmwares refuse an
  allocator, so the gate sweeps the leaf tier and the alloc figures are a
  record. Gate: twelve cold and four partial series, each named, each
  line held to its own tree's model and each fit to its model's slope.
  Plants (build, qemu): `stack-sibling-level-local` (64 B on a level with
  siblings only), and `stack-slope-under-measured` retargeted at the
  per-child term. Firmware +0 on all seven binaries; `fwq`'s own figures
  unmoved (cold 1,328 B, partial 2,384 / 2,264 / 2,384 B).

- **T98.25, R-m-widgets-text-2: two bisections a run.** `place_line`'s
  bidi arm finds a visual run's units as the slice between two
  `partition_point`s on the run's byte range, since the line's units are
  in rising byte order; its last unit is the slice's last. The gate is
  the crate's first unit-test module (`place_line_cost`), with the pinned
  face declared at the crate root: a `#[path]` inside an inline module
  resolves from a directory that does not exist. Visits per byte 519.85
  to 4,154.46 (ratio 7.99) at the base, 3.73 to 4.64 (1.25, bound 2)
  fixed; the 13 KB unwrapped line 17.26 to 1.30 ms, and the kill rule's
  two rows inside the spread (`docs/results-costs-m98c.md`). The unit
  module is not feature-gated, so it needs no crate-alone allowance
  (`scripts/test_crates.sh fulgurite-text`: 17 passed).

- **T98.29, R-m-agent-reload-macros-3: the outermost level names the
  selector.** `resolve_one` is now a wrapper over `resolve_step(ix,
  selector, nested)`: it prefixes ``in `{selector}`: `` once when the
  selector has a step, and a level below a `>` names only its own term.
  The plan said the recursion "carries the step index"; it carries a
  `nested` flag instead, since no message names a step by number. A bare
  selector's kind refusal is unchanged (it names its selector, 2.00×).
  Reply over request at one to three steps 3.00/4.00/5.00× to 2.00×
  (bound 2× + 512 B), `docs/results-costs-m98c.md`.

- **T98.28, R-m-gates-6: a stack buffer, and a sweep that found the
  menu bar.** `format_fixed` writes into a 64-byte `FixedText` through
  `core::fmt::Write`; `alloc_gate.rs`'s three `NumberInput` arms 40 / 40
  to 0 / 0. The siblings are `fulgurite-widgets/tests/step_allocs.rs`,
  over the catalogue: a member is a node the pass records consuming a
  step action (exhaustive over `ActionKind::ALL`) or a focusable node
  whose `keys.rs` row takes an arrow pair; 31 and 34 members, focused
  first. **Two things the plan did not name.** The catalogue's own row
  binds called `format!`, so the first run read every member at 3 / 3 an
  event (M29/T29.5's fixture shape); they write into a stack buffer now.
  And nine members change no pixel by design (a seek the catalogue's
  video answers with no `on_seek`, a single-line field's Up and Down, a
  read-only trigger's caret keys, a tree's Left and Right with no lit
  row, one link, one line): `QUIET` gives each its reason and holds it to
  zero changed frames, as T98.15's `Why::Quiet` does, and an entry no
  member meets is stale. Filed R-m-close-6 (the menu bar's open). Not
  firmware-linked.

- **T98.27, R-m-gpu-3: R7's figure was not a release build.** The
  search read 8.8 µs at σ 40 in the release arm, not 50.7; the fix still
  takes it to 0.64 µs and to once per blur value. The cache is the last
  four blur values by their bits, not per `(k, d)` as the plan wrote: the
  windows depend on the blur alone, and a key the caller already holds
  skips `blur_plan` too. The equivalence sweep is over the 467 distinct
  plans σ 0 to 200 by halves times the scales 1 to 3 reach, not the 1,203
  σ values, since equal plans answer alike.

- **T98.26, R-m-gpu-2: "live on screen" is a draw of the whole
  surface.** Each atlas entry keeps the last draw that used it, and only a
  draw that covers the surface is judged; a partial draw neither counts
  nor ends the quiet run, so a window that only ever draws partially
  keeps its atlas (memory kept, never a wrong frame). The smaller edge is
  judged at twice the texels drawn, for the shelves' slack. The path
  atlas's floor is `GLYPH_ATLAS`, not its 1² placeholder. The refill
  bound is per atlas (the page once plus once per shrink of its own
  atlas), which is tighter than the plan's.

- **T98.30 (Q5) is dropped, on a gate the plan did not name.** Its own
  kill rule did not fire: the layout kept, the keystroke is 4.36 to
  3.18 ms with the threshold free and unchanged with it pinned, and the
  paint arm inside its spread. But keeping the layout is exactly what
  M92/T92.100's fix for R-g-close-67 removed, and `tests/font_heap.rs`
  refuses it: 184,025,100 B kept after the area is gone, against 1 MiB.
  No decay rule passes that gate, which measures right after the drop.
  Whether a 62 KB area's 1.2 ms of mmap churn a keystroke is worth 209 B
  per byte of the largest document kept is a question for the owner
  (`docs/results-costs-m98c.md` T98.30); until then the cost stays
  recorded and nothing is built.
  **Ruled 2026-12-07 by the owner: option C**, the `TextArea` owns its
  layout's buffers, so they are reused between keystrokes and freed with
  the area, and `tests/font_heap.rs`'s 1 MiB bound stays as it is. Not
  the bound relaxed, not a size cap. It is queued for M100.

- **T98.31's gate is in the shell crate, not `caret_rect.rs`.** The
  stand-in's caret tests live in `fulgurite-shell/tests` beside
  M95/T95.19's (`input_stand_in_caret.rs`), on a no-face `Host`; the
  widgets crate's catalogue host has a face, so its clusters would never
  reach the stand-in branch. The sweep found the end's sibling in
  `offset_at`, the inverse map, which used the same byte-width end: fixed
  in the same commit, red on its own (a press past the run, byte 9 for 13).

- **T98.32: the application frame and the note come after the hint.**
  Q12 ordered the title, the location, the marker and the hint; the two
  lines it did not name (`in your code: …` and a hook's note) give way
  first, since the location they qualify is already on screen.

- **T98.33 is one commit for its two findings.** R-m-shell-3 (a NaN clip
  edge) and R-m-gpu-4 (non-finite commands past strokes and lines) are Q11's
  one rule with one mechanism in core (`raster::finite_clip`,
  `Cmd::is_finite`/`refused`), which all three rasters call; split, each
  half's gate would have been red on the other's cases.
- **T98.33's odd values found R-m-close-7** (Q9: the second of M98c and
  M98d's five). At -40 and 1e9 the backends were held to each other, and
  three cases at 1e9 disagreed; the GPU's fix then showed the canvas and
  a band wrong in the same place, agreeing with each other, so the gate
  for it holds each raster to itself (an edge at 1e9 against one at
  4,000), not to another. `raster::near` clamps an edge reaching more than
  1,024 px past what the shape inks; two pixels broke "a frame does not
  depend on the band" by one level on 14 px, because a band's bounds are
  its own rows.
- **The odd-value sweep leaves out a text size and a glass blur of 1e9**,
  where both backends do work in proportion (a glyph rasterised whole, a
  blur kernel) and the run did not finish in minutes. It is a cost, not a
  disagreement, and is recorded here rather than filed. *(Corrected by M100/T100.22, R-o-gpu-1: the canvas's blur is a
  running sum whose work the blur does not move; what did not finish was
  the GPU's window search, run to the blur's widest window. The search
  and the windows are bounded by the surface and the capture now, and the
  blur case is back in the sweep.)*

- **T98.34's siblings are R-m-close-8** (Q9: the third of M98c and
  M98d's five): the live `.lss` error and the two font lines, each shown
  red (0 of 3 lines reached a recording hook). The font lines needed the
  hook carried to where a window resolves a source: `fonts::lend_with`,
  `fonts::fonts_for` and `FontStack::shared` take `say`, and
  `BackendTarget` gained `diagnostic` for the two backends. A direct
  `FontStack::system` call no longer says that `FULGURITE_FONT` names no
  face; `FontStack::shared` does, through the hook. The shadow oracle's
  abort line keeps stderr, with a `// stderr:` reason: the process aborts
  on the next line.
- **T98.34's tray step clears no session bus.** The plan named a `just
  ci` step run with `DBUS_SESSION_BUS_ADDRESS` cleared and an allowance in
  `zero-tests-alone.allow`. The test is a unit test of `tray::started`,
  handed a failed spawn, so no bus is reached either way; and it is in
  the crate's lib binary, which lists tests alone, so no allowance
  applies. The step is a `tests_ran.sh --passed 1` line in `dev-shape`,
  beside the tray's clippy and doc lines, with K82d's pin under `gpu`. The
  live leg (a real `resumed` with no bus) is not built: the unit test and
  the scan hold the routing, and the hook test's child has no display.

## Appendix — every finding, its task and its status

<!-- ledger:start -->
| finding | severity | task | status | note |
|---|---|---|---|---|
| R-m-core-frame-1 | S2 | T98.1 | fixed | `677c94d3`: every walk from inside an open modal ends at its root; T98.0 trap Key 174, Focus 132, the pointer, text and value rows to 0 |
| R-m-core-frame-2 | S2 | T98.1 | fixed | `9a5da940`: `dismiss_outside` closes only what is above the topmost hit; trap PointerDown 4, PointerUp 2 to 0 |
| R-m-core-frame-3 | S3 | T98.10 | fixed | `eb1a8aca`: the index holds every dispatch call to listed shapes of use; `check_dispatch_marks.sh` retired |
| R-m-core-style-lss-1 | S3 | T98.8 | fixed | `428d7b65`: the parsed index holds every `arena_mut` owner to the empty-and-filled sweep, which is the rule now; `check_arena_mut.sh` retired |
| R-m-core-style-lss-2 | S3 | T98.11 | fixed | `52f5570a`: setters from every `impl Patch` by signature, declarations from `lower.rs`'s consts; `check_lss_setters.sh` retired |
| R-m-core-style-lss-3 | S3 | T98.18 | fixed | `866b4ba0`: every `STATES` row and both schemes compared; the swapped arms red at rule 87 and block 3; an unknown state a load error, not a panic |
| R-m-widgets-text-1 | S2 | T98.6 | fixed | `771e2308`: one predicate, `ends_line`; measurers off it 2 to 0 of 4 (63,488 scalars each), filter column 40 to 0, ellipsis 6 to 0 |
| R-m-widgets-text-2 | S3 | T98.25 | fixed | `0d3fbb37`: two bisections a run; visits per byte ratio 7.99 to 1.25 (bound 2), 13 KB unwrapped 17.26 to 1.30 ms, the kill rule's rows inside the spread |
| R-m-widgets-text-3 | S3 | T98.20 | fixed | `2482564e`: Q7 (a), Shift with the arrows, Home and End selects; the reach Key cell asks who took the key, exemption row gone |
| R-m-widgets-text-4 | S3 | T98.12 | fixed | `c98407ea`: the caller scan is the index's (4 callers, R7's four spellings red); the pixel sweep over 8 Ctrl+A members, ink past the tint 1 px clean against 4 to 13 with `&[]` (bound 2) |
| R-m-widgets-text-5 | S4 | T98.31 | fixed | `58738fa4`: the end is a column in `x_of` and its inverse `offset_at`; a 6-character, 13-byte run's end x 104 to 48, a press past it byte 9 to 13 |
| R-m-widgets-other-1 | S3 | T98.3 | fixed | `f3ac38fb`: the captured release is judged against the ×'s band, both axes and bounds; matrix drag off x PointerUp 6 to 0 (the video track's 4 by design) |
| R-m-widgets-other-2 | S3 | T98.2 | fixed | `fc81ca0d`: `Collapse` takes `cx.target == cx.node`; matrix bubble x Collapse 2 to 0, the column red on a guardless `SplitPane` |
| R-m-widgets-other-3 | S3 | T98.36 | fixed | `d0efb649`: Q13, `same_fold` for the filter and type-ahead; filter cases 3 of 8 wrong to 0, the index's fold sites without a reason 3 to 0 |
| R-m-widgets-other-4 | S3 | T98.19 | fixed | `b3d150be`: nine kinds gain `set_label`, owners name their parts; the role column (all 182 roles matched) 19 unnamed to 0 |
| R-m-widgets-other-5 | S4 | T98.21 | fixed | `2376cc96`: `Toast::hit` frames `local` at the ×; the matrix's hit column, 570 to 0 |
| R-m-shell-1 | S2 | T98.4 | fixed | `e55dd0f0`: `cursor` guarded, `resize`/`set_scale` guarded for their widget half; the sweep's escaped entries 3 to 0 of 47; panic-app site 13 live, both strategies |
| R-m-shell-2 | S4 | T98.32 | fixed | `69f363b3`: Q12's order, each line whole or left out; 400x160 and 140 the marker 0 to 1, lines past the edge at 120 and 40 1 and 3 to 0 |
| R-m-shell-3 | S4 | T98.33 | fixed | `8d011bbd`: Q11, `raster::finite_clip` on every push and in the builder; every PushClip edge 43,200 px to 0 on the canvas and the GPU, 19,200 to 0 on a band |
| R-m-platform-1 | S3 | T98.5 | fixed | `49e54ea2`: the reset is a struct update from the default; presses after R 1 to 2 (Enter, Space), surviving fields 5 to 0. `fe6af2e6`: a focus loss forgets held keys (Wayland), a unit showing, presses 1 to 2 |
| R-m-platform-3 | S4 | T98.34 | fixed | `947ec587`: shown red (the tray's start, 0 of 1 lines on a recording hook); the tray, surface and K82d lines through the hook (`BackendTarget::diagnostic`); `diagnostic_lines.rs` in `just scans`, five plants |
| R-m-platform-4 | S3 | T98.15 | fixed | `fd7ce1a2`: the index finds takes by declared type (16 in the frame crates, all put back or reasoned); R7's three red by name; `acd2e34d` an alloc arm per event kind and host entry |
| R-m-platform-5 | S4 | T98.5 | fixed | `f77d6540`: shown red by a unit test over `suspend_slots`; the slot's `Shown` replaced whole, kept mirrors 2 to 0 |
| R-m-gpu-1 | S3 | T98.16 | fixed | `8bf3db21`: stores found by declared type (R7's five planted, the script at 14 of 14, rc 0; the index names each); `edf20ad3` the churn feeds glass, gradients, shaders and resizes (a glass-fed store 0.970x, ok, then 2.710x, red) |
| R-m-gpu-2 | S3 | T98.26 | fixed | `df660a6a`: 120 quiet whole-surface draws give the peak back; 2048²/4096² to 1024²/1024², one refill |
| R-m-gpu-3 | S3 | T98.27 | fixed | `700767c5`: the search linear (8,825 to 641 ns at σ 40) and kept per blur, 2 searches over 30 frames |
| R-m-gpu-4 | S4 | T98.33 | fixed | `8d011bbd`: Q11, `Cmd::refused` on all three rasters; 189 cases x 2 backends 97 inked to 0, a band's 120 cases 17 to 0 |
| R-m-gpu-5 | S4 | T98.35 | fixed | `a63dc94d`: Q10 (a), `None` damage the surface, the page cleared inside it; (70, 70) white to red and blue to white |
| R-m-agent-reload-macros-1 | S3 | T98.22 | fixed | `43ca6db5`: `refuse_misplaced` in every derive; the attribute matrix's misplaced cell, 22 cases read from the derives |
| R-m-agent-reload-macros-2 | S3 | T98.23 | fixed | `293e00ac`: the derive keeps the field's `Ident`; a raw pass case per derive, and every `Ident::new` from a string gives its reason |
| R-m-agent-reload-macros-3 | S4 | T98.29 | fixed | `c35e6678`: the outermost level names the selector once; reply over request at one to three steps 3.00/4.00/5.00x to 2.00x (bound 2x + 512 B) |
| R-m-gates-1 | S3 | T98.17 | fixed | `eb8f6ac9`: the sweep presses at five points (thumbs included) and presses again inside the receiver; grid cancel arm dropped 0 to 2 failures |
| R-m-gates-2 | S3 | T98.8 | fixed | `63b946b3`: the parsed index holds every `impl Node` to a catalogue row; the line scan's three missed spellings red by name |
| R-m-gates-3 | S3 | T98.13 | fixed | `7791bddd`: the index finds a release receiver by what it is handed and a release by its name; the script's 22 sites, R7's tuple, `Option` and `matches!` red |
| R-m-gates-4 | S3 | T98.14 | fixed | `23cf76e2`: the index judges a sink method by its declared receiver (29 reads in 10 functions, each known); R7's three red, an untyped local red in the trap pass |
| R-m-gates-5 | S3 | T98.15 | fixed | `f738fbaf`: a put-back must assign the binding the take produced (the fresh-`Vec` plant, green under `fd7ce1a2`, red); `acd2e34d` the arms |
| R-m-gates-6 | S3 | T98.28 | fixed | `def3587e`: a stack buffer, the three arms 40/40 to 0/0; `fc1e73dc` the catalogue sweep, 65 members at 0/0 |
| R-m-gates-7 | S3 | T98.9 | fixed | `4ef041e5`: containers found from the program (catalogue) and the index (core, slots); `check_wrappers.sh` retired; Toast and `Option` gained their cases |
| R-m-gates-8 | S3 | T98.16 | fixed | `ba7318ac`: every `Vec` is a store (`RunStore.placed` unbounded stayed green under `8bf3db21`'s rule, red now) |
| R-m-embedded-docs-goals-1 | S2 | T98.24 | fixed | `fd3aaeca`: `Widget::STACK` prices each level by its shape and child count over its largest child (Q1); R12 is refused at 4 KB and the claim stands |
| R-m-embedded-docs-goals-2 | S3 | T98.24 | fixed | `fd3aaeca`: `just stack` sweeps twelve cold and four partial series by shape, each judged against its own trees' model |
| R-m-critic-1 | S2 | T98.1 | fixed | shown red by T98.0's matrix, fixed in `663f6103`: a context request ends at the modal's root; ContextRequest 24, Touch 24, Key 54, ContextMenu 44 to 0 |
| R-m-critic-2 | S3 | T98.0 | fixed | shown red (a planted `Event` variant left the matrix green), fixed in `248dfedc`: rows are core's kinds (Q6) |
| R-m-close-1 | S3 | T98.1 | fixed | `2f2c7b5a`: `reveal` stops at the modal's root; trap Key 36, Default 6 to 0 |
| R-m-close-2 | S4 | T98.3 | fixed | `d53261b1`: the ×'s box is the band `hit` answers; drag off 2 to 0 |
| R-m-close-3 | S3 | T98.4 | fixed | `cced5a73`: `copy` guarded, the key spent on the screen; the sweep's copy and Ctrl+C over a panicking selection, failed false to true |
| R-m-close-4 | S3 | T98.6 | fixed | `15f90d3b`: `edit::line_breaks` on `set_str` and `insert`; a `TextInput` set to `"a\nb"` 2 lines to 1, a `TextArea`'s Home on a set U+2028 at 0 to the second line's start |
| R-m-close-5 | S4 | T98.6 | fixed | `31efe68b`: `rich::source_lines` splits at `\n`, `\r\n` and a lone `\r`; `"# Title\rbody"`'s body out of the heading |
| R-m-close-6 | S4 | T98.28 | fixed | `fc1e73dc`: the labels written into the strings the list kept; Collapse/Expand 20/20 to 0/0 |
| R-m-close-7 | S4 | T98.33 | fixed | `3368f581`: `raster::near` on every raster; far-edge cases 15/8/8 of 20 (GPU, canvas, band) to 0, odd values 3 apart to 0 |
| R-m-close-8 | S4 | T98.34 | fixed | `947ec587`: 0 of 3 lines to 3 of 3 (`tests/window_diagnostics.rs`); `FontStack::shared`, `lend_with`, `fonts_for` take the hook |
<!-- ledger:end -->
