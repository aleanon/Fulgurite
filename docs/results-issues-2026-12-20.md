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
| 13 | no application-level zoom (filed after M104's close) | missing feature, confirmed: the scale came from the monitor and a test hook alone | S3 | T104.9 |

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
