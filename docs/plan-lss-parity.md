# M64 — `.lss` parity: the last step towards Lumen's feature set

> **M64 DONE 2026-12-01. M64b: `just ci-verify 3377d681` green (38 steps, 0 failed, 0 skipped); the runs at `9d35289c` and `5af8027a` failed on the audit-palette defect, an alloc-only rustdoc link, the minimal-size headline and a clippy lint, each fixed in its own commit (AGENT.md). M64a DONE 2026-12-01: `just ci-verify d74367f3` green (38 steps, 0 failed, 0 skipped); M64b: T64.9 built 2026-12-01, K64.1 and K64.2 holding and K64.3 after one recovery (`docs/results-lss-parity.md` §14); T64.10 built 2026-12-01, K64.2 firing twice and holding on Q4's fallback, `align-self` honoured under the opt-in `margin` feature (§15 there); T64.11 built 2026-12-01, K64.2 holding and K64.3 after one recovery (§16 there); T64.12 built 2026-12-01, K64.2 holding and K64.3 after two recoveries (§17 there); T64.13 stopped 2026-12-01 on K64.7, K86b firing on instruction counts too, so M86's stop stands and T64.13 and T64.14 do not ship (§18 there); T64.15 built 2026-12-01, K64.1, K64.2, K64.3 and K64.9 holding (§19 there); T64.16 built 2026-12-01. M64b is built through T64.16.** The owner's decisions taken 2026-11-28 (§6); T64.0 built the same day, its counter baselines taken 2026-12-01 (`docs/results-lss-parity.md` §3); T64.1 built 2026-12-01, K64.8 holding (§6 there); T64.2, T64.3 and T64.4 built 2026-12-01, K64.4 holding (§7–§9 there); T64.5 built 2026-12-01, K64.4 and K62.1 holding (§10 there); T64.6 built 2026-12-01, K64.2 holding after one recovery, K64.5 and K64.6 holding (§11 there); T64.7 built 2026-12-01, K64.5 holding (§12 there); T64.8 built 2026-12-01, K64.2, K64.5 and K64.6 holding (§13 there). Written 2026-11-28 against `38b68627`**, on the
> owner's request of the same day, after M62 (`docs/plan-lss-selectors.md`,
> closed at `37d8f21a`) and M63 (`docs/plan-style-capabilities.md`, closed
> at `2bd17701`) closed green. This is the fourth of four steps towards
> Lumen's `.lss` feature set. It is planned from M63's §6 list "re-checked
> against the code as it is then, like every other milestone's T.0" (the
> owner's decision of 2026-09-29), plus the three things that joined the
> list later: T63.5's fill table, M62's deferred states, and M63's open
> items (`docs/results-style-capabilities.md` §9).
>
> **Read §1.6 first, then §6, then §3.** §1.6 is what M63 left in every
> budget, and it is close to nothing. §6 holds the questions only the owner
> can answer; several tasks below exist only if a question is answered as
> recommended. Nothing here is built until they are answered.

*Each task is one commit and ends with `just test` green. Task ids go in
commit subjects. Every gate names the injection that must turn it red,
and shows that it accepts good input. A task that changes emitted layout
code runs `just stack`; a task that touches the cascade runs
`scripts/check_text.sh` beside `just firmware-delta` (M63 §8.2 item 10).*

## 0. What must not get worse

M64 inherits M63's two rules and the budgets it ended on:

- **Every per-node byte is paid on every target.** `Style` and
  `NodeState` are per node; `Patch` is per rule, in `.rodata`. M63 used
  almost all of them (§1.6).
- **A tree that does not use a feature must not pay for it** (K63.2, read
  on instruction counts since T63.6). Two of M63's six capabilities,
  margin and opacity, fired it with every recovery tried, and ship as
  opt-in core features (`margin`, `opacity` in
  `crates/fulgurite/Cargo.toml`).
- **M61's K1 and K2** hold for every sheet that uses none of M64's
  syntax: byte-identical firmware, and `include_lss!` under 100 ms of
  warm build (`docs/results-lss.md`, K2).

## 1. Where things stand, at `38b68627`

Every §6.1 and §6.2 entry of `docs/plan-style-capabilities.md`, then the
three later additions. For each: what exists (file:line at `38b68627`),
what is missing, a rough size (S under a day of commits, M one task, L
more than one task or a design record first), and the per-node cost risk.

### 1.1 M63 §6.1, the large and design-level items

