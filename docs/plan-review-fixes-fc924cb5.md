# M100 — fixing the review at `fc924cb5`

> **Written 2026-12-09.** The review is `docs/results-review-fc924cb5.md`
> ("R9"), the ninth whole-repository review, run at M99's close. **39
> findings, none refuted: no S0 or S1, 5 S2, 28 S3, 6 S4**; 32 shown by a
> probe, 7 by reading only. This plan fixes all 39 in four groups, each
> closing on its own `just ci-verify`, and carries one task the owner ruled
> into M100 before the review ran: **T98.30's option C** (a `TextArea`
> owns its layout buffers, ruled 2026-12-07). **Revised 2026-12-09 after
> three adversarial reviews of the plan** (48 findings, 13 blocking: 46
> applied, 2 applied in part, none rejected outright; §6), which rewrote
> the clip fix by path, the option C check and two of the user-facing fixes
> whose first form would have lost text or a target. **Q1–Q10 DECIDED
> 2026-12-09, all as recommended** (§4); the owner's go came the same
> day. **M100a and M100b DONE 2026-12-11: `just ci-verify 219aaa0c`
> green** (39 steps, 0 failed, 0 skipped), one record for both. **M100c
> and M100d DONE 2026-12-12: `just ci-verify b6c31042` green** (39 steps,
> 0 failed, 0 skipped), one record for both; the run at `5edce8e2` failed
> two lists M100's own commits left stale (R-o-close-14). Ledger: 52 of 53
> fixed at that close; R-o-close-12, ruled by the owner on 2026-12-12, is
> fixed since (`c58beb8f`: a division-free texel index on every raster),
> 53 of 53, on its own `just ci-verify 338d1766` green (39 steps, 0
> failed, 0 skipped). **T100.41 done 2026-12-12**: speed and mobile
> re-judged partly met (R9 §2's addendum); two open items for the next
> round; R-o-close-15 found and fixed on the way (54 of 54).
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

- **Red.** `r9-core-frame/probe/tests/modal_tab.rs` as a new committed test,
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
  taken here before the fix and recorded, or recorded as not red. A third
  fixture clears focus inside the open modal (its focused control made
  disabled, `pass.rs:1406–1412`), then Tab (PR-F-8).
- **Fix.** The rule is "a modal is open and holds a focusable": then Tab
  and Shift+Tab walk the modal's span from any focus, `None` included, as
  the `overlaid` branch already does whatever the focus (`pass.rs:601–605`).
  A modal with nothing focusable leaves focus behind it, as M44/T44.9
  decided. dispatch_at's Tab branch (`pass.rs:1439–1441`) takes the same
  scope as the arrow climb (`walk_root`, `:2312`).
- **Siblings: the compiler** (rule 22). A walk is handed a FocusScope, a
  newtype only `scope_of(&trap, focus, table.len())` constructs (PR-F-8,
  PR-S-10): deleting the two whole-table wrappers (`pass.rs:2542`, `:2615`)
  is not enough, because `next_focusable_in` is `pub` and takes any `Range`
  (`tests/visible.rs:236`, `:264` pass `0..table.len()`; `driver.rs:861`,
  `:1414` call it). With the newtype, a walk without a scope from the trap
  does not compile; a test that wants the whole table asks `scope_of` with
  no modal. Four calls use the whole-table walks at `fc924cb5`
  (`pass.rs:626–627`, `:1439–1441`); the commit body prints every walk call
  and the scope it is handed. **And the program**: the event matrix
  (`crates/fulgurite-widgets/tests/event_matrix.rs`, whose modal holds one
  button) gains a setup column, "focus inside a modal, the top overlay
  above it", enumerated over the classes `overlaid` distinguishes
  (`(is_modal, consumes, passive)`, `pass.rs:577–580`), not over widget
  kinds: each class reachable in the catalogue gets one member placed in
  the modal (floor: the window-anchored `Popup` and a `Toast`), plus the
  cleared-focus row, crossed with every `KeyKind` and `ActionKind` the
  matrix enumerates; the rule is "focus stays in the span, no handler
  outside it runs". The classes are printed with the member each used.
- **Injections.** The whole-table walk restored at `:1441` (it must be
  written through `scope_of` with no trap, so the injection names the
  scope; red on the window-anchored member, by name); the `None` focus
  walked over the whole table (red on the cleared-focus row); the trap
  removed from the arrow climb (red on arrows, showing the column reaches
  more than Tab).
- **Docs.** `pass.rs`'s module doc on the trap; T98.1's claim in
  `docs/plan-review-fixes-f0cbf519.md` gets a note citing this task.
- **Checks.** Core: `just firmware-delta`, `just stack`.

**T100.1 — a wrapped bidi line's carets sit on its glyphs:
R-o-widgets-text-1 (Q8).**

- **Red.** `r9-widgets-text/fz/src/bin/areabidi.rs`'s case, committed as
  `crates/fulgurite-shell/tests/bidi_wrap_carets.rs` (Complex, the pinned
  Noto Sans plus Noto Sans Hebrew stack under `FULGURITE_REQUIRE_FONTS`,
  rule 21): a `TextArea` at `Fixed(166)`, 16 px, holding "hello world
  שלום עולם more text here". **The oracle is the raster, not the
  measurer** (PR-S-3): R9's probe took "the painted glyph edge" from
  `m.shape(line, …)` on each line alone, which imitates paint and would
  stay red, or prove nothing, once paint changes. The test renders the
  area through the shell's `Canvas` with a recording `TextPaint` that logs
  where the canvas places each glyph (its cluster byte and x), and
  compares `caret_rect` x for each grapheme with that placement. At the
  base R9 read 115.4 px apart at byte 27; the committed test reads its own
  figure from the raster and prints it. The sweep is `wrapdir.rs`'s three
  strings at widths 60 to 150 (at the base 11 lines differ by 31.5 to
  115.4 px, each one whose own base direction differs from its
  paragraph's), **plus** a neutral at a line edge ("abc שלום (עולם)"
  wrapped before "(") and an isolate left open across a break (PR-F-7).
  Bound: 1 px, printed with the largest difference and the line; Q8 says
  what the last two strings are held to.
- **Fix (Q8 (a)).** UAX #9 reorders a line at its paragraph's embedding
  level, which is what the clusters do (T99.13's L1 and L2) and paint does
  not: the canvas shapes each painted line alone and takes the line's own
  first strong character (`crates/fulgurite-text/src/lib.rs:973`). Paint
  is told the paragraph's base direction **in `TextLook`'s free bits**
  (`style.rs:1184–1202`: alignment in bits 0–1, decoration in 2–3, bits
  4–7 free; PR-F-7). `TextLook` already flows through `Painter::text_run`,
  `Cmd::Text`, the wire (`wire.rs:276`) and `TextPaint::place`, and the run
  caches already key on it (GPU `runs.rs:151`, `:159`, and the canvas's
  kept store), so no `Painter` argument is added, `Cmd` does not grow
  (`glass_cmd.rs:19` pins it at 60 B, PR-R-10), and no cache key can miss
  the direction. `from_bits` and the wire version change. The residual
  Q8 names (a neutral or an isolate resolved against the line alone) is
  measured by the sweep's last two strings and held as Q8 decides.
- **Siblings: the program.** Every widget that paints wrapped text with
  carets or hit testing under Complex: `Label`, `Selectable`, `TextArea`,
  `RichTextEditor`, enumerated as the catalogue kinds whose observe
  publishes text and whose paint emits more than one text run for one
  paragraph at a narrow width (printed, floor: `TextArea`). Each runs the
  sweep; the hit test (a press at each placed glyph's centre lands on its
  byte) is asserted beside the caret.
- **Injections.** Paint told the line's own direction (the base: red by
  line); the direction bit dropped in the wire's encoding, caught by a
  `wire.rs` round-trip test that compares every `Cmd::Text` field (the
  wire is not on `gpu-parity`'s path, which renders in process; PR-S-3);
  the direction ignored by the GPU's `TextPaint::place` alone (red on
  `gpu-parity`, which holds canvas and GPU to one another).
- **Docs.** `TextLook`'s rustdoc (the bit), `TextArea`'s rustdoc on bidi,
  `docs/results-text.md`'s bidi section, `book/src/text.md`.
- **Checks.** Core changes (`TextLook`, wire): `just firmware-delta`, `just
  stack`; `glass_cmd.rs`'s 60 B pin unchanged. **If K4 fires**, the
  direction moves to Q8 (c)'s marker carrier, which changes no core type.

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
- **Siblings: the program.**
  `crates/fulgurite-shell/tests/wrapper_contract.rs`'s own-size family
  (`own_size_rows`, `:76`) judged leaves by "in-flow nodes", so a one-node
  leaf took the "one node, its parts are not nodes" branch (`:106`) and
  passed whatever its spans did. That branch now judges the **leaf's own
  text runs**: every text command a leaf emits, measured by its ink
  before its clip (`display::cmd_ink`, T99.3), lies inside the node's
  content box when the node is `Fixed` narrower than its offer. The file's
  cases are closures written by hand (`:264–362`), and the catalogue check
  beside them holds containers only, so a second catalogue check is added
  (PR-S-12): every catalogue leaf that emits a text run (the display list
  says which) has a case, printed, floor: `RichText`, `Markdown`, `Label`,
  `TextArea`. **Each member asserts that it can overflow** (rule 26): its
  unwrapped text is wider than the case's box (`BOX_W`, 200 px, `:43`),
  printed, so a text that fits cannot pass vacuously. `RichText` gains its
  row.
- **Injections.** The offer restored in `rich.rs:532` (red on RichText and
  Markdown by name); the offer put back into a fixed `TextArea`'s
  `own_inner_w` (R9's injection: red on TextArea, showing the family
  reaches beyond the two); a leaf's case removed (red from the catalogue
  check by name).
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
  the catalogue can open, with the openers enumerated rather than listed
  (PR-S-20): for each focusable node, every `ActionKind` and `KeyKind` the
  matrix knows is tried as an opener on a fresh catalogue, and kept when
  `open_overlays()` rises; the openers found are printed per node, floor:
  PickList, Combobox, Menu, ContextMenu and a MenuBar menu. With the popup
  open, each navigation key is pressed and the **whole frame's** paint is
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
  side of the bar, and yield the part of the grab margin inside that pane
  **only to a child that claims pointer input at that point**: a part a
  hit reports through `Hit::inner` (a scrollbar's track or thumb) or a
  node that takes a press or a drag. Asking "does any child answer a hit"
  would yield almost everywhere, because `Node::hit` answers the deepest
  node under the point (`widget.rs:73–74`), a plain `Label` included, and
  shrink the 18 px target to the 6 px bar the comment at `split.rs:309–312`
  exists to prevent (PR-F-5). The bar itself stays the divider's.
- **Siblings: the program.** A sweep over every container kind in the
  catalogue that places children side by side (from the catalogue's
  container rows, M98/T98.9) and every scroller kind (`ScrollView`,
  `Repeat`, `DataGrid`, found as the kinds that answer `Scroll`), each
  scroller placed against each edge of each container: every column of
  every scrollbar answers the scroller, and a drag on it changes the
  scroll and nothing else. **And the other direction** (PR-F-5): beside a
  pane holding a plain `Label`, every column of the 18 px margin answers
  the divider. R9's unreported probe
  `r9-widgets-other/probe/tests/panedrag.rs` (a `PaneGrid` whose panes
  hold a `Slider` and a `RangeSlider` pressed 25 px inside the divider)
  joins as a third row: a press on a control that drags keeps the
  control's drag. Printed as pairs swept, floor: the SplitPane and
  PaneGrid pairs.
- **Injections.** The margin restored ahead of the children in
  `SplitPane::hit` alone (red on SplitPane pairs); the same in
  `divider_at` (red on PaneGrid); the yield widened to any hit (red on the
  `Label` row).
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
  values, collapsed, through `SetValue` (the values it publishes). **An
  action has landed when the value the node publishes changed** (PR-S-8;
  `handled` alone is not landing). A matrix row holds the keyboard to the
  action (Right and Up do what `Increment` does). Printed as nodes by
  states, floor: the RangeSlider collapsed.
- **Decided here, not asked (PR-S-8):** at an extreme, a node stops
  advertising the action it cannot perform. That is M99's Q6 (a)
  ("advertise what dispatch does", decided by the owner) and `Strip`'s
  practice (`nav.rs:550`). `Slider` (`slider.rs:428`), `NumberInput`
  (`field.rs:577`) and `RangeSlider` (`range.rs:351`) advertise
  `Increment` unconditionally, so the gate is expected red on at least
  those three at their maximum (and `Decrement` at their minimum) at the
  base. Their red count is printed before the fix, and each is filed as an
  `R-o-close` member against M100a's cap (Q9).
- **Injections.** `nudge`'s collapsed branch removed (red, by name); a
  slider's `Increment` advertised at its maximum (red on the
  advertise-in-state rule).

**T100.6 — an insert leaves the caret on a grapheme boundary:
R-o-widgets-text-4.**

- **Red.** `r9-widgets-text/fz/src/bin/merge.rs` as a test: TextInput "🇴",
  Home, insert 🇳 gives caret 4, not a boundary, and typing 'x' gives
  "🇳x🇴"; "\u{301}" with 'e' inserted before it gives caret 1 and "ex\u{301}";
  TextArea "a\n〛" caret 3; `compose(Preedit(🇳))` before 🇴 gives preedit
  0..4, caret 4. Assert `edit::is_boundary(text, caret)` after every
  insert, paste and compose.
- **Fix.** `TextInput::insert` (`input.rs:560`) and `TextArea::insert`
  answer the inserted range's end apart from the caret, and step the
  caret through `crate::edit` to the next boundary at or after that end,
  as the field's doc (`input.rs:117–120`) says every path does. **The
  preedit range stays exactly the inserted bytes** (PR-F-4):
  `compose` records `preedit = at..inserted_end` (`input.rs:476` records
  `at..self.caret` today), because the next composition removes exactly
  that range (`:420–422`); a range snapped to the boundary would make the
  next Preedit or Cancel delete the 🇴 the composition merged with. Only
  the caret and its displayed position snap. So the Red asserts the
  caret is on a boundary and the preedit is the composed bytes, not that
  the preedit's end is a boundary. Same for `TextArea`.
