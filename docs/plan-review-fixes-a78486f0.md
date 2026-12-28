# M99 — fixing the targeted round at `a78486f0`

> **Written 2026-12-08.** The review is `docs/results-review-a78486f0.md`
> ("R8"), the first **targeted** round: R7's unread list and three of its
> five seams, at M98a's close. **27 findings, no S0 or S1: 6 S2, 14 S3,
> 7 S4**, plus **R-i-platform-3**, reopened under its own id (R8 §5). This
> plan fixes all 28 in four groups, each closing on its own `just
> ci-verify`. **Revised 2026-12-08 after two adversarial reviews of this
> plan (red showings and gates; mechanisms against the code and
> completeness): 63 findings, 10 blocking, 40 should-fix, 13 nits, every
> one applied in place, none rejected (§6).** **Q1–Q13 were DECIDED
> 2026-12-08 by the owner, all as recommended** (§4). Nothing is built;
> M99 starts after M98's last close (Q11): **`7bbd0fbe`**, `just ci-verify` green 2026-12-07, its K2 base.
>
> **M99d and M99a DONE 2026-12-08: `just ci-verify 2e1a250b` green** (39
> steps, 0 failed, 0 skipped), one record for both; R-n-close-1..6 filed.
> T99.1 departs from Q13 (§7); the owner kept it on 2026-12-09.
>
> **M99 DONE 2026-12-09: `just ci-verify d2dba34f` green** (39 steps, 0
> failed, 0 skipped) on its first run, one record for M99b and M99c.
> Ledger: 34 of 34 fixed.

## 0. Where it stands

- **The round built nothing.** Its probes are under
  `target/review-probes/r8-*` and are not committed. A task below turns a
  probe into a committed test; the probe is the source of the red reading,
  not the gate.
- **The appendix is the ledger**, held by
  `python3 scripts/check_review_ledger.py m99` in `just static`, which
  prints its counts by status. All 28 rows are `open`. R-i-platform-3 has a
  row here and keeps its row in `docs/plan-review-fixes-7536906f.md`'s
  appendix (already `open` again, citing R8 §5); its fix updates both.
- **What R8 says about M98:** no M98a fix reopened. Seam 2 (a live `.lss`
  under `Boundaries`) and seam 4 (scale ≠ 1 against widgets) held over the
  whole catalogue, 0 of 712 steps differing; seam 1 (the audit's probe
  against widget caches) held under reading. **What fails is the other
  direction**: what a reporter says (the agent's journal, the platform
  tree's actions, a gate's bound) is narrower than what the window does.
- **The first cause** (R8 §3 A, E; 8 findings) is a report computed from a
  fixed list that stood for a family when it was written: seven fields for
  "what a container paints", a node's own paint for "what changed", its
  box for "what it inks", the `input.*` prefix for "what a session did", a
  centre point for "what a row's Click presses", the widget's whole action
  set for "what a disabled node can do". The window was right every time.
- **The second** (R8 §3 C, 6 findings) is a guarantee built for the case
  the fixtures show: chain-app's boot returns no jobs, `fixtures/hot-window`
  keeps its WGSL inline, CI's X11 reports no theme. Each is a second path
  to the same state (a swap against an open, a boot against a carried
  descriptor) that nothing compares with the first.
- **The third** (R8 §3 D, 6 findings) is AGENT.md's "the bound was computed
  from the wrong quantity", in four gates and two decoders.
- **Three findings were confirmed by reading only**: R-n-reload-5,
  R-n-agent-6 and R-n-shell-5. Each is shown red before it is fixed, or
  recorded `not-reproduced`. Their tasks say so.
- **Three touch M98 work** (R8 §7). R-n-gates-2 is very likely closed
  already: T98.7's `220c7ece` made `check_static_plants.sh` read every
  recipe `static` and `scans` depend on, from `just --dump`'s graph, with
  the plant `static-check-unplanted-dep`. T99.22 verifies that and cites
  it. R-n-gates-1 changes the two files T98.16 changes (Q11). R-n-text-1
  is a second quadratic term in the function T98.25 makes linear, and
  shares its arm.
- **Code base.** Every file and line a task cites is at **`06969cc2`**
  (T98.7–T98.11 landed; the second review read it there). Where a
  mechanism was uncertain in the first draft, the review read the code
  and settled it (§6, "The draft's eight uncertainties"); what remains
  uncertain is said in its task.
- **Groups (§3):** M99a what the agent and the platform report; M99b
  shaping beyond one script and visible characters; M99c what a swap
  keeps; M99d gates and limits that count the quantity they claim, and the
  tail.
- **Base.** `a78486f0` is the **review's** commit only. M99 starts after
  M98's last close (Q11), so a crate M98 legitimately adds to the default
  graph must not read as M99's leak: **M99's K2 base
  (`scripts/check_default_crates.sh`) is M98's last close, named in
  AGENT.md's M99 entry as its milestone base when M98 closes.** Until that
  commit exists, AGENT.md's M99 entry carries no base marker and M99 does
  not start.

## 1. The protocol every task follows

M98's §1 rules 1–13, unchanged and binding
(`docs/plan-review-fixes-f0cbf519.md` §1): red first, one finding per
commit, both directions in one session, no wall-clock or idle-machine
dependence, docs current in the same commit; an enumeration is mechanical
(rule 1); allow the right shapes and refuse the rest (rule 2); a scan is
never widened by one more spelling (rule 3); a gate's input spans its
claim's domain and the gate prints the domain beside its count (rule 4);
a kill rule on instruction counts or the CPU clock is judged against the
larger of the base's and a placement control's spread (rule 5); plants
name their tier and fail at the site they name (rules 6, 11); a child's
failure keeps its reason (rule 7); every gate is shown under synthetic
load (rule 8); a gated test binary has its crate-alone allowance (rule 9);
an arm's earlier rows are setup for its later ones (rule 10); CI's display
is fresh for each close (rule 12); an index half lands with the index
(rule 13). Since T98.7, "the index" is `tools/source-index` and its `just
scans` step.

**R8 adds five.**

14. **A report is checked against what it reports on, not against a list
    of what it should include.** The agent's damage is checked against the
    pixels the frames changed; the platform tree's actions against what
    dispatch does with each; a gate's bound against the quantity its claim
    names. The oracle is the window (or the heap, or the dispatch answer),
    and the reporter's own list is never the domain. **The oracle must be
    an observable that exists** (a `bool` answering "routed" is not a
    receiver), and its domain must not be taken from the behaviour under
    test without an independent floor (rule 4).
15. **A second path to the same state is held equal to the first by a test
    that runs both — the real paths, not a copy of one.** An adopt after a
    swap and an open, a boot's work and a carried descriptor's, Basic and
    Complex measuring Latin, a CRLF with and without bidi. The test
    records what each path did (the calls a session received, the work run,
    the glyphs placed) and compares the records. A test that calls a shared
    function twice, or "mirrors" a path by copying it, compares the copy
    with itself; its plant restores the second path's own code and must go
    red.
16. **A task names what its fixture could not exhibit, and adds it.**
    chain-app's boot returns no jobs; `fixtures/hot-window`'s WGSL is
    inline; `line_ends.rs` is left to right only; the churn gates' leak was
    the largest store there is; a one-face stack never changes face. The
    question ("what does the fixture contain?") is answered in each task's
    *Red* line, and **each family gate asserts its setup per member** (the
    property's step changed pixels; the shrunken content is below its
    viewport; the string split across faces at the base), with a printed
    floor.
17. **A plant's EXPECT does not match its check's green output.** T99.24
    makes this mechanical in `scripts/selftest/run.sh`, against the
    check's output only (not its command line).
18. **A doc is narrowed only when the code cannot be made to match it, and
    the task says which.** Where this plan takes a narrowing, the owner's
    question (§4) says why, and the narrowed doc names the limit in the
    sentence that used to claim it.

**This plan's review adds three.**

19. **A kill rule names an arm that exists and runs the changed code**, its
    quantity ("journal instructions per frame", not "10%"), and its
    placement control: an inert rebuild with a never-taken branch beside
    the hot function (`docs/results-costs-m97d.md`, T97.26), never an
    unused `pub fn` the linker drops. An arm that does not exist is built
    first, in its own commit. Allocation counts are exact: an
    `alloc_gate.rs` row is "unchanged from the base", not "inside the
    spread".
20. **A unicode table core needs is generated into core**, from a pinned
    UCD file with its version cited, and the crate that would have supplied
    it is a dev-dependency used as the independent oracle. No new crate
    reaches the default window graph (K2); the Basic path is in that graph.
21. **A test that needs a system face runs under
    `FULGURITE_REQUIRE_FONTS`** in `dev-shape` or `fonts` (justfile), so a
    missing face fails rather than skips, and prints the faces it used.

A member a gate finds that is not already a finding is filed as
`R-n-close-<n>` in R8 under a new `## 8. Found while closing`, with a
ledger row here, under Q12's cap. **Every task that changes core or
derive-emitted code** runs `just firmware-delta <parent>` (K4: 550 B per
task on `firmware_interactive`, on the `size` profile) and `just stack`,
and prints both in its commit body. **Every task that adds a dependency
edge** runs `scripts/check_default_crates.sh` against M99's base (K2).

## 2. The tasks

### M99a — what the agent and the platform report (first, with M99d)

**T99.0 — the agent's damage covers the pixels the frames changed: the
family gate for R-n-agent-1, -2 and -3 (Q1).** Closes nothing alone; it is
the red showing for T99.1–T99.3 and the gate each of them turns green.

- **Red.** R8's three probes as committed cases, each red by name: a
  panel with `shadow(8)` whose rule changes only its shadow colour, then
  only its offset (0,2 to 12,12): the display list changes, `ui.lastChange`
  and `ui.lastDamage` are empty; a 100 px `ScrollView` of four 60 px
  buttons wheeled by 40: the thumb moves from y 0..42 to 17..58 at x
  192..200, and the one damage region `[0,0,150,100]` does not cover it;
  two buttons, Tab, Tab: the ring moves from `[-4,-4,64,38]` to
  `[-4,50,56,92]` and nothing is reported; a panel `[0,0,800,16]` whose
  shadow goes from spread 4 to 16 at offset (0,12): the new ink is
  `[-16,-4,816,44]`, the damage `[[0,0,800,16]]`, 32% of it.
