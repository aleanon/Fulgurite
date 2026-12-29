# The GitHub issues, evaluated (2026-12-20, at `b4387b48`)

Issues #1 to #11 on `aleanon/Fulgurite`, read and probed at `b4387b48` by
three agents, each in its own worktree. Nothing was posted, labelled or
closed on GitHub. Each verdict rests on a probe that printed the quantity
the issue names; the probes were not committed. Severity uses the reviews'
scale: S2 is ordinary use broken, S3 a gap with a workaround, S4 cosmetic.

| # | issue | verdict | severity | fixed in (M104) |
|---|---|---|---|---|
| 6, 7, 10 | a closed `Modal`, or a `None` child, still takes a fill share and a gap | **defect, one root cause** | S2 (#6, #10), S3 (#7) | `10b6bc54` (T104.0) |
| 9 | `ScrollView` with `height: shrink` lays out at zero height | **defect** | S2 | `8cb21341` (T104.1) |
| 5 | Escape closes a passive toast before the menu holding focus | defect in the Escape rule's scope | S3 | `f6b74f89` (T104.2) |
| 1 | `Button` ignores `text-align` | missing feature (the sheet lint reports the rule unread) | S3 | `4fde3ac1` (T104.3) |
| 3 | `CheckBox`/`Radio` paint no border | missing feature, against T27.1's intent | S3 | `33376ef7`, `17a6c0c1`, `0159248f` (T104.4) |
| 4 | `ScrollView` content capped at 256 nodes | limitation (`MAX_SCROLL_NODES`, and `MAX_FITTED_NODES` behind it) | S3 | `56f5c6e0` (T104.5) |
| 8 | no per-instance class or state on a row | mostly built (M64/T64.8); containers and `Repeat` rows are the gap | S3 | `e06b6870`, `c5890e17` (T104.6) |
| 11 | `#[derive(App)]` has no `clip_for` or `answered` key | missing feature; a hand-written `App` works | S3 | `da6db968` (T104.7) |
| 2 | per-side border widths | **by design**: `docs/plan-lss-parity.md` Q3 deferred it on the struct budget | S4 | not built: deferred on Q3, by the owner's ask |
| 12 | no masked `TextInput` for passwords (filed after this evaluation) | missing feature | S3 | `a6d2c711` (T104.8) |
| 13 | no application-level zoom (filed after M104's close) | missing feature, confirmed: the scale came from the monitor and a test hook alone | S3 | `34bfec63` (T104.9) |
| 14 | an `At`-anchored popup is not hit-tested when its slot falls off-screen (filed after the close) | defect, but not in the reported shape: `List::paint` culls a row starting at or below the surface's bottom, so a popup inside it is never deferred | S2 | `a10c34b5` |
| 15 | `width: fill` inside `width: shrink` collapses to zero or grows to the viewport | defect, not popup-specific: a shrink container ignores its cross-fill children, and their descendants are measured against the looser bound | S2 | `c0dd0832` |
| 16 | an application cannot read its window's size | missing feature, confirmed: `Host::viewport` reaches `@media` and nothing else | S3 | `bbf4d00a` (T104.11) |
| 17 | `TextInput`'s placeholder must be `&'static str` | missing feature, confirmed; `Labelled::label` had the same restriction | S3 | `c17ebe85` (T104.10) |
| 18 | a measured run is wider than the run it draws | defect, confirmed: the box sums `ceil(advance)` while the glyphs ride the unrounded pen (M99/T99.14 kept the box, Q9 (c)); 280 px measured, 260 drawn | S2 | `c7dff7e9` (T104.14) |
| 19 | `Modal::set_label` takes only `&'static str` | missing feature, confirmed, and shared by every `set_label` (25 widgets, one `SpokenName`) | S3 | `0a71a7c1` (T104.15) |
| 20 | a popup's content is limited by the window, not the room under its anchor | missing feature, confirmed: the content is laid out against the whole window before its position is known | S3 | `e5026c2c` (T104.16) |
| 21 | a one-off job cannot be marked long | missing feature, confirmed: `Job::long` and its thread exist, and only the subscription diff sets the flag | S3 | `bafa189a` (T104.17) |
| 22 | a press on another menu's opener only closes the open menu | missing feature, confirmed: an outside press is consumed; `MenuBar` sidesteps it by switching on hover | S3 | `486724c9` (T104.18) |
| 24 | Alt+Left and Alt+Right never reach the program while something is focused | defect, confirmed, and wider than filed: 29 focusable kinds of the catalogue took or kept them, not two | S3 | `e7282ccd` (T104.19) |
| 23 | a mouse's back and forward buttons never reach the program | missing feature, confirmed: `translate::pointer_button` answers `None`, by T14.3's design | S3 | `86ee7472` (T104.20) |

## The defects

**#6, #7 and #10 are one defect.**
- `ops::takes_space` decides whether a row or column child takes a gap
  and a fill portion. It reads only the cascaded `visible` flag, which is
  M91's fix for children hidden by style (R-macros-3).
- An `Option` that is `None`, and a closed `Veil` (which `Modal` is), hide
  themselves inside their own layout. By then their parent has already
  counted them.
- Measured:

  | case | result | wanted |
  |---|---|---|
  | a 400 px column with a `None` fill sibling | the present child gets 200 px | 400 px |
  | a closed modal in a 1280×800 window | the frame above it ends 375 px short | full height |
  | two `None` children in a row with spacing 16 | 32 px of gaps | no gaps |

- **A prototype fixed all three, and was reverted.** It added a run-time
  presence query on the node that `Option` and `Veil` answer, ANDed into
  the derive's twelve sites. Each wrapper must forward the query, so it
  should be a required method or held by the wrapper check.
- It costs no `Style` or `NodeState` bytes, but the derive's emitted code
  changes. So it needs `just firmware-delta` and `just stack`, and a
  shadow-oracle run, so that toggling a `None` re-lays its parent under
  `Boundaries`.

**#9.**
- `ScrollView::layout` resolves its own box against a zero content size.
  So a shrink height is 0, while the 90 px of content is measured
  correctly.
- Its rustdoc says a shrink scroller "would size to its content". The
  fix is to measure the content first for a shrink or flexible main axis
  and clamp to the offer: about 15 lines.
- It breaks the `IS_RIGID` claim. Only the agent's diagnostic counter
  reads that flag, and its doc changes with it.

**#5.**
- Escape closes the last overlay in paint order. That is deliberate, so
  that a focus tooltip closes before the dialog under it (WCAG 1.4.13,
  M96/T96.0).
- A window-anchored passive toast is neither hover nor focus content, and
  it already opts out of outside-press dismissal. Escape should skip it
  when something else is open.
- This is host-only: 0 B on firmware.

## The rest

**#1.**
- `Button::paint` always centres. The fix is to read the alignment the
  way `Label` does, behind the same `rich-style` gate, so firmware folds
  it away. Default output is unchanged.
- **#3**'s fix has the same shape: `Toggle`'s seed gains `BORDER`, and each
  shape strokes with its own radius. `ops::border` would draw a square
  ring around a round radio.
- The slots in #1 (icon, chevron, shortcut chip) are a separate feature.

**#4.**
- Raising both caps to 1,024, with the fitted ladder extended, built a
  293-node scroller. That was reverted.
- The binary cost is about 0. The cost is compile time, to be judged
  against M61's K2 warm-build bound.
- Seven other wrappers carry the same 256 cap.

**#8.**
- A leaf can already carry a run-time class from data (`HasClasses`, with
  `#[bind]` setting it).
- What #8 asks for beyond that is a class on a derived container, so
  that a rule can style its descendants, and per-row classes in a `Repeat`.

**#11.**
- The derive's key parser has no `clip_for` or `answered` key, so a
  derived app's clipboard write is refused as empty.
- `failed` is missing too.
- About 30 lines of derive code, and std-only. The attribute table it
  touches is held equal in the rustdoc and the book.

**#2.**
- Deferred by the owner's Q3 ruling (+3 B in each of `Style`, `NodeState`
  and `Patch`). It reopens only on that ruling.
- One gap the probe found: `border-left-width` and a four-value
  `border-width` are refused without M64's "one border for all four
  sides" reason that `border-left` gets.

## Filed after the close (#14 to #17)

Read and probed at `34bfec63` on 2026-12-21, after T104.9; built as
T104.10–T104.13 on the owner's word the same day. The probes were
scratch tests through a `Host` and a `Session`, later committed as each
task's red test.

**#14.**
- The reported shape does not reproduce, at `35155e2` (the commit the
  issues were filed against) or at `34bfec63`. A column holding a
  full-height `ScrollView` and then an open `Anchor::At` popup takes a
  press on the popup, through a `Host` and a `Session`, with spacing 0
  and 8. That includes a slot exactly at the bottom edge (y=200) and
  one below it (y=208).
- The mechanism is `List::paint` (`hatch.rs`). It culls a row whose box
  starts at or below the surface's bottom (`r[1] >= b[3]`), and a popup
  joins the overlay list only when its own `paint` defers it. In a 200 px
  window, a popup row starting at y=180 takes the press, and rows starting
  at y=210 and y=270 do not (0 clicks). The reporter's column is most
  likely a `List` row.
- `ScrollView` does not cull. Its `clips_children` is accessibility only.

**#15.**
- Not popup-specific. A derived container ignores a cross-`Fill` child
  when it settles a `Shrink` cross extent (`fulgurite-macros`, so a
  `Fill` spacer cannot inflate a shrink row to the viewport). With no
  other child, a shrink column of fill children settles at **0**, in flow
  and in a popup.
- The fill child is stretched to the settled extent afterwards. Its
  descendants were measured against the looser bound, the non-iterative
  limit `docs/layout-and-storage-decisions.md` accepts. In a 600 px
  window, a 120 px fill row held two fill labels of **300 px each**. A
  popup's content is offered the window's width, which is #15's "grows
  to the viewport".
- With a fixed-width sibling the column settles correctly: `[Fixed 120,
  fill field, fill row]` is 120, and the fill children are stretched to
  120.

**#16.**
- `Host::viewport()` (logical size, scale, dark) feeds `@media` and
  nothing else. No event, context or hook carries it to the state.
- `Program::on_theme` and `on_lifecycle` are the precedent for a hook.
- The issue's alternative, a column-direction wrap, is new layout work.
  The `wrap` axis flows along rows only.

**#17.**
- `TextInput`'s placeholder is a `&'static str`
  (`fulgurite-widgets/src/input.rs`) for RAM on the target, where owned
  storage would cost each field about 65 B.
- `Labelled::label` has the same restriction.

## Filed after the second close (#18 to #22)

Read and probed at `2ca52e56` on 2026-12-28; all five built as
T104.14–T104.18 on the owner's word the same day, #18 after the owner's
ruling to reverse Q9 (c) for one-line runs. #18's probe
measured through `FontMetrics` and placed through `FontStack::place_run`
with the pinned DejaVu face at 13 px; the rest were read from the code
they name.

**#18.**
- `FontStack::extent_by` (`fulgurite-shell/src/text.rs`) sums
  `ceil(advance)` per line, while the carets and the glyphs ride the
  unrounded pen. "Turn off everywhere" measures 140 px and its last caret
  is at 132.08; "Settings and preferences for everything" measures 280
  and ends at 260.02; twenty `i`s measure 80 and end at 72.2.
- It is not an oversight. M99/T99.14 (Q9 (c)) kept the ceiled box because
  fontdue wraps on `ceil(advance)`: a box narrower than the ceiled sum is
  one the painter's wrap breaks inside. The owner reversed that for runs
  that fit on one line (2026-12-28).

**#19.**
- `Veil::set_label` stores a `SpokenName`, which holds a `&'static str`
  and nothing else. Twenty-five widgets' `set_label` share it, so the gap
  is the family's, not the modal's.
- The issue's other option, naming the dialog from a node in its content
  (`aria-labelledby`), is not built: an owned name answers the issue.

**#20.**
- `Popup::layout` offers its content `max_h = cx.viewport.h`; its
  position is assigned later, by its parent's `place`, and the clamp
  then moves content taller than the room below over the anchor.

**#21.**
- `Job::long` exists, and `Threads` runs a long job on a thread of its
  own (M91/T91.35, bounded by `Program::workers`' `long`). Only the
  host's subscription diff sets it: `drain_outbox`'s spawn and
  `Host::reissue` both write `long: false`.

**#22.**
- `dismiss_outside` (`fulgurite/src/pass.rs`) consumes a press that
  dismissed a non-passive overlay, release included, so a press on a
  second menu's opener only closes the first.
- `MenuBar` holds one popup and switches its content on hover
  (`menu.rs`, `Event::Hover`), so moving the pointer across the titles
  switches menus; a press on a title while a menu is open is consumed the
  same way.

## Filed after the third close (#23, #24)

Read at `356daa58` on 2026-12-29, and both built as T104.19 and T104.20 on
the owner's word the same day. Alt+Left and Alt+Right stay keys: the
framework does not also turn them into the navigation request (the
owner's choice, 2026-12-29).

**#24.**
- The three paths the issue names are each real: `TextInput` and
  `TextArea` match Left and Right whatever the modifiers (the word
  modifier is Ctrl off macOS, `edit::WORD`); the arrow-group rule in
  `pass::dispatch_at` reads the key and not the modifiers; and the
  shell's `focus_owns` withholds an arrow from the accelerators and
  `on_key` whenever the focused node answers `Node::owns_arrows`.
- The family is wider. `tests/app_arrows.rs`, over every focusable node
  of the catalogue, found 106 failures at the base across 29 kinds:
  every text field, slider, strip, picker, split, `Pagination`, `Tree`,
  `DataGrid`, `MenuBar`, `Selectable`, the linked Markdown and the video
  track through their own arrows, and the buttons, toggles, chips,
  `Collapsible` and the toast's close through the group rule.

**#23.**
- `translate::pointer_button` answers `None` for `MouseButton::Back` and
  `Forward`, and `tests/translate.rs` pins that, after T14.3's reasoning
  that an application wanting them wants a different vocabulary from the
  three buttons every mouse has. The issue's design gives them one: a
  request addressed to the program, as `Event::Menu` and `Event::Theme`
  are, so `PointerButton` stays three.