- **Siblings: the program.** The fuzz harness `fz/src/main.rs` committed
  as a seeded test (40 seeds × 200 steps under Complex) over every
  catalogue kind that consumes `Event::Text` (the event matrix knows
  which; printed, floor: TextInput, TextArea, NumberInput, SearchField,
  RichTextEditor), asserting a boundary caret after every insert, paste
  and compose, the preedit equal to the composed bytes, plus R9's other
  invariants (no panic). The harness loads `/usr/share/fonts` today
  (`main.rs:12`); the committed test uses the pinned faces under
  `FULGURITE_REQUIRE_FONTS` (rule 21, PR-S-21), and its base red is re-read
  under them (R9's "2 seeds" came from the system faces). Seeds are fixed
  so the run is the same on every machine.
- **Injections.** The snap removed from `TextInput::insert` alone (red on
  TextInput, NumberInput and SearchField); the preedit range snapped with
  the caret (red: a second Preedit deletes 🇴, by name; PR-F-4).

**T100.7 — a disabled menu entry never reaches `on_menu`, from any path:
R-o-platform-1.**

- **Red.** R9's showing, committed. (a) Headless, in
  `crates/fulgurite-shell/tests/`: a program with a tray whose
  `TraySpec::enabled` clears entry 0 (id 1) and whose `on_menu` counts;
  `Event::Menu` for id 1 posted to its session as the tray's
  `UserEvent::Menu` arm does (`lib.rs:2542`): the hook runs at the base
  (count 1). (b) Live, in `scripts/tray_drive.py`: the context menu's
  injection (3) for the tray, `Event(1, "clicked")` on a disabled entry
  sent over the private bus (`r9-platform/run_traydis.sh`'s arrangement):
  at the base the probe logged `on_menu id=1` and exited through the
  disabled entry's `Request::Quit`.
- **Fix: the event carries its menu** (PR-F-6, PR-S-4). `menu_hook(app,
  id)` (`hooks.rs:303`) cannot check a mask from an id: the masks are
  indexed by entry **position** (`MenuMask::enabled(n)`, `menu.rs:79`;
  the accelerator checks `enabled(n)` at `hooks.rs:384`), and there are
  separate menus with separate masks (`Program::menu(sections, enabled)`,
  `program.rs:1215`; `TraySpec { menu, enabled }`, `tray.rs:45–50`) whose
  ids nothing makes unique. So `Event::Menu` gains its source
  (`Event::Menu { id, from: MenuSource }`, `App` or `Tray`; an API break
  M92's D4 allows), and `menu_hook` maps the id to its position in that
  source's model and checks that source's mask before calling `on_menu`.
  The accelerator's own check (`hooks.rs:384`) becomes this one. Drawn
  `CommandList`s keep filtering by their own mask (`menu.rs:74`, `:179`)
  before posting, and are checked again here. Decided in the task, not
  asked: which menu an id belongs to is a fact the event must carry, and
  every alternative (unique ids across menus) is a rule the application
  could break silently.
- **Siblings: the compiler and the index.** `menu_hook` is the only way an
  `Event::Menu` reaches `on_menu`; a scan in `tools/source-index/tests`
  (after T100.11, §3) lists every construction of `Event::Menu` (each must
  name its source, which the new field makes the compiler hold) and every
  call of the program's `on_menu`, and refuses a call of `on_menu` outside
  `menu_hook`. Plant (`build`): a second call site that skips it.
- **The wrong-mask case** (PR-S-4): a headless fixture with one id in both
  the tray and the app menu, masked differently; posting it from each
  source checks that source's mask, and a check against the other mask is
  red.
- **Injections.** The mask check removed from `menu_hook`: red on the
  tray-posted and accelerator paths, and on the live tray leg. (It cannot
  turn the context menu's or the menu bar's gates red: `take_menus`,
  `hooks.rs:404–425`, forwards only ids their widgets already filtered,
  PR-S-4.) The source ignored and the app mask read for a tray id (red on
  the wrong-mask case).
- **Docs.** `docs/results-desktop-integration.md`'s tray section, the
  `Program::on_menu` and `Event::Menu` rustdoc.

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
  workspace's directories, listed by the index), so the agent's two
  functions and `fulgurite-shell/src/text.rs`'s `ends_in_break` (R9 §5,
  spelled out as a literal) are sites. **The widening is counted first**
  (PR-S-9, PR-F-14): a grep at `fc924cb5` finds about 150 character and
  string line-break literals outside the widgets crate (`fulgurite-lss`
  59, agent 31, winit 21, core 15, shell 13, reload 10, text 2, wgpu 2)
  and about 36 byte literals; most are lexers counting lines, transport
  framing and output. So outside the widgets crate a site is a literal
  that **tests, splits or searches text a user can type or a program can
  set** (a comparison, a pattern, `split`, `find`, `contains`, `lines`),
  and not one in a formatting or print macro's string, which is output; a
  `// line-break:` reason may cover a whole function. The scan prints the
  directories read, the sites found per crate and the literals set aside
  as output, so the narrowing is visible beside its count. Each site is a
  call of `ends_line` or carries a reason. If the base count of sites
  needing a reason exceeds 40, the task stops and the scope is put to the
  owner under Q9 rather than reasons written in bulk.
- **Injections.** `ends_in_break`'s literal restored without a reason
  (red by name in the shell crate); `fill_value`'s old set restored (red
  on the U+2028 case).
- **Docs.** `input.fill`'s doc in the agent crate and the skill's method
  list if it describes line breaks; `line_breaks.rs`'s header (its site
  definition outside the widgets crate).

**T100.9 — a fill refuses before it acts: R-o-agent-reload-macros-2.**

- **Red.** `r9_fill_with_a_newline_into_a_single_line_field` (FormHost
  `#name`, "ab\ncd"): at the base the field holds "abcd",
  `take_submitted()` is true, and the reply is -32602. Assert
  `take_submitted()` is false and that the refusal precedes every queued
  event (the host's event count unchanged by the refused call).
- **Fix.** `fill` decides before it feeds: a line break into a node that
  does not take line breaks is refused before any event is posted, which
  is the method's own comment and `Host::paste_as_typing`'s rule (M94/T94.7).
- **Siblings: the program.** `MethodClass` (`Query`, `Step`,
  `WindowQuery`, `WindowStep`) has no class for "sends text" (PR-S-16), so
  the method table (`METHODS`, T99.6) gains a text-carrying marker, and
  `methods.rs`' scan refuses a method that reads a `text` parameter
  without it. Every marked method is sent each `ends_line` character into
  a single-line and a multi-line field: no Enter reaches a single-line
  field or its ancestors, and a multi-line field stores `\n`. Printed as
  methods by characters by field kinds, floor: `input.fill`,
  `input.paste`.
- **Injections.** The pre-check removed (red on fill by name); paste's own
  rule bypassed (red on paste, showing the matrix reaches it); the marker
  dropped from `input.paste` (red from the scan).

**T100.10 — a closed deep clip scope restores its parent's clip:
R-o-critic-1 (Q1).**

- **Red.** `r9-critic/deepclip/src/main.rs` as a `clip_test.rs` case on
  the shell `Canvas` at 64×64: `outer` full-window clips, scope A (the full
  window), scope B (`[0,0,8,8]`) holding an 8×8 rect, B closed, then a
  32×32 rect inside A. Assert 1,088 px inked at every `outer` from 0 to 12.
  At `fc924cb5`: 1,088 at 0, 6 and 7; 64 at 8, 9 and 12. The same nest run
  **through every clip path** (PR-S-1): the canvas raster
  (`software.rs:1594`), the canvas's text pass `prepare` (`software.rs:257`,
  its own `ClipStack`), the `Band`'s list path `render_scene`
  (`fulgurite-device/src/lib.rs:824`, `alloc` only), the `Band`'s
  streaming `Painter` path (`push_clip`/`pop_clip`, `:793–798`, the
  firmware's paint path) driven in `fulgurite-device`'s own tests, and the
  GPU through `gpu-parity` (it draws 1,088).
- **Fix, by path (Q1).** The paths differ in what they can see
  (PR-F-1, PR-S-1). **List-driven** (canvas raster, canvas `prepare`,
  `render_scene`): when a deep scope closes with others open, the
  rasteriser re-derives the fold by re-intersecting the still-open deep
  scopes' rects, found by walking its list back from the pop; it
  allocates nothing and is exact. `ClipStack::pop` (`raster.rs:326`) has no
  list, so the walk lives in the loops that hold one, and `ClipStack`
  gains a method to replace the fold. **Streaming** (`Band` as `Painter`):
  with no list and fixed memory a closed deep rect cannot be recovered, so
  exactness needs memory growing with depth. Q1 decides this path; the
  recommendation is a recorded limit and a refusal at boot of a tree whose
  clip nesting exceeds `MAX_CLIPS` when painted through a streaming
  painter.
- **Siblings: the program.** Every holder of a clip stack that decides
  ink: the three list paths, the streaming path, the GPU's exact
  `Vec<Rect>` (`fulgurite-wgpu/src/lib.rs:563`) and `contrast.rs`'s exact
  stack (R9 §5: past the fold it judges ink the canvas never draws). The
  members are found by the index (every field or local of type `ClipStack`
  or a `Vec<Rect>` pushed and popped by a clip command; printed). One
  generated list, a nest of depth 0 to 16 with a closed sibling scope at
  each depth, runs through all of them; each must ink or judge what the
  canvas inks at depth 0, except the streaming path where Q1 records a
  limit (asserted as that limit: the boot refusal fires). **The journal's
  `ClipContext` is not a member** (PR-F-1): past `CLIP_SLOTS` it folds its
  history conservatively, over-damaging and never missing
  (`retain.rs:1029–1032`), which `damage_covers` accepts. The catalogue's
  deepest clip nesting is counted and printed, which decides whether R9's
  S3 stands (S2 if a shipped tree reaches 10 clip levels).
- **Injections.** The fold left unrestored on the canvas raster (the base:
  red at depth ≥ 9), on `prepare` alone (red on the text leg), on
  `render_scene` alone (red on the `Band`'s list leg); the boot refusal
  removed (red on the streaming leg).
- **Docs.** `ClipStack`'s rustdoc ("the conservative direction: it draws
  less, never more" is false, since it hides a sibling), `MAX_CLIPS`'s,
  and the device crate's paint path (the limit, if Q1 records one).
- **Checks.** Core: `just firmware-delta` (K4), `just stack`.
- **Kill rule K100.10** (rule 19; PR-R-8, PR-S-13). *Arm:* `benches --bin
  raster_rows` extended (built first, in its own commit) with: a list nine
  clips deep; a list sixteen deep; and a list at depth 12 holding N = 1, 10,
  100 and 1,000 closed sibling scopes (deep rows, each clipping), the
  shape where walking back from each pop is quadratic. Timed on the
  thread's CPU clock, interleaved with a placement control, as
  `raster_rows` measures (a measurement recipe, not `just ci`). *Bounds:*
  the nine-deep row inside the larger of the base's and the placement
  control's spread (every pop gains a branch, so this is the branch's
  price, not zero); the sixteen-deep row at most 1.10× the base; the
  sibling rows' time per sibling at N = 1,000 at most 2× its value at
  N = 10 (a linear walk passes, a quadratic one fails), printed against N.
  *Firmware:* K4. *If it fires:* the walk remembers the last re-derived
  fold and the list index it was taken at, so each closed sibling is
  passed once; if that also fires, the list paths take Q1's streaming
  answer too.

### M100b — gates that converge (beside M100a)

**T100.11 — one spelling corpus, and every scan held to it (Q2).**
Closes nothing alone; it is the red showing for T100.12–T100.16 and the
gate each of them turns green. It lands before any task that adds a scan
(§3).

- **The corpus.** `tools/source-index/tests/fixtures/spellings/` holds
  R7's set today and is read by `index.rs`, `dispatch_answers.rs` and
  `frame_take.rs` (PR-S-11). It becomes a corpus of **templates**,
  organised by **role**, each role written in every spelling R7 and R9
  found, and **instantiated per scan with that scan's own targets**
  (PR-F-9, PR-S-11): a scan's names (`case_fold`'s fold list, the dispatch
  entry points, the declared buffers) are substituted into each template,
  so "classified" is decidable for every scan. The roles:
  - *a call of a target function*: method, path (UFCS), qualified
    (`<T as Tr>::f`), function referenced by value (`map(char::to_lowercase)`),
    a `use` rename, a call inside a macro argument;
  - *a take of a target field*: `mem::take`, `mem::replace`, `mem::swap`,
    `Option::take`, a method `.drain(..).collect()`, a UFCS
    `Vec::drain(&mut x, ..).collect()`, `split_off`, plain reassignment
    (`self.x = Vec::new()`);
  - *a literal*: char, string, raw string, byte, byte string;
  - *a code region*: plain, `cfg(test)`, `cfg(not(test))`,
    `cfg(any(feature = "hot", test))`, `cfg(all(test, ..))`,
    `cfg(feature = "test-hooks")`, `#[test]`, and an out-of-line
    `#[cfg(test)] mod tests;` whose code is in another file (PR-F-9; real
    at `fulgurite-lss/src/lib.rs:27–28` and `fulgurite-reload/src/lib.rs:151–152`);
  - *a field declaration*: multi-line, one-line struct, tuple struct,
    attribute on the same line, `pub(in path)`, a type alias of the field's
    type.
- **Two index changes, named** (PR-F-9). (1) The index records a function
  referenced by value: the index's call kind is a method or a path today
  (`tools/source-index/src/lib.rs:166–171`), so `map(char::to_lowercase)`
  is in no list. It is recorded in a separate list (a reference, not a
  call), so `calls()` is unchanged for `ident_from_string.rs:47` and
  `overlay_readers.rs:371`, which do not filter on kind; scans that read
  the call role read both. (2) A `mod` declaration's `cfg` is carried into
  the file it names, so `fulgurite-lss/src/tests.rs` is test code.
- **The meta-test** `tools/source-index/tests/corpus.rs`. Each scan's site
  logic moves into the library (`tools/source-index/src/scans/`), behind
  one entry per scan taking a root, its directories and its target names,
  and a declaration of the roles it reads; the test files call it on the
  workspace as now. The meta-test instantiates the corpus for every scan
  and asserts, per (member, spelling), **the exact site count the scan
  reports** (one site per instantiated member), or that the member is
  named in the scan's header in a machine-readable line, `// cannot-see:
  <role>.<member>` (PR-F-9). A `cannot-see` line for a member the scan in
  fact reports is refused (both directions, rule 2). The scan list is the
  `scans/` module directory; the test files under
  `tools/source-index/tests` that are not scans (`index.rs`, `corpus.rs`)
  are listed by name in the meta-test, and any other file that calls no
  scan entry is refused (PR-S-11).
- **Plants** (`build`): a new spelling added to one role (a call through
  `<str>::to_ascii_lowercase` with a type qualifier) turns every scan that
  reads that role red by name; a `cannot-see` line removed for a member the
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
  that is a **container: an impl whose `STACK` names another type's
  `STACK`** (`W::STACK`, `<A as Widget>::STACK`), and requires a `series!`
  naming its type, or a reason line; it prints the containers and the
  series. "`STACK` is not `LEAF_STACK_BYTES`" would also catch leaves with
  their own price (`field.rs:334`, 352 B; `rich.rs:2040`, 752 B;
  `selectable.rs:319`, 400 B; PR-S-17). Red at the base on `Option` and
  `Either`. Lands after T100.11 (§3).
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
  removed, and **every arm is made unguarded** (PR-F-13): each arm at
  `contrast.rs:193–206` carries a guard today, so with `_` gone rustc still
  demands a fallback and the match is not exhaustive by variant. Each
  variant gets one arm with its `holds` test inside it, so a new command
  does not compile until the walk says what it is. A command it cannot
  measure answers "unmeasured", by the module's rule.
- **Injections.** The `StrokedRect` arm removed with a wildcard restored
  (red on the border case); M57/D4's catalogue contrast gate re-run and
  its counts printed.

**T100.21 — a live `.lss` sees a second write in one timestamp tick:
R-o-shell-2.**

- **Red.** `r9-shell/lssmtime` as a test in
  `crates/fulgurite-shell/tests/lss_live.rs`, on its Page/Ui: write sheet
  A, wait for `sheet_stale`, pump, write sheet B **of the same length with
  the same mtime** (set explicitly), poll and pump, read `#title`'s colour.
  At the base the frame keeps A's colour (`Color(0,0,1,255)`; R9: 165 of
  200 missed under forced timing). Assert B's.
- **Fix, with no clock** (PR-R-7, PR-F-11, PR-S-6). "Within one coarse
  tick of the read" needs a `now` that `MtimeKey` (`program.rs:210–242`)
  does not have, and the real one would make the test depend on the wall
  clock, which the owner's rule forbids. Instead: `MtimeKey` keys on the
  file's mtime and length, and **after any detected change it re-reads
  once more at the next poll and compares content**; a re-read whose
  content is unchanged asks for no frame (D10: a wake, not a frame). The
  second read catches a write that landed after the first read in the
  same tick: such a write is at most one tick after the first read, and
  the re-read is a whole poll (250 ms) after it. No clock is compared. `fs::metadata` and a plain read only; the
  reader stays out of the poll (K3).
- **Two cases, each showing one mechanism alone** (PR-S-6): case 1, B of a
  different length with the same mtime (only the length key can see it);
  case 2, B of the same length with the same mtime (only the re-read can
  see it). `lss_live.rs::write` (`:56–61`) sets mtimes `now + ahead`, so
  two writes are two mtimes; the module doc says which cases set equal
  mtimes on purpose.
- **Injections.** The length dropped from the key (red on case 1 only);
  the post-change re-read removed (red on case 2 only); each shown red
  with the other mechanism unable to fire on its case.

### M100c — costs and resource bounds, each with a kill rule

