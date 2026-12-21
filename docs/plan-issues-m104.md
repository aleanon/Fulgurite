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

**Built (2026-12-21).** `Node::in_flow`, **provided** (`true`), asked by
every counting site of the derive through `ops::occupies`; answered by
`Option` and `Either` (forwarded), `Veil` (`open`), `Toast` (not hidden),
`Popup` (never: its box is zero open or closed), and forwarded by
`Tooltip` and `ContextMenu`. Required would have been a line in each of 97
`impl Node`s, 90 of them `true`; the forwarding is held instead by
`wrapper_contract.rs`'s presence case, which puts `None` in every slot of
every `forwards:` wrapper under a padded fixed-box sheet and asks that a
wrapper left with no area answer `false` and one with an area `true`. It
found `Tooltip` and `ContextMenu` answering `true` over a 0 × 0 box. A
derived enum is not a forwarder: it resolves a box of its own (`Fill`
across). `tests/absent_child.rs`: 200 → 400 px, 400 px short → 800 (this
setup's modal; the results doc's 375 was another window's), 32 → 0 px of
gaps. The shadow case (`shadow.rs`) toggles a bound `None` four times:
the fill below reads 200, 97, 200, 97, 200 px, compared and quiet.
Out-of-flow children are also no longer cross-stretched in `place` (a
`None` reported a 400 × 0 box). Taking a `Popup`'s gap away shortened the
event matrix's page by one gap, which put a `reach` press on the page
scroller's track: `scrollview` is exempted there, with its reason.

### T104.1 (#9)

Measure the content before resolving the scroller's own box when its
main axis is shrink or fill, and clamp to the offer. The `IS_RIGID`
claim changes with it, and its doc. Gate: a shrink `ScrollView` over
90 px of content lays out at 90 px (0 at the base), and one over more
content than the offer lays out at the offer and scrolls.

**Built (2026-12-21).** "Shrink or fill" is read as the results doc
wrote it, shrink or **flexible**: a `Fill` axis under a bounded offer is
the offer whatever the content, and making it content-sized would shrink
every default scroller over short content. A content-sized axis is given
the offer as its `Fill` span, and the box is resolved again from the
content, clamped to the offer. `tests/scroll_shrink.rs`: 0 → 90 px over
90 px; over 450 px in a 200 px window, 0 → 200 px, and a wheel moves the
offset 0 → 60 of 250. `IS_RIGID` is `false` now (a sheet decides it, a
type cannot). It also gives R-g-close-32's strip the height it lacked:
`height: Shrink` on a strip in an overflowing page reads 40 px, its
content (`fulgurite-agent/tests/lint.rs`, case 4).

### T104.2 (#5)

Escape closes the last overlay in paint order (M96/T96.0, WCAG 1.4.13).
A window-anchored passive toast is neither hover nor focus content and
already opts out of outside-press dismissal; Escape skips it while any
other overlay is open, and still closes it when it is alone. Gate: both
directions in one test, and the event matrix's Escape column.

**Built (2026-12-21).** `pass::escape_target`: the topmost entry that is
not passive and window-anchored, else the topmost. The case is in
`crates/fulgurite-shell/tests/overlay_passive_tip.rs` (#5's tree: a menu,
then a toast declared after it), under both strategies, a `site:
escape_target` marker for the overlay-readers scan. At the base the first
Escape closed the toast and left the menu open. The matrix holds no
Escape column: its trap excuses Escape as "leaving the modal", and the
excuse now points at this case. The family is one widget: a `Popup` that
is `passive` with `Anchor::WindowBottom` (the only anchor whose
`dismissed_by_outside_press` is false; a `Veil` is modal). Host-only.

### T104.3 (#1) and T104.4 (#3)

`Button::paint` reads the alignment `Label` reads, behind the same
`rich-style` gate, so firmware folds it away and the default output is
byte-identical. `Toggle`'s seed gains `BORDER`, and each shape strokes
with its own radius (`ops::border` would draw a square ring around a
round radio). Gates: a left-aligned button's ink starts at its padding;
a bordered checkbox and radio ink their ring, and an unbordered one is
byte-identical to the base. #1's slots (icon, chevron, shortcut chip)
are a separate feature, not built here.

### T104.5 (#4)

Raise `MAX_SCROLL_NODES` and `MAX_FITTED_NODES` to 1,024 and extend the
fitted ladder. **Kill rule K104.5:** M61's K2 (warm build under 100 ms
of the `.lss` checks) and the showcase's warm build within 5% of the
base; firmware +0 B. If it fires, the cap stays and the limit is
documented in the rustdoc and the book with the figure. The seven other
wrappers with the same cap are listed and raised with it or named with
the reason they stay.

