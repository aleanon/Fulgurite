# M100 — fixing the review at `fc924cb5`

> **Written 2026-12-09.** The review is `docs/results-review-fc924cb5.md`
> ("R9"), the ninth whole-repository review, run at M99's close. **39
> findings, none refuted: no S0 or S1, 5 S2, 28 S3, 6 S4**; 32 shown by a
> probe, 7 by reading only. This plan fixes all 39 in four groups, each
> closing on its own `just ci-verify`, and carries one task the owner ruled
> into M100 before the review ran: **T98.30's option C** (a `TextArea`
> owns its layout buffers, ruled 2026-12-07). **Q1–Q9 are open** (§4).
> **Nothing is built**, and nothing is built without the owner's go.
> **Base: `fc924cb5`**, the review's commit, which is M99's close
> (`d2dba34f`) plus docs, so no crate differs between them.

## 0. Where it stands

- **The review built nothing.** Its probes are under
  `target/review-probes/r9-*` and are not committed. A task below turns a
  probe into a committed test; the probe is the source of the red reading,
  not the gate. Every probe path below is relative to
  `target/review-probes/`.
- **The appendix is the ledger**, held by
  `python3 scripts/check_review_ledger.py m100` in `just static`, which
  prints its counts by status. All 39 rows are `open`. The script reads
  only the ledger's first table and accepts only ids R9 defines, so
  T98.30's option C, which has no R9 id, has its row in a second table
  after the ledger (`## Appendix`, "Carried from M98"), which the script
  does not read; its status is kept by hand and cited from AGENT.md.
- **What R9 says about M98 and M99:** no fix reopened as written.
  R-o-core-frame-1 is a member of T98.1's family ("every walk that starts
  inside an open modal ends at its root") that T98.1's enumeration did not
  reach: Tab from under a non-modal, non-consuming overlay.
- **The first cause** (R9 §3 theme 1, about 10 findings) is a fix carried
  to one member of its family and not to the rest, and the family still
  enumerated by hand: the Tab walk outside the trap, the tray outside the
  disabled mask, the keyboard outside M57/B25's collapsed-range rule, the
  agent outside T98.6's line-break predicate, `fill` outside paste's Enter
  rule, insert outside `crate::edit`, `StrokedRect` outside the contrast
  walk, `Option` outside the wrapper stack term, the image atlas outside
  T98.26's whole-surface rule, an oversized glyph outside T97.17's
  zero-size split. **M96's lesson (a sibling sweep is a mechanical
  enumeration) is still being applied by hand**, so §1 rule 22 makes the
  compiler or the program hold each family where it can.
- **The second** (theme 2, 7 findings) is two computations of one quantity
  that disagree: paint and carets (R-o-widgets-text-1), offer and box
  (R-o-core-style-lss-2, R-o-widgets-text-2), canvas and GPU clip stacks
  (R-o-critic-1), export and replay (R-o-agent-reload-macros-4), one
  counter written by three sites (R-o-platform-3), field-by-field
  composition against whole-property replacement (R-o-core-style-lss-1).
  M99's rule 15 covers it; this plan applies it to these seven.
- **The third** (theme 3, about 9 findings) is AGENT.md's "the setup
  silently did not happen": gates whose fixtures cannot show the case
  (every popup closed, a one-node Markdown, mtimes seconds apart, uniform
  GIF frames, no `Option` series, no list deeper than nine clips).
- **The fourth** (theme 4, 5 findings) is the source index's scans still
  bound to spelling: R7's non-converging loop moved from regex to `syn`
  filters. M100b answers it with one shared spelling corpus and a
  meta-test (T100.11), not one spelling per scan.
- **The fifth** (theme 5, 5 findings) is a resource bound stated for the
  common shape only: a large GIF frame first, a large sigma, a thin image,
  partial draws, a glyph past the texture limit.
- **Seven findings were confirmed by reading only**: R-o-core-style-lss-3,
  R-o-platform-2..5, R-o-agent-reload-macros-4 and R-o-gates-5. Each is
  shown red before it is fixed, or recorded `not-reproduced`; their tasks
  say how.
- **R-o-critic-1 is confirmed**: the coordinator re-ran
  `r9-critic/deepclip` at `fc924cb5` (1,088 px inked at outer = 0, 6 and
  7; 64 px at outer = 8, 9 and 12). R9's Q1 is settled and not asked.
- **Code base.** Every file and line a task cites is at `fc924cb5`; R9's
  commit (`10cb09ce`) adds docs only.
- **Groups (§3):** M100a routing, reach and placement (the five S2s and
  their family siblings, and R-o-critic-1), first; M100b gates that
  converge, beside M100a; M100c costs and resource bounds, each with a kill
  rule written here, and T98.30's option C; M100d text reach, `.lss`
  semantics, platform edges and docs, after M100a's T100.2. T100.41, a
  measurement round, runs at M100's close.