Kill rules are written here, before building, and judged against the
larger of the base's and a placement control's spread (rule 5), on arms
that exist and run the changed code (rule 19). M100c's figures go in a new
`results-costs-m100c.md` in `docs/`, as M98c's and M99b's did. GPU tasks
need the reference GPU free; each records the driver it ran on.

**T100.22 — the GPU blur's work is bounded by its capture: R-o-gpu-1.**

- **Red.** (a) A count-based gate, the committed red: every `KIND_BLUR`
  quad's `params.z + params.w + 1` at most its capture's width or height;
  at the base it is the sigma's window. (b) The CPU search's work counted,
  not timed (PR-S-18): `software::full_res_windows`' search iterations
  (`software.rs:2733`), at most the surface's largest side after the fix;
  R9's probe timed it at 15 ms at sigma 1e6 and 13.8 s at 1e9. (c) With
  `"Glass.material.blur = 1e9"` removed from `COSTLY` in
  `finite_odd_values_agree_across_backends` (`parity.rs:2582`) the run does
  not finish at the base (the case M98 §7 recorded): a hang, not a failure
  by name, so it is recorded, not the gate.
- **Fix.** `l` and `r` are clamped to the capture's extent where
  `lib.rs:2649–2667` fills them; the window search stops at the surface's
  largest side. Every tap past the capture is already skipped
  (`shader.wgsl:425`), so no pixel changes: R9 read 0 bytes differing by
  more than 8 at every sigma.
- **Ships if** the finite-odd sweep with `blur = 1e9` restored to it
  finishes with 0 bytes differing by more than 8 between backends, and
  both counts hold.
- **Kill rule K100.22** (PR-R-1). `benches --bin glass-cost` is a
  software-canvas bench and never runs the GPU change, so it is not the
  arm. *Arm, GPU:* `crates/fulgurite-wgpu/examples/glass_cost.rs` (M22's
  GPU arm) at the default sigma (12), full-screen at 1080p, and
  `gpu_costs.rs glass` (the window search), each GPU time per frame on the
  reference GPU. *Arm, CPU:* `benches --bin glass-cost`'s window-search
  half, on the thread's CPU clock. *Bound:* each inside the larger of the
  base's and a placement control's spread. *If it fires:* the clamp moves
  to the CPU side only (the windows handed to the shader), and the count
  gates stay.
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
  through a one-off texture, as the canvas draws it uncached
  (`GlyphCache::fill_miss`, `glyphs.rs:166`).
- **Siblings: the compiler** (rule 22). The three-way answer is an enum
  every atlas insert returns (glyph, path, image), matched without `_`, so
  each atlas decides "never fits" for itself. R9's below-the-limit
  observation (one large, mostly off-screen glyph grows the atlas to its
  power of two and keeps it) is measured and recorded with the row.
- **Kill rule K100.23** (PR-R-3). *Arm:* `gpu_costs.rs instance` (the
  1080p text page, 12,601 instances) and `gpu_costs.rs runs`, GPU time per
  frame. *Bound:* inside the larger of the base's and a placement
  control's spread (the common path takes the "placed" arm only). *If it
  fires:* the enum stays and the uncached draw moves out of line.
- **Injections.** "Never fits" read as "full" again (red: resets per
  frame).

**T100.24 — a short coverage slice draws what it has, on every raster:
R-o-gpu-3.**

- **One contract** (PR-R-4, PR-S-7): a slice shorter than w×h draws the
  rows and columns it covers and nothing past them, which is what the
  `Band` already does (`fulgurite-device/src/lib.rs:530`,
  `cov.get(..).copied().unwrap_or(0)`) and what `blit_glyph`'s rustdoc
  claims. No raster panics, and every raster inks the same.
