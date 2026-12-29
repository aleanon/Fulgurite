## Work queue

The current plan is `docs/plan-invalidation.md` (M16, T16.0–T16.14) —
the queue from the 2026-09-08 performance review. **All of it landed on
2026-09-08**; its header records what was built, what was decided
against, and what it measured.

Shipped and kept for their reasoning: `docs/plan-book.md` (M20 — the
book, all twenty-nine chapters, done 2026-09-10),
`docs/plan-architecture-v2.md`
(M0–M12), `docs/plan-review-fixes.md` (F0–F7),
`docs/plan-embedded.md` (M13), `docs/plan-desktop.md` (M14),
`docs/plan-capabilities.md` (M15), `docs/plan-invalidation.md` (M16).
Not started, in dependency order. **M19 has two prerequisites and they
are independent of each other**, so either may go first:

- ~~**`docs/plan-widgets.md` T11.6 — the `stack` axis.**~~ **DONE
  2026-09-10**, with `W1004` shipped in the same commit as T11.5
  pre-registered. T11.5's three widgets (dropdown, tooltip, modal) are
  now unblocked too.
- ~~**M18 — `Damage` as a set of regions.**~~ **DONE 2026-09-10.** No
  plan doc; the measurement is in the commit and in
  `docs/damage-amplification-decision.md`, which it partly supersedes.
- ~~**M19 — `docs/plan-glass.md`**~~ **DONE 2026-09-10** (T19.0–T19.6):
  `backdrop-filter: blur()` as `Glass<W>`, software only, with
  `docs/results-glass.md` for what it costs. Two of its seven tasks were
  decided *against* on measurement, which is where the doc is worth
  reading.

- **M24 — `docs/plan-select.md`** (T24.0–T24.3): the cascade's seed,
  and the `Select` it unblocks. Written from a reading of
  `examples/showcase`: the dropdown is hand-wired because three
  framework pieces that should have carried it could not be reached —
  `Popup`, the enum variant switch, and T11.5's never-built `Select`.
