# M104: the GitHub issues, fixed or built

> Written 2026-12-21 from `docs/results-issues-2026-12-20.md`, which
> probed issues #1 to #11 on `aleanon/Fulgurite` at `b4387b48`, and from
> issue #12, filed after it and added on the owner's word the same day. The owner
> asked for every issue to be fixed or built **except #2** (per-side
> border widths, deferred by `docs/plan-lss-parity.md` Q3; it reopens
> only on that ruling). Nothing is posted on GitHub without the owner's
> word. **Base: `9b2a9190`** (K2's milestone base, M95/T95.12).

## 1. The protocol every task follows

M100's protocol (`docs/plan-review-fixes-fc924cb5.md` §1), shortened:

- **Red before green.** Each defect is shown red by a test or gate first,
  and the commit body names the injection that turns the gate red again
  and by how much. A feature's test is shown red against the base before
  the feature lands.
- **The sibling sweep.** A fix names every other member of its family
  and either fixes it or says why it is not a member; where the family is
  enumerable, the gate enumerates it.
- **Docs in the same commit**: the rustdoc, the book's attribute table
  where a derive key changes, and `docs/00-handoff-static-tree.md` where a
  design question settles.
- **Firmware and stack.** A task that changes derive-emitted code or a
  widget firmware links runs `just firmware-delta <parent>` (K4: 550 B a
  task on `firmware_interactive`) and `just stack`, and prints both in its
  commit body.
- Task ids go in commit subjects, and each commit names its issue
  (`#6`, not a link).

## 2. The tasks

| task | issue | what | kind |
|---|---|---|---|
| T104.0 | #6, #7, #10 | an absent child (`Option::None`, a closed `Veil`) takes no fill share and no gap | defect, S2 |
| T104.1 | #9 | a `ScrollView` with a shrink or fill main axis sizes to its content, clamped to the offer | defect, S2 |
| T104.2 | #5 | Escape skips a window-anchored passive toast while anything else is open | defect, S3 |
| T104.3 | #1 | `Button` reads `text-align` as `Label` does, behind `rich-style` | feature, S3 |
| T104.4 | #3 | `CheckBox` and `Radio` paint the border their style names, in their own shape | feature, S3 |
| T104.5 | #4 | `ScrollView`'s 256-node cap raised to 1,024, with the fitted ladder | limit, S3 |
| T104.6 | #8 | run-time classes on a derived container, and per-row classes in a `Repeat` | feature, S3 |
| T104.7 | #11 | `#[derive(App)]` takes `clip_for`, `answered` and `failed` | feature, S3 |
| T104.8 | #12 | a masked (password) mode on `TextInput`, with a reveal flag | feature, S3 |

### T104.0 (#6, #7, #10)

`ops::takes_space` reads only the cascaded `visible` flag; an `Option`
that is `None` and a closed `Veil` hide themselves inside their own
layout, after their parent has counted them. **The fix is a presence
query on the node that the parent asks before it counts a child**, which
`Option` and `Veil` answer and every wrapper forwards. A wrapper that
forgets to forward is the shape `Deferring` had (AGENT.md: a provided
method is wrong for a wrapper), so the query is either required or held
by the wrapper contract (`crates/fulgurite-shell/tests/wrapper_contract.rs`,
whose family `tools/source-index`'s containers scan enumerates); the task decides which by what it
costs, and says so. Gates: the three measurements in the results doc as
tests (a `None` fill sibling: 200 px → 400 px; a closed modal: 375 px
short → full height; two `None` children in a spaced row: 32 px of gaps
→ 0), and a shadow-oracle case that toggles a `None` under
`Boundaries` and checks the parent re-lays.

### T104.1 (#9)

Measure the content before resolving the scroller's own box when its
main axis is shrink or fill, and clamp to the offer. The `IS_RIGID`
claim changes with it, and its doc. Gate: a shrink `ScrollView` over
90 px of content lays out at 90 px (0 at the base), and one over more
content than the offer lays out at the offer and scrolls.

### T104.2 (#5)

Escape closes the last overlay in paint order (M96/T96.0, WCAG 1.4.13).
A window-anchored passive toast is neither hover nor focus content and
already opts out of outside-press dismissal; Escape skips it while any
other overlay is open, and still closes it when it is alone. Gate: both
directions in one test, and the event matrix's Escape column.

### T104.3 (#1) and T104.4 (#3)

`Button::paint` reads the alignment `Label` reads, behind the same
`rich-style` gate, so firmware folds it away and the default output is
byte-identical. `Toggle`'s seed gains `BORDER`, and each shape strokes
with its own radius (`ops::border` would draw a square ring around a
round radio). Gates: a left-aligned button's ink starts at its padding;
a bordered checkbox and radio ink their ring, and an unbordered one is
byte-identical to the base. #1's slots (icon, chevron, shortcut chip)
are a separate feature, not built here.

**Built (T104.3):** `Button` (and its menu row) declares `TEXT_ALIGN`
where the build keeps one, and its type default is `center`, so an
unstyled button paints the commands it did. `start` and `end` hand the
label to `Painter::text_run` in the content box with the alignment, as a
`Label`'s run is placed. Gate: `crates/fulgurite-shell/tests/text_align.rs`
`a_button_places_its_label_by_text_align`, at scales 1 and 2: `start`'s ink
0 px from the content box's left, `end`'s 0 px from its right, an unstyled
button's ink centre 1.5 px from the box's (bound 2); red at the base, "ink
starts at 78, the content box at 14". `style_reads`' alignment probe is
`end` now, since `center` is a button's default. Firmware +0 B on all
seven binaries; `just stack` cold frame 1,328 B of 4,096.

**Built (T104.4):** `CheckBox`, `Radio` and `Switch` declare `BORDER` and
paint body and ring through one out-of-line helper (`toggle::body`), the
ring at the body's radius, over the body and under the mark. The switch is
in the family (one type, three shapes) and strokes a pill. Gate:
`crates/fulgurite/tests/toggle_border.rs`, every shape on and off: one ring
at the shape's radius (12 for a radio and a switch whose style radius is
3), after the body, and every other command equal to the unbordered
toggle's; red at the base. Firmware +136 B on `firmware_interactive`
(bound 550), +86 to +100 on the other toggle firmwares, `firmware_data`
+0; the stack driver's, band's and partial update's folds are the base's,
so an unbordered toggle draws the same pixels on the target. Toggles read
no fill, so the book's "every bordered kind paints a fill" now says
"through `ops::border`".

### T104.5 (#4)

Raise `MAX_SCROLL_NODES` and `MAX_FITTED_NODES` to 1,024 and extend the
fitted ladder. **Kill rule K104.5:** M61's K2 (warm build under 100 ms
of the `.lss` checks) and the showcase's warm build within 5% of the
base; firmware +0 B. If it fires, the cap stays and the limit is
documented in the rustdoc and the book with the figure. The seven other
wrappers with the same cap are listed and raised with it or named with
the reason they stay.