- **Red.** `Hole::Short` added to `hostile_seams.rs`'s `Holey` (the real
  `(w, h)`, the slice cut by one byte): at the base the GPU panics at
  `lib.rs:3965` ("range end index 120 out of range for slice of length
  119") and the canvas at `software.rs:448` ("index out of bounds: the len
  is 119 but the index is 119"), through `GlyphCache::fill_miss`'s refusal
  and `draw_uncached`. The gate asserts **ink parity** across canvas, GPU
  and `Band`, not only no panic: the `Band` does not panic at the base, so
  its red, under the injection below, is a parity disagreement. The
  `Band`'s leg lives in `fulgurite-device`'s own tests, where it needs no
  adapter.
- **Fix.** `blit_glyph`'s loop is bounded by the slice, as its rustdoc says;
  the GPU's `write_texture` copies `min(len, w×h×bpp)` and zero-fills the
  rest of the slot.
- **Siblings: the index.** Every consumer of a `TextPaint::coverage`
  slice (the canvas, the GPU's `write_texture`, `fulgurite-device`'s
  `lib.rs:521`, the glyph cache) found as the closures passed to
  `coverage` and the functions they reach (after T100.11, §3); each runs
  the hostile seam.
- **Kill rule K100.24.** `fulgurite-device` is linked into firmware
  (`fixtures/embedded/Cargo.toml:34`). *Quantity:* `just firmware-delta`
  (K4) for the device change, and a glyph-blit row added to `benches --bin
  raster_rows` first (rule 19), on the thread's CPU clock against a
  placement control. *If it fires:* the
  bound moves out of the per-pixel loop to one length check per glyph.
- **Injections.** The device's `unwrap_or(0)` made to drop the whole glyph
  on a short slice (red on parity, the `Band` by name); the canvas's bound
  removed (red: the panic).
- **Docs.** `TextPaint::coverage`'s contract states the slice length and
  what a short one draws.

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
- **Kill rule K100.25** (PR-R-2). `docs/results-gpu.md` has no image cost
  arm (`gpu_costs.rs` draws one 64×64 image inside `churn`), so one is
  built first, in its own commit: `gpu_costs.rs images`, near-square
  images of 600², 1100² and 2100² drawn whole and then partially, printing
  uploads (an exact count), upload bytes and GPU time per frame. *Bound:*
  uploads and upload bytes unchanged from the base on the whole-draw rows
  (exact) and lower or equal on the partial rows; frame time inside the
  larger of the base's and a placement control's spread. *If it fires:*
  the partial draws count toward the quiet run again only once they span
  the image atlas's own content, and the row is re-read.
- **Injections.** The early return removed (red: 1 shrink a round).

**T100.26 — a long, thin image costs what it holds: R-o-gpu-5.**

- **Red.** `r9-gpu/glassbig/src/bin/strip.rs` as a test: a 20000×64 image
  (5.12 MB). At the base the atlas is 32,768² (4 GiB, 838×), and VRAM rose
  1,136 → 5,230 MiB on the RTX 4070.
- **The quantity is all image texture bytes** (PR-S-2). `AtlasStats`
  (`lib.rs:596–650`) has `image_size` and no field for a texture outside
  the atlas, so after the fix `image_size² × 4` would pass whatever size
  the own texture had. `AtlasStats` gains `image_texture_bytes`: the atlas
  plus every own texture and tile, counted where they are created. The
  test asserts it within 16× the image's bytes, printed beside the bound.
- **Fix.** The criterion is the **growth one image forces** (PR-R-2): an
  image that would grow the atlas past the edge its other contents need,
  by more than 16× its own bytes, gets a texture of its own sized to it
  (within the device's limit, split into tiles past it). Small images stay
  in the atlas whatever their ratio to its edge (a 64×64 image against the
  1,024² floor is the floor, not growth). The atlas keeps near-square
  images.
- **Ships if** `image_texture_bytes` for 20000×64 is at most 16× its bytes
  (a counted size; `nvidia-smi` is a measurement, not a gate).
- **Kill rule K100.26** (PR-R-2). *Arm:* T100.25's `gpu_costs.rs images`
  (600², 1100², 2100²: near-square, so the fix does not move them), plus
  the strips of `crates/fulgurite-wgpu/tests/image_frames.rs:419` (1100×60
  and 300×2100) as a printed row, since the new rule does move them.
  *Bound:* the near-square rows' uploads unchanged (exact) and frame time
  inside the larger of the base's and a placement control's spread. *If
  it fires:* the own-texture branch is taken only past the device's
  largest atlas edge, and the 16× bound is re-read for the strip alone.
- **Injections.** The own-texture branch disabled (red, 838×); an own
  texture rounded up to a power-of-two square (red by name on
  `image_texture_bytes`).
- **Docs.** `docs/results-gpu.md`'s image atlas section (R-g-gpu-7's
  decision, its worst case now bounded; the "near-square" wording of
  T91.66's strips corrected: they are 1100×60 and 300×2100).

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
  shapes), an exact number found by the bisection this task builds, which
  is run **on the uniform shapes at the base first**, in its own commit,
  so the base figure exists before the fix (PR-R-12). *Bound:* unchanged;
  a rise means uniform files are over-charged and the charge is wrong.
  *If it fires:* the charge counts `scratch.capacity()` only when a frame
  is smaller than the largest decoded so far, and the uniform figure is
  re-read; if it still rises, the task stops with both numbers.
- **Siblings: the program.** The sweep is over frame orders (large first,
  small first, alternating) and the existing uniform and tiny-frame cases,
  and the 1 MiB slack those cases allowed is replaced by the stated
  constant.
- **Injections.** The current-frame charge restored (red, 1.31×).
- **Docs.** `docs/results-images.md`'s bound.

**T100.28 — a `TextArea` owns its layout's buffers: T98.30's option C
(Q7, Q10).** Not an R9 finding; the owner's ruling of 2026-12-07
(`docs/plan-review-fixes-f0cbf519.md` §7, `docs/results-costs-m98c.md`
T98.30).

- **What the review of this plan found in the ruling's premise** (PR-F-3).
  `tests/font_heap.rs`'s `a_text_area_keeps_one_buffer_of_clusters`
  (`:809–843`) asserts two things. The first (`:820`) is the measurer's
  1 MiB after the area is gone, which the ruling keeps. The second
  (`:826`, and `:841` for Complex) is that **the area** keeps under 1.5
  cluster sizes per byte of text: `kept` is what the area held, freed when
  it is dropped (`:790–795`). `Cluster` (`cx.rs:51`: a `u32` byte, an
  `f32` x, a `LineIx`, a flag) is 16 B, so the bound is about 24 B a byte.
  The layout option C moves into the area is about 209 B a byte (T98.30:
  184,025,100 B for a 901,120 B document), about 13 cluster sizes, so an
  area that owns it fails the second assertion. Option C as ruled cannot
  keep `font_heap.rs` as it is; Q10 asks the owner which bound gives.
- **First, the check the ruling asked for** (PR-F-2, PR-S-5, PR-R-5).
  Counted, not timed, per keystroke after a warm-up of 1,000 keystrokes,
  200 measured: `brk`, `madvise`, `mprotect`, mmap and munmap calls
  (`strace -c -f`, a measurement recipe) and minor page faults
  (`getrusage`'s `ru_minflt`, a count). Counting mmap and munmap alone
  reads a false zero: a C reproduction of T98.30's pattern (two doubling
  buffers to 4 MiB and a 3,968,064 B block a keystroke) read **0 mmap and 0
  munmap** after warm-up, but `brk` rose **11 a keystroke** and **3,381
  minor faults a keystroke** (about 13 MiB of zero-filled pages): glibc's
  dynamic threshold moves the churn to heap trim and regrow, it does not
  remove it. Arms: (a) the live showcase's `TextArea` demo filled to
  ≥ 62 KB through the agent (`input.fill`), **asserting before counting**
  that the area's value length is ≥ 62 KB and its glyph count exceeds
  `ShapeScratch::KEEP_GLYPHS` (16,384 glyphs, `text.rs:2528`), since the
  churn exists only past it; (b) a headless `Host` with the same area.
  Each in a fresh process. **The stop condition is no growth of the heap's
  top and no minor faults per keystroke after warm-up**, on both arms; if
  it holds, the readings go in `docs/results-costs-m98c.md` T98.30 and
  the task stops for the owner (Q7), building nothing.
- **Fix (if Q7's counts show the churn, and as Q10 decides).** The layout buffers a run
  past `KEEP_GLYPHS` grows are lent by the caller: a `TextArea` holds an
  opaque buffer set the measurer fills and reuses, through a `TextMeasure`
  entry that takes it, and gives it back when the area loses focus (Q10
  (a)). The measurer itself keeps nothing past
  `KEEP_GLYPHS`, so `font_heap.rs`'s first assertion holds as it is.
- **Red.** The count arm committed as an `alloc_gate.rs`-shaped test
  (per-thread counter): 27 allocations a keystroke at the base, the
  largest 4,194,304 B; assert the steady state allocates no block larger
  than the measurer's kept scratch at `KEEP_GLYPHS` glyphs, printed in
  bytes (`KEEP_GLYPHS` is a glyph count, not a size; PR-F-3). And
  `font_heap.rs` run with the buffers kept by the measurer instead (the
  first attempt's shape, 184,025,100 B): red on the first assertion, which
  shows the fix is the area's and not the measurer's. The retained bytes
  per area are printed beside the second assertion's bound.
- **Kill rule K100.28** (M98's, revised; PR-R-6). *Arms:* `costs-m97d
  textarea`'s keystroke row with the threshold free and pinned, and the
  unselected paint row. *Bounds:* the threshold-free keystroke **at or
  below the pinned base's maximum** (one-sided, as K82c was read; M98's
  kept-layout median, 3,182,837 ns, sat below the pinned base's minimum,
  3,192,672, so a two-sided spread would fire on success); the pinned
  keystroke and the paint row inside the larger of the base's and a
  placement control's spread; `alloc_gate.rs`' text arms unchanged
  (exact); `font_heap.rs`' 1 MiB unchanged; K4 for any core change
  (`TextMeasure` is core). **If it fires, the task stops and reports to
  the owner with the numbers**: whether this trade is worth it is the
  owner's ruling to make, not a kill rule's (M98 §7's own words).
- **Docs.** `docs/results-costs-m98c.md` T98.30 (the verdict), the
  `TextMeasure` and `TextArea` rustdoc, `ShapeScratch`'s, and
  `font_heap.rs`'s header if Q10 re-scopes its bound.

### M100d — text reach, `.lss` semantics, platform edges and docs

**T100.29 — a right-to-left sentence in `RichText` and `Markdown`:
R-o-widgets-text-3 (Q3).**

- **Red.** `r9-widgets-text/fz/src/bin/richrtl.rs` as a test:
  `RichText::new` and `Markdown::new` of "אחת שתיים שלוש" on a Complex
  stack: at the base `[("אחת", 0), ("שתיים", 32), ("שלוש", 74)]`, the
  logical first word leftmost. Reading it for an all-RTL paragraph (the
  first logical word's x exceeds the last's) is the defect's statement.
- **Fix (Q3 (a)).** Documented now: `RichText`'s and `Markdown`'s rustdoc
  and `book/src/text.md` (whose per-run limit at `:402–406` a reader could
  take to cover this) name both widgets as laying words out left to
  right. The committed test **asserts the current left-to-right order**,
  with the doc's sentence as its message (PR-S-19: Rust has no expected
  failure, and `#[ignore]` would never run), so building the order later
  turns it red and the doc moves with it (rule 18). The build goes to the
  direction and translation milestone M92's D13 queued.
- **If Q3 is (b)** (build it): a paragraph level per `RichText` line from
  the shaper (`ParagraphBidiInfo`, T99.12), words placed in visual order
  per line, carets and hit testing through the same order; the test
  asserts right-to-left order and T100.1's sweep adds both widgets (so
  T100.29 then waits for T100.1, §3).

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

- **Red** (PR-S-14). The IME arm is inline in `window_event`
  (`fulgurite-winit/src/lib.rs:3595–3608`), so there is no handler to call
  with a synthetic event. First, with no API change, the arm's mapping is
  extracted into a pure `composition_of(&Ime) -> Composition`, and a test
  feeding it `Ime::Preedit("あいう", Some((3,3)))` and `Some((0,0))` shows
  it red: both map to the same `Composition` (the cursor is dropped;
  `Composition::Preedit(&str)`, `event.rs:159–166`, has no field for it).
  Then, at the session: both preedits put `Session::caret_rect` at the end
  of the preedit. Assert they differ, at the first and the third
  character. No input method is needed (Xephyr has none).
- **Fix.** `Composition::Preedit` gains the cursor (a byte range inside the
  preedit, or `None` to hide the caret); API break, which M92's D4 allows.
  `TextInput`, `TextArea` and every widget composing through them place
  the caret inside the preedit; `set_ime_cursor_area` follows it.
- **Siblings: the compiler, and two the compiler shows only partly**
  (PR-F-12). Every `match` on `Composition` is a call site the new field
  makes the compiler show. Beyond it: the agent constructs
  `Composition::Preedit` for its compose method
  (`fulgurite-agent/src/lib.rs:1105`), so the wire method gains a cursor
  parameter and a recording's step carries it; and `Session::compose`
  crosses the hot-reload library boundary (`session.rs:245`), so the ABI
  stamp must change with the type, checked by building the stamp before
  and after and comparing.
- **Injections.** The cursor dropped in `composition_of` again (red); the
  type changed without the stamp's input (red on the stamp comparison).
- **Docs.** `Composition`'s rustdoc; the agent's compose method; the skill's
  method list; `docs/plan-desktop.md` T14.8 gets a note.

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
  drop and the default colour for the parts the form omits; the
  compile-time and the live lowering share the function.
- **The third lowering** (PR-F-10). The Rust `Patch::shadow(spread)` sets
  only the spread (`style.rs:3730–3733`). It stays a single-field setter
  (a Rust author composes setters explicitly, and every `Patch` setter is
  one field); `Patch` gains `box_shadow(spread, offset, colour)`, the
  `.lss` property's counterpart, writing all three. The hand-written
  sheets that mirror an `.lss` move to it where their `.lss` uses the
  short form: `examples/showcase/src/main.rs`'s `stylesheet()` against
  `showcase.lss:32`, `:39`, `:43`, `:70`, and `counter-window`'s against
  `app.lss:39`. Their mirror tests
  (`the_lss_mirror_is_the_hand_written_sheet`,
  `examples/showcase/src/main.rs:2066–2087`, and counter-window's) are
  checks of this task and go red until both sides move.
- **Siblings: the program.** Every `.lss` shorthand that lowers to more
  than one setter (read from `fulgurite_lss::lower::PROPERTIES`; `padding`,
  `border`, `box-shadow`, and any other the table holds) is tested for
  whole replacement: a later full declaration over an earlier one leaves
  nothing of the earlier. Printed, floor: `box-shadow`.
- **Injections.** The one-length form lowered to `shadow` alone (red);
  the showcase's `stylesheet()` left on `shadow` (red on its mirror test).
- **Docs.** `book/src/styling.md:456`, `Takes::BoxShadow`'s rustdoc,
  `Patch::shadow`'s (one field, and where to find the whole property).
- **Checks.** `just firmware-delta` if `include_lss!` output moves (a
  firmware sheet with the short form now writes three fields).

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
  on each axis (generated, printed with its count). **The invariant per
  `Length` kind** (PR-S-15): under `Shrink` the box is the content and the
  offer only a maximum, so the box is at most the offer's maximum; where
  the style fixes the axis (`Fixed`, `Fill` under a bounded offer, or the
  axis an aspect ratio derives from a fixed one) the box equals the offer.
  The largest disagreement is printed beside each rule.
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

- **Red.** In `crates/fulgurite-agent/tests/session_replay_fails.rs`,
  which already holds the committed-export pattern
  (`include!("exported/*.rs")`, `:279–282`; PR-S-22): note `input.click`,
  then `app.quit` (reply ok), export with `export_fn`, include the result
  and run it: it is expected to panic at the `app.quit` step with
  "failed", while `replay` returns `WindowOnly`.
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
  nothing in `just ci` depends on an idle machine; none of these is in
  `ci.sh`): `just compare` (`docs/results-competitive.md` §8), `just
  compare-embedded` (§9, the LVGL arm), `just consumers`
  (`docs/results-consumers.md`, the five consumers and Android's
  headroom, 4.7 KB at M92), and `just mobile-drive` on the emulator. Each
  quiet, beside its baseline commit re-measured in the same session,
  judged by median and p90 as M92's close was
  (`docs/results-load-independence.md`).
- **A recipe that cannot run** (PR-R-11) — no emulator for `mobile-drive`,
  no sibling Lumen paths for `compare`, no thumb toolchain for
  `compare-embedded` — is recorded as not run, with the reason, in its
  doc's dated section. It does not hold M100's close and is not a
  failure; the verdict it would have fed stays "not judged".
- **Records.** Each doc gains a dated section; R9 §2's speed and mobile
  rows are re-judged in `docs/results-review-fc924cb5.md` as an addendum,
  not rewritten. **The docs land after M100's close, with their own SHA**
  (PR-R-11), so the close does not wait for a quiet-machine session; the
  queue entry cites that SHA beside the close record.
- **A reading that regresses** is recorded as an open item for the next
  round, in the doc and in AGENT.md's M100 entry (PR-R-11). Every group has
  closed by then, so it is not an `R-o-close` member and does not count
  against Q9.
- **Why a task and not §5.** The verdicts the queue quotes rest on M92's
  LOADED run at `6cbbc9eb`; a fix plan that closes without them leaves two
  of seven goals unread for another round.

## 3. Order and closes

| Group | Tasks | Depends on | Closes on |
|---|---|---|---|
| M100a | T100.0–T100.10 | Q1, Q4, Q8, Q9; first; K100.10's arm before T100.10; T100.11 before T100.7, T100.8 and T100.10 (their scans) | `just ci-verify` |
| M100b | T100.11–T100.21 | Q2, Q9; beside M100a; T100.11 first, before T100.12–T100.16 and T100.18 | `just ci-verify` |
| M100c | T100.22–T100.28 | Q7, Q9, Q10; the reference GPU free (T100.22–T100.26); each kill rule's arm before its fix (`gpu_costs.rs images` before T100.25 and T100.26, K100.27's bisection at the base before T100.27); T100.11 before T100.24 | `just ci-verify` |
| M100d | T100.29–T100.40 | Q3, Q5, Q6, Q9; T100.29 and T100.30 after T100.2 (the same `rich.rs` layout), and T100.29 after T100.1 if Q3 is (b); T100.11 before T100.34 and T100.35 | `just ci-verify` |
| close | T100.41 | every group closed | its docs land after M100's last `just ci-verify`, with their own SHA |

M100a goes first: the five S2s are user-facing and three sit in families
M98 and M99 already claimed closed. M100b does not wait for it: its scans
and gates change no behaviour, and T100.11 is the showing for five of its
findings. M100c needs the GPU and judges each fix by its own arm; it may
run beside either. M100d waits for T100.2 (and T100.1 under Q3 (b)).

**T100.11 lands before any task that adds a scan** (PR-R-9): T100.7,
T100.8, T100.10, T100.18, T100.24, T100.34 and T100.35, besides
T100.12–T100.16. Its meta-test refuses a file in `tools/source-index/tests`
that calls no scan entry, so a scan written before the library exists
would be written twice; and a task whose siblings wait for a later scan is
not done (rule 22), so its ledger row could not be `fixed` at its group's
close. T100.11 changes no behaviour and is the first commit of M100b, so
M100a's scan-bearing tasks wait for one commit, not for M100b's close.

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

## 4. Questions for the owner — Q1–Q10 DECIDED

**All ten were DECIDED 2026-12-09 by the owner, each as recommended**;
the alternatives below are kept as the record of what was declined. Q10
(a) narrows M92's "one buffer of clusters" claim to unfocused areas:
only the focused `TextArea` keeps its layout, and gives it back on blur.

Asked 2026-12-09 and revised the same day after the plan's three reviews
(§6), each with a recommended answer and what changes otherwise. Q1–Q5 are
R9 §6's Q2–Q6, rephrased; R9's Q1 is settled (§0) and its Q7 (the base)
is this plan's premise, since `fc924cb5` is M99's close plus docs. Q6–Q10
are this plan's; Q10 is new from the review (PR-F-3).

Three points the reviews raised are decided in their tasks, not asked,
because each follows from a rule already decided: the menu an
`Event::Menu` came from is carried on the event (T100.7: which menu an id
belongs to is a fact, and unique ids across menus would be a rule an
application could break silently); a node at an extreme stops advertising
the action it cannot perform (T100.5: M99's Q6 (a), "advertise what
dispatch does"); and `Patch::shadow` stays a one-field setter beside a new
whole-property `Patch::box_shadow` (T100.32: every `Patch` setter is one
field, and Q5 is about the `.lss` property).

| | Question | Recommended | If otherwise |
|---|---|---|---|
| Q1 | R-o-critic-1: past nine clip scopes, a closed scope's fold hides its sibling. The paths differ: the canvas raster, the canvas's `prepare` and `Band::render_scene` hold the display list; the `Band` as a streaming `Painter` (the firmware's paint path) holds nothing but a fixed stack. What does each do? | **(a) List paths exact, the streaming path a stated limit** (T100.10): the list paths re-derive the fold from the still-open scopes on the list, judged by K100.10 and K4; the streaming path keeps its fixed memory, the fold is recorded as its limit, and a tree whose clip nesting exceeds `MAX_CLIPS` is refused at boot when painted through a streaming painter. The GPU and the contrast walk stay exact; the journal's `ClipContext` is not changed (it over-damages, never misses) | (b) The streaming path exact too: a clip stack sized to the tree's deepest clip nesting, a boot-time figure, costing 16 B of RAM a level on every firmware that nests past nine, and growth with depth. (c) `MAX_CLIPS` raised to the catalogue's deepest nesting plus a margin on every path: 16 B of stack a level, and the defect returns one level further down. (d) If K100.10 fires on the list paths too: every raster takes the streaming answer |
| Q2 | The index's scans: harden every one with a shared spelling corpus, or retire those with a behavioural backstop (`frame_take`, whose backstop is `alloc_gate.rs`)? | **(a) The corpus for all, retire none in M100** (T100.11–T100.16): a corpus of templates instantiated per scan, and a meta-test holding each scan to an exact site count per spelling or a machine-readable `cannot-see` line | (b) Retire `frame_take` and `case_fold`, the two whose families have behavioural gates; their claims are withdrawn from AGENT.md and their headers, and R-o-gates-1 and -2 close `decided-against` with the backstop cited |
| Q3 | `RichText` and `Markdown` lay a right-to-left sentence out left to right. Build the word order, or document it? | **(a) Document it now** (T100.29) in both widgets' rustdoc and `book/src/text.md`, a test asserting today's order with the doc's reason, and route the build to the direction and translation milestone M92's D13 queued | (b) Build it in M100d, after T100.1: a paragraph level per `RichText` line from the shaper, words placed in visual order, carets and hits through the same order |
| Q4 | `SplitPane` and `PaneGrid` claim 6 px of a pane's scrollbar. What does the grab margin yield? | **(a) The margin yields only to a child that claims pointer input there** (T100.4): a part a hit reports through `Hit::inner` (a scrollbar) or a node that takes a press or a drag; beside a plain `Label` the full 18 px stays the divider's, and the bar itself is always the divider's | (b) The margin shrinks to the bar plus 2 px on each side, a smaller target than the 18 px the comment argues for accessibility. (c) The margin stays and scrollbars inset away from a divider |
| Q5 | `box-shadow` composition across rules? | **(a) CSS's: one property, replaced whole** (T100.32): every `.lss` form writes all three setters, with the drop and the default colour for what it omits; the hand-written mirror sheets move to `Patch::box_shadow` | (b) Field by field as now, and `book/src/styling.md` and `Takes::BoxShadow` say that a later short form keeps an earlier offset and colour; R-o-core-style-lss-1 closes `decided-against` |
| Q6 | A live window reads a sheet it cannot load. Which sheet does it draw? | **(a) The compiled sheet**, as the code and `lss_live.rs` pin; `state()`'s rustdoc is corrected (T100.37) | (b) The last good sheet: `read_lss` keeps it, the test is re-pinned, and a broken save no longer reverts earlier good edits |
| Q7 | T98.30's option C: what reading shows the churn is real, and if there is none, is option C still built? | **(a) The stop condition is no growth of the heap's top and no minor faults per keystroke after warm-up**, counted as `brk`, `madvise`, `mprotect`, mmap and munmap calls plus `ru_minflt`, on an area asserted to hold more than `KEEP_GLYPHS` glyphs, in the live showcase and a headless `Host` (T100.28). If it holds, the readings are recorded and nothing is built; if not, option C is built under a one-sided K100.28, and a firing stops the task and reports to the owner rather than dropping it | (b) Build it whatever the counts, for the allocation count (27 a keystroke, the largest 4 MiB, to none), under the same kill rule. (c) Judge by mmap and munmap alone, as the first draft did: a C reproduction of the pattern read 0 of each with `brk` at 11 and 3,381 minor faults a keystroke, so (c) would stop on a false zero |
| Q8 | R-o-widgets-text-1: paint and carets disagree on a wrapped line's direction. Which moves, and how is the direction carried? | **(a) Paint, told the paragraph's base direction in `TextLook`'s free bits 4–7** (T100.1): `TextLook` already reaches `Painter::text_run`, `Cmd::Text`, the wire and every `TextPaint::place`, and the run caches key on it, so no argument is added and `Cmd` stays 60 B. The residual, a neutral at a line edge or an isolate across a break resolved against the line alone, is measured by the sweep and recorded as a limit in the bidi section, with a test asserting today's reading | (b) The clusters: `reline` reshapes a line alone when its direction differs, following paint's reading; no API change, and a wrapped continuation line starting with Hebrew is laid out right to left inside a left-to-right paragraph. (c) Paint, told the direction by a U+200E or U+200F mark prepended to each painted line's run: no core type changes, but every text cache keys on a string that is not the node's, and every raster must skip the mark's zero-width glyph. (d) (a) plus full UAX #9 across the paragraph: per-cluster embedding levels handed to paint, a `Cmd::Text` that grows, and the residual closed |
| Q9 | Stop rule: how many **new** `R-o-close` members before a group stops fixing new ones, closes, and re-plans the rest? | **10 for M100a, 10 for M100b, 5 each for M100c and M100d.** T100.0, T100.3, T100.4 and T100.5 enumerate catalogue families for the first time, T100.5's extremes are expected to file at least three, and T100.11's corpus meets all seventeen scans at once; T100.41's regressions are outside the cap | A lower cap re-plans sooner; a higher one lets a group run long. Either way R9's 39 are fixed in their groups |
| Q10 | Option C moves about 209 B of layout per byte of text into the area, and `font_heap.rs`' second assertion (`:826`, `:841`) holds what the area keeps under 1.5 cluster sizes per byte, about 24 B (PR-F-3). Which gives? | **(a) The bound is re-scoped, and only a focused area holds the layout** (T100.28): the area takes the buffers when it gains focus and gives them back when it loses it, so one area at a time holds them; `font_heap.rs` holds an unfocused area to the 1.5 bound as now and a focused one to its measured layout per byte, printed; M92/T92.70's "one buffer of clusters" claim is narrowed to unfocused areas | (b) The area keeps only a buffer set capped below `KEEP_GLYPHS`, so the bound holds as written; but the churn exists only past `KEEP_GLYPHS`, so (b) removes none of it, and option C becomes a move of the measurer's scratch. (c) Option C is not built, and T98.30 closes with Q7's counts recorded. (d) (a) with the layout held for the area's whole life: 184,025,100 B for M98's 901,120 B document in every area that ever held it |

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

## 6. What the review of this plan found (2026-12-09)

Three adversarial reviews read the plan at `cdf594ae`: one for the
protocol and its rules (PR-R-1..12), one for whether each fix works
(PR-F-1..14), one for whether each showing can go red (PR-S-1..22). **48
findings: 13 blocking, 26 should-fix, 9 nits** (the brief counted 47;
the files hold 12, 14 and 22). Each was checked against
the code before it was applied. **46 are applied as written and 2 in
part; none is rejected outright.** Duplicates are applied once and
cross-referenced: PR-F-1, PR-S-1, PR-R-8 and PR-S-13 (the clip fix);
PR-F-2, PR-S-5 and PR-R-5 (T100.28's count); PR-F-6 and PR-S-4 (the tray
mask); PR-F-11, PR-S-6 and PR-R-7 (the mtime clock); PR-F-8 and PR-S-10
(the focus scope); PR-F-9 and PR-S-11 (the corpus); PR-S-7 and PR-R-4
(T100.24's contract).

**Applied in part, with the reason:**

- **PR-R-12, its first bullet** ("`panedrag.rs` exists nowhere"): the
  probe exists, at `target/review-probes/r9-widgets-other/probe/tests/panedrag.rs`
  (a `PaneGrid` holding a `Slider` and a `RangeSlider`, pressed 25 px
  inside the divider); R9 does not report it. T100.4 now names it as R9's
  unreported probe. The other five bullets are applied as written.
- **PR-F-14 and PR-S-9** (T100.8's widened site count) disagree on the
  number: about 36 byte literals (PR-F-14) and about 150 character and
  string literals (PR-S-9) are two counts of different literal kinds, and
  both are cited. The narrowing PR-S-9 asks for is applied; the threshold
  at which the task stops and asks (40 sites needing a reason) is this
  plan's, not either review's.

**By task:**

- **T100.0.** PR-F-8, PR-S-10: the rule is "a modal open with a focusable
  walks its span from any focus, `None` included", which keeps M44/T44.9;
  a FocusScope newtype only `scope_of` constructs, because deleting the
  whole-table wrappers leaves `next_focusable_in` public over any range;
  the matrix column is over `overlaid`'s classes, not kinds, plus a
  cleared-focus row. PR-R-12: `modal_trap.rs` is marked new.
- **T100.1.** PR-F-7: the direction travels in `TextLook`'s free bits
  4–7, so no `Painter` argument and no `Cmd` growth, and the caches
  already key on it; neutral-edge and open-isolate strings join the sweep.
  PR-S-3: the oracle is the raster (a recording `TextPaint` on the canvas),
  not the measurer, and the wire injection is caught by a `wire.rs`
  round-trip test, since `gpu-parity` does not use the wire. PR-R-10: the
  60 B `Cmd` pin is named, with the K4 fallback (Q8 (c)).
- **T100.2.** PR-S-12: a second catalogue check gives every text-emitting
  leaf a case, and each member asserts that its text is wider than its box;
  `wrapper_contract.rs`'s path is given (PR-R-12).
- **T100.3.** PR-S-20: the openers are found by trying every `ActionKind`
  and `KeyKind`, not listed.
- **T100.4.** PR-F-5: the margin yields only to a child that claims
  pointer input (a `Hit::inner` part, or a press or drag taker), since any
  hit answers almost everywhere; a `Label` row holds the 18 px. PR-R-12:
  `panedrag.rs` (above).
- **T100.5.** PR-S-8: "landed" is a changed published value; the gate is
  expected red on `Slider`, `NumberInput` and `RangeSlider` at their
  extremes, and what an extreme advertises is decided in the task under
  M99's Q6 (a).
- **T100.6.** PR-F-4: the preedit range stays the inserted bytes and only
  the caret snaps, with an injection showing a snapped range deletes 🇴.
  PR-S-21: the fuzz test runs on pinned faces and re-reads its base red.
- **T100.7.** PR-F-6, PR-S-4: `Event::Menu` carries its source, because
  the masks are positional and per menu and ids are not unique across
  menus; a same-id-in-two-menus case; the expected reds are the tray and
  accelerator paths only, since `take_menus` forwards pre-filtered ids.
- **T100.8.** PR-F-14, PR-S-9: the widened site set is counted first and
  narrowed outside the widgets crate (above).
- **T100.9.** PR-S-16: a text-carrying marker on the method table.
- **T100.10.** PR-F-1, PR-S-1: the fix is split by path (list-driven exact,
  streaming a limit or memory, Q1); every path, `prepare` and the `Band`'s
  two included, runs the nest; `ClipContext` leaves the family, since it
  over-damages and never misses. PR-R-8, PR-S-13: K100.10 gains rows at
  sixteen deep and with 1 to 1,000 closed sibling scopes, judged on the
  CPU clock against a control, with a linearity bound and an "if it
  fires".
- **T100.11.** PR-F-9, PR-S-11: the corpus is templates instantiated per
  scan; exact site counts per spelling; `cannot-see` lines machine-read;
  the index records a function referenced by value (apart from `calls()`,
  so two existing scans are unchanged) and carries a `mod`'s `cfg` into
  its file; the non-scan test files are listed. PR-R-9: it lands before
  every scan-adding task (§3).
- **T100.18.** PR-S-17: a container is an impl whose `STACK` names
  another type's.
- **T100.20.** PR-F-13: every `ground_at` arm is unguarded, so removing
  `_` makes the match exhaustive.
- **T100.21.** PR-F-11, PR-S-6, PR-R-7: no clock; one re-read after any
  detected change, and two cases each only one mechanism can see.
- **T100.22.** PR-R-1: the GPU arm is the wgpu crate's GPU glass examples;
  `glass-cost` keeps the CPU half on the thread's clock. PR-S-18: the CPU
  search's iterations are counted, and the hang is recorded as one.
- **T100.23.** PR-R-3: K100.23's arm is `gpu_costs.rs` `instance` and
  `runs`.
- **T100.24.** PR-S-7, PR-R-4: one contract (draw the covered part), ink
  parity across canvas, GPU and `Band`, the `Band` leg in its own crate,
  and K100.24 with K4 for the device change.
- **T100.25, T100.26.** PR-R-2, PR-S-2: an image arm built first with
  near-square images; the criterion is the growth one image forces; the
  quantity is every image texture byte (a new `AtlasStats` field), with an
  injection for a power-of-two own texture; T91.66's strips are named as
  strips; both kill rules gain "if it fires" (PR-R-12).
- **T100.27.** PR-R-12: the bisection runs on the uniform shapes at the
  base first, and K100.27 gains "if it fires".
- **T100.28.** PR-F-2, PR-S-5, PR-R-5: the check counts `brk`, `madvise`,
  `mprotect`, mmap and munmap, and minor faults, on an area asserted past
  `KEEP_GLYPHS` (glyphs, not bytes). PR-R-6: K100.28 is one-sided, and a
  firing reports to the owner. PR-F-3: option C fails `font_heap.rs`'s
  second assertion, now Q10.
- **T100.29.** PR-S-19: the test asserts today's order, since Rust has no
  expected failure.
- **T100.31.** PR-S-14: `composition_of` is extracted and shown red
  first. PR-F-12: the agent's compose and the ABI stamp are siblings.
- **T100.32.** PR-F-10: `Patch::shadow` stays one field and
  `Patch::box_shadow` is added; the mirror sheets and their tests move.
- **T100.33.** PR-S-15: the invariant is stated per `Length` kind.
- **T100.36.** PR-S-22: the case goes in `session_replay_fails.rs`.
- **T100.41.** PR-R-11: a recipe that cannot run is recorded as not run;
  a regression is open for the next round, outside Q9's cap; the docs
  land after M100's close with their own SHA.
- **§3.** PR-R-9, PR-R-12: T100.11 before every scan-adding task; M100d's
  dependence on T100.1 under Q3 (b).
- **§4.** Q1 split by path; Q7 rewritten around the heap's top and minor
  faults; Q8 gains the `TextLook` carrier and the residual; Q10 added. The
  menu source, the extremes and `Patch::shadow` are decided in their tasks
  with their reasons, not asked.

## 7. What building found

One entry per departure from a task as written, and each `R-o-close`
member with the cap it counts against (Q9).

- **T100.11's red reading at the base** (`tests/corpus.rs`, 84 (scan,
  member) pairs, 266 instantiations): 26 pairs missed. 18 are R9's own
  (R-o-gates-1: `case_fold` on `call.path`, `call.type_qualified`,
  `call.trait_qualified`, `call.fn_ref`; R-o-gates-2: `frame_take` on
  `take.reassign`, `take.drain_collect_path`; R-o-gates-3: `region.cfg_not_test`,
  `region.cfg_any_test`, `region.out_of_line_mod` in `diagnostic_lines`
  and `line_breaks`, and in `line_breaks` also `region.feature_test_hooks`
  (its `"test"` substring match) and `region.test_attr` (it skips
  `cfg(test)` but not `#[test]`); R-o-gates-4: `literal.byte`,
  `literal.byte_string`; R-o-gpu-6: `cache_bounds` on `field.one_line`,
  `field.tuple`, `field.attr_same_line` and `field.pub_in_path`, the last a
  spelling R9 did not plant that the same text search misses). They are
  `KNOWN`, keyed to the finding, until T100.12–T100.16. Five were
  `call.fn_ref` in `diagnostic_lines`, `dispatch_answers`,
  `ident_from_string` and `overlay_readers` (two kinds in
  `dispatch_answers`): the plan's "scans that read the call role read
  both" lists, done in T100.11, turned them green. One is new,
  **R-o-close-1** (1 of Q9's 10 for M100b): `frame_take` does not see a
  tuple struct's buffer (`self.0`) taken. The rest of the call role's
  spellings the index cannot see in any scan: `call.macro_tokens` (a call
  in macro tokens that do not parse as expressions), named `// cannot-see:`
  in the six call-role scans and in the crate doc.
- **R-o-close-1's sibling sweep found R-o-close-2** (2 of Q9's 10 for
  M100b). A scan that reads a field access by `syn::Member::Named` alone
  is the family: `frame_take`'s `type_of` and `overlay_readers`'
  `recv_is_sink` (the other two `Member::Named` reads, in `lss_setters`
  and `catalogue_rows`, read struct literals, where a tuple field has no
  name to read). `overlay_readers` now reads the field role too
  (`self.<field>.len()` on a `Box<dyn OverlaySink>`), which showed its
  tuple member red (0 sites) and its `type_alias` member red: an alias is
  read by identifier, not resolved.
- **T100.0's `scope_of` takes the trap and the table's length, not the
  focus** (`scope_of(&trap, len)`): the rule is "from any focus", so the
  focus has nothing to decide. A second constructor,
  `FocusScope::subtree(table, node)`, is the scope of an overlay's own
  nodes, which the settle (an opening overlay takes its first focusable,
  in `pass.rs` and the driver twice) and the modal's own Tab branch walk;
  those walks are not the trap's and were never whole-table. Every walk
  call and its scope: `overlaid`'s modal branch, `subtree(modal)`; its
  closed-menu step, `scope_of(&trap)`; `dispatch_at`'s Tab,
  `scope_of(&trap)`; the settle, `subtree(overlay)`; `driver.rs` twice,
  `subtree(top)`; `tests/visible.rs` twice, `scope_of(&None)`.
- **R9's second case is not red** (T100.0): a menu the application closed
  before the Tab's pump is still in the last paint's overlay list, but
  `overlay_node` reads the popup's `open`, so `top_active` answers the
  modal and the modal's own branch walks its span (focus 7 -> 4, `ok`,
  under both strategies, at the base and after). `modal_trap.rs` keeps it
  as a fixture.
- **T100.0's cleared-focus fixture clears at the Tab's own dispatch**:
  a control disabled after it took focus keeps `input.focus` until the
  next event, whose dispatch clears it and then routes; so the Tab walks
  from `None` in the same call, which is the case. The matrix's row sets
  `focus = None` directly, the same state.
- **T100.0's matrix column runs keys and actions only** for its three new
  passes (`Mode::pointer`): the pointer's rules do not read focus, and the
  three earlier passes hold them. Classes printed: Plain `(true, false,
  false)` modal; Tip `(false, false, true)` popup; Menu `(false, true,
  false)` popup; Anchored, Toast and Cleared `(false, false, false)`, a
  window-anchored popup holding a label and one holding a closable toast.
- **T100.0 moved a plant it did not name** (`689c650f`):
  `overlay-readers-untyped-local` misread `overlaid`'s Tab rule's topmost
  entry, whose only consequence was to send Tab to `dispatch_at`'s
  whole-table walk; once that walk took the trap the misreading walked
  nowhere and the plant stayed green in `selftest-build`. It now misreads
  the trap itself (the topmost entry of any kind for the topmost modal),
  red on the matrix's Trap row ("Trap x Ev(Text): 12 failures"). The
  plant's purpose (a sink read through an untyped local, which the
  overlay-readers scan names as unseen) is unchanged.
- **T100.5's keyboard row is in the state sweep, not the event matrix**
  (`a11y_actions_land.rs`, `every_advertised_action_lands_in_every_state`):
  the row needs a node driven to a state through its published values, which
  the sweep already does and the matrix does not. The keys are judged by
  role: a slider's Up and Right against `Increment` (Down and Left against
  `Decrement`), a spin button's Up and Down only (its Left and Right move
  the caret). A splitter's axis is its orientation, which neither `SplitPane`
  nor `PaneGrid` publishes, so their keys are printed as not judged rather
  than guessed. The sweep's base reading: 24 failures over five nodes; after
  the nudge fix 20, all at an end (R-o-close-3..7, 5 of Q9's 10 for M100a).
- **T100.2's leaf branch has two shapes, and cannot see a leaf's
  clusters.** A single-line field (`TextInput`, `NumberInput`) never wraps
  and keeps its whole run in its rect by design (B7), so its case is
  `field_size`: one run under a clip inside its box. The catalogue's text
  leaves are 17 kinds (printed by `a11y_roles.rs`), not the plan's floor of
  four, so the gate has 14 new cases. "Unwrapped wider than the box" is
  measured from the case's text by the host's measurer, not from a wide
  layout: a filling leaf's run rect is its box, and an eliding one's is its
  cut. **The plan's TextArea injection (the offer in `own_inner_w`) stays
  green here**: the renderer re-wraps each run in its rect, so paint stays
  inside the box while the clusters behind the carets were laid at the
  offer, and the block stand-in has no clusters to read. It is red in
  `ime_area.rs`'s `a_fixed_width_area_wraps_at_its_own_width` ("`LATIN` did
  not wrap in a 200 px area", both strategies), which the header names. The
  sweep found R-o-close-8 (`Button`'s rect past its padding), fixed first.
- **T100.1's oracle reads the canvas's clusters, not its glyphs.** A
  `Placement` carries no cluster byte, so the recording `TextPaint` places
  each run through `FontStack::place_run_into`, as the canvas's painter
  does, and reads the clusters the glyphs were placed from through a new
  accessor, `ShapeScratch::shaped_run` (shaped runs only; a Latin line
  fontdue lays out is relined by the same rule and is not judged). Its
  first draft matched a logged run by text alone and read the left-to-right
  paragraph's "שלום " for the right-to-left one's: a run is cached by text
  **and look**, so the match is by both. The press is a quarter of a glyph
  in from its leading edge: the middle is a tie with the neighbour's edge,
  which the hit test may take either way (R9's probe pressed nothing).
- **T100.1's paragraph direction is read from the document's clusters**
  (`TextArea::rtl_paras`, alloc only): a paragraph's `'\n'` and the text's
  end sit at the paragraph's level, so their `rtl` is its direction, read
  before `reline` replaces a Latin line's (a right-to-left paragraph whose
  last line is Latin read 109.5 px with the read removed). The sweep gained
  that string and a two-paragraph one beyond R9's three. The family
  enumerated by the program is `TextArea`, `Label` and `Selectable` in one
  tree (only the area paints a paragraph as more than one run and answers
  a caret); `RichTextEditor` places words, whose right-to-left order is
  Q3 (a)'s documented limit (T100.29). **The GPU injection was not run**:
  the GPU places through the same `StackPainter::place`, and no
  `gpu-parity` scene holds a direction-differing line, so it could not go
  red; the wire injection (bits 4–5 dropped in `encode`) is red in
  `wire.rs`. Q8 (a)'s residual reads 46.6 / 39.2 px (pinned) and 43.2 /
  37.8 px (system), held within 0.5 px.
- **T100.3's rows advertise no `Click`, and the sweep judges the active
  descendant.** `Host::activate_row` runs a row's own handler, and an
  `OptionList`'s or a `CommandList`'s rows have none (`Handlers::handler`
  answers `None`: choosing is the widget's, not the application's), so a
  row's `Click` would be advertised and land nowhere, which T99.7's gate
  refuses. Enter, which chooses the highlighted row, is the reader's way;
  a row's action is left for the owner. The sweep's openers are every
  `KeyKind` and `ActionKind` on each focusable node and an
  `Event::ContextRequest` on every node with a box (a `ContextMenu`'s
  content is not focusable, and a context request is an event kind, not a
  key or an action); the `Menu` chooser has no trigger and opens only from
  the application, so the floor is the two choosers' triggers, the MenuBar
  and a ContextMenu's content (`list_highlight_a11y.rs` holds a PickList
  and a ContextMenu as R9 wrote them). Judging "the whole tree changed"
  stayed green with `OptionList`'s active descendant dropped (the rows'
  `selected` flags changed it), and the text-editor skip hid every chooser,
  whose trigger is a `TextInput`; the sweep compares every node's active
  descendant (its label and `selected`), and skips an editor's press only
  when the focused field's own paint moved. Base: 28 silent (MenuBar 15,
  chooser triggers 7, ContextMenu 4, the search field's chooser 2).
