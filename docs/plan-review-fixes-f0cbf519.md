# M98 — fixing the review at `f0cbf519`

> **Written 2026-12-06.** The review is `docs/results-review-f0cbf519.md`
> ("R7"): 43 findings, no S0 or S1, 6 S2, 28 S3, 9 S4. This plan fixes all
> of them in four groups, each closing on its own `just ci-verify`. **R7's
> Q1–Q5 and this plan's Q6–Q12 are OPEN, awaiting the owner (§4).** Nothing
> is built. The adversarial review of this plan is pending (§6).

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
  own doc commit): every file and line a task cites below was read at that
  commit. Where R7's citation or claim does not match the code, the task
  says so (T98.0, T98.4, T98.33).
- **Groups (§3):** M98a routing, guards, resets and line breaks; M98b gates
  that cannot be spelled around, and the stack model, beside M98a; M98c
  costs, each with a kill rule; M98d the S4 tail, with M98c.
- **Base: `f0cbf519`**, the review's commit. AGENT.md's M98 entry names it
  as `**Base: `f0cbf519`**`, which is what `scripts/check_default_crates.sh`
  (K2) reads when `main` contains the commit under test.

## 1. The protocol every task follows

M97's §1, unchanged: red first, one finding per commit, both directions in
one session, no wall-clock or idle-machine dependence, docs current in the
same commit, two placement controls for any instruction-count kill rule, a
sibling sweep that is an assertion and not a list, a family gate that is
behavioural where it can be, and each cell of a matrix shown red on its
own. R7 adds five rules, and M97's building adds five lessons.

**R7's rules.**

1. **An enumeration is mechanical, or it is not an enumeration.** A gate's
   members come from the program (the catalogue's nodes, a heap, a frame),
   from the compiler (an exhaustive `match` or a full trait `impl` written
   where `#[non_exhaustive]` does not apply, so a new member does not
   compile until it is decided), or from a parser over the source (T98.7's
   index, Q2). Never from a hand list and never from a text regex. Data
   that must stay by hand (an exemption, a reason) is checked by behaviour:
   a reason that claims a behaviour is a test of that behaviour (the
   `selectable` exemption claimed a keyboard path that does not exist,
   R-m-widgets-text-3).
2. **Allow the shapes that are right; refuse everything else.** A scan
   that lists the shapes of misuse (`let _ =`, `_ =`, `- 1`, `drain(..)`)
   is beaten by the next shape. A scan that lists the shapes of correct
   use (the answer is a branch condition, a binding that is read, a return
   value) refuses a new shape by default.
3. **Each remaining scan's plants are R7's planted-mutation set for it**,
   in addition to M97's: the spellings in R7 §3 A's table, each planted
   into a real file in the selftest copy, red by name. A scan that cannot
   be made spelling-independent has its claim withdrawn (its header and
   every doc that cites it narrowed to what it holds) and is paired with a
   behavioural gate, or deleted. **It is never widened by one more
   spelling.**
4. **A gate's input spans the domain its claim quantifies over.** "The
   largest slope, whatever the shape" is swept over several shapes; "every
   receiver ignores a cancel" presses again after it. The gate prints the
   domain it covered (the shapes, the variants, the kinds) beside its
   count, and the task asks what the fixture contains, not only whether
   its assertion can fail (M29/T29.0's lesson, again at M97/T97.0's
   `Marked x ActDefault`).
5. **A kill rule on instruction counts or the CPU clock is judged against
   the larger of the base's spread and a placement control's spread**
   (Q4, if decided so; M95 set the controls, M97/T97.26 showed why). A
   placement control moves what it controls for: an inert change that the
   linker drops is not one.

**M97's lessons, binding here.**

6. **A plant that rebuilds old code covers its hand-written variants**
   (R-k-close-13). Where one member writes by hand what others get from a
   derive or a macro, the plant gates the hand-written one too, or it fails
   for a reason other than the one it names.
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
   before it calls itself done.
10. **An arm's earlier rows are setup for its later rows** (M97/T97.27):
    the allocator's state is not reset between them, so a kill-rule row
    runs first on its own host, or says what ran before it. A warm-up is
    longer than any store's cap (M97/T97.12).

A member a gate finds that is not already a finding is filed as
`R-m-close-<n>` in R7's §7, with a ledger row here, under Q9's cap.

**Every task that changes core or derive-emitted code** runs `just
firmware-delta <parent>` (K4: 550 B per task on `firmware_interactive`, on
the `size` profile) and `just stack`, and prints both in its commit body.

## 2. The tasks

### M98a — routing, guards, resets and line breaks (first)

**T98.0 — the matrix enumerates `Event` and `Action`: R-m-critic-2
(Q6).** Unverified and read only: **shown red first, or
`not-reproduced`.**

- **Red.** In a scratch copy, add a variant to `fulgurite::event::Event`
  and one to `Action`: `every_cell_is_decided`
  (`crates/fulgurite-widgets/tests/event_matrix.rs:558`) stays green,
  because it walks the test's own `enum V` (`:297`) and `VARIANTS` (`:317`,
  17 hand-listed). Printed beside it: the variants of `Event` (21, at
  `crates/fulgurite/src/event.rs:265`) and `Action` (9, `:551`) that have
  no row: `Touch`, `ContextRequest`, `PointerCancel`, `PointerLeft`,
  `Hover`, `Focus`, `Leave`, `ScrollEnd`, `Linger`, `Reveal`, `Modifiers`,
  `Visibility`, `Menu`, `Theme`; `Increment`, `Decrement`, `SetValue`,
  `Expand`, `Collapse`, `ContextMenu`, `ScrollPage`.
- **R7's fix shape cannot be built where it says.** "An exhaustive `match`
  from `Event` and `Action` onto `V`, with no wildcard arm" does not
  compile in `fulgurite-widgets`: both enums are `#[non_exhaustive]`
  (`event.rs:264`, `:550`, since M92/T92.23), and outside the defining
  crate a match on one must have a wildcard arm, which is exactly what lets
  a new variant through. Rust 1.94 has no stable lint for omitted patterns.
