# M95 — fixing the review at `7536906f`

> **Written 2026-12-02, on the owner's word** ("then run a new full review
> after M94d … and then plan the next milestone from it"). The review is
> `docs/results-review-7536906f.md` ("R4"): 50 findings, 1 S0 (an S1 on
> M91's scale), 6 S2, 33 S3, 10 S4. This plan fixes all of them in four
> groups, each closing on its own `just ci-verify`. **Its §4 questions were
> answered 2026-12-02, all as recommended.** **T95.0 is built**
> (`056bc2a3`, alone, per Q1) and **landed on `just ci-verify deadec0e`
> green** (38 steps, 0 failed, 0 skipped), 2026-12-02.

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

## 4. Questions for the owner — all DECIDED 2026-12-02 as recommended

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

## Appendix — every finding, its task and its status

<!-- ledger:start -->
| finding | severity | task | status | note |
|---|---|---|---|---|
| R-i-frame-1 | S2 | T95.2 | open | |
| R-i-frame-2 | S2 | T95.9 | open | |
| R-i-frame-3 | S3 | T95.10 | open | |
| R-i-frame-4 | S3 | T95.10 | open | |
| R-i-frame-5 | S3 | T95.10 | open | |
| R-i-style-1 | S3 | T95.6 | open | |
| R-i-style-2 | S3 | T95.6 | open | |
| R-i-style-3 | S4 | T95.19 | open | |
| R-i-text-1 | S0 | T95.0 | fixed | Q1; `056bc2a3` |
| R-i-text-2 | S3 | T95.5 | open | |
| R-i-text-3 | S3 | T95.5 | open | |
| R-i-text-4 | S3 | T95.5 | open | Q6 |
| R-i-text-5 | S3 | T95.5 | open | |
| R-i-text-6 | S3 | T95.26 | open | kill rule |
| R-i-text-7 | S4 | T95.5 | open | |
| R-i-widgets-1 | S2 | T95.9 | open | |
| R-i-widgets-2 | S3 | T95.9 | open | |
| R-i-widgets-3 | S3 | T95.22 | open | kill rule |
| R-i-widgets-4 | S3 | T95.9 | open | |
| R-i-widgets-5 | S3 | T95.11 | open | |
| R-i-widgets-6 | S3 | T95.11 | open | |
| R-i-widgets-7 | S4 | T95.11 | open | |
| R-i-shell-1 | S2 | T95.3 | open | |
| R-i-shell-2 | S3 | T95.1 | open | Q7 |
| R-i-shell-3 | S3 | T95.25 | open | kill rule |
| R-i-shell-4 | S4 | T95.19 | open | |
| R-i-platform-1 | S2 | T95.1 | open | Q7; regression from T94.22 |
| R-i-platform-2 | S3 | T95.23 | open | kill rule |
| R-i-platform-3 | S3 | T95.20 | open | plausible |
| R-i-platform-4 | S4 | T95.24 | open | kill rule |
| R-i-platform-5 | S4 | T95.19 | open | |
| R-i-gpu-1 | S3 | T95.21 | open | after T95.17 |
| R-i-gpu-2 | S3 | T95.21 | open | after T95.17 |
| R-i-agent-1 | S3 | T95.18 | open | |
| R-i-agent-2 | S3 | T95.18 | open | |
| R-i-agent-3 | S3 | T95.18 | open | |
| R-i-agent-4 | S3 | T95.18 | open | reopens R-h-agent-2 in part |
| R-i-agent-5 | S4 | T95.7 | open | |
| R-i-gates-1 | S3 | T95.12 | open | Q4 |
| R-i-gates-2 | S3 | T95.13 | open | |
| R-i-gates-3 | S3 | T95.14 | open | Q5 |
| R-i-gates-4 | S3 | T95.15 | open | plausible |
| R-i-gates-5 | S3 | T95.15 | open | |
| R-i-gates-6 | S4 | T95.15 | open | plausible |
| R-i-embedded-1 | S3 | T95.16 | open | Q3 |
| R-i-embedded-2 | S3 | T95.16 | open | Q2 |
| R-i-embedded-3 | S4 | T95.19 | open | |
| R-i-embedded-4 | S3 | T95.14 | open | Q5 |
| R-i-embedded-5 | S4 | T95.19 | open | |
| R-i-critic-1 | S2 | T95.4 | open | not seen by a skeptic |
<!-- ledger:end -->