### T104.6 (#8)

A leaf already carries a run-time class (`HasClasses`, set by `#[bind]`).
Extend it to a derived container, so a rule can style its descendants,
and to a `Repeat`'s rows, so a row's class comes from its data. Firmware
+0 B on every profile (`Style` and `NodeState` do not grow: classes live
on the widget, as M64/T64.8's do). Gate: a rule `.selected > Label`
styles the label of the one row whose data says selected, under both
strategies, and a class change marks only that row.

### T104.7 (#11)

The derive's key parser gains `clip_for`, `answered` and `failed`, each
forwarding to the `App` method of that name. std-only. The attribute
table is held equal in the rustdoc and the book
(`scripts/check_book_includes.sh`'s neighbour). Gate: a derived app's
clipboard write is accepted (refused as empty at the base), and the
derive refuses an unknown key as it does today.

### T104.8 (#12)

`TextInput` draws one bullet (U+2022) per grapheme in place of its text
while masked, and `set_masked(bool)` flips it, which is the reveal the app
owns. Caret stops, selection and hit testing run on the masked run, so a
caret never lands inside a grapheme the bullet stands for. **What must
not leak** is the family the sweep enumerates: the painted run, copy and
cut (refused, as platform password fields refuse them), the agent's
journal and `observe` value, the platform accessibility tree (a password
role and no value), the input method's surrounding text, and drag-out.
Each is a case in one test that reads the field's secret back through
every path and finds it in none, red at the base where it is in all.
Partial masking over an app-supplied byte range (the issue's URL case) is
built if it is the same run with a range, and deferred with its reason if
it needs a second layout path. Firmware: `TextInput` is not in a firmware
profile's tree; `just firmware-delta` confirms +0 B.

## 3. Closing

One `just ci --no-reuse` at the last commit and `just ci-verify --close`
on it, cited in AGENT.md's queue entry; `just compare` and `just
frame-beside 6cbbc9eb` beside it (AGENT.md's close rule). The results
doc's table gains a "fixed in" column.