**Built (2026-12-21); K104.5 holds.** All nine bounds are 1,024:
`MAX_SCROLL_NODES`, `MAX_FITTED_NODES` (the ladder gains 320, 384, 448,
512, 640, 768, 896 and 1,024, each step a quarter or less), and the seven
siblings, `MAX_GLASS_NODES`, `MAX_VEIL_NODES`, `MAX_POPUP_NODES`,
`MAX_CONTEXT_NODES`, `MAX_SPLIT_NODES`, `MAX_PULL_NODES` and
`MAX_SURFACE_NODES` (`Card`, `Pin`, `Pop`, `Tooltip`). None stays: each
is a compile-time array whose published table is fitted, so the bound
costs no bytes. Not raised, not named by the issue: `Either` and
`Labelled` (64), `AppBar` (64) and the choosers' and pickers' part tables
(8), which hold a fixed shape, not a page.
`crates/fulgurite-shell/tests/big_wrappers.rs` puts a 335-node page in
each and in a generic derived container; at the base it does not build
("ScrollView content exceeds MAX_SCROLL_NODES"). The scroller lays its
last row out at index 336 and scrolls it into the viewport. K104.5,
measured: K2 holds (`just bench-lock ./scripts/lss_build_cost.sh 8`:
tally +0 ms, showcase +38 ms of 100); the showcase's warm build (`touch`,
`cargo build --tests`, user instructions counted by `perf stat`, base and
raised alternated twice, ten runs a side) reads 672.1 against 673.4 at
the base, −0.2% (the wall clock was unusable, the machine at load 20);
every firmware +0 B `.text` and `.rodata`.

### T104.6 (#8)

A leaf already carries a run-time class (`HasClasses`, set by `#[bind]`).
Extend it to a derived container, so a rule can style its descendants,
and to a `Repeat`'s rows, so a row's class comes from its data. Firmware
+0 B on every profile (`Style` and `NodeState` do not grow: classes live
on the widget, as M64/T64.8's do). Gate: a rule `.selected > Label`
styles the label of the one row whose data says selected, under both
strategies, and a class change marks only that row.

**Built (2026-12-21).** A derived container names the field that keeps
its bits, `#[widget(classes = bits)]` (a `style::Classes`, data and not a
child), and may then declare `#[widget_class(dynamic(..))]` on itself, at
most four, the limit every node has (`NodeDesc::with_classes`). Its
`style_state` answers the bits and it implements `HasClasses`, so in the
main table the host's snapshot watches it as it watches a `Label`. As a
`Repeat`'s row template's root, the arena cascade resolves the template
once per combination of the root's dynamic classes that a rule names
(`Arena::style_for`, `(2^d - 1) * NODE_COUNT` styles, host only, counted
in `Repeat::heap_bound`), and `layout` and `place` use the style row the
row's own bits pick, so no instance carries a style. The kind is spelled
`label`: a built-in kind is lowercase, and `Label` matches nothing.
`crates/fulgurite-shell/tests/repeat_classes.rs` holds `.selected >
label` to the one selected row under both strategies, and a selection
change to damage exactly the rows whose class moved ([2], then [2, 5],
then [5]) with one range marked; a container in the main table restyles
its own subtree alone. At the base the derive refused `dynamic(..)` on a
container. With the row's style row forced to the template's, the
variants not cascaded, or an arena's root answering no class, the
selected row stayed `#111111`. Not done: the agent's per-row audit still
reads the shared style row (`arena::Rows::style`), so a class rule that
hides a row's node is not seen there.

### T104.7 (#11)

The derive's key parser gains `clip_for`, `answered` and `failed`, each
forwarding to the `App` method of that name. std-only. The attribute
table is held equal in the rustdoc and the book
(`scripts/check_book_includes.sh`'s neighbour). Gate: a derived app's
clipboard write is accepted (refused as empty at the base), and the
derive refuses an unknown key as it does today.

**Built (2026-12-21).** `#[app(clip_for = f)]`, `answered` and `failed`,
the last two needing `msg` as `jobs` and `now` do; their parameters are
hygienic. `crates/fulgurite-shell/tests/derive_app_hooks.rs` drives all
three through a `Host`: at the base the derive refused `clip_for` as an
unknown key; with the forwarding removed, the write is taken as nothing
and refused `Empty`, the answer is counted unmodelled (1) and the failure
too (1). `check_derive_attr_cases.py` now holds every key on the
derive's needs-`msg` list to a `fail_app_<key>_without_msg` case, with
two plants. Host-only: the emitted impl gains methods only when a key
is written, so no firmware changes.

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