- **Fix (Q6).** Core gains a kind enum for each (call them EventKind and
  ActionKind), exhaustive and not `#[non_exhaustive]`, with
  `Event::kind()` and `Action::kind()` written as exhaustive matches inside
  core, where `#[non_exhaustive]` does not apply, and an `ALL` array held
  to the enum by a const assertion over each kind's index. A variant added
  to `Event` then fails core's `kind()`, its kind fails the matrix's
  `match` (no wildcard), and the cell table is decided before anything
  builds. The matrix maps every kind to a judged row or `Na` with a reason.
  The trap keys (`event_matrix.rs:974–989`) gain `Key::Menu` and
  `Escape`. The trap fixtures gain the three shapes R7's members need: a
  modal whose panel holds one control beside a page with a singly
  focusable sibling (R-m-core-frame-1), a non-passive popup open inside the
  modal (R-m-core-frame-2), and an outer `ContextMenu` around the page
  (R-m-critic-1). Their failures are `KNOWN` entries until T98.1, which is
  T98.1's red showing.
- **Gate.** The matrix itself; in the selftest copy a plant adds a variant
  to `Event` and must fail to compile core by name (`kind()`'s match), and
  a plant adds a kind without its matrix row and must fail to compile the
  matrix by name. Both directions in one session: the plants red, the tree
  green.
- **Docs.** The matrix's module doc ("a variant added to the enums below")
  says where the enumeration comes from; `event.rs`'s rustdoc for the kinds
  says why they exist (a test outside core cannot match a
  non-exhaustive enum exhaustively).
- **Checks.** `just firmware-delta` (the kinds are unused by every
  firmware, expected +0) and `just stack`.
- **Stop (Q9).** Each new row may file members. Past Q9's cap, M98a closes
  on what it found and the rest is re-planned as M98a′.

**T98.1 — one trap for every routing path: R-m-core-frame-1,
R-m-core-frame-2, R-m-critic-1 (Q3).**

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
- **Fix.** One routine in `pass.rs` answers "is node `n` outside the span
  of the topmost non-passive modal" ([`top_active`] plus `is_modal`, what
  the Action arm at `pass.rs:654–662` computes inline), and every routing
  path asks it:
  - the arrow group walk's wrapper climb (`pass.rs:1431–1444`) stops at
    the modal's span root instead of climbing past the `Veil`;
  - `request_context` (`pass.rs:845`) stops its bubble at the span root.
    It is handed no overlay list today; its four callers (`secondary` at
    `:773`, `request_context_at` at `:894`, the Action arm at `:1255`, the
    Menu key at `:1693`) pass what it needs. Context menus inside the
    dialog still open (Q3);
  - `dismiss_outside` (`pass.rs:694`) dismisses the overlays stacked above
    the topmost one the press hit, instead of returning as soon as any
    overlay is hit (a `Veil` hits its whole box, `veil.rs:370–383`);
  - the Action arm calls the routine instead of computing it.
- **Siblings.** The paths are enumerated by behaviour: T98.0's trap column
  judges every event kind, `ContextRequest`, `Touch` (a long press reaches
  `request_context_at` from `driver.rs:742`) and the `Menu` key included.
  A path that routes without the routine is red there, not found by
  reading.
- **Gate.** The trap column, its three new fixtures, and a plant that
  removes the routine's call from one path at a time (four plants), each
  red by name in the cell that path serves.
- **Docs.** `pass.rs`'s rustdoc on the routine and on each caller;
  `docs/00-handoff-static-tree.md`'s modal-trap section if it names the
  paths.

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
- **Gate.** That column, red on `Collapsible` today and on a plant that
  drops `SplitPane`'s target guard.

**T98.3 — a release is judged where it lands: R-m-widgets-other-1.**

- **Red.** Press a closable `Toast`'s ×, move 150 px down, release: the
  toast hides; the same with a cancel does not (`toast-close ...
  release != cancel`,
  `target/review-probes/r7-widgets-other/probe/tests/mat.rs`).
- **Fix.** The captured `PointerUp` arm (`surface.rs:1051–1053`) tests the
  release against the ×'s box as `place` put it (x and y, both bounds), not
  `x >= close_x` alone.