- **The oracle is the frames** (rule 14). For each step: note the frame
  number before it; apply the step; pump to idle under the fake clock (a
  hang ceiling, never a sleep), so a wheel, a transition or a caret that
  presents several frames is covered; take the union of `ui.lastDamage`'s
  regions **since** that frame (`Agent::cursor`, the `since` parameter);
  render the frame before and the last frame **in full** (not through
  damage); diff them in physical pixels; assert every differing pixel is
  inside the union mapped to physical pixels, one pixel of slack for the
  snap, printed. It asserts nothing about over-reporting (M27's
  amplification, measured by the widget drive). Run at scale 1 and at
  scale 2 (R8's seam 4: the ring's outset and the mapping's rounding).
- **The domain is mechanical** (rules 1, 4, 16):
  - **(a) properties.** Every `Patch` setter (54 at `06969cc2`, held to
    their `.lss` spellings by T98.11's index test), each given a value by a
    generator per setter type (the index knows the signatures). **A base
    sheet makes each property visible first** (a nonzero shadow spread
    before its colour or offset, a border width before its colour, a
    visible fill), and the gate asserts per property: "property X: steps
    N, steps that changed pixels M (bound ≥ 1)". It prints its feature
    set, and the setters compiled out of it (`margin`, `opacity` are
    opt-in; `shadow_look` honours offset and colour only under
    `rich-style`, `ops.rs:632`, so the gate builds with `rich-style`).
  - **(b) events.** Every `EventKind` (T98.0's `ALL`) the matrix judges
    applicable, sent to every node, including a wheel over each scroller,
    a Tab through the focus chain with focus visible, and an overlay
    opened and closed over a focused control.
  - **(c) palette.** A palette change with a focused, visible ring.
- **Sampling, decided up front.** 54 setters over the catalogue's ~81
  kinds and its containers is thousands of steps at two full renders each.
  Family (a) runs every setter on **one container per container kind and
  one leaf per leaf kind**, printed as "kinds N of N, containers sampled
  one per kind". If even that exceeds a minute in `test-crates`, the
  remainder moves to `just dev-shape` with the claim in the module doc
  narrowed to say where each half runs.
- **What it cannot see**, stated in the module doc: a change whose pixels
  are identical before and after, and paint only the live window does (the
  panic screen, the reload bar; checked by their own live drives).
- **`KNOWN` entries** are keyed by (property or event kind, node kind), so
  one entry cannot mask a second member of the same kind.
- **Plants** (`build`), each valid on the closed tree: the journal's call
  to the shared container prologue (T99.1) removed (red on every
  container property, by name); `shadow_look`'s colour dropped from the
  shared prologue's shadow call (red on `shadow_color`); `Geom::ink` made
  the box again (red on the spread step); the ring entry dropped (red on
  Tab and on the palette step). Each shown red alone; the tree green
  before T99.1–T99.3 only with the findings as `KNOWN` entries, which is
  their red showing.
- **Binary and features** (rule 9): a test in `crates/fulgurite-agent`
  with `fulgurite-widgets` (`observe`) and `rich-style`, its crate-alone
  allowance line in `scripts/zero-tests-alone.allow`.
- **Docs.** `crates/fulgurite-agent/src/journal.rs`'s module doc states the
  contract ("every pixel the frames since a cursor changed is inside the
  damage reported since it, the host's focus ring included"), replacing
  the claim that a container "signs exactly what the derive's paint
  draws". AGENT.md's "every one at 1.00×" for the widget drive is re-read
  after T99.2 and T99.3, which widen what counts as a widget's damage.

**T99.1 — a container signs what it paints: R-n-agent-1 (Q13).**

- **Red.** T99.0's family (a) on `shadow_color`, `shadow_offset` and
  `disabled` (which `ops::shadow` reads since M97/T97.6), and its wheel
  step over a `ScrollView`.
- **Fix, derived containers.** The derive's container paint
  (`crates/fulgurite-macros/src/lib.rs:1927–1960`) moves its prologue
  (`ops::shadow`, `ops::fill`, the guarded `bg` rect, `ops::border`) into
  one core function, **`#[inline(always)]`** (out of line, `ops::shadow`
  alone cost +46 B, `ops.rs:156–160`, T63.6), which the derive emits a call
  to and the journal calls into its scratch list (`measure_into`,
  `crates/fulgurite-agent/src/journal.rs:347–374`), hashed with
  `hash_from` as the leaf branch does, plus the fade. The seven-field hash
  goes. `scripts/check_fill_paint.sh` keeps the `fill` and `border` call
  sites paired; its sites move into the prologue and its plant moves with
  them, in the same commit.
- **Fix, hand-written containers.** 65 hand-written `impl Node` exist
  (leaves included); `ScrollView`'s track and thumb are painted inside its
  own `paint`, between its children's. **(1, recommended)** A paint-own
  hook on `Node`, **required** (a provided method is wrong for a wrapper,
  AGENT.md) and therefore required in every build (M92/T92.23: a method
  required only under a feature is non-additive), so every firmware's
  vtables gain an entry and every derived and hand-written type a body.
  It is **priced against K4** before it is adopted, as `node_count` was
  (`docs/results-embedded.md`). **(2)** Signing a hand-written container
  by its whole subtree is **not a free fallback**: any child's change
  damages the container's box, and `just widget-drive`'s 4.0× bound
  (`scripts/drive/harness.py:916–930`) fails for the demos held in
  Surface, Veil, Split, Collapsible, the choosers and `ScrollView`. It
  re-baselines that bound, which is Q13.
- **Siblings.** T99.0's domain is the sweep.
- **Kill rule K99.1** (rule 19). *Arm, built first:* `benches --bin agent`
  extended with a tree of N derived containers carrying shadows and
  borders, plus `ScrollView`s, calling `frame_done` each frame; it prints
  journal instructions per frame. *Bound:* journal instructions per frame
  at most the base's × 1.10, beyond the larger of the base's and a
  placement control's spread. The same arm prices (1) against (2). If it
  fires, the signing becomes the hashed-field form R8 offered, the fields
  read from the prologue's body by the index (T98.7), with T99.0 holding
  either form; the hashed-field plant is then "`shadow_color` dropped from
  the field list".
- **Checks.** `just firmware-delta` (the prologue is in every firmware's
  paint; +0 expected only if it inlines) and `just stack`; K4 for the hook.

**T99.2 — the focus ring is a change: R-n-agent-2 (Q1).** After T99.1.

- **Red.** T99.0's Tab step. The fixture had to contain a focused control
  with focus visible, which no earlier journal test set up.
- **The channel.** `Agent::frame_done` takes a `TreeMut`
  (`crates/fulgurite-agent/src/lib.rs:741`, `:258–270`), which carries no
  focus, no `focus_visible`, no overlays and no palette, all of which
  `paint_focus_ring` (`crates/fulgurite/src/driver.rs:505–552`) reads. The
  driver's ring computation splits into one function answering the ring
  (rect, clip, colour from `palette.focus`, width from the node's
  `focus_ring` field, radius, or none: suppressed under the topmost
  non-passive overlay, `driver.rs:521–525`), which the driver draws from
  and `TreeMut` carries as a **non-optional** field, so every
  `frame_done` call site (about 40: the shell's `session.rs:1408–1409`,
  winit, reload, benches, about 30 tests) must pass it or not compile.
- **Fix (Q1 (a)).** The journal records the ring as a pseudo-change keyed
  on (index, visibility, rect, clip, colour, width, radius). When it
  differs, the old and new rects are damage, and `ui.lastChange` carries
  an entry of a reserved kind (`"focusRing"`) with no node index. Every
  consumer of `ui.lastChange` (the drive harness's `mine` and `extent`,
  `ui_check.py`, the agent's tests) is checked to accept an entry without
  an index; if the answer's shape changes, the wire version moves.
  Opening or closing an overlay over a focused control is then a ring
  change too (R8's second candidate for R-n-close, B29); it is reported,
  because the rect comes from the function that applies the suppression.
- **The drive harness.** `ui.regionHash` takes a selector or `"window"`
  (`scripts/drive/harness.py:158–160`); it learns a `"focusRing"` region.
  The 7 `visible=False` actions (`scripts/drive/widgets/{nav,fields,
  toggles,veil,surface}.py`) are each judged by their `ui.regionHash`
  result over the ring and the widget, not by whether their reason names
  focus: an action whose ring moves is re-declared `visible=True` with
  `region="focusRing"`; one whose ring does not move keeps `False` with
  the measured reason.
- **Gate.** T99.0's Tab, palette and overlay steps; the control: a Tab
  with the node's `focus_ring` at 0 (nothing drawn) reports nothing. Both
  directions.
- **Checks.** Core's ring function is shared with the driver: `just
  firmware-delta` and `just stack`.

**T99.3 — damage is ink, not the box: R-n-agent-3 (Q1).** After T99.1 (a
container's commands are in the journal's list only once its prologue is
painted there).

- **Red.** T99.0's shadow-spread step: 12,800 of 39,936 px² reported.
- **Fix** (rule 15). One per-command ink function in core, used by
  retention's recording (which damages a shadow through
  `display::shadow_ink`, `retain.rs:1139`) and by the journal, whose
  `cmd_rect` (`journal.rs:435–451`) answers a `Cmd::Shadow`'s plain rect
  and whose `sign_rows` bands a row's shadow by its box: both move onto
  it. `Geom` records the union of a node's commands' ink, clipped as now;
  `Geom::ink` (`journal.rs:91`) answers it, and the box is kept for
  geometry. A node that draws nothing inks nothing.
- **Siblings.** Every command kind goes through the one function; T99.0's
  domain covers them by property and event.
- **Gate.** T99.0. Plant: `Geom::ink` returns the box (red on the spread
  step); `cmd_rect` restored for shadows (red on a shadowed row).

**T99.4 — `TestApp`'s agent is handed every frame: R-n-agent-4.**

- **Red.** The harness's host with an unwired button: an agent handed one
  frame reports `["W1014"]`; the `TestApp` failure trace on the same tree
  reports no per-frame finding, and empty changes and damage
  (`crates/fulgurite-agent/src/harness.rs:104`).
- **Why.** `AgentHost` exposes `tree()` answering a `TreeRef`
  (`agent/src/lib.rs:2389`); `frame_done` needs a `&mut TreeMut`, and
  there is no frame hook. The live endpoint's call is
  `Session::agent_frame_done` (`shell/src/session.rs:355`, `:1367`) on the
  session's own agent, which `AgentHost` cannot reach.
- **Fix.** A **required** `AgentHost` method (14 impls: 13 test hosts and
  the shell's `Live`) that hands an agent the frame just pumped; `TestApp`
  calls it after every pump. Not a provided no-op (the wrapper trap). If
  the owner of a host cannot provide a `TreeMut` (a host the harness only
  borrows), the method answers "no frame" and the trace takes branch (b).
- **Gate, both branches.** (a) a failing step on an unwired button writes
  a trace whose lint line holds `W1014` and whose last-change line names
  the step's change; (b) for a host answering "no frame", the trace states
  that the per-frame lines are absent and why, and the test asserts that
  statement and the absence of empty answers.

**T99.5 — scroll into view, on every axis, through the reveal request:
R-n-agent-5.**

- **Red.** A horizontal `ScrollView` 200 px wide of four 150 px buttons;
  the fourth at `[450,0,600,40]`: `input.scrollIntoView` answers 0 steps,
  reachable false. Control: one wheel of -400 moves it to `[50,0,200,40]`.
- **Fix.** `scroll_step` (`crates/fulgurite-agent/src/lib.rs:3106`) and
  `scrolling_ancestors` (`:3233`, which matches the kind name
  `"scrollview"`) are replaced by the framework's reveal (`pass::reveal`,
  M95/T95.8, `pass.rs:1074`), which offers `Event::Reveal` up the
  ancestors and is answered on the receiver's own axis (`ScrollView`'s arm,
  `crates/fulgurite-widgets/src/scroll.rs:568`). `reveal` is private to the
  shell today (`Host::reveal_edited`, `shell/src/lib.rs:2587–2591`); a new
  host entry exposes it, computes `trap` as `reveal_edited` does, and is
  guarded per T98.4's wrapper (an `AgentHost` method and a `Session`
  entry). The method's doc changes: `input.scrollIntoView` is no longer "a
  recorded gesture" (F2.6) but a framework reveal, and says so.
- **What it cannot reach.** `pass::reveal` takes a main-table index, so an
  arena row cannot be named; and `Repeat::on_event` has no `Event::Reveal`
  arm (`repeat.rs:1100–1175`). `docs/reveal-decision.md` says "a node that
  scrolls answers it": a `Repeat` scrolls and declines, so that is filed
  **R-n-close-<n>** when this task shows it red, and is fixed here (a
  `Reveal` arm on `Repeat`'s axis) under Q12's cap, or excluded and
  printed as excluded.
- **Siblings, with an independent floor** (rule 4). The members are every
  node whose `observe` advertises a scroll action, plus `ScrollView` on
  both axes, `Repeat` and `DataGrid`, each asserted present. For each, a
  node out of view on each axis it scrolls; assert `reachable` and that the
  node's bounds end inside the scroller. A member that answers nothing is a
  failure, not "a scroller that reveals nothing".
- **Gate.** That sweep; plant (`build`): the host entry passes only the
  vertical extent (red on the horizontal case, by axis).

**T99.6 — a recording keeps every state change: R-n-agent-6.** Read only:
**shown red first, or `not-reproduced`.**

- **Red.** Record `app.setPalette` to dark, then a click: the recording's
  `len()` is 1 (want 2), and after a replay on a fresh host the host's
  palette (or one node's resolved `bg`) is light. `Recording::replay`
  compares only the error code and `handled` per step
  (`session.rs:253–273`), so "replays" proves nothing; the assertion is on
  the length and on the host's state after replay.
- **Why.** Only `input.*` is noted (`session.rs:228`). The agent routes by
  string `match` in `dispatch` and `dispatch_input`
  (`agent/src/lib.rs:795`, `:815`; 30 arms), `app.retry` separately
  (`:824`), and the window crate routes its own `app.*`
  (`winit/src/lib.rs:2582–2680`). No routed-name list exists.
  `Recording::note` has no caller outside `agent/tests/session*.rs`.
- **Fix.** One `const` table of (method name, class: query or step) that
  the agent's `dispatch` routes from; `Recording::note` keeps every step;
  the header gains the palette. A `match` over `&str` always has a `_` arm,
  so it cannot be compiler-held; the table is the single source instead,
  and an index test (T98.7) reads the `match` arms of `dispatch`,
  `dispatch_input` and the window's `app.*` router and holds them equal to
  the table. **The window's `app.*` methods** (windows, tray, quit,
  reloads) are classified too, as steps that a headless replay refuses
  with a named error, since a recording replays against a host.
- **Gate.** The index test (plant, `build`: a routed method added without
  a row, red by its name); the palette case (length 2, dark after replay);
  a replay on a host whose palette differs from the header's is refused as
  a header mismatch.

**T99.7 — every action the platform tree advertises lands on its node:
the family gate for R8 §3 E, and R-n-shell-1.**

- **Red.** A column of an 80 px `ScrollView` holding ten 34 px row buttons,
  then a "Delete everything" button: row 2 (y 68..102, not hidden) presses
  "Delete everything" **once** and the row 0 times; row 3 (hidden) presses
  nothing, and both answer `true`
  (`crates/fulgurite-shell/src/session.rs:1044–1056`,
  `click_for_platform`, which answers `true` after posting a press
  anywhere).
- **The observable** (rule 14). `Session::a11y_action` answers a `bool`,
  which is not a receiver. The gate reads the pass's consumed set for the
  pumped frame (`after_dispatch`'s), or a receiver record added for the
  test, and the pumped `handled`. **Per action**, an exhaustive `match`
  over the `Action` kinds `observe` can publish says what landing means:
  Default and Click, the node or its subtree consumed it; Focus, focus is
  the node; SetValue, the node's value is the one sent; Increment and
  Decrement, its value moved; Expand and Collapse, its expanded state;
  ScrollPage, its offset moved.
- **The gate.** For every node of `Session::a11y_tree` over the catalogue
  and every action it advertises (the reporter's list is the input; the
  dispatch observable is the oracle), perform it and judge it as above.
  Printed: nodes, actions, landed, **refused** (an advertised action that
  is refused is a failure: that is T99.8's member), and undecodable ids.
  The global "nothing outside the subtree changed" clause is not asserted
  (a `SelectMenu` row's Click correctly closes its popup); R8's fixture
  keeps its own clause, the "Delete everything" count at 0. Fixtures it
  lacked (rule 16): a row half out of its scroller with a control under
  the clipped half, a row wholly scrolled away, a control covering a row's
  centre.
- **Fix.** `Event::Action { node: u32, action }` has no row, and `Event`
  is 16 B in the firmware, so it does not grow. A new pass entry, gated on
  `std` and `a11y`, starts the activation walk at `(owner, Some((row,
  template node)))`, as the key path's `activation_redirect` with `inner`
  does (`pass.rs:1944–1970`), and `Session::a11y_action` decodes an arena
  id (`observe`'s encoding, `1<<63 | node<<44 | row<<12 | template`) to
  it. **Nested instances** encode a path, not a row
  (`Named::Row { row: None }`), and cannot be decoded: they are refused,
  and the gate prints them as undecodable, bounded by a count it states. A
  hidden node is refused. No screen-point press remains.
- **Binary and features** (rule 9): `crates/fulgurite-winit/tests/
  a11y_tree.rs` or a new shell test, with `a11y` (off by default), its
  allowance line named.
- **Plant** (`build`): `click_for_platform`'s centre press restored for
  arena ids (red on the half-visible row, by node and action).

**T99.8 — a disabled node advertises no action: R-n-shell-3 (Q6).** After
T99.7.

- **Red.** A button with a handler, disabled by a rule: disabled true,
  **Click advertised**, not handled, 0 presses. T99.7's gate reports it as
  "refused" on every disabled control in the catalogue, once the catalogue
  holds one of each kind disabled (rule 16: it holds none today).
- **The premise, settled.** Dispatch refuses **every** action on a
  disabled node and below it, `ScrollPage` included
  (`pass.rs:1311–1314`, `disabled_at`, which walks the ancestors), and
  ScrollIntoView is not routed at all. So "keep the scrolling actions" (the
  first draft) would advertise exactly what dispatch refuses.
- **Fix (Q6 (a)).** `inherit_disabled` (`crates/fulgurite/src/observe.rs:
  144`) removes every action from a disabled node and its inherited
  descendants, not only Focus. Under Q6 (c) instead, dispatch honours
  `ScrollPage` on a disabled scroller, with its own red (a disabled
  scroller's page request refused today) and its own matrix cell, and only
  that action stays advertised.
- **Gate.** T99.7's gate, refusals 0; `crates/fulgurite-shell/tests/
  disabled.rs` extended to the whole action set, both ways (a disabled
  `Slider` advertises no Increment; an enabled one does). The test becomes
  `a11y`-gated if it is not already; its allowance line is added.

### M99b — shaping beyond one script and visible characters (beside M99a)

The shaper is `crates/fulgurite-text/src/lib.rs`; the stack's face choice,
Basic's prepare step and the no-shaping set are
`crates/fulgurite-shell/src/text.rs`. **M98/T98.6's lesson applies**: a
rule two paths must agree on is one predicate in core's `fulgurite::text`
(as `ends_line` is), called by both. **Rule 20 applies**: core has no
unicode dependency, and `unicode-properties`, `unicode-script` and
`unicode-segmentation` reach the tree only through rustybuzz under
`shaping`, not the default window graph; `unicode-properties` 0.1.4 has no
Default_Ignorable_Code_Point and no Grapheme_Extend. The tables are
generated into core from a pinned UCD file; those crates are
dev-dependencies, as oracles. **Order inside the group:** T99.11 before
T99.9's Basic half (on Basic, a joiner kept in its base's face is still
drawn by fontdue until default-ignorables draw nothing).

**T99.9 — a cluster is shaped in one face: R-n-text-2.**

- **Red.** System stack, Complex, 32 px: र्‍य (ra, virama, ZWJ, ya)
  shapes to faces 5, 5, 0, 5 and glyphs `[52, 81, 51]` against one face's
  `[209, 51]`; क्‍ष `[25, 81, 59]` against `[183, 3, 59]`; lam with ZWJ
  `[1389]` against `[3, 5337]`; A then U+20DD from face 9 puts carets at
  0, 1, 4. **The fixture it lacked** (rule 16, rule 21): the only pinned
  face is `crates/fulgurite-shell/tests/fonts/DejaVuSans.ttf`, and a
  one-face stack never changes face inside a word, so a sweep on it is
  green at the base. The gate runs on an explicit multi-face stack (Noto
  Sans and the system fallbacks `font_coverage.rs:127` names) under
  `FULGURITE_REQUIRE_FONTS`, prints its faces, and asserts as setup that
  R8's three Devanagari and Arabic strings split across faces at the base
  (a floor of three red members, printed).
- **The rule (both of R8's halves).** **(a) Face per cluster:** a
  grapheme cluster takes the first face in stack order that maps every
  character of it (the Pango and HarfBuzz-stack rule). **(b) Caret stops
  per grapheme:** where no face maps a whole cluster (R8's A + U+20DD),
  the cluster is still drawn from two faces, but caret stops and the
  breaker's mid-word fallback are snapped to grapheme boundaries,
  independently of run boundaries. R8's fourth case is green under (b):
  carets at 0 and 4.
- **Fix.** Grapheme boundaries from a table generated into core (rule 20;
  Grapheme_Cluster_Break Extend, ZWJ, SpacingMark, Prepend and the
  Hangul classes, enough for the boundary rule over the stack's scripts),
  used by the shaper's run loop (`shape_paragraph`, `lib.rs:412`) and by
  Basic's prepare step (`FontStack::prepare`, `text.rs:1102`).
  `FaceSource::face_for` (`text.rs:2023`) stays per character; the
  cluster's face is the caller's choice, so the trait does not change.
- **Siblings, with an independent oracle** (rule 4). The strings are
  generated: every code point that does not start a new grapheme after a
  base, **taken from `unicode-segmentation`'s grapheme rule** (a dev-
  dependency, not the predicate's source), after a base of each script the
  stack covers. For each: if some face maps the whole cluster, the glyphs
  equal that face shaping the cluster alone; and in every case no caret
  stop falls inside a grapheme. R8's four strings are named members.
- **Plant** (`build`): the carry-over disabled for variation selectors
  (red by code point).
- **Binary and features** (rules 9, 21): a shell test with `shaping`,
  run by `just dev-shape` under `FULGURITE_REQUIRE_FONTS`, its allowance
  line named.
- **Kill rule K99.9** (rule 19; Basic's per-character path is the
  default). *Arm:* `benches --bin reshape` (Basic) and `benches --features
  shaping --bin textarea -- --shaping complex`; rule 5 with a placement
  control. If it fires, the boundary check moves behind Basic's ASCII fast
  path, which no extending character is on.
- **Checks.** `just firmware-delta` (the table must be dropped from every
  firmware: no core measurer calls it), `just stack`, K2.

**T99.10 — runs split by script: R-n-text-3 (Q2).**

- **Red.** `ComplexText` over Noto Sans Devanagari: किस्त gives
  `[607, 25, 215, 40]`; "Hi किस्त" gives `[25, 67, 60, 81, 40]` for the
  Devanagari; DejaVu: سلام gives `[1390, 5366, 5293]`, "ש سلام" isolated
  forms. The fixture it lacked: one face covering two scripts.
- **Fix (Q2 (a)).** Runs split on direction, face **and script**
  (`unicode-script`, a direct dependency of `fulgurite-text`, which already
  pulls it in through rustybuzz; `fulgurite-text` is only in the graph
  under `shaping`, so K2 does not see it), with Common and Inherited
  resolved to the neighbouring run (a paired bracket to its opener's
  script, otherwise the preceding run's, otherwise the following); each
  buffer is given its script and direction, and `guess_segment_properties`
  (`lib.rs:481`) goes.
- **Siblings.** Only same-direction pairs where the second script needs a
  complex shaper can go red (runs already split on direction; Latin with
  Cyrillic shapes alike under any guess). The gate's words are generated
  from the shaper (a word whose shaped glyphs differ from its cmap glyphs:
  it joins or conjoins), its pairs printed with those red at the base,
  with a floor of R8's two (Hebrew with Arabic in DejaVu; Latin with
  Devanagari in one-face Noto Sans Devanagari, under
  `FULGURITE_REQUIRE_FONTS`). Glyphs are compared in logical order.
- **Plant** (`build`): Common's resolution skipped (red on "Hi किस्त").
- **Kill rule K99.10.** *Arm:* `textarea --shaping complex` (K81a's arm,
  `docs/results-text.md` §K81a) and T98.25's unit-test arm; rule 5 with a
  placement control. If it fires, the task stops for the owner; Q2 (b) is
  the fallback.

**T99.11 — default-ignorable characters draw nothing: R-n-text-4 (Q3).**
Before T99.9's Basic half.

- **Red.** "a", a character, "b" at 32 px against "ab" (38 px): system
  Basic inks U+00AD (+11 px), U+034F, U+200E, U+200F and U+202A–U+202E,
  and widens U+2060–U+2064 by 20 px; system Complex still has U+00AD and
  U+2060–U+2064; DejaVu Basic inks U+2066–U+2069. A kanji with U+E0100
  draws a `?`; the England flag draws seven.
- **Fix (Q3 (a)).** One predicate in core, Default_Ignorable_Code_Point
  generated from the pinned UCD (rule 20), used by Basic's prepare step,
  `face_for` and `substitute` (no `?` for one: `text.rs:2075`), the fontdue
  layout (no glyph, no advance; the three `advance_width.ceil()` pens at
  `text.rs:1225`, `:1662`, `:1909`) and `needs_shaping` (`text.rs:1997`,
  whose range includes U+2060–U+2064 although its doc says the list
  excludes them). Under Complex the shaper's buffer is given rustybuzz's
  remove-default-ignorables flag, so no zero-advance space glyph remains.
  SHY draws nothing anywhere, at a break included (Q3). **Core's
  measurers** (`BakedFace`, `fulgurite/src/font.rs:408`; `BlockMetrics`,
  `cx.rs:426`) are excluded by Q3's recommendation (a firmware path), and
  the gate's domain says so.
- **Siblings, with an independent oracle.** Every code point the predicate
  holds, against the Default_Ignorable_Code_Point list of a second source
  (the UCD file parsed by the test itself, or a dev-dependency crate that
  carries it), held equal; that covers what General_Category Cf misses
  (variation selectors and U+034F are Mn; the Hangul fillers U+115F,
  U+1160, U+3164, U+FFA0 are Lo; U+17B4 and U+17B5).
- **Gate.** Each such character between "a" and "b" inks exactly what
  "ab" inks and advances exactly as far, under Basic and Complex, on the
  system stack (under `FULGURITE_REQUIRE_FONTS`) and DejaVu; printed: code
  points, modes, stacks, mismatches (bound 0). Plant (`build`): SHY
  removed from the predicate (red by code point).
- **Kill rule K99.11.** *Arm:* `benches --bin reshape` (Basic's
  per-character path), rule 5 with a placement control; `alloc_gate.rs`'s
  text rows unchanged from the base. If it fires, the check moves behind
  the ASCII fast path.
- **Checks.** `just firmware-delta`, K2.

**T99.12 — line breaks agree with and without bidi: R-n-text-5.**

- **Red.** Pinned DejaVu, 16 px, Complex: "אbc", LF, "def" is 38 px tall
  with "d" on line 1; with CRLF, 57 px and line 2. Complex without RTL and
  Basic with it: 38 px, line 1. `crates/fulgurite-shell/tests/line_ends.rs`
  says CRLF "must break once, on every measurer" and tests only left to
  right (rule 16).
- **The family is wider than CRLF.** Bidi class B is U+000A, U+000D,
  U+001C–U+001E, U+0085 and U+2029; `ends_line`
  (`fulgurite/src/text.rs:45`) is LF, CR, VT, FF, NEL, U+2028 and U+2029.
  With an RTL character present, U+001C–U+001E start a bidi paragraph and
  `break_and_place` breaks a line no measurer breaks.
- **Fix.** Paragraphs are taken from `ends_line` (with CRLF merged), not
  from the bidi info's paragraph list (`lib.rs:345`); each is given to the
  bidi info as its own paragraph, so no other class B character breaks.
- **Siblings** (rule 15). `line_ends.rs` already sweeps every BMP scalar
  left to right; the same sweep runs with an RTL character present, on
  every measurer, holding height and line numbers equal to the left-to-
  right run.
- **Gate.** That sweep, red at the base on CRLF and U+001C–U+001E. Plant
  (`build`): the CRLF merge reverted.

**T99.13 — a line reorders only its own levels: R-n-text-1.** A cost, with
its kill rule. **After T98.25**, which builds the arm and the counter.

- *Arm.* T98.25's unit-test module inside `fulgurite-text/src`, on a text
  of **many lines** (at least 100 at 16 KB, printed): a Latin line
  repeated plus one Hebrew letter, 16 to 256 KB. Base per R8: 2.26 to
  90.48 ms (×2.89 at the last doubling) against 1.75 to 29.50 ms without
  the Hebrew letter.
- *The count.* The clone is inside unicode-bidi 0.3.18, which a counter in
  `fulgurite-text` cannot see. The count is defined as a model: level
  entries copied = the levels' length added at each `visual_runs` call
  (whole text at the base), verified once by counting allocations around
  one `visual_runs` call. At the base it reads ≥ 50× the text's bytes on
  the many-line arm, against a bound of 2×.
- *Fix.* `BidiInfo::visual_runs` clones the whole text's levels
  (`unicode-bidi-0.3.18/src/lib.rs:546–561`); ParagraphBidiInfo clones the
  paragraph; L1 is private there. So L1 (from the public
  `original_classes`) and L2 are written here over a scratch slice of the
  line's levels the shaper keeps; `place_line` indexes `levels[b]` by
  absolute byte (`fulgurite-text/src/lib.rs:654–656`), and the offset moves
  with the slice.
- *Gate in `just ci`.* The modelled count at most 2× the text's bytes,
  printed beside the bound; a differential against `visual_runs` over
  generated strings of every bidi class, equal runs and levels.
- *Kill rule K99.13.* `textarea --shaping complex` and T98.25's unwrapped
  arm, rule 5 with a placement control; `alloc_gate.rs`'s Complex rows
  unchanged from the base (the scratch is reused).

**T99.14 — one advance rule for Latin under both modes: R-n-text-6 (Q9).**

- **Red.** System stack, 16 px, "The quick brown fox jumps over the lazy
  dog" plus a space and א (or an emoji, U+0301, 。): 40–41 of 44 earlier
  carets move, by up to 22.12 px; the caret before "dog" goes from 327.0
  to 305.52. Measure and paint agree, so no gate sees it (rule 15).
- **What is load-bearing.** Basic is phase 0 by rule
  (`shell/src/text.rs:1472–1488`, M81/T81.8): fontdue's own 1× bitmap,
  "so no golden can move". Subpixel phases on Basic would move every golden
  and up to triple `RASTERISED`.
- **Fix (Q9 (c)).** The three ceiled pens (`text.rs:1225`, `:1662`,
  `:1909`, swept mechanically: every `advance_width` read in the file goes
  through one function) keep fractional advances for **measurement and
  carets**; each glyph's **placement** is rounded to a whole pixel at
  phase 0. Caret error from rounding is at most 0.5 px; goldens and the
  raster path do not change.
- **What remains.** The fontdue path does not kern and the shaper applies
  GPOS kerning, so carets still differ by accumulated kerning. The gate
  compares with the shaper's `kern` feature off; kerning's residual on the
  catalogue's strings is measured and printed per string, and recorded in
  `docs/results-text.md` as the known difference between the modes.
- **Gate** (rule 15). Every catalogue label's string, and the string with
  one shaping-triggering character appended, under Basic and under Complex
  without kerning: carets before the appended character equal within
  0.5 px plus ε (the rounding bound), printed. Run under
  `FULGURITE_REQUIRE_FONTS`.
- **Kill rule K99.14.** `benches --bin reshape` and `textarea --shaping
  basic`, rule 5 with a placement control; `RASTERISED` over the
  showcase's frames unchanged from the base (no new phase). If it fires,
  Q9 (b).

### M99c — what a swap keeps (beside M99b)

**T99.15 — a refused swap starts nothing, boot jobs included:
R-n-reload-1 (Q4).**

- **Red.** A probe cdylib whose boot returns one job that **counts its
  runs inside the job** (as R8's probe did), and a loader that boots two v1
  sessions and swaps to a build where the second program does not exist:
  swapped false, "no window program 9", the job ran **1** time (want 0).
  Two shapes, both red: a program with no spawner of its own (the pool,
  installed by `Local::unlent`, `session.rs:876–879`) and a program with
  one (installed inside `Program::host`, `program.rs:1928–1931`, which
  spawns the held jobs at once through `Host::set_spawner`,
  `shell/src/lib.rs:2022–2041`). The fixture it lacked (rule 16):
  chain-app's boot returns no jobs.
- **Subscriptions are a green control, not a red.** They start in
  `diff_subscriptions` at the end of `after_update` (`hooks.rs:674`), on
  the first pump, and a refused swap's sessions are never pumped. The
  task asserts that, so a later change that starts them at boot goes red.
- **Fix (Q4 (a)), for a swap boot only.** `Session::boot` with saved state
  (the swap) reaches a `Program::host` variant that holds the boot's jobs
  and installs **no** spawner, neither the program's nor the pool; the
  spawner is installed in `Session::start_carried`, **above** its early
  return for an empty carried list (`session.rs:1525–1528`), which the
  loader calls only after every session accepted (`reload/src/lib.rs:
  1173–1180`). A fresh boot (`Reloader::open`, `reload/src/lib.rs:
  1104–1107`, which never calls `start_carried`; the winit crate opens
  windows through it, `winit/src/lib.rs:1910`; and the ~15 direct boots in
  `fixtures/reload-host/src/main.rs`) keeps today's behaviour, so no
  window opened from a hot build is left without a spawner.
- **Gate.** chain-app gains a boot job, so `refused_swap_reissues_nothing`
  counts its runs (red today), in both spawner shapes; the accepted swap
  runs it exactly once; a fresh open runs its job too (the B2 control).
  Plants (`build`): the pool installed in a swap boot again; the program's
  spawner installed in `Program::host` for a swap boot again; each red by
  shape.
- **Docs.** `swap_all`'s rustdoc ("starts nothing") becomes true as
  written; `Session::start_carried`'s doc says it installs the spawner;
  `docs/step4-hot-reload.md`'s swap section names boot work.

**T99.16 — an adopt tells the session what an open tells it:
R-i-platform-3.** Reopened by R8 §5 with a headless red.

- **Red.** A program with `on_theme` and a palette-driven page, its theme
  in a `#[reload(fresh)]` field: the page reads (255,255,255) at boot,
  (15,18,26) after a dark theme event, (255,255,255) again after a swap.
  R8's probe mirrored `swap_step` by copying it, which compares a copy
  with itself (rule 15); this task's red drives the loop's own handlers.
  The held-modifiers half is shown by the same harness (Ctrl held through
  the snapshot, a swap, then a key: the program sees no Ctrl) or recorded
  `not-reproduced`.
- **Why.** `swap_step`'s adopt (`crates/fulgurite-winit/src/lib.rs:1976–
  1986`) sets the waker, and scale, size and insets only if the slot has a
  window; the theme is posted only at open (`:3326–3331`), modifiers only
  at open and after R (`:3420`).
- **Fix** (rule 15). A window-state snapshot (waker, scale, size, insets,
  the last theme the slot saw, the held modifiers `slot.input.mods`) is
  taken from the slot, and one function tells a session that snapshot;
  `swap_step`'s adopt and the open path both call it. The slot keeps the
  last theme it saw (from `window.theme()` at open, every `ThemeChanged`,
  and the one held under the panic screen, `theme_held`), since X11
  answers `None` later.
- **Gate.** The loop's own open and swap handlers driven headlessly, with a
  recording `Session` (each trait method forwards and logs; T98.4's
  wrapper lists the methods) and a snapshot provider in place of a window;
  the window-state calls each received are compared, and must be equal.
  Plus the theme and modifiers cases. Plant (`build`): `swap_step`'s adopt
  calls `set_scale` and its siblings directly again (red, by the missing
  method's name).
- **Docs.** `docs/plan-review-fixes-7536906f.md`'s row cites the fix
  beside this ledger's.

**T99.17 — the watcher follows what the build reads: R-n-reload-2 (Q5).**

- **Red.** A probe calls `hot::watch` on a temporary crate and counts build
  requests per write: `src/lib.rs` 1 (control); an `include_str!`'d
  `src/shader.wgsl` **0**; `build.rs` **0**; `Cargo.toml` **0**
  (`crates/fulgurite-winit/src/lib.rs:3964–3977`). The fixture it lacked:
  `fixtures/hot-window`'s WGSL is inline (`SWATCH`).
- **Fix (Q5 (a)+(b)).** Watches are **registered** so that excluded
  directories never get one: the crate's root non-recursively, and each
  child but `target/` and dot-directories recursively, re-registered when a
  new top-level directory appears (a recursive watch on the root would put
  an inotify watch on every directory under `target/`, and the fallback
  build directory `dir.join("target").join("reload")`, `:3930–3933`, is
  inside it). Path dependencies, from `cargo metadata` once at start, are
  watched the same way; for a workspace member that includes the framework
  crates, and a build after editing one is refused by the ABI stamp, which
  is intended and said in the doc. After each build, every path in the
  build's dep-info that lies outside those directories (an `include_str!`
  outside the crate) is added.
- **Gate.** The probe as a committed test, red today on three of four:
  a watched write answers **at least one** request (one write may raise
  several events); for `target/` and `.git/`, write there, then write a
  watched sentinel, wait for the sentinel's request under a hang ceiling,
  and assert no request arrived before it (inotify keeps order per
  descriptor). Binary: a winit test with `--features hot`, its allowance
  line and the `just ci` step that builds it named. `just
  hot-window-drive`'s GPU leg gains a `.wgsl` file read through
  `include_str!`, edited during the drive.
- **Docs.** `book/src/hot-reload.md` ("every time you save a source file")
  and `docs/plan-window-reload.md`'s watch description say what is watched.

**T99.18 — a refused shader is reported: R-n-reload-5.** Read only:
**shown red first, or `not-reproduced`.**

- **Red.** `just hot-window-drive --gpu` with the copy's `SWATCH` edited
  to invalid WGSL: the bar is not up after the swap and
  `app.reloads.error` is null. `FULGURITE_GPU_BAD_SHADER` (debug only)
  gives the same refusal without editing source, as a second showing.
- **Fix.** `swap_step` discards the refused count (`let _refused`,
  `crates/fulgurite-winit/src/lib.rs:2014`), as `resume_backend` does at
  open (`:305`). After a swap, a refusal goes into the reloader's
  `warning` (the bar), one line naming each refused shader
  (`Backend::set_shaders` answers the names, or the backend is asked for
  them), and `app.reloads` reports the count. **At the first install**
  there is no reloader and no bar: the refusal goes through the window's
  diagnostics hook (M98/T98.34, which exists for this) and, where a
  reloader exists, into `app.reloads`; never to the bar.
- **Siblings.** `#[must_use]` does not bring `set_shaders` under T98.10's
  consumed-answer check (its set is four dispatch entries and the
  functions that return their answers, and `let _refused = f()` passes
  rustc's lint). `Backend::set_shaders` is added to that check's function
  set in the same commit, with a plant (`build`) that restores `let
  _refused` in `swap_step`.
- **Gate.** The GPU leg's injection, red today; the bar up, then cleared
  by a later valid edit; a first-install refusal reaching the hook.

**T99.19 — the ABI stamp outside this layout: R-n-reload-4 (Q10).**

- **Red.** The build script run against a registry-shaped copy: the three
  source hashes read one constant, `d33862ee25aae9a5`, and the lock `none`;
  inserting a variant into the copy's `Cmd` leaves the output identical
  (`crates/fulgurite-reload/build.rs:263–296`).
- **Fix (Q10 (a)).** The hashing and layout logic moves into a module the
  build script includes (`#[path]`), so a test target can run it; a crate
  whose `src/` is missing, or a lock not found, prints a `cargo:warning`
  naming it, and its stamp field reads a distinct "unhashed" value that the
  stamp's report shows. The version field still refuses a version bump.
- **Gate.** A test of `fulgurite-reload` running the module over a
  registry-shaped temporary directory (the warning and the field), and the
  workspace-shaped control moving the core hash on a one-line edit; its
  binary named.
- **Docs.** The stamp's rustdoc and `docs/step4-hot-reload.md` name the
  limit.

**T99.20 — what a boot cannot recover from is written: R-n-reload-3.** S4,
a doc gap (R8's skeptic: no stated contract is broken).

- **Red.** A probe build whose boot recurses: the loader aborts with exit
  134, "has overflowed its stack". Recorded in the commit body; no gate,
  since the fix is prose.
- **Fix.** `docs/step4-hot-reload.md`'s "What is not recovered" list
  (line 204) gains a stack overflow and a boot that never returns, in a
  hot swap as in any handler; the book's "a refused or panicking build
  leaves the old one running" says "panicking", not "failing". Booting on
  a helper thread is not built (§5).

### M99d — gates and limits that count what they claim, and the tail

**T99.21 — the churn gates bound the growth per frame: R-n-gates-1 (Q7,
Q11).**

- **Red.** (a) A never-evicted map entry per distinct text run on the GPU
  renderer: 4,770,816 B warm, 5,885,972 B after (1.234×, bound 2×), ok;
  (b) the same on the face painter: canvas 1.405×, GPU 1.222×, ok. R8's
  skeptic: 64 B a frame 1.235×, ok; 280 B a frame 1.988×, ok. The bound is
  twice the whole warm heap (`crates/fulgurite-shell/tests/churn.rs:70`,
  `FACTOR`; the GPU's at `crates/fulgurite-wgpu/tests/churn.rs:75`),
  dominated by capped stores; the gates count **requested live bytes**
  (`shell/tests/churn.rs:37–63`).
- **Fix.** After the warm-up (longer than any store's cap, rule 10), a
  second window at least as long as everything before it, so a doubling of
  any store present at its start falls inside it; k ≥ 8 samples of the live
  heap across it; **the slope is a least-squares fit**, printed with the
  samples beside the bound in bytes a frame. The ratio stays printed as
  information.
- **Bound (Q7), written before the run: 16 B a frame** (a quarter of the
  64 B plant, and a store that grows 16 B a frame for a day of 60 fps
  holds 83 MB, which is the scale worth catching). If the clean tree's
  slope reads above it on either renderer, quiet or under synthetic load,
  the task stops for the owner rather than moving the bound.
- **Plants:** **one heap allocation per frame** (a `Box<[u8; 64]>` pushed
  into a list, or a `String` key in a map, as R8's leaking map had), so
  the growth is linear in any window and not stepped by a table's
  doubling: canvas `build` tier, GPU `slow` tier, each red by name with
  its slope.
- **With T98.16 (Q11 (a)).** If T98.16 has not landed when this task
  starts, this change is made inside T98.16 (same two files) and the row
  cites T98.16's commit; otherwise it lands on its own and re-runs T98.16's
  glass plant with one small allocation a frame.

**T99.22 — `check_static_plants.sh` reads a dependency's checks:
R-n-gates-2.** Very likely closed by T98.7.

- **Red, already shown.** T98.7's `220c7ece` records it: `static: dep`
  whose `dep` runs an unplanted check read "0 with neither" before the
  change. Its plant is `static-check-unplanted-dep`, and the check reads
  the recipe closure from `just --dump`'s graph
  (`scripts/check_static_plants.sh:37–52`).
- **This task** runs that plant red and the tree green in one session, and
  runs **R8's own shape** (a plain `static: dep` that `just --dry-run
  static` lists first). A dependency spelled on a continued line may be
  added as a second case, but it is not R8's. If both hold, **the row
  closes `fixed` citing `220c7ece`** in a ledger commit, and no code
  changes. If either fails, it is fixed here with its own plant.

**T99.23 — retired claims are read in every comment form: R-n-gates-3.**

- **Red.** A retired phrase as a trailing `//` comment, a `/* */` block and
  a `#[doc = ...]` attribute in `crates/fulgurite/src/hatch.rs`: each run
  reports 0 claims; the `///` control is refused
  (`scripts/check_retired_claims.py:58`, its pattern matches a line
  starting with `//`).
- **Fix, two readers, neither a regex for one more spelling** (rule 3).
  Non-doc comments (`//`, trailing, `/* */`, nested) are read through
  `scripts/lib/rustsrc.py`, the lexer `check_doc_identifiers.sh` uses
  since M43/T43.2, which lexes strings and chars so a `//` in a literal is
  not a comment. Doc text (`///`, `//!`, `/** */`, `#[doc = ..]`, `#![doc
  = ..]`, `#[cfg_attr(x, doc = ..)]`, `concat!` in a doc) is read through
  the parsed index (`tools/source-index`, syn), which sees every doc
  attribute exactly; the check moves to `just scans` for its doc half.
- **Gate.** Plants, one per form, each red by its form: trailing, block,
  nested block (`static`); `#[doc = ..]`, `#![doc = ..]` and `cfg_attr`
  doc (`build`, with the index). **The good-input direction** cannot be a
  plant (the runner scores a plant that stays green as a failure): a `//`
  inside a string literal carrying a retired phrase is placed in a real
  source the baseline reads (or the check gains a `--selftest` mode over
  canned input), so the baseline's green is the good-input showing.

**T99.24 — no plant's EXPECT matches its check's green output:
R-n-gates-4.**

- **Red.** `locks-stale.sh`'s EXPECT is `benches-competitive`, which
  matches the green line `lock ok: benches-competitive`.
- **Fix, the family** (rule 17). `scripts/selftest/run.sh` keeps each
  baseline check's output **after its `$ <command>` line**
  (`run.sh:123–124`; the plant path already skips to `=== check output
  ===`, `:171`), and before a plant runs, its EXPECT is matched against it;
  a match is refused as "plant X: EXPECT matches the green output". Every
  tier the runner runs. A plant with `run_check`, whose mode differs from
  the baseline's, is matched against its own unplanted run in that mode;
  the `live` tier, which `run.sh` does not run, is out of scope and said
  so.
- **Fix, the member.** EXPECT becomes `lock STALE: benches-competitive --`
  (`scripts/check_locks.sh:36`).
- **Gate.** The refusal shown red on the unfixed `locks-stale`, the whole
  static tier green after it; the runner's own self-test gains a plant
  whose EXPECT matches its baseline.
- **Members it will find.** Build-tier EXPECTs include generic patterns
  (`differs`, test-name-shaped regexes) and `cargo test`'s green output
  prints `test <name> ... ok`, so more than one member is likely; each is
  filed `R-n-close-<n>`, under Q12's cap for M99d (10).

**T99.25 — a GIF's frames charge what they hold: R-n-shell-2 (Q8).**

- **Red.** A 1×1 GIF at 23 B a frame, limit 16 MiB: 1,000,000 frames peak
  at 33,397,386 requested bytes (1.99× the limit); 4,000,000 frames grow
  the high-water mark by 239,964,160 B (14.3×), and decode answers Ok
  (`crates/fulgurite-shell/src/image.rs:484`, `decode_gif`). The committed
  red runs at a small limit (64 KiB), so a few thousand frames suffice.
- **Two quantities.** `image_decode.rs`'s counter is **requested** bytes
  per thread (`:258–300`), which R8's 1.99× is; the 14.3× is the process
  high-water, which includes the allocator's minimum chunk (32 B on glibc
  for a 4 B frame). The bound is stated on requested bytes, and the charge
  adds allocator rounding as a documented constant.
- **Fix (Q8 (a)).** The charge is **computed, not measured**: pixel bytes,
  plus `frames.capacity() × size_of::<Vec<u8>>() + delays.capacity() × 4`
  (the vectors double, and the peak during a reallocation holds both),
  plus the per-allocation minimum per frame. A file whose charge exceeds
  the limit answers `TooLarge` naming its frame count.
- **Gate.** The many-tiny-frames case in `crates/fulgurite-shell/tests/
  image_decode.rs`: requested bytes over a decode at most the limit,
  printed beside it, at a frame count chosen to sit just past a doubling;
  a file one frame over the charged limit refused.
- **Docs.** `docs/results-images.md`'s "bounded by the limit" states what
  the limit charges and that it is requested bytes plus a stated rounding.

**T99.26 — a long GIF's times in `u64`: R-n-shell-4.**

- **Red.** A library answering 6,600 frames of 655,350 ms: debug panics
  with "attempt to add with overflow" in open
  (`crates/fulgurite-shell/src/video.rs:244–276`). R8's release mis-seek
  (frame 13 for 152) is shown only by a model of the old arithmetic with
  `wrapping_add`, recorded in the commit body; the gate is the debug
  showing.
- **Fix.** Delays are summed in `u64`; the published `duration_ms` and
  position (public `u32` fields) saturate; the seek works in `u64`.
- **Gate.** That library as a test: open succeeds and a seek to
  100,000,000 ms lands on frame 152.

**T99.27 — a wheel compares the offset in use: R-n-core-1.**

- **Red.** A `Repeat` of 50 labels at 20 px in a 100 px host, wheeled to
  the end (raw 900), the count set to 3: one wheel of 10 answers handled
  **true** with nothing moved; the second answers false
  (`crates/fulgurite/src/repeat.rs:1124–1130`).
- **Fix.** The arm compares the target with the offset in use (the clamp
  M27/T27.10 applies where the offset is read), and writes the target. The
  key arm already uses the used offset; `Repeat` has no `Reveal` or
  `ScrollPage` arm.
- **Siblings.** A matrix column (T98.0's matrix), "consumed means moved",
  whose domain comes from sending each event kind, as the matrix already
  does: after a member's content shrinks below its viewport, a consumed
  `Scroll` (and `ScrollPage`, `Reveal` where a member answers them) must
  change the painted offset. Each member's setup is asserted (its
  content's extent is below its viewport after the shrink, printed), with
  `Repeat` and `ScrollView` as a floor; a `ScrollView` whose content cannot
  be shrunk in the catalogue gets a fixture that can.
- **Plant** (`build`): the raw-offset comparison restored (red by member).
- **Checks.** Core: `just firmware-delta`, `just stack`.

**T99.28 — `dialog.rs` says what it opens: R-n-shell-5.** Read only:
**shown first.**

- **Red.** `crates/fulgurite-winit/src/dialog.rs:1` opens "Platform file,
  colour and font pickers"; `Dialogs` has `open_file`, `save_file` and
  `pick_folder` only. The showing is the public items listed beside the
  sentence in the commit body.
- **Fix.** "Platform file and folder pickers". The crate counts beside it
  stand (R8's skeptic: they cite T15.11).

## 3. Order and closes

| Group | Tasks | Depends on | Closes on |
|---|---|---|---|
| M99d | T99.21–T99.28 | Q7, Q8, Q11, Q12; first, beside M99a; T99.21 with T98.16 (Q11); T99.27 reads T98.0's matrix | `just ci-verify` |
| M99a | T99.0–T99.8 | Q1, Q6, Q12, Q13; first, beside M99d; K99.1's arm before T99.1; T99.0 before T99.1; T99.1 before T99.2 and T99.3; T99.7 before T99.8; T99.0 reads T98.8's catalogue and T98.11's setters | `just ci-verify` |
| M99b | T99.9–T99.14 | Q2, Q3, Q9, Q12; beside M99a; T99.11 before T99.9's Basic half; T99.13 after T98.25 | `just ci-verify` |
| M99c | T99.15–T99.20 | Q4, Q5, Q10, Q12; beside M99b; T99.16 reads T98.4's `Session` wrapper; T99.18 reads T98.10's check and T98.34's hook | `just ci-verify` |

**When M99 starts (Q11).** After M98's last close, which is also M99's K2
base (§0), except two tasks: T99.21 lands inside T98.16 if T98.16 has not
landed, and T99.22 is a verification of T98.7's commit that changes no
code and may run at any time. M99d goes first because its tasks are gates
the others are judged by (the runner refusal, the churn slope) and three
are small; M99a beside it, since three of R8's six S2s are its. **M99b
does not wait for M99a**: T99.0 compares frames within one session and
cannot tell whether a shaping change moved a frame across commits (the
goldens do that), so the first draft's reason was wrong; M99b waits only
for T98.25 (T99.13) and M98's close. M99c needs T98.4, T98.10 and T98.34,
all in M98.

Closes may share one record when each group's last commit is an ancestor
of the green run's commit; each queue entry cites its record's SHA. Before
each close's `just ci-verify`, CI's display is fresh (rule 12).

**Where this plan departs from R8 §3's grouping, and why.**

- **Themes A and E are one group** (M99a): both are a report checked
  against what it reports on (rule 14), and T99.0 and T99.7 are the same
  shape of gate.
- **R-n-text-1 and R-n-text-6 are in M99b**, beside theme B: they live in
  the same two files, and T99.14's sweep of the pens shares T99.11's.
- **R-n-core-1 and R-n-shell-5 are in M99d** as the tail; R-n-shell-2 and
  -4 are there because they are theme D's "the limit counts the wrong
  quantity".
- **T99.0 and T99.7 close no finding alone.** They are the family gates
  for R8 §3 A and E, and the red showing for their members.

## 4. Questions for the owner — Q1–Q13 DECIDED

**All thirteen were DECIDED 2026-12-08 by the owner, each as
recommended**; the alternatives below are kept as the record of what
was declined.

Asked 2026-12-08, each with a recommended answer and what changes
otherwise. Q6, Q8 and Q9 were revised by the plan's review (§6); Q13 was
added by it.

| | Question | Recommended | If otherwise |
|---|---|---|---|
| Q1 | Does the agent's journal report what the host draws for a node (the focus ring, including its suppression under an overlay and its colour) and ink past a node's box, so that its damage covers every pixel the frames changed? And are the drive harness's focus-move actions re-judged by `ui.regionHash` over the ring? | **(a) Yes to both** (T99.0–T99.3): the damage regions' own doc says what an agent sees is what a frame would redraw, and the window was right in every R8 case | (b) The contract is narrowed to "a node's own paint, within its box": the journal's module doc and every doc citing `ui.lastDamage` say so, T99.0's oracle excludes the ring and ink past the box (printed as excluded), R-n-agent-2 and -3 close `decided-against`, and the harness keeps `visible=False` with the narrowed contract as its reason |
| Q2 | Shaping runs split by script (UAX #24, `unicode-script` as a direct dependency of `fulgurite-text`, which pulls it in already under `shaping`)? | **(a) Yes** (T99.10): one face covering two scripts is the bundled DejaVu stack and every one-face `ComplexText` | (b) The limit is documented ("one face, one script per run") in `docs/results-text.md` and `ComplexText`'s rustdoc, and R-n-text-3 closes `decided-against` |
| Q3 | What do default-ignorable characters draw, and on which measurers? | **Nothing on the stack's paths** (no glyph, no advance, no `?`), **SHY included even at a break**; core's `BakedFace` and `BlockMetrics` are excluded (a firmware path; baked faces carry no such characters), stated in the gate's domain | "SHY shows a hyphen at a break": T99.11 adds that to the breaker, both modes, with its own gate. "Core's measurers too": a generated table on a firmware per-character path, priced against K4. "The face decides": R-n-text-4 narrows to the `?` and the advance |
| Q4 | May a refused swap run the new build's boot jobs? | **(a) No** (T99.15): a swap boot holds its jobs and installs no spawner until every session accepted; a fresh open is unchanged | (b) The rustdoc is narrowed to "starts no carried work"; a boot's side effects run on a refused swap, and the book says so |
| Q5 | What does the hot watcher follow? | **(a) + (b): directories registered child by child, skipping `target/` and dot-directories, plus path dependencies from `cargo metadata`, plus every dep-info path outside them after each build** (T99.17). (a) alone misses an `include_str!` outside the crate; dep-info alone needs a first build before it knows anything | (a) alone, with the outside-the-crate limit documented; (b) alone, re-read after each build, with the first build triggered by any write under `src/`; (c) narrow the book to "a `.rs` file under `src/`" |
| Q6 | What does a disabled control advertise? Dispatch refuses every action on a disabled node and below it, scrolling included (`pass.rs:1311–1314`) | **(a) Nothing** (T99.8): a disabled node and its subtree advertise no action, which is what dispatch does | (b) Keep advertising, and the platform tree's rustdoc says a disabled node's actions are refused; T99.7 records them as refused by design. (c) Dispatch honours `ScrollPage` on a disabled scroller (a dispatch change with its own red and matrix cell), and only that is advertised |
| Q7 | The churn gates' bound? | **A least-squares slope over a second window, k ≥ 8 samples, bounded at 16 B a frame written before the run** (T99.21); if the clean tree reads above it, the task stops for the owner | A whole-heap ratio below 2× (say 1.1×), which still lets a slow leak through over any fixed frame count; or the slope with another bound |
| Q8 | Is a GIF's bookkeeping charged against the decoder's limit? | **(a) Yes, computed from the vectors' capacities plus a per-allocation minimum**, on requested bytes (T99.25) | (b) A cap on the frame count; (c) `docs/results-images.md` narrows "bounded" to pixel bytes and the row closes `decided-against`; (d) frames in one contiguous buffer, a public API break (D4 allows it) leaving no per-frame bookkeeping |
| Q9 | Under Complex, one typed character can move every earlier caret by up to 22 px, because Basic ceils each advance and the shaper does not. Make them agree? | **(c) Fractional pens for measurement and carets on the fontdue path, placement rounded to whole pixels at phase 0** (T99.14): goldens and the raster path do not move, caret error at most 0.5 px; kerning's residual (fontdue does not kern) is measured and recorded | (a) Subpixel phases on Basic: every golden moves and `RASTERISED` can triple (Basic is phase 0 by M81/T81.8's rule); (b) record the jump as a cost of Complex in `docs/results-text.md`, and the row closes `measured` |
| Q10 | The ABI stamp outside this repository's layout? | **(a) A `cargo:warning` and an "unhashed" stamp field** (T99.19); publishing is out of scope (M92's D10) | (b) Each hashed crate gains a build script exporting its own hash through `links` metadata, which works from a registry and adds a build script to core (no binary bytes, some build time) |
| Q11 | When does M99 start, what is its K2 base, and is R-n-gates-1's fix made inside T98.16? | **After M98's last close, which is M99's K2 base** (named in AGENT.md's M99 entry then); **T99.21 inside T98.16 if T98.16 has not landed**; T99.22 at any time | M99 interleaves with M98's remaining groups, its base is `a78486f0` and every crate M98 adds reads as M99's, and its tasks rebase over M98c's changes |
| Q12 | Stop rule: how many **new** `R-n-close` members before a group stops fixing new ones, closes, and re-plans the rest? | **10 for M99a, 10 for M99d, 5 each for M99b and M99c.** T99.0 and T99.7 enumerate the catalogue against pixels and dispatch for the first time, and T99.24 scans every tier's EXPECTs at once, where several generic patterns are likely members | A lower cap re-plans sooner; a higher one lets a group run long. Either way R8's 28 are fixed in their groups |
| Q13 | T99.1's hand-written containers: a paint-own hook required on `Node` (every firmware's vtables gain an entry, priced against K4), or signing such a container by its whole subtree (which re-baselines `just widget-drive`'s 4.0× bound for the demos inside Surface, Veil, Split, Collapsible, the choosers and `ScrollView`)? | **The hook**, if it fits K4 (550 B a task); if it does not, the task stops and the owner chooses between a K4 exception for it and the subtree signing with a new drive bound | The subtree signing from the start, with the drive's bound re-baselined and AGENT.md's per-action damage figures re-measured |

**Rulings after building, 2026-12-09 (the owner).**

- **Q9 re-ruled: (i).** Q9 (c)'s premise, that goldens and the raster
  path would not move, is false on the fontdue path (§7, T99.14): fontdue
  places a glyph at `floor(ceiled pen + xmin)`, so carets on fractional
  pens sit on their glyphs only if glyphs are placed at `round(pen) +
  floor(xmin)`. T99.14 is built that way: carets and placement on
  fractional pens, every Basic text golden re-blessed with the reason,
  the measured box kept ceiled; glyph bitmaps and `RASTERISED` unchanged.
  *Reversed for one-line runs by M104/T104.14 (the owner, 2026-12-28):
  their box is the pen (`docs/results-text.md` M104/T104.14).*
- **Q13 confirmed as built.** T99.1's observe-only
  `Painter::elides_children` stands in place of the required `Node` hook
  (§7).
- **T99.9's `FaceSource::face_for_cluster` (provided, `None` by default)
  is accepted**, though the plan said the trait would not change (§7).

## 5. What this plan does not do

- **No whole-repository review next.** R8 §6 lists what is still unread;
  the next round is chosen when M99 closes.
- **No regex widened by one more spelling** (M98 rule 3). T99.23 moves its
  check onto the existing lexer and the parsed index instead.
- **No new crate in core or the default window graph** (rule 20).
- **No growth of `Event`** for a row action (T99.7): a new pass entry
  instead.
- **No boot on a helper thread** (R-n-reload-3): `Program` holds `Rc`, and
  a stack overflow in any handler kills a non-hot window the same way.
- **No locating the stamp's crates through cargo** (R-n-reload-4), unless
  Q10 is answered (b): publishing is out of scope (M92's D10).
- **No visible hyphen at a soft break** (Q3), and no subpixel phases on
  Basic (Q9).
- **No change to what the reload bar or the panic screen report to the
  journal**: both are host-drawn over every session and checked by their
  own live drives (T99.0's stated blind spot).

### Known open, not in scope

These stay open and are listed so they are not lost.

- **R-g-close-55:** an Android activity relaunch hangs the window, because
  winit drops the destroy event. Owner decision pending since M92.
- **R-h-platform-2:** open; no Mac to show it on.
- **R-g-desk-6's other half:** Wayland, minimised and Windows are open
  (M94c split it).
- **R8 §6's unread list**: `transport.rs`, the selector parser and
  `explain`, the shadow oracle in `hooks.rs`, the caret and hit testing
  past clusters, `vector-text`, `Repeat`'s paint and handler past the
  clip, nested arenas, live `@fills` and `@media` (open since M64b), the
  video job's stop-and-seek race, a real AT-SPI bus, R7's seams 3 and 5.
- **From M98 §5:** a `request_device` failure on an accepted adapter is a
  silent `None`; no widget publishes a caret or selection; `ui.fill` posts
  a Backspace press without its release; one unreproduced `W1005`; `just
  gpu-parity` cannot share its display.
- **K84b:** `fulgurite-video` stays deferred until the GStreamer
  development libraries are installed.

## 6. What the review of this plan found (2026-12-08)

Two adversarial reviewers read the draft and the code each task names:
(A) whether each red showing and gate can go red, at `a78486f0`; (B) the
mechanisms against the code, and completeness, at `06969cc2` (T98.7–
T98.11 landed). None built anything. **63 findings: 10 blocking, 40
should-fix, 13 nits (A: 6, 23, 5; B: 4, 17, 8). All 63 applied in place;
none rejected.** Five pairs reported one problem twice (A1/B6, A8/B7,
A9/B8, A17/B16, A22/B19); each pair's corrections were merged. Every
claim about the code a correction rests on was re-read at `06969cc2`
before it was applied (B1's `program.rs:1925–1931`, B3's
`pass.rs:1311–1314`, B2's `Reloader::open`, B17's phase rule at
`text.rs:1472–1488`).

**Blocking.**

- **A1 (with B6), T99.0:** the first plant dropped `shadow_color` from a
  hash that has none at the base and does not exist after T99.1. Now: the
  plants remove the journal's prologue call, or `shadow_look`'s colour from
  the shared prologue, both valid on the closed tree; the field-list plant
  belongs to K99.1's fallback only.
- **A2, K99.10/.11/.13/.14:** `showcase-shaped` is a cascade row and
  `showcase` is not an arm; neither runs the shaper. Now: `textarea
  --shaping basic|complex`, `reshape`, T98.25's arm, `alloc_gate.rs` rows
  unchanged from the base, each with a named placement control (rule 19).
- **A3, K99.1:** `grid` attaches no agent and "10%" named no quantity. Now:
  `benches --bin agent` is extended first (containers with shadows and
  borders, `ScrollView`s), and the bound is journal instructions per frame
  ≤ base × 1.10 beyond the larger spread.
- **A4, T99.9:** "the base's face when it maps it" could not turn R8's
  A + U+20DD case or the sweep green. Now: a cluster takes the first face
  mapping all of it, and caret stops snap to graphemes where none does;
  the fourth case is green under the second half.
- **A5, T99.9:** a sweep on the one pinned face can never split a word
  across faces. Now: an explicit multi-face system stack under
  `FULGURITE_REQUIRE_FONTS`, asserting three red members at the base.
- **A6, T99.21:** a 64 B entry in a table grows the heap only at doublings,
  so a two-window slope can read 0 or double, and the bound derived from it
  inherits that. Now: one heap allocation a frame as the plant, a
  least-squares slope over k ≥ 8 samples in a window as long as all before
  it, a bound of 16 B a frame written before the run, and a stop if the
  clean tree reads above it.
- **B1, T99.15:** a program with its own spawner spawns the boot's jobs
  inside `Program::host`, before `unlent`, and the gate used exactly that
  spawner. Now: a swap boot reaches a `Program::host` variant that installs
  no spawner at all; jobs are counted inside the job; both spawner shapes
  are red cases.
- **B2, T99.15:** moving the install into `start_carried` would leave every
  fresh hot open (`Reloader::open`, the reload-host fixture) without a
  spawner, and `start_carried` returns early when nothing is carried. Now:
  only a swap boot defers; the install sits above the early return; a
  fresh open is a green control.
- **B3, T99.8 and Q6:** dispatch refuses every action on a disabled node,
  scrolling included, so "keep scrolling" advertised what is refused. Now:
  Q6 (a) is "nothing", with (c) a dispatch change of its own.
- **B4, T99.9 and T99.11:** a unicode crate in core reaches the default
  window graph (K2), and `unicode-properties` has no
  Default_Ignorable_Code_Point. Now: rule 20, tables generated into core,
  the crates as dev-dependency oracles, K2 in both tasks' checks.

**Should-fix.**

- **A7, T99.0:** one frame's damage against "before and after" mis-scores
  steps that present several frames. Now: damage since a cursor, pumped to
  idle under the fake clock.
- **A8 (with B7), T99.0:** a property perturbed where it draws nothing
  proves nothing; `shadow_look` needs `rich-style`; the cost was counted
  from the wrong number. Now: a base sheet making each property visible, a
  per-property floor of ≥ 1 pixel-changing step, the feature set printed,
  and sampling (one per kind) decided up front from 54 setters × ~81 kinds.
- **A9 (with B8, B29), T99.2:** the record missed colour, width and radius;
  the field is `focus_ring`; `TreeMut` carries none of it; `"focusRing"` is
  no region the harness knows; the 7 `visible=False` actions were selected
  by spelling; an overlay's suppression changes the ring. Now: a
  non-optional ring field on `TreeMut` from the driver's own function, the
  full key, a harness region, each action judged by `ui.regionHash`, and
  the overlay step in T99.0.
- **A10, T99.4:** the fallback branch could not pass the gate. Now: both
  branches have gates.
- **A11, T99.5:** membership taken from answering the reveal. Now: an
  independent floor (scroll-advertising nodes, `ScrollView` both axes,
  `Repeat`, `DataGrid`); a silent member fails.
- **A12 (with B13), T99.6:** a replay compares only codes and `handled`;
  no method list exists; a `&str` match is never exhaustive; three routers.
  Now: the red is length and post-replay palette; one `const` table, held
  to the three routers' arms by an index test, with a plant.
- **A13 (with B14), T99.7:** a `bool` is no receiver; landing differs per
  action; the global side-effect clause refused correct behaviour; the
  floor contradicted the bound; `a11y` unnamed; `Event` must not grow;
  nested ids cannot be decoded. Now: the consumed set as observable, an
  exhaustive per-action oracle, refusals counted as failures, a new pass
  entry from `activation_redirect`'s shape, undecodable ids printed.
- **A14, T99.9:** the floor was the predicate's own source. Now:
  `unicode-segmentation`'s grapheme rule as the oracle.
- **A15, T99.10:** coverage-generated pairs are mostly green on the defect.
  Now: words that join or conjoin, red pairs printed, R8's two as a floor.
- **A16, T99.11:** rustybuzz keeps a zero-advance glyph unless told; the
  Cf floor misses Mn and Lo ignorables. Now: the remove flag is set, ink and
  advance are compared, and the floor is a second DICP source.
- **A17 (with B16), T99.13:** the copy is inside the crate, invisible to a
  counter; a one-line text passes the bound at the base; 0.3.18 has no
  per-line slice entry. Now: a modelled count verified once, an arm of
  ≥ 100 lines, L1 and L2 written over the slice with a differential.
- **A18, T99.14:** the 0.5 px bound ignored kerning. Now: compared with
  kerning off, the residual measured and recorded.
- **A19, T99.15:** a counting spawner may not see the boot's spawns; the
  subscription half had no red. Now: counted inside the job; subscriptions
  are a stated green control (B23).
- **A20, T99.16:** a gate calling the shared function twice compares it with
  itself. Now: the loop's own handlers with a snapshot provider, and a
  plant restoring `swap_step`'s direct calls.
- **A21, T99.17:** a timed negative and an unnamed feature. Now: ≥ 1 for a
  watched write, a sentinel ordering for the excluded ones, `--features
  hot` and its step named.
- **A22 (with B19), T99.18:** `#[must_use]` does not reach T98.10's set.
  Now: `Backend::set_shaders` joins the check's function set, with a plant.
- **A23, T99.19:** no test runs a build script's code. Now: the logic moves
  into a module the script includes, tested from a test target.
- **A24, T99.23:** a must-stay-green case cannot be a plant. Now: a real
  source the baseline reads, or a `--selftest` mode.
- **A25, T99.24:** the baseline log starts with the command line. Now:
  matched after it; `run_check` and the `live` tier said.
- **A26 (with B20), T99.25:** requested bytes versus high-water; vector
  doubling. Now: the bound is on requested bytes, the charge is computed
  from capacities plus a rounding constant, at a 64 KiB limit; Q8 (d)
  added.
- **A27, rule 9:** feature-gated binaries lacked their names and allowance
  lines. Now: each task names its binary, features and allowance; the
  system-stack cases run under `FULGURITE_REQUIRE_FONTS` (rule 21).
- **A28, family gates:** T99.9, .10, .11, .12 and .27 had no plants. Now:
  one `build` plant each, red by member.
- **A29, T99.27:** the column's shrink setup unasserted. Now: per member,
  with `Repeat` and `ScrollView` as a floor.
- **B5, T99.1:** a required hook costs every firmware; the prologue must be
  `#[inline(always)]`; `check_fill_paint.sh`'s plant moves. Now: all three
  in the task, the hook priced against K4 (Q13).
- **B9, T99.3:** one ink function for retention and the journal; T99.3
  needs T99.1. Now: both.
- **B10, T99.1:** subtree signing breaks the widget drive's 4.0× bound.
  Now: not a free fallback; Q13.
- **B11, T99.4:** no post-frame hook exists. Now: a required `AgentHost`
  method over its 14 impls.
- **B12, T99.5:** reveal cannot name a row and `Repeat` does not answer it.
  Now: said, the trap computed as `reveal_edited` does, the method's doc
  changed, and `Repeat` filed if shown red.
- **B15, T99.12:** U+001C–U+001E break with bidi on. Now: paragraphs from
  `ends_line`, and the BMP sweep with an RTL character.
- **B17, T99.14:** the phase-0 rule is load-bearing. Now: Q9 (c),
  fractional carets with whole-pixel placement, recommended.
- **B18, T99.17:** exclusions at registration, not at events; path
  dependencies include the framework; dep-info is exact outside the
  crate. Now: child-by-child registration, the stamp's refusal stated, and
  Q5 recommends (a) + (b).
- **B21, §0:** `a78486f0` predates M98b–d. Now: M99's K2 base is M98's
  last close.

**Nits.**

- **A30:** the canvas churn plant is `build`, only the GPU one `slow`.
- **A31, T99.22:** R8's shape is a plain `static: dep`. Now run as such.
- **A32, T99.26:** the "release half" was not a release showing. Now a
  wrapping model in the commit body, and the gate is debug.
- **A33, T99.0:** `KNOWN` keyed by (step, kind); the oracle runs at scale 2.
- **A34:** `alloc_gate.rs` rows are "unchanged from the base" (rule 19).
- **B22, §3:** M99b does not need M99a. Now beside it.
- **B23, T99.15:** subscriptions start on the first pump. Now a green
  control.
- **B24, T99.23:** doc attributes through the parsed index, not another
  pattern. Now.
- **B25, T99.24:** the command line, and more members likely. Now: matched
  after the command; Q12's M99d cap raised to 10.
- **B26, T99.9:** needs T99.11 first on Basic, and a kill rule. Now: both
  (K99.9).
- **B27, T99.11:** core's measurers. Now: excluded under Q3, stated.
- **B28, T99.27:** `Repeat` has no reveal arm. Now said; the domain comes
  from sending each kind.
- **B29:** folded into A9's correction above.

**The draft's eight uncertainties, as the review settled them.**

1. T99.0's cost: thousands of steps; sampling one per kind is decided up
   front.
2. T99.1: 65 hand-written `impl Node`; the hook costs every firmware (K4);
   the fallback breaks the drive's bound (Q13).
3. T99.5 and T99.7: neither host entry exists; both are added under T98.4's
   guard, and neither grows `Event`.
4. T99.9–T99.11: no unicode crate may enter core or the default graph;
   tables are generated (rule 20).
5. T99.13: unicode-bidi 0.3.18 has no per-line slice entry; L1 and L2 are
   written here.
6. T99.14: phase 0 is load-bearing; Q9 (c).
7. T99.15: subscriptions start on the first pump; boot jobs spawn inside
   `Program::host` when the program has a spawner.
8. T99.18: a first-install refusal goes to the diagnostics hook
   (T98.34), never the bar.

## 7. What building found

- **T99.22 (R-n-gates-2) changed no code.** T98.7's `220c7ece` had
  closed it: R8's own shape (a plain `static: planted-dep` whose recipe
  runs an unplanted check, which `just --dry-run static` lists first)
  reads "68 checks ... 1 with neither", by name, and the tree "67 checks
  ... 0 with neither", in one session.
- **T99.22's second case found R-n-close-1** (1 of Q12's 10 for M99d):
  a dependency on a continued line (`static: \`, then `    planted-dep`)
  was followed, but its name was read from the text as a command and
  refused, so the accepting direction failed. The bodies are read from
  `just --dump` too now, and `check_static_plants.sh --selftest` (in `just
  static`) holds both directions on canned justfiles, since a plant that
  must stay green cannot be a plant.
- **T99.28's sibling sweep found the same sentence twice more**:
  `book/src/platform.md` ("File, colour and font pickers") and T15.11's
  entry in `docs/plan-capabilities.md`, whose record is kept as written
  with a note beside it.
- **T99.24's runner refusal is its own self-test's**, not a plant's:
  `scripts/selftest/runner_selftest.sh` (in `just selftest`) runs
  `run.sh --plants DIR NAME` over two canned plants, one whose EXPECT
  matches its check's green line and one by name, since the runner cannot
  plant into itself. A `run_check` plant whose mode is red unplanted (the
  mode is the plant: `fonts-hidden`, `gpu-hidden`) is matched against the
  baseline's green output, and says so. Over the static tier's 127 plants
  the refusal found `locks-stale` alone; over the build and slow tiers'
  checks (the last full run's baselines, and the six checks it had no
  baseline for, run by hand), one member, filed R-n-close-2.
  Re-running that plant found R-n-close-3: its local was made before
  the branch that was to keep it to sibling-bearing levels, so it grew
  the single-child column too, which M97's sweep alone could see.
- **T99.23's good-input direction is a `--selftest` mode** over canned
  source (`python3 scripts/check_retired_claims.py --selftest`, in `just
  static`): a phrase in a string literal and a raw literal is not read,
  and one in each comment form is. The workspace holds no `#[doc = ..]`
  attribute at all, so the index half's setup is asserted on the
  comment-form docs it skips (39,732, floor 5,000) and its forms on a
  fixture in the test itself.
- **T99.27's sibling was `Repeat::scroll_into_view`**, the reveal
  `Select` and `DataGrid` call: it measured "already in view" against the
  raw offset too, so a row shown in a shrunken list answered moved. Both
  read the offset in use now, and `repeat_scroll.rs` holds both. The other
  wheel takers (`ScrollView`, the choosers, `DataGrid`, `Menu`, the file
  picker, `TextArea`) clamp what they store, so their comparison has no
  raw value to miss. The column's floor assertion found the catalogue's
  repeater (2 rows in 60 px) and scroller (one line) had nothing to
  scroll, so the sweep gives both something first. No fixture outside
  the catalogue was needed: its `ScrollView` shrinks in place. The
  `Reveal` row stays the reveal column's.

- **T99.0's gate lives in `fulgurite-shell`, not `fulgurite-agent`**
  (`crates/fulgurite-shell/tests/damage_covers.rs`): it judges the window
  through the real path (`Local::from_host`, `Session::frame`,
  `Session::agent_frame_done`, `Host::render`), which only the shell has,
  and it needs a face (`fonts`) for any text property to move a pixel. It
  runs **every node** of each kind, not one per kind (2,000 steps a chunk,
  about 22 s for all fifteen tests). Its first run had eight properties
  that changed no pixel anywhere, so the gate proved nothing about them:
  the session rendered with no face (`Canvas::with_font` now), the
  catalogue's root keeps no main-axis room (`justify-content`), no
  catalogue container wraps (`row-gap`), `align-self` needs the core's
  `margin` feature, and the pinned stack has one face (`font-weight`,
  exempt). A small fixture of its own (`Extra`) holds the three layouts.
  **Its settle asks `Session::more_deferred`** as the window loop does:
  without it, a step stopped on a frame that had left an overlay's focus
  move for the next, and the next step's pixels carried it, which read as
  a menu bar's miss until the frame that would have followed was pumped.
  **A wheel over the catalogue's `ScrollView` cannot show its thumb**: the
  content's move damages the whole viewport, which holds the thumb, so
  R-n-agent-1's thumb shows only where the content does not move. The
  fixture's own scroller (a box smaller than its content) does: its
  thumb is drawn in the text colour, and `color on scrollview` misses
  320 px at the thumb before T99.1. Its wheel step is held to have
  scrolled (40 px). `KNOWN` holds 869 members at the base, keyed (step,
  kind, scale): 35 closed by T99.1 alone, 155 by T99.3 alone, 597 only
  by both (a container's shadow is neither signed nor inked before
  them), and 82 by T99.2; attributed by running the gate with each fix
  applied alone and together.

- **T99.1 adds no `Node` hook, which Q13 (1) recommended** (a paint-own
  hook, required in every build and priced against K4). It answers the
  same question with a **provided `Painter::elides_children`, only with
  `observe`**: `ops::paint_child` paints nothing when the painter asks,
  and the journal paints each container through its real `paint` into a
  list that asks. Every derived container and every hand-written one
  paints its table children through `ops::paint_child` (the two other
  `paint` calls in the widget crates, `field.rs` and `hatch.rs`, paint
  the same node, not a child), so each container signs exactly what it
  draws itself, `ScrollView`'s track and thumb included, with no
  per-type body to write or forget. A container that painted a child
  another way would sign that child too: more damage, never less. The
  cost lands only where the journal is linked: **+0 B** on all seven
  firmwares (`just firmware-delta 04688fe3`), no vtable entry. K99.1
  holds at the edge (1.109x the base against 1.10x plus the base's 6.6%
  spread; `docs/results-agent-cost.md`). **This is a departure from the
  owner's Q13 answer and is flagged for confirmation.** Its plant
  (`damage-covers-container-paint`) removes the elided paint call and is
  red on `border-width on card`. T99.1 alone also opened one member, the
  pull-to-refresh's text colour, whose ink lies past its container's box
  and which T99.3 closes; it is in `KNOWN` for the commit between.

- **T99.3 found its own first build wrong, and the gate as T99.0 left it
  could not show two of its three mechanisms.** The first build cut a
  repeater's changed rows by the repeater's *new ink*, which is what it
  draws now, so a row that stopped drawing (hidden, moved by a margin)
  was cut to nothing where it had been: a regression, since the old
  rule cut by the box. Rows are drawn under a clip of the repeater's
  box, so they are cut by that (`Geom::shown`, old and new). Neither it
  nor the row-ink union could fail on T99.0's fixtures: the catalogue's
  repeaters fill their boxes, where every band changes together and
  covers any spread; a `Label` row paints no shadow at all; and every
  shadow step had a 2 px offset, which crosses a row's shadow into the
  next band, where it is the repeater's own and damages the whole node.
  So the `Extra` fixture gained a two-row repeater of derived `Cell`s in
  an 80 px box (and one `Cell` in the table, so the property steps reach
  the kind), and `box-shadow:spread` moves with no offset. Three plants
  hold the three mechanisms (`damage-covers-ink-is-box`,
  `-row-ink`, `-row-clamp`). `cmd_ink`'s match names every `Cmd`
  variant, so a new drawing command must say what it inks.
- **And the live widget drive found what the gate is built not to see.**
  T99.0's contract is one way, so `497ae718` passed it while taking a
  node's ink without the clips it pushes around its own commands: a
  repeater materialises rows past its box and clips them, so a change
  of its own paint reported its whole window. `just widget-drive` read a
  dragged DataGrid's thumb at **8.06x** its box and a Select's keyboard
  walk at **5.93x** (bound 4.0), under every leg. `ink_from` now cuts each
  command by the node's own clip stack, both read 1.00x again, and the
  gate holds the other direction for this one mechanism: a long,
  scrolled repeater whose own paint changes damages nothing outside its
  box (0 px²; 14,000 px² under the injection, plant
  `damage-covers-ink-clip`). Over-reporting in general stays the drive's
  to bound. **`just check`'s live `shader-drive` then found the second
  bracket**: a shader's `Cmd::Shader`/`ShaderEnd` cuts its fallback to
  its rect as a clip does, and an animated view's damage read 1.29x its
  box, 48,576 px outside it. Core's `display::bracket` answers both kinds
  under its own `shader` cfg, and `ink_from` reads it (0.77x, 0 px
  outside, every leg).

- **T99.2's three departures.** (1) `ui.lastChange`'s answer gains an
  entry kind (`"focusRing"`, no `index`), and **the agent's JSON has no
  wire version to move**: the plan's "if the answer's shape changes, the
  wire version moves" has nothing to apply to, and every consumer
  (`harness.py`'s `mine`, which reads `index` with a default of -1, and
  the agent's tests) accepts an entry without one. (2) The drive
  harness's `"focusRing"` region is **not built**: each of the seven
  `visible=False` actions is now judged by the harness itself (a ring
  change over the widget fails the declaration by name, printed "focus
  ring: N change(s) over the widget ... (bound 0 for visible=False)"),
  and the live drive measured 0 for every one, so no action re-declares
  `visible=True`, and a region with no user would be a declared
  attribute nobody reads. (3) `TreeMut::of_root` takes the ring as a
  fourth argument rather than a field set afterwards, so every call site
  (55: the session, which passes `driver::focus_ring_of`'s answer, and
  benches and tests, which draw no ring and pass `None`) had to say.

- **T99.4's method is `AgentHost::frame_to(&mut self, &mut Agent) ->
  bool`, required, over 19 impls, not 14**: 18 test hosts in
  `fulgurite-agent/tests` and the shell's `Live`, whose body is the
  session's own (`journal_frame`, which `Session::agent_frame_done` now
  calls too), so the window's agent and a harness's are fed by one
  function. `TestApp` hands its agent the host's frame at `new` and after
  every `input.*` step, never after a query (a frame handed after a query
  answers the next `ui.lastChange` with nothing). The two `protocol.rs`
  hosts borrow a shared fixture and answer `false`: they are branch (b)'s
  real members. Branch (b) keeps `ui.lint` (its sheet findings do not
  need a frame) and writes a `trace.absent` entry in place of
  `ui.lastChange` and `ui.lastDamage`; `Trace::collect_host` takes the
  answer as a fourth argument (an API break).

- **T99.5 adds no `Session` entry**: the window's agent reaches the host
  through `Live`, an `AgentHost`, so the new entry is `Host::reveal`
  (public, the body `reveal_edited` had, which now calls it) and a
  provided `AgentHost::reveal` answering `None`, as `paste` and `compose`
  do, which `Live` implements guarded (`run_guarded`). `pass::reveal`
  takes the rect to show (`None` is the node's own), so a row is revealed
  by naming its repeater and the row's bounds; that is the plan's "cannot
  name a row" settled without a new pass entry. **The sweep found
  R-n-close-4** (1 of Q12's 10): `Repeat` had no `Event::Reveal` arm, so
  `#list > %2` and the grid's `#grid > %4` answered unreachable; it has
  one now, and `docs/reveal-decision.md` §4's exclusion is struck. A
  `DataGrid` arm forwarding to its rows was built and removed: an
  injection deleting it left the sweep green, because a grid row's
  container is the inner `Repeat`, which answers first. The catalogue's
  `ScrollView` is 0 px tall laid out bare and still advertises a scroll;
  the sweep gives it 10 px, since nothing can be shown in no box.

- **T99.6 was shown red, not `not-reproduced`**: R8's palette case,
  recorded, held one step (the click), and the fix holds two and replays
  dark. The table (`fulgurite_agent::METHODS`, 43 rows) has four classes,
  not two: `Query`, `Step`, and the window's `WindowQuery` and
  `WindowStep` (`app.close`, `app.quit`), since the window answers
  `app.windows` and its peers before the session is asked and "steps that
  a headless replay refuses" would have mis-classed nine queries.
  `dispatch_input` routes its first decision from the table: a name it
  does not hold is unknown, and a window's method is refused by name.
  `app.repaintAll` is a query: it asks for the frame already drawn. The
  index test is `tools/source-index/tests/methods.rs` in `just scans`
  (43 routed: 30 agent arms, 8 agent comparisons, 9 window arms, 1
  window comparison), with the plant `methods-unlisted-route`.

- **T99.7's pass entry is `pass::activate_row`** (`std` and `a11y`),
  `activation_walk` factored out of `dispatch_at`'s pass 2 so both run one
  walk; the window's route is `Host::activate_row`, which `Session::
  a11y_action` reaches inside the guard after checking the row against the
  tree it publishes (shown, enabled, advertising Click), so
  `tests/session_guard.rs` classes `a11y_action` Guarded under `a11y`
  (Unreached without it). The oracle the plan asked for is
  `Driver::last_consumed`, read by `Host::take_consumed`. **The sweep
  reached the agent**: `input.invokeAction` on a row pressed the row's
  centre too, so a row of `#scroll` pressed `#delete` through the agent as
  through the window; it asks `AgentHost::activate_row` now (provided,
  `None`; `Live` forwards it guarded) and refuses a hidden row by name.
  Fixtures (rule 16): a half-visible row over a control, a row scrolled
  away, a repeater row, a control covering a row's centre, a paragraph's
  second link, and a disabled scroller. The gate's `KNOWN` list holds the
  members it found red that are not R-n-shell-1's: **R-n-close-5** (an
  unwired `Video` seek and `LinkedMarkdown` link advertise their action)
  and **R-n-close-6** (a closed `MenuBar` moves its roving title and
  publishes nothing of it), each removed by its fix; a `KNOWN` entry that
  lands fails, as one naming no advertised action does. The catalogue is
  laid out 800 x 6000 here: at 2600 px tall 77 of its 137 nodes were
  hidden, so the domain lost every widget past the fold.

- **R-n-close-5's family is the five `out.unwired` reporters** in
  `fulgurite-widgets` (`Button`, `Toggle`, `Video`, `LinkedMarkdown`,
  `Select`), held in the gate's `unwired` fixture, each left unwired.
  The list is read by hand; `unwired_family_is_the_fixture` holds the
  fixture to it through `stats`, not to the source. The `Video`'s own
  Click is gated on its play button's `on_click` too, though the gate
  judged that one landed while unwired: Default is judged by the consumed
  set, and the video's root consumes its Click whether or not a handler
  runs. That judge is the plan's, and is a limit for any widget that
  consumes an activation it cannot serve.

- **T99.8's catalogue leg disables the root** (`Kind("Ui")`), not every
  node: a catalogue with every node disabled (`Any`) read 45 actions
  advertised before the fix, as the root-only one did, but stayed green
  under an injection that kept a self-disabled node's actions, since each
  node there is also under a disabled parent. The self case, a control
  disabled by its own rule under an enabled row, is `disabled.rs`'s
  `a_disabled_control_advertises_no_action` (a button and a slider, both
  ways), where that injection is the plant.

- **T99.12's paragraphs end at `ends_line`'s class-B members only** (LF,
  CR, NEL, U+2029; a CRLF once), not at every character `ends_line`
  names: VT, FF and U+2028 end a line inside a paragraph, as UAX #9 has
  them, so a direction set before a line separator carries past it.
  Each paragraph's levels are a `ParagraphBidiInfo` over its own text,
  which reads no class B inside it as a split, so U+001C–U+001E break
  nothing. A paragraph with no right-to-left character in a bidi text
  builds no levels (all level 0, what none lay out). The allocation
  gate's right-to-left row counts a `ParagraphBidiInfo` now: 10
  allocations a run, where the base's `BidiInfo` cost 12.

- **T99.11's tables are generated by `scripts/gen_ucd.py`** from pinned
  extracts of the Unicode 17.0.0 UCD in `crates/fulgurite/ucd/` (each names
  its upstream file and sha256), into `crates/fulgurite/src/ucd.rs`; 17.0.0
  because it is the oracles' version (`unicode-segmentation` 1.13.3,
  `unicode-properties` 0.1.4, `unicode-script` 0.5.8 in the lock). The
  oracle for `Default_Ignorable_Code_Point` is the pinned file parsed by
  `crates/fulgurite/tests/ucd.rs` itself (every scalar, 4,174 members).
  **The gate's domain is that file, not the predicate**: a domain taken
  from the predicate left the plant (SHY dropped from the table) green,
  since a dropped member is never tried. On fontdue's path an ignorable is
  laid out as a control character (a tab for the soft hyphen and U+200B,
  whose line-break class allows a break after them; NUL, UAX #14's CM, for
  the rest), which fontdue gives no glyph and no advance. **The shaper's
  rustybuzz flag is not used**: rustybuzz's list is HarfBuzz's and older
  than the UCD's (U+180F, the Hangul fillers, the Khmer inherent vowels and
  the reserved members were drawn), and a mark among them merges into its
  base's cluster, where no flag or cluster test can find its glyph. So an
  ignorable reaches rustybuzz as itself only when it changes how its
  neighbours shape (the joiners, U+034F, the variation selectors, the tag
  characters), and as U+200B otherwise, and its own glyph is drawn as
  nothing whatever rustybuzz made of it. A bidi control is held to the same
  glyphs as a set and the same width, since an override reorders what
  follows it, which is its job. `needs_shaping`'s range is cut to match its
  doc (U+2060–U+2064 now go to the shaper under Complex).

- **T99.9's trait did change, by one provided method** (the task said
  `FaceSource` would not): `FaceSource::face_for_cluster`, answering `None`
  by default, which the shell's `FontStack` overrides. The faces the
  characters of a cluster are given need not include the one that maps the
  whole: on the reference stack A is the primary's and U+20DD the symbol
  face's, and only the CJK face maps both, so a choice among the
  characters' own faces left R8's fourth string in two faces (and 1,008
  sweep members wrong, the Japanese voicing marks among them). Rule (a) is
  the first face **in stack order**, which only the stack knows. Not an
  API break: a source of one face has nothing to choose.
- **T99.9's grapheme table is the whole of UAX #29**, not the subset the
  task named: `Grapheme_Cluster_Break` (all fourteen values),
  `Indic_Conjunct_Break` (GB9c, which र्‍य and क्‍ष need) and
  `Extended_Pictographic` (GB11), generated by `scripts/gen_ucd.py` from
  pinned extracts as T99.11's are. `fulgurite::text::grapheme_end` equals
  `unicode-segmentation` on 7,643,136 strings (every scalar before and
  after 22 rule contexts in the first two planes, `a` beyond), 0 wrong;
  GB9c disabled reads 1,822 wrong.
- **T99.9's caret rule (b) holds on the shaper only.** Basic's caret stops
  stay per character, since fontdue lays out and reports one per glyph;
  Basic is held to rule (a) through `prepare` (every glyph of a cluster a
  face maps is placed from that face), which the sweep checks beside the
  shaper. A cluster whose characters change direction (a mark newer than
  `unicode-bidi`'s tables, U+10EFA reads AL after a Latin base) is merged
  into its first character's unit and placed in its order.
- **T99.9's gate leaves two of `font_coverage.rs`'s faces out**
  (`wqy-microhei.ttc` and `NotoEmoji-Regular.ttf` are not on the reference
  machine) and adds `NotoSansMath-Regular.ttf`, which `FALLBACKS` lists;
  the plant reads red on a Hebrew letter with a variation selector (its
  glyph `[(2, 96)]` against Noto Sans Hebrew's `[106, 96]` alone), not on
  a CJK base, whose face maps no selector. **K99.9 fired** and holds on its
  written response (`docs/results-costs-m99b.md`).

- **T99.10 keeps `guess_segment_properties`** (the task said it goes):
  each run's buffer is told its script, and the guess now fills only what
  is unset, a run of Common characters alone, in which it finds no script
  either. Removed, the plan was built for an unset script while
  `shape_with_plan` guesses again, which rustybuzz's debug assertion
  refuses; kept, the two agree by construction.
- **T99.10 takes a cluster's script from its first character of a real
  script**, not its first character: UAX #29 joins a spacing mark to the
  space before it (" ः" is one cluster), and the space's Common would have
  put the Devanagari mark in the Latin run. A paired bracket is UAX #9's
  (`unicode_bidi::HardcodedBidiData`), its opener remembered 63 deep as
  BD16 does. The gate's letters are those that start a cluster after a
  space, for the same reason.
- **T99.10's Noto Sans Devanagari maps no Latin letter** on the reference
  machine, so "Hi" draws as `.notdef` there (R8's `[25, 67, 60, 81, 40]`
  is the Devanagari after it, as the review said). The gate still hands it
  Latin text as script A; the red is the Devanagari's. Red at the base:
  344 of 344 DejaVu pairs (15 scripts) and 46 of 46 Noto Sans Devanagari
  pairs; the plant, a run that starts with Common characters never taking
  the next real script, reads red on "(Hi) किस्त" (`[795, 0, 0, 796, 3,
  25, 67, 60, 81, 40]` against `[607, 25, 215, 40]`), a case the sweep's
  words, which start with letters, do not reach.

- **T99.13's arm is one wrapped paragraph**, not many lines: since
  T99.12 each paragraph has its own `ParagraphBidiInfo`, so a text of many
  short paragraphs already copied only each paragraph once a line; the
  quadratic case left was one long paragraph wrapped (470 lines at 16 KB,
  printed). L1 and L2 are ported from `unicode-bidi` 0.3.18's
  `reorder_levels` and `visual_runs_for_line` into the shaper's
  `LineScratch`, held equal to `visual_runs` on 631,116 generated lines of
  all 22 classes and three paragraph levels (0 wrong; L1's trailing reset
  removed reads 208,617 wrong, L2's sequence test made strict 173,032).
  `alloc_gate.rs`' right-to-left row fell from 400 to 320, which the kill
  rule's "unchanged" did not foresee.
- **T99.14 was built on Q9 as re-ruled (i)**, after a first build found
  (c)'s premise false: fontdue places a glyph at `floor(ceiled pen +
  xmin)`, so carets on unrounded pens with placement left alone sat up to
  25 px from their glyphs (the gate's glyph claim reads that, by name).
  Glyphs now go to `round(pen) + floor(xmin)` at phase 0 and the box stays
  ceiled. **Moved:** `basic_placements.rs`' checksums (5,654 of 9,900
  placements, 1 to 6 px left), all 65 showcase `--shot` frames; no
  bitmap and no layout box. **Four tests read a caret as the prefix's
  measured width** (`selectable.rs`, two in `clipboard_shortcut.rs`,
  `text_input_b15.rs`) and `shaping.rs` held the end caret equal to the
  box; each now reads the caret stop, and no widget computes a caret that
  way (they read clusters). **The gate needed a kerning switch**:
  `Shaper::set_kerning` and `FontStack::with_kerning` (on by default),
  since rustybuzz kerns and fontdue does not; kerning's residual is 2.317
  px on the pinned face and 1.280 px on the system stack, recorded in
  `docs/results-text.md`. **K99.14 fired on the first build** (placement
  ×1.303, a second advance read a glyph) and holds once placement rides
  the box's walk (`docs/results-costs-m99b.md`). A Hebrew suffix after a
  string with no strong left-to-right character makes a right-to-left
  paragraph, which moves carets by design; those 52 pairs are skipped and
  counted. M99b filed no `R-n-close` (0 of Q12's 5).
- **T99.15's two shapes start a carried boot's jobs at
  `Session::start_carried`, not at install.** A session from a
  program with its own spawner keeps that spawner owed
  (`Local::from_program_held`), and one without gets its host's pool,
  installed at the same call; a refused swap reaches neither, so its boot
  work never runs. A fresh open (no saved state) installs at once, as
  before.
- **T99.16's headless test drives the adopt and the open, not the
  window's `ThemeChanged` arms.** The slot's last theme is set by both
  arms (the unfailed path and the panic screen's hold); the test reads
  the slot, and the arms are one line each, read rather than driven.
- **T99.17's dep-info case is a synthetic `.d` file**: the test crate is
  not built, so the dep-info a build would write is written by hand,
  naming a file outside every root. The GPU leg is the end-to-end
  showing: its WGSL moved to `src/swatch.wgsl` and the drive edits that
  file, so the leg swaps twice where it swapped once (the store colour
  is its own write). **A `.lss` asks for no build**: every hot session
  reads its sheet live, and the first `just check` after T99.17 failed
  `hot-window-drive`'s `lss` leg ("the .lss edit rebuilt or swapped the
  library", reloads 1 -> 2) because a watcher following every file built
  for it; the watcher's test now writes a `.lss` before its sentinel
  (with the exclusion removed: "an excluded directory or a .lss asked for
  a build: [src/app.lss, src/app.lss]"). A framework crate is a path dependency of an
  in-workspace application, so its edit is now watched and the build the
  ABI stamp refuses is the answer; the book says to restart.
- **T99.18's `Backend::set_shaders` answers lines, not a count**, which is
  an API break (every implementation returns `Vec<String>`), and
  `Gpu::set_shaders` stops printing to stderr so the window's hook is
  the one place a refusal is said. The bar's header for a shader-only
  warning is a new `hot::WARNED`, because `hot::RESET` speaks of kept
  state. The consumed-answer check is a second test in
  `dispatch_answers.rs`, not a fifth entry: `#[must_use]` on an impl
  method is refused by rustc and `Host::set_shaders` shares the name. Its
  walk now also counts `assert_eq!`/`assert_ne!` operands and a `for`
  that binds its item as uses; the ten `dispatch-*` plants stay red.
- **T99.19 hashes the reload crate from its own directory**, which the
  task did not ask: every layout has it, so only the two siblings and the
  lock read `unhashed` from a registry. The workspace's four values are
  unchanged.
- **T99.20's probe is an in-process boot**, `Local::from_program` under
  `Recovering` inside `catch_unwind`, the guard a swap's boot runs under,
  rather than a loader swapping to a probe library: exit 134 either way.
- **M99c filed no `R-n-close`** (0 of Q12's 5).

## Appendix — every finding, its task and its status

<!-- ledger:start -->
| finding | severity | task | status | note |
|---|---|---|---|---|
| R-n-reload-1 | S3 | T99.15 | fixed | `b3630368`: a swap boot makes its spawner and does not install it (`Local::from_program_held`), `start_carried` installs it; `refused_swap_starts_no_boot_work` read the refused copy's boot job 1 run under the pool and 1 under the program's own spawner, now 0 and 0, the accepted swap exactly 1, subscriptions 0 (green control); plants `swap-boot-installs-pool`, `swap-boot-installs-own-spawner` |
| R-n-reload-2 | S3 | T99.17 | fixed | `183078cf`: the crate's directory child by child (`target/` and dot-directories unwatched), its path dependencies from `cargo metadata`, and every dep-info path outside them (`hot::Follow`); a temporary crate's shader, `build.rs`, `Cargo.toml`, path dependency and dep-info file read 0 requests under the base filter, now >= 1 each, nothing from `target/` or `.git/`; the GPU leg edits an `include_str!`'d `swatch.wgsl` (timed out under the base filter, now swapped in 1.20 s); plant `watch-rs-under-src-only` |
| R-n-reload-3 | S4 | T99.20 | fixed | `2e245505`: `docs/step4-hot-reload.md`'s "What is not recovered", `docs/plan-window-reload.md`'s swap and the book name a stack overflow (a probe boot: exit 134, "has overflowed its stack", uncaught) and a boot that never returns; prose only |
| R-n-reload-4 | S4 | T99.19 | fixed | `98e3f871`: `stamp_source.rs` (included by `build.rs`) reads `unhashed` with a `cargo:warning` for a sibling or lockfile it cannot find, and hashes this crate from its own directory; a registry-shaped copy read one constant for all three and lock `none`, now `unhashed` and three warnings; `tests/stamp_source.rs` (registry and workspace controls) |
| R-n-reload-5 | S3 | T99.18 | fixed | `33af71c8`: `Backend::set_shaders` answers the refused shaders' lines; a swap puts them in the warning (the bar, `hot::WARNED`) and `app.reloads.shaders_refused`, an install says them through the diagnostics hook; the GPU leg's invalid-WGSL step read warning None, foot white, count absent, now the bar names `swatch`, count 1, cleared by a valid edit; `dispatch_answers.rs` holds every `set_shaders` answer (plants `shader-refusal-discarded`, `shader-refusal-for-wild`) |
| R-n-agent-1 | S2 | T99.1 | fixed | `b6b2a93f`: a container is signed by its own paint, children elided (`Painter::elides_children`, observe only; §7); T99.0's gate red on 35 members only it closes (`color on scrollview` 320 px at the thumb) and green with them removed; K99.1 1.109x against 22,061 ns, +0 B firmware |
| R-n-agent-2 | S2 | T99.2 | fixed | `94171a25`: the ring is data (`driver::focus_ring_of`), carried by `TreeMut::ring` and recorded as a `"focusRing"` change; T99.0's gate red on its 82 members (Tab chain 35,765 of 85,945 px outside) and green with `KNOWN` empty; the control reports 0 for a ring drawn at width 0 |
| R-n-agent-3 | S3 | T99.3 | fixed | `497ae718`, `338c8d6c`, `802778d1`: damage is the union of the commands' ink (`display::cmd_ink`), each cut by the node's own clips and shader brackets (the live drives read 8.06x and 1.29x before them), rows cut by the repeater's box; T99.0's gate red on 800 members against `b6b2a93f` (spread on card 13,488 of 16,134 px outside) and green with KNOWN holding only T99.2's ring; +0 B firmware |
| R-n-agent-4 | S3 | T99.4 | fixed | `99289068`: a required `AgentHost::frame_to`, called by `TestApp` at `new` and after every `input.*` step; the trace's lint read `[]` and lastChange `changed: []` at frame 0, now `["W1014"]` and #head's content change; a host lending no frame gets a `trace.absent` entry instead of empty answers |
| R-n-agent-5 | S3 | T99.5 | fixed | `36c16f8f`: through the framework's reveal (`Host::reveal`, `AgentHost::reveal`, `pass::reveal`'s rect for a row); `reveal_axes.rs` red at the parent on the horizontal member (steps 0, reachable false, `[150,0,300,40]`) and both rows refused, green on 3 scroll-advertising members and 2 rows; plant `reveal-axes-vertical-only` |
| R-n-agent-6 | S4 | T99.6 | fixed | `eba0660c`: shown red first (R8's palette case recorded 1 step, want 2); `METHODS` classes every method, `note` keeps every step, the header holds the palette, a window's step is refused on replay; `methods.rs` (just scans) holds the routers to the table, plant `methods-unlisted-route` |
| R-n-text-1 | S3 | T99.13 | fixed | `d3f5bd59`: a line reorders its own levels in the shaper's `LineScratch` (L1 and L2 ported), not `visual_runs`' paragraph clone; the model count 470.00 to 7,491.00 entries a byte at the base, 1.00 at the fix (bound 2); differential 0 of 631,116 lines; plant `line-scratch-whole-paragraph`; K99.13 holds (x0.985 to x0.9995), alloc_gate's RTL row 400 -> 320 |
| R-n-text-2 | S2 | T99.9 | fixed | `96d0d843`: a cluster takes the first face in stack order that maps all of it (`FaceSource::face_for_cluster`), and the shaper's caret stops are grapheme boundaries (`fulgurite::text::grapheme_end`, UAX #29 generated from UCD 17.0.0); `cluster_face.rs` red on 21,694 of 23,808 sweep members and R8's four strings, green on all; plant `cluster-face-vs-own-face`; K99.9 fired and holds on its ASCII fast path (x0.962 to x1.017), +0 B firmware |
| R-n-text-3 | S3 | T99.10 | fixed | `9bbba873`: runs split by script (`unicode-script`; Common and Inherited take their run, a closing bracket its opener's), each buffer told its script; `script_runs.rs` red on 344 of 344 DejaVu pairs and 46 of 46 Noto Sans Devanagari pairs, green on all; plant `script-runs-common-unresolved`; K99.10 holds (x1.004 to x1.016), no core change |
| R-n-text-4 | S2 | T99.11 | fixed | `995aa088`: `fulgurite::text::default_ignorable`, generated from the pinned UCD 17.0.0 (rule 20), asked by the stack in both modes; `default_ignorable.rs` red on 4,135 to 4,150 of 4,174 per leg (SHY +12 px, U+2060–U+2064 +20 px, ? for U+E0100) and green on all six legs; plant `default-ignorable-shy-dropped`; K99.11 holds (1.013 to 1.054 inside 5.9%), +0 B firmware |
| R-n-text-5 | S3 | T99.12 | fixed | `ee5cf705`: paragraphs split by the shaper at LF, CR, NEL and U+2029, a CRLF once, each a `ParagraphBidiInfo`; `line_ends.rs`'s right-to-left sweep red on Complex (U+001C–U+001E broke, "a\r\na" broke 2) and green on all four measurers; plant `line-ends-rtl-crlf-split` |
| R-n-text-6 | S3 | T99.14 | fixed | `ccbbdcb6`: Basic carets on the unrounded pen, each glyph at `round(pen) + floor(xmin)` (Q9 re-ruled (i)), the box still ceiled; `latin_advance.rs` red at 25.445 / 20.680 px (pinned / system, R8's pangram), green 0.000 px carets and 0.500 px glyphs over 1,196 / 1,069 compared; plant `latin-advance-ceiled-caret`; kerning's residual 2.317 / 1.280 px recorded in `docs/results-text.md`; Basic goldens re-recorded (5,654 of 9,900 placements, 1 to 6 px), bitmaps and `RASTERISED` unchanged; K99.14 fired and holds with one advance read a glyph (x1.008) |
| R-n-core-1 | S4 | T99.27 | fixed | `3198af30`: the wheel arm and `scroll_into_view` compare with the offset in use; the matrix's consumed column (788 wheel, 780 page cases) red on 2 shrunk-repeater cases before |
| R-n-shell-1 | S2 | T99.7 | fixed | `03e4268c`: a row's Click runs `Host::activate_row`, the pass-2 walk started at the row, after the row is checked against the tree; row 2 half in view pressed #delete 1 and itself 0, now 0 and 1, a row scrolled away answered true and is refused; the agent's row action likewise; the family gate (catalogue 88 actions, rows 26) holds every advertised action to landing; plant `a11y-row-centre-press` |
| R-n-shell-2 | S3 | T99.25 | fixed | `3c8d9d16`: each frame charged at least `ALLOC_MIN` and the answer's vectors their capacities; 40,000 1x1 frames at 64 KiB peak 692,628 requested bytes before, 78,228 after (bound 102,916), 1,025 frames refused |
| R-n-shell-3 | S3 | T99.8 | fixed | `82d59be9`: `inherit_disabled` clears every action on a disabled node and its subtree (Q6 (a)); a disabled button advertised [Click], now [], enabled unchanged; the catalogue disabled at its root advertised 45 actions, now 0; plant `a11y-disabled-keeps-actions` |
| R-n-shell-4 | S4 | T99.26 | fixed | `9c4a234f`: sums in `u64`, published times saturate; 6,600 frames of 655,350 ms panicked in debug, now seek 100,000,000 ms to frame 152 |
| R-n-shell-5 | S4 | T99.28 | fixed | `53c20e8b`: read only, shown by the module's public items (`open_file`, `save_file`, `pick_folder`) beside the sentence; it says file and folder pickers now, as do the book and T15.11's note |
| R-n-gates-1 | S2 | T99.21 | fixed | `479fd604` (inside T98.16, Q11): 16 B a frame by least squares through block troughs; a 64 B box a frame reads 75.9 (canvas) and 78.1 (GPU), red, where the 2x ratio read 1.200x and 1.319x, ok; clean 0.150 and 0.944 |
| R-n-gates-2 | S3 | T99.22 | fixed | `220c7ece` (T98.7): the check reads the recipe closure from `just --dump`'s graph; re-run by T99.22, R8's plain `static: dep` reads "1 with neither" by name (plant `static-check-unplanted-dep`) and the tree "67 checks ... 0 with neither"; no code changed |
| R-n-gates-3 | S3 | T99.23 | fixed | `15bfcdc5`: comments through `rustsrc.py`'s lexer, doc attributes through the index (`just scans`); trailing, block, nested and `#[doc]` read 0 claims before, each red by name now (six plants); `--selftest` holds string literals out |
| R-n-gates-4 | S4 | T99.24 | fixed | `ef34784a`: `run.sh` refuses an EXPECT the check's green output matches (locks-stale refused, then red by `lock STALE: benches-competitive --`); `runner_selftest.sh` red when the refusal is removed |
| R-n-close-1 | S4 | T99.22 | fixed | `64f0e4b1`: bodies read from `just --dump`; `--selftest` accepts a planted continued-line dependency (68 checks, 0 with neither) and refuses an unplanted one by name; the text parse restored reads "1 with neither" on the good case |
| R-n-close-2 | S4 | T99.24 | fixed | `e2e04422`: the EXPECT names the failing wording; 5 green baseline lines matched before, 0 after, the plant red by name |
| R-n-close-3 | S4 | T99.24 | fixed | `fb8e8aa7`: the array in the branch; single-child column 366.4 -> 302.4 B a level under the plant (its green value), red on the two-child column alone |
| R-n-close-4 | S3 | T99.5 | fixed | `953c3d58`: a `Reveal` arm on `Repeat`'s axis; `#list > %2` and `#grid > %4` answered moved false, reachable false, and are revealed now; plant `reveal-axes-repeat-declines` |
| R-n-close-5 | S3 | T99.7 | fixed | `c047c18f`: `Video`, its track and a link advertise an action only with its handler wired (M92/T92.99's rule); the gate's `unwired` fixture read 12 actions, 7 landed, 1 refused, 4 missed, now 6 of 6; plant `a11y-unwired-link-click` |
| R-n-close-6 | S3 | T99.7 | fixed | `d3209338`: the roving title is selected and the bar's active descendant; T99.7's gate read MenuBar Increment and Decrement missed ("File,Edit", nothing selected), now catalogue 82 of 82 with `KNOWN` empty; plant `a11y-menubar-silent-title` |
| R-i-platform-3 | S3 | T99.16 | fixed | `cccb6230`: an open and a swap's adopt both tell a session its window through `tell_window_state` (scale, size, insets, the last theme the slot saw, held modifiers); the loop's handlers driven headlessly told the swap 3 calls against the open's 5, the page (255,255,255) and a key with Mods(0), now equal, (15,18,26) and Mods(2); plant `swap-adopt-direct-calls`; also fixed in M95's ledger |
<!-- ledger:end -->
