# Review of the whole repository, at `fc924cb5` (2026-12-09)

The ninth whole-repository review ("R9"), run at M99's close against the
same goals as R7 (`docs/results-review-f0cbf519.md`), and told to break
M98's and M99's fixes, to plant a differently spelled member into every
scan the source index feeds, and to read what R7's §5 listed as unread
(the shell's text path, the reload crate with one real swap driven, the
window crate's `a11y.rs`). It reviewed and built nothing; its probes are
under `target/review-probes/r9-*` and are not committed. Its fix plan is
M100, `docs/plan-review-fixes-fc924cb5.md`.

## 1. Method and counts

- **Ten area reviewers** who could build and probe, each on its own private
  Xephyr display (`:80`–`:89`); **one skeptic per area**; **a completeness
  critic** on `:90`, who added R-o-critic-1 with a probe. No skeptic saw
  it; the coordinator re-ran the probe at `fc924cb5` before filing it
  (1,088 px inked with the sibling's scope at depth 8, 64 px at 9, 10 and
  13), so it stands as confirmed.
- **39 findings stand, none refuted or already known. No S0 or S1. 5 S2,
  28 S3, 6 S4.** 38 confirmed, 1 plausible (R-o-gates-5, read only; its
  injection was not run).
- **32 were shown by a probe.** Seven were confirmed by reading only:
  R-o-core-style-lss-3, R-o-platform-2..5, R-o-agent-reload-macros-4 and
  R-o-gates-5. Each must be shown red before it is fixed, or recorded as
  NOT REPRODUCED.
- **No M98 or M99 fix reopened as written.** R-o-core-frame-1 is a member
  of the family T98.1 closed ("every walk that starts inside an open modal
  ends at its root") that its enumeration did not reach.
- **Skeptics lowered two:** R-o-gpu-1 from S2 (a blur's sigma is set in
  code, not from `.lss`, and the default is 12), and R-o-widgets-text-3
  (`book/src/text.md` documents a per-run right-to-left limit).
- **Ids are `R-o-<area>-<n>`**, as the workflow filed them.

| Area | S2 | S3 | S4 | Total |
|---|---|---|---|---|
| core-frame | 1 | 0 | 0 | 1 |
| core-style-lss | 0 | 2 | 1 | 3 |
| widgets-text | 2 | 3 | 0 | 5 |
| widgets-other | 2 | 1 | 0 | 3 |
| shell | 0 | 3 | 0 | 3 |
| platform | 0 | 3 | 2 | 5 |
| gpu | 0 | 6 | 0 | 6 |
| agent-reload-macros | 0 | 3 | 1 | 4 |
| gates | 0 | 5 | 0 | 5 |
| embedded-docs-goals | 0 | 1 | 2 | 3 |
| critic | 0 | 1 | 0 | 1 |
| **Total** | **5** | **28** | **6** | **39** |

## 2. Verdict against each goal

These are the review's readings. A goal no reviewer measured says so.

| Goal | Verdict | Evidence |
|---|---|---|
| Speed | **Not judged at this commit** (last recorded: partly met) | No reviewer re-ran a bench, `just compare` or `compare-embedded`. The figure the docs say to quote is still M92's LOADED run at 6cbbc9eb, from before M93–M99. §8 of that doc also contradicts itself about which CPU produced which ratio (R-o-embedded-docs-goals-3). |
| Resources | **Partly met** | A GIF's peak memory is 1.31x its limit (R-o-shell-1). A 20000x64 image (5.12 MB) takes 4 GiB of VRAM (R-o-gpu-5). An image that stays on screen is re-uploaded every 121 draws, 9.24 MB each time (R-o-gpu-4). GPU blur takes 3.52 s at sigma 1e6 (R-o-gpu-1). |
| Embedded | **Partly met** | Every no_std feature combination tried type-checks on thumbv7em, thumbv6m and riscv32imc, and `firmware_interactive` links (41,906 B / 46,566 B). The stack model prices `Option<W>` at 0 B a level and a depth-14 tree runs 24 B over `tree_stack_bytes`. No `just stack` series contains `Option` or `Either` (R-o-embedded-docs-goals-1). |
| Mobile | **Not judged** | No reviewer covered it. Android was not run, and the consumer rows were not re-measured after M93–M99 (M92 recorded 4.7 KB of headroom). |
| Desktop | **Partly met, Linux only** | Twelve window-crate feature combinations type-check. Scale, suspend, close and device loss hold. Defects remain: the tray fires disabled entries (R-o-platform-1); open lists say nothing to a screen reader (R-o-widgets-other-1); the preedit cursor is dropped (R-o-platform-2); a split's divider takes its pane's scrollbar (R-o-widgets-other-2). |
| Modularity | **Met for what was checked** | Every feature combination built. Backend and Raster keep every wrapper-relevant method required. The hostile seams hold, except for a short coverage slice, which panics both backends (R-o-gpu-3). |
| Agent and reload trust | **Partly met** | One real hot swap was driven end to end and kept its state, and no hole was found in the transport or the ABI stamp. But `input.fill` refuses a correct fill (R-o-agent-reload-macros-1) and presses Enter before it refuses (-2), `expect_visible` passes a clipped node (-3), and an exported recording cannot pass (-4). |
| Gate trustworthiness | **Partly met** | The selftest runner, `check_static_plants` and the kind lists hold. Weaknesses: five index-fed scans pass spellings nobody planted (R-o-gates-1..4, R-o-gpu-6); `damage_covers` family (b) has no "it landed" floor (-5); `a11y_follows_keys` and `wrapper_contract` cannot see the defects in their own families (R-o-widgets-other-1, R-o-widgets-text-2); no test is deeper than nine clips (critic). |

**Addendum, 2026-12-12 (M100/T100.41).** The two rows above that were not
judged, re-judged from the recipes R9 named, after M100's last close. The
rows themselves are kept as R9 wrote them.

- **Speed: partly met.** `just compare` at `f8dec078` (quiet for
  fulgurite's arms): `Host::pump_with` is 4.1× ahead of iced and 4.2× of
  Qt at 3 000 rows, one row changing (`docs/results-competitive.md` §8).
  Beside `6cbbc9eb`, the commit R9 found quoted, the pump an application
  runs costs +4.3% and holds the timing rule; three stage rows do not
  (`+paint +observe` +19%, `+render (damage)` +18%, and `+paint` at 1 000
  rows +12%), spent at M63, M98 and M99 (§8, "T100.41"). Input latency is
  0.182 ms median, 2.6× under M92's close beside it
  (`docs/results-consumers.md`, "At M100's close"). Open for the next
  round: the three stage rows.
- **Mobile: partly met.** `just mobile-drive` passes on the emulator, and
  the first frame holds beside M92's close (170.5 ms median, LOADED). The
  package is 60,778 B over its ceiling, and the default desktop's `.text`
  21,792 B over its own, one growth of the shared crates at M62, M64 and
  M99 (`docs/results-consumers.md`). Open for the next round: that growth.
- **Embedded** (judged by R9): §9's LVGL arm reads +470 B of `.text` and
  +40 B of first-frame stack since 2026-12-04; LVGL's image is 2.06×
  fulgurite's.

**Addendum, 2026-12-14 (M101/T101.12).** The same recipes after M101's
close (`just ci-verify 0ccb4b0a`), at `1b70adcf`, beside the same
baselines.

- **Speed: partly met.** `Host::pump_with` is 4.2× ahead of iced and 4.1×
  of Qt at 3 000 rows (§8). Beside `6cbbc9eb` the pump costs +3.5% and
  holds; pinned to one P-core, T100.41's three stage rows hold too
  (`+paint` +4.0%, `+render (damage)` +7.4%, `+paint +observe` +11.7%
  under its +15%), but unpinned two of them hold in only two of four quiet
  sessions (§8, "T101.12"), and `+paint +observe` at 100 rows reads
  +12.5 to +18.5% either way. Input latency is 0.221 ms median, 2.6× under
  `c2f8a505` beside it. Open for the owner: which method the frame arm is
  judged by, and the 100-row reading.
- **Mobile: partly met.** `just mobile-drive` passes; the first frame
  holds beside `c2f8a505` (165.5 ms median, LOADED); the package
  (930,147 B) and the default `.text` (2,937,430 B) hold their M101
  ceilings (`docs/results-consumers.md`, "At M101's close").
- **Embedded:** §9 unchanged since T100.41, byte for byte.

## 3. Themes and root causes

1. **A fix reached one member of its family, not all of them (about 10 findings).**
   - R-o-core-frame-1: dispatch_at's Tab walk is the one walk left outside T98.1's trap.
   - R-o-widgets-other-3: M57/B25 fixed the pointer path, not the keyboard or the action.
   - R-o-platform-1: the disabled mask is checked on every in-window path, not on the tray.
   - R-o-gpu-2: a sibling of R-k-gpu-1 (an oversized glyph, not a zero-size one).
   - R-o-gpu-4: T98.26's whole-surface rule was not carried back to the image atlas.
   - R-o-agent-reload-macros-1: T98.6's line-break predicate never reached the agent crate.
   - R-o-agent-reload-macros-2: fill, unlike paste (M94), presses Enter in a single-line field.
   - R-o-widgets-text-4: insert does not step through `crate::edit`.
   - R-o-shell-3: StrokedRect is older than the contrast walk and was never added to it.
   - R-o-embedded-docs-goals-1: `Option` lacks the wrapper term every other container has.

   M96's lesson, that a sibling sweep must be a mechanical enumeration, is still being applied by hand.
2. **Two computations of one quantity that disagree (7 findings).**
   - R-o-widgets-text-1: paint and the carets use different base directions.
   - R-o-core-style-lss-2: the offer and the box use different maxima.
   - R-o-widgets-text-2: the offer and the own width.
   - R-o-critic-1: canvas and GPU clip stacks.
   - R-o-agent-reload-macros-4: export and replay.
   - R-o-platform-3: one counter written by three install sites.
   - R-o-core-style-lss-1: field-by-field composition against CSS's whole-property replacement.
3. **Gates whose fixtures cannot show the case: the "setup silently did not happen" shape (about 9 findings).**
   - `a11y_follows_keys` judges with every popup closed (R-o-widgets-other-1).
   - `wrapper_contract` passes a one-node Markdown whatever its spans do (R-o-widgets-text-2).
   - `damage_covers` (b) has no landing floor (R-o-gates-5).
   - `expect_visible` checks only the window edge (R-o-agent-reload-macros-3).
   - The GIF gates use uniform frames plus 1 MiB of slack (R-o-shell-1).
   - `lss_live` sets its mtimes seconds apart (R-o-shell-2).
   - The stack sweep contains no `Option` or `Either` (R-o-embedded-docs-goals-1).
   - No test is deeper than nine clips (R-o-critic-1).
   - The finite-odd sweep excludes blur with a false reason (R-o-gpu-1).
4. **Index-fed scans are still bound to spelling (5 findings).** R-o-gates-1..4 and R-o-gpu-6. R7's lesson, that adding one spelling at a time does not converge, moved from regex to syn filters and did not close. The gaps: UFCS, function pointers, plain reassignment, byte literals, `cfg(not(test))`, and tuple or one-line fields.
5. **Resource bounds were stated for the common shape only (5 findings).** R-o-shell-1 (a large frame first), R-o-gpu-1 (sigma), R-o-gpu-5 (aspect ratio), R-o-gpu-4 (partial draws) and R-o-gpu-2 (glyph size).
6. **Leaf rich-text widgets lag the editing widgets (4 findings).** RichText and Markdown wrap at the offer, have no bidi word order, and break at a no-break space (R-o-widgets-text-2, -3, -5). The IME preedit cursor is dropped (R-o-platform-2).

The rest is doc drift: R-o-core-style-lss-3, R-o-platform-5, R-o-embedded-docs-goals-2 and -3.

## 4. Findings by area

Each finding gives its severity after the skeptic, its verdict, how it was
shown, the claim, the showing that goes red if it is real, the evidence,
and the skeptic's reading.

### Core frame path and invalidation

**R-o-core-frame-1: Tab from a non-passive window-anchored popup inside a modal walks out of the dialog, and Enter then runs a page handler behind it.** S2, confirmed, shown by a probe. `crates/fulgurite/src/pass.rs:1441`.

- **Claim.** M98/T98.1 says every walk that starts inside an open modal ends at its root (R-m-core-frame-1, ledger: fixed at 677c94d3). dispatch_at's own Tab walk does not follow that rule. It calls next_focusable/prev_focusable over the whole table and never consults `trap`. `overlaid` only takes Tab itself when top_active() answers the modal, or answers a menu that is both `dismissal_consumes_press && dismissed_by_outside_press` and that overlay_dismiss actually closes. Any other topmost non-passive overlay falls through to dispatch_at's Tab with no bound. Two cases reach that fallthrough. (1) A Popup with `anchor: Anchor::WindowBottom` and `passive: false` (an 'Undo' snackbar) open inside a Modal's panel: it takes focus (overlay_takes_focus), it is top_active, `dismissed_by_outside_press` is false (M57/B34), so `consumes` is false. (2) A menu inside the modal that the application closed earlier in the same pump: it is still in the last paint's overlay list, so overlay_dismiss answers false. Either way Tab walks to page controls behind the dialog, and Enter or Space activates them, because walk_root(trap, f) is usize::MAX for a focus outside the span.
- **Showing.** target/review-probes/r9-core-frame/probe/tests/modal_tab.rs: a Ui {first: Button, modal: Modal<Panel{ok: Button, snack: Popup<Snack{undo}> anchored WindowBottom, non-passive}>, last: Button}, with on_click handlers on `first` and `last` (behind the dialog). After the modal opens and the snack opens, the probe posts Tab/Enter pairs. A committed version asserts that focus stays inside subtree_range(modal) after every Tab and that the counter of handlers behind the dialog stays 0. It goes red today under both strategies. The fix is to pass `trap` into dispatch_at's Tab branch (next_focusable_in/prev_focusable_in over the span when focus is inside it). The same probe's control case (the same popup anchored Below) stays green.
- **Evidence.** Ran `cargo test --test modal_tab -- --nocapture` in target/review-probes/r9-core-frame/probe (CARGO_TARGET_DIR=../target) at fc924cb5. Output under both Boundaries<256> and Everything: 'snack open, overlays 2, focus Some(7) undo=7 inside=true'; 'Tab 0: at key Some(8) inside=false' (8 = `last`, behind the modal); 'Tab 1: settled Some(8) inside=false'; 'Enter after Tab 1: handlers behind the dialog ran 1 times, modal still open 2'; 'Tab 2: at key Some(1) inside=false' (`first`); 'Enter after Tab 2: handlers behind the dialog ran 2 times'. Control (anchor Below, same tree): focus stays 4 (`ok`) and 0 handlers ran. Code: pass.rs:577-633 (the `active` branch only covers `modal` or `consumes && overlay_dismiss`), pass.rs:1424-1443 (dispatch_at's Tab: `next_focusable(table, st, style, *focus)`, no trap). By contrast the arrow climb (walk_root at :1494), pass 1, pass 2, deliver, reveal and request_context all take `trap`. A separate probe (tests/behind_open.rs: a page popup opened from code behind an open modal) stayed inside the modal, so the settle path holds and this fallthrough is the one gap found. This reopens R-m-core-frame-1's family: T98.1's 'every walk ... ends at its root'.
- **Skeptic.** I reran the probe at fc924cb5 (target/review-probes/r9-core-frame/probe/tests/modal_tab.rs) and got the same result under both Boundaries<256> and Everything. In the window-anchored case Tab moves focus to `last` (8) and then to `first` (1), both behind the dialog, and it stays there. Enter then runs their handlers: 1 time, then 2 times, with the modal still open. In the Below-anchored control case focus stays on `ok` (4) and no handler runs. The code agrees. In pass.rs about 564-633, the `active` branch takes Tab only when the top overlay is modal, or when it is consumes && overlay_dismiss. A window-anchored popup has dismissed_by_outside_press false (popup.rs:346), so `consumes` is false and Tab falls through. dispatch_at's Tab branch (pass.rs about 1422-1443) then calls next_focusable/prev_focusable over the whole table and never reads `trap`, even though the arrow, deliver, reveal and context walks in the same function do. Neither the M98 nor the M99 ledger nor R8 mentions window-anchored overlays, so this is not already known. It breaks T98.1's claim that every walk from inside an open modal ends at its root (the R-m-core-frame-1 family). Severity stays S2: it needs a non-passive window-anchored overlay, such as a snackbar or toast, open inside a modal. I did not run the reviewer's second case (a menu the application closed earlier in the same pump), and the same fix should cover both.

### Style, cascade and `.lss`

**R-o-core-style-lss-1: A later `box-shadow` declaration keeps the earlier rule's offset and colour, so the one-length form does not drop the shadow below the box.** S3, confirmed, shown by a probe. `crates/fulgurite-lss/src/lower.rs:2231`.

- **Claim.** `box_shadow()` lowers `box-shadow: 24px` to `shadow` only and `box-shadow: none` to `shadow(0)` only. The full form without a colour lowers to `shadow` plus `shadow_offset`, with no colour setter. `Patch::apply_to` composes field by field, so a more specific rule writing `box-shadow: 24px` over `.x { box-shadow: 0px 8px 16px #ff000080 }` keeps the (0, 8) offset and the red colour. The book (book/src/styling.md ~456: "one length, the blur, dropped below the box as every shadow is by default") and `Takes::BoxShadow`'s rustdoc both say this form gives the default drop. In CSS, `box-shadow` is one property and the later declaration replaces all of it. The colourless full form likewise inherits whatever colour a lower rule set, where the default would be expected. So something like `.card:hovered { box-shadow: 24px }` gives the hover a shadow with a look that neither rule describes on its own.
- **Showing.** Cascade two rules on one node: `.x { box-shadow: 0px 8px 16px #ff000080 }` and `#card .x { box-shadow: 24px }`. Assert the result's `shadow_offset.is_drop()` and `shadow_color == SHADOW_COLOR`, as the one-length rule alone gives. It goes red today. Fix: lower each form to all three setters, with DROP and the default colour for the parts it omits.
- **Evidence.** Probe target/review-probes/r9-core-style-lss/probe/src/main.rs (fulgurite_shell::lss::load_str + SheetBuf::set + cascade_with over a 3-node table). Output: `one-length alone: shadow=24 offset={0,-128} drop=true colour=(0,0,0,80)`; `both: shadow=24 offset={0,8} drop=false colour=(255,0,0,128)`; `no colour over red: colour=(255,0,0,128); alone: colour=(0,0,0,80)`; `none over full: shadow=0 offset={0,8} colour=(255,0,0,128)`.
- **Skeptic.** Read lower.rs:2229-2272: `box-shadow: <len>` and `none` emit only the `shadow` setter, and the colourless full form emits `shadow` and `shadow_offset` with no `shadow_color`. Patch composes field by field, so a later rule keeps an earlier rule's offset and colour. I ran the reviewer's built probe (target/review-probes/r9-core-style-lss/tgt/debug/r9probe, an honest load_str + SheetBuf + cascade_with over a 3-node table). Output: one-length alone gives offset {0,-128} drop=true colour (0,0,0,80); layered over the red full form it gives offset {0,8} drop=false colour (255,0,0,128). A colourless full form over red stays red. No earlier review or plan records this composition; plan-style-capabilities only says a single-length sheet 'keeps the drop'. book/src/styling.md:456 promises the default drop for the one-length form, and that does not hold under a cascade. Uncommon path with a visible wrong look, so S3 stands.

**R-o-core-style-lss-2: Under an unbounded width, `aspect-ratio` with `Fill` and `max-width` makes the content's offer and the node's own box disagree.** S3, confirmed, shown by a probe. `crates/fulgurite/src/ops.rs:1082`.

- **Claim.** `limited_offer` decides whether an axis is set from the narrowed maximum: `Fill` counts as decided when `hi` (c.max_w, after `max-width`) is finite. `limited_box` decides it from the original offer instead: `Fill` stays open when `limits.max_w` is infinite, and its rustdoc says "a `max_w` does not make an unbounded scroll axis bounded". Take a node with `width: fill; max-width: 300px; aspect-ratio: 16/9` in a horizontally unbounded parent (a row inside a horizontal ScrollView). Its content is offered a tight height of 168.75, derived from width 300. The node's own box then takes width = content width and derives height from that. A shrink child laid out in the offer (120 x 168.75) therefore gets a 120 x 67.5 box, and the content overflows it by about 101 px. The bounded case agrees (300 x 168.75).
- **Showing.** Add an unbounded-width case to `crates/fulgurite/tests/size_limits.rs::an_aspect_ratio_holds_under_both_axes_constraints`: offer(INF, INF), `ratio().width(FILL).max_width(300)`. Assert that the box `resolve_self` gives for the content laid out in `within_own_size`'s offer has that offer's height. It goes red: 67.5 against 168.75.
- **Evidence.** Probe target/review-probes/r9-core-style-lss/probe/src/bin/ratio.rs. Output for the unbounded case: `offered content Constraints { min_w: 0, max_w: 300, min_h: 168.75, max_h: 168.75 }`; `box with a shrink child laid out in that offer (120 x 168.75) Size { w: 120.0, h: 67.5 }`. Bounded 800x600: the box is 300 x 168.75 for the same content. size_limits.rs has no unbounded case (lines 176-193).
- **Skeptic.** Read ops.rs:1067-1171. `limited_offer`'s `decided` takes `Fill` as set when `hi` is finite, and `hi` is the max narrowed by max-width. `limited_box`'s `open` uses the original offer's infinite max_w (`unbounded`), so Fill falls back to content.w. Under offer (INF, INF) with fill + max-width 300 + 16/9, the content is offered a tight height of 168.75. The box takes w = content.w (120) and derives h = 67.5, so the box and its content's offer disagree. limited_offer's own rustdoc says an axis is decided by 'Fill under a finite offer', which the code contradicts. size_limits.rs has no unbounded case, and no earlier review or plan mentions it. The ratio probe binary was not built in the probe dir, so I settled this by reading the code; the arithmetic matches the reported 120x67.5 vs 168.75. Rare configuration (a horizontal scroller child with Fill, max-width and a ratio), so S3.

**R-o-core-style-lss-3: lss.rs rustdoc says a live window keeps its last good sheet; it falls back to the compiled sheet.** S4, confirmed, shown by reading. `crates/fulgurite-shell/src/lss.rs:419`.

- **Claim.** `state()`'s rustdoc says that when a live window reads a sheet naming a state the reader lacks, it "reports the error and keeps its last good sheet". The code does otherwise: `program.rs::read_lss` answers `compiled.to_vec()` on any reader error ("drawing with the sheet this build compiled in"), and `tests/lss_live.rs` pins this ("Broken: the compiled sheet, not the last good one"). So a live edit followed by a broken save reverts every earlier good edit to the build's sheet. That loss is not the one the doc describes.
- **Showing.** Run tests/lss_live.rs's broken-save leg with a good edit before the bad one, and assert the doc's claim (the good edit's colour survives). It goes red: the frame shows COMPILED_INK.
- **Evidence.** Read: crates/fulgurite-shell/src/lss.rs:416-420 against crates/fulgurite-shell/src/program.rs:249-256 and crates/fulgurite-shell/tests/lss_live.rs:109-114.
- **Skeptic.** lss.rs:416-418 (T98.18's rustdoc) says a live window reading a sheet the reader cannot load 'reports the error and keeps its last good sheet'. program.rs read_lss returns `compiled.to_vec()` on any reader error, and tests/lss_live.rs's broken-save leg asserts COMPILED_INK under the comment 'the compiled sheet, not the last good one'. The doc contradicts both the code and the test that pins it. Doc drift only, so S4.

### Text widgets

**R-o-widgets-text-1: A wrapped bidi paragraph in a TextArea puts the caret, selection and IME rect up to 115 px away from the glyphs.** S2, confirmed, shown by a probe. `crates/fulgurite-widgets/src/textarea.rs:545`.

- **Claim.** Under Shaping::Complex, TextArea shapes the whole document once, and its clusters take each paragraph's base direction from the paragraph's first strong character. paint_lines then paints each visual line as its own text_run, and the canvas shapes that line alone, taking the base direction from the line's own first strong character. reline (M91/T91.28) re-shapes only the lines where lines_differ(run) is false, which are the Latin lines that fontdue paints. A line that needs shaping keeps the document's clusters. So whenever a soft-wrapped continuation line starts with the other direction, the runs on that line are reordered differently in paint and in the clusters. This is the ordinary case of an English paragraph wrapping onto a line that starts with a Hebrew or Arabic word. The caret, caret_rect (where the IME candidate window opens), the selection tint, clicks and Up/Down all follow the clusters, so they land on the wrong glyphs.
- **Showing.** Probe target/review-probes/r9-widgets-text/fz/src/bin/areabidi.rs. A TextArea at Fixed(166), 16 px, Complex stack (Noto Sans plus Noto Sans Hebrew) holds "hello world שלום עולם more text here". The painted lines are ["hello world שלום ", "עולם more text here"]. For each grapheme, caret_rect x is compared with that byte's cluster x when the painted line is shaped alone. Proposed gate: the same comparison over a sweep of bidi strings and widths, asserting every difference is at most 1 px. Injection to show the gate is not vacuous: reline every line regardless of lines_differ, and the gate goes green.
- **Evidence.** areabidi output: caret_rect x 10.9 against painted glyph edge 126.3 at byte 27 ("ם more text here"), 115.4 px apart. A shaper-level sweep (src/bin/wrapdir.rs) found 11 lines with differences of 31.5 to 115.4 px at widths 60 to 150 over three strings. Each was a line whose own base direction (alone rtl=true/false) differs from its paragraph's. Every line whose direction agreed differed by 0.0 px.
- **Skeptic.** Reran the reviewer's built probe areabidi at fc924cb5: the painted lines are ["hello world שלום ", "עולם more text here"], and caret_rect x is 10.9 against a painted glyph edge of 126.3 at byte 27 (115.4 px apart). In textarea.rs reline (lines 889-960), when `cx.text.lines_differ(run)` is true, which is every line that needs Complex shaping, the code copies the document-shaped clusters and continue-s. Those clusters were placed under the paragraph's bidi level. Paint shapes each visual line alone (crates/fulgurite-text/src/lib.rs:973 'One line's reordering, over that line alone'), which takes the line's own base direction. No review, plan or doc records the case where a line's base direction differs from its paragraph's. M99's bidi work (T99.12/T99.13) covers paragraph splitting and the cost of the level copy, not this mismatch. It needs a wrapped mixed-direction paragraph in a TextArea under Complex, so S2 stands.

**R-o-widgets-text-2: RichText and Markdown wrap at the width they are offered, not their own box, so a Fixed-width paragraph clips its words away.** S2, confirmed, shown by a probe. `crates/fulgurite-widgets/src/rich.rs:532`.

- **Claim.** RichText::lay computes its wrap width as `limits.max_w - padding`, which is the offer. Label (ops::text_room), TextArea (own_inner_w) and every wrapper since M57/B26 use their own resolved width; RichText does not, and it ignores style.limits (max-width) too. A RichText or Markdown at width Fixed(100) in a 400 px column resolves to 100 px wide but places its words on one 400 px line. draw() then clips to the 100 px box, so every word past the box is not shown. wrapper_contract.rs's own-size gate (M96/T96.2, M98/T98.9) enumerates containers only, so a leaf that lays its own content across the offer is outside the family it checks.
- **Showing.** Probe target/review-probes/r9-widgets-text/fz/src/bin/nbsp.rs (first run, 400 px window): RichText and Markdown each at Fixed(100). Gate: every placed() span must satisfy x + w <= the node's content width, beside lines() > 1. Injection to show the gate can fail: put the offer back into a fixed TextArea's own_inner_w.
- **Evidence.** Node 1 (RichText) is 100.0 wide, yet lines() = 1 and placed() puts "and" at x 125, "20" at x 155 and "%" at x 177. Markdown's node 2 is also 100.0 wide, with identical placements. In a 110 px window the same text wraps to 2 lines, which shows wrapping works when the offer equals the box.
- **Skeptic.** rich.rs:532 computes `inner = (limits.max_w - me.padding.horizontal())`, and lines 621-622 set `content.w = limits.max_w`. resolve_self then clamps the box to Fixed(100), but the words were already placed across the offer and draw() clips to the box. Reran the nbsp probe: in a 110 px window, nodes 1 and 2 are 100 wide, and that run happened to wrap. The reviewer's 400 px run shows one line with words at x 125-177. The finding's account of the gate is slightly off, and the correction makes the finding stronger. wrapper_contract.rs does list Markdown in its own-size family (line 320), but own_size_rows judges only in-flow nodes. A one-node Markdown takes the 'one node, its parts are not nodes' branch and passes whatever its spans do. The gate names Markdown and cannot see this defect, which is the 'setup silently did not happen' shape. RichText itself is not listed. This is not recorded in any ledger.

**R-o-widgets-text-3: RichText and Markdown lay a right-to-left sentence's words out left to right, so they read in reverse.** S3, confirmed, shown by a probe. `crates/fulgurite-widgets/src/rich.rs:522`.

- **Claim.** RichText (and Markdown, which places through it) shapes each word alone and places words in logical order from the left edge. No bidi level is computed for the paragraph. Under Shaping::Complex each Hebrew or Arabic word is shaped correctly on its own, but a sentence's words come out in the opposite visual order: a reader reading right to left sees the last word first. No doc or rustdoc in rich.rs, plan-markdown.md or results-markdown.md records this as a limit; the files contain no mention of rtl or bidi. Label, Selectable, TextInput and TextArea all reorder through the shaper.
- **Showing.** Probe target/review-probes/r9-widgets-text/fz/src/bin/richrtl.rs: RichText::new and Markdown::new of "אחת שתיים שלוש" ("one two three") on a Complex stack, reading placed(). Gate: for an all-RTL paragraph, the first logical word's x is greater than the last's. Alternatively, document it as a limit in RichText's rustdoc and the book.
- **Evidence.** RichText: [("אחת", 0.0), ("שתיים", 32.0), ("שלוש", 74.0)]. Markdown is identical. The logical first word is the leftmost, so right to left the line reads "three two one".
- **Skeptic.** Reran richrtl: RichText and Markdown both place [("אחת",0),("שתיים",32),("שלוש",74)], with the logical first word leftmost. rich.rs computes no bidi level (no rtl/bidi mention in rich.rs, plan-markdown.md or results-markdown.md). Severity is lowered to S3 because book/src/text.md:402-406 documents that 'right-to-left layout is not available from a window... text shaped right to left inside each run, and a left-to-right arrangement of everything around it', and RichText's runs are its words, so a reader could take that limit to cover this. It is still a real inconsistency: Label, TextInput and TextArea reorder the same sentence correctly, and nothing names RichText or Markdown as excluded.

**R-o-widgets-text-4: Inserting before a combining mark, regional indicator or other extender leaves the caret inside a grapheme.** S3, confirmed, shown by a probe. `crates/fulgurite-widgets/src/input.rs:579`.

- **Claim.** TextInput::insert does `caret += s.len()`, and TextArea::insert does the same, without checking that the result is a grapheme boundary. compose records the preedit range the same way. If the inserted text joins the cluster that follows, the caret lands inside a grapheme. Examples: "e" typed before a lone U+0301, or 🇳 typed before 🇴. This contradicts TextInput's field doc ("Always on a grapheme boundary where there is an allocator"). The next keystroke then splits the cluster: the flag breaks apart, or the accent jumps to the new character. NumberInput, SearchField and RichTextEditor inherit the behaviour.
- **Showing.** Probe target/review-probes/r9-widgets-text/fz/src/bin/merge.rs. Gate: after any insert, paste or compose, assert edit::is_boundary(text, caret) and that the preedit end is a boundary. Fix: after the insert, snap the caret to next_boundary when it is not a boundary. Injection to show the gate can fail: remove the snap.
- **Evidence.** merge.rs output: TextInput "🇴", Home, insert 🇳 gives caret 4, which is not a boundary. Then typing 'x' gives "🇳x🇴" (the flag is split). "\u301" with 'e' inserted before it puts the caret at 1, not a boundary, and typing 'x' gives "ex\u301" (the accent moves to x). TextArea "a\n〛" puts the caret at 3, not a boundary. compose Preedit(🇳) before 🇴 gives preedit 0..4 with the caret at 4, not a boundary. The fuzz harness fz/src/main.rs (GB=1, 40 seeds x 200 steps, Complex) hit this in 2 seeds (ti and the editor's input). With the grapheme check off, 150 seeds x 300 steps over TextInput, TextArea, NumberInput, SearchField, Selectable and RichTextEditor with bidi, Devanagari ZWJ, ignorables, CRLF, U+2028/2029, scale changes and IME found 0 panics and 0 other violations.
- **Skeptic.** input.rs:560 is `self.caret += s.len()` with no boundary snap, and the caret field's doc (input.rs:117-120) claims 'on a grapheme boundary where there is an allocator... every path that moves it steps through crate::edit'. The insert path does not step through crate::edit. Reran merge: inserting 🇳 before 🇴 gives caret 4 off a boundary, and typing 'x' then gives "🇳x🇴". 'e' before a lone U+0301 gives caret 1, and 'x' then gives "ex\u301". The preedit range 0..4 also ends off a boundary. Earlier findings (R-widgets-text-4, R-h-text-3) fixed presses and Up/Down, not insert, so this is new. It needs text that joins the cluster after it, so S3 is right.

**R-o-widgets-text-5: RichText and Markdown break lines at a no-break space.** S3, confirmed, shown by a probe. `crates/fulgurite-widgets/src/rich.rs:457`.

- **Claim.** RichText::split_plain uses str::split_whitespace, and Markdown's word split uses split_whitespace too (per source_lines' doc). Both split at every White_Space character, which includes U+00A0 NO-BREAK SPACE, U+202F NARROW NO-BREAK SPACE and U+2007 FIGURE SPACE. Each becomes an ordinary inter-word gap and a line-break opportunity, so "100 km" and French "20 %" can break across lines. The accessible value also joins them with ' '.
- **Showing.** Probe target/review-probes/r9-widgets-text/fz/src/bin/nbsp.rs in a 110 px window. Gate: no line break falls between two spans that a no-break space separated.
- **Evidence.** RichText "Distance: 100\u{A0}km and 20\u{202F}%" at 110 px gives "100" at (68, 0) and "km" at (0, 20.3). The NBSP-joined pair is split across lines, and Markdown is identical.
- **Skeptic.** rich.rs:412 splits words with `text.split_whitespace()`, which treats U+00A0 and U+202F as separators. Reran nbsp at 110 px: "100" is placed at (68,0) and "km" at (0,20.3), so the NBSP-joined pair breaks across lines, and Markdown does the same. No review or doc records it. It is minor typography, so S3.

### Other widgets

**R-o-widgets-other-1: An open list's keyboard row is never published: PickList, Combobox, Menu, ContextMenu and MenuBar menus go silent as Up/Down move it.** S2, confirmed, shown by a probe. `crates/fulgurite-widgets/src/choose.rs:644`.

- **Claim.** OptionList::observe (choose.rs:644) publishes the role, the set size and every visible option as one comma-joined value. CommandList::observe (menu.rs:534) does the same. Neither publishes which row the keyboard highlight is on: no selected child, no active descendant, nothing that changes. So when Down or Up moves the highlight in an open PickList, Combobox, Menu, ContextMenu or MenuBar dropdown, the row repaints and the accessibility tree stays byte-identical, and a screen-reader user hears nothing. The siblings (Pad in pick.rs:748, DataGrid in grid.rs:808, MenuBar's titles in menu.rs:1390, Tree in data.rs:1226) each publish a selected child as the active descendant. This is R-j-widgets-3's Tree defect again, in the list widgets. Neither list handles an Event::Action or advertises one, so a reader also cannot choose a row except through the keyboard. The gate meant to hold this family, tests/a11y_follows_keys.rs, cannot see it, for two reasons. It focuses each focusable node with every popup closed and compares only node i's own paint, and a PickList's highlight is painted by its popup's list, not by the focused trigger. And a ContextMenu's or MenuBar's list is never opened. Its header also says 'Its siblings (Strip, OptionList, Collapsible) each publish theirs', which is false for OptionList's highlight (doc drift).
- **Showing.** target/review-probes/r9-widgets-other/probe/tests/listhl.rs: a PickList opened by Tab, and a ContextMenu opened by ContextRequest; press Down three times and compare the whole display list and the emit_root accessibility tree before and after each press. To make it a gate: extend a11y_follows_keys to open each catalogue popup (Action::Expand, ContextRequest, MenuBar Down) and judge the whole frame's paint rather than node i's own.
- **Evidence.** Ran `cargo test --test listhl` (r9probe crate, fulgurite-widgets/shell with a11y) at fc924cb5. PickList: focus Some(2), open true; Down 0/1/2 moved the highlight to Some(1)/Some(2)/Some(3), each with 'paint changed true a11y changed false'. ContextMenu: open true, focus Some(8) (the CommandList itself); Down 0/1/2 each gave 'paint changed true a11y changed false'.
- **Skeptic.** I read OptionList::observe (choose.rs:636-661) and CommandList::observe (menu.rs:525-545). Each publishes the role, the set size, and a comma-joined value of the visible or all entries. Neither publishes the highlight, an active descendant or a selected child. I re-ran the reviewer's probe (target/review-probes/r9-widgets-other/probe/tests/listhl.rs) at fc924cb5. PickList Down x3 moved the highlight through Some(1), Some(2) and Some(3), and ContextMenu Down x3 likewise; every press read 'paint changed true a11y changed false'. Nothing in the earlier records covers it. R-j-widgets-3 fixed Tree, and R-n-close-6 fixed MenuBar's titles, not its dropdown list. The header of a11y_follows_keys.rs (lines 5-7) still says OptionList 'publishes theirs', which is drift. The gate focuses nodes with every popup closed, so it never reaches this case. S2 stands: an accessibility shortfall in a common widget family, not a crash.

**R-o-widgets-other-2: SplitPane's and PaneGrid's divider grab margin takes 6 of the 8 px of a pane's scrollbar, so dragging the scrollbar drags the divider.** S2, confirmed, shown by a probe. `crates/fulgurite-widgets/src/split.rs:314`.

- **Claim.** SplitPane::hit claims [bar - BAR, bar + 2*BAR] for the divider before it asks either pane (split.rs:314), and PaneGrid::divider_at does the same for all three dividers (split.rs:982, 987). That reaches 6 px into the pane before the divider. A ScrollView filling the first pane (a sidebar list, the ordinary use of a split) draws its 8 px vertical scrollbar exactly there. Six of its eight columns therefore answer as the SplitPane: the cursor shows ColResize over a visible thumb, and a press-and-drag on the scrollbar moves the divider instead of scrolling the list. DataGrid's 12 px scrollbar loses 6 px the same way. A horizontal ScrollView above a PaneGrid's left or right divider loses its bottom bar the same way. The margin's comment argues the 18 px target is needed for accessibility. Nothing asks a child whether it owns the point first, and no test puts a scroller in a pane.
- **Showing.** target/review-probes/r9-widgets-other/probe/tests/splitbar.rs: SplitPane<ScrollView<16 labels>, Label> at 400x200. hit_test_overlaid over each column of the scroller's 8 px bar, then press the bar and drag down 90 px. The fix's gate: every bar column answers the ScrollView, the drag changes the scroll and not split().
- **Evidence.** Ran `cargo test --test splitbar`. ScrollView node 2 box x 0..197. Bar columns x=189.5 and 190.5 hit Some(2) scrollview; x=191.5 through 196.5 hit Some(1) splitpane, 'bar columns answered by something other than the scroller: 6 of 8'. Pressing at x=193 and dragging down 90 px: 'split 0.500 -> 0.576'.
- **Skeptic.** SplitPane::hit (split.rs:303-324) claims [bar-BAR, bar+2*BAR] before it asks either child. The comment justifies the margin, but nothing yields to a child that owns the point. I re-ran tests/splitbar.rs. In a 400x200 SplitPane<ScrollView, Label>, 6 of the scroller's 8 bar columns (x 191.5 to 196.5) hit the SplitPane, and a press-and-drag on the bar moved the split from 0.500 to 0.576 instead of scrolling. No prior review or plan records SplitPane's grab margin against a pane's scrollbar. This is ordinary use (a scrolling sidebar in a split), which makes it user-facing, but the bar's two leftmost columns still scroll, so S2 rather than S1.

**R-o-widgets-other-3: A collapsed RangeSlider cannot be widened from the keyboard or by a reader's Increment, which it still advertises.** S3, confirmed, shown by a probe. `crates/fulgurite-widgets/src/range.rs:147`.

- **Claim.** With low == high, arriving by Tab makes the low handle active. RangeSlider::nudge calls set_low, which clamps to 0..=high, so Right, Up and Action::Increment move nothing and answer false. The range can only be opened by Tabbing on to the high handle, which nothing tells the user. M57/B25 fixed exactly this shape for the pointer ('Collapsed, the side of the press decides', range.rs:112) and left the keyboard and action sibling. observe (range.rs:352) still adds Increment on the low handle in this state, so an advertised action does not land, which M99a's '82 of 82 actions land' sweep never reached: no catalogue range is collapsed. Suggested fix: when collapsed, a forward step takes the high handle and a backward step the low.
- **Showing.** target/review-probes/r9-widgets-other/probe/tests/rangekey.rs: RangeSlider::new(0.5, 0.5) in a Host, Tab, then Right, Right, Up and h.action(Increment). The fix's gate asserts high > 0.5 after the first Right and after Increment.
- **Evidence.** Ran `cargo test --test rangekey`: focus Some(1). 'Right: 0.50..0.50', 'Right: 0.50..0.50', 'Up: 0.50..0.50', 'Increment action: 0.50..0.50'.
- **Skeptic.** I checked the code. Focus gained by Tab sets high_active = false (range.rs:317-318). nudge calls set_low (range.rs:149-155), which clamps to high, so when the range is collapsed a forward step moves nothing. M57/B25's collapsed-side rule lives only in nearest() (the pointer path). widget-audit #25 and B25 fixed the pointer and the Tab handle switch, but not this. I re-ran tests/rangekey.rs: Right, Right, Up and Action::Increment all left the value at 0.50..0.50. A Shift+Tab or Tab onto the high handle still widens the range, so the workaround exists but nothing tells the user about it, and the advertised Increment does not land. S3 is right.

### Shell

**R-o-shell-1: GIF decode's limit is not its peak: a later frame is charged without the scratch and index buffers an earlier, larger frame left behind.** S3, confirmed, shown by a probe. `crates/fulgurite-shell/src/image.rs:541`.

- **Claim.** `decode_gif` says it holds at most `limit` bytes at its peak (M92/T92.71, R-g-robust-6; M99/T99.25, R-n-shell-2). The per-frame charge `held` counts the frames already answered, the canvas, an optional `Previous` copy, and only the *current* frame's buffers (`frame_bytes`). But `scratch` keeps the capacity of the largest frame read so far, and the gif decoder keeps its index buffer the same way. So when a full-screen frame comes first and smaller frames follow, about 1.25 x the canvas size is live and never charged. With one full frame plus a 1x1 frame, the smallest limit that decodes is the same as for the full frame alone, yet the second frame's decode adds a whole canvas on top. This reopens the claim T92.71 and T99.25 made: the existing gates use only uniform frames (`a_gifs_peak_is_held_to_its_limit`) or only 1x1 frames (`a_gif_of_many_tiny_frames_is_held_to_its_limit`), and they allow 1 MiB of slack, so they cannot see it.
- **Showing.** Probe target/review-probes/r9-shell/gifpeak (counting allocator, as in tests/image_decode.rs): a screen of side S, one full SxS frame, then 1-4 frames of 1x1. It binary-searches the smallest limit that decodes and measures the peak at that limit. A test in image_decode.rs built like this, asserting peak <= limit + the decoder's ~37 KB tables, goes red. Fix: charge `scratch.capacity()` plus the decoder's retained index buffer, not the current frame's size.
- **Evidence.** side 1024, frames 1+1: smallest accepted limit 13,631,600 B, peak 17,863,148 B (1.310x, over by 4,231,548 ~ the 4,194,304 B canvas). 1+2: limit 16,777,333, peak 22,057,452 (1.315x). 1+4: 1.210x. side 2048, 1+1: limit 54,526,064, peak 71,340,524 (1.308x). Control, one frame only (1+0): limit 13,631,600, peak 13,668,844 (1.003x, the decoder's tables). Same smallest limit with and without the extra 1x1 frame.
- **Skeptic.** The code reading matches the claim. `scratch.resize(dec.buffer_size(), 0)` (image.rs ~584) shrinks the length but keeps the capacity, so after a full-screen frame `scratch` still holds about n bytes, and gif's index buffer still holds about n/4. `held` charges only the current frame's `frame_bytes`. With one full frame first: held = n (answered) + n (canvas) + 1.25n = 3.25n. A following 1x1 frame is charged 2n + n + tiny < 3.25n, so the smallest accepted limit does not move, while about 1.25n of retained buffers stays live on top of the new frame's copy. That gives the probe's ~1.31x peak (over by about one canvas). The rustdoc's 'At most limit bytes, at the peak' exempts only allocator rounding and the ~37 KB tables, not retained scratch, and the T92.71/T99.25 ledger entries do not list this case. The existing gates use uniform frames or tiny frames only, so they cannot show it. S3 is fair: a bounded overrun (<1.35x) on a resource claim.

**R-o-shell-2: A live .lss keyed on mtime alone misses a second write in the same coarse timestamp tick, and the frame keeps the stale sheet until the next save.** S3, confirmed, shown by a probe. `crates/fulgurite-shell/src/program.rs:225`.

- **Claim.** `MtimeKey::changed` and `stale` compare only `fs::metadata().modified()`. On Linux 6.8 ext4, file timestamps come from the coarse clock, so two writes a few ms apart get the same mtime (981 of 1000 back-to-back writes in a quick check). Two writes close together are common: an editor's truncate-then-write, or a format-on-save rewrite. If a pump or poll falls between them, it reads the first content and records that mtime. The second write leaves the mtime unchanged, so `stale()` answers false for ever and the window draws the intermediate sheet, which may be an empty file, until the user saves again. The crate's own test sidesteps this: `tests/lss_live.rs::write` sets mtimes seconds apart, "so two writes in one second are still two modification times". So the gate cannot show the shape that production meets.
- **Showing.** Probe target/review-probes/r9-shell/lssmtime (built on tests/lss_live.rs's Page/Ui): write sheet A, wait for `sheet_stale`, pump, write sheet B straight away, then poll and pump, then check #title's colour == B. A test of this shape in lss_live.rs goes red. Fix: key on (mtime, len) plus a content hash, or re-check once a tick after a change.
- **Evidence.** Probe output: 'second write within the same mtime tick missed: 165 of 200'. Example: 'iter 1: after the second write poll said stale=false, frame shows Color(0, 0, 1, 255)', i.e. sheet A's colour, not B's (0,1,0). Python check on this ext4: 981/1000 back-to-back writes had identical st_mtime_ns.
- **Skeptic.** `MtimeKey::changed`/`stale` (program.rs ~219-240) compare only `lss::modified`, an `Option<SystemTime>`. Linux 6.8 has no multigrain timestamps, so ext4 mtime comes from the coarse clock, and two writes inside one tick give equal mtimes. If a 250 ms poll reads between them, the key records that mtime and never sees the second write. `tests/lss_live.rs::write` sets its mtimes seconds apart so that this case cannot arise. No earlier review or plan records the limit. The mechanism is real and the probe showed it with forced timing. Meeting it in practice needs a poll to land within a few ms between two writes, and it heals on the next save of a dev-only feature, so it is minor: S3, close to S4.

**R-o-shell-3: Contrast walk treats a thick border (StrokedRect) or a Line under text as no ground, and passes black text on black ink at 21:1.** S3, confirmed, shown by a probe. `crates/fulgurite-shell/src/contrast.rs:181`.

- **Claim.** `ground_at` matches Rect, RoundedRect, Gradient, Image, Glass, Shadow, Path and Shader. `Cmd::StrokedRect` and `Cmd::Line` fall to `_ => Ground::Miss`, so the walk looks past their ink to whatever lies below. A run whose visible centre sits on a border's or a thick line's ink is then measured against the fill beneath, or the page. It is reported measured with a passing ratio, when it should be measured against the ink or listed as unmeasured. This breaks the module's rule, 'What it cannot measure it counts, never skips', and leaves a blind spot in M57/D4's catalogue contrast gate for any widget that draws a label over a border or a line (a track, a divider, a thick focus outline).
- **Showing.** Probe target/review-probes/r9-shell/contrast: `stroked_rect([0,0,100,100], black, 0, 30)` with black text at [5,5,25,25] over a white page, and the same with `line((0,15),(100,15), 30, black)`. A unit test in contrast.rs asserting ratio < 4.5 or `unmeasured` == 1 goes red.
- **Evidence.** Probe output: 'border: measured 1 unmeasured [] ratio Some(20.999998) ground Some(Color(255,255,255,255))'. The software canvas's pixel under the run's centre is [0,0,0,255], so the text is black on black. Same for the line: 'measured 1 ... ratio Some(20.999998)', canvas pixel [0,0,0,255].
- **Skeptic.** `ground_at` (contrast.rs ~181-210) has no arm for `Cmd::StrokedRect` or `Cmd::Line`, so both fall to `_ => Ground::Miss`. The walk then reads through opaque border or line ink to the fill or page below and reports the run as measured, when it should be unmeasured. This contradicts the module's rule 'What it cannot measure it counts, never skips'. Paths, shadows, images and glass each get an explicit arm; strokes were missed, probably because `StrokedRect` (M27/T27.1) is older than the contrast walk and was never added to it. The black-on-black at 21:1 probe matches the code. Real catalogue runs centred on a border's or line's ink are rare, so this is a blind spot in the D4 gate, not a known false pass: S3.

### Platform

**R-o-platform-1: A tray entry the enabled mask disables still reaches Program::on_menu.** S3, confirmed, shown by a probe. `crates/fulgurite-winit/src/lib.rs:2542`.

- **Claim.** The framework's rule is that a disabled menu entry never runs `on_menu`. The context menu enforces it (M90/T90.4: a disabled row's count is 0, and an injection that ignores the mask reads 1), and so do the menu bar and the accelerators (a disabled entry's accelerator falls through to `on_key`). The Linux tray does not. `tray.rs` only *draws* the mask: it sets `StandardItem.enabled`. ksni 0.3.8's `Service::event` (service.rs:581) calls `on_clicked` for any "clicked" id without checking `enabled`. `user_event`'s `UserEvent::Menu(id)` arm then posts `Event::Menu` to the primary session unconditionally, and `HostHooks::menu_hook` (fulgurite-shell hooks.rs:303) runs the hook with no mask check. So the application's hook runs for an entry the program said is disabled. Three things can send that click: a panel showing a menu built before the mask changed (the mask reaches ksni only after the next frame's `menu_state`), a panel that ignores `enabled`, or any other client on the session bus. examples/tray is safe only because its own `on_menu` checks its state again. A program that trusts its mask, as the menu bar lets it, acts on a disabled entry.
- **Showing.** A daemon with `tray` whose `enabled` always clears bit 0 and whose `on_menu` pushes `Request::Quit` for id 1. Send dbusmenu `Event(1, "clicked")` with gdbus on a private bus that runs scripts/live/sni_watcher.py. Want: the process keeps running and `on_menu` is not called. It goes red today. The fix belongs in the `UserEvent::Menu` arm or the session: drop an id whose bit `tray_enabled` clears. Add the context menu's injection (3) to tray_drive.py: click Open while it is disabled, and the hook's count must stay 0.
- **Evidence.** Probe target/review-probes/r9-platform/traydis (src/main.rs), built with fulgurite-winit/tray and run by target/review-probes/r9-platform/run_traydis.sh under dbus-run-session on :85. GetLayout answered `[<(1, {'enabled': <false>, 'label': <'Disabled'>})>, <(2, {'label': <'Quit'>})>]`. After `Event(int32 1, "clicked")` the app log printed `PROBE on_menu id=1 (entry 0 'Disabled' is masked off)`, and the process exited with status 0 through the Request::Quit that the disabled entry's hook pushed.
- **Skeptic.** The code reads as claimed. tray.rs only sets StandardItem.enabled from the mask. The UserEvent::Menu arm (lib.rs:2542) posts Event::Menu to the primary session with no mask check. HostHooks::app_event sends Event::Menu straight to menu_hook (hooks.rs:578), and menu_hook (hooks.rs:303) checks nothing. In the same file, the accelerator path checks `(menu.enabled)(state).enabled(n)` at hooks.rs:384 before calling the hook, and the drawn context menu chooses nothing on a disabled row (plan-desktop-integration T90.4). No earlier review or plan records this gap for the tray. The probe log target/review-probes/r9-platform/traydis.log contains 'PROBE on_menu id=1 (entry 0 'Disabled' is masked off)'. It needs a stale or ignoring panel, or another bus client, so S3 is fair.

**R-o-platform-2: The input method's preedit cursor is thrown away, so the caret and candidate window always sit at the end of the composition.** S3, confirmed, shown by reading. `crates/fulgurite-winit/src/lib.rs:3600`.

- **Claim.** winit's `Ime::Preedit(text, cursor)` carries the cursor's byte range inside the preedit. That range is where a CJK engine's active conversion segment is, and where the user's arrow keys move inside the composition. `None` means hide the caret. The window matches `Ime::Preedit(text, _)`, and `fulgurite::event::Composition::Preedit(&str)` has no field to carry the range. So every text widget puts its caret at the end of the preedit (`TextInput` sets `preedit = at..caret` with the caret at the end). `set_ime_cursor_area` is fed that caret (`Session::caret_rect`), so with a multi-segment Japanese or Chinese conversion the candidate list sits at the end of the composition, not under the segment being converted. Moving the cursor inside the preedit shows nothing. No doc records this as a limit: the `Composition` docs and plan-desktop.md T14.8 do not mention the cursor.
- **Showing.** A window test that feeds `Ime::Preedit("あいう", Some((3,3)))` and then `Some((0,0))`. Want: `app.imeArea` / `Session::caret_rect` to differ between the two, at the first and second character. Today both answer the same rect at the end of the preedit. Headlessly: `TextInput::compose(Preedit)` has no way to place the caret inside the preedit (type-level).
- **Evidence.** Read lib.rs:3595-3606 (`Ime::Preedit(text, _) => slot.session.compose(Composition::Preedit(text))`), event.rs:159-166 (the `Composition` enum has no cursor), and input.rs:418-476 (the preedit range ends at the caret). A grep of docs/ found no record of the dropped cursor. Not run: Xephyr has no input method.
- **Skeptic.** lib.rs:3600 matches `Ime::Preedit(text, _)`, and fulgurite::event::Composition::Preedit (event.rs:159-166) carries only `&str`, so the cursor range winit supplies is dropped at the boundary and no widget can place its caret inside the preedit. Searching docs/ and the earlier reviews and plans for preedit together with cursor, caret or segment found no record of this as a limit or a finding. It is a reach shortfall for CJK input methods, not a crash, so S3.

**R-o-platform-3: `hot.shaders_refused` is one number that any window's backend install overwrites, so the reload bar can name the wrong cause.** S3, confirmed, shown by reading. `crates/fulgurite-winit/src/lib.rs:3477`.

- **Claim.** M99/T99.18 made `Hot::shaders_refused` decide the bar's header: `(None, Some(w)) if hot.shaders_refused > 0` gives WARNED ("reloaded — with warnings"), and otherwise RESET ("kept state that no longer fits has its boot value"). It is also what `app.reloads.shaders_refused` reports. Three paths assign it with no regard to the swap that wrote the warning: `swap_step` (2057), `open_window` (3477) and `move_off_lost_device` (3310). Two cases go wrong. (a) A swap refuses a shader, so the warning names `swatch` and the count is 1. Then a `Request::OpenWindow` opens a window whose program's shaders compile, or the GPU device is lost and the windows move to the software canvas (whose `set_shaders` refuses nothing). The count becomes 0, the header flips to RESET, and the bar tells the user that kept state was reset while its body names a refused shader. (b) A swap whose warning is a kept-state reset, followed by opening a window whose GPU backend refuses a shader. The header flips to WARNED, the body never names the shader (open's refusals go to the hook only), and `app.reloads` reports a count for a refusal the warning does not contain.
- **Showing.** Extend `just hot-window-drive`'s GPU leg. After the invalid-WGSL step (bar WARNED, count 1), open a second window with `Request::OpenWindow` (two-windows-style), or force the device-loss path. Want: header WARNED and count 1. Today: RESET and 0. A unit variant could feed the header choice from a per-swap record rather than the scalar.
- **Evidence.** Read lib.rs:1407-1414 (the bar's header match), 2048-2068 (the swap writes count and warning together), 3304-3311 and 3474-3481 (an install at open or device loss overwrites the count only). Not run: it needs a GPU hot window, and the shared GPU is in use by other reviewers.
- **Skeptic.** The bar's header (lib.rs:1410) chooses WARNED or RESET from hot.shaders_refused > 0. swap_step sets that count together with the warning (lib.rs:2057). The device-loss move (lib.rs:3310) and open_window (lib.rs:3477) overwrite the count alone. The comment at 3475 says 'Counted for app.reloads where a reloader exists; never the bar', but the count does decide the bar's header, so the code contradicts that comment. Both sequences the finding describes follow from the code as written. They need a hot window plus a second window or a lost GPU device, so this is a less common path. Not run.

**R-o-platform-4: An a11y action asks for a platform-style redraw, so it always presents and is never timed as input.** S4, confirmed, shown by reading. `crates/fulgurite-winit/src/lib.rs:2526`.

- **Claim.** The `UserEvent::A11y` arm calls `w.request_redraw()` directly, not `slot.ask_redraw()`/`ask_input_redraw`. So `own_redraw` stays false, `pacing::take_own` answers not-own, and `present_needed` presents whatever the damage, as it does for an Expose. Every screen-reader action that is routed but changes nothing (a Focus on the focused node, a SetValue to the current value) presents a frame, which M53/T53.4 removed for the window's own frames. `input_at` is not stamped either, so `app.perf`'s input latency never covers assistive-technology input. Every other input path stamps it.
- **Showing.** A live leg in `just a11y-drive`. Send the AT-SPI Focus action twice to the focused button. Want: `app.presents` unchanged by the second action. Today it goes up by one. Also check that `app.perf` reports an input latency for an AT Click.
- **Evidence.** Read lib.rs:2515-2530 (`if slot.session.a11y_action(..) { w.request_redraw() }`), windows.rs:331-336 (`ask_redraw` sets `own_redraw`), and pacing.rs:265 (`visible && (!own || forced || damage != None)`). Not run.
- **Skeptic.** The A11y arm calls w.request_redraw() directly (lib.rs:2526). Only Slot::ask_redraw (windows.rs:331) sets own_redraw, and present_needed (fulgurite pacing.rs:265) presents whenever own is false. Session::a11y_action (session.rs:1522) answers true for every in-table target whether or not anything changed, so every routed AT action presents a frame. The arm also never stamps input_at, while the Ime arm does (lib.rs:3604). This costs one present per screen-reader action and leaves a gap in app.perf, so S4 holds. Not run.

**R-o-platform-5: The window crate's manifest says the tray's size gate is red, but the results doc and CI say it passes.** S4, confirmed, shown by reading. `crates/fulgurite-winit/Cargo.toml:321`.

- **Claim.** The `tray` feature's comment says: 'Those are 2026-10-08's, over a default window that still linked the decoration stack. Over today's default the gate reads more and is red' (the same doc, 'K90c fires again'). The owner put the Adwaita stack back in the default set on 2026-11-20. docs/results-desktop-integration.md, 'K90c: the decorations return', records `just tray-symbols` at 3,281,768 B against the 3,300,000 B bound, passing. `tray-symbols` is in `check-extra`, which the green `just ci-verify` runs include. The comment sends a reader to the superseded section.
- **Showing.** `scripts/check_tray_symbols.sh` passes at fc924cb5 while the manifest says it is red. A doc-currency check that matches 'is red' claims against the latest K90c section would flag it.
- **Evidence.** Read Cargo.toml:300-330 and docs/results-desktop-integration.md:698-800. The 'decorations return' section (the owner's option 3) postdates 'nothing to recover' and records a pass. justfile:634 lists tray-symbols in check-extra.
- **Skeptic.** Cargo.toml:320-322 says the gate 'reads more and is red' and cites 'K90c fires again'. docs/results-desktop-integration.md 'K90c: the decorations return' records the owner's option 3, with a delta of 3,281,768 B against the 3,300,000 B bound, passing. AGENT.md's M92 entry says the same: D7 reversed, and the tray gate is back under its bound with the bound unchanged. tray-symbols is listed in check-extra (justfile:634). The manifest comment is stale doc drift.

### GPU

**R-o-gpu-1: The GPU glass blur's cost grows without limit as sigma grows; the canvas's does not, and the sweep's reason for leaving it out is false.** S3, confirmed, shown by a probe. `crates/fulgurite-wgpu/src/shader.wgsl:425`.

- **Claim.** The GPU blur pass loops `for i in -l..=r` over the full window and skips taps outside the capture. Neither `l` nor `r` is clamped to the capture's width or height, which is at most the surface's (lib.rs:2649-2667 passes `full_res_windows` as is). So the per-pixel cost is O(sigma) with no ceiling. The CPU search behind it (`software::full_res_windows`, which M98/T98.27 cached per blur value) is also linear in sigma and runs on the frame thread the first time a value is seen. The software canvas downsamples and uses running sums, so its cost does not depend on sigma. M98's plan §7 and `parity.rs`'s `COSTLY` list leave a blur of 1e9 out of the finite-odd-value sweep because "both backends do work in proportion". The canvas contradicts that: it is flat. Clamping l and r to the capture extent changes no pixel, because every tap past the capture is already skipped.
- **Showing.** Remove "Glass.material.blur = 1e9" from COSTLY in `finite_odd_values_agree_across_backends` (parity.rs:2582): the run does not finish, which is what the plan recorded. A count-based gate also goes red: assert that every KIND_BLUR quad's `params.z + params.w + 1` is at most its capture's width or height. Or run the probe and compare GPU time with canvas time at sigma 1e6.
- **Evidence.** Probe target/review-probes/r9-gpu/glassbig (release, RTX 4070 Vulkan), 320x240 with one 200x120 frosted panel. Canvas: 1.50 ms at sigma 40, 1.41 ms at 1e4, 1.36 ms at 1e6, 1.37 ms at 1e7, 3.31 ms at 1e12. GPU (draw plus readback): 1.44 ms at 40, 40.5 ms at 1e4, 3.52 s at 1e6. At 1e7 it was killed by `timeout 120`. CPU search alone (`glassbig search`): 5 us at 40, 15 ms at 1e6, 144 ms at 1e7, 13.8 s at 1e9; at 1e15 it did not finish in 20 s. Full-window glass at 1080p (`glassfull`), GPU against canvas per frame: sigma 12 1.3 ms vs 62 ms; 200 15.5 ms vs 61.6 ms; 1000 72.5 ms vs 63.7 ms; 3000 195.8 ms vs 66.8 ms. Past about sigma 1000 the GPU is slower than the software canvas. 0 bytes differed by more than 8 at every sigma, so the clamp is free.
- **Skeptic.** I read the code and it matches the finding. In shader.wgsl's KIND_BLUR case, the loop `for i in -l..=r` uses l and r from params.z and params.w. lib.rs:2649-2667 fills those straight from `glass_windows(m.blur)` (software::full_res_windows), with no clamp to the capture's src extent, so the cost per pixel grows with sigma. Every tap outside in.uv is already skipped, so clamping l and r to the capture's width or height cannot change a pixel. M98's plan §7 (lines 2341-2344) does record leaving blur 1e9 out of the sweep, as 'a cost, not a disagreement ... recorded here rather than filed'. Its reason, that 'both backends do work in proportion', is contradicted by the canvas's downsampled running sums (results-review-d06e7bec.md:526: blur cost is flat in sigma above about 5). That reasoning is the new part of the finding. The new part also includes the GPU being slower than the canvas from about sigma 1000 at 1080p, and that the clamp is free. I did not re-run the probe. Severity goes from S2 to S3: Material.blur is set in code, not from .lss, and the default sigma is 12. The cost is real only at unusual sigmas, although a very large one can stall the GPU for seconds.

**R-o-gpu-2: A glyph larger than the device's texture limit draws nothing on the GPU and resets and re-rasterises the glyph atlas every frame (a sibling of R-k-gpu-1).** S3, confirmed, shown by a probe. `crates/fulgurite-wgpu/src/lib.rs:2989`.

- **Claim.** `glyph_atlas.insert` answers `None` both when the atlas is full and when one bitmap can never fit any atlas. M97/T97.17 (R-k-gpu-1) took only the zero-size member out of that ambiguity. A bitmap wider or taller than `max_atlas` is still read as `Overflow::Glyph`: the atlas is reset, grown to the device limit, and then the frame gives up. That repeats on every frame, the run is dropped, and the other glyphs are rasterised again each time. The canvas draws such a glyph uncached (`GlyphCache::fill_miss`, then `draw_uncached`), so the two backends disagree. Below the limit, one large glyph that is mostly off-screen grows the atlas to its own power of two and keeps it.
- **Showing.** A hostile_seams.rs or parity.rs case: on `Gpu::headless_limited` with `max_texture_dimension_2d = 4096`, draw "8" at 6000 px. Assert that the GPU's ink matches the canvas's and that a second frame adds no resets or give-ups. It is red today.
- **Evidence.** Probe target/review-probes/r9-gpu/glassbig/src/bin/bigglyph.rs, pinned DejaVu Sans, 320x240. Size 300 at limit 4096: canvas ink 9054, GPU 9054, atlas 1024. Size 3000 at limit 4096: both 5453, atlas grown to 4096² (2 growths). Size 6000 at limit 4096: canvas ink 21812, GPU ink 0, give_ups 1, plus the 'did not fit the glyph atlas' line. Five more frames: resets 6, give_ups 6, 190 ms in all (about 38 ms a frame). Size 6000 at limit 8192: GPU 21812 again, atlas 8192² (64 MiB) for one digit on a 320x240 surface.
- **Skeptic.** I read lib.rs:2982-2999. Only `w == 0 || h == 0` is taken out of the ambiguity (T97.17). `glyph_atlas.insert(...)` returning None gives `Some(None) => return Err(Overflow::Glyph)`, whether the atlas is full or the bitmap can never fit at max_atlas. That sends the frame into the grow-and-reset path at 2374-2411. The canvas caps the size (`n > max_glyph`, glyphs.rs:166) and draws the glyph uncached, so the backends disagree. No earlier review or plan records an oversized glyph on the GPU. R-h-gpu-1 was about oversized images, and R-k-gpu-1 only about zero-size glyphs. The case is pathological: a glyph larger than the texture limit. S3 holds.

**R-o-gpu-3: A TextPaint whose coverage slice is shorter than w*h panics both backends; on the canvas, the glyph cache's own guard routes it into the panicking path.** S3, confirmed, shown by a probe. `crates/fulgurite-wgpu/src/lib.rs:3965`.

- **Claim.** `write_texture` slices `&data[..w*h*bpp]` with no length check, so a painter whose `coverage` passes fewer bytes than w*h panics the GPU renderer ('range end index 120 out of range for slice of length 119'). The canvas panics too, at software.rs:448 in `blit_glyph`: `GlyphCache::fill_miss` checks `cov.len() < n` and refuses to cache, which sends the glyph to `draw_uncached`, and that indexes past the slice. M97c's hostile-seam gate (`tests/hostile_seams.rs`) covers Empty, NoRows, NoColumns and Missing but not a short slice. `fulgurite-device/src/lib.rs:521` has the same call shape and was not checked.
- **Showing.** Add `Hole::Short` (answer the real (w, h) with the slice cut by one byte) to hostile_seams.rs's `Holey`. The existing run-draws-the-rest assertion panics on both backends today.
- **Evidence.** Probe target/review-probes/r9-gpu/glassbig/src/bin/shortcov.rs, a wrapper over the shell's painter that drops the last coverage byte. `shortcov gpu`: panicked at crates/fulgurite-wgpu/src/lib.rs:3965:14 'range end index 120 out of range for slice of length 119'. `shortcov cpu`: panicked at crates/fulgurite-shell/src/software.rs:448:25 'index out of bounds: the len is 119 but the index is 119'. The backtrace runs through Surface::blit_glyph < draw_uncached < draw_run.
- **Skeptic.** I read the code. write_texture (lib.rs:3965) slices `&data[..slot.w*slot.h*bpp]` with no length check. On the canvas, glyphs.rs:166 refuses to cache when `cov.len() < n` and counts the glyph as uncached. The uncached path then calls software.rs `blit_glyph`, which indexes `cov[row*gw+col]` bounded only by gw and gh. That contradicts its own rustdoc: 'the loop is bounded by the coverage's own size as well, so a placement whose box disagrees with its bitmap cannot index past it'. TextPaint::coverage's contract ('f(width, height, coverage), 8-bit, row-major') does not say the slice must be w*h bytes. The canvas's guard shows the code expects short slices, and then sends them into the path that panics. hostile_seams.rs has only Empty, NoRows, NoColumns and Missing. It needs a hostile or buggy third-party painter, so S3.

**R-o-gpu-4: The image atlas's quiet-shrink rule counts partial draws, so an image on screen the whole time is thrown out and re-uploaded every 120 frames.** S3, confirmed, shown by a probe. `crates/fulgurite-wgpu/src/lib.rs:2001`.

- **Claim.** `settle_image_atlas` (M95/T95.27) judges every draw. A partial draw that does not reach a large image (a caret, a spinner) counts as quiet, so after `IMAGE_QUIET` (120) such draws the atlas is remade at 1024² while the image is still on screen. The next damage that reaches the image grows the atlas back (`Overflow::ImageSide`) and uploads the image again. M98/T98.26 met exactly this for the glyph and path atlases and judged them only on whole-surface draws, with a gate (`partial_draws_over_a_corner_do_not_shrink_what_the_screen_shows`). The image atlas, the sibling, was not given the same rule. Frames stay correct; the cost is a texture rebuild and a re-upload once per quiet window.
- **Showing.** An image arm in atlas_shrink.rs: draw a 2100x1100 image whole, then 121 partial draws over a corner away from it, then one draw that reaches it. Assert image_shrinks == 0 and no extra upload. It is red today (1 shrink, 1 growth, 1 re-upload a round).
- **Evidence.** Probe target/review-probes/r9-gpu/glassbig/src/bin/imgquiet.rs, 1280x800, a 2100x1100 photo drawn once (atlas 4096², 1 upload). Each round is 121 caret-only `draw_regions`, then one 20x20 region over the photo. After 5 rounds: shrinks 5, growths 5, uploads 6, upload bytes 55,440,000, so each round rebuilt a 64 MiB Rgba8 texture and uploaded 9.24 MB again.
- **Skeptic.** I read settle_image_atlas (lib.rs:2001-2017). It is called after every draw (2263) and counts every draw whose `image_side_seen` fits a smaller edge as quiet, partial draws included. A partial draw that misses the image adds side 0, so after IMAGE_QUIET draws the atlas is remade smaller. settle_mask_atlases, beside it, returns early unless `drew_whole`. That is T98.26's rule, and plan §7 line 2288 states why: a partial draw neither counts nor ends the quiet run. The plan carried the rule from the image atlas to the mask atlases but did not carry the whole-surface condition back to the image atlas. No ledger entry covers it. Frames stay correct, and the cost is a texture rebuild and re-upload once per quiet window, so S3.

**R-o-gpu-5: A long, thin image sizes the square image atlas by its longest side: 5 MB of pixels holds 4 GiB of VRAM.** S3, confirmed, shown by a probe. `crates/fulgurite-wgpu/src/lib.rs:3866`.

- **Claim.** `image_edge` makes the image atlas a power-of-two square on the image's larger side. M92's review set R-g-gpu-7 aside as decided, judging from 16 to 64 MB for near-square images (1100 and 2100 px). A sprite strip or panorama gets the square of its long side: about 800x its own bytes. On a GPU with less memory, creating that texture is an out-of-memory error with no error scope. This crate's handler (lib.rs:1246) turns any uncaptured error into a permanent device loss for every window on the context. That last step is inferred from the code, not shown. Packing such an image as a slot whose width exceeds the atlas edge, or giving large images a texture of their own, removes the amplification.
- **Showing.** Draw a 20000x64 image and assert that `atlas_stats().image_size²·4` stays within a small factor of the image's bytes (e.g. 16x). It is red today at 838x. Or read nvidia-smi before and after, as the probe does.
- **Evidence.** Probe target/review-probes/r9-gpu/glassbig/src/bin/strip.rs on the RTX 4070. 1000x64 (256 KB): atlas 1024², VRAM 1136 to 1136 MiB. 5000x64 (1.28 MB): atlas 8192² = 256 MiB, VRAM to 1392 MiB. 10000x64 (2.56 MB): 16384² = 1 GiB, VRAM to 2160 MiB. 20000x64 (5.12 MB): 32768² = 4 GiB, VRAM 1136 to 5230 MiB. Not lost on this 12 GB card.
- **Skeptic.** image_edge (lib.rs:3866) is `IMAGE_ATLAS.max(side.next_power_of_two()).min(max)` on the larger side, so the atlas is a square on the long side. R-g-gpu-7 was set aside because the power-of-two square sizing is the mechanism T91.66 chose, with its costs stated for near-square images (1100 to 2048², 2100 to 4096²). Neither results-gpu.md nor that decision considers a long, thin image, where the square costs hundreds of times the image's own bytes. The finding is the decided mechanism's worst case, not a re-report, but it is close to known ground. Device loss on a smaller GPU is inferred from the code, not shown. S3.

**R-o-gpu-6: cache_bounds.rs (T98.16) silently skips a store whose field is not at the start of its own line: tuple structs, one-line structs, a same-line attribute.** S3, confirmed, shown by a probe. `tools/source-index/tests/cache_bounds.rs:124`.

- **Claim.** The scan finds stores from the syn index by declared type, as M98/T98.7 intended. It then finds each field's line with a text search: the line must start with `<name>:`. If none does, `let Some(ln) = ... else { continue }` drops the store without counting it. So a tuple-struct field (`struct Kept(Vec<Vec<u8>>)`, named "0"), a field written on the struct's own line (`struct S { grow: Vec<u8> }`), and a field after a same-line attribute (`#[allow(x)] grow: HashMap<..>`) are never checked. In the one-line case a later field with the same name elsewhere is checked in its place. The header's 'What it cannot see' list (statics, macro-written fields, truth of the bound) names none of these. It is the spelling-bound shape M98b set out to remove, moved from the type to the line lookup.
- **Showing.** In a scratch copy of the repo (crates/*/src plus tools/source-index), plant the three stores without a `bound:` line in crates/fulgurite-wgpu/src/lib.rs. `cargo test --test cache_bounds` stays green and the count does not move. A control plant in multi-line form goes red. Fixed, all three are listed with NO BOUND.
- **Evidence.** Probe target/review-probes/r9-gpu/scan (a copy of tools/source-index and every crates/*/src at fc924cb5). Baseline: ok, 95 stores. With `PlantTuple(Vec<Vec<u8>>)`, `PlantOneLine { grow_one_line: Vec<u8> }` and `#[allow(dead_code)] grow_attr: HashMap<u64, Vec<u8>>`: ok, still 95 stores, none named. With the control `PlantControl {\n grow_control: Vec<u8>,\n}` added: FAILED, 96 stores, ''PlantControl.grow_control' is a store kept across frames (Vec) with no `bound:` line'.
- **Skeptic.** I read cache_bounds.rs:121-128. The field's line is found by text: a trimmed line with an optional `pub`, `pub(crate)` or `pub(super)`, starting with `<id>:`. `let Some(ln) = ... else { continue };` then drops the store, and it is not counted in `n`. A tuple field (id "0") never matches. A one-line struct's field sits on the `struct` line, and the line search scans forward from it, so it can match a later field with the same name. A field after a same-line attribute, or behind `pub(in path)`, also never matches. The header's 'What it cannot see' list (statics, macro-written fields, whether the bound is true) names none of these. This is the spelling-bound shape M98/T98.7 set out to remove, now in the line lookup. I did not re-run the plant; the code reading alone settles it. No such store may exist today, so the gate passes stores rather than having wrongly passed one: S3.

### Agent, reload and macros

**R-o-agent-reload-macros-1: input.fill reports a correct U+2028/U+2029 fill into a TextArea as refused: the agent keeps its own line-break set.** S3, confirmed, shown by a probe. `crates/fulgurite-agent/src/lib.rs:483`.

- **Claim.** `fill_value` turns only `\r\n` and `\r` into `\n`, and `fill_events` sends Enter only for `\r` and `\n`. The widgets follow `fulgurite::text::ends_line` (M98/T98.6): a TextArea stores a typed U+2028 or U+2029 as `\n`. So a fill of "one\u{2028}two" leaves the area holding the correct "one\ntwo", but the read-back compares it with "one\u{2028}two" and answers -32602 'that control did not accept the text'. A drive or `TestApp::fill` then fails on a field that worked. The scan meant to hold every line-break literal to the predicate (`tools/source-index/tests/line_breaks.rs`, DIR = crates/fulgurite-widgets/src) never reads the agent crate, so this sibling of R-m-widgets-text-1 passes it. M98's one-predicate fix did not reach the agent.
- **Showing.** Probe test `r9_fill_with_a_line_separator`, appended to a copy of `crates/fulgurite-agent/tests/input.rs` (FormHost, `#area`): it goes red if the reply is asserted error-free. Or widen `line_breaks.rs`'s DIR to include `crates/fulgurite-agent/src`: it would flag `fill_events` and `fill_value`, which carry no `// line-break:` reason.
- **Evidence.** target/review-probes/r9-agent-reload-macros/fillprobe/tests/input.rs, run with `cargo test --test input r9_`. For U+2028 and U+2029 the area holds "one\ntwo" and the reply is {code:-32602, got:"one\ntwo", wanted:"one two"}. For U+0085, VT and FF the field drops the character and the fill is refused, which is consistent with typing refusing control characters.
- **Skeptic.** I re-ran the reviewer's probe (target/review-probes/r9-agent-reload-macros/fillprobe, `cargo test --test input r9_`). For U+2028 and U+2029 the area ends up holding "one\ntwo", and the reply is -32602 with got "one\ntwo" and wanted "one<sep>two". In crates/fulgurite-agent/src/lib.rs, `fill_value` (lib.rs:483) normalises only \r\n and \r, and `fill_events` (lib.rs:464) sends Enter only for \r and \n. Both ignore `fulgurite::text::ends_line`, which the widgets follow since M98/T98.6. So a fill the field accepted correctly is reported as refused. None of the M91 to M99 records mention the agent's fill and these separators. The R-close-9/T91.87 records cover only \n. Severity stays at S3: it is a false refusal on uncommon input, and nothing is lost.

**R-o-agent-reload-macros-2: input.fill with a line break into a single-line field presses Enter (submits) before refusing.** S3, confirmed, shown by a probe. `crates/fulgurite-agent/src/lib.rs:464`.

- **Claim.** `fill_events` sends every `\n` or `\r` as an Enter press and release, whatever the target. A TextInput treats Enter as submit (`submitted = true`, M57/B15) and does not consume it, so the Enter also bubbles to ancestors: a combobox chooses its highlighted row, and an Enter handler or accelerator runs. The fill's own check runs only afterwards and answers 'did not accept the text', so the agent reports a refusal after the side effect has already happened. The method's own comment says a fill that misses its target is destructive and should be refused before acting, and `input.paste` (M94) keeps no line break for a single-line field. Fill is the remaining path that presses Enter in a single-line field.
- **Showing.** Probe test `r9_fill_with_a_newline_into_a_single_line_field` (FormHost `#name`, text "ab\ncd"): assert `take_submitted()` is false, or that the refusal comes before any event is queued. It is red at fc924cb5.
- **Evidence.** Same probe crate. Output: `R9 name "abcd"; submitted true; reply error = {code:-32602, got:"abcd", wanted:"ab\ncd"}`.
- **Skeptic.** I re-ran the probe on FormHost `#name` with the text "ab\ncd". The field holds "abcd", `take_submitted()` returns true, and the reply is -32602 "did not accept the text". `fill_events` turns every \n or \r into an Enter press and release whatever the target, and the read-back check only runs after `feed` has already pumped the events (lib.rs:1510-1565). So the submit happens before the refusal. Paste does not do this: `Host::paste_as_typing` (fulgurite-shell lib.rs, M94/T94.7) turns a newline into Enter only for a node that takes text, so it differs from fill here. This is not recorded anywhere. Severity stays at S3: it needs an agent to send a line break to a single-line field, but the side effect is real and happens before the refusal.

**R-o-agent-reload-macros-3: TestApp::expect_visible passes a node clipped out of its scroller.** S3, confirmed, shown by a probe. `crates/fulgurite-agent/src/harness.rs:375`.

- **Claim.** `expect_visible` is documented as 'Assert a node is on screen and has area'. It checks only that `ui.resolve`'s bounds have area and lie inside the window viewport. A node a ScrollView has clipped (below or above the scroller's box, inside the window) passes, although `ui.explain` reports it unreachable and nothing of it is painted. This is the M16/T16.7 'setup silently did not happen' shape that the method's doc says it exists to catch, moved from the window edge to a scroller edge. `examples/counter-window/src/headless.rs` relies on it.
- **Showing.** Probe test `r9_expect_visible_passes_a_node_below_its_scroller`: ScrolledHost with the ScrollView fixed at 60 px in a 200x200 layout. `expect_visible("#bottom", (200,200))` returns Ok while `ui.explain` answers reachable:false. It goes red once `expect_visible` also requires the centre to be reachable, or intersects the clip chain.
- **Evidence.** Probe output: `R9b scroller box y 0..60; #bottom bounds Some([0.0, 115.2, 48.0, 131.2]); explain reachable false; expect_visible -> Ok(())`.
- **Skeptic.** I re-ran `r9_expect_visible_passes_a_node_below_its_scroller`. The scroller's box spans y 0..60 and `#bottom`'s bounds are [0,115.2,48,131.2]. `ui.explain` answers reachable:false, yet `expect_visible` returns Ok(()). `expect_visible` (harness.rs:375-397) checks only area and the window viewport. Its rustdoc cites the M16/T16.7 failure, where a node sat outside its *parent* (x=256 in a 300 px window, i.e. inside the window), and this check cannot catch that case either. No earlier review records it. Severity stays at S3: this is a harness assertion that proves less than its doc claims, and its one in-tree caller (examples/counter-window/src/headless.rs:135) has no scroller, so no load-bearing gate is affected today.

**R-o-agent-reload-macros-4: Recording export and replay disagree on a window step: replay refuses it by name, export emits it as an ordinary step.** S4, confirmed, shown by reading. `crates/fulgurite-agent/src/session.rs:330`.

- **Claim.** Since M99/T99.6, `Recording::note` keeps `MethodClass::WindowStep` calls (`app.close`, `app.quit`), and `replay` refuses them as `ReplayError::WindowOnly`. `export_fn` has no such branch. For a recorded `app.quit` it emits `agent.dispatch_input(... "app.quit" ...)` followed by `assert!(r.get("error").is_none(), "step N (`app.quit`) failed")`. `dispatch_input` answers every window method with -32601, so the exported test fails with a generic 'failed' rather than the refusal by name that replay gives. Any session a drive ends with `app.quit` therefore exports as a test that cannot pass.
- **Showing.** In `tests/session.rs`: note `input.click` and then `app.quit` (reply ok), export with `export_fn`, include the result and run it. It panics at the app.quit step, while `replay` on the same recording returns `WindowOnly`.
- **Evidence.** Code reading only. `export_fn`'s loop over `self.calls` has no `method_class` check (session.rs ~330-365), and `dispatch_input` refuses `WindowQuery`/`WindowStep` with METHOD_NOT_FOUND (lib.rs ~916-928).
- **Skeptic.** I confirmed this by reading the code. `Recording::note` keeps `WindowStep` calls (session.rs:261), and `replay` refuses them as `WindowOnly` (session.rs:302-303). `export_fn` (session.rs:361-389) has no `method_class` branch, so for an `app.quit` recorded with no error it emits `assert!(r.get("error").is_none(), ...)`, and `dispatch_input` answers window methods with METHOD_NOT_FOUND. The exported test therefore fails with a generic message, while replay refuses the step by name. The M99 plan does not mention export for window steps. Severity is S4: `Recording::note` and `export_fn` have no production callers (only tests in crates/fulgurite-agent/tests), and the failure is loud rather than a silent pass.

### Tests and gates

**R-o-gates-1: case_fold scan passes a UFCS or function-pointer case fold, the exact spellings the source index was built to see.** S3, confirmed, shown by a probe. `tools/source-index/tests/case_fold.rs:31`.

- **Claim.** The scan keeps only CallKind::Method calls whose name is one of the five fold methods. A fold written as a path call (`str::to_ascii_lowercase(label)`, `char::to_lowercase(c)`) is recorded by the index as CallKind::Path and dropped by the filter. A fold passed as a function pointer (`.flat_map(char::to_lowercase)`, the usual way to write a Unicode fold) is a path expression, not a call, and the index records it nowhere. Both are search comparisons that bypass `same_fold`, the R-m-widgets-other-3 defect shape, and both pass. The index exists because R7 §3 A found scans passing UFCS spellings. This scan's 'What it cannot see' lists only hand-written folds and macro-emitted calls, so the gap is not documented.
- **Showing.** Copy the scan with DIR pointed at a fixture holding `same_fold` plus `str::to_ascii_lowercase(label).contains(&str::to_ascii_lowercase(q))` and `label.chars().flat_map(char::to_lowercase)`. It must go red; it stays green. Control: rewrite one fold as `label.to_ascii_lowercase()` and the same copy goes red by name.
- **Evidence.** Probe target/review-probes/r9-gates/probe/tests/case_fold.rs, fixture target/review-probes/r9-gates/fx/fold/choose.rs. Planted run: 'case-fold: 1 sites, 1 in same_fold (floor 1), 0 without a reason (bound 0)', test ok. Three unreasoned folds were invisible. Control (method-call spelling): '2 sites ... 1 without a reason', FAILED with 'choose.rs:4 `to_ascii_lowercase` in filter: a case fold that is not `same_fold`'.
- **Skeptic.** case_fold.rs:31 filters on c.kind == CallKind::Method, so path calls (`str::to_ascii_lowercase(x)`) and function-pointer uses (`flat_map(char::to_lowercase)`) are never sites. The header says only method calls are read but lists only hand-written folds and macro calls under 'What it cannot see'. This is the R7 §3 A UFCS shape the index was built for. The probe files are present. It is not in M98's or M99's records. Latent: no such site exists today.

**R-o-gates-2: frame_take passes a kept buffer dropped by plain assignment, and a drain-collect written as UFCS.** S3, confirmed, shown by a probe. `tools/source-index/tests/frame_take.rs:258`.

- **Claim.** The scan counts a take only through mem::take/replace/swap, Option::take, a method `.drain(..)…collect()`, `.split_off`, or a workspace callee. Two shapes that free a kept buffer every frame pass. (1) `self.pending = Vec::new();` with no take before it. `visit_expr_assign` records this only as a put-back. The header names this very assignment as R7's finding ('a put-back it accepted that frees all the same'), and it fixed only the take-then-put-back case. (2) `Vec::drain(&mut self.other, ..).collect()`. The UFCS drain is a path call, so the collect-chain walk, which follows only MethodCall receivers, never sees it, and it is counted as a `&mut` handed to an external function ('unseen'). Neither shape is in the scan's 'What it cannot see' list.
- **Showing.** Run the scan over a fixture crate `crates/fulgurite/src/lib.rs` holding `fn deliver(&mut self){ …; self.pending = Vec::new(); }` and `fn handoff(&mut self)->Vec<u32>{ Vec::drain(&mut self.other, ..).collect() }`. It must go red; it stays green. Control: `self.other.drain(..).collect()` goes red.
- **Evidence.** Probe target/review-probes/r9-gates/probe/tests/frame_take.rs (root and dirs repointed), fixture target/review-probes/r9-gates/fx/ft/crates/fulgurite/src/lib.rs. Planted run: 'frame-take: 6 takes of a declared buffer (6 put back or said why) ... 12 `&mut` buffers handed to a function (11 ... in place, 1 to external ones, unseen)', test ok. Control run with the method-call drain: '7 takes', FAILED with 'lib.rs:21 `real` takes `self . other` (drain(..).collect()) and never puts back'. The behavioural backstop is alloc_gate.rs, so the risk is a scan claim, not a shipped leak.
- **Skeptic.** visit_expr_assign (frame_take.rs:258) records every assignment as a put-back and never as a take. So `self.pending = Vec::new()` with no take before it is not counted, although the header names that very assignment as a buffer freed. The UFCS `Vec::drain(&mut x, ..)` is a path call, and the collect walk does not follow it. Neither shape is in the 'cannot see' list. The probe and control match the claim. alloc_gate.rs is the behavioural backstop, so this is S3.

**R-o-gates-3: diagnostic_lines treats shipped code under `cfg(not(test))` or `cfg(any(feature = "hot", test))` as test code and skips its prints.** S3, confirmed, shown by a probe. `tools/source-index/tests/diagnostic_lines.rs:42`.

- **Claim.** `is_test` returns true for any `cfg` whose tokens contain the identifier `test` anywhere. So `#[cfg(not(test))]` (code that always ships) and `#[cfg(any(feature = "hot", test))]` (code that ships in every hot build; `relend` in fulgurite-winit/src/lib.rs:3979 is one) are marked as test ranges, and an `eprintln!` inside either bypasses `Program::on_diagnostic` unseen. line_breaks.rs:112 has the same defect, worse: `to_string().contains("test")` also matches `feature = "test-hooks"` and any cfg string that contains 'test'. The doc promises 'a cfg naming the test predicate, not a feature such as test-hooks', but it does not mean a cfg that is true outside tests. Neither scan has a print or line-break site in such a block at this commit, so this is a latent blind spot.
- **Showing.** A fixture `#[cfg(not(test))] pub fn f(){ eprintln!(".."); }`, and the same under `#[cfg(any(feature = "hot", test))]`, spaced so that no `// stderr:` reason is within four lines. It must go red with both named; it stays green. Control: remove the two cfg lines and it goes red on both. For line_breaks, `#[cfg(not(test))] fn single_line(s:&str)->bool{ !s.contains('\n') }` stays green.
- **Evidence.** Probe target/review-probes/r9-gates/probe/tests/diagnostic_lines.rs, fixture target/review-probes/r9-gates/fx/diag/program.rs. Planted run: green, with the shipped prints counted as '3 print(s) in test code skipped'. Control (cfgs removed): '3 sites outside tests, 2 without a reason (bound 0)', FAILED at program.rs:10 and :16. line_breaks probe (fx/lb/field.rs): green planted; with the cfg removed, FAILED 'field.rs:19 '\n' in `single_line` -- NO REASON'. The first control also showed that the 4-line reason window lets one site's `// stderr:` reason excuse a different print just below it.
- **Skeptic.** diagnostic_lines.rs's `is_test` returns true for any `test` ident anywhere in a cfg, so `not(test)` and `any(feature="hot", test)` count as test code. line_breaks.rs:112 uses `to_string().contains("test")`, which also matches `"test-hooks"`. Its sibling's doc explicitly disclaims that case. Both are latent: there is no site at this commit.

**R-o-gates-4: line_breaks scan does not see byte literals (b'\n', b"..\n").** S3, confirmed, shown by a probe. `tools/source-index/tests/line_breaks.rs:80`.

- **Claim.** `Sites::holds` matches only `syn::Lit::Char` and `syn::Lit::Str`. A widget that finds a line end with `s.as_bytes().iter().position(|&c| c == b'\n')` reads a different set of lines than the measurer lays out (no U+2028, U+0085, VT or FF), which is the R-m-widgets-text-1 defect. That site is a Lit::Byte and is never a site. The header claims the scan covers 'any literal ... that is or holds an ends_line character', and its blind-spot list names only run-time-computed breaks.
- **Showing.** A fixture function `first_line` slicing at `b.iter().position(|&c| c == b'\n')` with no `// line-break:` reason must go red; it stays green, as the probe shows. Fix: treat Lit::Byte and Lit::ByteStr holding 0x0A, 0x0B, 0x0C or 0x0D as sites.
- **Evidence.** Probe target/review-probes/r9-gates/probe/tests/line_breaks.rs over target/review-probes/r9-gates/fx/lb/field.rs: 'line-breaks: 20 sites ... 1 functions say why', test ok. `first_line` (b'\n', no reason) is not listed among the sites.
- **Skeptic.** Sites::holds in line_breaks.rs matches only Lit::Char and Lit::Str. Lit::Byte and Lit::ByteStr (b'\n', b"\r\n") are never sites, which contradicts the header's 'any literal' claim. The probe fixture is present.

**R-o-gates-5: damage_covers family (b) has no bound on whether its steps landed.** S3, plausible, shown by reading. `crates/fulgurite-shell/tests/damage_covers.rs:690`.

- **Claim.** Family (a) asserts, per property, that some step changed pixels ('bound >= 1'). Family (b) asserts only that missed pixels are zero. There is no floor on how many event steps changed any pixel, on how many nodes reached the key/text steps (they run only `if g.s.host.input.focus == Some(i)` after `Action::Focus`), or on how many nodes had a box (`let Some((x, y)) = g.centre(i) else { continue }`). The printed line reports nodes selected and total steps, not steps that changed pixels or nodes focused. So a regression that stops `Action::Focus` from focusing silently removes every Key, Text and Tab step from the gate, and one that misroutes pointer events leaves every pointer step changing nothing. Either way the gate stays green: the 'setup silently did not happen' shape. Separately, `event_steps` maps each `EventKind` only to a group string, and each group sends a hand-written event list, so a new kind decided `Ok("window")` compiles and is never sent. The header's 'every EventKind decided by an exhaustive match' is weaker than event_matrix.rs's per-kind rows.
- **Showing.** Injection: make `Action::Focus` a no-op in the host's action dispatch, or replace the focus condition with `false`. events_scale_1_a, events_scale_1_b, events_scale_2_a and events_scale_2_b all stay green. Fix: print and bound, per family (b) chunk, 'nodes focused' and 'steps that changed pixels' (each >= 1, or per kind as family (a) does), and derive each group's events from the kinds that map to it.
- **Evidence.** Read only: damage_covers.rs lines 690-790 (events_at) and verdict(). Only (a) has the `changed == 0` refusal (line ~575). Not run: building fulgurite-shell's test closure was judged too heavy for a shared machine.
- **Skeptic.** Confirmed on a reading of the code. The Key, Tab and Text steps run only when `g.s.host.input.focus == Some(i)` after Action:Focus, and nodes with no centre are skipped by `continue`. verdict() for (b) has no floor on changed pixels and fails only on misses. Only (a) bounds `changed`, at lines 577-580. The println prints nodes and steps but not how many nodes were focused or how many steps changed pixels. So an Action::Focus regression would silently drop every key step from (b). The separate chain test bounds Tabs >= 20, but that reaches focus through Tab, not Action::Focus. The injection was not run (demonstrated=false), so this stays plausible. The second part, a new EventKind mapped to an existing group and never sent, is weaker. A new kind must still be decided by the exhaustive match, though the group's event list is hand-written.

### Embedded claims, docs and goals

**R-o-embedded-docs-goals-1: Option<W> is priced at 0 B a level by the stack model but costs 20 B; at depth 14 a cold frame runs over tree_stack_bytes, and no `just stack` series contains Option or Either.** S3, confirmed, shown by a probe. `crates/fulgurite/src/hatch.rs:47`.

- **Claim.** `impl Widget for Option<W>` declares `const STACK: usize = W::STACK`. That means an Option level adds nothing, which contradicts `Widget::STACK`'s own rustdoc: "a hand-written container adds WRAPPER_STACK_BYTES to its children's". Measured under qemu, a derived column holding `{a: Label, inner: Option<next>, b: Label}` grows 380 B a level, against the model's 360 (288 + 3x24). The 20 B a level is unmodelled, so headroom shrinks with depth: 176 B at depth 4, 56 B at 10, -24 B at 14. At depth 14 the measured cold frame (5,456 B) exceeds `tree_stack_bytes` (5,432 B). An `assert_stack_budget!(T14, 5432)` therefore compiles for a tree that uses more than it allows. desc.rs says every swept tree measures at or under the model, but M98/T98.24's sweep (fwq.rs: twelve series) and the measured-container list in docs/results-embedded.md ('The stack model per derived type') contain neither `Option` nor `Either`. Both are hand-written containers in the core's leaf tier, so neither the model nor the 4c slope gate can see them. Either is mispriced the other way, by about 190 B a level: an Either-nested column uses 4,656 B at depth 21 against a model of 7,448. So a 4 KB `assert_stack_budget!` refuses such a tree at about depth 9, when it uses about 2.4 KB. Inside the 4 KB row the Option tree still fits (depth 10: 3,936 B measured, 3,992 modelled), so this is S3, not a budget breach.
- **Showing.** Add an `Option` series to fixtures/embedded/src/bin/fwq.rs, a column `{a: Label, inner: Option<Tn-1>, b: Label}` with the inner field built `Some`. Read through scripts/check_stack.sh, that series fails at depth 14 (measured over model) and its 4c slope fit fails (380 against 360). An `Either<inner, Label>` series shows the over-pricing. Fix: `const STACK = WRAPPER_STACK_BYTES + W::STACK`, or a measured Option term.
- **Evidence.** Probe target/review-probes/r9-embedded-docs-goals/stackprobe/src/main.rs: its own crate on the size profile (opt z, fat LTO, cgu 1, abort, strip=false), linked with fixtures/embedded/fwq.ld and sharing fixtures/embedded/src/qemu.rs. Run under qemu-system-arm -M mps2-an386; calibration read 2,032 B, the same as fwq. Control column {Label, inner, Label}: d4 1616 / model 1832, d10 3776 / 3992, d12 4416 / 4712 (room 216-296, matching fwq's col3/row3). Option series: d4 1656/1832 (176), d6 2416/2552 (136), d8 3176/3272 (96), d10 3936/3992 (56), d12 4696/4712 (16), **d14 5456/5432 (-24)**, d16 6136/6152 (16). Either series: d5 1664/2136, d9 2432/3464, d13 3200/4792, d17 3968/6120, d21 4656/7448. Two shapes did not move the model, for comparison: `fuse` columns (fuse3 d16 5856/6152; fuse1 d16 5144/5528), and siblings of a TextInput type used once per level, which matched the control exactly. Leaf frames did not scale with `InlineText<3000>` against `<16>` (880 B both).
- **Skeptic.** hatch.rs:47 declares `const STACK: usize = W::STACK` for Option<W>, while Either (hatch.rs:317), the other wrappers (hatch.rs:610, repeat.rs:608) and Widget::STACK's own rustdoc (widget.rs:804-806: 'a hand-written container adds WRAPPER_STACK_BYTES to its children's') add a wrapper term. Option has a hand-written Node layout of its own, so its frame is not free, and the model prices it at 0. Neither the M98 nor the M99 plan, nor results-embedded.md, records Option as a modelled or exempted shape. The reviewer's qemu probe (target/review-probes/r9-embedded-docs-goals/stackprobe) exists and reads -24 B of headroom at depth 14. I did not re-run it. The shortfall is small and grows slowly, and inside the 4 KB budget the tree still fits. Either's over-pricing is the conservative direction, so it costs headroom and is not a safety breach. S3 stands.

**R-o-embedded-docs-goals-2: book/src/index.md says every snippet is included from a file in the repository; 18 are written inline.** S4, confirmed, shown by a probe. `book/src/index.md:20`.

- **Claim.** index.md says: "Every snippet in these pages is included from a file in the repository that the build compiles and the test suite runs, so a chapter cannot describe an API the code no longer has." Eighteen ```rust blocks in seven chapters have no {{#include}}: layout.md 5, text.md 4, styling.md 4, containers.md 2, and hot-reload.md, custom-widget.md and overlays.md one each. AGENT.md's book rule 2 explicitly allows executed teaching snippets written in the chapter, so the first page states a stronger guarantee than the book keeps. Those snippets are compiled by `just book`, but they are not 'included from a file in the repository'.
- **Showing.** A scan of book/src/*.md for ```rust blocks without {{#include}} returns 18. The sentence should say 'included or executed', or a static check should hold the claim.
- **Evidence.** Ran a python3 regex over book/src/*.md and got 18: {'layout.md': 5, 'hot-reload.md': 1, 'custom-widget.md': 1, 'overlays.md': 1, 'text.md': 4, 'containers.md': 2, 'styling.md': 4}.
- **Skeptic.** book/src/index.md lines 18-20 do say that every snippet is included from a file in the repository. AGENT.md's book rule 2 explicitly allows executed snippets written in the chapter, and the reviewer counted 18 of them. The sentence states a stronger guarantee than the book keeps, though the inline snippets are still compiled and run by `just book`, so the practical risk is nil. S4 doc drift.

**R-o-embedded-docs-goals-3: results-competitive.md §8 says in one bullet that the owner confirmed the CPU change and in another that the owner has not.** S4, confirmed, shown by a probe. `docs/results-competitive.md:984`.

- **Claim.** In §8's 'Reading it', the bullet at line 965 says: "The owner confirmed on 2026-11-22 that the CPU was replaced a few days before, so every figure from 2026-11-18 on is the i9-14900K's and every earlier one the i9-13900KF's." The bullet at line 984 (R-g-close-14) says: "when it changed from the i9-13900KF the older documents name is not known, and the owner has not confirmed it". The method section (line 67) still names the i9-13900KF as the machine. A reader of the section that calls itself 'the one to quote' cannot tell which machine produced which ratio.
- **Showing.** grep -n 'owner confirmed on 2026-11-22\|has not confirmed it' docs/results-competitive.md returns both statements inside the same section.
- **Evidence.** grep output: lines 965-969 and 984-986 of docs/results-competitive.md, and line 67, which still says 'Machine. i9-13900KF'.
- **Skeptic.** In docs/results-competitive.md §8, the bullet at about line 965 says the owner confirmed the CPU replacement on 2026-11-22. The R-g-close-14 bullet at about line 984 says the owner has not confirmed it, and line 67 still names the i9-13900KF. The M92 ledger (plan-goal-fixes-d06e7bec.md:4460) also says 'not confirmed', so the newer confirmation was added without retiring the older statement. This is a real internal contradiction in the section meant to be quoted, but it is a nit.

## 5. The critic

**R-o-critic-1: past nine clip scopes, the canvas and the device band clip a closed scope's sibling away; the GPU does not.** S3, confirmed by the coordinator's re-run (no skeptic).
- **Severity:** S3. It would be S2 if a shipped tree reaches 10 clipping levels; I did not count the showcase's depth.
- **Where:** `crates/fulgurite/src/raster.rs:308-332` (`ClipStack::push`/`pop`, `MAX_CLIPS = 9`), against `crates/fulgurite-wgpu/src/lib.rs:563,2878-2885` (an exact `Vec<Rect>`).
- **What happens:**
  - Past the slots, `ClipStack` folds every deeper scope into one intersection.
  - `pop` only decrements `deep` and never restores the fold.
  - So once two folded scopes are open and the inner one closes, everything drawn afterwards in the outer one stays clipped to the inner one's rect.
  - The rustdoc calls this "the conservative direction: it draws less, never more". In practice it means a whole sibling subtree vanishes on the canvas, and on `fulgurite-device`'s `Band` (same type).
  - The GPU keeps an unbounded exact stack and draws it.
- **Contradicted claims:** backend parity, and the claim that "a tree painted straight into a band must draw what the same tree draws through a list and a canvas" holds only on the canvas side.
- **Gates:** `gpu-parity`, `device/tests/parity.rs` and `clip_test.rs` hold no list deeper than nine clips. `grep MAX_CLIPS|ClipStack crates/*/tests` finds nothing.
- **Demonstrated:** yes. Probe: `/mnt/Utvikling-linux/fulgurite/target/review-probes/r9-critic/deepclip/src/main.rs`, on the shell `Canvas` at 64×64.
  - Setup: `outer` full-window clips, then scope A (the full window), then scope B ([0,0,8,8]) holding an 8×8 rect, then close B, then a 32×32 rect inside A.
  - Output: 1088 px inked at outer = 0, 6 and 7 (A at depth ≤ 8). It drops to **64 px** at outer = 8, 9 and 12 (A at depth 9, B at 10 or deeper). The sibling's 1,024 px are gone.
- **What would go red:**
  - That probe as a `clip_test.rs` case asserting 1088 at outer = 8.
  - The same list through `gpu-parity` or the device parity test: GPU 1088 against canvas 64.
- **Fix direction:** keep the intersection per deep level. The alternative is to state the limit as a cross-backend difference and make the GPU fold the same way.

### What nobody read

**Files nobody read.** These are in no reviewer's "covered" or "not covered" list.
- **Core (`crates/fulgurite/src`):**
  - `raster.rs`'s `ClipStack` and `clipped`. They are shared by the canvas, `fulgurite-device`'s `Band` and the journal's `ClipContext`. The defect found below, R-o-critic-1, is here.
  - `gesture.rs` (`Touches`, `Pinch`, `LongPress`), `drag.rs`, `anim.rs`, `pacing.rs`, `inbox.rs`, `spawn.rs`, `bind.rs`, `i18n.rs`, `inline.rs`, `num.rs` and `menu.rs`. Together that is about 4,000 lines.
  - `ucd.rs` and `scripts/gen_ucd.py`. These are generated `default_ignorable` tables that M99/T99.11 made load-bearing, and nobody checked them against the pinned UCD.
  - `wire.rs`. I skimmed it: every `Cmd` variant is encoded, and the decoder checks lengths and ranges. Nobody fuzzed it.
- **Mobile.** `fulgurite-device` past `Band`'s paint paths, `examples/mobile`, and touch promotion (`driver.rs::promote_touch`) on a real touch stream were judged by nobody. The mobile goal got no verdict. Android was not run, and the consumer rows were not re-measured after M93–M99 (Android had 4.7 KB of headroom at M92).
- **Speed goal.** No reviewer re-ran a bench, `just compare` or `compare-embedded` at fc924cb5. Every speed claim is carried from earlier records.
- **`fulgurite-reload` internals.** The `Reloader` and the `Fonts` vtable crossing were not probed. The stamp-mismatch swap, the panic-in-boot swap and the GPU swap's shader refusal were never driven.
- **Gates nobody ran.** `damage_covers`, `consumers_marked`, `glass_parity`, `device_lost`, `check_lss_parity.sh`, the stack-model gate, the renderer churn least-squares gates, and the live launch-identity checks were all read only. In particular, nobody injected a fault into M99a's two headline gates, `damage_covers.rs` and `Painter::elides_children` signing.
- **Agent routing.** About 1,000 lines of `answer_agent` routing in `fulgurite-winit/src/lib.rs` (2780–3250) went unread. So did serve_requests' clipboard and screenshot answers.
- **Seams that fall between two reviewers:**
  - **Canvas vs GPU at clip depth** (core × shell × gpu). This is R-o-critic-1.
  - **The contrast walk vs what the canvas inks.** `contrast.rs` keeps an exact `Vec<Rect>` clip stack, so past the fold described in R-o-critic-1 it judges ink the canvas never draws.
  - **The journal's `ClipContext` folding past `CLIP_SLOTS` vs `damage_covers`.** None of `damage_covers`' families is deeper than nine clips.
  - **The agent audit's probe vs `Selectable`'s ellipsis on copy.** It was suspected and not shown.
  - **A dismissing press vs pointer capture** (`pass.rs::overlaid`, raised by core-frame). I read it. The swallow arm for `PointerUp`/`PointerCancel` returns before `dispatch_at`, so `input.capture` is never ended and the capture holder never hears the release. The pointer moves that follow still go to the old holder until the next press.
    - The window can only produce the needed "two Left downs without an up" in two ways: a touch and a mouse at once, or a release that winit lost.
    - `promote_touch` drives the pointer from the primary touch only, and secondary buttons take `secondary()`.
    - I did not demonstrate it, so it is not filed. A Host probe would show it: a Slider pressed, an overlay opened, a second down outside the overlay, an up, then a move.
  - **Live `.lss` vs `@fills`/`@media`.** This is a known open item and I did not re-check it.
- **Line breaks.** `shell/src/text.rs::ends_in_break` spells the seven line-break characters out as a literal instead of calling `fulgurite::text::ends_line`. The set agrees today. The `line_breaks` scan only reads `crates/fulgurite-widgets/src`, so a change to the predicate would not be carried there. This is drift risk, not a defect.

## 6. Recommended next steps and owner decisions

The synthesis's recommendation, kept as written; M100's plan owns the questions as asked. Its Q1 (file R-o-critic-1 before a skeptic reproduces it?) is settled by the coordinator's re-run above.

The owner queued M100 after this review: it is planned and its questions asked, with no building without the owner's go. T98.30 option C, a `TextArea` that owns reused buffers under `font_heap.rs`'s 1 MiB bound, is already an M100 task. The milestones below are proposed groups for **M100, base `fc924cb5`**. They use the usual protocol: every finding is shown red before its fix, every sibling sweep is an assertion over a mechanically enumerated family shown red on a planted member, and each group closes on its own `just ci-verify`.

#### M100a: routing, reach and placement (first)
- **Closes:**
  - The five S2s: R-o-core-frame-1, R-o-widgets-text-1, -text-2, R-o-widgets-other-1 and -other-2.
  - Their family siblings: R-o-widgets-other-3, R-o-widgets-text-4, R-o-platform-1, R-o-agent-reload-macros-1 and -2.
  - R-o-critic-1, once a skeptic has reproduced it.
- **Gates that come with the fixes:**
  - A matrix column for "focus inside a modal, top overlay non-modal and non-consuming", run for every focus walk, not only Tab.
  - `a11y_follows_keys` opens every catalogue popup (Expand, ContextRequest, MenuBar Down) and judges the whole frame's paint.
  - `wrapper_contract`'s one-node branch judges spans against the node's own width, and RichText is listed.
  - A bidi sweep requiring the caret within 1 px of paint.
  - A clip test deeper than `MAX_CLIPS` through `gpu-parity` and the device parity test.
  - The `line_breaks` scan reads `crates/fulgurite-agent/src` and `shell/src/text.rs`.
  - An is-boundary assertion after every insert, paste and compose.
- **Depends on:** nothing.

#### M100b: gates that converge (beside M100a)
- **Closes:** R-o-gates-1..5, R-o-gpu-6, R-o-shell-3, R-o-agent-reload-macros-3, R-o-embedded-docs-goals-1, and the test halves of R-o-shell-1 and -2 (non-uniform GIF frames, a write inside one mtime tick).
- **The structural fix:** one **shared spelling corpus** in `tools/source-index`: UFCS, function pointer, plain reassignment, byte and byte-string literals, `cfg(not(test))` and `cfg(any(..,test))`, tuple, one-line and attribute-prefixed fields, and `pub(in path)`. Every scan must either classify every corpus member or name it in its "cannot see" header, and a meta-test holds that. This replaces adding one spelling at a time.
- **Other gates:**
  - `damage_covers` (b) prints and bounds nodes focused and steps that changed pixels, per chunk. Inject a no-op `Action::Focus`.
  - `just stack` gains `Option` and `Either` series. Fix `Option`'s `STACK` and measure `Either`'s.
- **Depends on:** nothing.

#### M100c: costs and resource bounds, each with a kill rule
- **R-o-gpu-1:** clamp l and r to the capture.
  - Ships if the finite-odd sweep, with `blur = 1e9` restored, finishes with 0 bytes differing by more than 8.
  - Kill if the default-sigma (12) arm moves beyond its spread, judged against a placement control.
- **R-o-gpu-4:** judge the image atlas only on whole-surface draws.
  - Kill if any image arm's uploads or frame time rise beyond spread.
- **R-o-gpu-5:** a texture of its own for an image whose side exceeds the atlas edge.
  - Ships if VRAM stays at or under 16x the image's bytes for 20000x64.
  - Kill if the near-square image arms (1100 and 2100 px) regress beyond spread.
- **R-o-shell-1:** charge `scratch.capacity()` and the retained index buffer.
  - Ships if the peak stays at or under the limit plus about 37 KB of tables.
  - Kill if the smallest accepted limit for a uniform-frame GIF rises.
- **T98.30 option C:** already the owner's ruling. The kill rule is `font_heap.rs`'s 1 MiB bound.
- **Correctness items in the same files:** R-o-gpu-2 (refuse an oversized glyph as uncacheable and draw it uncached, as the canvas does) and R-o-gpu-3 (`Hole::Short` in `hostile_seams.rs`, also checked against `fulgurite-device/src/lib.rs:521`).
- **Depends on:** the reference GPU being free.

#### M100d: text reach, `.lss` semantics, platform edges and docs
- **Closes:**
  - R-o-widgets-text-3 and -5.
  - R-o-platform-2 (`Composition::Preedit` gains a cursor; this is an API break, which D4 allows).
  - R-o-core-style-lss-1 and -2.
  - R-o-platform-3 (a per-swap record decides the bar's header).
  - R-o-platform-4.
  - R-o-agent-reload-macros-4.
  - The S4 docs: R-o-core-style-lss-3, R-o-platform-5, R-o-embedded-docs-goals-2 and -3.
- **Depends on:** M100a, for the RichText own-width fix.

#### At M100's close
Take a measurement round: `just compare`, `compare-embedded`, `just consumers`, and Android on the emulator. It goes in measurement recipes, not gates. The speed and mobile verdicts rest on M92 figures from before seven milestones of change.

#### What not to do next
- **Do not widen individual scan filters one spelling at a time.** That is R7's non-converging loop again, now on syn. Only the shared corpus closes the class.
- **Do not fix R-o-critic-1 by making the GPU fold like the canvas.** That hides sibling content on every backend to buy parity.
- **Do not start new capability milestones until M100a closes.** That includes the deferred `fulgurite-video`, native `muda`, and M86's stopped transitions. Five S2s are user-facing and three sit in already-claimed families.
- **Do not run another whole-repository review before M100 closes.** Run a targeted round over the critic's unread list instead, as R8 was run over R7 §5's list.
- **Do not judge M100c's kill rules on the base binary alone.** Use placement controls, per M94d and M95.

#### Owner questions, each with a recommended answer
- **Q1. Is R-o-critic-1 filed before a skeptic reproduces it?** Recommend: no. A skeptic reruns `target/review-probes/r9-critic/deepclip` first, then it is filed as S3. Raise it to S2 if the showcase reaches 10 clip levels.
- **Q2. R-o-critic-1's fix direction.** Recommend: keep the intersection per deep level, judged against K4 (550 B on `firmware_interactive`). If K4 fires, record the fold as a cross-backend limit and add a lint for trees deeper than `MAX_CLIPS` clip levels.
- **Q3. Structural scans: harden them with a shared spelling corpus, or retire those that have a behavioural backstop?** An example of the second is frame_take, whose backstop is `alloc_gate`. Recommend: the corpus for all of them; retire none in M100.
- **Q4. RichText and Markdown bidi word order: build it, or document it as a limit?** Recommend: document it now in the rustdoc and `book/src/text.md`, and route the build to the direction and translation milestone D13 already queued.
- **Q5. SplitPane and PaneGrid grab margin.** Recommend: ask the pane first for the 6 px on the pane side, and keep the 18 px target where no child owns the point.
- **Q6. `box-shadow` composition.** Recommend: CSS semantics. Every form writes all three setters, with the drop and the default colour for the parts it omits.
- **Q7. Base.** Recommend: `fc924cb5`, the review's commit, as K2's milestone base.

## 7. Found while closing

Defects found while building or closing the fixes are filed here as
`R-o-close-<n>`, each with a ledger row in the plan's appendix.

**R-o-close-1: `frame_take` does not see a buffer in a tuple struct
taken.** S3, confirmed, shown by T100.11's corpus (`field.tuple`: 0 sites
for `Vec`, `VecDeque` and `String`, against 1 for the five other field
spellings). `tools/source-index/src/scans/frame_take.rs`, `Body::type_of`.
Filed by T100.11 (M100b, 1 of Q9's 10).

- **Claim.** A buffer place is a field "reached as `self.f`, `p.f` or
  deeper (each step's struct read from the index)". `type_of` answers only
  a named member (`syn::Member::Named`), so `core::mem::take(&mut
  self.0)` on `struct Probe(Vec<u8>)` is not a take of a declared buffer,
  and a kept buffer in a tuple struct can be freed every frame with the
  scan green. The index records a tuple field under its position (`"0"`),
  so the type is there to read.

**R-o-close-2: `overlay_readers` does not see a sink field declared through
a `type` alias.** S3, confirmed, shown by the corpus (`field.type_alias`:
0 sites for a `Box<dyn OverlaySink>` field declared `sink: Kept`, against
1 for the other five field spellings). `tools/source-index/src/scans/overlay_readers.rs`,
`is_sink_type`. Filed by R-o-close-1's sibling sweep (M100b, 2 of Q9's 10).

- **Claim.** A reader is a call of a sink method on a field "whose
  declared type is one of those"; `is_sink_type` reads the identifiers
  of the declared type's tokens, so `type Kept = Box<dyn OverlaySink>;`
  and a field `sink: Kept` read as no sink, and `self.sink.len()` is not
  a reader. The index resolves aliases (`Index::type_aliases`).

**R-o-close-3 to -7 share one shape: a stepping control advertises the
step it cannot take at its end.** Each is S4, confirmed, shown by T100.5's
state sweep (`crates/fulgurite-shell/tests/a11y_actions_land.rs`,
`every_advertised_action_lands_in_every_state`): driven to its minimum or
maximum, it advertises `Decrement` or `Increment`, and the action, sent,
moves nothing. M99's Q6 (a) is "advertise what dispatch does", which
`Strip` already follows (`nav.rs:550`). Filed by T100.5 (M100a, 1 to 5 of
Q9's 10; the plan expected at least three).

**R-o-close-3: `Slider` advertises its step at its ends.** S4, confirmed.
`slider.rs`, `observe`: "Volume" at 0 and at 1.

**R-o-close-4: `NumberInput` advertises its step at its ends.** S4,
confirmed. `field.rs`, `observe`: "Quantity" at 0 and at 10.

**R-o-close-5: `RangeSlider` advertises its step at its ends.** S4,
confirmed. `range.rs`, `observe`: "Price" with the active handle at 0, and
with the high handle at 1.

**R-o-close-6: `SplitPane` advertises its step at its ends.** S4,
confirmed. `split.rs`, `observe`: "Sidebar" at its bounds 0.06 and 0.94.

**R-o-close-7: `PaneGrid` advertises its step at its ends.** S4,
confirmed. `split.rs`, `observe`: "Workspace", the keyboard's divider at
its bounds.

**R-o-close-8: `Button` hands the renderer a label rect past its right
padding.** S4, confirmed, shown by T100.2's leaf sweep
(`crates/fulgurite-shell/tests/wrapper_contract.rs`, the `Button` case:
its run ends at 200 against a content box ending at 186) and by
`crates/fulgurite-widgets/tests/button_label_room.rs`. `ops.rs`,
`Button::paint`. Filed by T100.2 (M100a, 6 of Q9's 10).

- **Claim.** `layout` measures and wraps the label in the padded room;
  `paint` gave the run `(x + w).max(r[2])`, the box's own right edge, and
  a renderer lays a run out in its rect, so a long label could re-wrap
  wider than measured and ink the right padding.

**R-o-close-9: the panic screen wraps a message at `\n` alone.** S4,
confirmed, shown by T100.8's line-break scan widened to every crate
(`tools/source-index/tests/line_breaks.rs`: `.lines()` in
`recover::wrap_at_most` and `failure_frame`, no reason) and by
`crates/fulgurite-shell/tests/failure_screen.rs`. `recover.rs`, `wrap`.
Filed by T100.8 (M100a, 7 of Q9's 10).

- **Claim.** `wrap_at_most` split a message into paragraphs with
  `str::lines`, which breaks at `\n` and `\r\n` only; a message holding a
  U+2028, U+2029, VT, FF, NEL or a lone CR stayed one wrapped line, which
  the painter's measurer (held to `fulgurite::text::ends_line`) broke in
  two and drew over the line below. 6 of 8 separators read one line at
  the base.

**R-o-close-10: `input.type` drops a line break into a text area.** S3,
confirmed, shown by T100.9's line-break matrix
(`crates/fulgurite-shell/tests/text_methods.rs`). `fulgurite-agent`,
`input.type`. Filed by T100.9 (M100a, 8 of Q9's 10).

- **Claim.** `input.type` sent every character as an `Event::Text`, and a
  `TextArea` takes a line break only as Enter, so "a\nb" typed into a
  focused area stored "ab": 6 of 8 separators (`\n`, VT, FF, `\r`, NEL,
  `\r\n`) at the base. A line break into a focused multi-line field is
  now Enter, as `input.fill` types it; into anything else it stays a
  character, which a single-line field drops.

**R-o-close-11: `expect_unhandled` passes a click that landed elsewhere.**
S3, confirmed, shown by T100.19's claim sweep
(`crates/fulgurite-agent/tests/expect_reach.rs`). `fulgurite-agent`,
`TestApp::expect_unhandled`. Filed by R-o-agent-reload-macros-3's sibling
sweep (M100b, 3 of Q9's 10).

- **Claim.** `expect_unhandled(Input::Click(sel))` read only `handled`. A
  click on a node its scroller had clipped, or one outside its parent,
  landed on something else (the reply's `reached` false), nothing took it,
  and the step passed as though the named node had refused the press: 2 of
  2 out-of-reach cases passed at the base. It now fails when `reached` is
  false, as `TestApp::click` does.

**R-o-close-12: the GPU picks a scaled image's texel otherwise than the
canvas near a texel boundary.** S3, confirmed, shown by T100.26's seam
sweep (`crates/fulgurite-wgpu/tests/image_frames.rs`,
`a_cut_image_draws_what_the_same_image_laid_whole_draws`, which prints
it). `shader.wgsl`, `KIND_IMAGE`. Filed by T100.26 (M100c, 1 of its 5).

- **Claim.** `KIND_IMAGE` takes the canvas's texel `floor((centre - x0) /
  w * iw)` (M95/T95.21), but WGSL's `/` is accurate to 2.5 ulp where the
  canvas's is correctly rounded. Where a pixel centre lies within that
  error of a texel boundary the two take neighbouring texels: on the RTX
  4070, 17 of 465,236 px of a 4000 × 16 sweep and 84 of 480,000 of a
  20000 × 64 one, cut or laid whole alike. The GPU's inputs are not the
  cause (making `rect` and `params` flat changed nothing). One `fma`
  residual step after the division takes the 84 to 44, not 0, since a
  SPIR-V `fma` need not be fused. A division-free index (a per-axis
  multiplier computed once, on both backends) would be exact, but it
  changes the canvas's own formula.
- **Fixed 2026-12-12, on the owner's ruling** (`c58beb8f`). Every raster
  takes `floor((centre - x0) * k)`, `k = iw / w` computed once on the CPU
  and handed to the shader. What it moved: no golden file holds an image;
  over image widths 1..256, drawn widths 1..512 and four sub-pixel
  origins the two formulas differ on 22,564 of 134,348,288 px (about 1 in
  6,000), each centred within rounding error of a texel edge, and the old
  one erred at exact ratios too, since it rounded twice. The seam sweep
  asserts the canvas now: 17 px -> 0.

**R-o-close-13: a `Fixed` axis keeps its length in the offer while the box
gives it up for the ratio.** S3, confirmed, shown by T100.33's sweep
(`crates/fulgurite/tests/size_limits.rs`,
`the_offer_and_the_box_decide_every_axis_the_same_way`). `ops.rs`,
`limited_offer`. Filed by T100.33 (M100d, 1 of its 5).

- **Claim.** With an aspect ratio, `limited_box` derives the open axis
  from the decided one, and when a limit cuts the derived axis the decided
  one follows it, `Fixed` or not: `height: 250px; max-width: 300px;
  aspect-ratio: 16 / 9` resolves to 300 × 168.75. `limited_offer` had
  already made a `Fixed` axis tight at its length before the ratio step,
  so the follow could not move it, and the content was offered 300 × 250:
  81.25 px taller than the box it was laid out for. 480 of the sweep's
  9,216 cases after T100.33's first commit (240 at 16 / 9, 240 at 9 / 16),
  every one this shape. The offer now
  lets the followed axis move inside the node's limits, as the box does.

**R-o-close-14: two lists M100's own commits made stale, found by its
close.** S4, confirmed, shown by `just ci 5edce8e2` (2 of 39 steps red).
`scripts/zero-tests-alone.allow`, `scripts/selftest/plants/slow/`. Filed
at M100d's close (M100d, 2 of its 5).

- **Claim.** T100.28's `tests/textarea_lent.rs` is gated on `fonts`, so
  `test-crates` builds it alone with zero tests, unallowed (R-j-close-10's
  and R-k-close-20's shape). And T100.22 and T100.25 respelled the glass
  plan lookup and the atlas settle step, so three slow-tier plants no
  longer applied: their gates went unchecked until the close (4 of 7
  plants red, 3 "edit did not apply"). Neither list is read by a
  per-commit gate. The allowance names the test, and each plant breaks
  the same mechanism at its new spelling (7 of 7 red by their own
  EXPECT).

**R-o-close-15: the vello arm had not built since M63, and no gate built
it.** S3, confirmed, shown by `just compare` at `71bfd436` ("the vello arm
failed to build", E0061). `benches-competitive/arms/vello-cpu/src/main.rs`,
`benches-competitive/competitors.sh` (`smoke`). Filed by T100.41, outside
Q9's cap.

- **Claim.** M63/T63.6 (`b885722e`) widened `DisplayList::shadow` to take
  an offset and a colour; the rasteriser arm kept the three-argument call.
  `smoke` (`just compare-smoke`, in `check-extra`) judged only
  `competitors.sh build`'s table, which does not list the arm, so `just
  vello` and `just compare` could not run while every CI run was green.
  The call passes T63.6's defaults, and `smoke` builds the arm with
  `compare.sh`'s features: red by name with the old call (18 ran, 1
  failed), green with the fix (19 ran, 0 failed). Fixed in `8fc559a8`.