- **Base: `fc924cb5`** (K2's milestone base, `scripts/check_default_crates.sh`),
  named in AGENT.md's M100 entry as `**Base: `fc924cb5`**`.

## 1. The protocol every task follows

M98's §1 rules 1–13 (`docs/plan-review-fixes-f0cbf519.md` §1) and M99's
rules 14–21 (`docs/plan-review-fixes-a78486f0.md` §1), unchanged and
binding: red first, one finding per commit, both directions in one
session, no wall-clock or idle-machine dependence, docs current in the
same commit; an enumeration is mechanical (rule 1); allow the right shapes
and refuse the rest (rule 2); a scan is never widened by one more spelling
(rule 3); a gate's input spans its claim's domain and prints it (rule 4);
a kill rule on instruction counts or the CPU clock is judged against the
larger of the base's and a placement control's spread (rule 5); plants name
their tier and fail at the site they name (rules 6, 11); a child's failure
keeps its reason (rule 7); every gate is shown under synthetic load (rule
8); a gated test binary has its crate-alone allowance (rule 9); an arm's
earlier rows are setup for its later ones (rule 10); CI's display is fresh
for each close (rule 12); an index half lands with the index (rule 13); a
report is checked against what it reports on (rule 14); a second path is
held equal to the first by running both (rule 15); a task names what its
fixture could not exhibit, and adds it (rule 16); a plant's EXPECT does not
match its check's green output (rule 17); a doc is narrowed only when the
code cannot be made to match it (rule 18); a kill rule names an arm that
exists and runs the changed code, its quantity and its placement control
(rule 19); a unicode table core needs is generated into core (rule 20); a
test that needs a system face runs under `FULGURITE_REQUIRE_FONTS` (rule
21).

**R9 adds five.**

22. **A family the compiler can hold, it holds.** Where a fix closes a
    family, the unsafe spelling stops existing: the whole-table focus walk
    is deleted so every walk must be handed a scope (T100.0); a `match`
    over `Cmd` or an atlas's answer has no `_` arm (T100.20, T100.23); a
    method that must run a check is the only way to the hook (T100.7).
    Only where the compiler cannot hold it does a test enumerate it, from
    the program or the index (rule 1). **A task's "Siblings" line names
    which of the two it is, and a planted member shows it red.** A task
    whose siblings are a list in its own text is not done.
23. **One quantity, one computation, or a test that runs both.** Where two
    computations remain (paint and carets, offer and box, three rasters'
    clip stacks, export and replay), the gate sweeps the inputs that make
    them differ (mixed directions and widths, unbounded axes, depths past
    the slots, every method class) and prints the largest difference beside
    its bound.
24. **A scan's spellings come from the shared corpus** (T100.11). Every
    scan in `tools/source-index/tests` either classifies every corpus
    member of the roles it reads, or names that member in its "What it
    cannot see" header, and the meta-test holds both directions. A new
    spelling is added to the corpus, never to one scan.
25. **A resource bound is swept over the shape parameters its claim
    quantifies over** (the order of large and small frames, an aspect
    ratio, a magnitude, partial against whole draws, a size past a device
    limit), with the worst case printed beside the bound (rule 4 for
    resources). A bound stated "at most the limit" is tested at the
    smallest limit that decodes, where slack cannot hide an overrun.
26. **A family defined by a fixture property asserts that property per
    member** (rule 16 again): a popup open, a scroller in a pane, a node
    deeper than `MAX_CLIPS` clips, a collapsed range, a focused node, a
    step that changed pixels. Each is printed with a floor of at least one
    named member.

A member a gate finds that is not already a finding is filed as
`R-o-close-<n>` in R9's `## 7. Found while closing`, with a ledger row
here, under Q9's cap. **Every task that changes core or derive-emitted
code** runs `just firmware-delta <parent>` (K4: 550 B per task on
`firmware_interactive`, on the `size` profile) and `just stack`, and prints
both in its commit body. **Every task that adds a dependency edge** runs
`scripts/check_default_crates.sh` against M100's base (K2).

## 2. The tasks

### M100a — routing, reach and placement (first)

**T100.0 — every focus walk is handed its scope: R-o-core-frame-1.**

- **Red.** `r9-core-frame/probe/tests/modal_tab.rs` as a committed test in
  `crates/fulgurite-widgets/tests/modal_trap.rs`: a `Ui { first: Button,
  modal: Modal<Panel { ok: Button, snack: Popup<Snack { undo }> }>, last:
  Button }` with `on_click` on `first` and `last`; the snack anchored
  `Anchor::WindowBottom`, `passive: false`. After the modal and the snack
  open, Tab/Enter pairs. Assert focus stays inside
  `subtree_range(modal)` after every Tab and the counter of handlers
  behind the dialog stays 0, under `Boundaries<256>` and `Everything`. At
  the base: Tab 0 puts focus on `last` (8), Tab 2 on `first` (1), and the
  handlers behind the dialog run 1, then 2 times. The `Anchor::Below`
  control stays green (focus 4, `ok`). R9's second case, a menu inside the
  modal that the application closed earlier in the same pump, is added as
  a second fixture; R9's skeptic did not run it, so its red reading is
  taken here before the fix and recorded, or recorded as not red.
- **Fix.** `pass.rs:1439–1441`, dispatch_at's Tab branch, walks within the
  modal span when focus is inside it, as the arrow climb (`walk_root`,
  `:2312`) and the `overlaid` branch (`:602–627`) already do.
- **Siblings: the compiler** (rule 22). `next_focusable` and
  `prev_focusable` (`pass.rs:2542`, `:2615`), the two whole-table walks,
  are deleted; every caller calls the `_in` form with a scope computed by
  one function from the trap (`scope_of(&trap, focus, table.len())`), so a
  walk without a scope does not compile. Four calls use the whole-table
  walks at `fc924cb5` (`pass.rs:626–627`, `:1439–1441`); the commit body
  prints every walk call and the scope it is handed. **And the program**: the event
  matrix (`crates/fulgurite-widgets/tests/event_matrix.rs`) gains a
  setup column, "focus inside a modal, the top overlay non-modal and
  non-consuming", whose members are every overlay kind the catalogue can
  open inside a `Modal` (found by opening each and reading
  `open_overlays()`, floor: the window-anchored `Popup`), crossed with
  every `KeyKind` and `ActionKind` the matrix already enumerates; the
  rule is "focus stays in the span, no handler outside it runs".
- **Injections.** The whole-table wrapper restored at `:1441` alone (red
  on the window-anchored member, by name); the new column with its trap
  removed from the arrow climb (red on arrows, showing the column reaches
  more than Tab).
- **Docs.** `pass.rs`'s module doc on the trap; T98.1's claim in
  `docs/plan-review-fixes-f0cbf519.md` gets a note citing this task.
- **Checks.** Core: `just firmware-delta`, `just stack`.

**T100.1 — a wrapped bidi line's carets sit on its glyphs:
R-o-widgets-text-1 (Q8).**

- **Red.** `r9-widgets-text/fz/src/bin/areabidi.rs` as a committed test
  (`crates/fulgurite-shell/tests/bidi_wrap_carets.rs`, Complex, the pinned
  Noto Sans plus Noto Sans Hebrew stack under `FULGURITE_REQUIRE_FONTS`,
  rule 21): a `TextArea` at `Fixed(166)`, 16 px, holding "hello world
  שלום עולם more text here"; for each grapheme, `caret_rect` x against the
  painted glyph edge of that byte when the painted line is shaped as
  paint shapes it. At the base: 115.4 px apart at byte 27. The sweep is
  `wrapdir.rs`'s: three strings, widths 60 to 150; at the base 11 lines
  differ by 31.5 to 115.4 px, each one whose own base direction differs
  from its paragraph's, and every line whose direction agreed reads 0.0.
  Bound: 1 px, printed with the largest difference and the line.
- **Fix (Q8 (a)).** UAX #9 reorders a line by its paragraph's embedding
  level, which is what the clusters do (T99.13's L1 and L2) and paint does
  not: the canvas shapes each painted line alone and takes the line's own
  first strong character (`crates/fulgurite-text/src/lib.rs:973`). The
  text paint path is told the paragraph's base direction: a direction
  argument on `Painter::text_run` (`display.rs:1477`), carried into
  `Cmd::Text`, the wire encoding and every raster. A required method gains
  an argument, so every wrapper of `Painter` is a call site the compiler
  shows (AGENT.md: a provided method is wrong for a wrapper). The
  alternative, reshaping a line alone in `reline` whenever its direction
  differs, follows paint's reading and contradicts UAX #9 and every other
  measurer.
- **Siblings: the program.** Every widget that paints wrapped text with
  carets or hit testing under Complex: `Label`, `Selectable`, `TextArea`,
  `RichTextEditor`, enumerated as the catalogue kinds whose
  observe publishes text and whose paint emits more than one text run for
  one paragraph at a narrow width (printed, floor: `TextArea`). Each runs
  the sweep; the hit test (a press at each glyph's centre lands on its
  byte) is asserted beside the caret.
- **Injections.** `reline`'s continue for `lines_differ` lines kept and
  paint told the line's own direction (the base: red by line); the
  direction dropped on the wire alone (red on the GPU leg of
  `gpu-parity`, since the canvas and GPU then disagree).
- **Docs.** `TextArea`'s rustdoc on bidi, `docs/results-text.md`'s bidi
  section, `book/src/text.md`.
- **Checks.** Core changes (`Painter`, `Cmd`, wire): `just
  firmware-delta`, `just stack`; the wire version bumps.

**T100.2 — a leaf lays its content out in its own box:
R-o-widgets-text-2.**

- **Red.** `r9-widgets-text/fz/src/bin/nbsp.rs`'s first run as a test: a
  `RichText` and a `Markdown`, each at `Fixed(100)` in a 400 px window.
  At the base node 1 (RichText) is 100.0 wide, `lines()` = 1, and
  `placed()` puts "and" at x 125, "20" at 155, "%" at 177; Markdown the
  same. Assert every placed span satisfies x + w ≤ the node's content
  width, and `lines() > 1`.
- **Fix.** `rich.rs:532` takes its wrap width from the node's own resolved
  width (`ops::text_room`, as `Label` does) and honours `style.limits`
  (`max-width`); `rich.rs:621–622` stops setting `content.w` to the offer.
- **Siblings: the program.** `wrapper_contract.rs`'s own-size family
  (`own_size_rows`, `:76`) judged leaves by "in-flow nodes", so a one-node
  leaf took the "one node, its parts are not nodes" branch (`:106`) and
  passed whatever its spans did. That branch now judges the **leaf's own
  text runs**: every text command a leaf emits, measured by its ink
  before its clip (`display::cmd_ink`, T99.3), lies inside the node's
  content box when the node is `Fixed` narrower than its offer. The
  members are every catalogue leaf that emits a text run (the display
  list says which), printed, floor: `RichText`, `Markdown`, `Label`,
  `TextArea`. `RichText` gains its row.
- **Injections.** The offer restored in `rich.rs:532` (red on RichText and
  Markdown by name); the offer put back into a fixed `TextArea`'s
  `own_inner_w` (R9's injection: red on TextArea, showing the family
  reaches beyond the two).
- **Docs.** `RichText` and `Markdown` rustdoc; `wrapper_contract.rs`'s
  header (its one-node branch).

**T100.3 — an open list publishes its keyboard row:
R-o-widgets-other-1.**

- **Red.** `r9-widgets-other/probe/tests/listhl.rs` as a committed test in
  `crates/fulgurite-widgets/tests/`: a `PickList` opened by Tab and a
  `ContextMenu` opened by `ContextRequest`; Down three times, comparing the
  whole display list and the `emit_root` accessibility tree before and
  after each press. At the base every press reads "paint changed true,
  a11y changed false" for both.
- **Fix.** `OptionList::observe` (`choose.rs:636`) and
  `CommandList::observe` (`menu.rs:526`) publish each visible row as a
  child and the highlighted row as the selected child and the list's
  active descendant, as `Pad`, `DataGrid`, MenuBar's titles and `Tree`
  do; each row advertises `Click`, routed through `Host::activate_row`
  (T99.7), so a reader can choose a row.
- **Siblings: the program.** `a11y_follows_keys.rs` judged with every
  popup closed and compared node i's own paint. It now opens every popup
  the catalogue can open: for each focusable node, each opener
  (`Action::Expand`, `ContextRequest`, `Down` on a MenuBar title) is tried
  and kept when `open_overlays()` rises, printed, floor: PickList,
  Combobox, Menu, ContextMenu and a MenuBar menu. With the popup open,
  each navigation key is pressed and the **whole frame's** paint is
  compared with the **whole** emitted tree. T99.7's action gate picks up
  the new row actions (each lands on its row).
- **Injections.** The active descendant dropped from `OptionList` alone
  (red on PickList and Combobox, by name); the same from `CommandList`
  (red on Menu, ContextMenu and the MenuBar menu).
- **Docs.** `a11y_follows_keys.rs`'s header, whose claim that
  `OptionList` "publishes theirs" is false at the base.

**T100.4 — a pane's scrollbar is the pane's: R-o-widgets-other-2 (Q4).**

- **Red.** `r9-widgets-other/probe/tests/splitbar.rs` as a test:
  `SplitPane<ScrollView<16 labels>, Label>` at 400×200,
  `hit_test_overlaid` over each column of the scroller's 8 px bar, then a
  press on the bar and a 90 px drag down. At the base 6 of 8 columns
  (x 191.5 to 196.5) answer the SplitPane, and the drag moves the split
  0.500 → 0.576 instead of scrolling.
- **Fix (Q4 (a)).** `SplitPane::hit` (`split.rs:303–324`) and
  `PaneGrid::divider_at` (`split.rs:982`, `:987`) ask the pane on each
  side of the bar for the part of the grab margin inside that pane, and
  claim the margin only where no child answers a hit; the bar itself
  stays the divider's.
- **Siblings: the program.** A sweep over every container kind in the
  catalogue that places children side by side (from the catalogue's
  container rows, M98/T98.9) and every scroller kind (`ScrollView`,
  `Repeat`, `DataGrid`, found as the kinds that answer `Scroll`), each
  scroller placed against each edge of each container: every column of
  every scrollbar answers the scroller, and a drag on it changes the
  scroll and nothing else. Printed as pairs swept, floor: the SplitPane
  and PaneGrid pairs. `panedrag.rs`'s PaneGrid case joins it.
- **Injections.** The margin restored ahead of the children in
  `SplitPane::hit` alone (red on SplitPane pairs); the same in
  `divider_at` (red on PaneGrid).
- **Docs.** The grab-margin comment in `split.rs`.

**T100.5 — a collapsed range opens from the keyboard and from a reader:
R-o-widgets-other-3.**

- **Red.** `r9-widgets-other/probe/tests/rangekey.rs` as a test:
  `RangeSlider::new(0.5, 0.5)` in a `Host`, Tab, then Right, Right, Up and
  `Action::Increment`. At the base every step reads 0.50..0.50. Assert
  high > 0.5 after the first Right and after Increment.
- **Fix.** `RangeSlider::nudge` (`range.rs:147`): when collapsed, a forward
  step moves the high handle and makes it active, a backward step the low
  one, which is M57/B25's pointer rule (`range.rs:112`) for the keyboard
  and the action.
- **Siblings: the program.** T99.7's gate ("every action the platform tree
  advertises lands") ran on the catalogue as booted, where no range is
  collapsed. It gains states: every node that advertises `Increment` or
  `Decrement` is driven to its minimum, its maximum and, where it has two
  values, collapsed, through `SetValue` (the values it publishes), and
  each advertised action must land in each state, or the node must stop
  advertising it there. A matrix row holds the keyboard to the action
  (Right and Up do what `Increment` does). Printed as nodes by states,
  floor: the RangeSlider collapsed.
- **Injections.** `nudge`'s collapsed branch removed (red, by name); the
  low handle's `Increment` advertised at its maximum with the action
  refused (red on the advertise-in-state rule).

**T100.6 — an insert leaves the caret on a grapheme boundary:
R-o-widgets-text-4.**

- **Red.** `r9-widgets-text/fz/src/bin/merge.rs` as a test: TextInput "🇴",
  Home, insert 🇳 gives caret 4, not a boundary, and typing 'x' gives
  "🇳x🇴"; "\u{301}" with 'e' inserted before it gives caret 1 and "ex\u{301}";
  TextArea "a\n〛" caret 3; `compose(Preedit(🇳))` before 🇴 gives preedit
  0..4, caret 4. Assert `edit::is_boundary(text, caret)` and that the
  preedit's end is a boundary.
- **Fix.** `TextInput::insert` (`input.rs:560`) and `TextArea::insert`
  step the caret through `crate::edit` (to the next boundary at or after
  the inserted text's end), as the field's doc (`input.rs:117–120`) says
  every path does; `compose` records the preedit range the same way.
- **Siblings: the program.** The fuzz harness `fz/src/main.rs` committed
  as a seeded test (40 seeds × 200 steps under Complex, the case R9's run
  hit in 2 seeds) over every catalogue kind that consumes `Event::Text`
  (the event matrix knows which; printed, floor: TextInput, TextArea,
  NumberInput, SearchField, RichTextEditor), asserting a boundary caret
  and preedit after every insert, paste and compose, plus R9's other
  invariants (no panic). Seeds are fixed so the run is the same on every
  machine.
- **Injections.** The snap removed from `TextInput::insert` alone (red on
  TextInput, NumberInput and SearchField); from `compose` alone (red on
  the preedit assertion).

**T100.7 — a disabled menu entry never reaches `on_menu`, from any path:
R-o-platform-1.**

- **Red.** R9's showing, committed. (a) Headless, in
  `crates/fulgurite-shell/tests/`: a program whose `enabled` clears bit 0
  and whose `on_menu` counts; `Event::Menu(1)` posted to its session
  directly, as the tray's `UserEvent::Menu` arm does (`lib.rs:2542`):
  the hook runs at the base (count 1). (b) Live, in `scripts/tray_drive.py`:
  the context menu's injection (3) for the tray, `Event(1, "clicked")` on
  a disabled entry sent over the private bus (`r9-platform/run_traydis.sh`'s
  arrangement): at the base the probe logged `on_menu id=1` and exited
  through the disabled entry's `Request::Quit`.
- **Fix.** The mask is checked in `HostHooks::menu_hook` (`hooks.rs:303`),
  the one function every path reaches, and the accelerator's own check
  (`hooks.rs:384`) becomes that one.
- **Siblings: the compiler and the index.** `menu_hook` is the only way an
  `Event::Menu` reaches `on_menu`; a scan in `tools/source-index/tests`
  lists every construction of `Event::Menu` and every call of the
  program's `on_menu` (through T100.11's corpus: path, method, UFCS,
  function pointer) and refuses a call of `on_menu` outside `menu_hook`.
  Plant (`build`): a second call site that skips it.
- **Injections.** The mask check removed from `menu_hook` (red on the
  headless test, the context menu's and the menu bar's existing gates, and
  the tray leg).
- **Docs.** `docs/results-desktop-integration.md`'s tray section, the
  `Program::on_menu` rustdoc.

**T100.8 — the agent's fill follows the line-break predicate:
R-o-agent-reload-macros-1.**

- **Red.** `r9-agent-reload-macros/fillprobe/tests/input.rs`'s
  `r9_fill_with_a_line_separator`, appended to
  `crates/fulgurite-agent/tests/input.rs` (FormHost, `#area`): for U+2028
  and U+2029 the area holds "one\ntwo" and the reply is -32602 ("did not
  accept the text"); assert no error.
- **Fix.** `fill_events` (`lib.rs:464`) sends Enter for every character
  `fulgurite::text::ends_line` names, and `fill_value` (`lib.rs:483`)
  normalises the same set to `\n`, so the read-back compares what the
  field stores. R9's U+0085, VT and FF readings (dropped and refused, as
  typing refuses control characters) are re-read under the predicate and
  recorded.
- **Siblings: the index.** `line_breaks.rs` reads one directory
  (`crates/fulgurite-widgets/src`). It reads every `crates/*/src` (the
  workspace's directories, listed by the index, not by hand), so the
  agent's two functions and `fulgurite-shell/src/text.rs`'s
  `ends_in_break` (R9 §5, spelled out as a literal) are sites; each is
  made a call of `ends_line` or carries a `// line-break:` reason. The
  scan prints the directories it read.
- **Injections.** `ends_in_break`'s literal restored without a reason
  (red by name in the shell crate); `fill_value`'s old set restored (red
  on the U+2028 case).
- **Docs.** `input.fill`'s doc in the agent crate and the skill's method
  list if it describes line breaks.

**T100.9 — a fill refuses before it acts: R-o-agent-reload-macros-2.**

- **Red.** `r9_fill_with_a_newline_into_a_single_line_field` (FormHost
  `#name`, "ab\ncd"): at the base the field holds "abcd",
  `take_submitted()` is true, and the reply is -32602. Assert
  `take_submitted()` is false and that the refusal precedes every queued
  event (the host's event count unchanged by the refused call).
- **Fix.** `fill` decides before it feeds: a line break into a node that
  does not take line breaks is refused before any event is posted, which
  is the method's own comment and `Host::paste_as_typing`'s rule (M94/T94.7).
- **Siblings: the program.** Every agent method that sends text, read from
  the method table (`METHODS`, T99.6) by class rather than listed here,
  sent each `ends_line` character into a single-line and a multi-line
  field: no Enter reaches a single-line field or its ancestors, and a
  multi-line field stores `\n`. Printed as methods by characters by field
  kinds, floor: `input.fill`, `input.paste`.
- **Injections.** The pre-check removed (red on fill by name); paste's own
  rule bypassed (red on paste, showing the matrix reaches it).

**T100.10 — a closed deep clip scope restores its parent's clip:
R-o-critic-1 (Q1).**

- **Red.** `r9-critic/deepclip/src/main.rs` as a `clip_test.rs` case on
  the shell `Canvas` at 64×64: `outer` full-window clips, scope A (the full
  window), scope B (`[0,0,8,8]`) holding an 8×8 rect, B closed, then a
  32×32 rect inside A. Assert 1,088 px inked at every `outer` from 0 to 12.
  At `fc924cb5`: 1,088 at 0, 6 and 7; 64 at 8, 9 and 12. The same list
  through `fulgurite-device/tests/parity.rs` (the `Band`) and through
  `gpu-parity` (the GPU draws 1,088).
- **Fix (Q1 (a)).** `ClipStack::pop` (`raster.rs:326`) restores the fold
  when a deep scope closes and others stay open. A fixed stack cannot keep
  every deep rect, so the rasteriser re-derives the fold from the list:
  when a deep scope closes with `deep > 1`, it re-intersects the still-open
  deep scopes' rects, found by walking the list back from the pop. This
  costs nothing until a tree passes nine clip levels, allocates nothing,
  and keeps every raster exact. If K4 fires, Q1's fallback applies.
- **Siblings: the program.** Every holder of a clip stack: the canvas, the
  `Band`, the GPU's exact `Vec<Rect>` (`fulgurite-wgpu/src/lib.rs:563`),
  `contrast.rs`'s exact stack (R9 §5: past the fold it judges ink the
  canvas never draws), and the journal's `ClipContext` folding past
  `CLIP_SLOTS` (R9 §5: no `damage_covers` family is deeper than nine
  clips). The members are found by the index (every field whose type is
  `ClipStack`, `ClipContext` or a `Vec<Rect>` pushed and popped by a clip
  command; printed). One generated list, a nest of depth 0 to 16 with a
  closed sibling scope at each depth, runs through all five; each must
  ink, judge or damage what the canvas inks at depth 0. The catalogue's
  deepest clip nesting is counted and printed, which decides whether R9's
  S3 stands (R9 §5: S2 if a shipped tree reaches 10 clip levels).
- **Injections.** The fold left unrestored (the base: red at depth ≥ 9 on
  canvas and Band); `ClipContext`'s fold left unrestored (red on the
  journal member alone).
- **Docs.** `ClipStack`'s rustdoc ("the conservative direction: it draws
  less, never more" is false, since it hides a sibling), `MAX_CLIPS`'s.
- **Checks.** Core: `just firmware-delta` (K4), `just stack`.
- **Kill rule K100.10** (rule 19). *Arm:* `benches --bin raster_rows`
  extended with a list nine clips deep and one sixteen deep (built first,
  in its own commit), printing canvas instructions per frame. *Bound:*
  the nine-deep row unchanged beyond the larger of the base's and a
  placement control's spread (the fix runs nothing there); the
  sixteen-deep row at most 1.10× the base. *Firmware:* K4.

### M100b — gates that converge (beside M100a)

**T100.11 — one spelling corpus, and every scan held to it (Q2).**
Closes nothing alone; it is the red showing for T100.12–T100.16 and the
gate each of them turns green.

- **The corpus.** `tools/source-index/tests/fixtures/spellings/` holds
  R7's set today and is read by `index.rs` only. It becomes the corpus,
  organised by **role**, each role written in every spelling R7 and R9
  found:
  - *a call of a named function*: method, path (UFCS), qualified
    (`<T as Tr>::f`), function pointer (`map(char::to_lowercase)`), a
    `use` rename, a call inside a macro argument;
  - *a take of a field*: `mem::take`, `mem::replace`, `mem::swap`,
    `Option::take`, a method `.drain(..).collect()`, a UFCS
    `Vec::drain(&mut x, ..).collect()`, `split_off`, plain reassignment
    (`self.x = Vec::new()`);
  - *a literal*: char, string, raw string, byte, byte string;
  - *a code region*: plain, `cfg(test)`, `cfg(not(test))`,
    `cfg(any(feature = "hot", test))`, `cfg(all(test, ..))`,
    `cfg(feature = "test-hooks")`, `#[test]`;
  - *a field declaration*: multi-line, one-line struct, tuple struct,
    attribute on the same line, `pub(in path)`, a type alias of the field's
    type.
- **The meta-test** `tools/source-index/tests/corpus.rs`. Each scan's site
  logic moves into the library (`tools/source-index/src/scans/`), behind
  one function per scan and a declaration of the roles it reads; the test
  files call it on the workspace as now. The meta-test runs every scan
  over the corpus: **every member of every role a scan reads is either
  classified (reported as a site, or a region correctly judged) or named
  in that scan's "What it cannot see" header** (read from the file), and a
  header entry that the scan in fact classifies is refused (both
  directions, rule 3's "allow the right shapes"). The scan list is the
  `scans/` module directory, and the test refuses a file in
  `tools/source-index/tests` that calls no scan entry (so a new scan
  cannot stay outside it).
- **Plants** (`build`): a new spelling added to one role (a call through
  `<str>::to_ascii_lowercase` with a type qualifier) turns every scan that
  reads that role red by name; a header entry removed for a member the
  scan cannot see turns that scan red. Each shown red alone.
- **At the base it is red** on R-o-gates-1..4 and R-o-gpu-6's members,
  which is their showing; the tree passes only with those members in a
  `KNOWN` list keyed by (scan, member), emptied by T100.12–T100.16.
- **Docs.** `tools/source-index`'s crate doc; AGENT.md's paragraph on the
  structural scans says a spelling is added to the corpus, not a scan.

**T100.12 — `case_fold` classifies a fold however it is called:
R-o-gates-1.**

- **Red.** T100.11's corpus on the call role, and R9's fixture
  (`r9-gates/fx/fold/choose.rs`): `same_fold` plus
  `str::to_ascii_lowercase(label).contains(&str::to_ascii_lowercase(q))`
  and `label.chars().flat_map(char::to_lowercase)`. At the base:
  "case-fold: 1 sites, 1 in same_fold (floor 1), 0 without a reason",
  ok; the method-call control fails by name.
- **Fix.** The scan reads every call kind and every path expression naming
  a fold (`case_fold.rs:31` keeps method calls only), through the
  library's call role.
- **Injections.** The method-calls-only filter restored (red on T100.11's
  path and pointer members).

**T100.13 — `frame_take` counts a reassignment and a UFCS drain:
R-o-gates-2.**

- **Red.** R9's fixture (`r9-gates/fx/ft/crates/fulgurite/src/lib.rs`):
  `self.pending = Vec::new();` with no take before it, and
  `Vec::drain(&mut self.other, ..).collect()`. At the base the scan reads
  "6 takes ... 1 to external ones, unseen", ok; the method-call drain
  control fails by name.
- **Fix.** `visit_expr_assign` (`frame_take.rs:258`) records a
  reassignment of a declared buffer with no take before it as a take with
  no put-back; the collect walk follows a path-call drain as it follows a
  method receiver.
- **Injections.** Assignment as a put-back only (red on the reassignment
  member); the method-receiver-only walk (red on the UFCS member).
- **Note.** `alloc_gate.rs` stays the behavioural backstop (Q2); the scan's
  header says so.

**T100.14 — one reading of "test code" for every scan: R-o-gates-3.**

- **Red.** R9's fixture (`r9-gates/fx/diag/program.rs`): an `eprintln!`
  under `#[cfg(not(test))]` and under `#[cfg(any(feature = "hot", test))]`,
  no `// stderr:` reason within four lines: green at the base ("3 print(s)
  in test code skipped"); without the cfgs it fails at `:10` and `:16`.
  For `line_breaks`, `r9-gates/fx/lb/field.rs`'s `#[cfg(not(test))] fn
  single_line` is green at the base.
- **Fix.** One function in the library evaluates a `cfg` predicate and
  answers "only under test" when the predicate is false with `test` false
  for every assignment of the other atoms (so `test`, `all(test, ..)` are
  test code; `not(test)`, `any(.., test)` and `feature = "test-hooks"`
  are not). `diagnostic_lines.rs`'s `is_test` (`:42`) and `line_breaks.rs`'s
  string match (`:112`) call it.
- **Sibling found on the way.** R9's control showed the four-line reason
  window letting one site's `// stderr:` excuse a print below it; a reason
  binds to the next site only, with its own corpus member.
- **Injections.** The identifier search restored in either scan (red on
  the `not(test)` member).

**T100.15 — byte literals are line-break sites: R-o-gates-4.**

- **Red.** `r9-gates/fx/lb/field.rs`'s `first_line`
  (`b.iter().position(|&c| c == b'\n')`, no reason): not a site at the
  base ("20 sites ... 1 functions say why", ok).
- **Fix.** The literal role (syn's byte and byte-string literals holding 0x0A to
  0x0D; `Sites::holds`, `line_breaks.rs:80`) is read by the scan.
- **Injections.** `Lit::Byte` dropped from the role (red on T100.11's byte
  member).

**T100.16 — `cache_bounds` finds a field however it is declared:
R-o-gpu-6.**

- **Red.** R9's plants in a scratch copy (`r9-gpu/scan`):
  `PlantTuple(Vec<Vec<u8>>)`, `PlantOneLine { grow_one_line: Vec<u8> }`
  and `#[allow(dead_code)] grow_attr: HashMap<u64, Vec<u8>>`: still 95
  stores, ok, none named; the multi-line control fails with "no `bound:`
  line". Committed as corpus members of the field role.
- **Fix.** `cache_bounds.rs:121–128` takes the field's line from its `syn`
  span (the index's `line(span)`), not from a text search; a field whose
  span cannot be read is counted and refused, never skipped by
  `continue`.
- **Injections.** The text search restored (red on the tuple, one-line and
  attribute members).

**T100.17 — `damage_covers`' event family asserts that its steps landed:
R-o-gates-5.** Read only: **shown first.**

- **Red.** R9's injection, run for the first time: `Action::Focus` made a
  no-op in the host's action dispatch, or the `focus == Some(i)` condition
  that gates the key, Tab and text steps after `Action::Focus`
  (`damage_covers.rs:726`) replaced with `false`.
  `events_scale_1_a`, `_1_b`, `_2_a` and `_2_b` are expected to stay green;
  if any goes red, the row closes `not-reproduced` with the reading.
- **Fix.** Family (b) prints and bounds, per chunk and per kind, "nodes
  focused" and "steps that changed pixels" (each ≥ 1 where family (a)'s
  rule says the kind can change pixels), and "nodes with a box" against
  the chunk's node count. Each group's events are derived from the
  `EventKind`s that map to it (`event_steps`, `:589`), so a new kind
  decided into an existing group is sent, not only decided.
- **Injections.** The no-op `Action::Focus` (red, "nodes focused 0");
  every pointer event misrouted to the root (red, "steps that changed
  pixels 0" on pointer kinds); a new `EventKind` variant mapped to an
  existing group in a plant (red until its event is sent).
- **And M99a's other headline gate**: R9 §5 says nobody injected a fault
  into `Painter::elides_children` signing. Its plant (T99.1's) is run in
  this task's session and the reading recorded, so the row cites both.

**T100.18 — `Option` and `Either` are priced by what they cost:
R-o-embedded-docs-goals-1.**

- **Red.** `r9-embedded-docs-goals/stackprobe`'s two series added to
  `fixtures/embedded/src/bin/fwq.rs`: a column `{a: Label, inner:
  Option<Tn-1>, b: Label}` built `Some`, and an `Either<inner, Label>`
  nest. Read through `scripts/check_stack.sh`: at the base the `Option`
  series fails at depth 14 (5,456 B measured against 5,432 modelled) and
  its 4c slope fit (380 B a level against 360); the `Either` series reads
  4,656 B at depth 21 against a model of 7,448.
- **Fix.** `impl Widget for Option<W>` (`hatch.rs:47`) declares
  `WRAPPER_STACK_BYTES + W::STACK`, which is what `Widget::STACK`'s rustdoc
  says every hand-written container adds, or a measured `Option` term if
  the series shows the wrapper term over-prices it by more than the
  control's room. `Either` (`hatch.rs:317`) is priced by a measured term
  when its series sits under the model at every depth on both profiles;
  otherwise it keeps the conservative price and `docs/results-embedded.md`
  records the over-pricing (≈190 B a level) as known.
- **Siblings: the index.** `fwq.rs`'s series list (`:455–466`) was written
  by hand. A scan reads every `impl Widget` in core and the widgets crate
  whose `STACK` is not `LEAF_STACK_BYTES` (every container) and requires a
  `series!` naming its type, or a reason line; it prints the containers
  and the series. Red at the base on `Option` and `Either`.
- **Injections.** `Option`'s term reverted (red on the series and the
  slope); a series line removed for `Card` (red by name from the scan).
- **Docs.** `docs/results-embedded.md` ("The stack model per derived
  type"), `desc.rs`'s "every swept tree measures at or under the model".
- **Checks.** Core: `just firmware-delta` (the constant only), `just
  stack`.

**T100.19 — `expect_visible` asserts the node can be reached:
R-o-agent-reload-macros-3.**

- **Red.** `r9_expect_visible_passes_a_node_below_its_scroller`
  (ScrolledHost, the ScrollView fixed at 60 px in a 200×200 layout):
  `#bottom` at `[0, 115.2, 48, 131.2]`, `ui.explain` reachable false,
  `expect_visible` Ok at the base. Assert Err.
- **Fix.** `expect_visible` (`harness.rs:375`) requires the node's bounds
  intersected with its clip chain to have area, and its centre to be
  reachable (`ui.explain`), which covers both a scroller's edge and
  M16/T16.7's parent edge (a node outside its parent inside the window).
- **Siblings: the program.** Every `TestApp::expect_*` that claims a node
  is on screen or can be acted on (listed from the type's methods by the
  index, printed) is run against both fixtures: a node clipped by a
  scroller and a node outside its parent.
- **Injections.** The viewport-only check restored (red on both fixtures).
- **Docs.** The method's rustdoc; `book/src` where it is taught.

**T100.20 — the contrast walk reads every command that inks:
R-o-shell-3.**

- **Red.** `r9-shell/contrast/src/main.rs` as unit tests in
  `contrast.rs`: `stroked_rect([0,0,100,100], black, 0, 30)` with black
  text at `[5,5,25,25]` over a white page, and the same with
  `line((0,15),(100,15), 30, black)`. At the base each reads "measured 1,
  ratio 20.999998, ground white" while the canvas pixel under the run's
  centre is `[0,0,0,255]`. Assert ratio < 4.5 or `unmeasured` = 1.
- **Fix.** `ground_at` (`contrast.rs:182`) gains arms for `StrokedRect`
  (ink between the outer and inner rects) and `Line` (ink within its
  width), each answering the ink's colour as ground or a miss outside it.
- **Siblings: the compiler** (rule 22). The `_ => Ground::Miss` arm is
  removed: every `Cmd` variant is decided in the `match`, so a new command
  does not compile until the walk says what it is. A command it cannot
  measure answers "unmeasured", by the module's rule.
- **Injections.** The `StrokedRect` arm removed with a wildcard restored
  (red on the border case); M57/D4's catalogue contrast gate re-run and
  its counts printed.

**T100.21 — a live `.lss` sees a second write in one timestamp tick:
R-o-shell-2.**

- **Red.** `r9-shell/lssmtime` as a test in
  `crates/fulgurite-shell/tests/lss_live.rs`, on `lss_live.rs`'s Page/Ui:
  write sheet A, wait for `sheet_stale`, pump, write sheet B with the same
  mtime (set explicitly, so the test depends on no clock's granularity),
  poll and pump, read `#title`'s colour. At the base
  the frame keeps A's colour (`Color(0,0,1,255)`; R9: 165 of 200 missed
  under forced timing). Assert B's.
- **Fix.** `MtimeKey` (`program.rs:210–242`) keys on the file's mtime and
  length, and a change whose mtime is within one coarse tick of the read
  is read again at the next poll; a re-read whose content is unchanged
  asks for no frame (D10: a wake, not a frame). `fs::metadata` and a
  plain read only; the reader stays out of the poll (K3).
- **Fixture** (rule 16). `lss_live.rs::write` sets mtimes seconds apart
  so two writes are two mtimes; the new case sets equal mtimes on
  purpose, and the module doc says which cases do which.
- **Injections.** The mtime-only key restored (red on the equal-mtime
  case); the settle re-read removed (red with a same-length B).

### M100c — costs and resource bounds, each with a kill rule

Kill rules are written here, before building, and judged against the
larger of the base's and a placement control's spread (rule 5), on arms
that exist and run the changed code (rule 19). M100c's figures go in a new
`results-costs-m100c.md` in `docs/`, as M98c's and M99b's did. GPU tasks
need the reference GPU free; each records the driver it ran on.

**T100.22 — the GPU blur's work is bounded by its capture: R-o-gpu-1.**

- **Red.** (a) `"Glass.material.blur = 1e9"` removed from `COSTLY` in
  `finite_odd_values_agree_across_backends` (`parity.rs:2582`): the run
  does not finish (the case M98 §7 recorded). (b) A count-based gate: every
  `KIND_BLUR` quad's `params.z + params.w + 1` at most its capture's
  width or height; at the base it is the sigma's window. The CPU search
  (`software::full_res_windows`) is counted too: 15 ms at sigma 1e6, 13.8 s
  at 1e9 (R9's probe).
- **Fix.** `l` and `r` are clamped to the capture's extent where
  `lib.rs:2649–2667` fills them; the window search stops at the surface's
  largest side. Every tap past the capture is already skipped
  (`shader.wgsl:425`), so no pixel changes: R9 read 0 bytes differing by
  more than 8 at every sigma.
- **Ships if** the finite-odd sweep with `blur = 1e9` restored finishes
  with 0 bytes differing by more than 8 between backends, and the
  count gate holds.
- **Kill rule K100.22.** *Arm:* `benches --bin glass-cost` at the default
  sigma (12), GPU time per frame. *Bound:* inside the larger of the base's
  and a placement control's spread. *If it fires:* the clamp moves to the
  CPU side only (the windows handed to the shader), the count gate stays.
- **Docs.** `parity.rs`'s `COSTLY` comment and M98 §7's reason ("both
  backends do work in proportion", false for the canvas) get a note.

**T100.23 — a glyph past the atlas's limit is drawn uncached, as the
canvas does: R-o-gpu-2.**

- **Red.** `r9-gpu/glassbig/src/bin/bigglyph.rs` as a `hostile_seams.rs` or
  `parity.rs` case on `Gpu::headless_limited` with
  `max_texture_dimension_2d = 4096`: "8" at 6,000 px. At the base canvas
  ink 21,812, GPU ink 0, `give_ups` 1; five more frames read resets 6 and
  give-ups 6. Assert the GPU's ink matches the canvas's and a second frame
  adds no reset and no give-up.
- **Fix.** The atlas's insert answers three ways (placed, full, never
  fits), and a glyph that never fits is drawn from its own coverage
  through a one-off texture, or skipped with its run kept, as the canvas
  draws it uncached (`GlyphCache::fill_miss`, `glyphs.rs:166`).
- **Siblings: the compiler** (rule 22). The three-way answer is an enum
  every atlas insert returns (glyph, path, image), matched without `_`, so
  each atlas decides "never fits" for itself. R9's below-the-limit
  observation (one large, mostly off-screen glyph grows the atlas to its
  power of two and keeps it) is measured and recorded with the row.
- **Kill rule K100.23.** *Arm:* the GPU text arms of `docs/results-gpu.md`.
  *Bound:* inside the spread (the common path takes the "placed" arm
  only). *If it fires:* the enum stays and the uncached draw moves out of
  line.
- **Injections.** "Never fits" read as "full" again (red: resets per
  frame).

**T100.24 — a short coverage slice draws what it has and panics nothing:
R-o-gpu-3.**

- **Red.** `Hole::Short` added to `hostile_seams.rs`'s `Holey` (the real
  `(w, h)`, the slice cut by one byte): at the base the GPU panics at
  `lib.rs:3965` ("range end index 120 out of range for slice of length
  119") and the canvas at `software.rs:448` ("index out of bounds: the len
  is 119 but the index is 119"), through `GlyphCache::fill_miss`'s
  refusal and `draw_uncached`.
- **Fix.** A coverage slice shorter than w×h is refused where it enters
  each raster (one function, answering a drawn-nothing glyph), and
  `blit_glyph`'s loop is bounded by the slice as its rustdoc says it is.
- **Siblings: the index.** Every consumer of a `TextPaint::coverage`
  slice (the canvas, the GPU's `write_texture`, `fulgurite-device`'s
  `lib.rs:521`, the glyph cache) found as the closures passed to
  `coverage` and the functions they reach; each runs the hostile seam
  (the device's `Band` joins `hostile_seams`' backends).
- **Injections.** The refusal removed from the device path alone (red on
  the `Band`).
- **Docs.** `TextPaint::coverage`'s contract states the slice length.

**T100.25 — the image atlas is judged on whole-surface draws:
R-o-gpu-4.**

- **Red.** An image arm in `atlas_shrink.rs`, from
  `r9-gpu/glassbig/src/bin/imgquiet.rs`: a 2100×1100 image drawn whole,
  121 partial draws over a corner away from it, then one draw that reaches
  it. At the base each round is 1 shrink, 1 growth and 1 re-upload (five
  rounds: shrinks 5, growths 5, uploads 6, 55,440,000 bytes uploaded).
  Assert `image_shrinks` = 0 and no upload after the first.
- **Fix.** `settle_image_atlas` (`lib.rs:2001`) returns early unless the
  draw covered the surface, as `settle_mask_atlases` (`:2023`) does since
  T98.26.
- **Siblings: the compiler.** One settle function for every atlas, taking
  the draw's coverage as an argument, so the rule cannot be carried to one
  atlas and not another; `AtlasStats` is destructured without `..` in the
  gate, so a new atlas's shrink counter must be asserted.
- **Kill rule K100.25.** *Arm:* the image arms of `docs/results-gpu.md`.
  *Bound:* uploads per frame unchanged (an exact count) and frame time
  inside the spread.
- **Injections.** The early return removed (red: 1 shrink a round).

**T100.26 — a long, thin image costs what it holds: R-o-gpu-5.**

- **Red.** `r9-gpu/glassbig/src/bin/strip.rs` as a test: a 20000×64 image
  (5.12 MB); assert `atlas_stats().image_size² × 4` within 16× the
  image's bytes. At the base it is 32,768² (4 GiB, 838×), and VRAM rose
  1,136 → 5,230 MiB on the RTX 4070.
- **Fix.** An image whose atlas square would exceed 16× its own bytes gets
  a texture of its own, sized to it (within the device's limit, split into
  tiles past it); the atlas keeps the near-square images T91.66 sized it
  for.
- **Ships if** VRAM for 20000×64 is at most 16× its bytes, read by the
  counted size (not `nvidia-smi`, which is a measurement, not a gate).
- **Kill rule K100.26.** *Arm:* the near-square image arms (1100 and
  2100 px, T91.66's). *Bound:* inside the spread; an exact count of
  uploads unchanged.
- **Injections.** The own-texture branch disabled (red, 838×).
- **Docs.** `docs/results-gpu.md`'s image atlas section (R-g-gpu-7's
  decision, its worst case now bounded).

**T100.27 — a GIF's peak is held to its limit whatever the order of its
frames: R-o-shell-1.**

- **Red.** `r9-shell/gifpeak` as a case in
  `crates/fulgurite-shell/tests/image_decode.rs` (its counting allocator):
  a screen of side S, one full S×S frame, then 1–4 frames of 1×1; the
  smallest limit that decodes is found by bisection and the peak measured
  at it (rule 25). At the base, side 1024, 1+1: limit 13,631,600 B, peak
  17,863,148 B (1.310×); the one-frame control 1.003×. Assert peak ≤ limit
  plus the decoder's ~37 KB tables, printed.
- **Fix.** The charge counts `scratch.capacity()` and the decoder's kept
  index buffer, not the current frame's size (`image.rs` `decode_gif`,
  `:513`, `held`).
- **Kill rule K100.27.** *Quantity:* the smallest accepted limit for a
  uniform-frame GIF (the existing `a_gifs_peak_is_held_to_its_limit`
  shapes), an exact number. *Bound:* unchanged; a rise means uniform files
  are over-charged and the charge is wrong.
- **Siblings: the program.** The sweep is over frame orders (large first,
  small first, alternating) and the existing uniform and tiny-frame cases,
  and the 1 MiB slack those cases allowed is replaced by the stated
  constant.
- **Injections.** The current-frame charge restored (red, 1.31×).
- **Docs.** `docs/results-images.md`'s bound.

**T100.28 — a `TextArea` owns its layout's buffers: T98.30's option C
(Q7).** Not an R9 finding; the owner's ruling of 2026-12-07
(`docs/plan-review-fixes-f0cbf519.md` §7, `docs/results-costs-m98c.md`
T98.30).

- **First, the check the ruling asked for.** Does glibc's dynamic mmap
  threshold already remove the churn in a running application? Counted,
  not timed: mmap and munmap calls per keystroke (`strace -c` or a
  counting preload shim, in a measurement recipe), over 200
  keystrokes in a 62 KB `TextArea`, after a warm-up of 1,000, in (a) the
  live showcase's `TextArea` demo driven through the agent and (b) a
  headless `Host`, each in a fresh process.
  At the base (`docs/results-costs-m98c.md`): 27 allocations and frees a
  keystroke, the largest 4,194,304 B, and 1.18 ms of churn with the
  threshold free in the arm. **If both read zero mmap and munmap calls a
  keystroke after warm-up**, the churn is the arm's, not an
  application's: the readings are recorded in `docs/results-costs-m98c.md`
  T98.30 and the task stops for the owner (Q7), building nothing.
- **Fix (if the churn is real).** The layout buffers a run past
  `ShapeScratch::KEEP_GLYPHS` (`text.rs:2528`) grows are lent by the
  caller: a `TextArea` holds an opaque buffer set the measurer fills and
  reuses, through a `TextMeasure` entry that takes it, and drops it with
  the area. The measurer itself keeps nothing past `KEEP_GLYPHS`, so
  `tests/font_heap.rs`'s `a_text_area_keeps_one_buffer_of_clusters`
  ("the measurer keeps N B ... after its text area is gone", bound 1 MiB)
  holds as it is: the area is gone, and its buffers with it.
- **Red.** The count arm committed as an `alloc_gate.rs`-shaped test
  (per-thread counter): 27 allocations a keystroke at the base; assert
  the steady state allocates no block past `KEEP_GLYPHS`' size. And
  `font_heap.rs` run against the fix with the buffers kept by the measurer
  instead (the first attempt's shape, 184,025,100 B): red, which shows the
  fix is the area's and not the measurer's.
- **Kill rule K100.28** (M98's, kept). *Arms:* `costs-m97d textarea`'s
  keystroke row with the threshold free and pinned, and the unselected
  paint row. *Bounds:* the threshold-free keystroke inside the pinned
  base's spread (the claim: 4.36 → about 3.2 ms); the pinned keystroke and
  the paint row inside the larger of the base's and a placement control's
  spread; `alloc_gate.rs`' text arms unchanged (exact);
  `font_heap.rs`' 1 MiB unchanged; K4 for any core change (`TextMeasure`
  is core). *If it fires:* the task is dropped and the cost stays
  recorded.
- **Docs.** `docs/results-costs-m98c.md` T98.30 (the verdict), the
  `TextMeasure` and `TextArea` rustdoc, `ShapeScratch`'s.

### M100d — text reach, `.lss` semantics, platform edges and docs

**T100.29 — a right-to-left sentence in `RichText` and `Markdown`:
R-o-widgets-text-3 (Q3).**

- **Red.** `r9-widgets-text/fz/src/bin/richrtl.rs` as a test:
  `RichText::new` and `Markdown::new` of "אחת שתיים שלוש" on a Complex
  stack: at the base `[("אחת", 0), ("שתיים", 32), ("שלוש", 74)]`, the
  logical first word leftmost. Assert, for an all-RTL paragraph, that the
  first logical word's x exceeds the last's.
- **Fix (Q3 (a)).** Documented now: `RichText`'s and `Markdown`'s rustdoc
  and `book/src/text.md` (whose per-run limit at `:402–406` a reader could
  take to cover this) name both widgets as laying words out left to right,
  and the test is committed as an expected failure with that reason (the
  doc's sentence is its assertion, rule 18). The build goes to the
  direction and translation milestone M92's D13 queued.
- **If Q3 is (b)** (build it): a paragraph level per `RichText` line from
  the shaper (`ParagraphBidiInfo`, T99.12), words placed in visual order
  per line, carets and hit testing through the same order; the test turns
  green and T100.1's sweep adds both widgets.

**T100.30 — a no-break space does not break a line:
R-o-widgets-text-5.**

- **Red.** `r9-widgets-text/fz/src/bin/nbsp.rs` in a 110 px window:
  `RichText` "Distance: 100\u{A0}km and 20\u{202F}%" places "100" at
  (68, 0) and "km" at (0, 20.3); Markdown the same. Assert no line break
  between two spans a no-break space joined.
- **Fix.** `RichText::split_plain` (`rich.rs:412`) and Markdown's word
  split break only at break opportunities: a no-break space (U+00A0,
  U+202F, U+2007) joins its neighbours into one
  unbreakable span that keeps the space's own width; the accessible value
  keeps the character.
- **Siblings: the program.** Every catalogue kind that breaks lines
  (`Label`, `TextArea`, `Selectable`, `RichText`, `Markdown`,
  `RichTextEditor`; found as the kinds whose line count rises as their
  width shrinks) is swept with each no-break character at the break point;
  none breaks there. Printed, floor: RichText.
- **Injections.** `split_whitespace` restored (red on RichText and
  Markdown).

**T100.31 — the input method's cursor reaches the widget:
R-o-platform-2.** Read only: **shown first.**

- **Red.** Type-level first: `Composition::Preedit(&str)`
  (`event.rs:159–166`) has no field for winit's cursor range, and
  `lib.rs:3600` matches `Ime::Preedit(text, _)`. The behavioural red is a
  window test feeding `Ime::Preedit("あいう", Some((3,3)))` then
  `Some((0,0))` through the window crate's IME arm into a session:
  `Session::caret_rect` answers the same rect at the end of the preedit
  for both at the base. Assert they differ, at the first and the third
  character. If the window crate's arm cannot be driven without an input
  method (Xephyr has none), the test calls the arm's handler with a
  synthetic `Ime` event, which is what the arm receives.
- **Fix.** `Composition::Preedit` gains the cursor (a byte range inside the
  preedit, or `None` to hide the caret); API break, which M92's D4 allows.
  `TextInput`, `TextArea` and every widget composing through them place
  the caret inside the preedit; `set_ime_cursor_area` follows it.
- **Siblings: the compiler.** Every `match` on `Composition` is a call
  site the new field makes the compiler show.
- **Injections.** The cursor dropped in the arm again (red).
- **Docs.** `Composition`'s rustdoc; `docs/plan-desktop.md` T14.8 gets a
  note.

**T100.32 — a `box-shadow` declaration replaces the whole shadow:
R-o-core-style-lss-1 (Q5).**

- **Red.** `r9-core-style-lss/probe/src/main.rs` as a cascade test in
  `crates/fulgurite-lss` (or `fulgurite-shell/tests/lss_parity.rs`): `.x {
  box-shadow: 0px 8px 16px #ff000080 }` and `#card .x { box-shadow: 24px
  }` on one node; at the base the result keeps offset (0, 8) and the red
  colour. Assert `shadow_offset.is_drop()` and `shadow_color ==
  SHADOW_COLOR`. The colourless full form over red, and `none` over the
  full form, are cases beside it.
- **Fix (Q5 (a)).** `box_shadow()` (`lower.rs:2231`) lowers every form to
  all three setters (`shadow`, `shadow_offset`, `shadow_color`), with the
  drop and the default colour for the parts the form omits; both the
  compile-time and the live lowering share the function.
- **Siblings: the program.** Every `.lss` shorthand that lowers to more
  than one setter (read from `fulgurite_lss::lower::PROPERTIES`; `padding`,
  `border`, `box-shadow`, and any other the table holds) is tested for
  whole replacement: a later full declaration over an earlier one leaves
  nothing of the earlier. Printed, floor: `box-shadow`.
- **Injections.** The one-length form lowered to `shadow` alone (red).
- **Docs.** `book/src/styling.md:456`, `Takes::BoxShadow`'s rustdoc.
- **Checks.** No core change expected; `just firmware-delta` if
  `include_lss!` output moves.

**T100.33 — an unbounded axis is decided the same way for the offer and
the box: R-o-core-style-lss-2.**

- **Red.** An unbounded case in `crates/fulgurite/tests/size_limits.rs`'s
  `an_aspect_ratio_holds_under_both_axes_constraints`: offer (INF, INF),
  `ratio().width(FILL).max_width(300)`. Assert the box `resolve_self`
  gives for content laid out in `within_own_size`'s offer has that offer's
  height. At the base: 67.5 against 168.75 (R9's `ratio.rs`; the skeptic
  settled it by reading, so this is the first run of the committed case).
- **Fix.** `limited_offer` (`ops.rs:1067`) and `limited_box` (`ops.rs:1126`)
  decide "is this axis set" by one function: `Fill` under an infinite
  offer stays open whatever `max-width` says, which is `limited_box`'s
  rustdoc and contradicts `limited_offer`'s own.
- **Siblings: the program.** A sweep over every combination of `Length`
  kind, `min`/`max` limits, `aspect-ratio` and bounded or unbounded offer
  on each axis (generated, printed with its count): the content's offer
  and the box agree on each axis.
- **Injections.** The narrowed maximum restored in `limited_offer` (red).
- **Checks.** Core: `just firmware-delta`, `just stack`.

**T100.34 — the reload bar's header comes from the swap that wrote it:
R-o-platform-3.** Read only: **shown first.**

- **Red.** A unit test of the header's choice (`lib.rs:1407–1414`)
  through the sequences R9 names, using the window crate's handlers
  headlessly as T99.16 did: (a) a swap that refuses a shader (warning
  names `swatch`, count 1), then an open whose program's shaders compile:
  at the base the count becomes 0 and the header RESET; (b) a swap whose
  warning is a kept-state reset, then an open whose backend refuses a
  shader: header WARNED, body silent. The GPU leg of `just
  hot-window-drive` gains (a) with a `Request::OpenWindow` after the
  invalid-WGSL step. If the handlers cannot reach the header without a
  GPU window, the live leg is the red showing.
- **Fix.** The swap's own record (`shaders_refused` and the warning,
  written together at `lib.rs:2057`) decides the header; the opens and the
  device-loss move (`lib.rs:3310`, `:3477`) add to `app.reloads`'
  installs count and never to the swap's record, which their comment
  already claims.
- **Siblings: the index.** Every write to a `Hot` field (printed): each
  is in the swap or named as an install's, and an install's never feeds
  the bar.
- **Injections.** The open's overwrite restored (red on (a)).

**T100.35 — an assistive-technology action is input: R-o-platform-4.**
Read only: **shown first.**

- **Red.** A live leg in `just a11y-drive`: the AT-SPI Focus action twice
  on the focused button; at the base `app.presents` is expected to rise by
  one on the second (R9 read it from `lib.rs:2526`, `windows.rs:331` and
  `pacing.rs:265`). And `app.perf` reports no input latency for an AT
  Click. If either reads otherwise, that half is recorded `not-reproduced`.
- **Fix.** The `UserEvent::A11y` arm calls `ask_input_redraw` and stamps
  `input_at`, as the Ime arm does (`lib.rs:3604`); `Session::a11y_action`
  (`session.rs:1522`) answers whether anything changed, so a no-op action
  presents nothing.
- **Siblings: the index.** Every `request_redraw()` call in
  `fulgurite-winit/src` is inside `Slot::ask_redraw` or carries a reason
  (an Expose-like platform request); a scan prints them. Plant
  (`build`): a bare `request_redraw()` in a `UserEvent` arm.
- **Injections.** `w.request_redraw()` restored in the A11y arm (red on
  the presents count).

**T100.36 — an exported recording refuses a window step by name:
R-o-agent-reload-macros-4.** Read only: **shown first.**

- **Red.** In `crates/fulgurite-agent/tests/session.rs`: note
  `input.click`, then `app.quit` (reply ok), export with `export_fn`,
  include the result and run it: it is expected to panic at the `app.quit`
  step with "failed", while `replay` returns `WindowOnly`.
- **Fix.** `export_fn` (`session.rs:341`) reads `method_class` as `replay`
  does (`:288`): a window step is exported as a comment naming it and the
  refusal, or the export refuses with `WindowOnly`.
- **Siblings: the compiler.** One function maps a `MethodClass` to what
  replay and export do with it, matched without `_`; both call it.
- **Injections.** The class check removed from export (red).

**T100.37 — `state()`'s rustdoc says what a broken live sheet draws:
R-o-core-style-lss-3 (Q6).** Read only: **shown first.**

- **Red.** `lss_live.rs`'s broken-save leg with a good edit before the bad
  one, asserting the rustdoc's claim (the good edit's colour survives): at
  the base it is expected to show `COMPILED_INK`. Committed as the reading
  in the commit body, not as a failing test.
- **Fix (Q6 (a)).** The rustdoc at `lss.rs:416–418` says a live window
  falls back to the sheet the build compiled in, as `program.rs`'s
  `read_lss` (`:249–256`) and the test's own comment say.
- **If Q6 is (b):** `read_lss` keeps the last good sheet, the test's
  assertion becomes the last good colour, and the rustdoc stands.

**T100.38 — the tray manifest says the gate passes: R-o-platform-5.**
Read only: **shown first.**

- **Red.** `scripts/check_tray_symbols.sh` run at the commit and its
  figure printed beside the manifest's sentence
  (`crates/fulgurite-winit/Cargo.toml:320–322`, "reads more and is red").
- **Fix.** The comment cites "K90c: the decorations return"
  (`docs/results-desktop-integration.md`: 3,281,768 B against 3,300,000,
  passing) and drops the stale reading.

**T100.39 — the book's first page states what its snippets are:
R-o-embedded-docs-goals-2.**

- **Red.** R9's count, made a check: a scan of `book/src/*.md` for
  ```` ```rust ```` blocks without `{{#include}}` returns 18 (layout 5, text
  4, styling 4, containers 2, hot-reload, custom-widget and overlays 1
  each), against `book/src/index.md:18–20`'s "included from a file".
- **Fix.** The sentence says every snippet is included from the
  repository or executed by `just book`, which is AGENT.md's book rule 2.
  `scripts/check_book_includes.sh` prints the two counts.

**T100.40 — §8 of the competitive results says one thing about the CPU:
R-o-embedded-docs-goals-3.**

- **Red.** `grep -n 'owner confirmed on 2026-11-22\|has not confirmed it'
  docs/results-competitive.md` returns both statements in §8, and line 67
  names the i9-13900KF.
- **Fix.** The R-g-close-14 bullet and the method section are made to
  agree with the owner's confirmation of 2026-11-22 (figures from
  2026-11-18 on are the i9-14900K's); M92's ledger row
  (`docs/plan-goal-fixes-d06e7bec.md`) gets a note.

### M100's close — the measurement round

**T100.41 — the goals measured again: speed, embedded and mobile.** Not a
finding. R9 §2 judged speed and mobile "not judged": no bench, comparison
or Android run since M92's figures, from before seven milestones.

- **Runs**, each a measurement recipe and never a gate (the owner's rule:
  nothing in `just ci` depends on an idle machine): `just compare`
  (`docs/results-competitive.md` §8), `just compare-embedded` (§9, the
  LVGL arm), `just consumers` (`docs/results-consumers.md`, the five
  consumers and Android's headroom, 4.7 KB at M92), and `just
  mobile-drive` on the emulator. Each quiet, beside its baseline commit
  re-measured in the same session, judged by median and p90 as M92's
  close was (`docs/results-load-independence.md`).
- **Records.** Each doc gains a dated section at M100's last close commit;
  R9 §2's speed and mobile rows are re-judged in
  `docs/results-review-fc924cb5.md` as an addendum, not rewritten.
- **Why a task and not §5.** The verdicts the queue quotes rest on M92's
  LOADED run at `6cbbc9eb`; a fix plan that closes without them leaves two
  of seven goals unread for another round. It gates nothing, so a reading
  that regresses is filed as `R-o-close-<n>` with its figure, not a close
  failure.

## 3. Order and closes

| Group | Tasks | Depends on | Closes on |
|---|---|---|---|
| M100a | T100.0–T100.10 | Q1, Q4, Q8, Q9; first; K100.10's arm before T100.10; T100.7's scan and T100.8's directories use T100.11's library when it has landed, else land their index half at M100b's close (rule 13) | `just ci-verify` |
| M100b | T100.11–T100.21 | Q2, Q9; beside M100a; T100.11 before T100.12–T100.16 | `just ci-verify` |
| M100c | T100.22–T100.28 | Q7, Q9; the reference GPU free (T100.22–T100.26); each kill rule's arm before its fix | `just ci-verify` |
| M100d | T100.29–T100.40 | Q3, Q5, Q6, Q9; T100.29 and T100.30 after T100.2 (the same `rich.rs` layout) | `just ci-verify` |
| close | T100.41 | every group's code in | its docs land before M100's last `just ci-verify` |

M100a goes first: the five S2s are user-facing and three sit in families
M98 and M99 already claimed closed. M100b does not wait for it: its scans
and gates change no behaviour, and T100.11 is the showing for five of its
findings. M100c needs the GPU and judges each fix by its own arm; it may
run beside either. M100d waits only for T100.2.

Closes may share one record when each group's last commit is an ancestor
of the green run's commit; each queue entry cites its record's SHA. Before
each close's `just ci-verify`, CI's display is fresh (rule 12).

**Where this plan departs from R9 §6's grouping, and why.**

- **R-o-shell-2 is whole in M100b**, not split into a test half in M100b
  and a fix in M100c. It is not a cost: its defect is the fixture's
  ("mtimes seconds apart", theme 3), and the fix is three lines in the
  key; one finding, one task.
- **R-o-shell-1 is whole in M100c**, with its test in the same task: the
  red and the fix share the bisection, and the kill rule is the uniform
  case's limit.
- **R-o-gpu-2 and R-o-gpu-3 are M100c tasks of their own** (R9 put them
  in M100c as "correctness items in the same files"): each has its own red
  and its own family, so each is one task.
- **T100.11 is a task that closes nothing**, as M99's T99.0 was: the
  corpus is the showing for R-o-gates-1..4 and R-o-gpu-6, and their fixes
  turn it green one by one.
- **The S4 docs are one task each** (T100.37–T100.40), so each ledger row
  cites one commit.
- **T100.41 is a task**, not R9's "at M100's close" note left in §5: it
  is the only route by which the speed and mobile verdicts are read again
  before the next round.

## 4. Questions for the owner — open

Asked 2026-12-09, each with a recommended answer and what changes
otherwise. Q1–Q5 are R9 §6's Q2–Q6, rephrased; R9's Q1 is settled (§0) and
its Q7 (the base) is this plan's premise, since `fc924cb5` is M99's close
plus docs. Q6–Q9 are this plan's.

| | Question | Recommended | If otherwise |
|---|---|---|---|
| Q1 | R-o-critic-1: past nine clip scopes, how do the canvas and the `Band` keep a closed scope's sibling? | **(a) Exact on every raster** (T100.10): a closing deep scope re-derives the fold from the list's still-open scopes; no memory, no cost under nine levels; judged by K4 and K100.10 | (b) If K4 or K100.10 fires: the fold is recorded as a cross-backend limit, the GPU stays exact (R9: making it fold too hides siblings everywhere), and a new lint refuses a tree deeper than `MAX_CLIPS` clip levels at boot. (c) `MAX_CLIPS` raised to the catalogue's deepest nesting plus a margin: 16 B of stack a level on every firmware, and the defect returns one level further down |
| Q2 | The index's scans: harden every one with a shared spelling corpus, or retire those with a behavioural backstop (`frame_take`, whose backstop is `alloc_gate.rs`)? | **(a) The corpus for all, retire none in M100** (T100.11–T100.16): a meta-test holds each scan to every spelling of the roles it reads, or to its stated blind spots | (b) Retire `frame_take` and `case_fold`, the two whose families have behavioural gates; their claims are withdrawn from AGENT.md and their headers, and R-o-gates-1 and -2 close `decided-against` with the backstop cited |
| Q3 | `RichText` and `Markdown` lay a right-to-left sentence out left to right. Build the word order, or document it? | **(a) Document it now** (T100.29) in both widgets' rustdoc and `book/src/text.md`, and route the build to the direction and translation milestone M92's D13 queued | (b) Build it in M100d: a paragraph level per line from the shaper, words placed in visual order, carets and hits through the same order (T100.29's "if (b)") |
| Q4 | `SplitPane` and `PaneGrid` claim 6 px of a pane's scrollbar. What does the grab margin yield? | **(a) The pane is asked first for the margin on its side**, and the margin is the divider's only where no child answers (T100.4); the bar itself stays the divider's | (b) The margin shrinks to the bar plus 2 px on each side, a smaller target than the 18 px the comment argues for accessibility. (c) The margin stays and scrollbars inset away from a divider |
| Q5 | `box-shadow` composition across rules? | **(a) CSS's: one property, replaced whole** (T100.32): every form writes all three setters, with the drop and the default colour for what it omits | (b) Field by field as now, and `book/src/styling.md` and `Takes::BoxShadow` say that a later short form keeps an earlier offset and colour; R-o-core-style-lss-1 closes `decided-against` |
| Q6 | A live window reads a sheet it cannot load. Which sheet does it draw? | **(a) The compiled sheet**, as the code and `lss_live.rs` pin; `state()`'s rustdoc is corrected (T100.37) | (b) The last good sheet: `read_lss` keeps it, the test is re-pinned, and a broken save no longer reverts earlier good edits |
| Q7 | T98.30's option C: if T100.28's first check finds no mmap churn a keystroke in a running application after warm-up, is option C still built? | **(a) No**: the readings are recorded in `docs/results-costs-m98c.md`, the churn is the arm's (a fresh allocator), and the task closes with nothing built | (b) Build it anyway for the allocation count (27 a keystroke, the largest 4 MiB, to none), under the same kill rule |
| Q8 | R-o-widgets-text-1: paint and carets disagree on a wrapped line's direction. Which moves? | **(a) Paint**: a line is reordered at its paragraph's level (UAX #9; what the clusters, `Label` and `TextInput` do), so the text paint path is told the paragraph's direction; `Painter::text_run`, `Cmd::Text` and the wire change (D4 allows it) (T100.1) | (b) The clusters: `reline` reshapes a line alone when its direction differs, following paint's reading; no API change, and a wrapped continuation line starting with Hebrew is laid out right to left inside a left-to-right paragraph |
| Q9 | Stop rule: how many **new** `R-o-close` members before a group stops fixing new ones, closes, and re-plans the rest? | **10 for M100a, 10 for M100b, 5 each for M100c and M100d.** T100.0, T100.3, T100.4 and T100.5 enumerate catalogue families for the first time, and T100.11's corpus meets all seventeen scans at once | A lower cap re-plans sooner; a higher one lets a group run long. Either way R9's 39 are fixed in their groups |

## 5. What this plan does not do

- **No whole-repository review before M100 closes** (R9 §6). A targeted
  round over R9 §5's unread list is the next review, as R8 was over R7's.
- **No scan widened by one more spelling** (rule 3, rule 24); a spelling
  enters the corpus.
- **No GPU fold to buy clip parity** (R9 §6): the GPU stays exact under
  every answer to Q1.
- **No new capability milestone** until M100a closes: `fulgurite-video`,
  native `muda` and M86's stopped transitions stay where they are.
- **No kill rule judged on the base binary alone** (rule 5).
- **No new crate in core or the default window graph** (K2, rule 20).
- **Not filed, and not built:** R9 §5's "dismissing press against pointer
  capture" (the swallow arm in `pass.rs::overlaid` never ends
  `input.capture`), which the critic read and did not demonstrate. It
  belongs to the next targeted round's Host probe.

### Known open, not in scope

These stay open and are listed so they are not lost.

- **R-h-platform-2:** open; no Mac to show it on.
- **K84b:** `fulgurite-video` stays deferred until the GStreamer
  development libraries are installed.
- **R-g-close-55:** an Android activity relaunch hangs the window, because
  winit drops the destroy event. Owner decision pending since M92.
- **R-g-desk-6's other half:** Wayland, minimised and Windows are open
  (M94c split it).
- **R-close-5:** Basic's multi-face path, about 60× Latin at 100 KB,
  accepted as measured (M91).
- **K86b:** M86 stopped at T86.1; T86.2–T86.4, T64.13 and T64.14 are not
  built.
- **Kerning's residual under Basic:** 2.3 px, recorded by T99.14
  (`docs/results-text.md`); fontdue does not kern.
- **From M64:** live reload misses `@fills` and `@media`; run-time classes
  reach leaves only.
- **R9 §5's unread list:** `gesture.rs`, `drag.rs`, `anim.rs`,
  `pacing.rs`, `inbox.rs`, `spawn.rs`, `bind.rs`, `i18n.rs`, `inline.rs`,
  `num.rs` and core's `menu.rs`; `ucd.rs` against the pinned UCD;
  `wire.rs` unfuzzed; `fulgurite-device` past `Band`'s paint paths and
  touch promotion on a real stream; `fulgurite-reload`'s internals
  (stamp-mismatch, panic-in-boot and shader-refusal swaps not driven);
  `answer_agent`'s routing (`fulgurite-winit/src/lib.rs` 2780–3250) and
  `serve_requests`' clipboard and screenshot answers; the agent audit's
  probe against `Selectable`'s ellipsis. T100.10 takes the clip seams,
  T100.17 the injection into M99a's two headline gates, and T100.41 the
  speed and mobile readings; the rest is the next targeted round's.

## 6. What the review of this plan found

Reserved. This plan has not been reviewed; a review's findings, and what
each changed, go here before Q1–Q9 are decided.

## 7. What building found

Nothing yet; filled while building, one entry per departure from a task
as written.

## Appendix — every finding, its task and its status

<!-- ledger:start -->
| finding | severity | task | status | note |
|---|---|---|---|---|
| R-o-core-frame-1 | S2 | T100.0 | open | Tab under a window-anchored non-passive popup in a modal walks out of the span; `modal_tab.rs` |
| R-o-core-style-lss-1 | S3 | T100.32 | open | a later short `box-shadow` keeps an earlier offset and colour (Q5) |
| R-o-core-style-lss-2 | S3 | T100.33 | open | offer and box decide an unbounded `Fill` axis differently; 67.5 against 168.75 |
| R-o-core-style-lss-3 | S4 | T100.37 | open | read only; `state()`'s rustdoc against the compiled fallback (Q6) |
| R-o-widgets-text-1 | S2 | T100.1 | open | wrapped bidi `TextArea` caret 115.4 px from its glyph (Q8) |
| R-o-widgets-text-2 | S2 | T100.2 | open | `RichText` and `Markdown` wrap at the offer; `wrapper_contract`'s one-node branch blind |
| R-o-widgets-text-3 | S3 | T100.29 | open | RTL words placed left to right (Q3) |
| R-o-widgets-text-4 | S3 | T100.6 | open | insert leaves the caret inside a grapheme; preedit end likewise |
| R-o-widgets-text-5 | S3 | T100.30 | open | a no-break space breaks a `RichText` line |
| R-o-widgets-other-1 | S2 | T100.3 | open | open lists publish no keyboard row; `a11y_follows_keys` judged with popups closed |
| R-o-widgets-other-2 | S2 | T100.4 | open | the divider's grab margin takes 6 of 8 scrollbar columns (Q4) |
| R-o-widgets-other-3 | S3 | T100.5 | open | a collapsed `RangeSlider` cannot widen by key or `Increment` |
| R-o-shell-1 | S3 | T100.27 | open | a GIF's peak 1.31x its limit with a large frame first |
| R-o-shell-2 | S3 | T100.21 | open | a second write in one mtime tick is missed by the live `.lss` |
| R-o-shell-3 | S3 | T100.20 | open | contrast walk reads through `StrokedRect` and `Line` ink |
| R-o-platform-1 | S3 | T100.7 | open | a disabled tray entry reaches `on_menu` |
| R-o-platform-2 | S3 | T100.31 | open | read only; the preedit cursor is dropped |
| R-o-platform-3 | S3 | T100.34 | open | read only; an open or device loss overwrites the swap's shader count |
| R-o-platform-4 | S4 | T100.35 | open | read only; an AT action always presents and is never timed |
| R-o-platform-5 | S4 | T100.38 | open | read only; the tray manifest says a passing gate is red |
| R-o-gpu-1 | S3 | T100.22 | open | GPU blur work unbounded in sigma; 3.52 s at 1e6 |
| R-o-gpu-2 | S3 | T100.23 | open | a glyph past the texture limit draws nothing and resets the atlas each frame |
| R-o-gpu-3 | S3 | T100.24 | open | a short coverage slice panics both backends |
| R-o-gpu-4 | S3 | T100.25 | open | the image atlas shrinks on partial draws and re-uploads |
| R-o-gpu-5 | S3 | T100.26 | open | a 20000x64 image holds 4 GiB of atlas |
| R-o-gpu-6 | S3 | T100.16 | open | `cache_bounds` skips tuple, one-line and attribute-prefixed fields |
| R-o-agent-reload-macros-1 | S3 | T100.8 | open | `input.fill` refuses a correct U+2028/U+2029 fill |
| R-o-agent-reload-macros-2 | S3 | T100.9 | open | `input.fill` presses Enter in a single-line field before refusing |
| R-o-agent-reload-macros-3 | S3 | T100.19 | open | `expect_visible` passes a node clipped by its scroller |
| R-o-agent-reload-macros-4 | S4 | T100.36 | open | read only; export emits a window step replay refuses |
| R-o-gates-1 | S3 | T100.12 | open | `case_fold` passes UFCS and function-pointer folds |
| R-o-gates-2 | S3 | T100.13 | open | `frame_take` passes a reassignment and a UFCS drain |
| R-o-gates-3 | S3 | T100.14 | open | `cfg(not(test))` and `cfg(any(.., test))` read as test code |
| R-o-gates-4 | S3 | T100.15 | open | `line_breaks` does not see byte literals |
| R-o-gates-5 | S3 | T100.17 | open | read only, plausible; `damage_covers` (b) has no landing floor |
| R-o-embedded-docs-goals-1 | S3 | T100.18 | open | `Option` priced at 0 B a level, -24 B at depth 14; no `Option` or `Either` series |
| R-o-embedded-docs-goals-2 | S4 | T100.39 | open | the book's first page says every snippet is included; 18 are inline |
| R-o-embedded-docs-goals-3 | S4 | T100.40 | open | §8 of the competitive results contradicts itself on the CPU |
| R-o-critic-1 | S3 | T100.10 | open | past nine clips the canvas and `Band` drop a closed scope's sibling; 1,088 px against 64 (Q1) |
<!-- ledger:end -->

**Carried from M98, not an R9 finding.** `check_review_ledger.py` reads
only the table above and only ids R9 defines, so this row is kept by hand.

| item | origin | task | status | note |
|---|---|---|---|---|
| T98.30 option C | the owner's ruling, 2026-12-07 (`docs/plan-review-fixes-f0cbf519.md` §7) | T100.28 | open | a `TextArea` owns its layout buffers; `font_heap.rs`' 1 MiB kept; first checks glibc's threshold (Q7) |
| measurement round | R9 §2, §6 | T100.41 | open | `just compare`, `compare-embedded`, `just consumers`, `just mobile-drive`; recipes, not gates |