- **T100.11's plant is not the plan's example.** The plan's new spelling,
  `<str>::to_ascii_lowercase`, is in the corpus from the start as
  `call.type_qualified` (`case_fold` misses it, R-o-gates-1), and once
  T100.12 lands no scan would miss it, so a plant of it would go green:
  a plant must stay red. The plant adds `call.macro_at` (`m!(@at
  x.f(y))`), an index limit, which every call-role scan with a method
  target misses by name (EXPECT: `case_fold`).
- **T100.11's index change (1) reaches `calls()` too, in one respect**: a
  qualified self's type is put in front of the path (`<str>::f` was
  `["f"]`, and is `["str", "f"]`), so `ident_from_string`'s
  `<Ident>::new` reads as `Ident::new`. No callee changes, and every scan
  passed on the workspace before and after.
- **T100.11 adds a scan to `just scans`** (`--test corpus`), with two
  `build` plants (`corpus-new-spelling`, `corpus-cannot-see-dropped`).
  Seventeen scans moved; the two test files that are not scans are
  `index.rs` and `corpus.rs`.
- **T100.4's claim is not `Hit::inner`.** `Inner` is a repeater's row,
  and a scrollbar answers a hit as its own node with `inner: None`, so the
  plan's "a part a hit reports through `Hit::inner`" names nothing. The
  claim is `fulgurite::hit::claims_press`: from the hit to the pane's root,
  the first node that is focusable (a control takes a press by taking
  focus) or that answers a new provided `Node::takes_press(local)` (the
  parts that take a press without focus). Three kinds needed it, found by
  the catalogue column (`split_yield.rs`, `the_catalogue_claims_what_it_takes`:
  every handled `PointerDown` is claimed, and no `takes_press` point goes
  unhandled): `ScrollView`'s bar, `SearchField`'s × and `PullToRefresh`
  (a pull at the top), 6 unclaimed points at the base of the column. A
  `DataGrid` is focusable and claims its whole box, so its strip needs no
  hook; `Repeat` answers `Scroll` and draws no bar (printed). The hostile
  session widget overrides the new hook (`hostile_hooks`). Not a new
  finding: at the base the margin yielded to nothing.