- **Siblings.** A matrix column, "drag off": every catalogue node pressed
  at its middle and 6 px from its right edge, moved outside both the
  pressed node and the node under the release point, then released or
  cancelled; a release that differs from a cancel fails, except the kinds
  that act on release by design, each with its reason (the pickers' pad,
  R7's two others).
- **Gate.** That column; a plant that drops the y bound alone is red on
  the toast.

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
- **Fix.** `Local::cursor` (`session.rs:1230`) goes through `caught`
  (`session.rs:915`) with the default arrow as its fallback. `set_scale`
  and `resize` (`:1133`, `:1156`) go through `guarded`: both reach
  `Host::remedia` (`lib.rs:1561`), which runs widget state queries, the
  cascade and the sheet lint.
- **Siblings, enumerated by the compiler.** A test-side wrapper implements
  `Session` for a session holding a hostile widget (every `Node` hook the
  host can reach outside a guarded frame panics when armed). Every
  `Session` method is required (checked: the trait at `session.rs:215` has
  no provided method), so the wrapper does not compile until a new method
  is decided; each forwards under `catch_unwind` and asserts nothing
  escaped and `failed()` is set where the method reached widget code. The
  hostile widget's hooks are checked against `Node`'s methods by T98.7's
  index once it lands.
- **Gate.** That test; a live site in `fixtures/panic-app` (SITE 13, a
  widget whose `cursor_at` panics when armed) driven by
  `scripts/panic_drive.py`, red today as a dead window. The leg checks the
  pid it drove and keeps the child's stderr (rule 7).
- **Docs.** `session.rs`'s rustdoc for each entry that is now guarded;
  `docs/plan-panic-recovery.md`'s "one guarded entry" claim if it lists
  entries.

**T98.5 — the panic reset and the window's reset name every field:
R-m-platform-1, R-m-platform-5.** R-m-platform-5 is read only: **shown red
first, or `not-reproduced`.**

- **Red.** R-m-platform-1: `target/review-probes/r7-platform/heldkey`
  committed in `tests/panic_queue.rs`: an Enter-activated handler panics,
  retry, a fresh whole press counts 1, want 2 (Space the same).
  R-m-platform-5: a unit test in the window crate that suspends a slot
  whose `cursor_shown` is `Text` and reopens it reads `Text`, want
  `Default` (`lib.rs:3132–3145` and `open_window` at `:3243` leave
  `windows.rs:121` alone).
- **Fix.** `Host::recover_from_panic` (`lib.rs:1072–1094`) resets
  `InputState` by struct update from `Default`, naming only what it keeps
  (focus, the modifiers, focus visibility), so `held` (`pass.rs:1270–1275`)
  and any field added later are reset by default. The window keeps the
  per-window values that mirror the platform window (`cursor_shown`,
  `title_shown` at `windows.rs:124`, and whatever else
  `open_window` sets once) in one value, replaced whole when a window is
  dropped. On `Focused(false)` the window tells the host to forget held
  keys: winit's Wayland back end sends no release on focus loss.
- **Siblings, enumerated by behaviour.** A test drives a host into a state
  where every `InputState` field differs from its default (a held key, a
  hover, a capture, a press latch), panics, recovers, and compares the
  `Debug` text of the result with the default plus the kept fields:
  `Debug` names every field, so a new field nobody reset is red without a
  list. The window value is held the same way.
- **Gate.** Those tests. The Wayland trigger is shown by a unit test of the
  window's focus-loss path; driving it on a compositor needs injected keys
  under weston, which no script has, so that half closes as a unit showing
  and says so in the ledger.
- **Docs.** `recover_from_panic`'s rustdoc (it lists what it releases);
  `docs/plan-panic-recovery.md` §2.2 if it lists fields.

**T98.6 — every line break a measurer makes is one the filters know:
R-m-widgets-text-1.**

- **Red.** `target/review-probes/r7-widgets-text/fuzz/src/bin/ls.rs` and
  `ell.rs` as committed cases: a single-line `TextInput` keeps
  `"hello\u{2028}world\u{2029}X"` (one-line box, caret at line 3's x on
  line 0); an `Ellipsis` `Label` holding U+2028, U+2029 or a lone `\r`
  lays out on two lines, uncut.
- **Fix.** One predicate, in core, for "this character ends a line", equal
  to the Shaper's `line_separator` (`crates/fulgurite-text/src/lib.rs:276`:
  LF, CR, VT, FF, NEL, U+2028, U+2029), which the Shaper then calls. Its
  users: `edit::printable` (`edit.rs:117`) drops them from single-line text
  and normalises them to `'\n'` in multi-line text (CRLF stays one break);
  `TextInput`'s `Event::Text` arm (`input.rs:1168`); `fit::cut`
  (`fit.rs:53`) ends the visible line at the first of them, not only at
  `'\n'`; and `TextArea`'s logical-line helpers.
- **Siblings, enumerated by behaviour (rule 1).** The predicate is not a
  list someone keeps: a test shapes `a{c}b` for every scalar value in the
  Basic Multilingual Plane and the assigned line-break characters beyond
  it, under both measurers (Basic and Complex, the pinned face), and
  requires the set that breaks a line to equal the predicate's. The
  matrix's filter column then judges "no character the predicate names
  reaches a single-line value", iterating that set instead of
  `is_control`.
- **Gate.** That sweep, red on a plant that drops U+2029 from the predicate
  (and on today's code, where the filter's set is `is_control`); the
  filter column; the `Ellipsis` cases.
- **Checks.** `fit::cut` is in the leaf firmware (its own comment), so
  `just firmware-delta` and `check_text.sh` judge it.
- **Docs.** `printable`'s and `cut`'s rustdoc; `docs/results-embedded.md`
  only if a headline moves.

### M98b — gates that cannot be spelled around (beside M98a)

Each scan R7 planted is replaced by a parser-fed enumeration feeding a
behavioural gate, or narrowed and paired (rule 3). **T98.7 lands first in
this group**; T98.8–T98.16 read its index.

**T98.7 — one source index, parsed (Q2).** Closes nothing alone; every
scan task in this group stands on it.

- **What.** A dev-only crate in the workspace (`publish = false`, no
  library a shipping crate links) on `syn` with `full` and `visit`, with
  one test binary per scan and a small library producing the index: every
  `.rs` under `crates/*/src` (recursively, independent of the module tree),
  and `examples/` and `fixtures/` where a scan reads them; every `impl` by
  its trait's last path segment however it is qualified or wrapped across
  lines; `use` renames (`use crate::caret::spans as tint`); every call site
  by function or method name, method and UFCS alike; every macro
  invocation's tokens, so an identifier inside `matches!` is seen; every
  struct field with its type, aliases resolved within the workspace.