**M24 is done**: T24.0 and T24.1
  landed 2026-09-13, T24.2 and T24.3 on 2026-09-14, and **T24.4 —
  per-row addressing — on 2026-09-19**, as `%k` plus a descendant step
  that can reach an arena at all (it filtered on the table's parent
  chain, and a repeater's rows are not in the table). §1 has the measurement and the
  injection table, including the one that came back green; T24.1's
  entry has the 2.4× the cascade got faster for free.

- ~~**M22 — `docs/plan-liquid.md`** (T22.0–T22.6)~~ — **DONE
  2026-09-12**, all seven tasks; the queue entry above was stale until
  2026-09-19, when the code was checked against it field by field.
  Fresnel, inner shadow, saturation, sub-pixel sampling, dispersion,
  adaptive tint, press deformation, the smooth-minimum morph, and the
  GPU backend. `docs/results-glass.md` §0b–§0h own the numbers; the
  whole material costs **+18%** over M21's bevel at either panel size,
  and the GPU filter is 148 ms → **1.44 ms** at 1080p. Read §12 before
  §2: a four-agent review found five of the first draft's seven
  injections would have passed under their own injection, and the plan
  keeps the corrections rather than quietly replacing itself. **The
  §10/§11 rewrite earned itself twice over** — T22.0's first Fresnel
  test sampled the whole 13 px rim and measured a lift of 0.3 against a
  threshold of 12, which is the "bound computed from the wrong
  quantity" shape; and T22.1's half-pixel regression was caught by
  `glass_blur.rs`'s odd/even test, written before it.

- **M25 — `docs/plan-appearance.md`** (T25.0–T25.11): **DONE
  2026-09-15 — stopped at T25.5 on its own rule, and finished by its
  fallback.** T25.0 fixed stale hover and press shading under
  `Boundaries`; T25.2 shipped the sheet lint (`W1010`); T25.3 the palette
  and `app.setPalette`. The `Toggle` pilot — appearance as a look function
  on the widget, iced's shape — tripped two thresholds written before it
  was built and is in history as measured, not shipped. **T25.10 and
  T25.11 shipped instead**: colour fields on the widgets that need them,
  and palette roles in stylesheets that `Host::set_palette` re-resolves.
  T25.6–T25.9 are not built. `docs/results-appearance.md` T25.5 is the
  decision's evidence. **T25.12 measured the pilot again with its look
  cached (2026-09-16).** The cache works, the frame still trips, and the
  stop stands; the code is in history at `0df160b`. Its probe also
  overturned the attribution written before the build: the cost left is
  the cache check and the look-shaped paint, not the widget's size.

- **M26 — `docs/plan-frame-and-types.md`** (T26.0–T26.17): **Phases A
  and B are done** — A on 2026-09-17 (T26.0–T26.5), **B on 2026-09-19**
  (T26.6–T26.13). **Phase C landed the same day**
  (T26.14–T26.16): `wid_index!` resolves a `#[widget_id]` at compile
  time, so a typo is a build error rather than a frame that never
  redraws — and a **duplicated** id cannot be addressed at all, while
  styling still matches every node carrying it, which is why the refusal
  lives on the addressing path and not in the derive. `Seed::new` now
  **requires** its field mask: the `Fields::ALL` default was the
  `W1010` lint's off switch, and it was what a new widget got by doing
  nothing. The derive asserts both array lengths, and the injections
  showed the plan's "unfalsifiable" claim true of exactly one of the
  four cases. Only **Phase D** — the measurement round that decides
  which of the review's 18 plausible findings are worth building — is
  left. Phase B's headline figures, each on the
  arm its task named and eight runs a side:
  `TextInput` layout **47×** and `TextArea` **108×** (they measured what
  shaping had already returned); `Badge`/`Chip` **55×** (no memo at all);
  the cascade **1.56×**; a popup's damage **37.5×** on the synthetic arm
  and 100% → 84% of the window on the showcase's real dropdown; the GPU
  handed 5,000 px² where it used to get 452,400; and the raster path from
  1.00 + 3.00-per-panel allocations to **zero**. **Two tasks reported
  *no* win and say so**: T26.9's frame delta sits inside its own arm's
  spread, and T26.10's is below what its arm resolves — both kept for
  reasons other than the number. **T26.7's named arms could not move at
  all**, because neither lays out a text widget; the arm was added where
  it belongs. T26.1 fixed the enum derive zeroing its active variant under
  `Boundaries`, T26.2 the agent reporting a hidden node's container kind,
  T26.3 the text memo serving a stale box after a font-size or weight
  change, T26.4 an `Assembled` slab seeding hidden nodes from a live
  probe, T26.5 `Boundaries<N>` wrapping its length at 256 marks — after
  which every subtree answered clean and the frame skipped the whole
  tree. **Four of the five were invisible under the default
  `Everything`** or latent for want of a fixture, which is what Phase A
  was for. T26.0 added the six
  arms the review could not price — `place`, `dispatch`, the sheet lint,
  an `Either` frame, `Badge`/`Chip` against a real face, and a
  popup-open damage ratio — proved each moves under its own injection,
  and recorded the baselines. Two arms were vacuous on the first attempt
  and were rebuilt, and two of the plan's own proposed injections could
  not fire and were replaced. Written 2026-09-17 from a 14-agent review
  of the frame path
  and the type-level guarantees (42 findings; 20 confirmed, 18 plausible,
  4 refuted). **Phase A is five defects, not optimizations** — the enum
  derive zeroes the *active* variant before laying it out, so a clean enum
  subtree collapses under `Boundaries` and is correct under `Everything`,
  which is M25/T25.0's shape again. Phase B is the confirmed
  optimizations, each with its bench arm named first; Phase C the
  compile-time guarantees; **Phase D is a measurement round that decides
  which of the 18 plausible findings are worth building at all**, with a
  kill rule written before the probes. §6 records what the verifiers
  corrected, including four findings the review refuted and nine numbers
  cited for the wrong quantity.
  **All four phases are done, 2026-09-19.** Phase D probed its fourteen
  live findings out: **six closed on a measured ceiling** (1, 4, 5, 6, 8,
  11), every one of them *true as written* and worth nothing measured;
  **one was a defect** (12 — the text memo does not key on the display
  scale, which the plan predicted needed "an event ordering nobody has
  produced" and is in fact the ordinary monitor-to-monitor drag, since
  `ScaleFactorChanged` carries a new scale *and* a new physical size);
  **two shipped** (13, `FontStack::prepare` scanning the chosen face once
  instead of twice, −5.9% on a text-heavy layout; and 10,
  `lint_sheet_deep` asking for arenas once instead of once per rule,
  **4.04×**); and **four are promoted with their numbers and not built**
  (3, 9, 14, 15). The largest unbuilt one is 9 — the per-node arena ask
  costs 5.9 ns/node and −40% of `cascade_deep`, but removing it needs a
  const forwarded through 54 hand-written `Widget` impls, where a wrapper
  that forwards it wrongly silently stops styling the arena beneath it.
  Two Phase D lessons are general: **four runs a side could not separate
  a real effect twice** (findings 3 and 13), and eight could; and **two
  arms that disagree about one quantity are a fact about the arms** —
  finding 9's two call sites differed by 20×, and the cause was code
  alignment shifted by adding a bench arm.

- **M27 — `docs/plan-widget-parity.md`** (T27.0–T27.12): the thirty-three
  widgets left between here and Lumen's set — Stepper and FindReplaceBar
  dropped by the ask, a number input added — and, the larger half of the
  document, **the gate each one goes through**: an action inventory
  written before the widget and stored as data so coverage is an
  assertion rather than a review question; a showcase entry seeded to
  reach every state it names; a per-widget drive script run against the
  live window under **both** invalidation strategies, three assertions
  per action (it landed / the specific consequence, with the quantity
  printed beside its bound / the same input just outside does nothing);
  and an adversarial agent that must produce injections, not opinions.
  **The adversary is itself tested** once per tranche against a planted
  weakness. §2 names three prerequisites already owed elsewhere — per-row
  addressing (`docs/plan-select.md` T24.4), the stroked rect `Style` and
  `Cmd` still lack, and three taken names. **T27.3 retrofits the harness
  to the eighteen widgets that already exist and does not close if it
  finds nothing in them.** M23's §4 task list is superseded; its
  groupings are kept because M27's tranches inherit them.
  **T27.0 landing 1 shipped 2026-09-18**: the `~text` selector matches a
  label as well as a value, and the pointer path takes its centre from an
  entry's bounds, so a repeater row is clickable by the text it shows.
  `scripts/agent_drive.sh` picks the Switch by name instead of
  multiplying a row height. **T27.1 shipped 2026-09-18**: `Cmd::StrokedRect`
  and `border_width`/`border_color` on `Style`, inset so a bordered control
  still lines up with an unbordered one. `Painter::stroked_rect` is
  **required**, not provided — an injection reproduces the `Deferring`
  bug exactly by making it provided. It cost 16 B per node and +676 B of
  `.text` (`docs/results-embedded.md`), re-budgeted rather than edited.
  **T27.2** settled the three taken names (`SelectMenu`; Canvas and Tree
  keep theirs). **T27.3's harness shipped 2026-09-19** —
  `just widget-drive` drives every action a widget accepts against the
  live window under *both* invalidation strategies, with three assertions
  per action and coverage as an assertion rather than a review question.
  Its prediction held: **six defects while retrofitting the first six
  widgets**, five of them in the framework — duplicate author ids (now
  `W1011`), `after_update` unable to report, `ui.lastDamage` answering
  with a bounding box instead of M18's region set, the journal folding
  children into containers, a container's own paint never signed at all,
  and `Cmd::hash_into` folding a text run's buffer offset. Damage per
  interaction went from 170×–1 200× the widget's own box to **1.00×**
  (`docs/damage-amplification-decision.md`). Twelve widgets are left to retrofit; the harness drives 18
  actions across six today, every one at 1.00×. *(Corrected
  2026-09-27: the 1.00× is the agent journal's damage in logical units,
  over repainting actions. It never measured what the surface presents;
  M48/T48.4 prints that beside it, `docs/plan-agent-truth.md`. Every
  "green both ways" below was re-run at its own SHA by M42/T42.8, on the
  binary each leg launched: all legs pass, `docs/results-drive-identity.md`.)*
  **T27.4 shipped
  2026-09-19** — `Card`, `Toast`, `Tooltip` in `fulgurite-widgets`,
  and three more defects the drive found: a `Repeat` handled no wheel at
  all (so **a `Select` with more options than fit could not be scrolled
  by anyone**), it measured its viewport from the limits it was offered
  rather than its own resolved box (M24/T24.2 fixed that asymmetry for
  the width and left the height), and a tooltip drawn over its own
  control took every click on it, because the overlay pass hit-tests
  before `Node::hit`. Nine widgets, 24 actions, green under both
  strategies. **T27.5 shipped 2026-09-19** — `NumberInput` (the ask's
  addition, built against the plan's own eleven-row inventory),
  `RangeSlider`, `SearchField`; plus two more findings: no widget in
  `fulgurite-widgets` published anything to the agent (the crate had
  no `observe` feature), and **a wrapper must loosen a child's limits to
  let it shrink** — the maximum is inherited, the minimum is not.
  Twelve widgets, 33 actions, green both ways.
  **T27.6 shipped 2026-09-19** — `Tabs`/`BottomNav`/`NavigationRail` as
  one `Strip<KIND>`, plus `AppBar` and `PullToRefresh`, which are *not*
  strips and the tranche table's grouping was wrong about. A render
  caught the rail's selected label drawn in a transparent background —
  invisible on its own fill, §3b's ghost button for the third time in
  M27. Seventeen widgets, 42 actions, green both ways.
  **T27.7 shipped 2026-09-19** — `Modal`/`Sheet`/`Drawer` as one
  `Veil<W, KIND>` that defers *itself* so scrim and panel land together.
  `W1011` fired a third time (one body type shared by three veils), and
  the harness now refuses to drive any tree carrying one: **an author id
  lives on a type's field, so a composite used twice is unaddressable by
  construction.** Twenty widgets, 51 actions, green both ways.
  **T27.8 shipped 2026-09-19** — `wrap` and `grid` as **derive axes**
  (one lowering: a grid is a wrap whose break is a count, not a width),
  plus `SplitPane` and `Collapsible`. There is deliberately no
  `Accordion`: it is a column of `Collapsible`s, and a type per section
  count is what owning the one-open rule would cost. Twenty-four widgets,
  59 actions, green both ways. **T27.9 shipped 2026-09-19** —
  `PickList`/`Combobox`/`Menu` as one `Chooser<KIND>`, which do *not*
  use `Repeat` (a bind `fn` cannot capture the widget owning the
  options). It forced **T27.0's third landing**: a descendant step,
  `#outer > #inner`, after `W1011` fired four times on the same cause —
  a part id lives on a type's table, so a composite used twice is
  unaddressable by construction. `W1011` is scoped to match. Twenty-seven
  widgets, 64 actions, green both ways.
  **T27.10 shipped 2026-09-19** — `Pagination`, `Tree`, `DataGrid`, and
  a defect only the live assembly could find: the agent's per-frame
  audit measures every leaf twice under 1e6/2e6 px boxes, and
  `Repeat::layout` clamped its *stored* scroll offset against the box it
  was handed — so **a grid could not be scrolled at all** while a unit
  test, a headless `Host` and `tests/repeat_scroll.rs` all agreed it
  could. Layout derives and no longer decides; the viewport comes from
  `place`; `Repeat` overrides `Node::probe`, the hook that exists for
  exactly this. **Its adversarial review (§5, run for real) found
  fifteen more** — a pagination whose current page number was painted
  *outside* its own pill in the pill's contrast colour (an empty blue
  lozenge, shipped), a tree painting 116 px outside its box, and
  `Event::Hover`: a `PointerMove` reaches a widget only under pointer
  capture, so two widgets' hover highlights were unreachable code. The
  review's planted weakness was caught, so the adversary passes its own
  gate. `AgentHost::pump` now answers `(frame, handled)` — the only
  direct answer to "did that input land", and the only way to test an
  action whose correct outcome is that *nothing happens*.
  **T27.11 shipped 2026-09-19** — `ColorPicker`, `DatePicker`,
  `TimePicker`, `FilePicker` as one `Picker<KIND>`: a trigger and a
  popup of *cells*, because a swatch grid, a month, a clock and a file
  list are the same geometry. Three of its defects were caught by
  looking at the render — a six-column palette that cut across its own
  hue families, a month with no weekday strip, a clock with no seam
  between hours and minutes. Thirty-four widgets, 88 actions, green both
  ways.
  **T27.12 shipped 2026-09-19 and closes M27** — `RichText`, `Markdown`,
  `RichTextEditor`, `PaintBox`. A span is a **word**: the measure hook
  answers how wide a string is, not where it would break, so a span
  never wraps inside itself and the breaker only decides whether the
  next one fits. Markdown has **no italic** and says why — `Painter`'s
  only typographic axis is weight, and markup that rendered identically
  to plain text would claim to have done something. **The render found
  a defect sixteen green tests did not**: `**bold**,` — emphasis
  followed by punctuation, the ordinary case — does not end with `**`,
  so an end-strip never closed it and every word after stayed bold. The
  parser scans *inside* the word now and a marker toggles.
  **And `PaneGrid`, which §1 listed and T27.8 never built** — caught by
  checking the count mechanically instead of restating it, one `grep`
  per name because "thirty-three are built" was about to be written
  down. Four panes and three dividers, a shared vertical and one per
  column; iced's is a *tree* the user re-arranges, which is topology as
  data, so what is missing is named in the rustdoc rather than faked.
  It also forced `~=`, an exact-text selector: one widget's name can be
  a prefix of another's, and `~RichText` matched `RichTextEditor` too.
  **M27 is closed: thirty-three widgets, checked name by name.** Thirty-
  nine drivable entries, 94 actions, green both ways.

- ~~**M28 — `docs/plan-tasks.md`** (T28.0–T28.12)~~ — **DONE
  2026-09-20**, all thirteen tasks. iced's `Task` and `Subscription`
  shapes in this architecture's terms, with **chains as data**: a
  continuation is a *step index*, not a closure across an await, which
  is the same move that let positional identity replace captures in
  handlers. `docs/results-tasks.md` owns every number; its threshold
  table was written before any of it was built and is unchanged.

  Written 2026-09-18 and **revised the same day after a seven-lens
  review: 42 findings, 13 blocking.** The first draft could not be
  built — nothing could *spawn* a task, no message type reached the
  host, and a reload bumping the epoch made the cross-swap gate
  unpassable. §5 records all of it.

  **T28.7 is the milestone's centre and the one to read**: a chain
  started against v1 completes into v2's step function across a real
  dylib swap, with the pending descriptor held by the loader process as
  three `u64`s. Its injection — holding the continuation as a captured
  function pointer — makes the demo answer with v1's value, which is
  `docs/events-decision.md` rule 3's defect **demonstrated rather than
  argued** for the first time since that rule was written. *(Corrected
  2026-09-27: that injection lives on the fixture side, and
  `fixtures/hot-host` holds only the descriptor, so T28.7 proves the
  descriptor survives, not that the framework carries a chain. A window
  swap re-issuing work in flight is M49/T49.10's,
  `docs/plan-reload-hardening.md`.)*

  **Three plan claims were falsified by building them**, and all three
  are recorded where they were wrong rather than quietly fixed: §2.6
  said the hand-written `App` impls would be untouched (associated type
  *defaults* are unstable, so `type Msg` is required and 19 impls
  changed — the count was 19, not 13); the first draft had a reload bump
  the epoch (T28.8 now tests the opposite, with the first draft's own
  specification as the injection); and `fixtures/hot-app`/`hot-host` did
  **not** "already drive a swap with state in flight", so T28.7 built
  what the gate needed.

  **Bounding the inbox made it faster**, which is worth knowing because
  the opposite is the usual trade: 19.4 → 14.7 ns per result, since an
  unbounded channel allocates a node per send and frees it per receive.
  M28's whole per-frame cost is inside the idle arm's own spread
  (351.19 µs against 349.97–351.47 before it), and the embedded profile
  links **zero** task symbols.

  **T28.12 is why the milestone needed a "use the thing" task.** Every
  piece had a passing test and the live window still could not run a
  task: `run()` installed neither the waker nor a spawner, and
  `about_to_wait` never set `WaitUntil` from the host's deadline, so a
  timer on an idle window was never checked. Both are defects no
  headless test can exhibit.

- **M29 — `docs/plan-damage-precision.md`** (T29.0–T29.4): **T29.0 and
  T29.1 done 2026-09-21 — the probe's kill rule did not fire, so the
  rest is justified.** M26's Phase D measured `#[bind]`'s blast
  radius — one binding writing one label calls `mark_all`, and `mark_all`
  under `Boundaries` costs exactly what `Everything` costs: **6.22 µs,
  9.7×**. **The prescription it recorded is wrong and §5 says how**: the
  derive sees `ui.card.value` as *tokens*, not types, so it cannot resolve
  a path to a node index; `with =` and `after_update` can never be
  narrowed; and the 9.7× is layout-only on 901 synthetic nodes. So the
  milestone **builds a spreadsheet fixture first** — thousands of table
  nodes, a virtualized body, and one bound label on the table — and
  T29.1 is a probe with a kill rule that can end the milestone. The fix,
  if it survives, is per-field offsets as consts, which associated types
  make possible where a proc macro cannot.
  **It survived — and a seven-lens review then found the fixture
  measuring something other than what it said.** `benches --bin grid`
  (`just grid`) is a 2,227-node spreadsheet; one edit costs about a third
  of the frame (`docs/results-damage-precision.md` T29.1), and the kill rule wanted anything above the arm's spread, so
  T29.2–T29.5 are justified. `docs/results-damage-precision.md` owns
  every figure. **The review's central finding is the milestone's
  premise, not its details**: `pump_with` calls `mark_all()` for a
  consumed event eighty lines before it asks `App::update` anything, and
  every `#[bind]` in this workspace is written by a click handler — so
  the saving is **zero on the frames applications actually produce**,
  and the probe now measures that frame beside the others (§2.5). Two of
  §2.3's mechanism and T29.3's injection did not survive either: an
  associated-type chain cannot be named past the first hop, and the
  plan had specified an injection it predicted would leave the gate
  green. **The fixture's best output was a defect it was not built to
  find**, and **T29.5 then found that finding's own attribution wrong**:
  the 12.2 µs was real, but 10.8 of it was the *fixture's* row bind
  calling `format!` — one heap allocation per row per frame — and not
  `Repeat` re-laying a clean window, which costs ~1.5 µs and was decided
  against. **Nothing caught it because `alloc_gate.rs`'s two repeater
  arms both bound with `noop_bind`**, so the zero it proved was a zero
  for a list whose rows are never filled in; the only thing that
  allocates on a repeater frame is a bind that *writes*. T29.5 shipped
  the missing arm (its injection fires at 19 allocs/frame on a 19-row
  window), the rustdoc on `Repeat::bind` that says a bind is
  steady-state code, and the fixture's own fix. **A real number
  attributed to the nearest plausible mechanism is the failure mode
  here** — the measurement was never wrong, the story was, and only
  splitting the quantity four ways separated them.
  **And the lesson that generalises**: T29.0 had injected its faults and
  watched them go red, and four of its seven defects survived that,
  because each was a question nobody had asked the fixture — how many
  rows did you materialize, did anything shape, which passes are in that
  column, who wrote the value. Asking what a fixture *contains* is a
  distinct method from asking whether its assertions can *fail*.
  **DONE 2026-09-24 (T29.2–T29.4, T29.6):** a binding marks its own node
  (found by address, cached per site), and a click on a split application
  narrows too — its frame lands on the narrowed row
  (`docs/results-damage-precision.md` T29.6).
  **Amended 2026-09-23:** T29.2–T29.4 wait for M33 (below). Narrowing
  the `handled` path, which §4 had deferred, is now **T29.6**, because
  M33 makes it possible. Paint culling stays shelved on §4's condition.

- ~~**M30 — one crate owns the widgets.**~~ **DONE 2026-09-21.** Every
  user-placeable widget moved from `fulgurite` to
  `fulgurite-widgets`: `Label`, `Button`, `Fixed`, `Spacer`, the
  three toggles, `Slider`, `TextInput`, `TextArea`, `Image`,
  `ScrollView`, `Select`, `Popup`, `Glass`. No plan doc; the reasoning
  is in the commit and in `docs/results-widget-crate.md`.

  **The number the old split was argued from does not support it.** The
  widgets crate's manifest argued from the embedded budget; the leaf
  `no_std` profile links `.text` **27,024 B** (at M30; the current figure
  is the headline in `docs/results-embedded.md`) with every widget in the
  optional crate against 27,036 B with the first tier in core —
  *twelve bytes smaller*. The gate was never the crate: it is
  `#[cfg(feature)]` and the linker, and both drop what a tree does not
  name whichever crate it lives in.

  **What stayed is not widgets**: `Either`, `List`, `Dyn` and `Repeat`
  are what the *derive* builds, and `fulgurite::ops` keeps the layout
  helpers derive-generated code calls. Splitting `ops` in two closes
  `docs/plan-review-fixes.md` **F6.1**, which that module's own rustdoc
  had named as "the honest end state" and deferred for churn.

  Three things worth carrying forward. **The precondition was a latent
  defect**: `fulgurite-widgets` advertised an `alloc` tier and could
  never build `no_std`, because its dependency line omitted
  `default-features = false` — and the failure named *core* ("std is
  required by fulgurite"), which is why an advertised tier went
  unexercised. **The derive needed no change at all**, because it had
  never named a concrete widget type. And **a feature seam only a live
  gate could find**: a widget's `observe` impl is gated on the widgets
  crate's feature, not core's, so an agent build that forgets
  `fulgurite-widgets/observe` reports every label as
  `GenericContainer` with no value — caught by `counter-window --drive2`,
  not by any unit test.

- ~~**M31 — `docs/plan-application.md`** (T31.0–T31.3)~~ — **DONE
  2026-09-23**, all four tasks. An application had **two construction
  paths and nothing checked they agreed**: its author wrote
  `Counter::new()`, and the framework rebuilt it with
  `Default::default()` because `Reloadable::fresh()` derived to exactly
  that. `Application::build` is the one path now, `fresh()` routes to it,
  and `Application::style` is re-asked on every swap so an edited
  stylesheet reaches the frame. **The derive needs no new attribute** —
  an application is the thing with a `#[tree]` field, and a field
  attribute is visible to every derive on the struct.
  **Two of the four tasks were rewritten by building them.** T31.1 said
  25 types and the right number was four: the derive already *forces*
  the trait on every reloadable application, which is exactly the set
  where two paths can exist, and most `#[tree]` types are test fixtures
  that never swap. It also found what the trait cannot express —
  `build(sigma)`, `build(k)`, `build(entry, open)` are **parameterised
  constructors**, so `examples/glass`, `glasswall` and `showcase` keep
  `Host::new`, which is why that constructor stays. T31.3 specified a
  pointer-range check against a host's sheet, and `fixtures/hot-host`
  has **no `Host`** — a loader cannot name the application type across a
  dylib boundary, and a `Host` inside the dylib dies with the swap, so
  that arrangement cannot exhibit the defect at all. The scenario that
  can is a host outliving the application it holds, which is what
  `Host::adopt` serves. So the dylib test proves the **lifetime** fact
  (v1's selector still reads `panel-v1` at its old address after v2
  loads — the loader never `dlclose`s, so a kept sheet styles by last
  week's rules in silence) and `tests/reload_sheet.rs` proves the
  **behaviour**; neither proves both.
  T31.2's refusal is a **coherence conflict**, because Rust has no
  negative bounds: a blanket impl that overlaps only when `Self: Default`,
  so rustc answers E0119 and *prints the trait's name* — which is why the
  name is a sentence. Both directions checked in one session, since a
  blanket written wrong refuses every application instead of none.

**Queued 2026-09-23, from the handoff's six decisions, and revised the
same day after a seven-lens review of the plans** (62 findings: 58
confirmed, 4 plausible, 2 blocking). Each plan keeps a "What the review
found" section rather than silently replacing itself.

**Dependency order:**

- M32 first.
- M33 after M32. T33.4's gate uses the `--shot` paths T32.1 adds.
- M29's T29.2–T29.4 and T29.6 after M33. T29.6's *Measure* also waits
  for M34/T34.2.
- M34 alongside M33.
- M36 after M32, and M37 after M36.
- M35 is independent of all the rest.

- ~~**M32 — `docs/plan-program.md`** (T32.0–T32.2)~~ **DONE 2026-09-24**,
  62 of 62 migrated frames byte-identical; its migration found tasks-demo's
  sheet had never matched anything (§6).
  `application(boot)`, iced-shaped, with constant-or-function
  `title`/`style` and a boot that may capture and may return initial
  jobs. **The program description is the only source** of construction
  and styling, for the window and for every headless host
  (`Program::host()`). `Config::stylesheet` and `Application::style`
  go, and boot supersedes `Application::build`. The first draft's
  "reload through the builder's `fn` pointer" was **rule 3's defect**
  and was removed.
- ~~**M33 — `docs/plan-state-split.md`** (T33.0–T33.4)~~ **DONE 2026-09-24**;
  it found and fixed a dismissal defect on the way (`f72fb05`). Ship
  `proto/state-split`. `App::State` puts the tree out of a handler's
  reach by type. `#[bind]` gains a source path and a value form.
  **`Select` becomes a controlled widget**, following `Toggle`'s
  precedent, which is what the showcase redesign needs. The prototype's
  "no handler writes the tree" was false: showcase, tasks-demo and
  glass all do.
- ~~**M34 — `docs/plan-boundaries-default.md`** (T34.0–T34.2)~~ **DONE
  2026-09-24**: `Boundaries<256>` is the default for `Host` and the window;
  the inventory found a tick that wrote the tree unmarked. the
  inventory (`agent-drive` turned out to be `Everything`-only). A
  shadow oracle that re-lays out into scratch state **inside one host**
  and reports through the agent rather than panicking. Then both
  defaults flip, the winit alias and `Host`'s type parameter, with
  `everything` kept as a diagnostic feature.
- ~~**M35 — `docs/plan-observe-cost.md`** (T35.0–T35.2)~~ **DONE 2026-09-24**:
  the frame arm's `observe` cost is gone; the grid never paid it. the cause is
  measured (`docs/results-competitive.md` §7, "Attributed"). The fix
  is a **required**, table-driven, statically dispatched observe walk,
  which the agent moves onto as well, with an equivalence gate against
  the `&dyn` walk. The symbol table is the gate, and the clock is the
  record.
- ~~**M36 — `docs/plan-panic-recovery.md`**~~ — **DONE 2026-09-24**,
  all six tasks. `just panic-drive` drives seven panic sites in a live
  window under both strategies, and `just hot-demo` catches a library's
  panic inside the library — the loader's own hook, installed
  throughout, is asserted to see **zero**, which is the `cdylib` fact.
  (T36.0–T36.5): a screen with
  the message, `file:line:col` and the nearest application frame. It is
  compiled in for debug builds, and for **release builds with
  `fulgurite-winit/reload`**. One guarded entry covers every path,
  the agent's `Live::pump` included. Input is swallowed while the screen
  is up, and recovery is an explicit retry: R, or `app.retry`.
- ~~**M37 — `docs/plan-window-reload.md`**~~ — **DONE 2026-09-24**,
  all six tasks. The window drives a `Session`, and a hot library
  exports one through `export_program!`. The boundary is borrowed
  pointers behind an ABI stamp, **by measurement**: a real byte encoding
  exceeded the frame arm's spread on three of four entries. `just
  hot-window-drive` edits a copy of a live window's source and swaps in
  0.46–0.64 s (`docs/step4-hot-reload.md`). Driving it found two
  defects no headless gate could: a fixed-back build left its error up
  forever, and the error bar **outlived its fix**, because its pixels
  were the window's and in no session's damage. **A stamp's sizes alone
  did not catch an `observe` build**: no listed type changed size while
  every vtable did, so the feature field is the load-bearing one.
  (T37.0–T37.5): hot reload inside a window, modelled on `hot_ice`. The **`Host` lives in the
  library**, because the tree holds code, which iced's does not. A swap
  re-runs the new build's `program()`/boot and grafts the
  `#[reload(keep)]` state onto it. The build and watcher are built in,
  failed builds are shown over the running application, and a
  successful swap clears M36's screen. v1 never unloads a library.

- **M38 — `docs/plan-deep-review.md`** (R1–R18): **DONE 2026-09-24.**
  A deep review of the four goals. It reviewed and built nothing.
  `docs/results-deep-review.md` owns every figure. 182 findings survived
  adversarial verification (2 S0, 16 S1, 77 S2, 87 S3/S4). None was
  refuted, but verifiers lowered 19 severities.
  **Verdicts:** performance, configurability and embedded are *partly
  met*; the agent, hot reload and mobile are *not met*.
  **The two S0s:**
  - **R14-F1:** any web page can drive a running dev app through the
    agent endpoint. The line transport skips HTTP header lines as parse
    errors, then executes the body. It was reproduced three times,
    including from a real Firefox.
  - **R1-F1:** damage is logical but presented to a physical surface, so
    every scale other than 1.0 leaves stale pixels in the default
    configuration.
  **The S1s cluster where the queue is about to lean:**
  - Boundaries misses compose, tick, `Repeat` data and the audit's probe
    (R1-F2..F5), and M34/T34.1's shadow oracle, as planned, cannot see
    three of those four (R1-F6).
  - An idle window never fires its timers (R7-F1), and the two gates
    cited for it stay green with the wiring removed (R7-F2).
  - "Raster allocates nothing" holds only on stand-in fonts (R8-F1).
  - No window can hot reload while the docs say one can (R4-F1).
  **74 tests or gates were found proving nothing**, the table AGENT.md
  keeps extended; each is listed with the injection that exposed it.
  **Seven kill rules or injections in M29, M32–M34 and M37 cannot fire as
  written** (§7).
  **Proposed follow-ups, M39–M55:** M39 (agent transport), M40 (physical
  damage), M42 (drive-harness identity) and M43 (static gates and CI) go
  first, and M41 (Boundaries completeness) is a prerequisite of M34's
  flip. **Now planned: see the M39–M55 entry below.**

- ~~**M39–M55 — `docs/plan-m38-fixes.md`**~~ — **DONE 2026-09-27** on
  branch `m39-m55-fixes`, **`just ci-verify 29a2fe7` green**: 28 steps,
  0 failed, 0 skipped, a clean tree. That covers every test tier, the
  live gates, the firmware, the GPU, miri, the book and three self-test
  tiers. Every task is done except **T49.12**, a live latency gate that
  needs a library target in the showcase M56 is redesigning. It waits for
  M56.
  - **The three S0s are closed.** Damage is physical, so a scale other
    than 1.0 leaves no stale pixels (M40). The agent transport closes on
    anything but a JSON object and binds loopback only (M39). An IME
    commit marks what it changed (M41/T41.1).
  - **M34's evidence was gathered again** with an oracle that inspects
    without repairing (M41/T41.7), on a harness that names the binary it
    drove (M42). Every leg passed, and the first sweep found a real
    divergence in the shipped showcase, which T41.3 fixed.
  - **Merge-time integration found about a dozen defects that no branch
    could see alone.** Each is fixed in its own commit, with red and
    green evidence. Examples: a `harness=false` test counting as zero
    tests; a launcher flag that read as a cargo target; allow entries
    and a firmware headline that one branch made stale for another;
    M48's doc link and M55's `hot` build, which only `check-extra`
    builds; and M55's W1003 firing on every open popup. **Run `just ci`,
    not `just test`, before calling a milestone done.** That is now the
    rule in this queue's preamble.
  - **Decided against on measurement.** Each is in its plan's "What
    building found":
    - T50.9's bounded glass capture (unsound for every material);
    - T50.4's pool, where the exact budget ships instead;
    - `a11y` on by default (its kill rule fired: +4.12 MiB), so the
      showcase opts in;
    - M53's arena-owner list, replaced by a walk over marked ranges.
  - **Open, recorded rather than fixed:**
    - dark palettes fail contrast, because widget defaults are
      light-theme values (M54 §6; shared with M56);
    - a 2 px seam under every card shadow (M51 §6), which changes every
      golden when fixed (fixed by M102/T102.9; no stored golden held a
      shadow, so none moved);
    - `ui_check.py`'s p50 line cannot fail (M48 §6; information only
      since M102/T102.10);
    - the drive harness could judge lint findings by key rather than by
      index (M55 §6; done by M102/T102.3);
    - intermittent segfaults of unrelated programs on the reference
      machine (python3, LLVM `opt`, rustc; `dmesg` shows ip 0), which
      look like hardware or system instability rather than any code.

- **M60 — `docs/plan-tally-slim.md`** (T60.0–T60.5), branch
  `tally-slim`: `examples/counter-window` onto `Program::run`. About 540
  of its 1,383 lines re-implement the window crate's loop, and only two
  things needed that loop — app-level keys and a sheet keyed on the
  count's sign — so the milestone is two framework hooks
  (`Program::on_key`, `Program::style_by`, both through
  `Host::pump_with`) and then the migration. **T60.0–T60.5 DONE
  2026-09-28, `just ci-verify 8d496c1` green** (28 steps, 0 failed, 0
  skipped): the tally runs on `Program::run`, 1,383 → 514 lines, its
  window loop 538 → 0. The migration found two framework gaps every
  `Program` window had: no input latency in `app.perf`, and a `ui.lint`
  audit measuring with the block stand-in instead of the session's face.

- **M61 — `docs/plan-lss.md`** (T61.0–T61.7): `.lss` stylesheets,
  **parsed at compile time**. **T61.0–T61.7 DONE 2026-09-28, `just
  ci-verify 0793dd5` green** (28 steps, 0 failed, 0 skipped; live gates
  on a private Xephyr display). All three kill rules hold
  (`docs/results-lss.md`): K1 zero bytes in four firmwares, K2 +9 ms
  (tally) / +44 ms (showcase) of warm build, K3 0 reader symbols in a
  release window. The tally's sheet is `app.lss`, its frames
  byte-identical at −3, 0, 7. Found: the first tree checks spent 88 of
  K2's 100 ms (one table pass now); `cfg(debug_assertions)` is false in
  the shell's dev build, so the window decides when the file is read
  live (`Program::live_lss`); paths resolve from the invoking file.
  - **What it is:** `include_lss!(Tree, "app.lss")` emits the same
    `const` rules a person writes by hand. Its claim is zero bytes and
    zero instructions over a hand-written sheet (kill rule K1: the
    firmware's `.text` and `.rodata` byte-identical).
  - **Errors at build time:** an unknown property, a bad value or an
    `#id`/`.class` the tree lacks is a compile error at `file:line:col`.
    A kind selector stays with `W1010` at run time, because `NodeDesc`
    carries no kind.
  - **v1's grammar:** what our cascade can apply, plus `@tokens`,
    palette roles as `$tokens`, and `@sheet` blocks for `style_by`.
    Everything else in Lumen's `.lss` is a named compile error.
  - **Dev builds:** the same parser reads the file at run time, so a
    colour change needs no rebuild.
  - **Deferred:** a compile-time cascade (§4).

- **M80–M90 — `docs/plan-iced-roadmap.md`** and its eleven milestone
  plans: what iced's roadmap to 1.0 has that this framework does not,
  on branch `iced-roadmap`. **Queued 2026-10-04; T80.0 starts it.**
  - **Closed so far:** **M80a DONE**, `just ci-verify 1cd123e` green
    (28 steps, 0 failed, 0 skipped; the first run's `selftest-build`
    red was a `zerocopy` miscompile in the selftest copy that did not
    reproduce, the known machine instability). **M80b and M81a DONE**,
    `just ci-verify 123e138` green (28 steps, 0 failed, 0 skipped).
    M80b's first run, at `d4859b4`, failed the full-catalogue live
    drive: T80.5's IME check demanded an area from `PickList`'s
    read-only trigger, which no single-widget drive had met; fixed in
    `123e138` (a read-only field publishes `readOnly`, and the check
    runs both ways). K81a fired at T81.3 (Complex 2.17x / 3.63x Basic)
    and its written response holds it (0.97x / 0.99x). **M81b DONE**,
    `just ci-verify b873ab0` green (28 steps, 0 failed, 0 skipped).
    **M82a, M82b and M83a DONE**, `just ci-verify a4080ea` green (28
    steps, 0 failed, 0 skipped): one record for three closes, since
    M82a's close (`a77cc52`) and M82b's (`5b6da2b`) are ancestors of
    M83a's. M82a's own run failed four steps on a full disk ("No space
    left on device"), not on code; a reboot had also left the CI
    copies' incremental caches half-written (an incremental-compilation
    ICE), cleared before the re-run. Rulings recorded in the plans:
    K82c is read one-sided as a stop (a faster median is not a firing);
    K83a is measured on the reference GPU (llvmpipe's 111 us/shader is
    recorded, not a firing). **M83b, M84a and M84b DONE**, `just
    ci-verify 2fcb000` green (28 steps, 0 failed, 0 skipped). M83b's own
    runs at `1024cba` failed: first on a full disk, then
    deterministically on the live tiers, because four drive scripts
    read the showcase's entry list from `catalog.rs`'s text and T83.6's
    `#[cfg]`-gated `ShaderView` entry skewed every later index by one
    (fixed in `553ac3c`: the drives ask the binary, `--entries`); then
    `selftest` refused `check_default_crates.sh` in a parentless
    one-commit copy (fixed in `11c7aa2`). One run was restarted after a
    rustc hung 79 minutes on `x11_dl` (the machine's instability). K84b
    fired on its third condition (GStreamer dev libraries absent), so
    `fulgurite-video` is deferred; it reopens when the owner installs
    `libgstreamer1.0-dev` and `libgstreamer-plugins-base1.0-dev`.
    **M85 and M86 DONE**, `just ci-verify 262643a` green (28 steps, 0
    failed, 0 skipped). M85's run at `73f174c` failed `stack`: T85.1's
    out-of-line `Round::limits` put three temporaries on every derived
    level's stack (+72 B a level); fixed in `1148444` by recovering the
    bytes, not re-budgeting -- and changes to emitted layout code now
    check `just stack` beside `just firmware-delta`. K85c fired
    (`scope_end` costs +11.6% on every frame), so container culling is
    decided against and T85.8 does not ship; K85e decided the capture
    phase against (one real case of two). **M86 stopped at T86.1 on
    K86b**, re-measured on a quiet machine after the first reading was
    taken beside a CI run; T86.1 (the level, the blend behind
    `transitions`, `transition-duration`) stands, T86.2-T86.4 are not
    built. A defect found on the way is fixed in `c22d6a0`: a popup
    inside a `List`/`Repeat`/`Dyn` drew nothing and was not hit.
    **M87 DONE** (T87.0-T87.7), `just ci-verify 6984df0` green (28
    steps, 0 failed, 0 skipped). K87 fired on measure, so widths are
    reused by word content (a 64 KB append 3.23 -> 0.57 ms) rather than
    re-parsing incrementally; K87c fired too; K87a and K87b were not
    reached (`docs/plan-markdown.md`). A CI run must take its driver
    from the commit it tests (`git show <sha>:scripts/ci.sh`): the
    first run at 6984df0 died when a later commit edited `ci.sh`
    under it. *(Since M96/T96.8 the record names its driver's blob and
    `ci-verify` refuses one that is not the commit's, or that changed
    during the run.)*
    **M88, M89a and M89b DONE**, `just ci-verify 1faf792` green (29
    steps, 0 failed, 0 skipped). M88 (T88.0-T88.5) and M89a
    (T89.0-T89.7) shipped as planned; **M89b closed with K89b fired**:
    T89.9's resume leg and per-window RSS ship, and T89.10's shared GPU
    context shipped later (`5f025ad`) on the owner's decision to judge
    K89b by the GPU share (`docs/results-windows.md`, T89.10). The runs at `a796eb7`,
    `6cd1e0d` and `cad8edc` failed on a compiler SIGILL, two script
    defects (`cce0f65`) and a Toast drive race (`f3deb9a`).
    **M90a DONE** (T90.0-T90.5), `just ci-verify ac98b18` green (29
    steps, 0 failed, 0 skipped): context menus, the drawn menu bar (D2)
    and accelerators. **M90b DONE** (T90.6-T90.7), `just ci-verify
    58865bc` green (30 steps, 0 failed, 0 skipped): the Linux tray on
    `ksni` 0.3, after T90.7 stopped on K90c and the owner re-budgeted
    its size bound to 3,300,000 B (`e446ea2`); the drive passed on the
    desktop's watcher too (`docs/results-desktop-integration.md`,
    Summary). **M80-M90 is complete.** Closing it found `just ci`
    taking 2.5 h, nearly all of it a 40 ms Nagle stall per agent
    request; it is 1,978 s now (`docs/results-ci-time.md`), and every
    step is bounded (`CI_STEP_TIMEOUT`) after a 21 h GPU-test hang.
  Written 2026-09-28 from iced's board, then reviewed twice by eight
  lenses with adversarial verification (202, then 189 findings; 19,
  then 9 blocking), redrafted per milestone, and checked three times
  for cross-file consistency; every file keeps both review lists.
  Renumbered from M62–M72 because `m62-m64-plans` claimed those first.
  - **Order (index §5):** M80 text fit → M81 shaped paint →
    M82 paint vocabulary → M83 GPU extension → M84 images in motion →
    M85 layout and input → M86 transitions → M87 Markdown →
    M88 platform requests → M89 windows → M90 desktop integration.
    Most are split into a/b halves, each closing on its own
    `just ci-verify`.
  - **Owner decisions, binding (index header):** D1 no new crate, four
    moves; D2 a drawn menu bar on Linux, native `muda` deferred;
    D3 `shader` gated at every use site (`cfg(fulgurite_shader)` outside
    the core); D4 `Style` and `NodeState` grow as needed, each task printing the RAM per 100 nodes against 24 KB (84 / 88 B were M80–M90's planned end points, not a ceiling; the owner's reading, 2026-11-24); D5 the firmware
    ceiling is **80 KB** (raised from 64 KB; 19,998 B left on
    `firmware_interactive`; superseded 2026-11-18 by M92's D15: 46 KB on
    the `size` profile, `docs/results-embedded.md`); D6 `text_spaced` and `fills` are accepted
    firmware growth; D7 `xclip` is installed on the reference machine.
  - **Per-task firmware cost** is `just firmware-delta <parent>`
    (K4: 550 B per task on `firmware_interactive`, on the
    `size` profile since M92's D15; it was 1,000 B on `release`).
  - **Not planned, with reasons (index §1.3):** font hinting,
    time-travel debugging, the Comet debugger, arbitrary z-order, a
    separate test emulator, iced's own renderers and dependencies.


- ~~**M56 — `docs/plan-showcase-design.md`**~~ — **DONE 2026-09-25**
  on branch `m56-showcase-design`, all six tasks. It built what was
  asked, and building it found **three framework defects no test had
  seen**, each fixed with its own gate:
  - a `Fixed` container laid its content out across its *offer* (two
    halves of 250 px inside a 100 px box);
  - a scrolled `Repeat` asked the wrong row for its handler (10 of 11
    rows);
  - `ui.lastDamage` counted nodes that draw nothing (7.47x on a 1.00x
    frame).
  All three were latent until a layout changed what containers were
  offered. **Two tests had been passing on the chrome**: a "draws only
  text" check credited RichText and PullToRefresh with the header's
  hairline. The contrast gate's first run found three AA failures that
  looked fine by eye, and the visual review found four demos illegible
  in dark mode **before** M56 too. One attribution was corrected before
  it left the machine: a sidebar click was being eaten by an open
  popup's dismissal, not by the `Repeat` defect found while chasing it.
  (T56.0–T56.5), queued
  2026-09-24. The showcase gets a component-gallery layout:
  a grouped sidebar replaces the dropdown picker, the demo sits on a
  canvas card, the readout becomes a status chip, and the chrome follows
  4/8 px spacing and a 12/14/16/24 type scale. **The explanatory note
  under each widget is removed**, and any claim a note held that no
  rustdoc does is moved there first. The one-line blurb stays. A
  contrast gate covers both palettes. The drive scripts follow the new
  chrome and must stay green under both strategies.

- ~~**M57 — `docs/plan-widget-fixes.md`**~~ — **DONE 2026-09-27** on
  branch `m56-showcase-design`: every A, B, C and D item. It fixed what
  `docs/widget-audit.md` found across the showcase's 52 widgets (12
  broken, 35 with flaws), **framework defects in the framework, never
  worked around in the example**. The audit's two tables now carry *fixed
  in* and *checked by* columns computed by `scripts/audit_fixed_in.py`
  from the log and the drives, not written from memory.

  **Phase D is the part worth carrying forward**, seven standing gates:
  every drive action declares whether its consequence shows in pixels
  (D1, `ui.regionHash`); a direct `on_event` test goes through the pass
  or says why (D2, in `just static`); a keyboard-only pass reaches every
  focusable demo by Tab (D3); contrast across every demo in both
  palettes (D4); the live window with the agent is byte-identical to a
  headless render without it (D5); a third pass at scale 2 compares every
  damaged frame with a full repaint (D6); and every leaf speaks or is
  hidden (D7). **D1 found a vacuous drive action on its first run** --
  the Switch's track check passed on a hover shade -- and D7 found layout
  leaves publishing themselves as nameless controls.

  The plan's "What building it found" section records where it was wrong
  (B15's end caret was already right live; B9's "500 px" never existed;
  B26's gate found four hand-written wrappers laying out across their
  offer, M56's derive defect again) and five drive actions that asserted
  the defect they were meant to catch. Not built, with reasons: `Radio<T>`,
  `Slider::on_change`, a rounded clip. Three defects reported from the
  showcase after closing are fixed and recorded in the plan ("Reported
  after closing"): a filtered combobox choosing by unfiltered position,
  a search field clipping its text, and a DataGrid that read as a list
  -- now a sheet the keyboard reaches, which also closes D3's finding.


- ~~**Merge of `m56-showcase-design` into `main`**~~ — **2026-09-28.** Two
  programs had run in parallel from `1717808`: M38's review and M39–M55
  on `main`, M56 and M57 on the branch. 45 files conflicted, and **both
  sides had fixed several of the same defects independently**: physical
  damage (M40/T40.1 and M57/A2), the ring-indexed repeater handler
  (M44/T44.7 and M56), arena rows against the main table's dirty set
  (M41/T41.3 and M57/A5), pixel snapping (M40/T40.3 and M57/A15), the
  press latch (M44/T44.2 and M57/A9), toggles showing their flag
  (M48/T48.4 and M57/C2), a stuck timer on an idle window (M47/T47.1 and
  M57/B40), and keyboards for the choosers, pickers, tree and grid
  (M44/T44.10 and M57/B20–B23, B50, B51). **Where one side's mechanism
  came from a dedicated repair program with its own oracle, it was kept
  and the other side's tests were made to pass against it**; where the
  branch's was the one asked for (the sheet, the combobox's reopening),
  it was kept and `main`'s tests were ported to it with their claims
  intact. The merge commit's body lists every decision. Two of `main`'s
  findings closed at the merge: its dark-palette catalogue test (T54.5)
  reads 0 of 1672 runs under 3:1 now that M57/A8's roles exist, and its
  W1003 fixture depended on the layout bug M56 fixed, so it was rebuilt.
  **`just ci` on the merge commit then failed 15 of 28 steps, and five
  of the causes were defects neither side had alone** — each side's fix
  correct, the pair wrong: the journal's part-signing branch (M48/T48.4)
  skipped the `paints` flag M56 added, so a chosen date damaged nothing;
  the shadow oracle still copied the focus-ring zeroing M57/A6 had
  removed, and reported every pressed control as diverged; a toast's
  countdown (M57/B34) is motion that changes no pixel, and frames that
  present nothing (M53/T53.4) cost nothing, so the window spun at 2,000
  frames a second until an unpresented animating frame waited a display
  interval; the tree's keyboard (M44) walked from the row the *pointer*
  lit, which M57/D1's pre-hover exposed; and `W1007` ignored the
  `content_absent` its leaf checks honoured. The rest was `main`'s
  scripts addressing the old chrome and the branch's drives meeting
  `main`'s damage check for the first time.
  **M61 landed on `main` while that ran**, and merged without a textual
  conflict and three semantic ones: `.lss` could not spell M57/A8's seven
  new palette roles or M57/A16's `disabled` (both refused by
  `scripts/check_lss_setters.sh`), and the showcase's `.lss` mirror named
  `#hr` and `.pair-label`, which M56's redesign removed — so it was
  regenerated from the merged `stylesheet()`, 111 rules held equal by
  value.
- **M62 — `docs/plan-lss-selectors.md`** (T62.0–T62.7): `.lss` catches
  up, part 1. **DONE 2026-11-23: `just ci-verify --allow-skip
  37d8f21a` green** (38 steps, 0 failed, 3 skipped). Compound selectors,
  `>` and descendant steps (a chain crosses a row template into its
  arena's owner), `:hovered` with CSS's meaning (the hit node and its
  ancestors), `:pressed`/`:focused`/`:focus-visible`, and the widget
  states `:checked`/`:unchecked`/`:expanded`/`:collapsed`; `:selected`,
  `:mixed` and per-row states wait for M64. K62.1 holds, K62.2 ×1.84
  (bound 2), K62.3 ×1.31–1.38 (bound 1.5). The cascade firmware sits
  98 B under its bound. M63 is next.
  - **Part A** is syntax over capabilities that already exist: padding
    longhands, colour functions evaluated at compile time, `@theme` onto
    `Palette` (plus a high-contrast palette), and did-you-mean with
    Lumen's alias table.
  - **Part B** extends the cascade: compound selectors, combinators, and
    `:state` for the states the framework already tracks.
  - Kill rules: simple sheets must not slow down, descendant combinators
    ≤ 2× simple, and a `:hovered` rule ≤ 1.5× today's paint-time
    `hover-dim`.
  - **Re-checked 2026-10-12 (plan §6), and merged to main then.**
    Most of T62.4 already exists, from M61. Lumen's alias table would
    refuse `box-shadow` if copied as-is. K62.3 must account for M86's
    hover blending.
- **M63 — `docs/plan-style-capabilities.md`** (T63.0–T63.7), after M62:
  new framework capabilities with `.lss` properties. **DONE 2026-11-26:
  `just ci-verify --allow-skip 2bd17701` green** (38 steps, 0 failed, 3
  skipped). Size limits and `aspect-ratio` (T63.1), margin (T63.2,
  opt-in feature `margin`), a shadow's offset and colour (T63.6),
  `text-align` (T63.3) and opacity (T63.4, opt-in feature `opacity`
  after K63.2 fired); alignment and opacity are stored only under
  `rich-style`, so firmware keeps neither, while the firmware stores the
  shadow's colour and offset, its size limits and its margin and applies
  none of them (corrected by M94/T94.23, R-h-embedded-5). No owner bound moved
  past its §8.6 value: `Style` 108 B on a host and 104 on the target,
  `NodeState` 96, `Patch` 168 and full. `docs/results-style-capabilities.md`
  owns every figure. Closing it found two test-count recipes and a
  shader-only size gate that no task's own runs reached. T63.5 is
  dropped to M64, which can now be planned.
  - Size limits and `aspect-ratio`, a non-negative margin, text
    alignment and ellipsis, opacity (colour-multiply, not a layer),
    gradient backgrounds, and a shadow with offset and colour.
  - Kill rules: `Style` may grow by at most 24 B per node, since every
    field costs every node's RAM on every target, and trees that do not
    use a feature must not pay for it.
  - **Re-checked 2026-10-12 (plan §7).** M80 built ellipsis and M82
    built gradient backgrounds, so T63.3 is `text-align` only and
    T63.5 is re-scoped or dropped at T63.0. `Style` is 84 B now, which
    is K63.1's baseline.
- **M64 — `docs/plan-lss-parity.md`** (T64.0–T64.16): the last of the
  four `.lss` steps, planned 2026-11-28 from M63 §6 re-checked against
  `38b68627`, plus T63.5's fill table, M62's deferred states and M63's
  open items. The owner answered all fourteen questions (§6) as
  recommended on 2026-11-28. **M64a (T64.0–T64.8) DONE 2026-12-01: `just
  ci-verify d74367f3` green** (38 steps, 0 failed, 0 skipped): `Patch`
  compacted to 140 B, nested rules, `calc()` and units, `@fills`,
  `!important`, `:readonly`/`:disabled`, `@media`, run-time classes; every
  firmware +0, `Style` and `NodeState` unchanged.
  `docs/results-lss-parity.md` owns the figures. K64.2 fired once (T64.6)
  and K2 once (T64.8), each held after one recovery. `Label` and `Button`
  carry 8 B more on a host for run-time classes. The first run, at
  `12602ed8`, failed three steps: two alloc-only rustdoc links, a plant
  RustSec's withdrawal of the gtk3 advisories had made blind, and a
  plant T64.8 moved the anchor of. **M64b (T64.9–T64.16) DONE 2026-12-01: `just
  ci-verify 3377d681` green** (38 steps, 0 failed, 0 skipped), which closes
  M64 and the four `.lss` milestones. T64.13 and T64.14 do not ship (K86b
  fired on instruction counts too, so M86's stop stands), and `acc30cc8`
  took `transitions` out of the shell. API breaks: `Painter::text_run`, wire
  v7. The first run, at `9d35289c`, failed four steps: the shadow oracle
  found the agent audit's probe re-laying leaves under the light palette, so
  a dark selection highlight turned light on any frame that skipped the leaf
  (`cd641182`); an alloc-only rustdoc link; and `examples/minimal` 2.07% over
  its headline, attributed per commit and re-recorded
  (`docs/results-embedded.md`). The second, at `5af8027a`, failed four on one
  clippy lint the fix had caused (`3377d681`). Open: live reload misses
  `@fills` and `@media` (fixed by M102/T102.4); run-time classes reach leaves only; K64.6 reads
  1.450× of 1.5×. The budgets M63 left are nearly nothing (§1.6), so nothing new
  reaches a firmware, `Patch` is compacted before any property takes a
  byte, and M64a (syntax and cascade inputs, no per-node storage) is
  split from M64b (layout, paint, motion).

- **M91 — `docs/results-review-26ff183.md`**: a review of the whole
  repository at `26ff183` (2026-10-12), done by 19 area reviewers, then
  adversarial verifiers, then a completeness critic. The review built
  nothing.
  - **Counts:** 116 distinct findings, none S0. S1: 3, S2: 47, S3: 58,
    S4: 8.
  - **The three S1s:**
    - an event consumed inside an open overlay skips `dispatch_at`, so a
      `TextInput` in a `Modal` is never focused and a `Slider` in one
      moves on hover;
    - a consumed `Hover` is never recorded, so `Boundaries` keeps a
      `MenuBar`'s stale popup;
    - Basic shaping leaves the caret on the old line after a trailing
      newline.
  - **Two S2s are panics in ordinary editing:** `TextArea::set_str`
    with a stale anchor, and a stale IME range.
  - **Not confirmed by injection.** One refutation in 125 is low, so a
    second pass gives every S2 three skeptics (§6).
  - **Fixes** land one finding per commit, each with a test shown red
    first, and the commit names the finding's id. §5 groups the rest
    into ten candidate milestones; none is queued yet.
  - **The second pass (§6) refuted nothing**: 0 of 150 votes. It raised
    R-core-data-1 (boot jobs carry no waker) and R-widgets-text-2 to S1.
  - **Fixed on branch `review-26ff183`, 2026-10-14 (§7):** all five S1s
    and the IME panic, six commits, `e999b32`..`33b8051`.
    - The first `set_str` test passed with the defect in place, because
      Ctrl+A anchors at 0.
    - R-core-data-1 reverses an M28 test that pinned the defect as
      intended.
  - **`just ci-verify` has not been run** for these commits, so the
    milestone is not closed.
  - **The plan for everything else is `docs/plan-review-fixes-26ff183.md`**
    (T91.0–T91.58, written 2026-10-14).
    - **Every finding is shown red before it is fixed.** One that cannot
      be shown is recorded as NOT REPRODUCED, never fixed on the reading.
    - The tasks are in twelve phases. Phase A goes first, because the
      others verify through its gates: fonts, buffer-age damage, and
      whether the oracle is blind with the agent attached.
    - The phases close in six groups, each on its own `just ci-verify`.
    - The work includes reviewing the unread GPU internals (T91.34) and
      a second round over the critic's unread list (T91.58).
    - The nine owner decisions (§4) were taken 2026-10-14, each as
      recommended.
    - The appendix maps all 117 ids to a task and a status.
    - **Revised 2026-10-14** after a five-lens review of the plan (49
      findings; 5 blocking). Three of the blocking findings were vacuous
      showing steps inside the plan itself:
      - T91.1 hid fonts through fontconfig, which nothing reads;
      - T91.3 used an injection the audit cannot mask;
      - T91.33's hoist could not reach zero allocations.
    - D2–D5 gained the mechanisms or limits they had left unstated, and
      D10 was added. The plan's §6 records all of it.
  - **Group 1 (Phases A and B) CLOSED: `just ci-verify 624eb5d` green**
    (31 steps, 0 failed, 0 skipped), landed on `main` 2026-10-14.
    - **Closing it found that M57/D6's scale-2 leg had never run at
      scale 2 in CI**, because winit ignores WINIT_X11_SCALE_FACTOR
      under Xephyr. That is R-scripts-gates-3 on Xephyr; the window's
      own `FULGURITE_SCALE` now forces it.
    - **Running at scale 2 for the first time, the leg found R-close-1:**
      every window opened at a scale other than 1 laid out at the
      program's logical size until something resized it. A window
      manager's resize had hidden it on the desktop.
    - R-close-2 (text past a short box) is decided as D11, clip, for
      group 2. R-agent-7 is a documented limit (D12).
  - **Group 2 (Phases C and D, and T91.81) CLOSED: `just ci-verify
    7aef4c8` green** (31 steps, 0 failed, 0 skipped), landed on `main`
    2026-10-15. 40 findings fixed in all, and R-close-3 (a hidden
    `Button` painted its label) was found and fixed on the way.
    - Two gates were found vacuous: R-macros-2's `style_reads`, and
      the `Dyn` routing test, which queried a selector the pass never
      produces.
    - The clip moved no golden. It changes 3 of 65 showcase renders by
      5-6 px of ink that lay outside its box.
  - **Group 3 (Phases E and F) CLOSED: `just ci-verify 48aed78` green**
    (31 steps, 0 failed, 0 skipped), landed on `main` 2026-10-15.
    - **K91d fired.** Half-up cost 34.18 µs against 29.55, so every
      snapped path rounds ties to even (T91.30). The cost the plan did
      not foresee: M57/A15's divider at 10.5 inks two rows again.
      Fixed 2026-11-12 for `Divider` alone, which now inks its own
      thickness at any position (`pixel_snap.rs`); a plain rect keeps
      the parity.
    - **The GPU review (T91.34) filed R-wgpu-1..16** for group 7. Among
      them, `gpu-parity` passes a one-row disagreement that the headless
      `parity.rs` catches.
    - **R-close-5** (Basic's multi-face path, 59.5x Latin at 100 KB) is
      profiled to fontdue's `Layout::finalize`. Its fix waits on a
      dependency decision.
  - **Group 4 (Phases G and H) CLOSED: `just ci-verify f08a4df` green**
    (31 steps, 0 failed, 0 skipped), landed on `main` 2026-10-15.
    Phase H's `.lss` work is on `main` before M62 starts, as the plan
    requires.
    - **The coordinator's check of Phase G found two more:**
      - **R-close-7:** the GPU leg of `present-rate` had never run on a
        GPU (its build line lacked `gpu`) and exited 0 on the fallback.
        Run for real under Xephyr, it read 106 presents per second, so
        D7's deadline now applies on every backend and
        `Backend::paced` is gone.
      - **R-close-8:** the panic screen published the application's
        accessibility tree.
    - **D10 now holds on loop wakes, not frames.** A live `.lss` poll is
      a wake that asks for a frame only when the file changed: 243
      wakes in 60 s, 0 frames.
    - **M62 should re-measure K2.** `include_lss!`'s tree checks now
      also read row templates, which leaves 30 ms of K2's 100 ms.
  - **Group 5 (Phases I, J and K) CLOSED: `just ci-verify 322245b`
    green** on its first run (31 steps, 0 failed, 0 skipped), landed on
    `main` 2026-10-15. 122 findings are fixed, and 18 are open: the
    sixteen R-wgpu findings, R-close-5 and R-close-6.
    - **Every static check now has a planted self-test**, and
      `check_static_plants.sh` holds that. `docs/README.md` indexes all
      129 docs, and `check_docs_index.sh` holds that.
    - **Two behaviour bugs were hiding behind stale docs:** the
      showcase's `--press` default pressed a Divider, and a stray
      `#[inline]` on `hide_subtree` cost every firmware 204-320 B.
    - **The static selftest tier takes about 63 s**, past
      plan-gate-hygiene §5's 30 s budget. It was already 53 s before
      Phase J.
  - **Group 7 (Phase M, the GPU review's findings) CLOSED: `just
    ci-verify 3bb8bc5` green** on its first run, landed on `main`
    2026-10-15.
    - All sixteen R-wgpu findings and R-close-6 are fixed, on the RTX
      4070 and under lavapipe.
    - `gpu-parity` now holds every window to a per-row and per-column
      baseline. The one-row injection its old 1% bound passed now fails
      all three legs.
    - The GPU's frosted blur was 0.86 of its documented sigma, and now
      matches the canvas. Glass parity now gates specular, Fresnel,
      inner shadow and saturation, where its old bound sat over a
      measured 0.
  - **Round 2 (T91.58) recorded 53 findings, none refuted** (14 S2, 30
    S3, 9 S4) as R-l-1..53. The S2s are group 6's T91.70-T91.73. The
    S3/S4s (T91.74) wait for a later milestone.
  - **M91 DONE 2026-10-15: `just ci-verify 976c407` green**, on `main`.
    All seven groups are closed.
    - **Fixed:** 153 findings, each shown red before its fix.
    - **Fixed but unshown:** 1, which needs a macOS face.
    - **A documented limit:** 1 (R-agent-7, D12).
    - **Measured:** 1. R-close-5 (Basic's multi-face path, about 60x
      Latin at 100 KB, profiled to fontdue's `Layout::finalize`) is
      accepted as measured by the owner, 2026-11-12.
    - **Round 2's 39 S3/S4 findings (T91.74) were fixed 2026-11-12**
      on the owner's word, one commit each: **`just ci-verify d06e7bec`
      green** (31 steps, 0 failed, 0 skipped). 192 fixed in all, and
      nothing is open.
      - Two earlier runs at that commit failed `idle-count` at 64 wakes
        against 63, taken beside a review's agents. Three standalone
        runs read 62. The leg counted involuntary context switches, so
        its bound moved with load. M92/T92.0 fixed it: a wake is a
        voluntary switch, and the scheduler's are printed, not judged.
    - **The lesson the closes kept teaching:** a phase's own runs missed
      what `just ci` refused nine times. The misses were a gate that
      never ran on Xephyr, a stale headline, a brittle plant, a private
      rustdoc link, an unlisted system-font test, a book include, dead
      code under one feature set, a role column, and two intermittent
      live legs. The phase brief grew a check for each.

- **`docs/results-review-d06e7bec.md`** (2026-11-13): a review of the
  whole repository **against the goals** (speed, resource efficiency,
  embedded, mobile and desktop reach, modularity through traits and
  feature flags). Fourteen area reviewers, a skeptic each, and a critic.
  It built nothing, and nothing in it is queued.
  - **Counts:** 146 findings stand, none S0 or S1. S2: 23, S3: 97,
    S4: 26. 30 more were set aside as refuted or already decided.
  - **Verdicts (§2):** speed, resources, embedded and both kinds of
    modularity are partly met; desktop is met on Linux/X11 only; mobile
    is not met.
  - **§3's themes are where a milestone should start.** The largest:
    the frame loop lives only in the std shell; fonts have no seam and
    are parsed more than once; nothing below std produces pixels;
    dependency features are not passed through.
  - No reviewer could run anything, so each finding names its showing
    and is not a defect until that goes red.

- **M92 — `docs/plan-goal-fixes-d06e7bec.md`** (T92.0–T92.101): the plan
  for that review, built around its root causes rather than its 146
  findings one by one. **DONE 2026-11-22: `just ci-verify --allow-skip
  c3c9e02e` green** (38 steps, 0 failed, 3 skipped: the GPU step and leg,
  the NVIDIA driver not loaded, and the allowed zero-test binaries). The review's 93 findings (14 blocking,
  `docs/results-plan-review-m92.md`) are each applied or applied in
  part, and the plan's §6 records what each one changed.
  - **Order:** measure and design first (Phase 0: the comparison, the
    shipping profile, platform probes, one design record for the
    seams, and five consumer builds measured as a baseline), then
    fonts, features a consumer can turn, one portable frame loop,
    embedded pixels, mobile, speed, the GPU, the consumer's API, and a
    last phase that measures the five consumers again. Thirteen close
    groups, none depending on a later one.
  - **Five rules beyond M91's protocol (§1):** a cost finding's arm is
    built before its fix; every optimisation has a kill rule, with a
    default where a task writes none; a reach finding is shown on its
    target or closes as `fixed-unshown`; a new seam ships with a second
    implementation; a break that later seams are written against lands
    before them.
  - **The three oversized tasks are split**, each into a design, a
    prototype with a kill rule and an adoption, and every dependent
    task says what it does if the kill fires.
  - **Five owner decisions were taken 2026-11-16 (§4):** crates may be
    added (D1); Android is tried on an emulator at T92.50 (D3); **API
    breaks are of no consequence, and are made even for a slight
    improvement** (D4); the comparison harness moves into the
    repository with LVGL as its embedded arm (D5); a bundled fallback
    face ships behind a feature that is off by default (D2).
  - **The other thirteen (D6 to D18) were taken 2026-11-17, each as
    recommended.** The ones that change what is built: the firmware
    gates judge on the size profile from group 1 on (D15), switched at
    `c5602505` with names read from a `release` build beside it; KMS leaves
    the default window back ends (D7); direction and translation are
    withdrawn as a claim and queued as their own milestone (D13); the
    web, publishing and a `Future` seam are out of scope (D6, D10,
    D11). The owner installs a thumb C toolchain and a headless Wayland
    compositor (D16, D17), which T92.3's probes check for.
  - **Its stop rule:** after group 3, three gates are read (font
    sharing and the fallback's heap; an X11-only build with no Wayland
    crate and a build with no softbuffer; a consumer's font reaching a
    `Program` window, and the driver adopted by at least one host). Any
    one missed, the plan is revised before group 4. The last task
    judges all seven goals from recorded figures.
  - **Group 0 (Phase 0) CLOSED: `just ci-verify --allow-skip 31aaee0c`
    green** (32 steps, 0 failed, 3 skipped). The NVIDIA driver was not
    loaded, so the GPU legs skipped; the run without `--allow-skip`
    owed for every group is `just ci-verify 364b4592` (2026-11-28).
    - The seams are designed in `docs/seams-decision.md`, before any is
      built.
    - The comparison is in the repository (`just compare`) and times
      `Host::pump_with`. Against the loop an application runs, the
      published ratios roughly halve (`docs/results-competitive.md` §8).
    - The shipping profiles exist (`just profile-sizes`), and D15's
      switch of the firmware gates to the size profile opens group 1.
    - The five consumers are measured as a baseline
      (`docs/results-consumers.md`, `just consumers`).
    - Its own tasks missed two things `just ci` refused, both visible
      only in a clean checkout: a log written into a directory that did
      not exist yet, and a launcher script missing from the live list.
  - **Groups 1, 2, 3, 4, 10 and 11 CLOSED: `just ci-verify --allow-skip
    a303c5f7` green** (37 steps, 0 failed, 3 skipped: the GPU step and
    leg, and the allowed zero-test binaries), 2026-11-21. The stop rule
    read after group 3 found no gate missed. The plan's appendix owns the
    status of every finding.
    - **Closing them found a defect older than M92:** under load, a
      journal read pipelined behind an agent's click answered from the
      frame before it, so the widget drive's legs failed about thirty
      actions on a busy machine (R-g-close-57, fixed at `50ff01f3`).
    - Two kills fired and were taken: no firmware runs on the frame
      driver (T92.30, +4,040 B against 550), and the text seam shipped
      on its third shape after two fired (T92.16; a quiet re-read is
      owed, R-g-close-29).
    - The automated security review found two endpoint leaks, both
      fixed: an agent-driven clipboard read (R-g-close-47) and a
      device-wide Android switch (R-g-close-56).
    - Open on an owner decision: R-g-close-55, an Android activity
      relaunch hangs the window, because winit drops the destroy event.
  - **Group 12 (Phase I) built and green: `just ci-verify --allow-skip
    c2f8a505`** (38 steps, 0 failed, 3 skipped), 2026-11-21. The five
    consumers, the desktop comparison and the LVGL arm are measured at
    the close (`docs/results-consumers.md`, `docs/results-competitive.md`
    §8 and §9), and results §2's seven verdicts are rewritten from those
    figures. T92.100's gate first stopped on two closing timings judged
    on a single worst value and a three-launch sample; on the owner's
    instruction they are judged by the median and p90 against ceilings
    re-measured beside their baseline commits (`c3c9e02e`), and both
    hold: re-measured, the baseline commits themselves failed the old
    ceilings, which described that day's machine. Of 220 findings, 159 are fixed, 22 measured,
    6 decided against, 2 not reproduced, 3 fixed but unshown, 10 split
    and 18 open, each with its reason in the plan's appendix.
  - **The GPU debt is paid: `just ci-verify 364b4592` green with nothing
    skipped** (38 steps, 0 failed, 0 skipped), 2026-11-28, the NVIDIA
    driver loaded. That is the run every M92 group, M93, M62 and M63
    owed. T92.82's GPU-time arms and the reference GPU's memory figures
    were taken first (`docs/results-gpu.md`); R-g-gpu-9, -10 and -13's
    fixes and the `MemoryUsage` default shipped on the owner's word. The
    first two no-skip runs found R-g-close-80 (NVIDIA's GL 3.3 context
    runs no GL device for this renderer: a known limit, the GL case
    runs on Mesa's EGL) and R-g-close-82 (a Vulkan instance created
    after one was destroyed crashed the process on NVIDIA's driver;
    instances are now created one thread at a time).
    - **The pre-commit gates no longer depend on an idle machine** (the
      owner's rule, 2026-11-21; `docs/results-load-independence.md`).
  - **Groups 5 to 9 CLOSED: `just ci-verify --allow-skip c7ea1573`
    green** (37 steps, 0 failed, 3 skipped), 2026-11-21. Mobile runs on
    an Android emulator (`just mobile-drive`), the frame path, renderer,
    window loop and text widgets did their work-proportional fixes, and
    the GPU survives device loss and takes the program's device and
    options. Every timing in groups 6 to 9 was taken loaded; the quiet
    re-reads are rows for T92.100. Only group 12 is left.
    - Two kills fired in group 6, two in group 7 and two in group 8,
      each with its number in the plan; nothing past a kill shipped.
    - The three CI runs before the green one found only stale tests:
      a fixture that read the tick as rounded squares, a plant that
      edited a manifest line T92.26 had changed, a process-wide counter
      raced by parallel tests, and a drive action whose two clicks
      cancelled out under load.
  - **D7 reversed by the owner, 2026-11-20:** the Adwaita decoration
    stack is back in the window crate's default, so a default window on
    GNOME's Wayland session has a frame. It also brings the tray's size
    gate (K90c) back under its bound with the bound unchanged
    (`docs/results-desktop-integration.md`, "K90c: the decorations
    return").

- **M93 — `docs/plan-m92-cleanup.md`** (T93.0–T93.3): the four
  defects M92 left open that a user can meet, R-g-close-74 (a deferred
  present nothing wakes), -72 (a lost quit reply), -70 (a refused CPU
  adapter's memory) and -53 (heap exhaustion on the `alloc` tier).
  **DONE 2026-11-23: `just ci-verify --allow-skip 194263d4` green** (38
  steps, 0 failed, 3 skipped). -74 was a counter that missed the frames
  an agent request presents; -72 was already fixed in M92; -70's GL half
  is fixed (136.5 to 76.4 MB idle) and its Vulkan half measured; -53
  ships a consumer cap with an exact heap bound. M62 is next.

- **M94 — `docs/plan-review-fixes-282f4ac4.md`** (T94.0–T94.24): the
  fixes for **`docs/results-review-282f4ac4.md`**, a multi-agent review of
  the whole repository after M64 (2026-12-01; ten area reviewers who could
  build and probe, a skeptic each, a critic). **45 findings, none refuted:
  1 S1, 13 S2, 24 S3, 7 S4**, 36 shown by a probe outside the tree.
  - **The S1:** an application's cancel silences every running
    subscription for good, while `subscriptions_running()` still counts it.
  - **Three panics in ordinary text editing** (a caret move during IME
    composition; keys queued in one frame in a `TextArea`), and input
    routing defects: a paste presses Enter and never releases it, a space
    in a focused field fires `on_key`, shortcuts never match on non-Latin
    layouts.
  - **The commonest cause** is a contract fixed at the site it was found
    and not at its siblings (four focus paths, two of which skip
    `tell_focus`), so the plan's protocol makes each fix list its siblings.
  - **Groups:** M94a correctness (T94.0–T94.11) first; M94b gates that list
    what they claim (T94.12–T94.18) beside it; M94c widget S3s, docs and
    statuses (T94.19–T94.23); M94d a second review round over what nobody
    read (T94.24). Each closes on its own `just ci-verify`.
  - **Owner decisions D1–D5 taken 2026-12-02, each as recommended**: a
    cancel ends jobs only; shortcuts fall back to the physical key under a
    modifier; the RAM budget includes widget structs; the book withdraws
    "too deep does not compile"; Wayland pacing is re-statused open.
  - `python3 scripts/check_review_ledger.py m94` holds its ledger in `just
    static`. **M94a DONE 2026-12-02: `just ci-verify aa1634ff` green** (38
    steps, 0 failed, 0 skipped) on its first run: 18 findings fixed (the S1
    and every S2 but `R-h-widgets-1`, which is M94b's), R-h-frame-2 not
    reproduced, and R-h-close-1 found and fixed on the way. D6 (an
    application-held sender survives a cancel) is built on the recommended
    answer in its own commit, `d4acbae3`, for the owner to confirm. API
    breaks: `TextInput::placeholder` behind a setter, the window crate's
    `keyboard`/`deliver_key` take the physical key.
    **M94b DONE 2026-12-02: `just ci-verify 983dfee1` green** (38 steps, 0
    failed, 0 skipped) on its first run. `style_reads` and the audit's sweep
    now hold every widget kind (33 and 39 of 81 before), which found 25 more
    defects (R-h-close-2..26, fixed); skips are recorded from a skip file;
    name-filtered gate lines and stale zero-test allowances fail; and
    `agent_transport` had never run under nextest since 2026-10-09
    (R-h-close-28) and passes now.
    **M94c DONE 2026-12-02: `just ci-verify c5768bcc` green** (38 steps, 0
    failed, 0 skipped): the widget S3s, the agent and reload edges, platform
    statuses (M92's R-g-desk-6 is `split` now: its Wayland, minimised and
    Windows half is open), `assert_stack_budget!` with the book's "too deep
    does not compile" withdrawn, and R-h-close-29..34 found on the way. The
    first run, at `a16b624a`, failed the paint-only firmware's headline
    (1.15% off); one M94 commit moved it, `994cfc8e`, +48 B, re-recorded
    with the attribution. R-h-embedded-1 is `measured` on an owner
    decision; D7 (the panic screen's R on any layout, `b39d04b3`) is built
    on the recommended answer.
    **M94d DONE 2026-12-02: `just ci-verify 1a873d9f` green** (38 steps, 0
    failed, 0 skipped), **which closes M94.** Its second review round over
    the unread code filed R-h-close-35..58 (damage under clips and
    fractional edges, a dropped `Host` leaking subscriptions, an enum bind
    marking the old variant, two hot windows clobbering each other's
    copies, the ABI stamp hashing by name); every one is fixed but
    R-h-close-35, `measured` (its fix costs +0.33% of a `grid` frame; the
    owner decides). The run at `06883efb` failed two stale pins. Ledger: 99
    fixed, 2 measured, 1 not reproduced, 1 open (R-h-platform-2, no Mac).
    Owner questions decided 2026-12-02, all as recommended (M95 builds R-h-close-35 and R-h-embedded-1).

- **M95 — `docs/plan-review-fixes-7536906f.md`** (T95.0–T95.27): the
  fixes for **`docs/results-review-7536906f.md`** ("R4"), the fourth
  whole-repository review, run at M94's close (2026-12-02; ten reviewers
  who could probe, a skeptic each, a critic). **50 findings: 1 S0, 6 S2, 33
  S3, 10 S4**, 41 shown by a probe. M94's fixes held but six siblings it
  reopens or narrows, one a regression from T94.22.
  - **The S0:** composing with an input method over a selection records a
    reversed range, and the next preedit panics (`TextInput`, `TextArea`).
  - **The largest cause again:** a fix carried to one mechanism or widget
    and not its twin (about 14 findings), so the plan makes a sibling sweep
    part of every task; and judges every instruction-count kill rule
    against a placement control, after M94d found an inert change moving
    unrelated arms by 140k instructions.
  - **Groups:** M95a user-facing defects (T95.0–T95.7); M95b revealing a
    node inside its scroller, with a kill rule (T95.8–T95.11); M95c gates,
    the agent's locator and doc drift (T95.12–T95.20), beside M95a; M95d
    costs and GPU precision, each with a kill rule (T95.21–T95.27).
  - **Base: `7536906f`**, the review's commit: K2
    (`scripts/check_default_crates.sh`) compares with it while `main`
    contains the commit under test (Q4, T95.12). A milestone's queue entry
    names its base this way; with none the check refuses.
  - **Q1–Q8 DECIDED 2026-12-02, all as recommended**, with M94's pending
    ones (D6 and D7 kept; R-h-close-35 ships as T95.28; R-h-embedded-1 is
    judged on a 100-node tree, T95.29).
    `python3 scripts/check_review_ledger.py m95` holds its ledger. **T95.0
    (the S0) landed alone on `just ci-verify deadec0e` green**, per Q1.
    **M95a DONE 2026-12-02: `just ci-verify 0307f2d0` green** (38 steps, 0
    failed, 0 skipped) on its first run: 20 findings fixed (R-i-close-1..6
    found on the way), and M94's R-h-close-35 (the clip-context fix, +0.32%
    of a `grid` frame against a placement control) and R-h-embedded-1 (a
    100-node tree, 23,992 B of 24,576) closed. API breaks: `failure_frame`
    takes a scale; `TextBuffer::room()` is required.
    **M95 DONE 2026-12-03: `just ci-verify 7ad66dff` green** (38 steps, 0
    failed, 0 skipped), one record for M95b, M95c and M95d. Ledger: 67
    fixed, 1 not reproduced (R-i-platform-3: X11 reports no theme). M95c
    made the gates honest (K2's base from this entry's marker, the knobs
    that narrow `just ci` cleared, no wall-clock gate left, per-crate
    zero-test counts, a partial-path stack model fitted at depths 3-6).
    M95b and M95d shipped a reveal request and a resize that asks for a
    frame over their kill rules, on the owner's word (Q11, Q12), and the
    GPU now evaluates every shape at the pixel centre (T95.21). The run at
    `9e6dc3c7` failed two siblings T95.21 and T95.23 missed.

- **M96 — `docs/plan-review-fixes-c2108d4e.md`** (T96.0–T96.18): the
  fixes for **`docs/results-review-c2108d4e.md`** ("R5"), the fifth
  whole-repository review, run at M95's close (2026-12-03; ten reviewers
  who could probe, a skeptic each, a critic). **37 findings: no S0 or S1,
  10 S2, 17 S3, 10 S4**, 25 shown by a probe. One is a regression from
  T95.10's re-hover; about 15 are siblings an M94 or M95 fix missed.
  - **The lesson it adds:** M95's sibling sweep was a hand-written list per
    task and stopped short every time; M94b's catalogue-wide `style_reads`
    found 25 defects at once. So M96's protocol makes a sibling sweep an
    assertion that enumerates its family mechanically, shown red on a
    planted member.
  - **Groups:** M96b the top of the gate chain first (`ci-verify` passing a
    truncated `--allow-skip` run; `PYTHONOPTIMIZE` silencing 137 drive
    asserts); M96a user-facing defects closed by catalogue-wide gates
    (overlays, wrappers, boundary keys, `PointerCancel`); M96c resources
    and costs with kill rules; M96d text, agent, GPU and embedded truth.
  - **Base: `c2108d4e`**, the review's commit (K2's milestone base).
  - **Questions Q1–Q8 DECIDED 2026-12-04, all as recommended** (§4). `python3
    scripts/check_review_ledger.py m96` holds its ledger.
  - **M96b DONE 2026-12-04: `just ci-verify c2335015` green** (38 steps, 0
    failed, 0 skipped) on its first run, the first record held to T96.7's
    rules (the run's own skip acceptance, the full step set, the driver's
    blob). `ci.sh` clears eleven inherited tool variables, `gpu_skip.sh`
    tells a failed pipeline from no adapter (R-j-close-1: three legs read
    the words themselves), and the shadow oracle names all 23 `NodeState`
    fields (it compared 10).
  - **M96a DONE 2026-12-04: `just ci-verify bfbec108` green** (38 steps, 0
    failed, 0 skipped) on its first run. Every finding is closed by a gate
    that enumerates its family (`check_overlay_top.sh`,
    `check_dispatch_marks.sh`, `check_wrappers.sh`, `boundary_keys.rs`,
    `check_pointer_cancel.sh`); they filed R-j-close-2..4, 3 of Q4's 10.
  - **M96 DONE 2026-12-05: `just ci-verify 976f86a6` green** (38 steps, 0
    failed, 0 skipped), one record for M96c and M96d. Ledger: 47 of 47
    fixed (R-j-close-1..10). The run at `aa25a995` failed `test-crates`
    (T96.16's `a11y_follows_keys` unallowed when its crate is built alone,
    R-j-close-10) and `selftest-build` on a corrupt cached rlib in the
    selftest copy, not code. API breaks: `blit_to` returns `Result`,
    `NumberInput::set_decimals` (capped at 3), `NodeDesc::with_classes`
    refuses a fifth dynamic class, `Recording::replay` compares error
    codes. **Run CI with nothing else driving a display**: a review agent
    on `:73` broke the live step once.

- **`docs/results-review-a24949d4.md`** ("R6", 2026-12-05): the sixth
  whole-repository review, run at M96's close (ten reviewers who could
  probe, a skeptic each, a critic). **42 findings: no S0 or S1, 9 S2, 23
  S3, 10 S4**, 36 shown by a probe. No M96 fix reopened.
  - **The main cause:** M96's family gates enumerate spellings, not
    behaviour, so a new member written another way passes (six regex
    scans); and each input path (Pointer, Key, Text, Compose, Action,
    Paste) re-implements the same rules, so one path is always missed (an
    AT action behind a modal, typed text that never reveals its field).
  - The stack model under-predicts: 304 B a level on `size` against 272.
  - **M97 — `docs/plan-review-fixes-a24949d4.md`** (T97.0–T97.30), the
    plan for it. Groups: M97a an event-variant × rule matrix over the
    catalogue and the defects it closes (T97.0–T97.8); M97b behavioural
    gates in place of the spelling-bound scans, `just gpu`'s fonts and the
    stack model swept to depth 16 (T97.9–T97.16), beside M97a; M97c hostile
    implementations of the public seams, and parsers and derives that
    accept what they ignore (T97.17–T97.25); M97d costs, each with a kill
    rule (T97.26–T97.30).
  - **Base: `a24949d4`**, the review's commit (K2's milestone base).
  - **Questions Q1–Q14 DECIDED 2026-12-05, all as recommended** (§4).
    The plan's adversarial review (§6: 25 findings, 7 blocking, applied)
    added Q14 (R-k-critic-1's mechanism): (a), `insert` answers the frame
    to paint at, as `replace` does.
    `python3 scripts/check_review_ledger.py m97` holds its ledger.
  - **M97a DONE 2026-12-05: `just ci-verify 02ff0e2b` green** (38 steps, 0
    failed, 0 skipped). The matrix (`event_matrix.rs`, 17 variants by six
    rules plus key, own-box and reach columns) ends with an empty `KNOWN`
    list; every M97a finding is fixed, and it filed R-k-close-1..13 (13 of
    Q8's 15), among them five kinds a reader could not press (-11) and two
    counters raced by sibling tests under `cargo test` (-12). Ledger: 28
    fixed, 27 open (M97b–d). The run at `fdc8f049` failed `selftest-build`:
    T97.7's `ToastClose` writes `node_count` by hand, which the seam plant
    did not gate (R-k-close-13).
  - **M97b DONE 2026-12-05: `just ci-verify d8f6c0f7` green** (38 steps, 0
    failed, 0 skipped). The spelling-bound scans are behavioural or read
    statements now: dispatch entries are `#[must_use]`, the matrix sweeps
    cancels (218 cases) and the trap under a passive tooltip,
    `arena_owners.rs` finds every owner, `alloc_gate` has an arm per event
    variant, and churn gates hold the canvas's and GPU's retained stores
    flat. The stack model's slopes are 304 B a level to depth 16 (the
    partial path was modelled at 104). R-k-gates-4 is not reproduced (`just
    gpu` already fails without fonts). Filed R-k-close-14..16; the run at
    `bc89a2ae` failed one `agent_transport` window that never answered,
    unattributed, and the test now prints why a child did not. Ledger: 40
    fixed, 1 not reproduced, 17 open (M97c, M97d).
  - **M97c DONE 2026-12-05: `just ci-verify 189f7a25` green** (38 steps, 0
    failed, 0 skipped). A hostile `TextPaint` and `ImageSource` hold the
    canvas and GPU to parity (an empty glyph bitmap drew no ink on the GPU
    and reset its atlas every frame); `blit_to` refuses a target it cannot
    write; `ImageStore::insert` answers the frame to paint at (Q14 (a)); a
    restored widget enum keeps its booted variant (Q2 (b)); every derive
    attribute refuses an unknown key, a duplicate and an empty list
    (`check_derive_attr_cases.py`); `.lss` refuses a bare `#`, an unclosed
    comment and numbers the core would clamp. API breaks: `BlitError`'s
    three variants, `insert` -> `Option<u32>`, `TestApp::press` fails on an
    unhandled key. Filed R-k-close-17, -18. The first run failed on CI's
    own display (its Xephyr had leaked 42,652 render-device handles over
    two days), not on code: **restart `:73` between long series of runs.**
  - **M97 DONE 2026-12-06: `just ci-verify 4259113b` green** (38 steps, 0
    failed, 0 skipped), M97d's close. All five costs shipped on their kill
    rules (`docs/results-costs-m97d.md`): descendant matching stops when
    nothing farther can match, a `TextArea` tints only its painted lines,
    the panic screen keeps its location and hint and cuts the message, the
    GPU's placed-run cache walks once per eviction, and the kept-run store
    decays after one large frame (Q7). T97.26's verdict is judged against
    placement controls; against the base binary alone `showcase-shaped`
    reads +2.3%, which is the owner's to rule on. Ledger: 61 fixed, 1 not
    reproduced, 0 open; R-k-close-1..20 filed in all. The run at
    `d2225522` failed `test-crates` on R-j-close-10's shape again
    (R-k-close-20).

- **`docs/results-review-f0cbf519.md`** ("R7", 2026-12-06): the seventh
  whole-repository review, run at M97's close (ten reviewers who could
  probe, each on its own Xephyr, a skeptic each, a critic). **43 findings:
  no S0 or S1, 6 S2, 28 S3, 9 S4**, 38 shown by a probe. No M97 fix
  reopened as written.
  - **The main cause:** every structural scan M97 kept passed a member
    spelled another way (qualified paths, wrapped headers, submodules,
    aliases, UFCS, `swap`, `VecDeque`), so widening a regex one spelling at
    a time does not converge; and the behavioural gates are fed by
    hand-written enumerations (the matrix's own 17-variant enum, not
    `fulgurite::Event`) or fixtures that cannot show the case.
  - **The S2s:** arrows, outside-press dismissal and context requests each
    route without the modal trap; a widget's `cursor_at` panic escapes
    M36's guard; U+2028, U+2029 and a lone CR reach single-line fields;
    the stack model was fitted on single-child nesting (`{Label, inner,
    Label}` grows about 360 B a level).
  - Owner questions Q1–Q5 are in its §6.
  - **M98 — `docs/plan-review-fixes-f0cbf519.md`** (T98.0–T98.36), the
    plan for it. Groups: M98a routing, guards, resets and line breaks
    (T98.0–T98.6: the matrix enumerating `Event` and `Action` from core,
    one modal trap for every routing path, M36's guard over every
    `Session` entry, resets that name every field, one line-break
    predicate), first; M98b gates that cannot be spelled around (T98.7–T98.24:
    one `syn` source index feeding the scans, behavioural columns given
    the cases their fixtures lacked, and the stack model by container
    shape), beside M98a; M98c costs, each with a kill rule
    (T98.25–T98.30, and T98.37 if Q4 is ruled otherwise); M98d the S4
    tail (T98.31–T98.36), with M98c and after T98.7.
  - **Base: `f0cbf519`**, the review's commit (K2's milestone base).
  - **Revised 2026-12-06 after three adversarial reviews of the plan** (§6:
    71 findings, 11 blocking, applied in place; one nit rejected in part).
  - **Questions Q1–Q13 DECIDED 2026-12-06, all as recommended** (§4): R7's
    Q1–Q5 and the plan's Q6–Q13, Q9 the cap on new `R-m-close` members, Q13 the reversal
    of the combobox filter's recorded ASCII-only fold.
    `python3 scripts/check_review_ledger.py m98` holds its ledger.
  - **M98a DONE 2026-12-06: `just ci-verify db37929e` green** (38 steps, 0
    failed, 0 skipped) on its first run. The matrix's rows are core's
    `EventKind`, `ActionKind` and `KeyKind` and the `Session` entries, each
    list compiler-held; every walk that starts inside an open modal ends at
    its root (`pass::modal_span`), a press closes only the overlays above
    the one it hit, and a context request stops at the dialog; all 47
    `Session` entries are guarded, caught or unreached, checked against a
    session whose hooks all panic; the panic reset keeps four named input
    fields and releases the rest; every measurer breaks at the seven
    characters `fulgurite::text::ends_line` names. API breaks:
    `Session::cursor` and `copy` take `&mut self`; `deliver`, `tell_focus`
    and `reveal` take the modal span. Filed R-m-close-1..3.
  - **M98b DONE 2026-12-07: `just ci-verify 2ccfb4de` green** (39 steps, 0
    failed, 0 skipped) on its first run. The structural scans read one
    parsed index (`tools/source-index`, `just scans`), so a member in
    another spelling is still found; renderer stores are found by declared
    type, every `Vec` among them, and the churn gates bound growth at 16 B
    a frame by least squares (M99's T99.21, built here); the cancel sweep
    presses again, the reader compares every state and scheme, a role that
    needs a name can be given one, a hit answers in its own node's frame,
    and a misplaced derive attribute or a raw-identifier field is refused
    or taken. The stack model prices each level by its shape and children
    (`Widget::STACK`), and R7's sibling-bearing level is refused at 4 KB.
    API breaks: `stack_bytes` and its per-level constants give way to
    `tree_stack_bytes`; a value set with a line break a field cannot lay
    out is filtered. Filed R-m-close-4, -5.
  - **M98 DONE 2026-12-07: `just ci-verify 7bbd0fbe` green** (39 steps, 0
    failed, 0 skipped) on its first run, one record for M98c and M98d.
    Ledger: 51 of 51 fixed (R-m-close-1..8, 8 of Q9's 15). M98c's costs
    shipped on their kill rules (`docs/results-costs-m98c.md`): a line's
    runs are placed in linear time, glass searches its window once per
    blur, the atlases give back a peak, and no catalogue step allocates.
    T98.30 (Q5) is not built: keeping a `TextArea`'s layout between
    keystrokes is what `font_heap.rs` refuses (M92's R-g-close-67), which
    is the owner's to rule on. M98d draws nothing for a non-finite command
    or clip on every raster, clamps a far edge (R-m-close-7), routes every
    window and shell diagnostic through the hook (a scan holds it), and
    folds case one way for every search. API breaks:
    `BackendTarget::diagnostic`; `FontStack::shared`, `fonts::lend_with`
    and `fonts::fonts_for` take the hook.

- **`docs/results-review-a78486f0.md`** ("R8", 2026-12-08): the targeted
  round M98's plan §3 triggers at M98a's close, over R7 §5's unread list
  and seams 1, 2 and 4 (six reviewers, a skeptic per group). **27
  findings, none refuted: no S0 or S1, 6 S2, 14 S3, 7 S4**, and
  R-i-platform-3 reopened (it was not reproduced only because X11 reports
  no theme). The core frame held: a `Boundaries`-against-`Everything`
  differential over the whole catalogue at four scales differs in 0 of
  712 steps. The largest theme is the agent journal reporting less than
  the window shows.
  - **M99 — `docs/plan-review-fixes-a78486f0.md`** (T99.0–T99.28), the
    plan for it. Groups: M99a what the agent and the platform report,
    checked against pixels and dispatch; M99b shaping beyond one script;
    M99c what a swap keeps; M99d gates, limits and the tail. Revised after
    two adversarial reviews (63 findings, 10 blocking, all applied, §6).
  - **Questions Q1–Q13 DECIDED 2026-12-08, all as recommended** (§4).
    `python3 scripts/check_review_ledger.py m99` holds its ledger.
  - **Base: `7bbd0fbe`**, M98's last close (Q11; K2's milestone base).
  - **M99d and M99a DONE 2026-12-08: `just ci-verify 2e1a250b` green** (39
    steps, 0 failed, 0 skipped) on its first run, one record for both. M99d:
    `check_static_plants` reads recipes from just's graph, the selftest
    runner refuses a plant whose EXPECT its green output matches, retired
    claims are read in every comment form, a GIF's frames and times are
    charged and summed honestly, and a wheel compares the offset in use.
    M99a: every pixel a step changes is inside the agent's damage
    (`damage_covers.rs`, 869 members red at the base), a container signs
    its own paint, damage is ink and the focus ring a change; `TestApp`'s
    agent sees every frame, scroll into view is the framework's reveal, a
    recording keeps every step; every action the platform tree advertises
    lands on its node (82 of 82), and a disabled node advertises none.
    T99.1 signs a container through an observe-only `Painter::elides_children`
    rather than Q13's required `Node` hook (0 B on every firmware), which
    the owner kept on 2026-12-09. Filed R-n-close-1..6. API breaks: `AgentHost::frame_to`
    (required), `TreeMut::of_root` and `Journal::record` take the ring,
    `pass::reveal` takes a rect, `scrollIntoView` answers `moved`, a
    recording's header carries the palette.
  - **M99 DONE 2026-12-09: `just ci-verify d2dba34f` green** (39 steps, 0
    failed, 0 skipped) on its first run, one record for M99b and M99c.
    Ledger: 34 of 34 fixed, R-i-platform-3 included (R-n-close-1..6, none
    from M99b or M99c). M99b: a grapheme cluster is shaped in one face and
    no caret stop falls inside one, a run is shaped as its own script, a
    wrapped bidi line reorders only its own levels, default-ignorables draw
    nothing, a CRLF breaks once; and Basic carets ride the unrounded pen
    with each glyph placed at it rounded (Q9 (i), the owner's re-ruling:
    every Basic golden re-blessed, kerning's residual recorded, 2.3 px).
    K99.9 and K99.14 fired and their written responses hold; K99.10,
    K99.11 and K99.13 hold (`docs/results-costs-m99b.md`). M99c: a refused
    swap starts nothing, a swap tells the new session what an open tells it
    (R-i-platform-3), the hot watcher follows what the build reads and
    builds nothing for a `.lss`, the ABI stamp says when it cannot hash its
    sources, and a refused shader is reported by name. API breaks:
    `Backend::set_shaders` returns `Vec<String>`; additions
    `FaceSource::face_for_cluster` (provided) and `FontStack::with_kerning`.

- **`docs/results-review-fc924cb5.md`** ("R9", 2026-12-09): the ninth
  whole-repository review, run at M99's close (ten reviewers who could
  probe, each on its own Xephyr, a skeptic each, a critic). **39 findings:
  no S0 or S1, 5 S2, 28 S3, 6 S4**, 32 shown by a probe. No M98 or M99 fix
  reopened as written.
  - **The main causes:** a fix reaching one member of its family and not
    the rest, still enumerated by hand (Tab is the one walk left outside
    T98.1's modal trap; the tray skips the disabled mask; `fill` presses
    Enter where paste does not); two computations of one quantity that
    disagree (a wrapped bidi `TextArea`'s caret 115 px from its glyphs;
    `RichText` wrapping at its offer, not its box; the canvas folding clips
    past nine scopes where the GPU does not); and the source index's scans
    still bound to spelling (UFCS, function pointers, byte literals,
    `cfg(not(test))`, tuple fields).
  - **The S2s:** Tab out of a modal under a window-anchored popup; the
    `TextArea` bidi caret; `RichText`/`Markdown` wrapping at the offer; an
    open list's keyboard row never published to a screen reader; a split's
    divider taking its pane's scrollbar.
  - Speed and mobile were not judged: no bench, comparison or Android run
    since M92's figures. M100 is planned from it.
  - **M100 — `docs/plan-review-fixes-fc924cb5.md`** (T100.0–T100.41), the
    plan for it. Groups: M100a routing, reach and placement (the five S2s,
    their family siblings and R-o-critic-1), first; M100b gates that
    converge (one spelling corpus every index scan is held to, landing
    floors in `damage_covers`, `Option` and `Either` stack series), beside
    M100a; M100c costs and resource bounds, each with a kill rule, and
    T98.30's option C (the owner's ruling of 2026-12-07); M100d text reach,
    `.lss` semantics, platform edges and docs. T100.41 measures speed,
    embedded and mobile again at M100's close, in recipes, not gates.
  - **Base: `fc924cb5`**, the review's commit (K2's milestone base).
  - **Revised 2026-12-09 after three adversarial reviews of the plan** (§6:
    48 findings, 13 blocking, applied in place; two in part, none
    rejected). The clip fix is split by path (the `Band`'s streaming paint
    cannot be exact in fixed memory), option C's check counts the heap's
    top and minor faults (mmap alone read a false zero), and the menu
    event carries its source.
  - **Questions Q1–Q10 DECIDED 2026-12-09, all as recommended** (§4).
    Q10 (a): option C keeps only the focused area's layout and gives it
    back on blur, since a kept layout for every area fails `font_heap.rs`'
    per-area bound. `python3 scripts/check_review_ledger.py m100` holds
    its ledger. The owner's go came 2026-12-09.
  - **M100a and M100b DONE 2026-12-11: `just ci-verify 219aaa0c` green**
    (39 steps, 0 failed, 0 skipped) on its first run, one record for both.
    M100a: Tab and every focus walk take the modal's scope
    (`FocusScope`), a wrapped bidi line paints at its paragraph's level,
    an open list publishes its keyboard row, a pane's scrollbar is the
    pane's (`Node::takes_press`), an insert leaves the caret on a grapheme
    boundary, a disabled menu entry reaches `on_menu` from no path, every
    text path breaks where `ends_line` does, and the list rasters restore a
    closed deep clip scope exactly (K100.10: the walk alone fired at 6.6x;
    the kept fold, its written response, holds), the streaming `Band`
    refusing nesting past nine at boot. M100b: the scans are held to one
    spelling corpus (`corpus.rs`, its `KNOWN` list empty), `damage_covers`
    asserts its event steps landed, `Option` and `Either` carry their own
    stack terms, `expect_visible` asserts reach, the contrast walk reads
    strokes and lines, and a live `.lss` sees a second write in one tick.
    Filed R-o-close-1..11. Ledger: 32 fixed, 18 open (M100c, M100d). API
    breaks: `pass::next_focusable_in` takes a `FocusScope`, `Event::Menu`
    carries `from`, `Option`/`Either`'s `STACK` change value.
  - **M100c and M100d DONE 2026-12-12: `just ci-verify b6c31042` green**
    (39 steps, 0 failed, 0 skipped), one record for both. M100c: a GPU
    blur's work is bounded by its capture, a glyph past the atlas limit
    and a long thin image are drawn in tiles, a short coverage slice draws
    what it has, every atlas is judged on whole-surface draws, a GIF's peak
    holds whatever its frame order, and a focused `TextArea` holds its
    layout's buffers and gives them back on blur (T98.30's option C: 0
    allocations a keystroke). K100.24 and K100.27 fired and their written
    responses hold; K100.22, .23, .25, .26 and .28 hold
    (`docs/results-costs-m100.md`). M100d: the input method's cursor
    reaches the widget, a no-break space does not break, `box-shadow`
    replaces the whole shadow, offer and box decide every axis alike, an
    AT action is input, the reload bar's header comes from its swap, and
    the docs say one thing. The run at `5edce8e2` failed two lists M100's
    own commits left stale (R-o-close-14). Filed R-o-close-12..14. Ledger:
    52 of 53 fixed at the close; R-o-close-12 (the GPU's texel quotient),
    ruled by the owner on 2026-12-12, is fixed since (`c58beb8f`: every
    raster multiplies by one `k = iw / w`, 17 px -> 0), 53 of 53, on its own
    `just ci-verify 338d1766` green (39 steps, 0 failed, 0 skipped). API breaks: `Composition::Preedit` carries the
    cursor, the reload bar's writes go through `hot::Refusals`.
  - **T100.41 DONE 2026-12-12 (`a6c45244`)**: the measurement round, after
    the close. Speed and mobile re-judged *partly met* (R9 §2's addendum).
    `Host::pump_with` +4.3% beside `6cbbc9eb` and holds the timing rule;
    input latency 0.182 ms, 2.6x under M92's close beside it; Android's
    first frame holds and `just mobile-drive` passes. **Open for the next
    round:** three stage rows of the frame arm over the rule (`+paint
    +observe` +19%, `+render (damage)` +18%, `+paint` +12% at 1,000 rows;
    spent at M63, M98, M99), and the default `.text` (+21,792 B) and the
    Android package (+60,778 B) over their ceilings, one growth at M62,
    M64 and M99 (`docs/results-competitive.md` §8, "T100.41";
    `docs/results-consumers.md`, "At M100's close"). The first `just
    compare` could not run: the vello arm had not built since M63
    (R-o-close-15, fixed; `just compare-smoke` builds it). Ledger 54 of 54.

- **M101 — `docs/plan-measured-regressions.md`** (T101.0–T101.12): the
  two items T100.41 left open, written 2026-12-13. **M101a**, sizes:
  attribute the default `.text` and Android package growth by symbol
  (`just size-diff`), trim what is duplicated, leaked or linked twice
  under K101.1, and hold both sizes to absolute ceilings in `just ci`
  (the desktop gate's ±2% ratchet re-anchored at each firing, and
  nothing read the package's size). **M101b**, the frame arm's stage
  rows: bisect M63, M98 and M99's steps to commits (`just
  stage-bisect`), then fix under K101.2-K101.4. No ceiling moves
  without the owner's ruling; T101.12 measures again after the close.
  - **Base: `2f242306`**, M100's last commit (K2's milestone base).
  - **Questions Q1–Q6 DECIDED 2026-12-13, all as recommended** (§4);
    the owner set `perf_event_paranoid` to 1, so the bisects count
    instructions on one pinned P-core.
  - **M101a and M101b DONE 2026-12-14: `just ci-verify 0ccb4b0a`
    green** (40 steps, 0 failed, 0 skipped), one record for both. The
    run at `71eb1fdb` failed nine steps on clippy alone (the packed
    tables' `| 0` rows and `unpacked` dead without `alloc`, fixed in
    `70934fbf`); two at `70934fbf` died on a full disk, not on code.
    **T101.12 done 2026-12-14** at `1b70adcf`: both sizes hold their
    ceilings; latency, first frame and `mobile-drive` hold beside
    `c2f8a505`; every frame-arm row at 1,000 and 3,000 rows holds
    beside `6cbbc9eb`, **pinned to P-core 2, which the owner ruled is how
    the frame arm is judged** (2026-12-14: unpinned sessions spread up to
    9 points). `+paint +observe` at 100 rows, an `agent`-only cost,
    reads +12.5 to +18.5%, and the owner ruled it covered by that
    row's agent-only ceiling (`docs/results-competitive.md` §8,
    "T101.12"). **M101 is complete.**
  - **M101a** (T101.0–T101.5). The size growth since M92 is about 66 KB of
    capability: the cascade's phases, shaping and graphemes, reveal and
    finiteness. Nothing leaked (`docs/results-measured-regressions.md`).
    The trims took back 1,680 B of `.text` and 11,720 B of `.rodata`; the
    packed tables save the package almost nothing, because deflate had
    already squeezed them. The ceilings are now 2,995,264 B and
    948,749 B (Q2 (a), the figure after the trims plus 2%), held by `just
    consumer-sizes` in `check-extra`, which never re-anchors.
  - **M101b** (T101.6–T101.11). Each stage step sits on one commit: M63's `+paint`
    on `d53afcc9` (a padding byte in `Cmd::Text` made the CPU unable to
    forward each run's rect, 3,149 blocked forwards a paint; T101.9 takes
    the rect apart, 5), M98's `+render (damage)` on `8d011bbd` (T101.8
    culls a command before refusing it). `+paint` now reads +2.9% and
    `+render (damage)` +6.4% beside `6cbbc9eb`. M99's `+paint +observe`
    (+11.9%) reaches only `agent` builds; **the owner moved its median
    ceiling to +15%** (2026-12-13, `docs/results-consumers.md`, "The
    timing rule"). No other ceiling moved.

- **M102 — `docs/plan-cleanup-m102.md`** (T102.0–T102.16): what
  earlier milestones left open and nobody queued, re-checked at its base
  `00e49034` (K2's milestone base) on 2026-12-14. M102a ledger truth and
  reach (R-g-close-78 no longer reproduces; R-g-close-13, the September
  loss M101 did not cover, is bisected; `--all-features` tests build; the
  audit walks a repeater's rows; `.lss` reload re-reads `@fills` and
  `@media`; the reload boundary's allocations); M102b costs under kill
  rules (the 66 MB glass scratch, the gesture steps on a device with no
  touch, the shadow seam); M102c gates and the S4 tail; M102d T49.12.
  **Q1–Q7 DECIDED 2026-12-15, all as recommended**; M102e adds GPUI
  to `just compare` on the owner's request.
  **M102 DONE 2026-12-16: `just ci-verify b0ce7b3a` green** (41
  steps, 0 failed, 0 skipped), after three runs that failed: one on a
  full disk, and every code failure a sibling an M102 change left that
  only `just ci` builds (§6 lists each, with its fix).
  - **T102.20** is the one worth carrying forward. T102.3's row audit
    handed rows out as `&dyn Node`, and that vtable stopped the row
    widget inlining into `List::paint` in every `observe` build. The
    audit now walks rows statically (`Node::stats_walk`), as M35's
    `observe_walk` does.
  - **`just compare` now has GPUI** (T102.17): 29.0× `Host::pump_with`
    at 3,000 rows, beside iced's 4.2×.
  - **`frame-beside 6cbbc9eb` holds every plain row.** `+paint +observe`
    read +26.1%, bisected to T102.3's per-row audit. The owner accepted
    the cost (2026-12-16), so the row is judged at plus 30% median and
    plus 35% p90.
  - **R-g-close-13** (the September loss) is `measured`: it is spread
    over M80 to M82's text and paint, 1 to 3 µs a commit.
  - **R-g-close-71** (a tap lost after HOME on the emulator's Vulkan
    GPU) was recorded as a known limit in winit/android-activity, then
    **overturned by the re-check before an upstream report**. Android
    drops a tap during the activity's opening transition and names the
    drop three ways; the drive knew one. `tap_until` retries all three:
    0 of 40 failed after the fix, against 15 of 40 before. The first
    attribution rested on `dumpsys input`'s recent queue, which lists
    what the dispatcher *received*, not where it went.
  - **Run every window-opening recipe with `DISPLAY=:73`**: the first
    close `just compare` took the shell's `:0`.

- **M103 — `docs/plan-ci-time-m103.md`** (T103.0–T103.13): `just ci`
  takes 86 to 126 minutes, 41 steps in series, and `selftest-build` grew
  from 119 s to 2,527 s as its plants went from 19 to 229. M103a measures
  first (each step's read set, compile against run, a replay of the last
  200 commits) under kill rules; M103b stops the selftest baselines
  repeating steps the run already passed and runs drives, plants and
  steps side by side; M103c reuses a step whose recorded read set and
  environment are unchanged, every way a key can go stale planted red
  first; M103d does the same per test binary if binaries reproduce.
  **Q1 DECIDED 2026-12-18: reuse is allowed except at a milestone
  close**, which cites `just ci-verify --close`, a run that reused
  nothing. Q2–Q5 decided 2026-12-18, as recommended. **Base: `35155e29`.**
  **M103a measured 2026-12-19 at `46f396a9`** (`docs/results-ci-time.md`,
  "M103a"): K103.0 holds; **K103.1 fires** (docs-only commits would re-run
  59.2%), every second of it the selftest tiers, which copy the whole tree.
  So M103c and M103d are not built as written; M103b goes ahead.
  **Q6 (the owner, 2026-12-20): the per-plant cache is added** (T103.14
  re-judges K103.1 on plant-level keys, then T103.11). **T103.3 done
  2026-12-20**: a baseline that is a step the run passed reuses its log
  (5 of 88 build-tier baselines, 384 s). **T103.4 built 2026-12-20**:
  `just live` runs in 4 lanes, each on its own nested Xephyr. `just ci`
  at `1193d141` read `selftest-build` 2,267 s (was 2,740) and `live` 585
  s (was 1,126); the whole run took 4,629 s (was 5,520). Its one failure,
  `device-lost`, was the lanes': no window manager in a nested Xephyr, so
  one window covered the pixels the drive read; it now raises that window
  (`docs/results-ci-time.md`, "M103b"). **Never edit `scripts/ci.sh`
  while `just ci` runs**: bash reads the live file. **T103.14 measured
  2026-12-20 at `33e30fde`: K103.1 holds on plant-level keys** (docs-only
  commits re-run 19.7% at either bound), so M103c is built
  (`docs/results-ci-time.md`, "T103.14"). **T103.7–T103.11 built
  2026-12-20** (`scripts/ci_cache.py`): `just ci` reuses a step or a
  selftest unit whose key matches a green record's, where the key is one
  digest of every compilable file, plus the docs it read and the
  environment. `--no-reuse` runs everything; a close cites
  `ci-verify --close`. **Measured 2026-12-20:** a docs-only commit after a
  green seed (`d7771c57`) ran in 1,101 s against 4,426 s, 33 of 41 steps
  and 498 of 528 selftest units reused (`docs/results-ci-time.md`,
  "M103c"); `live`, `selftest-live` and `adversary-plant` still re-run,
  because they copy the tree.

- **M104 — `docs/plan-issues-m104.md`** (T104.0–T104.8): the GitHub
  issues `docs/results-issues-2026-12-20.md` evaluated, fixed or built on
  the owner's ask (2026-12-21), **all but #2**, which stays deferred on
  `docs/plan-lss-parity.md` Q3. Defects first: an absent child taking a
  fill share and a gap (#6, #7, #10), a shrink `ScrollView` at zero height
  (#9), Escape closing a passive toast first (#5); then `Button`
  alignment (#1), toggle borders (#3), the scroller's 256-node cap under
  K104.5 (#4), container and row classes (#8), and `derive(App)`'s
  `clip_for`, `answered`, `failed` (#11), and a masked `TextInput`
  (#12, filed after the evaluation). **Base: `9b2a9190`.**
  **M104 DONE 2026-12-21: `just ci-verify --close c5890e17` green** (41
  steps, 0 failed, 0 skipped, nothing reused). Every issue but #2 is
  fixed or built, each commit cited in the results doc's "fixed in"
  column. The run at `ed6c42bd` failed two siblings T104.6 left that no
  task's own runs build: `mobile-clippy`'s `missing_const_for_thread_local`
  on Android only, and two arena-sweep plants quoting the `ArenaMut`
  literal T104.6 grew. `frame-beside 6cbbc9eb` holds all 12 judged rows;
  `just compare` reads `Host::pump_with` 66.8 µs at 3,000 rows, iced 4.3×.
  The owner's rulings the same day: a masked field publishes its
  bullets; K104.5's instruction count stands for the wall clock; and the
  agent's per-row audit reads the style row a row's classes pick, built
  after the close (`Node::arena_row_classes`). **#13, filed after the
  close, is T104.9**: an application's zoom, `Program::scale_factor`, a
  function of the state multiplied into the monitor's scale (the owner's
  rulings, 2026-12-21: the window keeps its size, 0.25–8). Issues
  #14–#17, filed after the close, are T104.10–T104.13: a run-time
  placeholder (`TextInput::set_placeholder_str`, `Labelled<W, T>`), the
  window's size reaching the state (`Program::on_resize`), an open popup
  in a `List` row the surface does not show, and fill inside shrink.
  Issues #18–#22, filed after that, are T104.14–T104.18 (2026-12-28): a
  one-line run measured at its pen (the owner reversed Q9 (c) for
  one-line runs), run-time spoken names, a popup fitted to its anchor's
  side, an application's long jobs, and popup groups. Issues #23 and #24
  are T104.19 and T104.20 (2026-12-29): Alt or Super with Left or Right
  reaches `on_key` from any focus (`Key::to_app`), and a mouse's side
  buttons and the browser keys post `Event::Navigate` to
  `Program::on_navigate`.

Unsequenced: ~~`docs/plan-harness.md`.~~ — **M12 DONE 2026-09-20.**
T12.3 and T12.4 landed 2026-09-04; T12.1 (a locator and expectation API,
`fulgurite_agent::harness::TestApp`) and T12.2 (golden images with a
diff artifact) on 2026-09-20. `docs/results-harness.md` owns the
numbers. The premise held — its substrate was already finished, so it
stayed cheap: what was missing was ergonomics and artifacts, and that is
all that was built. *(The golden gates ran in no recipe until M43/T43.9:
feature unification compiled them to zero tests. `dev-shape` now runs
them per package, `docs/plan-gate-hygiene.md`.)*

**A milestone is not done until `just ci-verify --close` passes for the
commit that closed it, and its queue entry cites that SHA**; `--close`
refuses a run that reused a step or unit from an earlier record
(M103/T103.9: `just ci` reuses unless told `--no-reuse`) (`docs/plan-m38-fixes.md`
§5; M43/T43.13).

**And `just compare` is run at every milestone close**, with its block
in `docs/results-competitive.md` §8 rewritten from it
(`docs/plan-measured-regressions.md` T101.11), **and `just frame-beside
<base>` beside it**, the frame arm against the commit §8 last judged,
pinned as the owner ruled (2026-12-14) and judged by the timing rule. A timing is not a gate, so
`ci-verify` does not enforce this. T100.41 found M63's +14% on `+paint`
six milestones after it landed, and a close that reads its own stage rows
finds it at that close.

Task ids (`T0.6`, `F1.3`, `T16.7`) go in commit subjects. Decision records live beside it in `docs/`; the
design spec is `docs/00-handoff-static-tree.md`, whose DECIDED/SUPERSEDED
markers must move with the code.

## Committing

commit with a clear explanation of what has been done for every task or subtask completed

## Tests must be shown to fail (binding — 2026-09-08)

**A test that has never failed has not been tested.** Before a new test
or gate is committed, break the thing it protects and watch it go red.
Then restore, and watch it go green again. Put what the injection did —
and by how much — in the commit body, because that number is the only
evidence the test works, and nobody can re-derive it from the passing
test later.

Three things the injection has to actually be:

1. **It must break the mechanism, not merely change a value.** Delete
   the guard, invert the condition, remove the clip, stop pushing the
   scope. "The output differs" is not the claim; "the assertion fires,
   by name" is.
2. **An injection that leaves the test green is a finding about the
   test.** Do not weaken the injection until it fails — find why the
   test could not see it, and fix the test. When this happened on the
   GPU damage gate, the test was checking a real property in a situation
   that could not exhibit it: a half-cleared boundary pixel under
   *opaque* content is overwritten by the next command, so the artefact
   never survived to be compared. Rewriting it to damage a region under
   *translucent* content made the same injection produce 23 differing
   pixels.
3. **A gate that refuses bad input must also accept good input.** Check
   both directions in the same session, or the next tightening turns it
   into a gate that refuses everything.

**Three failure shapes account for every vacuous test found on this
repository so far, and none of them looks wrong when you read it:**

- **The setup silently did not happen**, so both sides agree about a
  frame in which nothing occurred. A `Fixed(220)` card in a 300 px
  window put a button at x=256, outside its own parent, so every click
  in an oracle test hit the root and the handler never ran — the oracle
  passed, comparing two identical no-ops (M16/T16.7). An overlay hit
  test declared the popup *before* what it covered, so the ordinary walk
  found it and the overlay path was never exercised (M15/T15.0). Assert
  that the action landed — `handled`, a changed count, a hit on the node
  you meant — not only that the result matches.
- **The bound was computed from the wrong quantity**, so it cannot be
  exceeded. A damage check bounded height at `st[1].size.h` — which is
  the *list's* 2200 px total, not a row's 22 — making the limit 4400 px
  and the assertion unreachable (M16/T16.2). A parity bound of 6% sat
  over a measured 0.01% (M15/T15.12). Print the quantity next to the
  bound so a vacuous one is visible in the output.
- **The gate never runs**, and its silence reads as a pass. It was
  compiled out by feature unification, skipped with exit 0 (no display,
  no adapter, no font), or run against a process it did not launch, such
  as a leftover window on the port. M38 found this shape more often than
  either of the others (`docs/results-deep-review.md` §4). The answer is
  M43's and M42's: a skip exits 77 and fails unless allowed, a test
  binary that lists zero tests must say why, and every live leg checks
  the pid, strategy and features of the process it drove.

**No pre-commit test may depend on wall-clock time or an idle machine**
(the owner's rule, 2026-11-21). Count the work, or time it on the
thread's CPU clock with the arms interleaved; make a race an order the
test sets up; wait for the condition with a hang ceiling, never a fixed
sleep, and check that nothing but the mechanism can make that condition
true; a genuine time claim goes in a measurement recipe, not in `just
ci`. Show it under synthetic load (twice the core count of busy loops)
as well as quiet (`docs/results-load-independence.md`).

**And the injection itself can be wrong.** A `#[no_mangle] pub static`
added to prove the `.bss` gate fires was dropped by the linker, so the
test proved linker GC and nothing else (M15). An awk locale probe
written as `1.5 + 0 != 1.5` never fires, because awk lexes its own
source in the C locale whatever the environment says — only converting a
*string* tests what input parsing does (M16/T16.3). When an injection
passes, suspect it before you trust it.

Rationale: over M15 and M16, **six** tests and gates were found passing
while proving nothing:

| what | why it proved nothing |
|---|---|
| overlay hit test (T15.0) | popup declared before what it covered |
| GPU partial-redraw (T15.12) | passed with `snap_out` deleted |
| backend parity bound (T15.12) | 6% bound over a 0.01% measurement |
| `.bss` ceiling (M15) | 2 KB bound over a measured 0 |
| invalidation oracle (T16.7) | clicks never landed |
| damage height bound (T16.2) | limit 200× the quantity it bounded |
| banded byte-identity (T17.4) | 6 of 10 cases never split |
| the whole suite vs. `Repeat`'s box (M24/T24.2) | no test laid a repeater out inside a narrower parent |
| the whole suite vs. `Repeat`'s fill (M24/T24.2) | no test read a repeater's own background |
| `tests/overlay.rs` dismissal (M24/T24.2) | asserted the popup *stayed open*, never that anything inside it fired |
| every gate vs. a hidden subtree (M24/T24.3) | no tree had ever put an inactive enum variant near the end of the table |
| invalidation oracle vs. hover and press (M25/T25.0) | its session never hovered, so `Boundaries` painted a stale shade on every real frame and the oracle agreed with it |
| a repeater vs. the audit's probe (M27/T27.10) | the fixture pinned the list at `Fixed`, so no probe could change the height the clamp was computed from |
| a tree's "pressing a leaf does nothing" (M27/T27.11) | a leaf has no children, so folding its bit changes nothing anyone can see — neither the row count nor the damage nor the reported changes could move under an injection that let a leaf toggle |
| `a_grid_taller_than_its_box_can_scroll` (M27/T27.11) | its doc named the limits-versus-box distinction; it asserted content > viewport, which is true under both |
| `a_press_hits_the_visible_row_not_the_raw_index` (M27/T27.11) | it pressed the *second* visible row, which is the second raw row whether or not anything below it is collapsed |
| the first `Event::Hover` test (M27/T27.11) | it called `on_event` with a `Hover` in hand, so deleting the synthesis in `dispatch` left it green |
| every test vs. per-widget damage (M27/T27.3) | nothing had ever asked what one interaction costs in pixels, so a click reported the whole window at **1 200×** the widget's own box and 151 test binaries were green |
| every test vs. a container's own background (M27/T27.3) | the journal folded a container's signature from its *children's*, so every container looked busy whenever anything under it moved — **one defect hid the other**, and no test could have seen the second while the first stood |
| `shaping.rs`'s substitution test (M26/T26.17 #13) | it names substitution in its title and never triggers one: every system face has U+2212 and U+2014, so the fall-through it claims to cover is dead. Found by an injection that disabled substitution and left it green |
| M38's review and its re-triage (2026-09-23/24) | 79 rows: 74, plus a dated addendum of 5 -- see `docs/results-deep-review.md` §4, which owns the tally and names each one's injection |
| `clipboard_shortcut.rs::ctrl_x_on_a_selectable_copies_and_deletes_nothing` (M80/T80.4; repaired by M96/T96.6) | asserted the Cut's made-up Backspace was *not handled* by read-only text, which is the very condition that let it reach the program's key hook and a Ctrl+Backspace accelerator, and its program had neither to hear it |
| `style_reads`' hidden probe vs. `Selectable`'s tint (M91, R-macros-2; repaired by M96/T96.15) | it selects all before hiding each kind, but measures under the block stand-in, where a `Selectable` tinted nothing at all, so a hidden one inking its selection (R-j-close-6) could not show; it went red the moment the stand-in could tint (R-j-close-5) |

**Three were caught by injecting a fault; three by printing the measured
number beside the bound and seeing the gap.** Neither method is
optional, and reading the code caught none of them — reading is what
wrote them.

**The two added on 2026-09-19 were caught by the third method again, and
they are the strongest case for it yet.** `just widget-drive` asked, for
the first time, what a single interaction costs in pixels — and got the
whole window, on a framework with two milestones of invalidation work
behind it and 151 green test binaries. One of the two was *invisible
while the other stood*: a container's own paint was never signed, and
nothing could notice because the fold made every container report
anyway. **A defect that hides a second defect is the argument for
end-to-end assembly in one sentence** — reading finds neither, and a
unit test for the hidden one cannot be written by someone who does not
know it is there.

**The four added on 2026-09-14 were caught by a third method: using the
thing.** M24/T24.2 built a dropdown on machinery that had shipped in
M15 and been tested pass-by-pass ever since. Three of its four gaps were
visible in the first rendered frame — rows laid out three times too
wide, a panel with no background, a stage that stopped being centred —
and the fourth was a **release-build panic** that appeared the moment a
menu opened over an enum switch, with `just check` green and 134 test
binaries green.

The pattern is not that the tests were bad. Each one tested its pass
directly and correctly. What nothing did was **assemble them** — and an
end-to-end assembly is the only thing that can find a capability which
is present, correct in isolation, and unreachable. `just gpu-parity` and
`just agent-drive` exist because of this, and `just ci` runs every one
of them, with `just live`, against the commit in a clean worktree; a new
capability wants one before it is called done.

**The seventh was caught by a review agent reading the plan for a
*different* feature** (2026-09-10, M18's spec review). `tests/banded.rs`
said its five sizes were "large enough to cross the splitter's threshold
at every one of them"; six of its ten cases used one band, so the
cross-build checksum compared a single-band render with itself and would
have agreed however badly the splitter was broken. The comment was wrong
by a factor of two — `workers_for`'s 250 000 px is the per-*worker*
quantum and splitting needs two workers — which is the "bound computed
from the wrong quantity" shape again, in prose rather than in an
assertion. **A threshold named in a comment is not a threshold that was
checked.** `Canvas::bands_for` now exists so the test asserts its own
setup instead of describing it.

The same review found a *shipped* defect the same way: `Deferring`
overrode seven of `Painter`'s eleven methods and inherited the provided
bodies for the other four, so every `Line` and `Image` painted under an
overlay pass was dropped and every gradient flattened — four commands
in, two out. **A provided method is right for a leaf and wrong for a
wrapper, always**, because a wrapper can always forward and the default
acts on the wrapper instead. When a trait gains a method, every wrapper
of it is a call site the compiler will not show you.

## The book (`book/`, added 2026-09-10)

`book/` is an mdBook: the reader-facing narrative, in teaching order,
planned chapter by chapter in `docs/plan-book.md`. It is in this
repository and not beside it because the doc-currency rule below
requires prose to move in the **same commit** as the behaviour, and a
second repository has no such commit — `docs/book-decision.md` records
the reasoning, the two tooling traps, and the seven injections the gates
were verified with.

Three rules, all of them the existing ones applied to a new surface:

1. **It cites; it does not restate.** A figure in a chapter names the
   `docs/results-*.md` that owns it, in the same sentence. The book is
   the surface most tempted to repeat a number in friendlier prose, and
   that is how a corrected table and its uncorrected paragraph happen.
2. **Code that exists is included; code that only teaches is executed.**
   If the repository already contains the code, the chapter includes it
   by *named anchor* — never retypes it, because a copy drifts. If the
   code exists only to make a point, it lives in the chapter and must
   **run**: a ```rust block with an assertion in it. **```rust,ignore is
   forbidden** and gated: it compiles nothing while rendering exactly
   like a tested block, and it is what a writer reaches for when a
   fragment will not compile alone — where the honest answers are a
   finer anchor plus hidden setup lines, or prose. The first version of
   this rule said "included, never retyped" full stop; it was written
   for a four-chapter book sourced entirely from `examples/`, and no
   example demonstrates gestures, i18n or animation in teachable form.
   A renamed anchor expands to the empty string and `mdbook test` still
   exits 0, and an intra-book link to an unwritten chapter renders as a
   dead link — both silent, both why `scripts/check_book_includes.sh`
   runs in `just static`. Line-number includes are refused, not checked.
3. **A `SUMMARY.md` entry that points nowhere is an error**
   (`create-missing = false`). Unwritten chapters are draft entries.

`just book` builds it and compiles and runs every snippet against the
real rlibs; `just book-serve` reads it locally. Both need
`cargo binstall mdbook`, which is why only the pure-bash include check
gates every commit and the compile gates pre-push.

## Doc currency (binding — adapted from Lumen's D0.7 rule, 2026-08-30)

Any commit that changes public behavior or settles a design question must
update, **in the same commit**:
1. the affected section in `docs/00-handoff-static-tree.md` — the design
   spec for this project (flip an **OPEN** marker to **DECIDED** with a
   one-line pointer to the measurement or decision doc that settled it;
   mark deferrals);
2. any measurement or decision record in `docs/` the change invalidates;
3. **the doc comments on the code you changed.** Added 2026-09-02: of
   twenty drifted claims found by review, *thirteen were in rustdoc* —
   which this rule did not mention, and so did not catch. A comment
   describing machinery in another file is the fragile kind; every
   comment about its own file's behaviour survived M0 intact.

**A rule a commit establishes goes in a doc or a comment; the commit body
keeps the story.** Ten pieces of load-bearing rationale currently exist
only in `git log` — a medium with no index, no search and no update path.
The clearest case: one commit stated the correct mechanism for
`Style.visible` in its body, used it to overturn a design decision, and
left the wrong claim in `style.rs`, where it stayed until a review found
it.

**Numbers are stated once.** In the results doc; cited everywhere else. A
doc comment that must carry a figure carries the citation in the same
sentence. The alternative is what happened to `NodeDesc`'s size and to
the flash argument in `results-safe-prototype.md`: a table corrected and
the prose eight lines below it missed, in the same careful pass.

Decisions backed by measurement get their own `docs/results-*.md` or
`docs/*-decision.md` file, Lumen-style: the number, the threshold it was
judged against, and the verdict — so the gate can say no and the next
reader can see why it did.

Rationale (inherited from Lumen's 2026-07 audit): specs drift ~30% from
code when docs are updated in separate passes. Docs describe reality, not
intent.

Measured on this repo, 2026-09-02: **29 commits touched `crates/*/src`;
13 of them updated no docs — and the split was not random.** Every
`step*`, `agent` and `events` commit complied (16 of 16); every
milestone-sized `feat(T*)` commit did not (0 of 11). The rule holds when
docs and code are written in one sitting and collapses under a large
commit, after which the debt gets paid in a retro-pass — which is the
separate pass the rule exists to prevent. If a commit is big enough that
the docs feel like a second task, that is the signal to split the commit,
not to defer the docs.

The checks in `just static` (the recipe is the list; each has a
planted-violation self-test in `scripts/selftest/`, or is itself a
self-test of canned input, and `scripts/check_static_plants.sh` holds the
recipe to that — eight had no plant until M91/T91.53) mechanise the part a
human reliably misses:
a backticked identifier in a comment must exist in the code, a declared
derive attribute must have a user, a cited `docs/*.md` or bench binary
must exist, every `{{#include}}` in the book must name a live file and a
live anchor, the attribute table must say the same thing in the rustdoc
and in the book, no crate but the reload FFI crate may contain
`unsafe` (`#![forbid(unsafe_code)]` since M43/T43.1), every widget must
implement `observe` or be listed with the reason it has nothing to say
(since M57/A17), and a widget test that hands `on_event` a press or a key
and never pumps must say why (`// on_event only:`, since M57/D2 — that
shape hid A4, A7, A13 and the first `Hover` test). They run before
any compile. **The structural scans do not** (since M98/T98.7): a scan
that holds a family of sites (every `impl Node`, every `arena_mut`, every
dispatch call, every `Patch` setter, every `caret::spans` caller, every
function handed a pointer release, every reader of an overlay sink, every
take of a kept buffer, every store a renderer keeps, every `Node` hook
the hostile session test must override, every line-break literal in the
widgets) reads
one parsed index of the source,
`tools/source-index`, from that crate's tests, which `just scans` runs and
`just check` and `just ci` include; their plants are the `build` tier's,
`check_static_plants.sh` holds `scans:` (and both recipes' dependencies)
to them as it does `static:`, and each scan's header says what the index
cannot see. **Since M100/T100.11 a scan's logic is the index crate's
(`src/scans/`), and `tests/corpus.rs` holds every scan to one spelling
corpus** (`tests/fixtures/spellings/corpus/`: a call, a take, a literal, a
code region and a field declaration, each in every spelling R7 and R9
found, instantiated with the scan's own targets): each spelling is
classified to its exact site count or named in the scan's header as
`// cannot-see: <role>.<spelling>`. **A new spelling is added to the
corpus, never to one scan.** The first three read `book/src/*.md` as well as `docs/*.md`,
from 2026-09-10.