- **T100.6's `NumberInput` cannot exhibit the defect.** Its text keeps
  only digits, `.` and `-`, none of which joins a cluster, so the snap
  removed from `TextInput::insert` alone is red on `TextInput` and
  `SearchField` (4 bad seeds and both named cases) and never on the number
  field; the plan's "red on NumberInput" does not hold. The sweep reads its
  caret through a new read-only `NumberInput::field()`. Its composition
  range is checked as a range and not against the composed bytes: it maps
  U+2212 to `-` (2 seeds read "holds `-`, composed `−`" before the
  exemption), which is its documented filter, not this defect. The base
  sweep on the pinned face reads 6 bad seeds of 40 (R9's 2 were on the
  system faces with fewer extender pieces).

- **T100.7's siblings are the compiler's, not a scan's** (rule 22). The
  hook's `fn` is held as `OnMenu` (`crates/fulgurite-shell/src/menu_hook.rs`)
  in a field private to that module, so `OnMenu::run`, which checks the
  mask, is the only call; a second call site does not compile (E0616, the
  `menu-hook-bypass` plant), and every `Event::Menu` construction names
  its source because the field is required. The index scan the task
  describes would hold by spelling what the type holds outright, so none
  was added. **A drawn list's choice is not checked again**: the host
  holds no copy of a `ContextMenu`'s table or mask (the rows are the
  widget's), so `take_menus` passes `Chosen::Drawn`, judged by the list's
  own filter (`menu.rs:74`, `:179`), as PR-S-4 says no injection here can
  reach. An accelerator is judged by the id's first position in the
  flattened application menu (the same entry unless two entries share an
  id). `examples/tray`'s `on_menu` no longer checks its own state for Open
  (it trusts the mask), so `tray_drive.py`'s leg (e) can see the defect;
  its fixed 0.4 s sleep became an ordered wait (Lock clicked behind Open,
  waited on through `#status`).

- **T100.8's widened count, read before any reason was written** (PR-S-9,
  PR-F-14). Outside the widgets crate the scan reads ten `crates/*/src`
  and finds, at the base, 48 sites (core 14, agent 2, reload 2, shell 25,
  text 2, wgpu 1, winit 2; device, lss and macros 0) and sets aside 129
  literals as output (lss 78, agent 30; the lexers' line counting is in
  byte literals, R-o-gates-4's role). Of the 48, 7 are the predicate's own
  body (not read: it is the set), 7 `ends_in_break`'s copy of the set and
  4 `paste_as_typing`'s `\r`/`\n` arms (both rewritten to `ends_line`),
  and 2 `recover`'s message wrap (rewritten, R-o-close-9); 2 were a bare
  `lines(r)`, a crate's own function and not `str::lines` (which cannot be
  imported as one), so only a path of two segments is a site now. That
  left **26 sites needing a reason**, under the 40 that would have stopped
  the task. The final reading also reads a comparison's literal however
  it is wrapped (`== Some(&'\n')`, a CRLF pairing), which adds the
  pairings beside each `ends_line` call: 34 sites in 22 functions, every
  one with a reason, 15 of them `.lines()` (fontdue's `Layout::lines` and
  core's `LineCount::lines` among them, which a name-only reading cannot
  tell from `str::lines`). **`paste_as_typing` is the
  sibling the scan found** (it pressed Enter for `\r` and `\n` only, so a
  pasted U+2028 was typed as a character and VT, FF and NEL dropped as
  controls; `paste_enter.rs` 5 of 8 separators red at the base), fixed
  here rather than in T100.9, whose matrix then covers paste too. R9's
  U+0085, VT and FF readings re-read under the predicate: each now fills
  `#area` as "one\ntwo" with no error (they were dropped, "onetwo", and
  refused with -32602).

- **T100.9's marker and matrix.** The marker is a second table,
  `fulgurite_agent::TEXT_METHODS`, rather than a fifth `MethodClass`:
  the class says whether a method changes state, which a recording reads,
  and a text-carrying method is a `Step` as well. The scan found four
  methods reading `text` (`input.compose`, `input.fill`, `input.paste`,
  `input.type`), over the floor of two. The matrix (4 methods by 8
  characters by 2 fields, 64 cases) found one more defect,
  **R-o-close-10**: `input.type` dropped a break into a text area (6 of 8
  separators). Its fix types a break as Enter into a focused multi-line
  field only; into anything else a break stays a character, which a
  single-line field drops as `input.paste` does. Refusing it there, as
  `input.fill` now does, was tried and taken back: with nothing focused
  it refused `session_replay_fails.rs`' recording of every C0 control,
  which presses nothing, and a refusal is not what a keyboard does. The
  plan's "paste's own rule bypassed" injection needed both of
  `TextInput`'s filters lifted (`paste`'s `printable` and `inserted`'s
  `line_breaks`): either one alone leaves the field dropping the break.

- **T100.10, as built** (Q1 (a); `docs/results-costs-m100.md`, K100.10).
  - **The walk alone fired K100.10** (6.6x per sibling at N = 1,000
    against N = 10), so the shipped fix is the rule's written response in
    a cheaper shape than it names: `ClipStack` keeps the fold from before
    its latest folded push, which a closed sibling restores in one step,
    and only two folded levels closed in a row walk the list. It holds
    (0.82x). The kept fold costs 24 B in every `ClipStack`, the streaming
    band's included (`just stack`'s band walk 3,712 -> 3,736 B), and
    `firmware_partial` +40 B of `.text`; the streaming `pop` does not use
    it, so its limit is Q1's as decided.
  - **The boot refusal measures a paint, not a type**:
    `fulgurite_device::fits_streaming(paint)` runs the paint once into a
    painter that counts clip nesting, because a tree's clips are decided at
    run time (`overflow: clip`, `Node::clips_children`, a widget's own
    pushes), not by its table. A nesting that grows with state is measured
    by the paint of that state; the rustdoc says so.
  - **The red is `tests/deep_clip.rs`, not a `clip_test.rs` case**: the
    text leg must draw with a face (the block stand-in is not shaped
    through `prepare`, and a `prepare`-only injection left the first,
    stand-in version green), which needs `fonts`, which `clip_test.rs`
    does not require.
  - **The members were listed by reading, not by an index scan**: the
    three list paths, the streaming band, the GPU (`parity.rs`, exact,
    1,088 at the base) and the contrast walk (exact; it now agrees with
    the canvas at every depth). The journal's `ClipContext` is left out as
    the plan says. A scan for every `ClipStack` field or local and every
    clip-popped `Vec<Rect>` was not built; it is owed to M100b's index
    work (T100.11's corpus) if a fifth holder appears.
  - **The catalogue's deepest clip nesting is 1** (25 scopes in 486
    commands, `deep_clip.rs`), so R9's S3 stands.

- **T100.14's reason binding is a fixture, not a corpus member, and
  reaches three scans.** The corpus counts sites, and a reason is judged
  after the count, so "a reason binds to the next site only" cannot be a
  member of any role; it is `tests/diagnostic_lines.rs`'s
  `a_reason_binds_to_the_next_print_only` over two fixtures
  (`tests/fixtures/reasons/`, one reason above two prints refused at `:7`,
  a reason each accepted). The window was the same in `case_fold` (four
  lines) and `frame_take` (two), so the rule is one function,
  `scans::reason_above`, called by all three; `line_breaks`' reason is per
  function by design and is not one of them. No workspace site moved in
  any of the three. The one reading of test code is
  `fulgurite_source_index::only_under_test`, evaluated over every
  assignment of the predicate's other atoms (`tests/index.rs` holds eleven
  predicates both ways); a file only a test `mod x;` names is test code in
  both scans (`file_only_under_test`), which the corpus's
  `region.out_of_line_mod` shows.

