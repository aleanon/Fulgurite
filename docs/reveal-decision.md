# Revealing a node inside its scroller — M95/T95.8

> **Written 2026-12-03, before any of it was built**, from
> `docs/plan-review-fixes-7536906f.md` T95.8 and the review's theme 2
> (`docs/results-review-7536906f.md` §3): the framework had no way to
> reveal something inside a scroller. The only into-view logic was a
> caret's, a grid's active row (`Repeat::scroll_into_view`), the mobile
> keyboard's, and `OptionList`'s own (M91, R-widgets-other-5). This file
> is the design and the kill rule; the rule was committed before the
> mechanism, and the verdict is appended below it with its figures.
> **Superseded in part on 2026-12-03 by the owner's Q11 (§7)**: K95.8c
> fired, and the request ships over it.

## 1. The request

**One event, offered from the node outward.** A widget does not call
anything: it answers [`Node::reveal_rect`] — *what of me must a keyboard
user see* — and the pass asks the node's ancestors, nearest first, to
bring that rect into view:

- `Event::Reveal { w, h }` carries the rect's size; `ctx.local` is its
  top-left relative to the receiving node, re-derived at each node as a
  pointer event's is, and `ctx.target` names the node being revealed.
  `Event` stays 16 B.
- A node that scrolls answers it by scrolling the least distance that
  shows the rect along its own axis (CSS's `block: "nearest"`): nothing
  when the rect is already inside its viewport or already covers it; its
  near edge to the viewport's near edge otherwise, or its far edge when
  it is larger than the viewport. It consumes the event only when its
  offset moved. A node that does not scroll declines, as today.
- **The walk does not stop at a consumer.** After one scrolls, the rect
  is moved by the least distance that puts it inside the consumer's box
  (where the scroll just put it) and the walk goes on, so a field in an
  inner scroller that is itself below a page's fold is revealed in both.
  Each consumer is recorded in `Consumed`, so `Boundaries` lays it out.
- **The rect is from the last layout.** A scroller that moved since its
  content was placed (a wheel or a key earlier in the same pump) takes
  that movement out of the rect before it answers, so a reveal after a
  page turn in one pump is judged where the content now is (`ScrollView`
  keeps the offset it last placed at).
- **The walk stops below a node that floats its children** (M97/T97.4,
  R-k-close-4): a popup's content is placed in window coordinates by the
  overlay pass, so no scroller behind the popup holds its rect, and a
  page asked to reveal it scrolled a few pixels a key without end. A
  scroller *inside* the popup is still asked.
- **The walk stops at the root of the open modal it starts in**
  (M98/T98.1, R-m-close-1), for the same reason: a modal's panel is
  placed in window coordinates by the overlay pass, and `Event::Reveal`
  from a dialog's button reached the page's ancestors on every Enter.
- **The walk starts at the node itself**, so a row list that scrolls its
  own rows (`CommandList`, a `Tree` with a fixed height) answers its own
  request with the same arm a `ScrollView` uses for a child's, and one
  that does not overflow declines it to the scroller around it.

`Node::reveal_rect` is provided, answering `None`, and the pass then uses
the node's box with its focus ring (`ops::ring_rect`). A row list answers
its keyboard row. `None` and not the box as the provided body, because a
provided method that reads the state array is copied into every
implementing type of a firmware (`ops::clips_at`'s rustdoc, K64.3).

## 2. Who asks, and when

The pass asks after an event, in the two public entry points
(`pass::dispatch`, `pass::dispatch_overlaid_into`), when either holds:

1. **Keyboard focus moved**: focus differs from before the event and
   `focus_visible` is set (Tab, Shift+Tab, an arrow through a group, an
   assistive technology's `Focus`, Escape handing focus back). A pointer
   press moves focus with the ring hidden and reveals nothing: what was
   clicked is on screen.
2. **The focused node consumed a key, a character or an action**: the
   node that took the event is the focused one (`Event::is_focus_input`,
   an exhaustive classification since M97/T97.2: the hand-written list
   it replaced left out typed text, R-k-core-frame-3). That is what makes a row list's Down,
   End or Home reveal its row, and a field typed into after the page was
   scrolled away come back. A key the focused node declined and a
   scroller took (PageDown bubbling from a button) reveals nothing, or it
   would undo the page it just turned.

**Two entry points change the focused node with no dispatch at all**:
`Host::compose` (an input method's preedit and commit) and the paste hook
of `Host::paste_taken_with`. Each owes the same request itself when the
node answers that it changed (M97/T97.2), and marks its consumers as the
pass does; a paste the node kept nothing of owes nothing, as a declined
character does.

The second needs to know **who** consumed the event, and `Consumed::push`
de-duplicates, so a node that consumed twice in one pump appends once:
the last node appended is not the last consumer (the shape of
R-i-frame-5). `Consumed` gains a count of pushes and the last pushed
index, recorded whether or not the push appended.

## 3. The focus ring

`driver::paint_focus_ring` draws after the tree at clip depth 0. It now
takes the tree, walks the focused node's ancestors, and clips the ring to
the intersection of every ancestor that clips its children
(`ops::clips_at`), stopping at an ancestor that floats its children (a
popup's content is out of flow and is not clipped by what holds the
popup). A ring whose clip is empty is not drawn.

## 4. What is not in it

- **No per-node field.** `NodeState` and `Style` do not change; the
  scroller keeps what it needs (its padding) on the widget, as it keeps
  `box_size`.
- **Pointer focus does not reveal**, nor does a wheel or a hover.
- ~~`Repeat` does not answer: no focusable node lives in an arena row.~~
  **Superseded by M99/T99.5 (R-n-close-4):** a repeater answers on its
  vertical axis, because the agent's `input.scrollIntoView` reveals a
  row by naming its repeater and the row's rect (`pass::reveal`'s
  `rect`, `Host::reveal`), and a declining repeater left a row half past
  its box unreachable (`crates/fulgurite-shell/tests/reveal_axes.rs`).
  Focus still reveals no row: no focusable node lives in one.
- A scroller's offset is clamped in `layout` (A6), so a reveal written in
  dispatch is laid out on the frame it belongs to.

## 5. The kill rule — written before building

Measured on the commit that adds the mechanism (R-i-frame-2's fix),
against its parent:

- **K95.8a — firmware.** `just firmware-delta <parent>`:
  `firmware_interactive` grows at most K4's **550 B** on the size
  profile.
- **K95.8b — per-node RAM.** `size_of::<NodeState>()` and
  `size_of::<Style>()` do not change (host and target); both printed.
  Any growth fires, whatever D4's 24 KB per 100 nodes would allow.
- **K95.8c — frame cost.** The idle and grid frame arms stay inside
  their spread, on instruction counts, against a placement control
  (plan §1, Q8): three builds — the parent, the parent with an inert
  change in the same functions (a `core::hint::black_box` in each of
  `dispatch`, `dispatch_overlaid_into`, `paint_focus_ring` and
  `ScrollView::on_event`), and the fix — each run **eight times,
  interleaved**, under `setarch -R taskset -c 2 perf stat -e
  instructions:u`. Arms: `benches-competitive`'s `fulgurite-frame`
  (which holds the `idle (floor)` row; the whole binary is counted) and
  `GRID_LOOP=3000 benches --bin grid`. **Fires** when the fix's median
  lies above the control's maximum (one-sided: a faster median is not a
  firing, K82c's ruling). The base is printed beside them, so the
  placement's own movement is visible.
- **K95.8d — storage.** If the request needs a per-node field, stop and
  record it.

**If any fires**, the mechanism is not shipped: the fallback is a
per-widget reveal inside `CommandList` and `Tree`, as `OptionList` does
today, and focus traversal keeps no reveal (R-i-frame-2 stays open with
its figures, for the owner).

## 6. Verdict — K95.8c fired; the fallback is taken

Built at `974527a0` (R-i-frame-2's fix, with the mechanism) and reverted
in the next commit. The patch is kept at
`target/review-probes/m95b-k/fix-r-i-frame-2.patch`, with the builds'
scripts and every count beside it.

- **K95.8a holds**: `firmware_interactive` `.text` +354 B, `.rodata`
  +44 B (bound 550 B); every other firmware +0. Building it found the
  device fixture calling `paint_focus_ring`, so the firmware does paint
  the ring.
- **K95.8b holds**: `Style` 108 B and `NodeState` 96 B, unchanged.
- **K95.8d holds**: no per-node field; `ScrollView` kept its padding and
  the offset it last placed at on the widget.
- **K95.8c fires on the frame arm.** Eight interleaved runs a side,
  `setarch -R taskset -c 2 perf stat -e instructions:u`, the whole
  `fulgurite-frame` binary at its defaults:

  | build | median | min–max spread |
  |---|---|---|
  | base `e55c9fa4` | 21,990,732,138 | 1,823 |
  | placement control | 21,990,903,951 | 1,339 |
  | fix `974527a0` | 21,991,008,324 | 1,665 |

  The fix's median is 103,179 instructions above the control's maximum
  (+0.0005% of the arm), so the rule fires as written. `GRID_LOOP=3000
  benches --bin grid` holds: base 5,693,640,620, control 5,693,640,647,
  fix 5,693,611,043 (30,360 below the control's minimum; spreads 731 to
  783).

  **What the figure is, as far as it was measured**: the arm sends no
  key, so no reveal runs; what executes differently per frame is
  `paint_focus_ring`'s extra argument and its early return, and
  `Consumed`'s two more words. A second inert control (a `black_box` of
  a different shape in the same four functions) read 21,990,879,282
  (spread 1,825), 24,669 from the first control and 147,144 from the
  base: inert changes alone move the arm by 25k–172k, and the fix sits
  104k and 129k above the two controls. Eight runs resolve about 2k, so
  the rule cannot tell placement of this size from work. That is a
  question about the rule's form, **for the owner**: the rule was not
  re-read after the fact.

**The fallback, as written in §5** (taken at `3787f263`, and kept in
part by §7): `CommandList` and `Tree` scroll and
reveal their own keyboard row, as `OptionList` does; focus traversal
keeps no reveal and the ring stays unclipped, so R-i-frame-2 stays open
with these figures; and a `Tree` with no height of its own inside a
`ScrollView` (R-i-widgets-2's second half) cannot ask its scroller, which
is the same open item.

## 7. The owner's decision — the request ships (Q11, 2026-12-03)

`docs/plan-review-fixes-7536906f.md` §4 Q11, decided as recommended:

- **The reveal request ships** over K95.8c's firing. The rule fired by
  +103,179 instructions (+0.0005%) on an arm that sends no key, so the
  mechanism never ran while it was measured, and a second inert control
  moved the same arm by 147,144: the arm cannot tell placement from
  work. §1–§4 describe what ships; K95.8a, b and d held, and are
  re-checked on the commit that re-applies it.
- **`CommandList` and `Tree` keep their own scroll** (the fallback's
  `6543f5bd` and `6383a437`). A popup's list is out of flow, so no
  scroller outside it can reveal its rows, and a tree with a height of
  its own still has to keep its selection inside that height. A `Tree`
  also answers [`Node::reveal_rect`] with its selected row, clamped to
  its box, so a tree with no height of its own inside a `ScrollView` is
  revealed by the scroller (R-i-widgets-2's second half,
  `tests/tree_overflow.rs`).
- **The rule's form changes from here on** (plan §1): an
  instruction-count kill rule uses **two** placement controls and takes
  as its bound the larger of the arms' spread and the distance between
  the two controls. Read that way, K95.8c's bound would have been
  24,669 (the controls' distance, over a 1,825 spread), and the fix's
  103,179 over the control's maximum **would still fire it**: the form
  does not rescue this measurement, and the request ships on the
  owner's word because the arm never ran it, not because the rule held.
  `docs/results-costs-m95d.md` already works this way.

R-i-frame-2 and R-i-widgets-2 close `fixed` on the commit that re-applies
`target/review-probes/m95b-k/fix-r-i-frame-2.patch` (it reverses
`3787f263`), with the red and green figures in its body.
