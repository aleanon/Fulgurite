# M95 — fixing the review at `7536906f`

> **Written 2026-12-02, on the owner's word** ("then run a new full review
> after M94d … and then plan the next milestone from it"). The review is
> `docs/results-review-7536906f.md` ("R4"): 50 findings, 1 S0 (an S1 on
> M91's scale), 6 S2, 33 S3, 10 S4. This plan fixes all of them in four
> groups, each closing on its own `just ci-verify`. **Its §4 questions were
> answered 2026-12-02, all as recommended.** **T95.0 is built**
> (`056bc2a3`, alone, per Q1) and **landed on `just ci-verify deadec0e`
> green** (38 steps, 0 failed, 0 skipped), 2026-12-02. **T95.1–T95.4 are
> built** (2026-12-02, `d7a04727`..`8e0466ca`): five findings fixed, and
> three more filed and fixed by T95.4's sibling sweep (R-i-close-1 to -3).
> **T95.5–T95.7, T95.28 and T95.29 are built** (2026-12-02,
> `e4c5315b`..`0ef12425`): eight findings fixed, three more filed and
> fixed (R-i-close-4 to -6), and M94's two decided leftovers shipped.
> **M95a DONE 2026-12-02: `just ci-verify 0307f2d0` green** (38 steps, 0
> failed, 0 skipped), on its first run. **T95.12–T95.16 are built**
> (2026-12-03, `0f5b1717`..`8773e825`): eight findings fixed and
> R-i-gates-6 split (its requirements fixed, its display half not
> reproduced, its zero-test half open). **T95.17–T95.20 are built**
> (2026-12-03, `9ce7bcd9`..`c5ce07ad`), with the owner's Q9 and Q10 of
> the same day: the agent's four locator findings, five doc-drift
> findings, R-i-gates-6's zero-test half and the partial stack model's
> slope; six more filed and fixed (R-i-close-7 to -12). **M95c is built
> and awaits its `just ci-verify`.** R-i-gpu-1 and -2 were left for
> T95.21; T95.17's corpus listed them known-red, and its RTX leg was run
> with T95.21 (§6).
> **T95.8–T95.11 are built** (2026-12-03, `e55c9fa4`..`dc01926a`): T95.8's
> request was built and its kill rule K95.8c fired on the frame arm, so
> the fallback was taken (`docs/reveal-decision.md` §6) and R-i-frame-2
> closes `measured`, for the owner; eleven findings fixed, R-i-widgets-2
> split, and three more filed and fixed (R-i-close-13 to -15). **M95b is
> built and awaits its `just ci-verify`.**
> **T95.22–T95.27 are built** (2026-12-03, `03cc1081`..`496195dc`): five
> findings fixed, R-i-platform-2 closed `measured` on its kill rule (for
> the owner), and three more filed and fixed (R-i-close-16 to -18, the
> last T95.27's atlas peak). Every arm and kill rule is in
> `docs/results-costs-m95d.md`, each committed before its fix.
> **T95.21 is built** (2026-12-03, `cf651e3f`..`a187a56c`), on the RTX
> 4070 once its driver loaded: R-i-gpu-1 and -2 fixed, neither kill rule
> fired, `KNOWN_RED` empty. **M95d is built and awaits its `just
> ci-verify`.**
> **Q11 and Q12 were decided 2026-12-03 (§4) and are built**
> (`cebcb378`, `21315460`): T95.8's reveal request ships over K95.8c, and
> T95.23 is judged against 1.00 presents per resize plus the lone
> Exposes. R-i-frame-2, R-i-widgets-2 and R-i-platform-2 are `fixed`, and
> no row is `measured` or `split`. **M95 DONE 2026-12-03: `just ci-verify
> 7ad66dff` green** (38 steps, 0 failed, 0 skipped), one record for M95b,
> M95c and M95d, whose closes are its ancestors. The run before, at
> `9e6dc3c7`, failed `thumb` (the device canvas still truncated an image's
> texel index after T95.21 floored the desktop's, `534cc6a4`) and `live`
> (`resize_cost.sh` missing from `just live`'s list, `7ad66dff`).

## 0. Where it stands

- **The review built nothing.** Its probes are under
  `target/review-probes/r4-*` and are not committed. Each task starts by
  porting its finding's probe into the tree and watching it go red.
- **The appendix is the ledger**, held by
  `python3 scripts/check_review_ledger.py m95` in `just static`.
- **What R4 says about M94:** its fixes held, apart from six it reopens or
  narrows (results §1), each a sibling of a fixed site, not a fix undone.
  One is a regression M94/T94.22 introduced (R-i-platform-1).
- **Groups (§3):** M95a defects a user can meet; M95b a way to reveal a node
  inside its scroller, with a kill rule; M95c gates, the agent's locator and
  doc drift, beside M95a; M95d costs and GPU precision, each an optimisation
  with its own kill rule, after M95c's GPU corpus.

## 1. The protocol every task follows

M94's §1, unchanged — red first, one finding per commit, both directions,
no wall-clock dependence, siblings listed, doc currency in the same commit,
the ledger row in the next ledger commit — with two additions R4 and M94d
argue for:

1. **A sibling sweep is part of the task, not of the commit body alone.**
   R4's largest cause (about 14 findings, results §3 theme 1) is a fix
   carried to one mechanism or widget and not its twin. Before a fix lands
   the task names the twin paths or widgets (§2 lists the known ones), shows
   each one red or says why it holds, and fixes the red ones in commits of
   their own, filed as `R-i-close-<n>` when they are not already findings.
2. **A cost is judged against a placement control.** M94d found an inert
   change moving unrelated bench arms by up to 140k instructions (M94 §6).
   Every kill rule on instruction counts compares the fix with the base
   built with an inert change in the same function, not with the bare base.
   (This is also question Q8, since it changes how earlier kill rules read.)
3. **Two placement controls, and the bound is the larger distance** (Q11,
   2026-12-03). K95.8c found one inert control 24,669 instructions from
   another and 147,144 from the base, more than the effect it judged. From
   then on an instruction-count kill rule builds **two** placement
   controls, each an inert change of a different shape in the same
   functions, and takes as its bound the larger of the arms' spread and
   the distance between the two controls; the fix fires the rule when its
   median lies further above the controls than that. A count of the work
   itself (rows, presents, allocations) needs no control.
   `docs/results-costs-m95d.md` works this way (K95.21b).

## 2. The tasks

### M95a — defects a user can meet

**T95.0 — R-i-text-1 (S0): composing over a selection panics.** `compose`
reads the caret before `insert` deletes the selection. Red: select-all over
"hello world", `Preedit("k")`, `Preedit("ka")` panics "range start index 11
out of range for slice of length 1"; and "bc" selected, `Preedit("xyz")`,
`Commit("Q")` gives "axyQdef", not "aQdef". Both editors (`TextInput`,
`TextArea`). Siblings: every path that reads the caret before an edit
replaces a selection. **If Q1 is answered yes, this lands first, alone,
with its own `just ci-verify`, before the rest of M95a.**

**T95.1 — the panic screen: R-i-platform-1, R-i-shell-2.** `seen` swallows
`Occluded` (and `ThemeChanged`), so a window covered when the screen goes
up never presents again — a regression from M94/T94.22. Red: the unit
`while_failed(seen(&Occluded(false)))` is `Pass`, and the live leg on `:73`
(presents stuck at 2 while ticks advance). R-i-shell-2: the screen is laid
out in physical pixels, so its text shrinks by the scale. Siblings: every
window-state event T91.37's pass-through set should carry. **Waits for Q7
(D7 first), so the screen changes once.**

**T95.2 — R-i-frame-1: a passive overlay takes focus.** One passivity rule,
consulted by `pass::settle_overlays`, `Driver::settle_overlay_focus` and
step 13's `opened` test. Red: type 'a', open a passive `Popup` with a
button, type 'c': "a", focus moved; green "ac" under both strategies.

**T95.3 — R-i-shell-1: a faceless agent audit lays out at scale 1.** The
`None` arm uses the session's scale. Red: a Divider's inked rows with and
without the audit, [13] against [12,13] at 1.25 (and at 1.5, 2).

**T95.4 — R-i-critic-1: a field's own navigation keys scroll the page.**
A focused text widget consumes Home, End, PageUp and PageDown whether or
not the caret moved; `TextArea` pages its caret. Red: the critic's probe
(scroll 350 → 0 on a second Home, → 727.2 on End, → 530 on PageDown).
Siblings to show: `NumberInput`, `SearchField`, `Slider` at its minimum,
`RangeSlider`.

**T95.5 — text and value boundaries: R-i-text-2, -3, -4, -5, -7.**
`NumberInput` rewriting 1.234 to 1.23 on Tab-through (-2); `SearchField`'s
clear hit zone (-3); full-width IME digits (-4, **waits for Q6**);
`TextArea`'s caret clipped at a full line's edge, `TextInput`'s M80/T80.5
twin (-5); Markdown image markup inside a link target (-7). One commit each.

**T95.6 — `.lss` values: R-i-style-1, R-i-style-2.** A negative
`font-size` (and `spacing`) refused at lowering, as negative padding is
(T91.44); nested function arguments bounded as `calc()` is.

**T95.7 — R-i-agent-5: the derive panics on `spacing = 1e39`.** It names
the token instead.

### M95b — revealing a node inside its scroller

**T95.8 — design, with its kill rule written first.** One framework
request by which a widget asks its scrolling ancestor to reveal a rect,
used by focus traversal and by row lists. **Kill rule:**
`firmware_interactive` grows at most K4's 550 B on the size profile;
neither `Style` nor `NodeState` grows (any growth printed against D4's
24 KB per 100 nodes); the idle and grid frame arms stay inside their spread
against a placement control (§1). If the request needs a per-node field,
stop and record it; the fallback is a per-widget reveal inside
`CommandList` and `Tree`, as `OptionList` does today.

**T95.9 — reveal's users: R-i-frame-2, R-i-widgets-1, -2, -4.** Tab reveals
and the ring is clipped to its scroller (frame-2: ring `[-4,116,154,184]`
unclipped, scroll 0); `CommandList` scrolls and reveals (widgets-1:
End highlights row 39 at y 1176); `Tree` scrolls and reveals (widgets-2);
a `PickList`/`Combobox` opened by click or Tab shows its current option
(widgets-4).

**T95.10 — re-validated state: R-i-frame-3, -4, -5.** Hover re-tracked when
content scrolls under a still pointer; a drag stops driving a control
disabled mid-gesture; a wheel's scroll-end armed even when its consumer
consumed an earlier event in the frame.

**T95.11 — divider and handle polish: R-i-widgets-5, -6, -7.** `SplitPane`
and `PaneGrid` publish actions, range and name (Slider's M54/T54.4 twin);
`PaneGrid`'s keyboard divider is drawn and published (RangeSlider's
M57/B25 twin); `RangeSlider`'s enlarged focused handle inks inside its box.

### M95c — gates, the agent's locator, doc drift

**T95.12 — R-i-gates-1: K2's base when main is the tip.** **Waits for Q4.**
With a plant where main is HEAD.

**T95.13 — R-i-gates-2: variables that narrow `just ci`.** Each is cleared
with `env -u`, or the run refuses to start, and the record prints them. A
plant.

**T95.14 — wall-clock gates: R-i-gates-3, R-i-embedded-4.** **Waits for
Q5.** `font_heap`'s coverage arm and `const-budget` move to counts or CPU
time, or into a measurement recipe; `docs/results-load-independence.md`
lists them.

**T95.15 — GPU and present legs: R-i-gates-4, -5, -6.** A skip classified
on the positive "no backend" line, each skip naming its gate (-4);
`present-rate`'s interval checked against an independent 4–50 ms range
(-5); `test-crates` requires the GPU and display it runs on (-6).

**T95.16 — the stack: R-i-embedded-1, -2.** **Waits for Q2 and Q3.**
`check_stack.sh` compares its reading with the headline as `check_text.sh`
does; the partial-update lines are judged against a model.

**T95.17 — the GPU parity corpus draws images at fractional rects**, so
R-i-gpu-1 and -2 can be shown red on the RTX leg (lavapipe reads 0/150).
Test work; no finding id unless it turns up a new defect.

**T95.18 — the agent's locator: R-i-agent-1 to -4.** Pointer methods check
`reaches()` or return the node hit (-1: `TestApp::click("#save")` is Ok
while a cover takes it); unknown kinds refused with INVALID_PARAMS (-2); a
quoted text form for `~=` (-3); a session epoch on the journal cursor (-4,
reopening R-h-agent-2's second path).

**T95.19 — doc drift: R-i-style-3, R-i-shell-4, R-i-platform-5,
R-i-embedded-3, -5**, and `atlas.rs`'s texel-centre claim. Each corrected
in its own commit, with a gate where one can be written.

**T95.20 — R-i-platform-3 (plausible): a hot swap does not re-tell the
theme.** Shown on `:73` first, or `not-reproduced`.

### M95d — costs and GPU precision, each with a kill rule

Every task here writes its arm, its bound and its placement control before
it builds (§1). A kill that fires closes the finding `measured` with the
figures and keeps the patch under `target/review-probes/`.

**T95.21 — R-i-gpu-1, -2: image edges and the shadow threshold on the
GPU.** After T95.17. Kill if `gpu-parity`'s per-row and per-column
baselines move on any non-image case, or the GPU-time arm
(`docs/results-gpu.md`) moves past its spread.

**T95.22 — R-i-widgets-3: `Tree` is quadratic.** A linear visibility walk;
the arm counts `is_visible` calls at n = 1000 and 4000 (ratio about 16
today, about 4 wanted). Kill if the walk needs per-row storage. Paint
culling stays decided against (R-g-widgets-3, K85c).

**T95.23 — R-i-platform-2: every resize presents twice.** Kill if any live
leg or Wayland shows a blank or stale frame, or the count does not fall to
1.00 presents per resize.

**T95.24 — R-i-platform-4: an X roundtrip per frame.** Keep the size
`Resized` delivered. Kill if `a_window_opened_at_a_scale_lays_out_at_its_surface`
or D6's scale-2 leg goes red.

**T95.25 — R-i-shell-3: the kept-run store grows without bound.** The gate
is bytes under a fixed multiple of the largest frame's need; kill if the
letters arm's reset count rises.

**T95.26 — R-i-text-6: `Markdown::set_images` allocates.** 0 allocations
per warmed call.

**T95.27 — the image atlas keeps its 64 MiB peak.** Not a finding yet:
shown first, then filed as `R-i-close-<n>` and decided.

### M94's decided leftovers

**T95.28 — R-h-close-35: ship the clip-context fix.** On the owner's word
it overrides its kill rule (+0.33% of a `grid` frame). Apply the kept patch
(`target/review-probes/m94d-retain/fix-r-h-close-35.patch`) to HEAD, show
its tests red without the fix and green with it, re-measure the cost
against a placement control (Q8) and record the figure, and move M94's
ledger row from `measured` to `fixed`.

**T95.29 — R-h-embedded-1: the RAM budget judged on a 100-node tree.** A
fixture tree of 100 nodes (real widgets, structs included, per D3) asserts
`UI + NODES × PER_NODE_RAM` against 24 KB, the figure printed beside the
bound; both directions shown. M94's ledger row moves from `measured` to
`fixed`.

## 3. Order and closes

| Group | Tasks | Depends on | Closes on |
|---|---|---|---|
| M95a | T95.0–T95.7, T95.28, T95.29 | T95.0 lands alone first (Q1) | `just ci-verify` |
| M95b | T95.8–T95.11 | M95a's T95.4 | `just ci-verify` |
| M95c | T95.12–T95.20 | Q2–Q5; may run beside M95a | `just ci-verify` |
| M95d | T95.21–T95.27 | M95c's T95.17 (for T95.21) | `just ci-verify` |

As in M94, `just dev-shape` and the GPU recipes run locally before a full
`just ci` whenever a signature changed in a crate the agent feature
reaches; a headline a group moves is re-recorded with per-commit
attribution, or the bytes are recovered.

## 4. Questions for the owner — all DECIDED (2026-12-02 and 2026-12-03) as recommended

Asked 2026-12-02, each with a recommended answer; the owner answered "all
as recommended" the same day, so each row's recommendation is the decision.

| | Question | Recommended |
|---|---|---|
| Q1 | Land R-i-text-1's fix at once, alone, ahead of the rest of M95a, as M91's S1s were? | Yes |
| Q2 | What does `assert_stack_budget!` promise, when the device's update path uses about 1.7× its model? | Narrow it to "a cold frame" in rustdoc and README, and add a second, partial-path model `check_stack.sh` judges; do not scale the existing model silently |
| Q3 | The cold frame sits at 0 B margin: recover the bytes or re-budget? | Correct the headline now (1,328 B); recover bytes only when a commit needs the room (M85's precedent) |
| Q4 | Which base does K2 compare against when the commit under test is main's tip? | The milestone's base SHA from its queue entry; refuse when there is none, never fall back to HEAD^ |
| Q5 | May the two wall-clock gates stay in `just ci`? | No: `font_heap` keeps its counts and drops its time asserts; `const-budget` moves to CPU time or an instruction count, or into a measurement recipe |
| Q6 | Is `NumberInput` refusing full-width digits a defect? | Yes: normalise U+FF10–FF19, U+FF0E, U+FF0D and U+2212 |
| Q7 | Decide D7 (the panic screen's R on any layout, built at `b39d04b3`) before T95.1? | Yes, so the screen changes once |
| Q8 | Judge every instruction-count kill rule against a placement control (§1)? | Yes, from M95 on; earlier readings stand as recorded |
| Q9 | R-i-gates-6's zero-test half: count zero-test binaries per crate alone, against an allow list with reasons, both ways? | Yes (asked and DECIDED 2026-12-03, as recommended); built in M95c |
| Q10 | Measure the partial-update stack model at a deeper tree, so its per-level slope is checked rather than assumed, and refit it if they disagree? | Yes (asked and DECIDED 2026-12-03, as recommended); built in M95c, no finding unless the model under-estimates |
| Q11 | K95.8c fired by +103,179 instructions (+0.0005%) on a frame arm that sends no key, and a second inert control moved that arm by 147,144: ship the reveal request? | **DECIDED 2026-12-03, as recommended**: the request ships; `CommandList` and `Tree` keep their per-widget scroll; instruction-count kill rules take two placement controls and the larger of the spread and the controls' distance as their bound (§1, rule 3). Built at `cebcb378` (`docs/reveal-decision.md` §7) |
| Q12 | T95.23's residue is Xephyr's Expose arriving after the resize, which winit 0.30 cannot tell from a real one: what is its bound? | **DECIDED 2026-12-03, as recommended**: 1.00 presents per resize plus the Exposes that arrive alone, counted from the proxy's event stream, one present allowed for each. Built at `21315460` (`docs/results-costs-m95d.md` T95.23) |

**Decided with them, from M94** (`docs/plan-review-fixes-282f4ac4.md`): D6 (an
application-held sender survives a cancel, `d4acbae3`); D7; R-h-close-35
(ship the clip-context fix at +0.33% of a `grid` frame — recommended yes);
R-h-embedded-1 (judge the RAM budget on a 100-node tree — recommended), built here as T95.28 and T95.29 below;
R-h-close-48 (close refused libraries, against §2.5's "never unload" —
recommended keep); a subscription refused at the cap is not retried
(recommended keep); and the four smaller ones (paste into a `Combobox`,
`:selected` beside a `List`, the undeclared paddings and border, a `Veil`
honouring its styled size — each recommended as built). R-g-close-55
(Android relaunch) and R-h-platform-2 (no Mac) are unchanged.

## 5. What this plan does not do

- **No new feature milestone before M95a**, and no whole-repository review
  next: three rounds (M91, M94, R4) keep finding siblings of fixed items,
  which §1's sibling sweep inside each task addresses more cheaply. A
  targeted read of the critic's gaps (results §5) is the next review step.
- **R-i-gpu-1 and -2 are not fixed before T95.17's corpus can see them.**
- **No paint culling for `Tree`.**
- **The stack model and the cold-frame bound do not move before Q2 and Q3.**

## 6. What building found

- **T95.0: the composites were red too, and one differently.** The
  finding's showing named the two editors. `NumberInput` (which forwards
  `compose`), `SearchField` and `Combobox` (whose `TextInput` is the
  focused node) reach the same line: the last two panicked at 11..1 like
  the editors, and `NumberInput` over "12.50" at 5..1. One fix in each
  editor turned all five green, and `tests/compose_over_selection.rs`
  holds every one, beside three siblings that held at HEAD (a commit
  with nothing composing, a paste, a leftward selection) so a fix that
  broke them would be seen.

- **T95.1: the theme is the application's, not the window's.** The
  finding named `Occluded` and `ThemeChanged` together, but they need
  different answers. Occlusion is the window's state and passes, as
  modifiers and scale do (T91.37). A theme change is posted to the
  session, which refuses every post while failed, so passing it through
  would still lose it: it got a decision of its own, `WhileFailed::Hold`,
  and is posted when the retry's first frame runs, so R and `app.retry`
  both carry it. The live leg is a recorded run on Xephyr (presents 1 ->
  1 while ticks ran 17 -> 34; after, presents 11 -> 28), not a gate:
  `just panic-drive` runs on the desktop's monitor, where a compositor
  reports no occlusion. Seen and not fixed: `app.retry` does not re-post
  the modifiers the window held, which R does.
- **T95.1 (R-i-shell-2): the reload error bar was already right.** The
  other surface a window draws outside the tree (`hot::Barred`) scales
  its 14 px text and 10 px pad by the session's scale; only the panic
  screen did not.
- **T95.2: `dismissal_consumes_press` was never a passivity test.** A
  `Veil` answers false too, for its own reason, so `settle_overlays`
  never focused into a modal and the driver's mechanism did. The rule is
  `overlay_takes_focus`: consumes its dismissal, or is modal. With it,
  `settle_overlays` now also focuses into a `Veil`, to the same node the
  driver picked; 2344 of 2344 workspace tests stayed green.
- **T95.4: the critic's probe could not have shown the paging.** Under
  the block stand-in a `TextArea` has no clusters, and its Up and Down
  move nothing (caret 0 -> 0); a paging test there passes or fails for
  the wrong reason. The gate runs under the pinned face and asserts that
  Down moves one line first. The dead Up and Down under the stand-in is
  reported, not fixed here.
- **T95.4's sweep found three more**, each the same "handled = changed"
  shape in a control's own keys: `NumberInput`'s page keys at its bound
  (R-i-close-1), `Slider` at an end (R-i-close-2, which the critic had
  inferred and not run), `RangeSlider` at an end (R-i-close-3). One case
  held at HEAD and shows why setup matters: a `RangeSlider`'s PageUp with
  the low handle active moves that handle, so the gate activates the high
  handle first.

- **T95.5 (R-i-text-2): the field keeps its value, not its text.** Of the
  finding's two fixes (keep the value, or round it to the text) the first
  was taken: `typed` reads the stored value while the text is the one
  `set_value` wrote, so Enter, a blur and a step from an untouched field
  all keep 1.234. A user who retypes exactly the shown "1.23" over it
  keeps 1.234 too; that is the one case the two fixes differ on.
- **T95.5 (R-i-text-7): the image scanner had a twin.** A link inside an
  image's name stalled the link cursor the same way, and `link_target`
  answers by the same scanner, so both now take one walk.
- **T95.5's extra items were all red**, and each is filed: a refused
  bounded edit deleted the selection (R-i-close-4; the fix is a required
  `TextBuffer::room`, an API break, +84 B on `firmware_interactive`), a
  `TextArea`'s Up and Down were dead under the block stand-in
  (R-i-close-5), and `app.retry` left modifiers stale (R-i-close-6),
  shown headlessly on a `Local` session driven as the window drives one,
  with no window opened. Seen and not filed: under the stand-in a
  `TextArea` has no cluster to place its caret by either, so the caret
  is painted at the box's origin on any line.
- **T95.6 (R-i-style-1): the stand-in hid the layout half.** The block
  measurer lays a negative font size out as nothing, so the end-to-end
  showing runs under the pinned face, where the shell's measurer answered
  about 1.8e19 px. `border-radius`, the last `Takes::Px` user, holds: a
  radius at or below 0 draws square corners, which is what it says.
- **T95.28: the patch applied unchanged, its test did not.** T94.24 had
  since committed `retain_property.rs` with clips off (R-h-close-36), so
  the clip cases were merged into it, and a sweep of glass under moving
  clips was added (8 and 91 of 2,000 sessions red before, 0 after). The
  placement control moved `retain` by -0.33% on its own, so the fix reads
  +2.44% against it where it read +2.10% against the bare base; `grid`
  +0.32% either way. `firmware_partial` +380 B, partial-update stack
  +24 B. `just dev-shape` then found the shader bracket's context folding
  its uniforms, so a uniform change damaged the unchanged fallback
  (2.33x the bracket's rect in `shader_cmd.rs`): fixed in `d485dd72`,
  the context is the bracket's rect alone.
- **T95.29: the 100-node tree fits, with 584 B to spare.** A form of nine
  rows of ten alloc-free controls, one `TextInput<InlineText<64>>` among
  them, is 23,992 B on the target: 3,992 B of structs and 20,000 of state
  and style. The `const` assert is the gate and cannot print, so `fwq`
  prints the figure and `just stack` judges it too, against the row's own
  24,576.

- **T95.12: the base is a marker, not inferred.** Q4 names the queue
  entry, so M95's entry in AGENT.md carries `**Base: `7536906f`**` (the
  review's commit) and `check_default_crates.sh` reads the nearest such
  marker HEAD descends from; a milestone without one is compared with an
  older base, never a newer one, and none at all refuses. The previous
  close's cited SHA was the alternative: it needs no marker, but it is
  inferred from prose that cites SHAs for other reasons. With no `main`
  at all (the selftest copy) the base is HEAD, printed.
- **T95.13: cleared, not refused.** The run is then the full gate set
  whatever the shell held, and the record's `cleared_env` says what that
  was. The inventory is mechanical: `check_ci_env.sh` finds 138 knobs
  (variables read with a default) in 1,039 files, so a new knob is
  cleared, kept with a reason, or red. It also clears RUSTFLAGS,
  RUSTUP_TOOLCHAIN and CARGO_PROFILE_*, which change what every build
  is, not only which legs run.
- **T95.14: a decimal comma read every build as 0 ms.** The first CPU-time
  recipe printed "0 ms of CPU": mawk parses `0.49` as 0 under the
  reference machine's nb_NO numeric locale, so the recipe sets `LC_ALL=C`
  (M16/T16.3's locale shape, in a new place). Under sixteen busy loops
  pinned to two cores the old recipe read "stopped at 6033 ms" and the
  new one 950 ms of CPU, against 600 quiet.
- **T95.15 (R-i-gates-4): the skip record now names each gate.** A
  genuine no-adapter run (Vulkan's ICD files and EGL's vendor files at
  nothing) records "live/shader-drive: ... no usable GPU adapter —
  falling back to the software canvas"; before it the line was "live: 1
  live gate(s)".
- **T95.15 (R-i-gates-6): one half did not reproduce, one is not in
  scope.** agent_transport has `required-features = ["agent"]`, so
  `test-crates` never builds it alone: no crate-alone test reads
  FULGURITE_REQUIRE_DISPLAY, and setting it would record a skip under
  FULGURITE_ALLOW_SKIP that skipped nothing. The font requirement is the
  sibling that was red: with /usr/share/fonts hidden, `fulgurite-widgets`'
  `append_matches_full_parse` passed. **Open, for the owner:** counting
  zero-test binaries per crate alone. `check_test_counts.sh -p
  fulgurite-shell` lists 25 of 191 binaries empty alone, each by a
  `#![cfg(feature)]` the default build leaves off; gating that needs an
  allow list of its own, which T95.15 did not scope.
- **T95.16: the partial model is fitted at one depth.** Only the
  device tree (depth 3) runs a partial update, so
  PARTIAL_STACK_EXTRA_BYTES (1,096 B; T95.19 refitted the model's form) is an intercept over the cold
  model with the cold slope assumed. The timer session (1,488 B, another
  tree's whole session) and the band walk (1,288 B) stay judged by the
  budget alone.

- **T95.17: one of the three probes is red on lavapipe too.** The plan
  expected the corpus to read 0 there and to need the RTX leg. The s39
  case (an image's edge column in its side slot) and the shadow do read 0
  on llvmpipe, as the review found; the ramp at x 10.5005 reads 8 px,
  worst 111, on llvmpipe as on the review's probe. So `KNOWN_RED` lists
  the ramp for every adapter and the other two for discrete ones, a
  listed case that reads 0 fails as stale, and `just gpu` is green on
  llvmpipe. **The RTX leg is owed**: the NVIDIA kernel module (580.178)
  and userspace (580.196) disagreed all session ("Driver/library version
  mismatch"), so Vulkan listed llvmpipe alone; until a reboot loads the
  matching module, the two discrete entries rest on the review's figures.
- **T95.18: reporting, not refusing, and a session on the wire.** A click
  by selector answers `hit` (taken before the press, overlays first,
  through the new `AgentHost::hit_at`) and `reached`; `TestApp::click`
  fails on `reached: false`. A refusal on the wire, as `input.fill` does,
  was not taken: a drive that presses a covered control on purpose would
  have had to switch to coordinates, and no live leg could be run to see
  which do. A kind is "unknown" when no node of the tree carries it,
  since nothing lists every kind a crate could define. The cursor's
  session is a separate field rather than a change to `frame`, so the
  scripts that read `frame` and `since` are unchanged; a client that
  sends no `session` keeps M94's partial protection. The agent protocol
  has no version constant to move.
- **T95.18's sweep left two siblings recorded, not fixed:** `ui.explain`
  hit-tests from the tree alone, without the host's overlays (closed by
  M96/T96.16 with `ui.probe`, R-j-agent-1: both ask `AgentHost::hit_at`
  now, and `tests/agent_overlay_hit.rs` holds every other hit test in the
  agent to that); and a press
  outside an open popup that dismisses it is consumed while `hit` names
  the control under the point (`reached` true).
- **T95.19: the doc-drift sweep found its own findings.** R-i-shell-4's
  shape (one item's rustdoc attached to its neighbour) was found three
  more times by reading 108 heuristic matches in full (R-i-close-7).
  `TextArea`'s stand-in caret (the coordinator's item 1) had a twin in
  `TextInput` (R-i-close-10), which a firmware links: its first fix cost
  +364 B of `.text`, counting characters with `chars()`, and the second
  +56 B, counting the bytes that start one.
- **T95.19 (Q10): the measured slope is a third of the assumed one, and
  the fixture moves under its own code.** The partial path at depths 3-6
  reads about 95 B a level, not 272, so the model has a slope of its own
  (104 B) and an intercept keeping depth 3 at 2,424 B. Put inside `fwq`,
  the sweep moved `fwq`'s own cold frame 1,328 -> 1,336 B (over its
  model) and its partial updates by 264 B, with nothing they measure
  changed: fat LTO and one codegen unit re-decide inlining for the whole
  binary. It runs as `fwq_deep`, sharing the harness (`src/qemu.rs`).
  The same effect is a 216 B spread between `Partial::update` (2,384 B)
  and its generic copy (2,168 B) on one tree, larger than the model's
  40 B headroom; recorded in `docs/results-embedded.md`.
- **T95.19, the locale sweep (the coordinator's item 5) found nothing
  red.** mawk converts a `-v` value without the locale (`-v s=25.4`,
  `s + 0 > 25` is true under nb_NO) and converts a field with it (`$1`
  "0.49" reads 0), and every awk outside `LC_ALL=C` that reads a field
  as a number reads an integer: test counts, section sizes, symbol
  sizes. `const-budget` (T95.14) was the one decimal field, and is under
  `LC_ALL=C`. No finding was filed and no gate added.
- **T95.19 (R-i-embedded-3): the matched first frame is 2,384 B**, the
  partial path's caret figure exactly; LVGL's 4,000 B is 1.68x it, not
  the 3.1x the paragraph showed against the cold frame.
- **T95.20: not reproduced, and not reproducible here.** :73 is Xephyr,
  X11, where winit 0.30.13's `Window::theme` returns `None`
  (`platform_impl/linux/x11/window.rs:1905`), and on Wayland it is the
  client-side frame's own theme, not the desktop's, so no window on this
  machine is ever told a theme to lose. The held-modifiers half is
  platform-independent and was not driven live: it needs a hot window
  held with Ctrl across a source edit, which was not built in this batch.
- **Q9: 34 binaries are empty alone**, each by one `#![cfg]`: `fonts` 26
  (and `fonts` with `shaping` 1) in the shell, `observe` 2 and `a11y` 2 in
  the widgets, `a11y` 1 in the window crate, `reload` 1 in the core,
  `shader` 1 in the GPU crate.
- **Disk.** The partition reached 0 B free during this batch (the
  workspace build failed "No space left on device"); clearing
  `target/debug/incremental` and the review probes' targets left about
  13 GB, below the 30 GB the brief names, with `target/ci` at 306 GB and
  `target/selftest` at 40 GB untouched.

- **T95.8: the kill rule fired on placement it cannot resolve.** The
  request was built (`974527a0`) and held K95.8a (`firmware_interactive`
  +354 B of 550), K95.8b (`Style` 108 B, `NodeState` 96 B) and K95.8d (no
  per-node field). On the frame arm the fix read 103,179 instructions
  above the placement control's maximum (+0.0005%), with eight runs a
  side resolving about 2k; the arm sends no key, so no reveal ran, and a
  second inert control sat 24,669 from the first and 147,144 from the
  base. The rule fired as written and the fallback was taken (reverted
  at `3787f263`); `docs/reveal-decision.md` §6 has the table. **For the
  owner:** whether a kill rule on instruction counts can be judged
  against one placement control when inert changes alone move the arm by
  more than the fix does (Q8's form, §1). R-i-frame-2 and the ScrollView
  half of R-i-widgets-2 wait on it. **Decided (Q11) and built at
  `cebcb378`:** the patch re-applied with one conflict (`Consumed`'s
  rustdoc, where T95.10 had landed the same push count), and `Tree`
  answers `reveal_rect` with its selected row, so a tree with no height
  of its own in a `ScrollView` is revealed by the page (row 19 at 124..150
  in a 0..150 page, where it sat at 502..528 unscrolled).
  `firmware_interactive` +404 B (550), `Style` and `NodeState` unchanged.
  Under §1's new rule K95.8c would still have fired (bound 24,669, the
  fix 103,179 over): the request ships on the owner's word.
- **T95.8's build found the firmware paints the focus ring**: the device
  fixture calls `driver::paint_focus_ring`, so a change to it is a
  firmware change.
- **T95.8: a reveal from the last layout must net out a scroll made
  since.** The first build's injection "reveal on any consumer" stayed
  green: PageUp scrolled the page and the reveal, in the same event,
  judged the focused button where the last layout had put it, in view.
  `ScrollView` kept the offset it last placed at to correct for it; kept
  in the patch.
- **T95.9 (R-i-widgets-4): a chooser opening has no box to reveal in.**
  `set_highlight` reveals against the last layout, and a list opened by
  focus has not been laid out open, so the highlight alone scrolled
  nothing (the injection read "highlight Some(35), the top row chose
  Some(0)"); `OptionList` keeps the reveal owed until its next layout.
  `keyboard_rows.rs`'s picklist case walked from no row and now walks
  from the choice.
- **T95.10 (R-i-frame-3): an unconditional re-hover broke the menu bar.**
  Re-asking `Hover` after every consumed key moved an open `MenuBar`
  back to the title under a pointer that never moved (`menu_bar.rs`);
  the move is made only when the node or row under the pointer changed.
- **T95.11 (R-i-widgets-5): the role table's `SetValue(0.5)` is the
  dividers' default.** `every_published_action_is_handled` sends 0.5,
  "a value no row starts at", and both dividers start at 0.5; the
  catalogue now sets them at 0.4. The new file's other-direction test
  was vacuous at the parent (its setup accepted a `SetValue` that did
  nothing) and asserts the setup now.

- **T95.22: the walk needed no storage.** A closed row hides the run of
  deeper rows after it, so a forward walk that steps over that run sees
  each row once (`Tree::shown`); the six whole-tree walks moved onto it,
  M95b's `reveal` among them. The count arm needs no placement control,
  which is why every M95d arm is a count (K95.8c's lesson, §6 above).
- **T95.23: the kill rule fired on the platform's own redraw.** Dropping
  the synchronous draw halves the extra presents, but every resize on
  Xephyr brings an Expose, and one that reaches the window in a read of
  its own is a platform redraw, which M53's rule presents; winit 0.30
  gives the window no serial to tell a stale Expose from a real one. The
  proxy between the window and the display changes how often the two are
  split (1.00-1.25 through it, 1.40-1.55 direct), so `just resize-cost`
  runs a direct leg as well. **For the owner:** whether the bound should
  be "1.00 plus the Exposes that arrive alone"; the patch is kept.
  **Decided (Q12) and built at `21315460`:** the proxy counts the Exposes
  the server sent a window in a read with no ConfigureNotify for it, and
  the patch passes (1.00 against 1.30, 1.20 against 1.55) where its
  revert (2.00 against 1.25 and 1.35) and a draw-then-request injection
  (2.00 against 1.60) fail. The direct leg cannot count lone Exposes, so
  it prints its count (1.50) and is not judged. The panic screen's
  synchronous `Resized` draw is unchanged, recorded as outside Q12.
- **T95.24's sweep found its own regression (R-i-close-17).** The kept
  size was set in the `Resized` arm that the panic screen's branch
  returns before, so a window resized under M36's screen drew at its old
  size through the retry. Found by reading T95.23's sibling (that branch
  also draws a resize synchronously), shown red on `:73` with
  `panic-app`, and green at the commit before T95.24.
- **T95.24 is gated on the X protocol, not on our own call.** A counter
  of `inner_size` calls would go to zero by construction; `just
  resize-cost` puts a pass-through proxy between the window and the
  display and counts GetGeometry requests (and the server's events), so
  the count is the server's. No xtrace or xscope on this machine.
- **T95.25's floor in bytes was set twice.** At twice `FLOOR` placements
  (the capacity first use reserves) the letters arm's resets fell 18 ->
  10 and its peak rose to 65,626 B; at `FLOOR` they fell to 16 and the
  peak is 41,058 B, near the old store's.
- **T95.26's sweep: a third copy.** `RichTextEditor` kept the text it
  last parsed in a field of its own, re-copied per edit (R-i-close-16);
  the preview's own source was the copy it needed.
- **T95.27 went red and was decided for the shrink**, not `measured`: 64
  MiB held for a renderer's life after one image is the largest resource
  cost in the group, and a count of quiet draws needs no per-image
  storage. Its trade under partial damage (a large image off the damage
  counts as quiet, and re-grows when drawn) is written in the results doc
  before building. The glyph and path atlases (R8) never shrink either,
  and were not shown to keep a transient peak.
- **T95.21: the RTX leg, and one finding's red was another's.** With
  the driver loaded (580.196.07), the corpus read the review's figures on
  the RTX 4070: the second-slot image 21 px, the ramp 128 px, the shadow
  14 px. Taking the position from `@builtin(position)` cleared the shadow
  and the second-slot case at once, so R-i-gpu-1's own probe was green
  before R-i-gpu-1's fix; the ramp's remaining 8 px, on both adapters,
  were column 26, inside the rect and excluded by the snapped quad, which
  is R-i-gpu-1's edge column by another route. Its fix is a skirt and a
  texel read by index; the corpus gained a quarter-size image whose index
  reaches -2, past the gutter, because the second-slot and ramp cases
  stay green with the discard deleted (one texel past an image is the
  transparent gutter). The canvas changed too: it truncated the index, so
  a pixel left of an image drew texel 0. K95.21b is the first kill rule in
  this plan judged on GPU timestamps; the two inert controls landed within
  a run of the base, unlike K95.8c's CPU placement controls. T95.17's
  discrete entries read on the RTX as the review did; T95.27's three
  atlas tests pass on the RTX (4096^2 -> 1024^2, 1 shrink; 300 frames of
  the large image keep 4096^2 with 0 shrinks; the re-grown atlas matches
  the canvas at all four probes).
- **Seen and not filed:** `cargo test -p fulgurite-shell --all-features`
  fails ten tests (`alloc_gate.rs` among them); the first four by name
  fail the same way at T95.25's parent, so none is these commits'. No
  recipe builds that feature set.

## Appendix — every finding, its task and its status

<!-- ledger:start -->
| finding | severity | task | status | note |
|---|---|---|---|---|
| R-i-frame-1 | S2 | T95.2 | fixed | `b0cbbc41` |
| R-i-frame-2 | S2 | T95.9 | fixed | `cebcb378`; Q11: shipped over K95.8c (+103,179 instructions on an arm that sends no key, placement alone 25k-172k, `docs/reveal-decision.md` §6-§7); built at `974527a0`, reverted at `3787f263`, re-applied |
| R-i-frame-3 | S3 | T95.10 | fixed | `0347e054`; its sweep filed R-i-close-14 |
| R-i-frame-4 | S3 | T95.10 | fixed | `23dc3071` |
| R-i-frame-5 | S3 | T95.10 | fixed | `712be8f2`; its sweep filed R-i-close-15 |
| R-i-style-1 | S3 | T95.6 | fixed | `7f3e92ac`; refused at lowering and repaired in the core |
| R-i-style-2 | S3 | T95.6 | fixed | `9e167862` |
| R-i-style-3 | S4 | T95.19 | fixed | `49b3b5d1`; the gate is M26's `island_seeds.rs` |
| R-i-text-1 | S0 | T95.0 | fixed | Q1; `056bc2a3` |
| R-i-text-2 | S3 | T95.5 | fixed | `e4c5315b` |
| R-i-text-3 | S3 | T95.5 | fixed | `793b98f4` |
| R-i-text-4 | S3 | T95.5 | fixed | Q6; `8d932296` |
| R-i-text-5 | S3 | T95.5 | fixed | `6ef42f97` |
| R-i-text-6 | S3 | T95.26 | fixed | `6825237d`; 1.00 -> 0 allocations a warmed call, `set_theme` with it; its sweep filed R-i-close-16 |
| R-i-text-7 | S4 | T95.5 | fixed | `ce6eb35e`; its link twin fixed with it |
| R-i-widgets-1 | S2 | T95.9 | fixed | `6543f5bd`; per widget, T95.8's fallback |
| R-i-widgets-2 | S3 | T95.9 | fixed | `6383a437`, a Tree with a height of its own scrolls and reveals; `cebcb378`, a Tree inside a ScrollView is revealed by it (Q11) |
| R-i-widgets-3 | S3 | T95.22 | fixed | `c3fad564`; walk steps 16.01x -> 4.11x for 4x the rows (`docs/results-costs-m95d.md`); M95b's `Tree::reveal` on the walk too |
| R-i-widgets-4 | S3 | T95.9 | fixed | `aaa83644`; its sweep filed R-i-close-13 |
| R-i-widgets-5 | S3 | T95.11 | fixed | `3b1d53f7` |
| R-i-widgets-6 | S3 | T95.11 | fixed | `f1d6541c` |
| R-i-widgets-7 | S4 | T95.11 | fixed | `dc01926a` |
| R-i-shell-1 | S2 | T95.3 | fixed | `97cad8e6` |
| R-i-shell-2 | S3 | T95.1 | fixed | Q7; `9f009229` |
| R-i-shell-3 | S3 | T95.25 | fixed | `1089c70e`; the spaces arm 670,000 -> 41,128 B; letters' resets 18 -> 16 (the probe's 106 -> 89), so the kill rule did not fire |
| R-i-shell-4 | S4 | T95.19 | fixed | `ea886e48`; its sweep filed R-i-close-7 |
| R-i-platform-1 | S2 | T95.1 | fixed | Q7; regression from T94.22; `d7a04727` |
| R-i-platform-2 | S3 | T95.23 | fixed | `21315460`; Q12: judged against 1.00 presents per resize plus the lone Exposes; 1.00 and 1.20 against 1.30 and 1.55 through the proxy (the revert 2.00 against 1.25 and 1.35), the direct leg printed, 1.50 (`docs/results-costs-m95d.md` T95.23); Wayland not tested |
| R-i-platform-3 | S3 | T95.20 | fixed | fixed by M99/T99.16, `cccb6230` (`docs/plan-review-fixes-a78486f0.md`'s row): a swap's adopt tells a session its window as an open does, theme and held modifiers included, both shown red headlessly first. Before: reopened 2026-12-08 by R8 (`docs/results-review-a78486f0.md` §5): shown headlessly, the page reads (255,255,255), then (15,18,26) after a dark theme event, then (255,255,255) after a swap; it was not reproduced only because :73 is X11, where winit 0.30.13 reports no theme (`x11/window.rs:1905`); the held-modifiers half is still unshown; its fix is R8's plan's |
| R-i-platform-4 | S4 | T95.24 | fixed | `4c132792`; GetGeometry 1.00 -> 0.00 a frame at scale 1 and 2 (`just resize-cost`); its regression R-i-close-17 fixed with it |
| R-i-platform-5 | S4 | T95.19 | fixed | `34c35e6f`; `check_default_features_doc.sh` |
| R-i-gpu-1 | S3 | T95.21 | fixed | `a187a56c`; RTX 4070 21 px (second slot) and the ramp's column 26, 8 px on both adapters after `c548d80a`, -> 0; a skirt, the texel by index, the canvas's index floored; K95.21a/b held (`docs/results-costs-m95d.md`) |
| R-i-gpu-2 | S3 | T95.21 | fixed | `c548d80a`; `p` from `@builtin(position)`: RTX 4070 shadow 14 -> 0 px, the ramp 128 -> 8 px (the rest R-i-gpu-1's); K95.21a/b held (`docs/results-costs-m95d.md`) |
| R-i-agent-1 | S3 | T95.18 | fixed | `9ce7bcd9`; `hit` and `reached` on every pointer reply |
| R-i-agent-2 | S3 | T95.18 | fixed | `c5745bd2` |
| R-i-agent-3 | S3 | T95.18 | fixed | `aeba2ef3`; `~="a b"` |
| R-i-agent-4 | S3 | T95.18 | fixed | `7a1db615`; reopens R-h-agent-2 in part; a `session` on every reply naming a frame |
| R-i-agent-5 | S4 | T95.7 | fixed | `6bd12c3c` |
| R-i-gates-1 | S3 | T95.12 | fixed | Q4; `0f5b1717`; M95's base `7536906f` is a `**Base:**` marker in its queue entry |
| R-i-gates-2 | S3 | T95.13 | fixed | `d49585ac`; cleared, not refused, and recorded |
| R-i-gates-3 | S3 | T95.14 | fixed | Q5; `5f67c9b3` |
| R-i-gates-4 | S3 | T95.15 | fixed | `c9e6fb84`; shown on `:73` with a boot panic; gpu-parity and tasks-drive fixed with it |
| R-i-gates-5 | S3 | T95.15 | fixed | `b72312fd` |
| R-i-gates-6 | S4 | T95.15 | fixed | the GPU and font requirements `c628d6a4`; zero-test binaries alone `f08ebffd` (Q9); the display half not-reproduced, agent_transport is not built alone |
| R-i-embedded-1 | S3 | T95.16 | fixed | Q3; `5b87eaf9` |
| R-i-embedded-2 | S3 | T95.16 | fixed | Q2; `8773e825` |
| R-i-embedded-3 | S4 | T95.19 | fixed | `b38bc741`; §9 regenerated `ff5dbd4b` |
| R-i-embedded-4 | S3 | T95.14 | fixed | Q5; `c2d18bbd`; CPU time |
| R-i-embedded-5 | S4 | T95.19 | fixed | `fd3a44ee` |
| R-i-critic-1 | S2 | T95.4 | fixed | not seen by a skeptic; `4180addb` |
| R-i-close-1 | S3 | T95.4 | fixed | `f1e21512`; R-i-critic-1's sibling |
| R-i-close-2 | S3 | T95.4 | fixed | `026c85b1`; R-i-critic-1's sibling |
| R-i-close-3 | S3 | T95.4 | fixed | `8e0466ca`; R-i-critic-1's sibling |
| R-i-close-4 | S3 | T95.5 | fixed | `febc6050`; found building T95.5 |
| R-i-close-5 | S3 | T95.5 | fixed | `01b51c24`; seen building T95.4 (§6) |
| R-i-close-6 | S3 | T95.5 | fixed | `e1af98e1`; seen building T95.1 (§6) |
| R-i-close-7 | S4 | T95.19 | fixed | `dc7e7395`, `6de7544b`; R-i-shell-4's sibling, found by its sweep |
| R-i-close-8 | S4 | T95.19 | fixed | `93afaead`; the coordinator's extra item 6 |
| R-i-close-9 | S3 | T95.19 | fixed | `01a5e1a8`; the coordinator's extra item 1; seen building T95.4 |
| R-i-close-10 | S3 | T95.19 | fixed | `9f951676`; R-i-close-9's sibling; +56 B on the field firmwares |
| R-i-close-11 | S3 | T95.19 | fixed | `877f19f2`; the coordinator's extra item 2 |
| R-i-close-12 | S3 | T95.19 | fixed | `7675d970`; the coordinator's extra item 3; R-i-style-1's sibling |
| R-i-close-13 | S3 | T95.9 | fixed | `5ec6f7e8`; R-i-widgets-4's sibling, found by its sweep |
| R-i-close-14 | S3 | T95.10 | fixed | `1856c7c3`; R-i-frame-3's sibling, found by its sweep |
| R-i-close-15 | S4 | T95.10 | fixed | `97c641c2`; R-i-frame-5's sibling, found by its sweep |
| R-i-close-16 | S4 | T95.26 | fixed | `48f22f30`; R-i-text-6's sibling, found by its sweep |
| R-i-close-17 | S3 | T95.24 | fixed | `3bb917a7`; a regression from T95.24 (`4c132792`), found by T95.23's sweep; `just resize-cost`'s `panic` leg |
| R-i-close-18 | S3 | T95.27 | fixed | `496195dc`; shown red first, then decided for a shrink after 120 quiet draws: 4096^2 -> 1024^2; green on the RTX 4070 with T95.21 |
<!-- ledger:end -->