- **T100.18, as built.**
  - **The `Either` series is a bare nest**, `Either<T, Label>` a level,
    not a column holding an `Either` as R9's probe built it: the 4c fit
    needs fourteen depths from 3 to 16, and a column around each `Either`
    adds two depths a level. The bare nest prices the `Either`'s own term
    alone (54.2 B a level on `size`); R9's column reading (4,656 B at depth
    21 against 7,448) is recorded beside it in `docs/results-embedded.md`.
  - **`Option`'s term is measured, not the wrapper's**: the wrapper's
    304 B over-prices by 264 B a level, past the 224 B of room the other
    series keep, so the plan's second branch applies:
    `OPTION_STACK_BYTES` = 48 (the largest step over the column's, 40 B on
    `size`, plus 8). `Either`'s series sits under the model at every depth
    on both profiles, so it is priced by a measured term too,
    `EITHER_STACK_BYTES` = 128 (`release`'s largest step when chosen).
  - **The scan asked for more than `Option` and `Either`.** At the base it
    finds 24 containers and 2 swept (`Card`, `ScrollView`); the plan said
    "red at the base on `Option` and `Either`", and it is red on 22. The seven others the leaf tier can build are
    swept now (`Glass`, `Labelled`, `Pin`, `Pop`, `PullToRefresh`,
    `Tooltip`, `AppBar`; every one under its model on `size`), on
    optimised builds only, since with them the dev `fwq` overflows its
    4 MB of flash; the other 13 carry a `// stack series:` reason on their
    impl (`alloc` or `std` only, or closed by `Default` and so laying out
    nothing). The reasons bind through `scans::reason_above`.
  - **`Labelled` runs over the model on `release`** from depth 10 (5,552 B
    against 5,424 at 16). The model is claimed for `size` alone
    (M96/T96.18), so it is recorded, not filed.

- **T100.19, as built.**
  - **The fix is the reach alone.** The plan asked for the box intersected
    with the clip chain *and* the centre reachable. A centre `ui.explain`
    reaches is inside every ancestor's box, clipping or not, so the
    intersection is implied: with the reach check disabled both fixtures
    passed again, and with the intersection (`pass::in_view`) as well, no
    case could make it fire alone. It was taken out rather than kept as a
    second computation that cannot disagree (rule 23).
  - **The outside-parent fixture is placed by hand.** M56 made the derive
    keep a child inside its parent (a fixed 40 px column laid a wider
    child at 40 px, not past it), so `expect_reach.rs`'s host moves three
    of `#box`'s children 50 px right after each layout, as a hand-written
    container that misplaces one would.
  - **The sibling sweep found R-o-close-11**: `expect_unhandled` with a
    click passed on both out-of-reach nodes, since nothing took a press
    that landed elsewhere. `click` and `fill` already refused both.
  - **A repeater row's instance is refused**, with `ui.explain`'s answer:
    it has no table entry to explain. Before, it passed on its box.

- **T100.20, as built.**
  - **`Text` had to be classed too.** With the wildcard gone, a run under
    the probe needed an arm: it was a miss, and is now unmeasured as
    `"text"` (glyphs ink part of their box, in their own colour). The
    showcase catalogue's one run over another, the Accordion's "Your name
    and email", moves from measured to unmeasured: 2,004 measured and 35
    unmeasured of 2,117 at the base, 2,003 and 36 after, 0 below the bound
    in every palette both times.
  - **The ink tests copy the canvas's geometry** (`holds_stroke`: the
    width clamped to half the box, the inner radius the outer less the
    width, a zero-area hollow covering nothing; `holds_line`:
    `segment_cov`'s distance within `line_half_width`), and the red test
    reads the canvas pixel under each run's centre beside the walk's
    ground, so the two answers are held together rather than restated.

- **T100.21, as built.**
  - **The re-read is the poll's, not the pump's.** A pump can follow the
    read that recorded a change within the same tick, so a re-read it
    spent could still miss the second write; only `stale` (the poll, a
    whole `LSS_POLL_MS` later) re-reads, and it records what it found in a
    `Cell` so the frame it asks for sees the change in `changed`. A second
    poll before that pump still answers `true`.
  - **Content is a 64-bit hash of `fs::read`'s bytes**, kept per key, so
    the key holds no copy of the sheet; `lss::modified` had no caller left
    and is gone (`file_key` answers mtime and length).
  - **A third injection** (every re-read asks for a frame) was added for
    D10's half: red on both cases' "an unchanged re-read asked for a
    frame" and on the original live test.

- **T100.22, as built.**
  - **The capture gate is per side, not per window.** "`params.z +
    params.w + 1` at most the capture's extent" would cut a window a
    pixel at either edge needs: a pixel at the left edge reads `right` taps
    across, one at the right edge `left` taps back. So each of `left` and
    `right` is held under the extent (at most extent − 1), which moves no
    pixel, and a blur that covered the capture at the base is asserted to
    cover it still.
  - **The search bound is `2 * side + 5` widths, not `side`**, three pairs
    a width at most (11,535 on a 1,920 px side): a window must reach
    `side − 1` taps either way to cover a capture from any pixel in it.
    The injection bounding it at `side` widths differs on 4,869 of 278,632
    clamped comparisons.
  - **A blur wider than the surface answers without searching.** The
    first draft only stopped the search at the bound, and σ 1e9 then
    picked a width of 1: `f32` cannot tell `var(cap)` from a target
    10^12 times larger, every pair read the same error, and the first won
    under the strict `<`. It was green on the CPU test (σ ≤ 600 never
    reaches it) and red on the GPU's "still covers" assertion; three equal
    passes wider than the bound now return covering windows.
  - **The CPU arm is `benches --bin costs-m98c glass`**: `benches --bin
    glass-cost` has no window-search half; `costs-m98c glass` is the
    search alone (M98/T98.27's arm). The figures went in
    `docs/results-costs-m100.md`, which K100.10 had already begun, not a
    new `results-costs-m100c.md`.

- **T100.23, as built.**
  - **Tiles in the glyph atlas, not a one-off texture.** A one-off
    texture is bounded by the same `max_texture_dimension_2d` the atlas
    is, so a glyph past the limit cannot be one texture either. It is
    drawn as `PATH_TILE`-square tiles in the glyph atlas
    (`MaskKey::GlyphTile`), only those meeting the clip, each written from
    the glyph's rows in place (`write_sub_texture`), as a path is. A frame
    whose tiles are resident asks the painter for nothing, so the glyph
    is cached by what of it is on screen rather than "drawn uncached, as
    the canvas does"; the gate asserts no raster on the five frames after
    the first.
  - **The three-way answer is `atlas::Insert`**, matched without `_` at
    the glyph, path and image inserts. The path atlas's "never fits" (a
    tile no device can hold: none, wgpu's floor is 2,048) draws nothing
    and counts a give-up; the image atlas's is the refusal `image_slot`
    already makes past the device's limit. `Atlas::new` takes the limit.
  - **R9's below-the-limit observation is recorded, not changed**
    (`docs/results-gpu.md` §2e): a 3,000 px glyph grows the atlas to 4096²
    on a 32,768 px device and keeps it until the quiet-draw shrink.
  - **A second injection** (the resident check skipped, so every frame
    asks for the glyph) is red on the rasters assertion, 5.

- **T100.24, as built.**
  - **K100.24 fired on its first build and its written response
    holds.** Bounding each row's columns by the slice cost +6.6% and
    +8.0% on `raster_rows glyphs`; the canvas now checks the length once a
    glyph and draws a short slice in an out-of-line cold `blit_short`
    (`docs/results-costs-m100.md`, K100.24). The 64 px row is
    placement-bound (two inert changes move it −5.8% and +1.9%), and a
    second control was built to read its spread.
  - **The `Band` needed no change**, as §2 said; its leg holds it to the
    canvas to the byte on a one-byte cut and a half-rows cut.
  - **A half-rows cut was added beside the one-byte cut** in both tests:
    the one-byte cut can only remove a corner pixel, so it shows no panic
    and parity, and the half cut shows that the rows a slice holds are
    drawn (ink strictly between none and the whole glyph).
  - **The siblings are a new scan, `coverage_consumers`**: every call of
    `coverage` under `crates/*/src` (five, in four functions) sits in a
    consumer the scan's table names with its hostile test; held to the corpus
    (`call.macro_tokens` cannot-see, as every call scan). The functions a
    consumer's closure hands the slice to are named in its header as what
    it cannot see. The GPU's upload is one function now
    (`write_covered`), behind `write_texture` and T100.23's
    `write_sub_texture`.

- **T100.25, as built.**
  - **One settle function** (`settle_atlases(whole, side)`) for the image,
    glyph and path atlases, with the whole-surface condition at its head,
    as the siblings line asked. The gate destructures `AtlasStats` without
    `..`.
  - **The red reads 5 uploads and 46,200,000 B after the first**, not the
    plan's 6 and 55,440,000 B: the gate counts from the first whole draw,
    so the first upload is in its baseline. That is the same six uploads.
  - **K100.25's arm times the frame with the device waited for, not GPU
    timestamps.** The cost the finding names is an atlas rebuild and a
    re-upload, which a timestamp query over the passes would not see
    (`docs/results-costs-m100.md`, K100.25). It holds: partial-row uploads
    5 to 0, every median inside the spreads.

- **T100.26, as built.**
  - **Tiles in the one image atlas, not a texture of the image's own.**
    The shader reads an image's texel by index (`textureLoad`, M95/T95.21),
    so a cut image's tiles can be slots like any other and each draws as a
    quad over its share of the rect, with `params` carrying the whole
    image's mapping on the cut axis. An own texture would have needed a
    bind group per image and a pass split at each one. `image_texture_bytes`
    is added as planned and counts the atlas, the only image texture.
  - **The criterion is per image**: cut when the square atlas its long
    side needs holds more than 16× its texels (`image_tiling`), not
    "past the edge its other contents need", which would make one image's
    layout depend on what else a frame drew. A near-square image is never
    cut; a small one is laid whole at the 1,024² floor.
  - **It moved five growth tests**, as the kill rule's arm predicted for
    the strips: each drew a long strip to make the atlas grow, and a strip
    grows nothing now. They draw 1100 × 300, 1100 × 2100 and 1500 × 180
    (the review's 1000² pair became 900² so all three pack in 2048 rows),
    and each says why. **One behaviour is reversed on purpose**: a strip
    one texel past the device's limit was refused and is drawn now, as the
    canvas draws it; the refusal is held on an image laid whole, on a
    device limited to 2,048.
  - **The injection the plan named for the seams left the first test
    green** (a tile mapping its own quad): at ordinary rects the two
    mappings round alike. A 400-row sweep of seams at a moving offset and
    scale separates them (0 px with the fix, 37 with the injection), and it
    compares a cut image with the same image laid whole on one GPU
    (`Gpu::set_cut_images`, a hidden test switch), because against the
    canvas the sweep found **R-o-close-12**: the GPU's quotient rounds
    otherwise than the canvas's near a texel boundary, cut or not (17 of
    465,236 px; 84 of 480,000 on a 20000 × 64 sweep). Flat inputs changed
    nothing and one `fma` residual step halved it; the exact fix changes
    the canvas's formula, and was built on the owner's ruling of
    2026-12-12 (`c58beb8f`): every raster multiplies by one `k = iw / w`
    the CPU computes, so the sweep asserts the canvas too (17 px -> 0).

- **T100.27, as built.**
  - **K100.27 fired on the first build and its written response holds**:
    counting the read buffer's capacity on every frame charged a uniform
    1 × 1 GIF 510 B against its pinned 505 (a `Vec`'s 8-byte least
    allocation). Counted only past a larger frame, every pin holds
    (`docs/results-costs-m100.md`, K100.27).
  - **The pins came first** (`329d798f`): four uniform shapes' smallest
    limits, exact, at the base.
  - The sweep's seven orders are at side 1024 only (a full-screen frame is
    the case; 2048 reads the same ratio, R9's 1.308×), and the stated
    constant is `GIF_TABLES`, 48 KiB: the measured tables are 37,244 B.

- **T100.28, as built.**
  - **Q7's arms disagreed, and the rule decided.** The headless `Host`
    churns: 7.05 `brk` and 2,026 minor faults a keystroke after warm-up,
    with mmap and munmap at 0, which is Q7 (c)'s false zero reproduced.
    The live showcase reads none: 0 calls and 0.00 faults on a 62 KB area
    its keystrokes land in. The stop condition needs both arms quiet, so
    option C is built, and the live zero is recorded unattributed
    (`docs/results-costs-m98c.md` T98.30).
  - **The live count had to be taken from the launch.** Yama's
    `ptrace_scope` 1 refuses attaching to a running window, and
    `strace -p` then wrote an empty count that read as zero. The window
    runs under strace from its start, with the total printed as setup.
    The fill took 4,000-character chunks: `input.fill` refuses more than
    4,096 characters a request, so the rest was pasted.
  - **The base read 25 allocations a keystroke**, not the plan's 27: the
    red test counts after 20 warm-up keystrokes, where M98's probe
    counted from the first. The largest block is 4,194,304 B either way.
    The bound is the measurer's own scratch at `KEEP_GLYPHS` glyphs, read
    as its largest block (2,097,152 B), since a glyph count is not a size.
  - **The area released its buffers in two places, and each hid the
    other**: on `Event::Focus { gained: false }` and at any layout
    without focus. With either one injected away the blur test stayed
    green. Only the blur release ships, because it is the one Q10 (a)
    names, and with it removed the test is red (8,274,488 B held after
    the blur). `probe` releases nothing, since it changes nothing.
  - **The lent buffers are the run's only**: the layout, the placements
    and the shaped run. The cap-shift table and the shaper's parsed faces
    stay the measurer's, because they belong to its stack, and lending
    them would carry one stack's state to another.
  - API: `TextMeasure::shape_lent` (provided, `alloc`; a wrapper must
    forward it, and `Finite` does) and `fulgurite::cx::LentLayout`.

- **T100.30, as built.**
  - **The program found six kinds, not the plan's six.** A catalogue
    leaf whose height rises from 400 to 40 px of its own width is a
    member: `Label`, `Button`, `RichText`, `Markdown` (and so
    `LinkedMarkdown`, whose kind it is), `Chip` and `Selectable`.
    `TextArea` and `RichTextEditor` wrap inside a box whose height does not
    follow their lines, so the height test cannot find them; they are
    judged as cases anyway, beside every member. Only the three rich kinds
    broke at a no-break space; the measurer's and the shaper's breakers
    already joined.
  - **The oracle's first row test counted glyph tops**, which differ
    within a line ("a" against "k"), so every glyph was a row; a row is a
    band of tops now. And a width narrower than `100 km` breaks inside it
    whatever joins it, so the widths judged are the accepting direction's
    own: those where an ordinary space leaves `km` alone after a whole
    `aaaa 100` row.
  - **An injection that restored only `Markdown`'s `find` hung** instead of
    going red: the trim kept the no-break space, the find stopped on it,
    and the word was empty and never advanced. The injection restores both
    halves of the split.

- **T100.31, as built.**
  - **`None` does not hide the caret.** winit's `None` asks for no
    cursor; a field has no state for a hidden caret, so `None` leaves it
    at the preedit's end, as before. A range puts it at the range's end
    (`Composition::preedit_caret`), clamped and moved back to a grapheme
    boundary.
  - **The test call sites took `None`** (62 of them, by a script that
    matched each `Preedit(..)`'s parentheses), which is the old behaviour
    exactly; the new field is exercised by `ime_cursor.rs`, `agent_compose.rs`
    and the stamp test. `NumberInput` carries the cursor through its digit
    filter, as what the filter keeps of the text before it.
  - **The stamp check reads the real `event.rs`**, hashed in a
    workspace-shaped tree as it is and with `Composition` put back to one
    field (`tests/stamp_source.rs`); it does not build two images.

- **T100.32, as built.**
  - **The short forms lower to `box_shadow`, not to three setters.** The
    plan had every form write `shadow`, `shadow_offset` and
    `shadow_color`; the drop cannot be spelled through `shadow_offset`
    (`ShadowOffset::px` saturates at ±127, and the drop is `y = -128`), and
    a separate `shadow_drop` setter would be a `Patch` method `.lss` never
    declares, which `lss_setters.rs` refuses. So `box-shadow: 12px` and
    `none` lower to `Patch::box_shadow(blur, None, SHADOW_COLOR)` (a new
    `Val::ShadowDrop`), which writes all three fields, and the full form
    keeps its three setters, now always with a colour. Both are `ALSO`
    setters, so the every-variant sheet sets each.
  - **The family is `ALSO`'s properties**, and today that is
    `box-shadow` alone: `padding` and `border` lower to one setter each.
    Every ordered pair of five accepted forms (25) is checked through the
    run-time reader.

- **T100.33, as built.**
  - **One function, `ops::axis_set`**, which both `limited_offer` and
    `limited_box` call, with the parent's maximum before the node's own
    limits; the reading is `limited_box`'s (a `max-width` does not bound
    a scroll axis).
  - **The sweep found a second disagreement, R-o-close-13** (M100d, 1 of
    Q9's 5): a `Fixed` axis whose ratio-derived partner a limit cuts. The
    box pulls the `Fixed` axis back to keep the ratio; the offer could not,
    because it had already made that axis tight at the `Fixed` value. It
    lands in its own commit with the sweep, which is the gate for both;
    the offer's follow now clamps into the limits alone.
  - **The sweep's ratios are 16 / 9 and 9 / 16** (9,216 cases), so the
    `Fixed` follow is asked on both axes. **A named tree case for it was
    wrong and was dropped**: a column offers a `Fixed`-height child a tight
    height, so the parent decides 250 and both paths agree on 300 × 250;
    the defect needs a loose offer, which the ops-level case has.

- **T100.34, as built.**
  - **The siblings are the compiler's, not the index's** (rule 22): the
    swap's record and the installs' count are private fields of
    `hot::Refusals`, written only by `Refusals::swapped` (the swap) and
    `Refusals::installed` (open, resume, a device-loss move), and the bar
    reads them only through `hot::bar`. A scan printing every write to a
    `Hot` field would hold a spelling; the type holds the family. Plant
    `build/reload-bar-install-writes-swap`: an install writing the swap's
    count does not compile.
  - **Shown on an extraction first**: the header choice and the three
    writes moved into `hot::Refusals` and `hot::bar` with the base
    behaviour (an install overwrote the swap's count), and the unit test
    went red on both of R9's sequences; then `installed` stopped writing
    the swap's count.
  - **The live leg is not added.** The plan's GPU leg would open a second
    window with `Request::OpenWindow` after the invalid-WGSL step, and
    `fixtures/hot-window` has no way to ask for one; adding it would
    change the program the other legs drive. The unit test goes through
    the functions every install site calls, which the compiler makes the
    only route.
  - `app.reloads` gains `installs_refused`; `shaders_refused` is the last
    swap's alone.

- **T100.35, as built.**
  - **`Session::a11y_action` still answers "queued or ran"**, not "changed
    anything". The plan had it answer whether anything changed, so a no-op
    presents nothing; but a main-table action is queued (`Host::action`)
    and runs in the next pump, so whether it changed anything is known only
    after that frame. With the arm asking the window's own frame
    (`ask_input_redraw`), the frame's damage decides the present
    (`pacing::present_needed`), which is the claim: the second focus on the
    focused `Primary` read (presented, skipped) 1, 1 at the base and 0, 3
    after.
  - **The live leg waits on the input's own frame**, the first journal
    frame since the action that reports an input latency, under a hang
    ceiling. A wait on "one more redraw of either kind" could stop on an
    unrelated skipped frame (each `app.perf` poll is one) before the
    action's; the latency also proves which frame it was.
  - The scan is `redraw_reasons` (a new module under `src/scans/`, held to
    the corpus's call role: six spellings classified, `call.macro_tokens`
    named cannot-see as every call scan does). Six existing platform
    redraws gained a `// redraw:` reason.

- **T100.36, as built.**
  - **The export refuses in the generated code**, not at generation: a
    window step ends the exported `fn` with a `panic!` naming the step and
    `ReplayError::WindowOnly`, and nothing after it is written, as nothing
    after it replays. A comment in its place would have exported a test
    that passes where `replay` refuses, and a refusal from `export_fn`
    would change its return type for a case no caller produces.
  - **One map, `session::on_host`**, from a recorded method to `OnHost::Run`
    or `OnHost::WindowOnly`, matched over `Option<MethodClass>` without
    `_`; replay and export both call it. Plant
    `build/replay-export-class-unmatched` (a fifth `MethodClass`) does not
    compile there.

- **T100.39, as built.** The check does more than print the two counts:
  an inline block whose fence says `no_run` or `compile_fail` is refused
  (plant `static/book-inline-no-run`), since the first page now calls
  every inline snippet executed. All 18 inline blocks run today, and the
  one `no_run` block (`index.md`'s `examples/minimal`) is included.

## Appendix — every finding, its task and its status

<!-- ledger:start -->
| finding | severity | task | status | note |
|---|---|---|---|---|
| R-o-core-frame-1 | S2 | T100.0 | fixed | `e02cb7c5`: every focus walk takes a `FocusScope`; `modal_trap.rs` Window and Cleared red -> green; matrix trap Key 32 failures under the whole-table walk -> 0 |
| R-o-core-style-lss-1 | S3 | T100.32 | fixed | `7f9a224d`: Q5 (a), every `box-shadow` form writes blur, offset and colour (`Patch::box_shadow` for the short forms); a later `24px` over `0px 8px 16px red` reads the drop and the default colour; 25 form pairs, 0 keep the earlier |
| R-o-core-style-lss-2 | S3 | T100.33 | fixed | `f7903b68`: offer and box ask one `ops::axis_set`; an unbounded `Fill` with `max-width` and a ratio: box 67.5 outside the 168.75 offered -> inside; the sweep 168.75 px -> 81.25 (all R-o-close-13) |
| R-o-core-style-lss-3 | S4 | T100.37 | fixed | `039c36e9`: Q6 (a), the rustdoc says a live window falls back to the compiled sheet; `lss_live.rs`' broken-save leg read `COMPILED_INK` after a good #405060 edit |
| R-o-widgets-text-1 | S2 | T100.1 | fixed | `286ce94e`: paint takes the paragraph's direction in `TextLook` bits 4–5; `bidi_wrap_carets.rs` 124.3 / 81.2 px and 81 / 39 presses -> 0.0 px, 0 (pinned / system); residual recorded (Q8) |
| R-o-widgets-text-2 | S2 | T100.2 | fixed | `0788cef8`: the room is the own box; `rich_own_box.rs` 1 line, 7 spans past -> 4 lines, 0; `wrapper_contract` judges 17 text leaves by their runs |
| R-o-widgets-text-3 | S3 | T100.29 | fixed | `1b20d871`: Q3 (a), documented in both widgets' rustdoc, `book/src/text.md` and the handoff; `rich_word_order.rs` holds today's order (logical first word at x 0, last at 73-74) on the pinned and system stacks |
| R-o-widgets-text-4 | S3 | T100.6 | fixed | `d3219b8c`: the caret steps to the boundary at or after an insert, the preedit keeps its bytes; `insert_boundary.rs` 6 bad seeds of 40 -> 0 |
| R-o-widgets-text-5 | S3 | T100.30 | fixed | `df3416ec`: `breaks` joins U+00A0, U+202F, U+2007 in RichText's and Markdown's word splits; `nbsp_breaks.rs` finds six kinds from the catalogue (floor RichText), judges nine: the rich three red at 72-96 px ([7, 2]) -> 5 glyphs on the last row |
| R-o-widgets-other-1 | S2 | T100.3 | fixed | `0419e695`: rows published, the highlighted one the active descendant; `list_highlight_a11y.rs` red -> green; the open-popup sweep 28 silent -> 0 |
| R-o-widgets-other-2 | S2 | T100.4 | fixed | `945a52e2`: the margin yields to a pane's child that takes a press (`hit::claims_press`); `split_yield.rs` 6 of 8 bar columns -> 0, 12 pairs, the catalogue column 6 unclaimed -> 0 |
| R-o-widgets-other-3 | S3 | T100.5 | fixed | `770f5ced`: collapsed, the step picks the handle; `range_collapsed.rs` Right 0.50..0.50 -> 0.50..0.55; state sweep 24 failures -> 20, all R-o-close-3..7 |
| R-o-shell-1 | S3 | T100.27 | fixed | `a3fb9102`: a GIF's read and index buffers are charged at the largest frame read so far; seven frame orders at their own smallest limits 1.001-1.003x (base up to 1.315x); K100.27 fired, its response holds (uniform pins unchanged) |
| R-o-shell-2 | S3 | T100.21 | fixed | `f2a9cefb`: the key is mtime and length, and the first poll after a change re-reads the bytes once; `lss_live.rs` two writes at one mtime, other length and same length, both kept A -> both B; the length dropped red on case 1 only, the re-read removed red on case 2 only |
| R-o-shell-3 | S3 | T100.20 | fixed | `27ab20ae`: `StrokedRect` and `Line` are ground where they ink, `ground_at` exhaustive by variant; border and line 21.00 against the page -> 1.00 against black (canvas black); the arms removed with a wildcard: red; catalogue 2,004/35 -> 2,003/36 measured/unmeasured, 0 below |
| R-o-platform-1 | S3 | T100.7 | fixed | `d9757653`: `Event::Menu` carries its menu, the hook's only call checks that menu's mask; `menu_source.rs` id 1 from a masked tray ran -> refused, the wrong-mask cases green; `tray-drive` (e) `[0]` |
| R-o-platform-2 | S3 | T100.31 | fixed | `6a7fe947`: `Composition::Preedit` carries the cursor; `composition_of` keeps it; TextInput and TextArea caret 56 -> 8, 24, 56 at cursors 0, 3, 9; `input.compose` takes `cursor`; the stamp follows the type |
| R-o-platform-3 | S3 | T100.34 | fixed | `d48c1b9e`: `hot::Refusals` keeps the swap's record apart from the installs' count, private fields; (a) WARNED read RESET after an open, (b) RESET read WARNED -> both stay; plant `reload-bar-install-writes-swap` does not compile |
| R-o-platform-4 | S4 | T100.35 | fixed | `bcecf7d9`: the A11y arm stamps `input_at` and asks `ask_input_redraw`; `a11y-drive --input`: a second focus presented 1 -> 0, a press timed `[]` -> one latency; `redraw_reasons` 6 bare platform redraws -> 0 (plant `a11y-redraw-bare`) |
| R-o-platform-5 | S4 | T100.38 | fixed | `7962f36e`: the manifest says the gate passes and cites "K90c: the decorations return"; `check_tray_symbols.sh` read 3,281,488 B against 3,300,000, exit 0 |
| R-o-gpu-1 | S3 | T100.22 | fixed | `42a84423`: the search stops at `2 * side + 5` widths and each pass is clamped to its capture; sigma 1e6 8,140,527 pairs -> 0 (bound 11,535), reach 939,987 -> 319 over a 320 px capture; the 1e9 sweep case restored, 0 apart; K100.22 holds |
| R-o-gpu-2 | S3 | T100.23 | fixed | `17a92844`: `atlas::Insert` answers never-fits apart from full, and such a glyph is drawn in tiles meeting the clip; a 6,000 px glyph on a 4,096 px device GPU ink 0 -> 21,267 (canvas 21,267), resets and give-ups +5 -> +0 over five frames; K100.23 holds |
| R-o-gpu-3 | S3 | T100.24 | fixed | `756704e9`: a short slice draws what it holds on the canvas, the GPU and the `Band`; hostile one-byte and half-rows cuts, canvas = GPU on ten frames, band = canvas 0 px; `coverage_consumers` holds the 4 consumers to their cases; K100.24 fired, its response holds; K4 +0 |
| R-o-gpu-4 | S3 | T100.25 | fixed | `98200bcd`: one `settle_atlases` judges all three atlases on whole-surface draws only; `atlas_shrink.rs` 0 shrinks and 0 re-uploads over five rounds (base 5 and 5); K100.25 holds, partial uploads 5 to 0 |
| R-o-gpu-5 | S3 | T100.26 | fixed | `0cabe299`: a long image is cut into tiles in the one image atlas; 20000x64 4 GiB -> 16,777,216 B (838.86x -> 3.28x, bound 16x), 0 px from the canvas; a 400-row seam sweep cut = whole 0 px; K100.26 holds |
| R-o-gpu-6 | S3 | T100.16 | fixed | `8a28c33f`: a field's line from its `syn` span (the index's `field_lines`), never skipped; R9's plants 1 store -> 4; corpus `field.tuple`, `.one_line`, `.attr_same_line`, `.pub_in_path` 0 -> 1, KNOWN empty; workspace 95 -> 96 stores; the text search restored is red on all four |
| R-o-agent-reload-macros-1 | S3 | T100.8 | fixed | `06d4cc5e`: fill and its read-back ask `ends_line`; `input.rs` 5 of 8 separators refused -> 0; `line_breaks.rs` reads every crate (34 sites, 22 functions), `paste_as_typing` rewritten |
| R-o-agent-reload-macros-2 | S3 | T100.9 | fixed | `2d69fbb5`: a fill refuses a break into a single-line field before queuing (12 events -> 0); `TEXT_METHODS` marked, scan-held; `text_methods.rs` 64 cases |
| R-o-agent-reload-macros-3 | S3 | T100.19 | fixed | `a6ae6a50`: a click at the centre must reach the node (`ui.explain`); `expect_reach.rs` a node below its scroller and one outside its parent Ok -> refused, in-reach nodes Ok; every public `TestApp` method classed (`harness_claims`), 4 claims run on both; the reach check disabled is red on both |
| R-o-agent-reload-macros-4 | S4 | T100.36 | fixed | `8d9f1e27`: replay and export ask one `session::on_host`; an exported `app.quit` failed as "failed" -> refused by name (`WindowOnly`), as replay refuses it; plant `replay-export-class-unmatched` does not compile |
| R-o-gates-1 | S3 | T100.12 | fixed | `46f3f9a6`: the scan reads the call role (every call kind and `Index::refs`); R9's fixture 1 site -> 4, 3 without a reason; corpus `call.path`, `.type_qualified`, `.trait_qualified`, `.fn_ref` 0 -> 1 per fold; method-only filter restored is red on all four |
| R-o-gates-2 | S3 | T100.13 | fixed | `b0cba3d8`: a reassignment with no take before it is a take, and the collect walk follows a path-call `drain`; R9's fixture 1 site -> 3; corpus `take.reassign`, `take.drain_collect_path` 0 -> 1; workspace 17 -> 33 takes, the 16 reassignments each with a reason; each half's injection red alone |
| R-o-gates-3 | S3 | T100.14 | fixed | `6a631e48`: one predicate evaluation (`only_under_test`) and file cfg in both scans; R9's diag fixture 1 site -> 3 (:10, :16), lb 0 -> 1; corpus regions 0 -> exact in both; sibling: a reason binds to the next site only (`reason_above`, three scans), fixture refused at `:7`; each injection red alone |
| R-o-gates-4 | S3 | T100.15 | fixed | `475c290b`: one `lit_holds` for the scan's three walks reads byte and byte-string literals; R9's `first_line` 0 sites -> 1; corpus `literal.byte`, `.byte_string` 0 -> 1; workspace 66 -> 75 sites, 9 byte literals in 5 functions each given a reason; `Lit::Byte` dropped is red |
| R-o-gates-5 | S3 | T100.17 | fixed | `6b6417d3`: shown first, R9's two injections green at the base; family (b) bounds nodes with a box, nodes focused and per `EventKind` steps sent and steps that changed pixels (`NO_PIXELS` with reasons); no-op `Action::Focus`, the `false` focus gate, pointer misrouted to the root and an unsent decided kind each red; T99.1's plant red, an `elides_children` fault red on the over-report bound |
| R-o-embedded-docs-goals-1 | S3 | T100.18 | fixed | `32b63018`: `OPTION_STACK_BYTES` 48 and `EITHER_STACK_BYTES` 128; at the base the `Option` series fit 397.9 against 360 and ran over from depth 9, `Either` 54.2 against 304; after, 397.9 against 408 and 54.2 against 128; the `stack_series` scan finds 24 containers, red on 22 at the base, 11 swept and 13 with a reason; reverting the term and dropping `Card`'s series each red; firmware +0 B |
| R-o-embedded-docs-goals-2 | S4 | T100.39 | fixed | `a2fd5a66`: the first page names both kinds; `check_book_includes.sh` prints 15 included, 18 inline, and refuses an inline block that does not run (plant `book-inline-no-run`) |
| R-o-embedded-docs-goals-3 | S4 | T100.40 | fixed | `1b12c1d0`: the method section and both §8 bullets say the owner's 2026-11-22 confirmation (i9-14900K from 2026-11-18); M92's R-g-close-14 row has a note |
| R-o-close-1 | S3 | T100.11 | fixed | `7e088fa7`: a tuple field read by position (`member_name`); corpus `field.tuple` Vec=0 VecDeque=0 String=0 -> 1 each; sibling `overlay_readers` Box=0 -> 1; Named-only restored red in both |
| R-o-close-2 | S3 | T100.11 | fixed | `c5674967`: an alias naming a sink is a sink, to a fixed point; corpus `field.type_alias` Box=0 -> 1; the alias walk removed is red by name |
| R-o-close-3 | S4 | T100.5 | fixed | `9079bf7e`: a step offered only where it moves; state sweep Volume Min/Max advertised -> not; 20 -> 16 failures |
| R-o-close-4 | S4 | T100.5 | fixed | `73f727e3`: a step offered only where it moves; Quantity at 0 and 10 advertised -> not; 16 -> 12 failures |
| R-o-close-5 | S4 | T100.5 | fixed | `1cc776bf`: a step offered only where a handle moves; Price at 0 and 1 advertised -> not; 12 -> 8 failures |
| R-o-close-6 | S4 | T100.5 | fixed | `06b1028c`: a step offered only where the split moves; Sidebar at 0.06 and 0.94 advertised -> not; 8 -> 4 failures |
| R-o-close-7 | S4 | T100.5 | fixed | `ab3134d9`: a step offered only where the divider moves; Workspace at 0.06 and 0.94 advertised -> not; 4 -> 0 failures |
| R-o-close-8 | S4 | T100.2 | fixed | `9b1af39c`: the rect ends at the content box; `button_label_room.rs` 200 -> 186 |
| R-o-close-9 | S4 | T100.8 | fixed | `222280c8`: a message breaks at every `ends_line` character (`recover::paragraphs`); `failure_screen.rs` 6 of 8 separators one line -> 0 |
| R-o-close-10 | S3 | T100.9 | fixed | `2d69fbb5`: `input.type` types a break into a focused text area as Enter; `text_methods.rs` 6 of 8 separators dropped -> 0 |
| R-o-close-11 | S3 | T100.19 | fixed | `a6ae6a50`: `expect_unhandled` with a click fails when the press did not reach the node; `expect_reach.rs` 2 of 2 out-of-reach cases passed -> 0 |
| R-o-close-12 | S3 | T100.26 | fixed | `c58beb8f`, on the owner's ruling of 2026-12-12: every raster takes `floor((centre - x0) * k)` with `k = iw / w` from the CPU, the shader divides nowhere; the seam sweep's canvas comparison 17 px -> 0, asserted |
| R-o-close-13 | S3 | T100.33 | fixed | `32f93ebc`: the offer's follow clamps into the limits alone; 9,216 cases, 480 at 81.25 px -> 0 |
| R-o-close-14 | S4 | T100.28 | fixed | `f7abbf2d`: `textarea_lent` allowed zero tests alone (unallowed 1 -> 0) and three slow GPU plants re-anchored at T100.22/T100.25's code (3 of 7 not applied -> 7 of 7 red) |
| R-o-close-15 | S3 | T100.41 | fixed | `8fc559a8`: the vello arm passes T63.6's shadow defaults, and `competitors.sh smoke` builds it; `just compare-smoke` 1 failed -> 0 (outside Q9's cap) |
| R-o-critic-1 | S3 | T100.10 | fixed | `1adbc65a`: list paths re-derive the fold (`ClipStack::pop_in`), 64 -> 1,088 px at outer 8..16 on the canvas, `prepare` and the band's list; streaming refused at boot past 9 (`fits_streaming`); K100.10 holds |
<!-- ledger:end -->

**Carried from M98, not an R9 finding.** `check_review_ledger.py` reads
only the table above and only ids R9 defines, so this row is kept by hand.

| item | origin | task | status | note |
|---|---|---|---|---|
| T98.30 option C | the owner's ruling, 2026-12-07 (`docs/plan-review-fixes-f0cbf519.md` §7) | T100.28 | fixed | `6abfd31c`; Q7's headless arm churned (7.05 `brk`, 2,026 faults a keystroke), the live one did not; a focused `TextArea` lends the measurer its buffers and gives them back on blur: 25 allocations a keystroke, the largest 4 MiB, to 0; K100.28 holds |
| measurement round | R9 §2, §6 | T100.41 | done | 2026-12-12: all four recipes ran (`docs/results-competitive.md` §8 "T100.41" and §9, `docs/results-consumers.md` "At M100's close", R9 §2's addendum); the first `just compare` could not run (R-o-close-15). Open for the next round: three stage rows of the frame arm over the timing rule (M63, M98, M99), and the default `.text` and Android package over their ceilings (M62, M64, M99) |