- **Self-test.** The index is held to R7 §3 A's whole planted-mutation set
  (each a fixture file under the crate's tests): a qualified
  `fulgurite::widget::Node for`, a rustfmt-wrapped impl header, a
  submodule, an alias, a UFCS call, a `type` alias, a `hashbrown` path, a
  pattern inside a tuple, an `Option` and a `matches!`. Each must be found.
- **Cost.** The macros crate already depends on `syn` with `full`; a
  workspace member asking for `visit` unifies it into every workspace build
  of the derives. K2 (`include_lss!`'s and the derives' compile time) is
  measured before and after; if it moves past its bound the crate leaves
  the workspace with its own lockfile, as `benches-competitive` does.
- **If Q2 is no.** T98.8–T98.16 each withdraw their scan's claim (header,
  `just static`'s comment, every doc that cites it) and keep or add only
  the behavioural gate named in the task.
- **Plants.** `scripts/check_static_plants.sh` holds every new check to a
  plant; each scan task below names its own.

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
- **Fix.** `every_node_impl_has_a_row` and `owners_in_source` read the
  index. `check_arena_mut.sh` is retired (M97 Q9: kept only where it holds
  a site behaviour cannot reach): with the owners found by the parser,
  every owner is in `arena_owners.rs`'s empty-and-filled sweep, which is
  the behaviour. Its plants move to the sweep, rewritten into real owners.
- **Gate.** Four selftest plants (qualified, wrapped, submodule, and the
  `.first_mut()` / `Option::None` owner), each red by name in the test that
  reads the index; the tree green.

**T98.9 — every container, laid out however it is called: R-m-gates-7.**

- **Red.** `Frame2<W>` laying out its child by UFCS
  (`Node::layout(&mut self.inner, ..)`) and `Frame3<W>` by `.layout (`
  leave `check_wrappers.sh` at "containers 31" (`:45`'s `lays`).
- **Fix.** A container is a `Node` impl (from the index) whose body calls
  `layout` on anything but itself or `cx`, by method or by path. Every
  core container the index finds is in `wrapper_contract.rs` and in the
  matrix's core page, and the matrix's hand-held `Core` list becomes the
  index's answer.
- **Gate.** The two plants red by name; a third plant, a core container
  with no case, red too.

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
  `let` binding with a name not starting `_` that is read later; or a
  function's return value. Anything else is refused unless the scan's allow table names
  the function with its reason. The scan's header lists the allowed shapes
  instead of the discarded ones.
- **Gate.** R7's three plants and M97's five, red by name; the tree green.

**T98.11 — every `Patch` setter has a `.lss` spelling:
R-m-core-style-lss-2.**

- **Red.** A `pub const fn letter_spacing(mut self ..)` in a later `impl
  Patch` block and a non-const `pub fn word_gap(mut self ..)` leave
  `check_lss_setters.sh` at "49 setters ... []" (`:33`, which reads the
  first of the three `impl Patch {` blocks in `style.rs`, at `:3438`,
  `:4131`, `:4235`).
- **Fix.** The setters come from the index: every method in any `impl
  Patch` block that takes `self` by value (with or without `mut`, `const`
  or not) and returns `Self` or `Patch`.
- **Gate.** Three plants (later block, non-const, `self` rebound), red by
  name.

**T98.12 — every text widget tints its last line, by behaviour:
R-m-widgets-text-4.**

- **Red.** `use crate::caret::spans as tint; tint(cl, sel, &[], 0, f)` in a
  new file passes `every_caller_of_caret_spans_has_a_case`
  (`crates/fulgurite-shell/tests/selection_line_ends.rs:196–231`):
  `planted.rs found: False`.
- **Fix.** The behaviour R7 names: every catalogue node that paints text
  and accepts a selection is painted with a mid-word wrap and select-all
  at widths 40 and 90, and every painted line's last glyph is tinted. The
  caller scan reads the index (callers through renames, any directory)
  and is kept only for callers outside the catalogue.
- **Gate.** The sweep, red on a plant that passes `&[]` for the ends in
  `Selectable`; the caller scan red on R7's four spellings (alias, bare
  import, subdirectory, const empty slice).

**T98.13 — a release receiver handles its cancel, found by its tokens:
R-m-gates-3.**

- **Red.** A `Plant` whose `feed` matches `(Some(Event::PointerUp { x, y,
  button: _ }), true) =>` and whose `on_event` reads `matches!(ev,
  Event::PointerUp { .. })` with no cancel: `check_pointer_cancel.sh`
  reads 21 sites and exits 0 (`:44`'s `release`).
- **Fix.** A function is a release receiver when its tokens, macro bodies
  included, name `PointerUp` (through `use` renames); it must name
  `PointerCancel` too, or say why. Spelling-independent: it reads the
  identifier, not the pattern around it.
- **Gate.** R7's three plants (tuple, `Option`, `matches!`) and M97's
  `if let` and `let .. else`, red by name.

**T98.14 — every reader of an overlay sink is a known caller:
R-m-gates-4.**

- **Red.** `sink.entry(sink.len() - 1)`, `ov.entry(ov.len() - 1usize)` and
  `(0..ov.len()).map(|k| ov.entry(k)).last()` leave
  `check_overlay_top.sh` at "last-entry reads 1" (`:42`'s receiver and
  minus-one patterns).
- **Fix (rule 2).** Enumerate callers, not shapes of misuse: every call of
  an `OverlaySink` method (by method name, method or UFCS, any receiver)
  is in [`top_active`], or in a function listed with its case in
  `tests/overlay_passive_tip.rs`, or in Escape's rule. A new function that
  reads the sink is refused until it has a case.
- **Gate.** R7's three plants and M97's six, red by name.

**T98.15 — the frame path frees nothing, by type and by arm:
R-m-gates-5, R-m-platform-4.**

- **Red.** `mem::swap(pending, &mut Vec::new())`, `.take()` on an
  `Option<Vec<_>>` field and `drain(0..).collect()` leave
  `check_frame_take.sh` at "33 takes" (`:46`'s spellings,
  `target/review-probes/r7-platform/frametake`); a take put back as
  `self.pending = Vec::new()` counts as "put back" (`:91`).
- **Fix.** Two halves, because a parser cannot see what `swap` or `take`
  do to capacity (Q2's own limit). The scan reads field types from the
  index: any expression in a frame crate that passes a buffer field
  (`Vec`, VecDeque, `String`, or an `Option` of one) by `&mut` to any
  function, or calls a method on one that answers an owned collection, is
  a take; a put-back must assign the binding the take produced, not a
  fresh value. The behaviour: `alloc_gate.rs` gains an arm per event kind
  (T98.0's enumeration) and per `Host` entry the window calls, each at 0
  allocations and 0 frees in steady state.
- **Gate.** R7's four plants and M97's five, red by name in the scan; one
  arm per new kind red on a take-and-free planted on its own path.
- **Depends on** T98.0 for the arms.

**T98.16 — every store a renderer keeps, by type: R-m-gpu-1,
R-m-gates-8.**

- **Red.** VecDeque<Vec<u8>>, a field typed through `type Kept =
  HashMap<..>`, `hashbrown::HashMap<..>`, a `String` field and a
  `Vec<PlantRun>` leave `check_cache_bounds.sh` at "14 maps"
  (`:31`'s `KIND`), and it reads only `heads` of `RunStore`'s four growing
  stores (`glyphs.rs:258–261`).
- **Fix.** A store is a field whose resolved type (aliases followed, any
  path) is a collection, a `String`, or a `Vec` of a struct that owns
  one, transitively, from the index. `RunStore`'s `runs`, `texts` and
  `placed` get their `bound:` lines (bounded today by the byte budget,
  R7). The churn gates (`crates/fulgurite-shell/tests/churn.rs`,
  `crates/fulgurite-wgpu/tests/churn.rs`) also feed glass, gradients,
  shaders and resizes, so a store those feed is exercised.
- **Gate.** R7's five plants, red by name; a plant store fed only by glass
  that never evicts, red in the GPU churn gate.

**T98.17 — the cancel sweep presses again: R-m-gates-1.**

- **Red.** With `DataGrid`'s cancel arm dropped (`grid.rs:646`'s `|
  Event::PointerCancel { .. }` removed), `cargo test -p fulgurite-widgets
  --test event_matrix -- --exact cancel` reads 222 cases, 0 failures
  (`target/review-probes/r7-gates/ws`).
- **Fix.** `cancel_run` (`event_matrix.rs:2123`) gains a third leg after
  the release: a fresh press and move at another point. The two runs
  compared are press, move, cancel, release, third leg; and press, move,
  cancel, third leg (no release). A receiver that ignores the cancel keeps
  its drag in the second run and diverges at the third leg. The sweep's
  rustdoc says which receivers its press points cannot reach (a
  scrollbar's thumb, `SearchField`'s ×, M97 §7) and keeps their
  `// cancel:` markers.
- **Gate.** The plant above red by name; the sweep green on the tree.

**T98.18 — the run-time reader's states and schemes are compared:
R-m-core-style-lss-3.** Read only: **shown red first, or
`not-reproduced`.**

- **Red.** In `crates/fulgurite-shell/src/lss.rs`, `state()` (`:409`)
  maps `UNCHECKED` to `StateSet::CHECKED`, or the scheme arm (`:201`) maps
  `Light` to `Dark`: `lss_parity.rs` and the media tests stay green,
  because no compared sheet uses `:unchecked`, `:collapsed`, `:readonly`,
  `:disabled` or `prefers-color-scheme: light`.
- **Fix.** The every-variant assertion enumerates `lower::STATES` and the
  lowering's schemes, by exhaustive match in the shell over the lowering's
  types; `lss_every_variant.lss` and `lss_media.lss` carry every state and
  both schemes. `state()` answers an error, not `unreachable!` (`:423`):
  a state the core knows and the shell does not is a load error a live
  window reports, not a panic.
- **Gate.** The two injections red by name; a plant that adds a row to
  `STATES` with no shell arm, red as a load error, not a panic.

**T98.19 — a role that requires a name can be given one:
R-m-widgets-other-4 (Q8).** Read only: **shown red first, or
`not-reproduced`.**

- **Red.** A role-driven column in `a11y_roles.rs`: every row whose role
  is in the name-required set (Dialog, AlertDialog, Tree, TreeGrid, Grid,
  ListBox, TabList, Menu, MenuBar) must be built named and emit a
  non-empty label. Red on `Modal`, `Sheet`, `Drawer`, `Tree`, `DataGrid`,
  `Pagination`, the three `Strip` kinds and `MenuBar` (rows at
  `a11y_roles.rs:103–132`).
- **Fix (Q8).** Each gains `set_label`, published as the node's name; the
  catalogue builds them named.
- **Gate.** The column; the name-required set is a `match` on the role
  with no wildcard over the roles the catalogue publishes, so a new role
  is decided.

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
  case; a plant that drops one refusal is red by name.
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
  each with a reason.
- **Gate.** The pass cases; the `StaticTree` one red today.

**T98.24 — the stack model by container shape: R-m-embedded-docs-goals-1,
-2 (Q1).** Moved here from R7's M98a: see §3.

- **Red.** `target/review-probes/r7-embedded-docs-goals/stackprobe` on the
  `size` profile under qemu: a sibling-bearing `{ a: Label, inner, b:
  Label }` row reads 4,424 B at depth 12 against a model of 4,064, and
  `fulgurite::assert_stack_budget!(R12, 4096)` compiles. `check_stack.sh`'s
  4c (`:42–44`) fits only `fwq`'s and `fwq_deep`'s single-child series, so
  no change to a sibling-bearing level can turn it red (-2).
- **Fix (Q1).** First measure, then model. `fwq` and `fwq_deep` sweep
  depths 3–16 for several shapes: single-child column and row,
  sibling-bearing column and row with one, two and four siblings, `stack`,
  `wrap`, `Card`, `ScrollView`. Under Q1 (yes), each container kind carries
  its own cost (an associated const the derive sums along the deepest
  path, beside `DEPTH`), set at or above the largest slope its own series
  measures, and `stack_bytes` reads it. The partial path is swept on the
  same shapes (R7 did not measure it; `PARTIAL_STACK_BYTES_PER_LEVEL` is
  `STACK_BYTES_PER_LEVEL`, `desc.rs:350`).
- **Stop.** If per-kind costs cannot bound every measured series, or an
  honest model fails an in-tree `assert_stack_budget!` or the 4 KB row,
  the task stops and reports. No budget is moved to make a measurement
  pass. The fallback is Q1's: the claim that a firmware "can refuse a tree
  deeper than its budget" is withdrawn from `README.md`,
  `book/src/index.md` and `desc.rs`, and the figure is an estimate.
- **Gate.** `check_stack.sh` fits each series' slope against its kind's
  constant and judges every line; it prints the shapes it swept (rule 4).
  A plant that adds a 64 B local to the sibling-bearing level only is red.
- **Docs.** `desc.rs` (`:240`'s "the largest slope measured, whatever the
  profile"), `docs/results-embedded.md`'s Stack row and its "depth 12"
  claim, `book/src/index.md`, `README.md`.
- **Checks.** Derive-emitted consts: `just firmware-delta` (expected +0)
  and `just stack`.

### M98c — costs, each with a kill rule (after M98a)

Every task writes its arm, bound and kill rule before building, in a
results doc of its own for this group (`results-costs-m98c.md`, created by
the first task here), a section a task. A count is used where one captures
the claim. A time is on the thread's CPU clock, arms interleaved a run at a
time, eight runs a side, judged per rule 5. Nothing here enters `just ci`
as a time.

**T98.25 — `place_line` is linear in a line's runs: R-m-widgets-text-2.**

- *Arm:* a count of unit visits in `place_line`'s bidi arm (a per-thread
  counter under `cfg(test)`, as T97.26's), over 3, 6, 13 and 26 KB of `abc
  שלום ` unwrapped under Complex shaping; the CPU-clock row beside it. Base
  per R7: 1.8, 4.9, 18.3, 70.7 ms (about 4× per doubling).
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
  path 4096 (20 MiB of R8 held).
- *Fix:* the image atlas's quiet-draw shrink (M95/T95.27,
  `crates/fulgurite-wgpu/src/lib.rs:216`) carried to `grow_glyph_atlas`
  and `grow_path_atlas` (`:2307`, `:2323`).
- *Gate in `just gpu`:* both back to their start size after the quiet
  window.
- *Kill rule:* a steady page re-rasterises no glyph and redraws no path
  mask (counts); the frame arm inside rule 5's spread. If it fires, the
  retention is priced in `docs/results-gpu.md` and the row closes
  `measured`.
- **Docs.** `AtlasStats`'s rustdoc (`:554`, "never shrinks").

**T98.27 — a glass panel's window search is a constant: R-m-gpu-3.**

- *Arm:* calls to `full_res_windows` per frame and their CPU time, one
  `FROSTED` panel at scale 1, 2 and 3, and σ 40. Base per R7: 50.7 µs per
  panel per call at σ 40.
- *Fix:* the search (`crates/fulgurite-shell/src/software.rs:2690`) visits
  `q` in `p − 2 ..= p + 2` only, which is the same answer by construction
  (the same candidates in the same order, so the same strict-`<` winner);
  the GPU's `collect` (`crates/fulgurite-wgpu/src/lib.rs:2500–2501`) keeps
  the plan per `(k, d)`.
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
  arrow, each at 0 and 0.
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

### M98d — the S4 tail (with M98c)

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
- **Gate.** Every text rect inside the window, and the message or its
  marker present, at 400 × 200, 160, 140, 120 and 40.
- **Docs.** `failure_frame`'s rustdoc (`recover.rs:239`): "never silent"
  and "always on screen" become the priority order.

**T98.33 — non-finite geometry draws nothing, clips included:
R-m-shell-3, R-m-gpu-4 (Q11).**

- **Red.** R-m-shell-3: `push_clip([NaN, NaN, 50, NaN])` and a full rect
  ink 25% of a 200×150 canvas (`target/review-probes/r7-shell/raster`).
  The push is at `crates/fulgurite-shell/src/software.rs:1726` in the
  band's walk (R7 cited `:1531`; `:256` is the retained pass's). R-m-gpu-4:
  `RoundedRect { radius: -inf }` inks 6,000 px on the canvas and 0 on the
  GPU; a radial `Gradient` with a NaN geometry the reverse
  (`target/review-probes/r7-gpu/p1` bin `nonfinite`).
- **Fix (Q11).** A command whose geometry holds a non-finite value draws
  nothing on either backend, and a clip with a non-finite edge admits
  nothing; `DisplayList::rounded_rect` refuses a non-finite radius as it
  refuses an empty area. The GPU's `RoundedRect` arm
  (`crates/fulgurite-wgpu/src/lib.rs:2427–2433`) and gradient arm follow.
- **Siblings.** `parity.rs`'s `inked_on_either` loop runs every `Cmd`
  variant (an exhaustive match in the test: `Cmd` is not
  `#[non_exhaustive]`), with NaN, inf, −inf, negative and huge in each float
  field, the two backends compared with each other, and every clip case.
  `liquid refraction inf` (3,084 px apart in R7's probe) is judged there
  too.
- **Gate.** That loop, red on both findings today.
- **Checks.** `DisplayList` is core: `just firmware-delta`.

**T98.34 — the window crate's diagnostics go through the hook:
R-m-platform-3.** Read only: **shown red first, or `not-reproduced`.**

- **Red.** `tests/diagnostic_hook.rs` gains a child that runs a
  `Program::tray` program with the `tray` feature and no session bus: the
  hook sees 0 "no tray" lines and stderr has one.
- **Fix.** `Tray::start` and the two backends `pick_backend` builds take
  the program's diagnostic hook; `tray.rs:67`, `surface.rs:297` and
  `gpu.rs:247` call it.
- **Gate.** A check over the index: no `eprintln!`, `eprint!`,
  `println!` or write to `std::io::stderr()` in `crates/fulgurite-winit/src`
  outside `cfg(test)`, the macro matched by its last path segment. Plants:
  the three sites and a `std::eprintln!`, red by name. The child test runs
  with its stderr kept (rule 7).
- **Docs.** `Program::on_diagnostic`'s rustdoc; the tray's rustdoc ("it
  reports on stderr").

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

**T98.36 — one case fold for every search: R-m-widgets-other-3.**

- **Red.** `target/review-probes/r7-widgets-other/probe/tests/fold.rs`:
  `filter("öl")` over Ölberg, Zürich, Oslo shows 0, `filter("ZÜR")` 0,
  while `find_prefix('ö')` answers Some(0).
- **Fix.** `contains_fold` (`crates/fulgurite-widgets/src/choose.rs:359`)
  and `find_prefix` (`:293`) share one per-character fold
  (`char::to_lowercase`, which is in core). The rustdoc at `:171` stays
  true.
- **Siblings.** The index lists every call of `eq_ignore_ascii_case`,
  `to_ascii_lowercase` and `to_lowercase` in the widgets crate; each is the
  shared fold or says why it is ASCII by contract.
- **Gate.** The fold cases and the sibling list.
- **Checks.** `just firmware-delta`: a chooser in a firmware pays the case
  tables.

## 3. Order and closes

| Group | Tasks | Depends on | Closes on |
|---|---|---|---|
| M98a | T98.0–T98.6 | Q3, Q6, Q9; first | `just ci-verify` |
| M98b | T98.7–T98.24 | Q1, Q2, Q7, Q8, Q9; beside M98a; T98.15 after T98.0 | `just ci-verify` |
| M98c | T98.25–T98.30 | M98a (T98.28 reads T98.0's kinds); Q4, Q5 | `just ci-verify` |
| M98d | T98.31–T98.36 | Q10, Q11, Q12; with M98c | `just ci-verify` |

M98a and M98b may run side by side. In M98b, T98.7 lands before
T98.8–T98.16, which read its index; T98.17–T98.24 do not need it. T98.4's
hostile-widget hook check waits for T98.7. Closes may share one record when
each group's last commit is an ancestor of the green run's commit. Each
queue entry cites its record's SHA.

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
- **T98.30 is added** for Q5; it closes no R7 finding and has no ledger
  row.

## 4. Questions for the owner — Q1–Q12 OPEN

Asked 2026-12-06, each with a recommended answer. **Q1–Q5 are R7 §6's;
Q6–Q12 are this plan's.** All are open.

| | Question | Recommended | If otherwise |
|---|---|---|---|
| Q1 | The stack model: one slope, or a cost per container kind summed over the tree's levels? | **Per kind**, each measured over several shapes; if per-kind costs cannot bound the measured series, the "a firmware can refuse a tree deeper than its budget" claim is withdrawn from the book and the README and the figure is an estimate (R7) | One slope: T98.24 raises it to the largest slope its wider sweep measures, which R7 shows failed on the next shape once already; the withdrawal stays the fallback |
| Q2 | May the structural scans move to one `syn`-based dev tool? | **Yes** (R7): the regex scans fail on paths, wrapping, submodules, aliases and UFCS, which a parser removes in one step; what it cannot see semantically goes to behavioural arms | T98.7 is not built; T98.8–T98.16 withdraw their scans' claims and keep only their behavioural gates |
| Q3 | A context request inside a modal: stop at the modal's span? | **Yes** (R7): menus inside the dialog still open; the page's never does | The bubble goes on to the page and the trap column records `ContextRequest` as `Na` with that reason |
| Q4 | Judge an instruction-count or CPU-clock kill rule against the larger of the base's spread and a placement control's? | **Yes, and write it into the protocol** (R7; rule 5) | M98c's rules are judged against the base's binary alone, and T97.26's verdict reads +2.3% on `showcase-shaped` |
| Q5 | Queue `TextArea`'s allocator churn (M97/T97.27)? | **Yes, as T98.30**, with a kill rule; dropped if it fires (R7) | T98.30 is not built; the cost stays recorded in `docs/results-costs-m97d.md` |
| Q6 | Where does the event enumeration live? (a) public kind enums in core, exhaustive, with exhaustive `kind()` matches in core; (b) the matrix's completeness check moves into core's own tests, over a list core exports | **(a)**: it is the only shape where a new variant fails to compile the matrix itself; the kinds are an API addition (D4 makes that free) and unused by every firmware | Under (b) a variant added to `Event` fails core's test, not the matrix, and the matrix's rows are still checked against an exported list |
| Q7 | `Selectable` by keyboard: (a) Shift and the arrows, Home and End extend the selection while it is focused, plain arrows still walk the group; (b) keep it pointer-only and make the exemption's reason true | **(a)**: Ctrl+A and copy already exist, so today a keyboard user can copy all or nothing; owning only shifted keys keeps the group walk | Under (b) the reach gap is recorded as decided and the exemption's reason is held by a test that it is what happens |
| Q8 | Accessible names for `Veil`, `Tree`, `DataGrid`, `Pagination`, `Strip` and `MenuBar`: a `set_label` on each, and the catalogue built named? | **Yes**: WAI-ARIA requires a name for dialog, tree, grid and listbox; `set_label` is the API `SplitPane` and the sliders already have | Under no, the role column records each as unnamed with the reason, and a reader announces "dialog" alone |
| Q9 | Stop rule: how many new `R-m-close` members before a group closes on what it found and the rest is re-planned? | **15 for M98a, 15 for M98b, 5 for M98c and M98d together.** M97a filed 13 against 15 with a narrower matrix; M98b's index enumerates every existing site for the first time, but a site that only lacks a `bound:` or reason line is an edit, not a member, so the same number holds | A lower cap re-plans sooner; a higher one lets a group run long on what its gates find |
| Q10 | `Gpu::draw`'s `None` damage: (a) the code follows the rustdoc (the whole surface; the page clears its rect inside the damage); (b) the rustdoc states what the code does | **(a)**: the documented reading is the one a caller expects, and the one caller in tree that relies on the other passes its damage explicitly | Under (b) only the rustdoc changes |
| Q11 | Non-finite geometry: does every command with a non-finite value draw nothing on both backends, and a non-finite clip admit nothing? | **Yes**: the rule T91.68 set for strokes and lines, carried to every command and to clips | Under no, each backend's current answer is documented per command, and parity holds them to each other only |
| Q12 | The panic screen on a window too short for its fixed lines: which give way? (M97's Q10 said the title, location and hint are always shown) | **Priority order: title, location, the "… N more lines" marker, hint**; what does not fit is left out whole and stays in the reader's tree | Under another order, T98.32's gate holds that order instead |

## 5. What this plan does not do

- **No new feature milestone before M98a and M98b close** (R7 §6: no
  feature work while an S2 routing family is open).
- **No regex widened by one more spelling** (rule 3), and no scan kept as
  a family's only gate where a behavioural one can exist.
- **No stack budget moved to make a measurement pass** (T98.24's stop).
- **No whole-repository review next.** A targeted round over R7 §5's
  unread list follows M98a, as R7 advises: `crates/fulgurite-reload` end
  to end with a real swap, the agent's `audit.rs`, `session.rs` and
  `trace.rs`, `crates/fulgurite-shell/src/text.rs`, the core frame
  internals R7 names, the unplanted gates (the GPU tests, the selftest
  plants, `check_static_plants.sh`, `check_retired_claims.py`), and R7's
  five seams between areas.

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
- **From M97:** T97.26's verdict against the base binary alone (+2.3% on
  `showcase-shaped`) is the owner's to rule on, which is Q4.
- **K84b:** `fulgurite-video` stays deferred until the GStreamer
  development libraries are installed.

## 6. What the review of this plan found

Pending. One adversarial reviewer reads this plan, R7 and the code each
task names, and probes where a probe settles it. Its findings and what
each changed are recorded here; the plan keeps its first draft's errors
listed rather than quietly replaced.

## 7. What building found

Nothing yet.

## Appendix — every finding, its task and its status

<!-- ledger:start -->
| finding | severity | task | status | note |
|---|---|---|---|---|
| R-m-core-frame-1 | S2 | T98.1 | open | arrows walk focus out of a modal with one control |
| R-m-core-frame-2 | S2 | T98.1 | open | a menu inside a modal is never dismissed by a press elsewhere in it |
| R-m-core-frame-3 | S3 | T98.10 | open | three discards of a dispatch answer pass the scan, clippy and rustc |
| R-m-core-style-lss-1 | S3 | T98.8 | open | a qualified `Node for` owner with `.first_mut()` passes both arena gates |
| R-m-core-style-lss-2 | S3 | T98.11 | open | a setter outside the first `impl Patch` block is unseen |
| R-m-core-style-lss-3 | S3 | T98.18 | open | read only: four state arms and the light scheme compared by nothing |
| R-m-widgets-text-1 | S2 | T98.6 | open | U+2028, U+2029 and a lone CR reach one-line text |
| R-m-widgets-text-2 | S3 | T98.25 | open | `place_line` quadratic in a line's runs |
| R-m-widgets-text-3 | S3 | T98.20 | open | the `selectable` exemption's reason is false (Q7) |
| R-m-widgets-text-4 | S3 | T98.12 | open | the caret-span caller scan misses an alias |
| R-m-widgets-text-5 | S4 | T98.31 | open | the stand-in's end caret at the byte width |
| R-m-widgets-other-1 | S3 | T98.3 | open | a toast closes on a drag-off release |
| R-m-widgets-other-2 | S3 | T98.2 | open | `Collapsible` acts on actions bubbled from its body |
| R-m-widgets-other-3 | S3 | T98.36 | open | the combobox filter folds ASCII only |
| R-m-widgets-other-4 | S3 | T98.19 | open | read only: six widgets with name-required roles cannot be named (Q8) |
| R-m-widgets-other-5 | S4 | T98.21 | open | `Hit::local` in another node's frame; no gate holds hit containment |
| R-m-shell-1 | S2 | T98.4 | open | `Session::cursor` runs widget code outside M36's guard |
| R-m-shell-2 | S4 | T98.32 | open | the panic screen drops its message silently on a short window (Q12) |
| R-m-shell-3 | S4 | T98.33 | open | a NaN clip edge admits a guessed region (Q11) |
| R-m-platform-1 | S3 | T98.5 | open | the held-key latch survives a panic retry |
| R-m-platform-3 | S4 | T98.34 | open | read only: three window-crate diagnostics bypass the hook |
| R-m-platform-4 | S3 | T98.15 | open | `mem::swap`, `Option::take` and `drain(0..)` pass the frame-take scan |
| R-m-platform-5 | S4 | T98.5 | open | read only: the cursor cache outlives a recreated window |
| R-m-gpu-1 | S3 | T98.16 | open | the cache-bounds scan misses VecDeque, aliases and other maps |
| R-m-gpu-2 | S3 | T98.26 | open | the glyph and path atlases never shrink |
| R-m-gpu-3 | S3 | T98.27 | open | glass re-runs an O(n²) window search every frame |
| R-m-gpu-4 | S4 | T98.33 | open | non-finite parity covers strokes and lines only (Q11) |
| R-m-gpu-5 | S4 | T98.35 | open | `Gpu::draw`'s damage and page against its rustdoc (Q10) |
| R-m-agent-reload-macros-1 | S3 | T98.22 | open | misplaced derive attributes compile and do nothing |
| R-m-agent-reload-macros-2 | S3 | T98.23 | open | `StaticTree` panics on a raw-identifier field |
| R-m-agent-reload-macros-3 | S4 | T98.29 | open | a descendant selector's error grows with its steps |
| R-m-gates-1 | S3 | T98.17 | open | the cancel sweep never presses again after the release |
| R-m-gates-2 | S3 | T98.8 | open | the catalogue-completeness scan misses impls written another way |
| R-m-gates-3 | S3 | T98.13 | open | the pointer-cancel scan misses a release in a tuple, an `Option` or `matches!` |
| R-m-gates-4 | S3 | T98.14 | open | the overlay-top scan misses `sink`, `- 1usize` and `.map(..).last()` |
| R-m-gates-5 | S3 | T98.15 | open | the frame-take scan accepts a fresh `Vec` put back |
| R-m-gates-6 | S3 | T98.28 | open | a `NumberInput` step allocates every time |
| R-m-gates-7 | S3 | T98.9 | open | the wrapper scan misses a UFCS layout call |
| R-m-gates-8 | S3 | T98.16 | open | the cache-bounds scan reads one of `RunStore`'s four stores |
| R-m-embedded-docs-goals-1 | S2 | T98.24 | open | the stack model under-predicts a sibling-bearing level (Q1) |
| R-m-embedded-docs-goals-2 | S3 | T98.24 | open | the stack slope gate fits only the shape the constant came from |
| R-m-critic-1 | S2 | T98.1 | open | unverified: a context request inside a modal opens the page's menu (Q3) |
| R-m-critic-2 | S3 | T98.0 | open | unverified: the matrix enumerates its own enum, not `Event` (Q6) |
<!-- ledger:end -->