1. **Transitions, `animation`, `@keyframes`.**
   - *Exists.* `Animated<T>` and `Easing` (`Linear`, `EaseIn`, `EaseOut`,
     `EaseInOut`) in `crates/fulgurite/src/anim.rs:33` and `:103`.
     M86/T86.1 shipped the data path for the hover and press shade only:
     `Style::transition` (tens of ms, `style.rs:978`), `.lss`
     `transition-duration` (`crates/fulgurite-lss/src/lower.rs:505`,
     `Takes::Millis`), the levels in `NodeState::paint_mix` bits 0–15
     (`crates/fulgurite/src/desc.rs:436`), and the blend in `ops::shaded`
     (`ops.rs:1266`) behind the core feature `transitions`
     (`Cargo.toml:99`).
   - *Missing.* **Anything that writes the levels**: M86 stopped at T86.1
     on K86b, so T86.2's host table, T86.3's focus ring and T86.4's
     defaults were never built (`docs/plan-transitions.md`,
     `docs/results-transitions.md` T86.1). No other property is
     interpolated, and there is no `transition-property`, no timing
     function in `.lss`, and no `@keyframes` or `animation`
     (`crates/fulgurite-lss/src/parser.rs:182` refuses both by name).
   - *A fact the M86 verdict predates.* **K86b was judged on interleaved
     wall-clock timings**, and its quiet-machine re-measure found a
     shift of distribution, not a branch executing ("`idle (floor)` lays
     nothing out, so its two high runs are code placement").
     M63 moved K63.2 to instruction counts after T63.2 measured ±7% of
     timing from struct size and placement alone, with flat counts
     (`docs/plan-style-capabilities.md` §8.6, 2026-11-25). **K86b has
     never been read on counters.** That is Q10. (Read 2026-12-01 by
     T64.13: it fires, `docs/results-lss-parity.md` §18.)
   - *Size.* Finishing M86 is M (its three planned tasks). Paint-property
     transitions are L. `@keyframes` is L on top of transitions.
   - *Per-node risk.* None in the structs if the levels stay in
     `paint_mix` and an interpolated colour is written into fields
     `NodeState` already has (`bg`, `fg`, `border_color`, the fade). The
     risk is K86b's own: a load, a test and a branch in `shaded` for every
     node on every painted frame.

2. **`@media` and container queries.**
   - *Exists.* The refusal (`parser.rs:182`; `crates/fulgurite-lss/src/tests.rs:97`).
     `@sheet` blocks chosen by `Program::style_by`
     (`crates/fulgurite-shell/src/program.rs:971`), which re-cascades when
     a key over *application state* changes. `Program::on_theme`
     (`program.rs:1280`) hands the desktop's light or dark theme to the
     application. `Host::resize` (`crates/fulgurite-shell/src/lib.rs:1375`)
     and `Host::set_scale` (`lib.rs:1568`) are where a viewport query
     would be evaluated. The shell's `SheetBuf` (`style.rs:3320`) is a
     sheet sorted when it is built.
   - *Lumen's queries:* width, height, scale, platform, pointer, and a
     container's width and height.
   - *Missing.* Lowering a media block, evaluating its query on resize,
     scale and theme, and composing the matching blocks into one sorted
     sheet.
   - *Size* M. *Per-node risk* none: it is a choice of sheet, made by the
     host, and the cascade does not change.
   - **Container queries** make an ancestor's laid-out size an input to
     the cascade, which runs before layout: a layout, a cascade and a
     second layout per frame, or a frame late. That is a design question
     about the frame, not a style property (§4, Q1).

3. **Run-time classes** (Lumen's `.value.pos` toggled at run time).
   - *Exists.* `NodeDesc::classes: &'static [&'static str]`
     (`desc.rs:49`), so a node's classes are its type's. The workarounds
     are `@sheet` with `style_by` (the whole tree re-cascades on a key
     change) and `Host::restyle_subtree` (`lib.rs:1336`). M62/T62.7b's
     machinery is the nearest fit: a host-side snapshot
     (`style::WidgetStates`, `style.rs:4613`), re-asked after `update` and
     at the frame's end (`style::restyle_widget_states`, `style.rs:4672`),
     lent to the matcher through `Interaction` (`style.rs:1877`), and a
     `StateSet` of which 8 of 16 bits are used (`style.rs:1774`–`:1814`).
   - *Missing.* A way to declare a class as dynamic, a source for its
     value, and the match.
   - *Size* M. *Per-node risk* none if the value lives in a host-side
     snapshot as `WidgetStates` does; the cost is per frame, in the
     re-ask, and `Interaction` already carries a borrowed slice.

4. **`transform`, `transform-origin`, `z-index`, `filter`, `blend-mode`,
   `backdrop-filter`, and a true opacity layer.**
   - *Exists.* `Cmd` has fourteen variants (`crates/fulgurite/src/display.rs:186`–`:357`)
     and none is a transform or a layer; a `Cmd::Path` carries its own
     transform (M82). `Glass<W>` (`crates/fulgurite-widgets/src/glass.rs:55`)
     is the backdrop filter, as a widget. The GPU backend keeps two
     ping-ponged scratch targets for backdrop passes
     (`crates/fulgurite-wgpu/src/lib.rs:360`), the nearest thing to an
     offscreen layer; the software canvas has none. `ALIASES` refuses
     `blend-mode` and `mix-blend-mode` (`lower.rs:574`–`:575`).
   - *Decided already.* **Arbitrary z-order is rejected on the record**
     (`docs/plan-iced-roadmap.md` §1.3): paint order is tree order, and
     retention, the journal and clip balance rely on it.
   - *What the layer would fix.* M63's opacity multiplies colours, so
     overlapping children double-blend, glass and a shader's own output
     are not faded, and the focus ring is not
     (`docs/results-style-capabilities.md` §9, last item; pinned by
     `crates/fulgurite/tests/opacity.rs:343`).
   - *Size.* The layer is L in each renderer: an offscreen target, a
     composite, retention of a layered subtree, and the raster path's
     zero-allocation gate. `filter` and `blend-mode` need the layer. A
     translate-only `transform` is M (a `Painter` wrapper like `Faded`,
     and a hit-test offset); rotation and scale are L (text and images
     rasterised under a transform).
   - *Per-node risk.* At least a flag per node, read at every child paint
     site — opacity's per-child shape, which fired K63.2.

5. **`font-family` per node, and italic.**
   - *Exists.* `Painter::text_spaced` (`display.rs:1310`) takes a size, a
     weight, a line height and an alignment, and no family or style.
     `FontStack` (`crates/fulgurite-shell/src/text.rs:55`) holds a
     regular face, a bold face parsed on first use, and fallbacks; it
     chooses by character and weight (`text.rs:1944`). `Markdown` has no
     italic, by M27/T27.12's reasoning.
   - *Missing.* Everything: a family or style parameter on a required
     `Painter` method (19 implementations moved for T63.3's alignment),
     a byte on `Cmd::Text`, a byte in each struct, the text memo's key
     (`MeasureKey`), the device's baked faces, and the fonts seam
     (`docs/seams-decision.md`).
   - *Size* L. *Per-node risk* a byte in `Style` and one in `NodeState`.

6. **Layout axes as style** (`display`, `flex-direction`, `flex-wrap`,
   `grid-template-*`, `grid-row`/`-column`).
   - *Exists.* Axes are derive attributes: `row`, `column`, `stack`,
     `wrap` and `grid` (`crates/fulgurite-macros/src/lib.rs:525`–`:534`),
     with `columns = n` for a grid, and each emits its own layout body.
     The tree's shape is a type.
   - *Size.* A direction-only axis (row or column chosen by a style byte,
     both bodies compiled) is M to L. Anything more is a redesign of the
     static tree. Q2 asks before anything is built, as M63 §6.1 requires.

### 1.2 M63 §6.2, the framework items not chosen for M63

7. **`justify-content`.** Nothing: no `justify` outside the `.lss` tests.
   A row's free main-axis space goes to its `Fill`, `FillPortion` and
   `Flexible` children, and a row with none leaves it at the end. *Size*
   M, in the derive's row and column `place`. *Per-node risk* three bits
   of `Style`, read once per container per layout, never by paint.
8. **`flex-grow`, `flex-shrink`, `flex-basis`.** Grow is
   `Length::FillPortion` and `Length::Flexible` (M85/T85.1, `style.rs`'s
   `Length`); basis is `width` and `height`. **Shrink needs a second
   pass**: a derived row lays every child out exactly once (`Flexible`'s
   rustdoc), and shrinking an overfull row means laying its children out
   again under smaller limits. Decided against (§4).
9. **`align-items` against `align-self`.** `Style::align` (`style.rs:853`,
   the enum at `:447`: `Start`, `Center`, `End`, `Fill`) is a container's
   cross alignment for all its children, which is `align-items`. There is
   no per-child override. *Size* M. *Per-node risk*: the parent reads it
   for every child in every derived body, which is margin's shape, and
   margin fired K63.2 (`docs/results-style-capabilities.md` §5.3).
10. **`row-gap` and `column-gap`.** `Style::spacing` (`style.rs:816`) is
    one gap; a `wrap` or `grid` uses it between items and between lines
    (`crates/fulgurite-macros/src/lib.rs:1042`, `:1235`). *Size* S to M.
    *Per-node risk* a byte, read once per flow container per layout.
11. **`position` and `inset`.** **Rejected on the record**
    (`docs/plan-capabilities.md`, "out-of-flow positioning"): a node's
    parent is a `const` in the table. `Pin` (`crates/fulgurite-widgets/src/surface.rs:305`)
    offsets a child inside its own slot, and a `stack` with a `Pin`
    overlays. `ALIASES` answers `left`, `top`, `right`, `bottom` and
    `inset` with that reason (`lower.rs:568`–`:572`).
12. **`overflow` as style.** Clipping is `Node::clips_children`, per
    type (`crates/fulgurite/src/widget.rs:546`; `ScrollView`, `Pin`).
    *Missing* a style bit a derived container honours in paint and in
    hit testing, so the two agree (`docs/text-and-scrolling-decisions.md`
    A1). *Size* M. *Per-node risk* a bit in `Style`, and a bit `paint`
    and `hit` can read, which `paint_mix` bits 24–31 can hold (§1.6).
13. **Borders per side.** `Style::border_width: u8` and `border_color`
    (`style.rs:896`, `:898`); `Cmd::StrokedRect` has one width
    (`display.rs:230`). *Missing* three widths at least, and per-side
    colours if CSS's shape is followed. *Size* M. *Per-node risk* at least
    3 B in each struct, past every spare byte (§1.6, Q3).
14. **Typography.**
    - `line-height`: **done** (M80/T80.2; `style.rs:921`, `lower.rs:493`).
    - `text-wrap`: **done in another spelling**, `text-overflow: wrap |
      clip | ellipsis` (`TextOverflow`, `style.rs:560`; `lower.rs:418`).
    - `letter-spacing`: missing; it changes measurement and placement, so
      the text memo, the shaper's path and the baked faces. L, with
      item 5.
    - `text-decoration`: missing. An underline or a strike is a `Line` a
      `Label` paints at its run's baseline; measurement does not change.
      M. The two bits fit in `TextFlow`'s host alignment byte
      (`style.rs:667`) and in `NodeState::text_align`, if that byte is
      copied raw and decoded at paint (T63.3's lesson).
    - `font-features`, `font-variation`: missing; shaper features, and
      the Basic path has none. Decided against (§4).
    - `selection-color`: a widget field, `Selectable::selection_color`
      and `TextArea::selection_color`
      (`crates/fulgurite-widgets/src/selectable.rs:62`,
      `textarea.rs:137`), defaulting to a tint of the text colour
      (`selectable.rs:356`). The palette has no selection `Role`
      (`style.rs:1647`–`:1661`). A role is S and costs no node anything.
15. **Widget states with no model yet** (M62 §2.3).
    - `:disabled` has a model and is refused for a different reason:
      `Style::disabled` (`style.rs:1022`) is a field the cascade writes, so
      the cascade would match on its own output (`lower.rs:723`). It is
      read by hit testing, focus and paint (`ops.rs:188`, `:1130`;
      `pass.rs:2030`).
    - `:readonly` has a model: `TextInput::read_only`
      (`crates/fulgurite-widgets/src/input.rs:195`), published to the
      agent as `readOnly` since M80b. It is not in `StateSet`.
    - `:required`, `:invalid`, `:busy`: no widget models them
      (`lower.rs:725`–`:727`).
    - `:mixed`: accesskit's `Toggled::Mixed` is a value the agent can
      publish (`crates/fulgurite/src/observe.rs:530`), and no widget
      constructs it.
    - `StateSet` has 8 free bits; `Fields` has 8 (24 of 32 used,
      `style.rs:1375`).
16. **`calc()`, layout-dependent `%`, units, nesting, `!important`.**
    - Units are none, `px`, `%` and `ms` (`crates/fulgurite-lss/src/ast.rs:192`).
      `%` is accepted for colour channels and `opacity` only;
      `crates/fulgurite-lss/src/colour.rs:11` defers a length `%`,
      because it needs layout. There is no `s`, `deg` or `turn`.
    - Nested rules (`&`) and `!important` are refused by name
      (`parser.rs:379`, `:568`; `lexer.rs:40`).
    - Lumen evaluates `calc()` only inside relative colour functions, and
      parses `!important`.
    - Each is S, at compile time, except a length `%`: of which offer,
      under a `Shrink` parent, is the question CSS answers with a second
      layout. Decided against (§4).

### 1.3 T63.5, dropped from M63

17. **A fill table written in `.lss`** (M63 §8.6 Q5). Gradient backgrounds
    exist: `Fill` (`style.rs:1676`: stops, a role per stop, a shape),
    `Program::fills(&'static [Fill])` (`program.rs:1440`), and `.lss`
    `background-fill: <index>` (`lower.rs:496`). *Missing* writing the
    table in the sheet and naming its entries. *Size* S to M, all at
    compile time. *Per-node risk* none: the index byte exists.

### 1.4 What M62 deferred

18. **`:selected`, `:mixed`, and state rules on rows**
    (`docs/lss-selectors-decision.md` §3.2 and Q3, taken 2026-11-23). A
    selection is a row's or a part's, never a main-table node's. `Repeat`
    paints its own row tints (`hover_rows`, `select_rows`, `current`;
    `crates/fulgurite/src/repeat.rs:191`–`:332`), and so do the choosers
    and `Select`. An arena's style is per template, not per row
    (`crates/fulgurite/src/arena.rs:145`). The record named the way in:
    lower a colour-only state rule on a row to the paint-time,
    per-instance tint the widget already draws. *Size* L, with a design
    record first. *Per-node risk* none if the looks live per template.

### 1.5 What M63 left open

From `docs/results-style-capabilities.md` §9 and the plan's "Built" texts:

19. **Margin and opacity are opt-in**, "for now" (the owner, 2026-11-25),
    and "a later recovery that brings the default build under K63.2 may
    flip it". No recovery is known for either.
20. **A margin is honoured by the five derived axes only**, not by a
    hand-written container, an `Either`, `List`, `Dyn` or a `Repeat`
    row's root; the lint reports it. A limit by design.
21. **The layer's three differences** (item 4).
22. **`Style`'s size depends on the build** (108 B on a host, 104 B on the
    target) since T63.3, which M86 had avoided.
23. **rustc's ordering of one-byte fields is a firmware cost** and nothing
    pins it; **`ops::BORROW_OWN_STYLE`'s copy arm costs the firmware more
    than the copy it stands for**. Both are recorded, not defects.
24. **The bench's `paint_sink.rs` forwarder inherits all eleven provided
    `Painter` methods** (`benches/src/bin/paint_sink.rs`), the `Deferring`
    shape AGENT.md warns of. It paints only rects, so it measures what it
    claims. T64.0 makes it forward.
25. **Lavapipe's shadow interior under a translucent card** is
    lavapipe's (results §10): nothing for M64.

### 1.6 What the budgets leave

At M63's close, from `docs/results-style-capabilities.md` §1 and the
size asserts (`crates/fulgurite/tests/cursor.rs`,
`crates/fulgurite/tests/padding_longhands.rs`,
`fixtures/embedded/src/lib.rs`):

| resource | used | bound | left |
|---|---|---|---|
| `Style`, host | 108 B, 106 of them used | 108 B (K63.1, owner) | **2 B** of tail padding |
| `Style`, target | 104 B, all used | 104 B (`fixtures/embedded`) | **0** |
| `NodeState` | 96 B, 95 used | 96 B (Q2, owner) | **1 B**, which costs `crossover` 1.5–1.7% of its instructions filled with nothing reading it (T63.4's design record); and **`paint_mix` bits 24–31**, always 0 today (`desc.rs`, its rustdoc) |
| `Patch`, host | 168 B | 168 B (Q3, owner) | **0** |
| RAM per 100 nodes | 19.9 KB host, 19.5 KB target | 24 KB (D4) | about 41 B a node, if a bound is raised |
| `Fields` | 24 of 32 bits | — | 8 bits |
| `StateSet` | 8 of 16 bits | — | 8 bits |
| paint-only firmware `.text` | 0.87% off its headline | 1% (`scripts/check_text.sh`) | about 0.13%, roughly 22 B of 170 |
| cascade delta | 2,258 B | 2,304 B (`scripts/check_text.sh`) | **46 B**; M63's 2,604 B allowance was M63's own |
| K4 | — | 550 B a task on `firmware_interactive` | per task |
| `just stack` | 2,360 B at most | 4,096 B | 1,736 B |

**What this means for M64.** No capability can be honoured on a
firmware: 22 B of headline is not one. No new `Patch` field fits until
`Patch` gives something back. A host has two bytes of `Style` and eight
bits of `NodeState`, and every M64 capability that is stored per node
has to fit there, in a host-side table, or behind an opt-in feature, or
ask the owner for more (Q3).

## 2. Decisions this plan proposes

The owner's are §6; these are the plan's, and each can be overruled
there.

### 2.1 Nothing M64 adds is honoured on a firmware

A compile-time feature (nesting, `calc()`, `@fills`, `!important`)
lowers to setters that exist, so a firmware sheet may use it and pays
nothing (K1). Every run-time capability is host-only: under `rich-style`
(which `std` implies and no firmware enables), or under an opt-in core
feature where K64.2 fires. A firmware stores none of it, and a rule
setting it there is `W1010`, margin's off case.

### 2.2 Where a new field lives, in order of preference

1. **Nowhere**: lowered at compile time.
2. **A host-side table** keyed by node or by template, as `WidgetStates`
   and `Program::fills` are: no per-node byte.
3. **A spare byte or bit**: `Style`'s two host bytes, `paint_mix` bits
   24–31, the spare bits of `TextFlow`'s host alignment byte.
4. **An opt-in core feature**, M63's precedent, when K64.2 fires.
5. **Growth**, only on the owner's word with the figure (Q3).

The two host bytes of `Style` are allotted here so two tasks do not
spend them twice: **byte A** holds `justify-content` (3 bits),
`align-self` (3 bits) and the clip bit (1 bit); **byte B** holds the
cross gap. Both are `rich-style` only, so the target's `Style` stays
104 B. `NodeState` keeps its last byte spare; the clip bit is
`paint_mix` bit 24.

### 2.3 `Patch` gives bytes back before anything takes one

`Patch` is full at 168 B. Eight of its fields are `Option<f32>`
(`spacing`, `radius`, `font_size`, `font_weight`, `shadow`,
`pressed_dim`, `hover_dim`, `line_height`), 8 B each; a presence mask and
bare `f32`s are 4 B each and one mask byte, which is **about 31 B back**
(an estimate; T64.1 measured **28 B**, 168 → 140, `docs/results-lss-parity.md` §6). The shape is T62.1's, which
`padding_sides`, `limits_set`, `margin_sides` and `shadow_set` already
use. The cost lands in `Patch::apply_to`'s arms, which the cascade
firmware links, so T64.1 has its own kill rule against the cascade
delta's 46 B.

### 2.4 Transitions move paint, never layout

Only properties paint reads are interpolated: colours, the fade, the
hover and press levels. A `width` that transitions would re-lay its
subtree on every frame of the transition, which defeats `Boundaries` for
its whole duration. `transition-property` naming a layout property is a
compile error that says so.

### 2.5 Classes, media and states are cascade inputs from host snapshots

Following T62.7b: the cascade reads a snapshot the host keeps, never the
tree, and the host re-cascades and marks only what changed. A dynamic
class is a bit a rule names, like a widget state; a media block is a
sheet the host includes or not; `:disabled` and `:readonly` are
`StateSet` bits.

## 3. Tasks

Split in two halves, each closing on its own `just ci-verify` (Q12):
**M64a** (T64.0–T64.8) is syntax and cascade inputs and adds no per-node
storage; **M64b** (T64.9–T64.16) is layout, paint and motion. Within each
half the order is the dependency order.

### M64a — syntax and cascade inputs

#### T64.0 — the gates first

Following T63.0:

- **The `.lss` gates**, committed ignored in
  `crates/fulgurite-lss/src/tests.rs` as `t64_*`, each with its red
  today: "nested rule `&`", "`@media` is not in v1", "`!important` is
  not in v1", an unknown `calc`, an unknown at-rule `@fills`, and each
  refused state. Each one's refusal half goes through M63's check that a
  refusal is for the value, not for a missing property.
- **The size row**: `tests/cursor.rs` gains M64's bound beside K63.1's,
  `Style` at most 108 B host and 104 B target, `NodeState` at most 96 B,
  `Patch` printed against its bound.
- **The counter baselines** at the commit M64 starts from, by M63's
  method (`perf stat` user-mode instructions, pinned, ASLR off, minimum
  of two): `crossover` (`10/static`, `either45/static`, `1k/static`,
  `1k/wrap+grid+stack`), the `grid` forced `mark_all` loop, `cascade`
  `k62.2`, and `appearance` `still` and `hover` for Q10. Each arm is
  shown to move under a cost injection, as T63.0 did; an arm that does
  not move cannot judge a task.
- **The firmware baselines**: `just firmware-delta` and
  `scripts/check_text.sh` at the base, every binary's `.text` and
  `.rodata`, and `just stack`.
- **`paint_sink.rs` forwards every `Painter` method** (item 24). *Gate:*
  the bench's forwarder joins `tests/overlay.rs`'s every-command check.
  *Injection:* leave `line` inherited; the check names the missing kind.

**Built 2026-11-28, and its counter baselines taken 2026-12-01** (the figures are
`docs/results-lss-parity.md` §2–§5):

- **The `.lss` gates**, `8da0d898`: `t64_2` (nesting), `t64_3` (`calc`
  and `s`), `t64_4` (`@fills`), `t64_5` (`!important`), `t64_6`
  (`:readonly`, `:disabled`) and `t64_7` (`@media`), each ignored with
  its red by name. The refusal halves go through
  `t64_refused_for_its_reason`: M63's check plus the refusals each
  syntax meets *today*, because three of the refusal halves (a
  `:disabled` rule setting `disabled`, `!importnt`, both refused `@media`
  queries) would otherwise pass on the "not in v1" error once their
  lowering half is green. It is held both ways by a test that runs now.
  T64.8's gate is the derive's, not the sheet's, and is its own.
- **The size row**, `0fce542c`: `k64_1_m64_keeps_m63s_struct_bounds`,
  `Style`'s bound read from `ops::HONOURS_LIMITS` (`rich-style`). Fired
  under an added field on each of the three structs.
- **The forwarder**, `4dd5d4e2`: `benches::fwd::Fwd` overrides every
  method, and the check is `crates/fulgurite/tests/support/every_command.rs`,
  shared by `tests/overlay.rs` and `benches/tests/paint_sink.rs`. `line`
  inherited goes red naming `Line`; so do six more of the provided
  methods; `text_weighted` inherited stays green by design.
- **`BENCH_ONLY` reaches `bench_cpu`**, `9f1a7225`, so `cascade` `k62.2`
  can be counted alone; M63's `k62.2` counts were of all five K62 rows.
- **The firmware baselines** at `5f7ee17d`: every binary's `.text` and
  `.rodata`, `scripts/check_text.sh`, `just stack` and
  `scripts/check_bss.sh`, all green, every Δ +0.
- **The instruction-count baselines, taken 2026-12-01** once
  `perf_event_paranoid` read 1 (it read 4 when T64.0 was built): every
  arm at `5f7ee17d` and at `8bcc4e2c`, which agree, `k62.2` alone at
  `8bcc4e2c` only, since `BENCH_ONLY` reaches it from `9f1a7225`
  (results §3). On interleaved timings (results §4) every arm moves
  under T63.0's 16-step injection **except `cascade` `k62.2`**, which ran
  ×0.97 under it and moves only at 128 steps (×1.50); on the counters
  every arm moves, `k62.2` by +0.62% against a run-to-run spread of four
  instructions. So K64.8 is judged on counters.

#### T64.1 — `Patch` gives its bytes back

§2.3. The eight `Option<f32>` fields become bare `f32`s under one
presence byte, behind private fields with the setters as the only way
in, as `Limits` did. Every hand-written `Patch` literal moves (Q6).

*Gates:* every setter, applied alone to a default `Style`, changes
exactly its own field and sets exactly its own bit, held for all 24
`Fields` entries; `lss_parity.rs` agrees; `size_of::<Patch>()` printed
with its new bound, which T64.1 lowers to what it measures.
*Injection:* two setters share a mask bit; the per-setter check names
both.
*Kill:* K64.8.

**Built 2026-12-01** (the figures are `docs/results-lss-parity.md` §6):

- **`Patch::scalars`**, a `Scalars`: the eight as `[f32; 8]` and a
  presence byte, both private, so the only writes are the setters and
  the only reads `Scalars::spacing` and its siblings, which answer `None`
  for an unset value. `Patch::apply_to`, `needs_repair`, `repairs` and
  `fields` read the mask. No hand-written `Patch` literal in the
  workspace set any of the eight, so none moved; the `.lss` lowering
  emits setters, and `check_lss_setters.sh` holds every setter to its
  declaration as before. The one reader outside the crates was the
  scratch crate `scripts/lss_tracking.sh` writes (`r.patch.font_size`),
  which `cargo check --workspace` cannot see and `just fixtures` found.
- **The gate**, `crates/fulgurite/tests/patch_setters.rs`: all 44
  setters, each alone, covering the 24 `Fields` a patch can set; each
  must change exactly its own `Style` fields, report exactly its own
  `Fields` bit, and set exactly its own scalar (or none). **Two bases**,
  because an unset scalar is stored as `0.0`: on `Style::default()`,
  whose spacing, radius, shadow, dims and line height are all 0, a patch
  that applied an unset value changes nothing visible.
  *Red:* `RADIUS` given `SPACING`'s bit, the plan's injection: 6 failures
  naming both setters on all three checks ("spacing: the scalars it sets
  are [("spacing", 13.0), ("radius", 13.0)]"), and the composition test
  read spacing back as 9.0, not 1.0. `apply_to` writing spacing without
  testing its bit: 43 of 44 setters fail, every one on the second base
  and none on the default — so the default base alone could not have
  seen it. `lss_parity.rs` stays green: it compares whole `Patch`es,
  which derive `PartialEq` over the mask and the values.
- **The size**: 168 → **140 B**, 28 B back against §2.3's estimate of 31,
  and no tail byte free. K64.1's bound is lowered to 140.
- **K64.8 holds**: `k62.2` **−1.94%** on instructions (a control with
  the parent's 168 B reads −1.84%, so most of it is the code), every
  other arm flat; the cascade delta **2,212 B** of 2,304, −46 B.

#### T64.2 — nested rules

`#card { &:hovered { … } .title { … } > .icon { … } }` desugars at parse
time to the compounds and chains M62 already lowers: `&` joins its
compound to the parent's, a bare selector is a descendant step, `>` a
child step. Both readers, `include_lss!` and the run-time reader, take
it, and `@sheet` and `@theme` blocks may contain it. `&` at the top
level is refused.

*Gates:* each nested form lowers to the same rules, in the same order, as
its written-out sheet; `lss_parity.rs` gains a nested fixture.
*Injection:* drop the parent prefix when desugaring `&`; the nested
`:hovered` rule then matches every hovered node, and the equality test
names the rule.
*Kill:* K64.4.

**Built 2026-12-01** (the figures are `docs/results-lss-parity.md` §7):

- **In the parser, not the lowering** (`crates/fulgurite-lss/src/parser.rs`,
  `join`): a nested rule becomes the rules it stands for before the syntax
  tree is built, so `ast::Rule` still has no nested rules, and the
  lowering, `include_lss!`, the run-time reader and `@sheet` see only the
  written-out form. `&` joins the parts glued to it to the parent's
  subject (`&:hovered`, `&.wide`), and `& .x` and `& > .x` leave the
  parent's compound as it is; a bare selector is a descendant step and a
  leading `>` a child step; both sides' comma lists multiply,
  parent-major. The parent's declarations are one rule, emitted before its
  nested rules, which follow depth first in source order; a parent with
  nested rules and no declarations of its own emits no empty rule. A body
  item is a nested rule when it starts with `&` or `>`, or when a `{`
  comes before the `;` or `}` that would end a declaration
  (`button:hovered { … }` and `color: #fff;` start alike).
- **Where the plan was wrong.** "`@sheet` and `@theme` blocks may contain
  it": an `@theme` block holds palette roles, not rules, so there is
  nothing in it to nest; `@sheet` takes nested rules. And the plan named
  no bounds: **two were added**, because each level recurses and comma
  lists multiply — a hostile file could otherwise run the parser out of
  stack, or a kilobyte lower to millions of rules. Rules nest at most
  **8** deep (`MAX_NESTING`) and one nested rule stands for at most **256**
  selectors (`MAX_JOINED`); both are named errors, held both ways
  (`t64_2_nesting_bounds_hold_both_ways`: 8 deep and 16 × 16 accepted, 9
  deep and 16 × 17 refused). `&` stands only at the start of a nested
  selector (`.x &` is refused by name); CSS's `&` anywhere was not needed
  by anything in the plan.
- **The gates.** `t64_2` un-ignored, and `t64_2_every_nested_form_lowers_as_written_out`
  beside it for the forms above; `fail_nested` now refuses a top-level
  `&` (it refused every nested rule until now), and `pass_nested.lss`
  with its twin `pass_nested_flat.lss` are compared by `include_lss!` in
  `pass_nested.rs` and read both ways by `lss_parity.rs`, top level and
  `@sheet loud`.
  *Red:* the plan's injection, `join` dropping the parent's parts for
  `&`: `t64_2` fails "rule 1: the nested sheet lowers to `:hovered`, its
  written-out twin to `#card:hovered`", the forms test "rule 2: nested
  lowers to `.wide:hovered`, written out to `#card.wide:hovered`", and
  `pass_nested.rs` fails its `NESTED == FLAT` assertion under trybuild.
  `lss_parity.rs` stays green under it, as it must: both readers lower the
  same desugared rules, so it holds them to each other and not to the
  written-out form, which is the other three gates' job.
- **K64.4 holds**: every firmware byte-identical (`just firmware-delta`,
  `check_lss_parity.sh`), and K2 +8 ms (tally) / +58 ms (showcase).

#### T64.3 — `calc()` and units

`calc()` over numbers, `px`, `ms` and `$tokens`, with `+ - * /` and CSS's
precedence, evaluated when the sheet is lowered; mixing units, or a `%`
of a length, is refused at `file:line:col`. `s` beside `ms` (`0.15s`),
and `deg` and `turn` for a gradient's angle (T64.4).

*Gates:* `calc(2px + 3 * 4px)` lowers to `14px`; `calc(1px + 1ms)` and
`calc(50%)` on a length are refused for their value; `0.15s` lowers as
`150ms`.
*Injection:* evaluate left to right; the first case lowers to `20px` and
is named.
*Kill:* K64.4.

**Built 2026-12-01** (the figures are `docs/results-lss-parity.md` §8):

- **Parsed as an expression, evaluated in the lowering.** `calc(` has a
  grammar of its own in the parser (`calc_sum`, `calc_product`,
  `calc_term`), so precedence is the tree's shape, into `ast::Calc`; the
  lowering substitutes its `$tokens` (a token may hold a number or a
  `calc` itself), evaluates it in `f64` and hands the property the number
  as `.lss` would write it (`f32`'s shortest text), so every property
  takes a `calc` and judges its answer by the rules it already has,
  inside a function (`fixed(calc(..))`) and a list
  (`padding: calc($gap / 2) 4px`) too. CSS's dimension rules: `+` and `-`
  join like with like, one side of `*` is a bare number, `/` divides by a
  bare non-zero number. **Every `%` inside `calc` is refused**, not only a
  length's: the plan named the length case, but no property that takes a
  `%` today (colour channels, `opacity`) needs a computed one, and a
  rule per property would be the first place the two could disagree.
- **Units.** `s`, `deg` and `turn` lex everywhere. A duration takes `s`
  outside `calc` by moving the decimal point three places in the text
  (`thousandths`), so `0.15s` is exactly `150ms` with no float between;
  inside `calc`, `s` is ×1,000 and `turn` ×360, and the answer is in `ms`
  or `deg`. No property takes an angle until T64.4.
- **Two bounds the plan did not name**: parentheses nest at most 16 deep
  (`MAX_CALC_DEPTH`), because each is a recursion of the parser; held
  both ways (16 accepted, 17 refused). And **one `calc` has at most 64
  operands** (`MAX_CALC_OPERANDS`), found by a security review of the
  first cut: a sum or product is a left-nested tree, so a flat
  `calc(1px + 1px + …)` of 100,000 operands was a tree 100,000 deep, and
  the evaluation or its `Drop` overflowed the stack — a crashed dev window
  through the live reader, a crashed rustc through `include_lss!`. The
  depth bound never saw it. Held both ways through the run-time reader
  (`tests/lss_live.rs`: 64 accepted, 65 and 100,000 refused at
  `file:line:col`); before the bound, the 100,000 case aborted the test
  binary with "has overflowed its stack" (SIGABRT).
- **The gates.** `t64_3` un-ignored, and `t64_3_every_calc_form_and_refusal`
  beside it: parentheses, a nested `calc`, a token holding a `calc`,
  `s` and `ms` mixed, a function and a list, the print round trip, and
  thirteen refusals each by its reason. `pass_calc.lss` and its twin
  `pass_calc_flat.lss` are compared by `include_lss!` (`pass_calc.rs`)
  and read both ways by `lss_parity.rs`.
  *Red:* the plan's injection, one precedence evaluated left to right
  (`calc_sum` taking `*` and `/` beside `+` and `-`). **The plan was wrong
  about what it shows**: `2px + 3 * 4px` read left to right is
  `(2px + 3) * 4px`, which CSS's own unit rule refuses before any `20px`
  could exist, so `t64_3` goes red on "`calc((2px + 3) * 4px)` has
  `2px + 3`, which joins a length and a number", not on `20px`. The forms
  test goes red on values: `fixed(calc(10px - 2px / 4))` 9.5 → **2.0**,
  and `calc(300 + 2 * 150)` 600 → **45,300**.
- **K64.4 holds**: every firmware byte-identical, K2 −14 ms (tally) /
  +72 ms (showcase).

#### T64.4 — the fill table in `.lss` (T63.5, re-scoped)

`@fills { hero: linear-gradient(90deg, $accent, #ffffff); … }` lowers to
a `const` table of `Fill`, as `@theme` lowers to a `Palette`, and
`background-fill: hero` lowers to the index. A stop written as a palette
role keeps the role, so `Host::set_palette` re-resolves it as it does
for a hand-written `Fill`. The program installs the table with
`Program::fills`; nothing in the core changes. It does not overload
`background` (`docs/plan-iced-roadmap.md` §2.4: one declaration per
setter).

*Gates:* the lowered table equals a hand-written one field by field; a
role stop follows a palette change in a rendered frame; a name the
table lacks is refused at build time.
*Injection:* lower a role stop as its resolved colour; the palette-change
test reads the old stop.
*Kill:* K64.4.

**Built 2026-12-01** (the figures are `docs/results-lss-parity.md` §9):

- **The syntax.** `@fills { name: <gradient>; … }`, one table a file, at
  the top level; each entry is CSS's `linear-gradient([<angle> | to
  <side>,] <stops>)` or `radial-gradient([circle] [at <x>% <y>%,]
  <stops>)`, with what the core draws: an angle in `deg` or `turn`
  (T64.3's units), mapped onto `GradShape::Linear`'s convention (CSS's
  `90deg`, left to right, is the core's `0`; the default `to bottom` is
  π/2); a circle to the farthest corner, never an ellipse; a side and
  never a corner, whose CSS angle depends on the box; two to four stops
  (`MAX_STOPS`), each a colour, a token or a palette role with an
  optional `%` position, unwritten positions spread as CSS spreads them.
  Every refusal names the entry and why (fifteen, in
  `t64_4_every_fill_form_lowers_field_by_field`). At most 255 entries, a
  byte's worth with `0` meaning none.
- **The lowering is `lower::FillEntry`, `Fill` field for field**, emitted
  by **`include_lss_fills!("app.lss")`**, a third macro beside
  `include_lss!` and `include_lss_theme!` (a table is not a rule, and
  `Program::fills` takes its own `&'static [Fill]`), and built at run time
  by `lss::load_fills`. A role stop keeps its role and a transparent
  colour until `Fill::resolve` writes the palette's in; slots past the
  last stop hold `Stops::two`'s convention, so a two-stop entry equals the
  hand-written `Stops::two`. `background-fill: name` lowers to the index;
  a number still works, so a table installed from Rust is unaffected.
  **Not built:** the live window does not re-read the table when the file
  is saved, as it re-reads rules: `Program::fills` takes a `'static`
  table, and a live one is a new mechanism the plan did not ask for.
- **The gates.** `t64_4` un-ignored; `t64_4_every_fill_form_lowers_field_by_field`;
  `crates/fulgurite-shell/tests/lss_fills.rs`: both readers' tables equal
  `tests/fill.rs`'s hand-written one field by field (and
  `lower::MAX_STOPS` the core's), the rules agree both ways, and **a role
  stop follows `set_palette` in a rendered frame** — the sheet's `#panel`
  paints `hero`, whose first stop is `$accent`, `LIGHT`'s accent and then
  `DARK`'s; `fail_fill_name` refuses an unknown name at build time,
  naming the table's entries.
  *Red:* the plan's injection, a role stop lowered as `LIGHT`'s accent:
  the rendered test reads stop 0 `Color(49, 92, 222)` after `set_palette(DARK)`
  against the wanted `Color(99, 140, 255)` ("the role stop did not follow
  the palette"), the field-by-field test fails on entry 1's stops
  (`[49, 92, 222]` against transparent), and the lowering's own test on
  entry `b`.
- **K64.4 holds**: every firmware byte-identical, K2 +9 ms (tally) /
  +51 ms (showcase).

#### T64.5 — `!important` (only if Q9 is answered yes)

An important declaration is split off its rule into a rule of its own
whose specificity sorts above every unimportant one; among important
rules, specificity and order decide as before. Sheets are sorted when
they are built (M62's O4), so the cost is a sort key, not a match.

*Gates:* an important `color` beats a later, more specific rule; two
important rules order by specificity; the run-time reader agrees.
*Injection:* ignore the tier; the first case paints the specific rule's
colour, named.
*Kill:* K64.4, and K62.1 (a sheet with no important rule cascades as it
did).

**Built 2026-12-01** (the figures are `docs/results-lss-parity.md` §10):

- **The tier is the specificity key's top bit.** `Complex`'s `u16` key
  packs three five-bit counts, which reach `0x7fff` at most, so bit 15
  was free: `Complex::important` sets it, `Complex::is_important` reads
  it, and `Selector::specificity` returns it unchanged, so the sort, the
  order check in `Stylesheet::new` and the cascade needed no change at
  all, and neither `Complex` nor `Rule` grew. An important simple
  selector (`.loud`) becomes a one-part `Complex`, which matches what the
  simple one matches. The lowering's `Sel` carries `important`, its
  `specificity` adds the same bit, and both readers emit
  `Complex::new(..).important()`; the run-time reader's intern list keys
  on the tier too.
- **The split** (`lower.rs`, `Lower::rule`): the important declarations of
  a rule become a rule of their own, right after it, per selector; the
  others keep their rule and its place; a rule whose every declaration is
  important lowers to the important rule alone. `!` followed by anything
  but `important` is refused by name ("expected `important` after `!`"),
  and inside a function's parentheses the `!` ends the declaration, so
  the function is unclosed (M91/T91.4's hostile input still terminates
  with an error). `fail_important` now refuses `!importnt`.
- **Where the plan was wrong.** T64.0's `t64_5` read the lowered
  `Sheet::base`, "lowered in the order the cascade applies them" — but
  `base` is in source order and `Sheet::select` sorts (M62/T62.5), so it
  now reads `select(None)`. And `Stylesheet::new`'s out-of-order panic
  printed an important selector as its parts alone, so a lowering that
  dropped the tier while the core kept it read "rule 3 (`#title`) is less
  specific than rule 2 (`.n`)" of a `.n` that was important; it prints
  `!important` now (`const`-only; every firmware +0).
- **The gates.** `t64_5` un-ignored; `crates/fulgurite-shell/tests/lss_important.rs`
  cascades `lss_important.lss` through a `Host` from both readers, top
  level and `@sheet calm`: `.loud`'s important colour beats the later
  `#title.loud`, two important rules order by specificity, the
  `font-size` beside the important colour keeps its rule's place (the
  later `#title` still wins it), and a block's rule does not beat a
  top-level important one; `pass_important` holds `include_lss!`'s order
  to the core's `Stylesheet::new` at build time; `lss_parity.rs` reads
  `pass_important.lss` both ways.
  *Red:* the plan's injection, the tier ignored (the lowering's
  `specificity` without the bit and `Complex::important` a no-op):
  `lss_important` fails "include_lss!: `.loud`'s important colour lost to
  a more specific rule", `#title` `Color(34, 34, 34)` against
  `Color(17, 17, 17)`, and its parity test "setup: no rule in the tier";
  `t64_5` fails "the specific rule's colour still wins" (`[34, 34, 34]`).
  The lowering's tier alone dropped, the core's kept: `include_lss!` stops
  the build, "stylesheet out of specificity order: rule 3 (`#title`) is
  less specific than rule 2".
- **K64.4 holds**: every firmware byte-identical, K2 +20 ms (tally) /
  +74 ms (showcase). **K62.1 holds**: the four simple-sheet rows of
  `cascade` within 175 instructions of the parent.

#### T64.6 — `:readonly` and `:disabled`

- `:readonly` is a `StateSet` bit `TextInput` answers through
  `Node::style_state`, re-asked by T62.7b's trigger.
- `:disabled` follows Q7. As recommended, it is two-phase: the cascade
  resolves `disabled` from the rules that name no `:disabled`, then
  applies the `:disabled` rules to the nodes it resolved disabled; a
  `:disabled` rule that sets `disabled` is a build error. Only a sheet
  with a `:disabled` rule runs the second phase.

*Gates:* a `:disabled` rule applies on the frame a non-state rule
disables the node, and reverts on the frame it stops, under both
strategies with the shadow oracle judging `Boundaries`; a `:readonly`
rule follows `read_only`; the agent's `readOnly` and the cascade agree on
every drivable `TextInput`.
*Injection:* run one phase (match before `disabled` is resolved); the
rule applies a frame late, and the oracle names the node.
*Kill:* K64.5, K64.6.

**Built 2026-12-01** (the figures are `docs/results-lss-parity.md` §11):

- **`:readonly`** is `StateSet::READONLY`, in `WIDGET`, so the snapshot
  T62.7b keeps (`WidgetStates`) watches it and `restyle_widget_states`
  re-asks it each pump. `TextInput::style_state` answers it from
  `read_only` (only with `alloc`: below it nothing asks, and the override
  cost the leaf firmware 12 B), and its `observe` now publishes `readOnly`
  through `publish_style_state` from that answer, not from the field.
- **`:disabled`** is `StateSet::DISABLED`, neither an input nor a widget
  state. `cascade_nodes` walks a node with the part unmet; a node it
  resolved disabled, on a sheet that names the state, on the main table,
  is walked again from its seed with the part met (`disabled_phase`, out
  of line). The matcher reads the subject's flag from `Pos`; an ancestor
  step meets none. No snapshot, no trigger: whatever re-cascades a node
  (a sheet, a palette, an input or widget state) re-decides it in the same
  cascade, so it costs K64.5 nothing. `Stylesheet::new` panics on a
  `:disabled` rule that sets `disabled` and refuses either state without
  `alloc`; the lowering refuses the first at the declaration, wherever it
  is spelt (a list, a nested rule, `!important`).
- **Where the plan was wrong, or silent.** *The oracle cannot name it*:
  the shadow oracle lays the whole tree out again under the frame's own
  `styles` (`hooks.rs`, `shadow_check`), so a cascade that resolved a
  wrong style agrees with itself. Under the one-phase injection a release
  run compared 12 frames and found no divergence. What names it is the
  gate's own per-frame read of the style, on both strategies; and in a
  debug build `restyle_widget_states`' witness panics ("left node 3
  disagreeing with a full cascade") on the next re-cascade after the
  stale one. *`:disabled` in an ancestor step* was not specified; it is
  refused, because a node's `disabled` is resolved when that node is
  cascaded, and an ancestor's would need its final style threaded into
  every descendant's match. *The agent agreement* is two gates: every
  node of the widgets catalogue (`tests/style_state_agrees.rs`, which
  now compares `readOnly` beside `toggled` and `expanded`), and every
  node of every showcase entry shut and open against the cascade itself
  (`the_agents_read_only_and_the_cascade_agree_on_every_text_field`, a
  `*:readonly` rule in T64.5's important tier so no sheet rule hides
  it): 910 text-field nodes, 2 read-only by both (the pick list's
  trigger, shut and open). No live drive was needed.
- **The gates.** `t64_6` un-ignored, and `t64_6_every_state_form_and_refusal`
  (both constants, their specificity, the step refusal, four spellings of
  the self-match refusal, and the same declarations accepted elsewhere);
  `crates/fulgurite/tests/state_disabled.rs` (a `:disabled` rule less
  specific than the rule that disables, so after it in no single walk; a
  later, more specific `:disabled` rule winning its field back; no match
  on a node not disabled or through an ancestor; scoped re-cascades equal
  the full one; `Stylesheet::new`'s refusal and acceptance); and
  `tests/shadow.rs`' `a_disabled_and_a_readonly_rule_apply_on_their_frame_under_both_strategies`.
  `fail_state` refuses `:busy` now.
  *Red:* the plan's injection, one phase (`Pos::disabled` read from the
  node's previous style, the second walk removed): the shell gate fails
  "Everything: `.hint:disabled` did not follow `disabled` on the frame it
  changed (open true)", and with that assertion removed the style lags a
  frame (the shut frame reads `disabled false`, background
  `Color(220, 20, 20)`); `state_disabled` fails "`.go:disabled` did not
  apply to the node `#go` disabled" (`Color(0, 0, 0, 0)` against
  `Color(200, 0, 0)`). `READONLY` left out of `WIDGET`: the shell gate
  fails "flipping `read_only` re-cascaded other than the field alone",
  `(0, 0)` against `(1, 1)`. `TextInput` publishing `readOnly` from its
  field with `style_state` answering nothing: `style_state_agrees` fails
  "node 36 (chooser-trigger): … readOnly true, want … false", and the
  showcase gate "PickList (open false): node 188 (textinput,
  #chooser-trigger): agent readOnly true, cascade `:readonly` false".
- **K64.2 fired, and held after one recovery**: the second walk inline
  cost `cascade` `k62.2` +4.21%; profiled to `matches` no longer inlined
  into the loop, and out of line it reads +0.47%. **K64.5 holds**
  (counted, pre-commit). **K64.6 holds**: 1.211× on instructions. Every
  firmware +0; `Style`, `NodeState` and `Patch` unchanged.

#### T64.7 — `@media`

`@media (min-width: 600px) and (prefers-color-scheme: dark) { … }`, with
width, height and scale of the window in logical px, and the theme the
program's `on_theme` hook last recorded. No platform or pointer query: a
build knows its platform, and `cfg` is the tool for it. Each block lowers
to a rule list with its query. The host evaluates the queries in
`Host::resize`, `Host::set_scale` and on a theme event, and when the set
of matching blocks changes it composes them with the top-level rules
into one sorted sheet (a `SheetBuf`, allocated on the change and never
per frame) and re-cascades the whole tree once.

*Gates:* crossing a breakpoint restyles on that frame, under both
strategies; a resize that crosses none cascades **zero** nodes (counted);
a block inside `@sheet` composes with the sheet `style_by` chose.
*Injection:* re-cascade on every resize; the count gate prints the nodes
cascaded and fails. A second: compose without re-sorting; a later
media rule loses to an earlier top-level one of lower specificity, named.
*Kill:* K64.5.

**Built 2026-12-01** (the figures are `docs/results-lss-parity.md` §12):

- **The syntax.** `@media` parses at the top level and inside `@sheet`: a
  comma list of queries, each conditions in parentheses joined by `and`
  (`ast::MediaBlock`). Lowered (`lower::Media`), a query is one set of
  inclusive bounds — `width`, `height` and `resolution` (`dppx` or `x`),
  each `min-`, `max-` or exact, `and` keeping the tighter — and a
  `prefers-color-scheme`; the block's rules lower as the top level's do,
  and are kept apart from `Sheet::base` (so `include_lss!` emits none of
  them). Refused, each at its `line:col`: a pointer, hover or platform
  feature (`cfg`'s), an unknown feature (with did-you-mean), a value its
  feature cannot take, a query no viewport meets (`min` above `max`, both
  schemes), CSS's range syntax, media types, `not`, `only`, `or`, and a
  nested `@media`. **Bounds for a hostile file** (`parser::MAX_MEDIA` 64
  blocks a file, `MAX_MEDIA_QUERIES` 16 a block, `MAX_MEDIA_CONDS` 8 a
  query), each refused at the first past it; `@media` never recurses, and
  two corpus inputs (`media-unclosed`, `media-past-count`) join
  `tests/hostile.rs`.
- **`include_lss_media!(Tree, "app.lss" [, sheet])`** emits
  `&'static [Media]`, each `Media::new(&[MediaQuery::ALL.min_width(..)…],
  &[Rule::new(..)…])` (core `style::{Media, MediaQuery, Scheme, Viewport}`,
  data only, no `cfg`: no firmware names them). With a sheet's name, the
  top-level blocks and then that sheet's (`Sheet::select_media`). The
  blocks' names are checked against the tree as `include_lss!`'s are.
- **The host** (`hooks::Composed`): the sheet as given, the program's
  blocks (at most 64), which match as a `u64`, and the window as the
  queries see it (`Host::viewport`: the surface over the scale, the scale,
  and the scheme of the last `Event::Theme`, recorded whether or not the
  program has an `on_theme` hook). The sheet in force is the sheet and the
  matching blocks' rules, composed into the `SheetBuf` it already has
  (`SheetBuf::compose`, no allocation once it has held as many rules) and
  sorted, **media rules after the sheet's**, so a media rule wins a tie of
  specificity and loses to a more specific sheet rule. `Host::resize` and
  `Host::set_scale` ask the queries at once; a theme event sets a flag the
  after-update hook reads; each composes and cascades the whole tree only
  when the matching set changed. `Program::media` takes a constant list or
  a function of the state, re-asked wherever the sheet is.
  `Host::sheet_cascades` counts every whole-tree cascade, which is what
  K64.5 is read on.
- **Where the plan was wrong, or silent.** *Order*: the plan said "compose
  them with the top-level rules"; a block's place in the file is not kept,
  and every media rule comes after the sheet's (a top-level `@media` rule
  therefore beats an `@sheet` block's rule of equal specificity, and a
  block inside `@sheet` beats the top level's). *The second injection's
  wording is inverted*: without the sort, a media rule *less* specific than
  a top-level one wins because it comes later; that is what the gate names.
  *The oracle*: a resize resets the driver, so a re-cascade that forgot its
  mark is laid out anyway and the oracle cannot see it there; a theme event
  moves no size, and there it names the node (below). Every gate also reads
  the style on every frame, T64.6's finding. *Live sheets*: a window made
  live (`Program::live_lss`) re-reads its top-level rules from the file and
  keeps the media blocks its build compiled in, so an edit inside `@media`
  needs a rebuild. Recorded, not built: the live reader's `fn` pointer would
  have to carry a second reader (kill rule K3 keeps it a single pointer the
  release window leaves `None`). *Built by M102/T102.4*: the reader is a
  struct of three pointers the release window still leaves `None`, and a
  program whose blocks and fills came from its file (`Program::media_lss`,
  `Program::fills_lss`) has both re-read with the rules.
- **The gates.** `t64_7` un-ignored, and `t64_7_every_media_form_and_refusal`
  (merging, `x`, the scheme, a block inside `@sheet` after the top level's,
  every refusal at its `line:col`, and each bound refused one past it and
  accepted at it). `crates/fulgurite-shell/tests/lss_media.rs` over
  `lss_media.lss`, under `Boundaries<16>` and `Everything`, every frame's
  painted colour read against its style: breakpoints crossed by resizes, a
  scale change and theme events each restyle on their frame, cascading
  **1 sheet, 3 nodes** (the whole tree); resizes inside a band and a theme
  event that changes nothing cascade **0**; `label` in a matching block
  loses to the top level's `#title`, and `#note` in the same block is its
  control; a block inside `@sheet calm` composes with the sheet
  `style_by` chose and after the top level's block; `include_lss_media!`
  and `lss::load_media_str` lower the same blocks. `tests/shadow.rs`'
  `a_media_breakpoint_restyles_on_its_frame_under_both_strategies` (oracle
  judging `Boundaries`, 16 frames compared, none diverged). `alloc_gate.rs`'
  `a_resize_that_crosses_no_media_breakpoint_allocates_nothing`: six resizes
  and their frames inside a band where a block matches, **0 allocations, 0
  frees, 0 nodes cascaded**. `fail_media` now refuses the range syntax.
  *Red:* the plan's first injection, re-cascade on every resize
  (`remedia(true)` in `view_moved`): `lss_media` fails "Boundaries: resize
  550 x 300 (no breakpoint): cascaded 3 nodes, crossing false (K64.5)",
  `(1, 3)` against `(0, 0)`, and the alloc gate fails on its count, "30
  nodes cascaded", **with 0 allocations**: composing into the buffer the
  sheet already has allocates nothing, so the count is what holds K64.5 and
  the allocation half holds the other thing. The second, compose without
  the sort: "Boundaries: resize 390 x 290 (max-width 400): the frame did not
  paint the blocks that match", `#title` `Color(119, 119, 119)` (the media
  `label` rule) against `Color(17, 17, 17)`. A third, for the alloc half:
  the matching blocks kept in a `Vec`: "allocs 6 frees 6". *That gate's
  first version was vacuous to it*: its band (300–400 px) matched no block,
  so the `Vec` stayed empty and allocated nothing; it now measures a band
  where block 0 matches. A fourth, for the oracle: the re-cascade without
  its mark: the theme step of `lss_media` fails ("theme dark: the frame did
  not paint the blocks that match", font size 14 against 20) and the oracle
  names `#title`, field `size`, at frame 12; the resize steps stay green
  under it, because a resize resets the driver.
- **K64.5 holds** (counted, above). K64.2, not this task's kill but read on
  the same arms: every arm within **+0.006%** of the parent (§12). Every
  firmware **+0**; `Style`, `NodeState` and `Patch` unchanged.

#### T64.8 — run-time classes

A type declares which of its classes are dynamic (Q13 settles the
spelling; the recommended one extends `#[widget_class]`), so `include_lss!`
still checks every class a sheet names against the tree. Its value comes
from application state through `#[bind]`'s value form, which M33 made the
only way state reaches the tree. The host keeps the bits in a snapshot
beside `WidgetStates`, re-asks them where T62.7b re-asks widget states,
and re-cascades and marks only the subtrees whose bit changed and that a
rule names. A dynamic class matches as a class.

*Gates:* toggling `.pos` restyles that node's subtree and nothing else
(the cascaded-node count printed beside the subtree's size), under both
strategies with the oracle on `Boundaries`; a class no type declares is a
build error; a static class keeps its specificity and order.
*Injection:* skip the mark after the re-cascade; `Boundaries` paints the
old colour, and the oracle names the node.
*Kill:* K64.5, K64.6.

**Built 2026-12-01** (the figures are `docs/results-lss-parity.md` §13):

- **The declaration** (Q13 (a)): `#[widget_class("value", dynamic("pos",
  "neg"))]` on a field. The derive stores each dynamic name after the static
  ones behind `style::DYN_PREFIX` (`"\u{1f}pos"`), which no static match
  meets, and `NodeDesc::with_classes` sets `NodeDesc::DYN_CLASSES` (bit 7 of
  `flags`, free until now), so `NodeDesc` does not grow. At most four a field
  (`Classes::MAX`), none twice, and none on a struct (a derived container
  has no field the derive could keep the bits in): three refusals, each
  pinned by a `.stderr`. The field's type must implement `style::HasClasses`,
  asserted in the table's `const`, so a declaration on a `Spacer` is a build
  error naming the trait.
- **The value.** `style::Classes`, a `u8` of slots in declaration order
  (`Classes::NONE.with(0, n > 0)`), is a public `classes` field of `Label`
  and `Button` (with `std`; no firmware tier, the alloc tier included, has the field or the
  override), which answer it from `Node::style_state` as
  `StateSet::DYNAMIC` (bits 12–15). The application writes it with the value
  form, `#[bind(ui.value.classes, classes())]`; `BindValue`'s blanket impl
  compares before it writes, and the binding marks its node.
- **The host.** No new snapshot: `WidgetStates::watch` lists a node for each
  dynamic class some `.class` part names (`named_bits`), beside the widget
  states it already watched, with a mask of the bits a rule can see;
  `restyle_widget_states` re-asks every listed node each pump and
  re-cascades the subtree of one whose masked answer changed, so a bit no
  rule names re-cascades nothing. The driver's gate is the snapshot's
  emptiness rather than the sheet's widget states.
- **The match.** A dynamic class matches as a class: `compound_matches`
  meets one after the static names, on a flagged node, from the snapshot;
  a simple `.pos` is met by `dyn_walk`, a cold out-of-line walk of a
  flagged node (as `disabled_phase` is), so the hot loop gains one flag test
  a node. `include_lss!`'s tree check accepts a dynamic name
  (`style::names_contain`), so a class no field declares is still a build
  error. The lint (`W1010`) meets a declared dynamic class as on.
- **Where the plan was wrong, or silent.** *The oracle and the bind's
  mark*: the value form marks the node it writes (M29/T29.2), so under the
  plan's injection a bound flip still lays the node out and nothing
  diverges; the oracle is judged on a direct write no mark records, as
  T62.7b's was. *The subtree*: only leaves carry dynamic classes in this
  build (`Label`, `Button`), so "its subtree" is one node; a hand-written
  container that implements `HasClasses` would re-cascade its subtree by
  the same path. *Storage*: the plan's "the host keeps the bits" is true of
  the snapshot; the bits themselves live on the widget, because the value
  form writes the tree.
- **The gates.** `crates/fulgurite-shell/tests/lss_classes.rs` over
  `lss_classes.lss`, under `Boundaries<16>` and `Everything`, every frame's
  painted colour read against its style: a count bound to a label's text
  and to its `pos`, `neg`, `zero` and `odd` classes; each flip of `.pos` or
  `.neg` re-cascades **1 root, 1 node** (the subtree) of 5, a change of
  `odd` alone (no rule names it) and a pump with nothing changed **0**;
  `.pos` beats an earlier `.value`, `.value.pos` counts two classes, and
  `#title` and a later static `.loud` keep their rules over `.pos` (with
  `.pos`'s font size as the control that it matched); `include_lss!` and
  `lss::load` agree. `tests/shadow.rs`'
  `a_dynamic_class_restyles_on_its_frame_under_both_strategies` (a direct
  write, oracle on `Boundaries`: 8 frames compared, none diverged). Four
  derive `ui` cases (`fail_dynamic_class_*`).
  *Red:* the plan's injection, the mark after the re-cascade skipped: the
  oracle names `#value`, field `size`, at frame 2 (style 22, painted 14);
  `lss_classes` stays green under it, because the binding marked the node.
  The dynamic walk skipped: "Boundaries: count 1: `#value` did not follow
  its classes on the frame", `Color(17, 17, 17)` against
  `Color(34, 170, 34)` (the compound `.value.pos` still applied, through
  `compound_matches`). The mask ignored: "count 2: re-cascaded other than
  `#value`'s subtree (K64.5)", `(1, 1)` against `(0, 0)`. `names_contain`
  without the dynamic form: `lss_classes.rs` does not build, "`.pos` names
  no node".
- **K2 fired, and held after one recovery** (not this task's kill rule,
  but K64.4's build-time half, which the tree check's change reaches):
  `names_contain` testing every entry for the dynamic form read +105 ms and
  +88 ms on the showcase; a second pass, run only when the plain one
  misses, reads +60 ms (§13). *The alloc tier*: the first build gave
  `Label` and `Button` their `classes` with `alloc`, and the alloc-tier
  firmware's `Ui` size assertion (`fixtures/embedded`) fired; they are
  `std`'s, and the matcher's branches `style::DYNAMIC_CLASSES`'
  (`alloc` and `rich-style`), so that record reads +16 B (§13).
- **K64.2 holds** without a recovery (`cascade` `k62.2` +0.83%, the flag
  test a node), **K64.5 holds** (counted above), **K64.6 holds** at 1.45×
  (§13; on a five-node tree, the arm least kind to it). Every firmware
  **+0**; `Style`, `NodeState`, `Patch` and `NodeDesc` unchanged. *Found:*
  the bits cost a `Label` and a `Button` 8 B each on a host (§13), a
  widget field and not the per-node storage §3's M64a promise is about, but
  storage all the same, which the plan's "per-node risk none" did not
  foresee: the value form writes the tree, so the tree holds the value.

### M64b — layout, paint and motion

#### T64.9 — `justify-content` and the cross gap

`justify-content: start | center | end | space-between | space-around |
space-evenly` in a derived row or column, applied in `place` to the free
main-axis space a row with no fill child leaves (a row that has one has
no free space, and the property does nothing there; the lint reports
it). `row-gap` and `column-gap` on a `wrap` or `grid`: `spacing` stays
the gap along a line, and byte A's neighbour, byte B (§2.2), is the gap
between lines, with one value meaning "as `spacing`" so every existing
tree lays out as it did.

*Gates:* each `justify` mode's child positions against hand-computed ones
in a row and a column; a wrap's line gap moves the second line and not
the first item; `style_reads.rs` holds that the derived kinds declare the
two bits and every other kind does not.
*Injection:* distribute before a `Fill` child takes its share; a row with
a `Fill` child and `justify: center` moves it, named.
*Kill:* K64.1, K64.2, K64.3; `just stack`.

**Built 2026-12-01** (the figures are `docs/results-lss-parity.md` §14):

- **The bytes.** `Style::arrange` (`style::Arrange`, byte A: the justify
  in bits 0–2, bits 3–6 left for T64.10 and T64.11) and `Style::line_gap`
  (`style::LineGap`, byte B: whole px plus one, `0` "as `spacing`", so a
  zeroed byte lays out as before), both stored under `rich-style` only, as
  `Opacity` is: `Style` 108 B with 108 used on a host, 104 B on the target.
  **`Patch` had no byte for either** (T64.1 left it 140 B with nothing in
  its tail), which §2.2 did not budget; they ride in `Scalars`' three bytes
  of padding (the justify plus one, and the line gap's stored byte, each
  `0` unset), so `Patch` stays 140 B. A patch cannot set "as `spacing`".
- **The layout.** The derive's row and column `place` sums its shown
  children's margin boxes from the sizes `layout` recorded, when the
  justify is not `Start`, and asks `ops::justify_space` (cold, out of line)
  for the lead and the per-gap share; a fill has already taken the free
  space by then, so a row with one moves nothing. A flow's layout and place
  read `ops::line_gap`. `ops::HONOURS_JUSTIFY` and `ops::HONOURS_LINE_GAP`
  (`rich-style`) fold both away elsewhere. Not mirrored for RTL, because a
  derived row's order is not either (`Justify`'s rustdoc).
- **`.lss`**: `justify-content` (the six keywords; `left`, `flex-start`,
  `stretch` and the rest refused for their value) and `row-gap` (whole px
  0–254). **`column-gap` is an alias of `spacing`**, not a property: the gap
  along a line is `spacing` already, and a second spelling would break the
  one-spelling rule M62/T62.4 holds. `Fields::JUSTIFY` (bit 24) and
  `Fields::LINE_GAP` (bit 25), declared by the row and column and by the
  wrap and grid seeds respectively, where the build honours them.
- **The gates.** `crates/fulgurite/tests/justify.rs`: each mode's positions
  in a padded row and a column against hand-computed ones, a fill leaving
  nothing to justify (every mode), a hidden child left out of the spread,
  the line gap moving the second line and not the first item in a wrap and
  a grid, `0px` as a gap, and the seed bits by axis. `style_reads.rs`
  measures both bits (its wrap gained a setup that breaks a line, or the
  line gap had no second line to move); `patch_setters.rs` gained both
  setters, and now holds its settable list equal to `Fields::EACH`, which
  it did not (its 24 was a second hand-kept list a new bit could pass).
  *Red:* the plan's injection, `used` summing only the non-fill children,
  moved a row with a fill under `Center` to x `[58, 102, 218]` against
  `[0, 44, 160]` ("justify Center moved a row whose fill left no space");
  `place` stepping lines by `spacing` read `#c` at y 24 against 35 and 24
  against 20 (two tests); `SpaceAround`'s lead set to the whole share put
  a row at `[34, 102, 170]` against `[22, 90, 158]`; the row's seed without
  the justify bit and the flow's with it: `style_reads` "Pair: omits read
  [justify]", "Flowed/Celled: declares unread [justify]"; `justify` writing
  the line gap's byte: `patch_setters` "justify: changed Style fields
  ["line_gap"], expected ["arrange"]" on both bases and in `fields()`;
  `row-gap: 255px` accepted: the `.lss` gate's refusal fires.
- **Not built: the lint's report of a justify on a row with a fill.** The
  sheet lint judges a rule by the matched kinds' seeds, before any cascade,
  and whether a child fills is a resolved `Style` (a rule can make one
  fill), so it cannot see it; the rustdoc and the book say the property
  does nothing there.
- **Kill rules:** K64.1 holds; K64.2 holds (`k62.2` +1.46%, the layout arms
  under 0.6%); K64.3 fired on the first build (+20 to +54 B: `+ between`,
  a constant `0.0` that does not fold) and holds after one recovery (+0,
  and +2 B of placement on `firmware_interactive`); `just stack` unchanged.

#### T64.10 — `align-self`

A child's cross alignment, overriding its parent's `align`, read by the
parent in every derived body. **This is margin's shape** (a read per child
per layout site) and is expected to fire K64.2, so the plan says now what
happens: one recovery by T63.1's method, then the opt-in fallback,
under the `margin` feature (both are per-child reads the parent makes,
and one opt-in is simpler to explain than two) unless Q4 says otherwise.

*Gates:* `align-self: end` in a `start` row lands at the end; `fill`
stretches only that child.
*Injection:* the stretch ignores the override; the `fill` child keeps its
content height, named.
*Kill:* K64.2, with the fallback above.

**Built 2026-12-01, on the fallback** (the figures are
`docs/results-lss-parity.md` §15):

- **The bits.** Byte A's bits 3–5 (`Arrange::align_self`, the `Align` plus
  one, `0` the parent's) and `Scalars`' in `Patch` (`Patch::align_self`,
  `0` unset): no struct grows. No `auto` keyword: a rule that wants the
  parent's alignment sets none. `Fields::ALIGN_SELF` (bit 26) is judged by
  the matched node's **parent**, as `MARGIN` is: `lint_sheet_deep` drops
  both from the node's own mask and takes the parent seed's.
- **The layout.** `ops::align_for(parent, child)` at the three sites of a
  derived row and column (scan 1's `loose_child`, scan 2's
  `ops::round_limits`, `place`'s `align_offset`) and at a stack's two (its
  `stack_child`, per child only when one has its own, and its offsets).
  **Not a wrap's or a grid's**, which the plan's "every derived body" did
  not foresee: a flow places each item at its line's top, so it has no
  cross alignment for a child to override, and its seed does not declare
  the bit.
- **K64.2 fired, as the plan expected**, and again after one recovery by
  T63.1's method: the profile put the cost in the derived bodies, where
  decoding the child's bits inline made a jump table per child per site;
  the recovery tests one masked byte (`Arrange::has_align_self`) and
  decodes cold (`ops::own_align`), and `10/static` and `1k/static` still
  read +2.33% and +2.14%. **So Q4's fallback, approved by the owner in
  advance:** `ops::HONOURS_ALIGN_SELF` is the `margin` feature with
  `rich-style`. The cascade applies an `align-self` only there, the seeds
  declare the bit only there, and the gate is a `[[test]]` with
  `required-features = ["margin"]`, which `dev-shape` runs beside
  `margin`'s. On the default build every arm is flat (§15).
- **`.lss`**: `align-self` takes `Takes::Align`'s four keywords.
- **The gates.** `crates/fulgurite/tests/align_self.rs`: `end` and `center`
  in a `start` row and column, `start` in an `end` row, `fill` stretching
  only that child in scan 1 and in scan 2 (a main-axis fill), a stack's
  child centred on both axes, the lint judging by the parent (a row's child
  not reported, a wrap's reported naming `ALIGN_SELF`), and the seeds by
  axis. `style_reads.rs` measures the bit as it measures a margin
  (`honours_align_self`: `end` or `fill` on the probe's first child).
  *Red:* the plan's injection, scan 1 offering `me.align`: "the `fill`
  child #b kept its content height 24 -- the stretch ignored its
  align-self" (also after the fallback, under `margin`); `round_limits`
  ignoring it: "the main-axis fill #b did not stretch across by its
  align-self"; `place` ignoring it: "row: align-self End" (0, 0, 0) against
  (0, 40, 0); the stack's offsets ignoring it: b at (0, 0) against (30,
  40); the lint judging `ALIGN_SELF` by the node itself: "align-self on a
  row's child was reported: [Unread(..)]"; the stack's seed without the
  bit: `style_reads` "Layers: declares unread []; omits read
  [align_self]"; `align_for` answering the parent for a child with its own:
  three of the four tests.
- **Kill rules:** K64.1 holds (108 / 96 / 140 B); K64.2 holds on the
  fallback (every arm within ±0.002%, `k62.2` −0.36%); K64.3: every
  firmware +0; `just stack` unchanged.

#### T64.11 — `overflow` as style

`overflow: visible | clip` on a derived container: the clip bit in byte A,
copied to `paint_mix` bit 24 by `ops::record_painted`; the container's
paint pushes a clip and its hit test refuses a point outside its box, so
paint and hit agree (A1), and `Node::clips_children` answers from the bit
so the audit agrees too. A hand-written container keeps its type's
answer; a rule on one is `W1010`.

*Gates:* a child laid out past its clipped parent is neither drawn nor
hit there; the audit reports no ink outside; damage from a clipped
child's change stays inside the parent.
*Injection:* clip the paint and not the hit; a click past the parent's
edge reaches the child, named. A second: forget the audit's answer; the
ink-outside check reports it.
*Kill:* K64.2, K64.3.

**Built 2026-12-01** (the figures are `docs/results-lss-parity.md` §16):

- **The bits.** `style::Overflow` (`Visible`, `Clip`) in byte A's bit 6
  (`Arrange::overflow`, `Arrange::clips`) and in `Scalars`' last two bits in
  `Patch` (`Patch::box_overflow`, the value plus one, `0` unset), both under
  `rich-style`: no struct grows. `Fields::BOX_OVERFLOW` (bit 27; the name
  `OVERFLOW` is `text-overflow`'s), declared by all five derived axes where
  the build honours it (`ops::HONOURS_OVERFLOW`, `rich-style`) and by no
  hand-written container, so a rule on a `ScrollView` or a `Pin` is
  `W1010`. `.lss`: `overflow: visible | clip`; `hidden`, `scroll` and
  `auto` are refused for their value.
- **The mechanism.** The derive's `layout` copies the bit into `paint_mix`
  bit 24 at its tail (`ops::stamp_clip`), **not `ops::record_painted`**,
  which every leaf calls and no leaf needs; the fade's stamp now keeps the
  bit. The derive's `paint` pushes a clip of its rect around its children
  when `ops::clips` reads the bit. **Two things the plan said were not so:**
  - *"its hit test refuses a point outside its box"* was already true of
    every derived container (`hit` starts at `hit::contains`), so the hit
    half needed no code; under `visible` a child past the edge is drawn and
    not hit, A1's disagreement, which `W1003` reports and which this task
    leaves as it was.
  - *"`Node::clips_children` answers from the bit"* cannot be written: the
    method takes no state. Giving it the node's state fired K64.3 (+24 B on
    `firmware_interactive`, three 8 B copies of a body the base had folded
    into one), so the trait is unchanged and **`ops::clips_at(node, st)`**
    answers both, the bit then the type. The audit (`clip_of`), the
    visibility pass (`pass::in_view`) and the agent's journal ask it.
- **The journal clips damage** (`Geom::clip`, `Geom::ink`): each node's
  damage is its rect cut by every clipping ancestor's, so a clipped child's
  change damages its container's box and no more. This holds for every
  clip, `ScrollView`'s and `Pin`'s included, which it did not before (a
  child half scrolled out damaged its whole box); damage only shrinks. A
  clip that moves is part of the node's geometry. The renderer's own
  damage (`retain::Recording`) is unchanged: it hashes commands by their
  unclipped ink, which is larger than the pixels changed and never smaller.
- **The accessibility tree** hides what a clipping derived container clips
  away (`observe::emit_node` publishes `set_clips_children` from the bit).
- **The gates** (`crates/fulgurite-agent/tests/overflow_clip.rs`): a
  hand-written leaf that is 120 px whatever it is offered, in a derived row
  styled 50 px wide, under `visible` and `clip`, on a `Host` under
  `Boundaries` with the agent attached. Paint (a pixel past the edge red
  under `visible`, white under `clip`; one inside red under both); hit (a
  press inside lands, one past the edge does not); the audit (`W1003` twice
  under `visible`, none under `clip`); damage (`visible`'s recolour reaches
  x 120, `clip`'s stops at 50); the visibility pass and the accessibility
  tree (a second leaf wholly past the edge in view and announced under
  `visible`, neither under `clip`); and a sheet turning the clip on, off and
  on again, followed each time. `dev-shape` runs it again under the opt-in
  `opacity`. `style_reads.rs` measures the bit (`box_overflow`);
  `patch_setters.rs` and the `.lss` gates gained it.
  *Red:* paint not clipped (`let clip = false && ..`): "overflow: clip drew
  the child past its container's edge", pixel `(220, 20, 20)` against
  white, and "Clip was not followed"; the plan's injection, the hit's
  `contains` gate removed: "Visible: a press past the row's edge reached the
  child", `Some(2)`, which fires on `visible` first because the refusal
  predates the task; the audit asking the type alone (`clip_of` from
  `clips_children()`): "W1003 fired on a child its container clips" with
  the leaf's `[0,0,120,20]` outside `[0,0,50,20]`; the journal damaging
  `rect()` not `ink()`, and asking the type alone: "damaged past its
  container: right edge 120 against 50"; `pass::in_view` asking the type
  alone: "the visibility pass sees a child its container clips away";
  `emit_node` not publishing the clip: "the accessibility tree announces a
  child its container clips away"; the derive not stamping the bit: five of
  the six tests; the fade's stamp clearing bit 24 (`& 0xFFFF`, under
  `opacity`): five of the six; the derive's seed without the bit:
  `style_reads` "Pair/Layers/Flowed/Celled: omits read [box_overflow]".
- **Not built: a rounded clip** (`docs/plan-widget-fixes.md`): the clip is
  the box's rectangle whatever its radius, as `Pin`'s is.
- **Kill rules:** K64.1 holds (108 / 96 / 140 B); K64.2 holds (`k62.2`
  +1.39%, the rest under 1%); K64.3 fired on the first build (+24 B) and
  holds after one recovery (+0 on every firmware); `just stack` unchanged.

#### T64.12 — `text-decoration`, and the selection role

- `text-decoration: none | underline | line-through` on a `Label`: two
  bits of `TextFlow`'s host alignment byte, copied raw into
  `NodeState::text_align` and decoded at paint, as T63.3 found it had to
  be; the label paints a `Line` per line of its run at the face's
  underline or strike position. Measurement does not change, so the text
  memo must not key on it.
- `selection-color` stays refused, with a hint: a new `Role` for the
  selection, set in `@theme`, which `Selectable` and `TextArea` read
  when their own field is unset. A palette grows by one colour; no node
  does.

*Gates:* the underline's ink lies on the run's underline row within a
pixel and spans the run's ink; a decoration change damages the run;
the selection follows a theme change.
*Injection:* `Recording` signs the run without the decoration bits;
removing an underline leaves it on screen, named.
*Kill:* K64.2, K64.3.

**Built 2026-12-01** (the figures are `docs/results-lss-parity.md` §17):

- **The byte.** `style::TextDecoration` and `style::TextLook`, the
  alignment in bits 0–1 and the decoration in 2–3, as `TextFlow`'s host
  byte (`rich-style`), copied raw into `NodeState::text_look` (renamed from
  `text_align`) and handed unread to the painter, as planned. `Patch`
  stores the decoration plus one in `Scalars`' last byte of padding
  (`Patch::text_decoration`): no struct grows, and `Scalars` has no byte
  left. `Fields::TEXT_DECORATION` (bit 28), declared by `Label` where the
  build honours it. `.lss`: `text-decoration` with CSS's three line
  keywords; `overline`, `blink`, a colour or a style are refused for their
  value. The text memo does not key on it.
- **What the plan had wrong: the label cannot paint the line.** A `Label`
  does not know where its lines break or where their baselines are; the
  placer does. So the decoration travels on the run: `Cmd::Text`'s byte is
  the whole `TextLook` (`wire::VERSION` 7), `TextPaint::place` takes it, and
  the placer adds one placement per inked line whose key's face is
  `text::DECORATION`, a solid rect at the face's figures
  (`text::decoration_of`), which the software canvas and the GPU fill and
  every other renderer, asking its painter for coverage, draws nothing for
  (the device canvas: no baked face states an underline and no firmware a
  decoration). Riding in the placements, it is kept by both renderers' run
  caches, keyed by the byte as they were by the alignment. **The text seam
  had no underline metrics**: fontdue reads neither the `post` nor the
  `OS/2` table, so the shell's stack reads them with ttf-parser once
  (`text::DecorationMetrics`, with a fallback for a face that states
  neither). The SVG export writes `text-decoration`.
- **`Painter::text_run`** is the required text body; it was `text_spaced`,
  which took a `TextAlign`. A provided `text_spaced` beside it fired K64.3
  (below), so there is none on the trait; `DisplayList::text_spaced` stays.
- **The selection role.** `Palette::selection` and `Role::Selection`
  (each core palette's `accent` at alpha 64; the showcase's two palettes
  likewise), spelled `selection` in `@theme` and `$selection` in a rule;
  `selection-color` as a property is refused with the hint to set it in
  `@theme`. The plan named `Selectable` and `TextArea`; **`TextInput` reads
  it too**, the third widget with a `selection_color`, which would
  otherwise be the one text selection a theme could not reach. Each copies
  the role at layout (paint has no palette; `Host::set_palette` re-lays the
  tree); `TextInput`'s copy is `std`-only, since it is the one in the
  firmware's `Ui`, which keeps the old `selection_tint` of the text. This
  changes what an unset selection looks like (an accent tint where it was
  the text colour at 40 or 64 of alpha), which `selectable.rs`'s tint-row
  gate read by colour and now reads by the role.
- **The gates** (`crates/fulgurite-shell/tests/text_decoration.rs`, the
  pinned face): each line's underline and strikeout on the face's row
  within a pixel, its thickness the face's within one, spanning its ink
  within a pixel at either end, on two centred lines at scales 1 and 2, on
  fontdue's path and the shaper's; an underline removed and a strikeout
  added, each frame redrawn only where damaged and compared with a full
  repaint (0 px stale), with the memo warm and the box unmoved across the
  restyle; and the selection: a `TextArea`, a `Selectable` and a
  `TextInput`, everything selected, highlighted in the palette's role under
  light, a custom palette and dark, and a widget's own colour winning. Also
  the GPU against the canvas on an underlined run
  (`a_decoration_reaches_both_backends`), the SVG attribute, the wrappers
  forwarding the byte (`overlay.rs`), the wire round trip, `style_reads`,
  `patch_setters`, `lss_parity` and the `.lss` crate's
  `t64_12_text_decoration_and_the_selection_role_lower`.
  *Red:* the plan's injection, `Recording` folding `look.bits() & 0b11`:
  "-> None: 208 px of the old decoration left on screen"; the canvas's run
  store keyed without the decoration: the same, 208 px; the placer adding
  no decoration: "Underline @ 1, line 0: no row is inked across the line's
  ink 98..162" (both paths) and "setup: -> None changed no pixel"; the
  stack's own figures replaced by the fallback: "the decoration's top row
  38 is not the face's 35.62"; the canvas skipping the decoration
  placement: "no row is inked across the line's ink"; the text memo keyed
  on the look: "a decoration restyle left the text memo cold"; the `Label`
  dropping the decoration: "no row is inked …"; `Patch::apply_to` ignoring
  it: the same; `TextArea` never reading the role: "#area under ocean: no
  highlight in the palette's selection Color(0, 160, 120, 90): [Color(49,
  92, 222, 64)]"; the GPU skipping a decoration placement: "the backends
  disagree on how many rows the decoration inks" (cpu 1, gpu 0); the SVG
  writing no attribute: "Underline wrote no `text-decoration`"; `Label`'s
  seed without the bit: `style_reads` "label: omits read
  [text_decoration]".
- **Kill rules:** K64.1 holds (108 / 96 / 140 B); K64.2 holds (`k62.2`
  +0.22%, the rest −0.13% to +0.0000%; the first build +1.4–1.6%, from
  K64.3's layout cause); K64.3 fired twice (+36 to +90 B, then +12 to
  +20 B) and holds after two recoveries (−4 to +4 B); `just stack`
  unchanged.

#### T64.13 — transitions, part 1: M86's T86.2–T86.4 (only if Q10 is answered yes)

K86b re-read on counters at the base (T64.0's `appearance` and frame
rows). If it holds, M86's three tasks are built as
`docs/plan-transitions.md` wrote them: the host's transition table and
its tick, the focus ring, and the defaults. If it fires on counters too,
M86's stop is confirmed on the new reading, and T64.13 and T64.14 do not
ship.

*Gates and injections:* M86's own (`docs/plan-transitions.md`,
T86.2–T86.4), with `transition_oracle.rs` comparing every frame of both
strategies.
*Kill:* K64.7.

**Stopped 2026-12-01, before anything was built** (the figures are
`docs/results-lss-parity.md` §18). K86b was read on counters as K64.7
words it: one commit (`5890fd78`) built with the shell's `transitions` on
and off, every tree at `transition == 0`, `appearance` `still` and `hover`
and the frame arm's `idle (floor)` against +2%. All three rows fire, and
K86b's written response (the blend `#[cold]` behind the level's test) is
the code measured, so M86's stop is confirmed on the new reading. T86.2–T86.4
are not built; no gate or injection of theirs was written. The counters
also overturn the wall-clock attribution: the idle frame executes more
instructions with the feature, so its crossing was not code placement.
Found and left to the owner: the shell enables the feature for a level
nothing writes, so every layout arm pays it today.

#### T64.14 — transitions, part 2: paint properties (design record first)

**Does not ship**: T64.13 stopped on K64.7 (above), and this task builds
on its table.

`transition: background 150ms ease-out, color 150ms` and its longhands,
for `background`, `color`, `border-color`, `opacity` and the shadow's
colour (§2.4). The design record settles, before any gate is written:

- where the from-colour is kept (an entry of the host's table, not a
  per-node byte);
- how an interpolated value reaches paint when `record_painted` writes
  the resolved one at layout (the host writing `NodeState` after layout
  and before paint, and what that means under `Boundaries`, where a clean
  node is not laid out);
- what retention and the journal see (an interpolated colour is an
  ordinary colour to both);
- the table's capacity and what happens when it is full (the transition
  snaps, and the agent reports it).

*Gates:* a mid-transition frame's colour lies strictly between its ends
on every channel that differs; the last frame equals the target exactly;
`ui.waitSettled` settles; both strategies agree frame by frame.
*Injection:* write the interpolated colour before layout; `record_painted`
overwrites it and the mid-frame reads the target, named.
*Kill:* K64.7.

#### T64.15 — state rules on rows (design record first)

`:hovered` and `:selected` on a row template's root, in a `Repeat`, the
choosers and `Select`, **colour-only** (`background`, `color`,
`border-color`): lowered to a per-template look the widget uses in place
of its own tint, so no row instance carries style. Any other declaration
in such a rule is refused at build time, with the reason. The record
settles where the per-template looks live (beside the arena's template
style) and how a sheet change reaches a materialized row.

*Gates:* hovering a row paints the rule's colour on that row only, and
selecting another moves it; the journal's damage is the row's box
(1.00×); a scrolled repeater paints the look on the right row (M56's
ring-index defect is the shape to rule out).
*Injection:* look the row up by raw index instead of ring index; the
scrolled case paints the look on the wrong row, named.
*Kill:* K64.9.

*Design record, 2026-12-01:* `docs/lss-selectors-decision.md` §7. The
looks live in the arena beside its template style, three per arena
(hovered, selected, both), resolved by one-node walks of the template's
root when the arena is cascaded; `Repeat` writes the lit row's look into
that row's own state after its layout, by ring slot. **Where the plan
was wrong:** the choosers (`PickList`, `Combobox`, `Menu`) have no row
template. Their `OptionList` is one leaf that draws every option
(`crates/fulgurite-widgets/src/choose.rs`, "Why these do not use
`Repeat`"), so no selector can name one of its rows, and their tints stay
the widget's. `Select` is covered through its `Repeat`.

**Built 2026-12-01** (`docs/results-lss-parity.md` §19 owns every
figure). `:selected` is a `StateSet` bit (10); `arena::RowLooks` sits in
the arena beside its style row, lent to the cascade through `ArenaMut`
by `Repeat` alone; `Repeat::layout` writes the lit row's look by ring
slot and its `paint` drops the tint a look replaces; a hovered look makes
the repeater follow the pointer as `hover_rows` does. All of it is behind
`rich-style` (`ops::HONOURS_ROW_LOOKS`). The lowering refuses a
`:selected` rule that is not colour-only or not on a subject alone, for
both readers; `include_lss!`'s tree check lets a row rule's subject name
a template's root (`ArenaNames::contains_root`), refuses `:selected` on
anything else and `:hovered` with a non-colour on a root; the lint takes
a row rule on a `Repeat`'s root and reads its colours only. **Where the
plan was wrong, a second time:** "the journal's damage is the row's box"
could not be met by the look alone, because the journal signed a
`Repeat` as one leaf and charged any row's change to the whole list —
3.00× for the first build's hover move, with the look and with the tint
alike. The journal now signs a virtualizing node's rows apart
(`journal::RowSig`), and the gate reads 1.00×; the injection that
catches it is the journal's, not "paint the look as the tint was", which
the record's first table named and which the journal now reports at
1.00× too.

#### T64.16 — docs

The book's styling chapter by anchor; the handoff's styling section,
flipping what M64 decides; `docs/competitive-feature-gaps.md`'s
style-language entry; the `.lss` grammar's refusal list; and M64's
results doc, created by T64.0 and indexed in `docs/README.md` in that
commit, owning every figure.

**Built 2026-12-01:**

- **The book.** `book/src/styling.md` includes its M64 examples from the
  files the gates compile, by named anchor: the nested sheet beside its
  written-out twin (`pass_nested.lss`, `pass_nested_flat.lss`), the media
  blocks (`lss_media.lss`), the fill table (`lss_fills.lss`), the row
  states (`pass_row_states.lss`) and a dynamic class's field and binding
  (`lss_classes.rs`), where it had retyped sheets of its own. It now lists
  what stays Lumen's with each reason, says a row's colours are the one
  per-instance look, and drops four claims M64 overturned: "one simple
  selector per rule", `@sheet` "standing in for" run-time classes, a
  layer being "M64's", and an unset `Patch` field being a `None`.
  `book/src/gaps.md`'s style-language entry names what is left.
- **The handoff.** One DECIDED entry for what M64 did not take, and why
  (§6's answers and §7's table); M62's "deferred to M64" line says where
  each state went; §8's `transitions` entry says no crate enables it now.
- **`docs/competitive-feature-gaps.md`**: the style-language entry lists
  M64's additions and what stays Lumen's, and the animation row says
  M86's stop was confirmed.
- **Where the code contradicted the plan: §7's refusals.** §7 (and Q2)
  said each thing Lumen has and this does not "stays a named compile
  error, with the reason it gives". Only `inset` and its siblings and
  `blend-mode` did; `display`, `z-index`, `transform`, `font-family`,
  `border-top`, `transition` and the rest answered "unknown property" and
  nothing more, `@container` "unknown at-rule", `a + b` "expected `{`",
  and `:mixed`, `:required`, `:invalid` and `:busy` still said "deferred
  to M64". `ALIASES` now refuses each property with §7's reason
  (`align-items` suggests `align`), the parser gives `@container` and the
  sibling combinators theirs, and the states say no widget models them
  (`8390768e`, `c1012e66`). *Gates:*
  `what_stays_lumens_is_refused_with_its_reason` and three rows of the
  parser's refusal table. *Red:* the new `ALIASES` rows removed, 23 of 23
  refused without their reason; the parser at its parent, "3 of 35
  refusals wrong".
- **Stale comments** fixed in their own commits: `display::Faded`, the
  `.lss` crate's colour module and `ast::Item::Sheet`, the tally's sheet
  header and `stylesheet_for`, and `Style::transition`'s "two tail bytes
  are left".
- **Figures.** Every M64 figure is `docs/results-lss-parity.md`'s; the
  book and the handoff cite it, and this plan's task entries repeat
  theirs under the section each names. Checked against the results doc
  task by task: none disagrees.

## 4. Boundaries of this plan

What M64 is not, each with its reason:

- **No firmware capability** (§2.1, §1.6).
- **No offscreen layer**, and so no true group opacity, `filter`,
  `blend-mode`, `backdrop-filter` as style, or `transform`: renderer work
  in two backends against the raster path's zero-allocation gate, which
  is a milestone of its own if the owner wants it (Q1). `Glass<W>` stays
  the backdrop filter.
- **No `z-index`** (rejected on the record, `docs/plan-iced-roadmap.md`
  §1.3) and **no `position`/`inset`** (rejected,
  `docs/plan-capabilities.md`).
- **No container queries**: they put layout before the cascade (item 2).
- **No per-node `font-family`, italic, `letter-spacing`, `font-features`
  or `font-variation`**: a text milestone, through the fonts seam (Q1).
- **No layout axes as style**, unless Q2 says otherwise.
- **No `@keyframes` or `animation`** until T64.14 has measured what
  transitions cost (Q1).
- **No layout transitions** (§2.4), **no `flex-shrink`** (a second layout
  pass), **`flex-basis`** is `width`, and **no length `%`** (item 16).
- **No widget models for `:required`, `:invalid`, `:busy` or `:mixed`**,
  unless Q8 says otherwise.
- **Per-side borders** wait on Q3.
- **Margin and opacity stay opt-in** (Q14).
- **No compile-time cascade** (M61 §4).

## 5. Kill rules

Written before anything is built. Counts and sizes are pre-commit gates;
the instruction counts are measurement recipes run by each task, by
M63's method, beside a same-bytes control.

- **K64.1 — sizes.** `Style` at most 108 B on a host and 104 B on the
  target, `NodeState` at most 96 B, `Patch` at most 168 B on the host
  (and at most T64.1's measured size after it). A task that needs more
  stops and asks the owner with the figure and the RAM per 100 nodes
  against 24 KB (Q3).
- **K64.2 — unused costs nothing.** A tree that uses none of a task's
  properties executes at most **+2%** more instructions on each arm T64.0
  showed can move. If it fires: one recovery by T63.1's method (profile
  to the cause, not variants), then the opt-in fallback (Q4).
- **K64.3 — the firmware.** A host-only task moves no firmware's `.text`
  by more than **16 B** (copy and placement only, attributed by a symbol
  diff), and every task keeps `scripts/check_text.sh` green (the
  headline within 1%, the cascade delta within 2,304 B), K4's
  550 B and `just stack`'s 4,096 B. `.rodata` is printed.
- **K64.4 — compile-time syntax.** A sheet that uses none of a task's
  syntax lowers to byte-identical firmware (K1), and `include_lss!` stays
  under K2's 100 ms (`docs/results-lss.md`).
- **K64.5 — work follows change.** For `@media`, dynamic classes and the
  new states, an input that did not change cascades zero nodes, and one
  that did cascades only what §2.5 says (counted, pre-commit).
- **K64.6 — a state frame.** A frame that flips a dynamic class or
  `:disabled` costs at most **1.5×** the same frame's `hover-dim`
  equivalent, on instructions (K62.3's bound, re-used).
- **K64.7 — transitions.** K86b on counters: at `transition == 0`,
  `appearance` `still` and `hover` and the frame arm at most +2%. K86c on
  counters: an animating frame at most **1.10×** `hover`. K86e: no
  `ui.waitSettled` timeout in the full widget drive.
- **K64.8 — `Patch`'s compaction.** `cascade` `k62.2` at most +2% on
  instructions, and the cascade delta within 2,304 B. If either fires and
  one recovery does not bring it back, T64.1 is reverted, and each later
  property needing a `Patch` field asks the owner (Q6's alternative).
- **K64.9 — rows.** `Repeat`'s and `grid`'s paint at most +2% on
  instructions without a row rule; a row-state frame damages the row's
  box and nothing else.
- **Per task:** a task that fires is fixed before the next starts, or
  reverted (M63 §5).

## 6. Owner decisions

**Answered 2026-11-28, every question as recommended.** Q1: `@media`
(viewport, scale and theme only), run-time classes and paint-property
transitions are taken; container queries are decided against; the
offscreen layer and per-node font family and italic are deferred to
milestones of their own; `@keyframes` waits for T64.14's measurement.
Q2: (a), layout axes stay derive attributes, on the record. Q3: (a),
M63's struct bounds hold, so per-side borders and font family wait.
Q4–Q14 as recommended below, including Q4's fallback, which the owner
approves now: a capability whose K64.2 fires and survives one recovery
becomes an opt-in core feature without asking again. M64 is split into
M64a (T64.0–T64.8) and M64b (T64.9–T64.16) (Q12).

Each is a question with its options and a recommendation. Nothing in §3
that a question gates is built before it is answered.

- **Q1. Which of M63 §6.1's design-level items does M64 take on?** For
  each: take it in M64, defer it to a milestone of its own, or decide
  against on the record.
  *Recommended:* take `@media` (viewport and theme queries only; T64.7),
  run-time classes (T64.8) and paint-property transitions (T64.13,
  T64.14); decide against container queries; defer the offscreen layer
  (and with it `filter`, `blend-mode`, `transform` and `backdrop-filter`
  as style) and per-node `font-family` and italic to milestones of their
  own; defer `@keyframes` and `animation` until T64.14 has measured
  transitions.
- **Q2. Layout axes as style?** (a) Against, on the record: axes stay
  derive attributes, and `display`, `flex-direction`, `flex-wrap`,
  `grid-template-*`, `grid-row` and `grid-column` stay named compile
  errors whose hint names the axis to write. (b) Direction only: a new
  derive axis whose row-or-column direction is a style byte, both bodies
  compiled. (c) Full: a redesign of the static tree.
  *Recommended: (a).* (b) is the only option the static tree allows, and
  it would be a milestone of its own.
- **Q3. Struct budgets over M64.** (a) Hold M63's: `Style` 108 / 104 B,
  `NodeState` 96 B, `Patch` 168 B; everything new goes into the two
  spare host bytes, `paint_mix` bits 24–31, host-side tables or opt-in
  features. (b) Raise, with the estimated figures: per-side border widths
  take 3 B in each struct, so `Style` 112 B host and 108 B target and
  `NodeState` 100 B, 212 B a node on a host, 20.7 KB per 100 nodes;
  per-node `font-family` takes one more byte in each.
  *Recommended: (a).* Per-side borders and font family then wait.
- **Q4. Default on, or opt-in?** *Recommended:* compile-time syntax is
  always on; a host-only capability is on under `rich-style` if K64.2
  holds; if it fires and one recovery fails, it becomes an opt-in core
  feature that nothing implies, as margin and opacity did, **without
  asking again** (the owner approving the fallback now); and a per-child
  read joins the `margin` feature rather than adding a third opt-in.
- **Q5. The cascade firmware's bound.** M63's allowance (2,304 → 2,604 B)
  was M63's own. Renew it for M64? *Recommended: no.* M64 adds no apply
  arm a firmware links; T64.1 changes the arms, and must stay within
  2,304 B or recover. If it cannot, the owner is asked with the figure.
- **Q6. `Patch`'s compaction (T64.1).** It replaces eight public
  `Option<f32>` fields with masked fields behind setters, so every
  hand-written `Patch` literal moves. *Recommended: yes*, under M92's D4
  (breaks are free). The alternative is raising `Patch`'s bound by what
  M64 needs, estimated +24 B (192 B).
- **Q7. What `:disabled` means.** (a) Two-phase: it matches a node whose
  `disabled` was resolved true by rules that name no `:disabled`, and a
  `:disabled` rule may not set `disabled`. (b) A state source of its own:
  an application flag, bound like any value, with the `disabled` property
  kept for sheets. (c) Keep it refused.
  *Recommended: (a).* It needs no new state and no new API, and a sheet
  can still disable a node.
- **Q8. States no widget models: `:required`, `:invalid`, `:busy`,
  `:mixed`.** (a) Keep them refused until a forms and validation
  milestone builds the models. (b) Build the models in M64: a tri-state
  `Checkbox` for `:mixed`, a validity flag on `TextInput` and
  `NumberInput` for `:required` and `:invalid`, a busy flag on `Button`.
  *Recommended: (a).* M64 is style work; if the owner wants one, the
  tri-state `Checkbox` is the cheapest.
- **Q9. `!important`?** (a) Build it (T64.5), lowered to a sort tier when
  the sheet is built. (b) Keep it refused: specificity and order already
  decide, and one mechanism is easier to reason about.
  *Recommended: (a)*, because it costs nothing at run time and Lumen has
  it; T64.5 stops if K64.4 or K62.1 shows otherwise.
- **Q10. Re-open M86?** Re-read K86b on instruction counts, M63's
  reading, and build T86.2–T86.4 as T64.13 if it holds.
  *Recommended: yes.* K86b fired on wall-clock timings whose movement M63
  later attributed to code placement, and no counter reading exists. If
  the counters fire too, M86's stop stands on the new reading and
  T64.14 does not ship either.
- **Q11. State rules on rows (T64.15)?** (a) Build them, colour-only,
  lowered to a per-template look the widget paints, after a design
  record. (b) Keep rows widget-painted, and `:selected` refused.
  *Recommended: (a)*, which is the route M62's record named.
- **Q12. Split M64 into M64a (T64.0–T64.8) and M64b (T64.9–T64.16), each
  closing on its own `just ci-verify`?** *Recommended: yes.* M64a adds no
  per-node storage, so it can close while M64b's kill rules are still
  being read.
- **Q13. How a dynamic class is declared and fed.** (a) On the type,
  extending `#[widget_class]` with a dynamic list, fed by `#[bind]`'s
  value form from application state. (b) Classes named at run time by the
  host (`Host` sets a class on a node by id), unchecked at build time.
  *Recommended: (a)*: `include_lss!` keeps checking every class a sheet
  names, and M33's rule that only bindings write the tree holds.
- **Q14. Margin and opacity defaults.** Try again in M64 to recover
  their cost and turn them on by default? *Recommended: no.* Both had
  every known recovery tried (`docs/results-style-capabilities.md` §5.2,
  §8.2); they stay opt-in, and `align-self` joins `margin` (Q4).

## 7. After M64: what stays Lumen's alone

If every question is answered as recommended, these stay named compile
errors, each with the reason it gives (true of only a few until T64.16,
which made it true of every name below):

| Lumen has | here, after M64 | why |
|---|---|---|
| `display`, `flex-direction`, `flex-wrap`, `grid-template-*`, `grid-row`, `grid-column` | derive axes | the tree's shape is a type (Q2) |
| `position`, `inset` | `Pin` and `stack` | rejected on the record |
| `z-index` | tree order | rejected on the record |
| `flex-shrink`, length `%` | `Flexible`, `FillPortion`, limits | one layout pass |
| container queries | `@media` on the window | layout after cascade |
| `transform`, `filter`, `blend-mode`, `backdrop-filter`, a layered `opacity` | `Glass<W>`, colour-multiplying `opacity` | needs an offscreen layer (Q1) |
| `font-family`, `font-style`, `letter-spacing`, `font-features`, `font-variation` | one family, weight only | a text milestone (Q1) |
| `border-top` and the other sides | one border | budget (Q3) |
| `animation`, `@keyframes` | `transition` | after transitions are measured (Q1) |
| `selection-color` as a property | a palette role | a palette, not a node, carries it |
| `:required`, `:invalid`, `:busy`, `:mixed` | refused | no widget model (Q8) |

## Appendix: task → gate → injection → kill

| task | gate | injection | kill |
|---|---|---|---|
| T64.0 | every arm moves under a cost injection; the bench forwarder forwards | `line` left inherited | — |
| T64.1 | each setter sets its own field and bit | two setters share a bit | K64.8 |
| T64.2 | nested equals written-out | drop the parent prefix on `&` | K64.4 |
| T64.3 | `calc` precedence and refusals | left-to-right evaluation | K64.4 |
| T64.4 | lowered table equals hand-written; role stop follows the palette | lower a role as its colour | K64.4 |
| T64.5 | important beats specific; reader agrees | ignore the tier | K64.4, K62.1 |
| T64.6 | `:disabled` on the same frame, both strategies | one phase | K64.5, K64.6 |
| T64.7 | breakpoint restyles; no crossing cascades 0 nodes | re-cascade on every resize | K64.5 |
| T64.8 | a toggle restyles its subtree only | skip the mark | K64.5, K64.6 |
| T64.9 | `justify` positions; the line gap | distribute before `Fill` | K64.1–K64.3 |
| T64.10 | `align-self` overrides | stretch ignores the override | K64.2 |
| T64.11 | paint, hit and audit agree on the clip | clip paint, not hit | K64.2, K64.3 |
| T64.12 | underline on its row; damage on change | `Recording` ignores the bits | K64.2, K64.3 |
| T64.13 | M86's gates | M86's injections | K64.7 |
| T64.14 | mid-frame strictly between; settles | write before layout | K64.7 |
| T64.15 | row look on the right row; 1.00× damage | raw index for ring index | K64.9 |
| T64.16 | §7's names refused with their reason | the new `ALIASES` rows removed; the parser's reasons reverted | — |
