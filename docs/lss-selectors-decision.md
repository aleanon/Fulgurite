# Decision: M62 Part B — compound selectors, combinators, `:state`

*2026-11-23. The design record `docs/plan-lss-selectors.md` §7.4 asks
for before T62.5, T62.6 and T62.7 are built. Written from the code at
`2839cacd`. It changes no crate code. Its numbers come from throwaway
probes built in a scratch copy of that commit (§0), and each task below
says which of them its build must take again under the plan's own rules.
T62.0 (`235c84bd`, `9289dfbc`) and T62.4 (`47939c6b`) landed while it
was being written. Their baselines agree with the probe's HEAD row (§0),
and §3.4 and §6 cite T62.0's K62.3 proxy and K2 margin.*

**Names.** A name that does not exist in the code yet appears only
inside a fenced `text` block or in plain words, never in backticks
(`scripts/check_doc_identifiers.sh`). The building task picks the final
names.

**Paths are shortened.** `core/` is `crates/fulgurite/src/`, `macros/`
is `crates/fulgurite-macros/src/`, `lss/` is `crates/fulgurite-lss/src/`
and `shell/` is `crates/fulgurite-shell/src/`.

## The decisions in brief

| task | question | decision | the number it rests on |
|---|---|---|---|
| T62.5 | how the cascade orders and skips multi-part rules | **specificity is resolved when the sheet is built.** A sheet is in ascending specificity, stably, and the cascade walks it once per node in order. `include_lss!` and the run-time reader sort. A hand-written sheet out of order is refused when it is built | firmware_interactive +132 B (K4: 550 B); the simple-sheet cascade ×0.78–0.84 of today's |
| T62.6 | a combinator across a `Repeat`/`List` row | **pass the arena owner's position into the arena cascade** (option a), so the chain continues from the template's root to the owner and up the main table | option (a) over (b): 0 B on every gated firmware, +36 to +56 B on the `alloc` tier (a record), +50 ns per template cascade; the chain matcher itself is +224 B (K4: 550 B); a descendant sheet ×1.42–1.49 (K62.2: 2×) |
| T62.7 | `:state` on rows | **v1 is main-table nodes only**, split as planned: input states (T62.7a), then widget states (T62.7b). A state rule whose subject names only a row template is refused at build time | an arena's style row is per *template*, so a row's state cannot be a style without per-instance rows: 84 B × template nodes × materialized rows, against 84 B × template nodes today |
| T64.15 | `:hovered` and `:selected` on rows (M64, Q11 (a)) | **colour-only rules on a row template's root, lowered to three looks per arena** that `Repeat` writes into the lit row's own state after its layout, by ring slot (§7) | no per-node byte; three one-node walks per arena cascade for a sheet that names a row state |

Three owner questions are in §4, all answered on 2026-11-23. Two findings made on the way, both
about gates, are in §5.

## 0. The probes

A copy of `2839cacd` (`git archive`) in the session's scratch
directory, with a separate target directory. `core/style.rs` was edited
there to add a complex-selector variant, a matcher for compounds and
child and descendant chains, and four designs for the ordering loop
(§1.2). A random-sheet test and a timing binary went beside it. Nothing
of it is in the repository.

- **Firmware.** `.text` and `.rodata` of the six gated firmwares, on the
  `size` profile (M92's D15), with `scripts/lib/firmware.sh`'s own
  `firmware_build`, plus `firmware_cascade` and `firmware_interactive`
  built with `alloc-tier` as a record. Only `firmware_interactive` and
  `firmware_cascade` cascade. The other four (`firmware`,
  `firmware_bind`, `firmware_timer`, `firmware_partial`) read the same
  bytes as HEAD in every variant. `.rodata` moved by 0 B, or by +8 B
  where a design added a table: the complex variant holds a
  `&'static` pointer, so `Selector` stays 24 B on the host and 12 B on
  the target, and no simple rule grows.
- **Ordering.** 4,000 random sheets of 1 to 40 rules, mixing the four
  simple selectors with compounds and chains of up to two steps, on a
  two-level tree with repeated ids and classes. The reference is
  independent of the crate: rules stably sorted by specificity, and a
  matcher that searches the ancestor list position by position. The
  test asserts the reference and the crate's matcher agree on every
  rule and node, and that the final style agrees. It exercised 55,031
  complex matches, 35,267 of them at a key equal to a simple
  selector's (asserted above 1,000 and 100). Five injections each went
  red: dropping the class-skip exception (case 8), dropping the id-skip
  exception (case 0), treating `>` as descendant (case 1, by the
  matcher assertion), walking the band between two tiers in declaration
  order (case 15), and classing every complex rule as a band (case 4).
  The crate's own `cascade_levels`, `cascade_deep`, `cascade_hidden`,
  `duplicate_id_cascade`, `scoped_cascade` and `sheet_lint` tests passed
  on every variant.
- **Timing.** One binary, with HEAD's `cascade_range` copied in beside
  the new one, so the arms share a process and a tree. A 741-node tree
  of ten blocks of cards of rows, with ids and classes at every level.
  Each arm runs in blocks on the thread's CPU clock, the arms
  interleaved block by block, 41 blocks, median taken. **The machine was
  loaded** (1-minute load 8 to 15, other agents building) through all
  three runs. So the figures below are ratios between interleaved arms
  on the CPU clock, which agreed across the three runs to within 0.02.
  They are a design's evidence and not a kill rule's reading: K62.1,
  K62.2 and K62.3 are still read by their tasks on a quiet machine
  (§7.2 item 9).

## 1. T62.5 — compound selectors

### 1.1 The facts

`cascade_range` (`core/style.rs`) runs one pass per specificity level
over a `u8` bitmask built from `Selector::specificity`, which is 0 to 3.
It drops the `Id` pass for a node without an id unless the sheet holds
an `Id("")`, and the `Class` pass for a node without classes. The rules
of the three lower levels are listed once in `LOW_RULES` (32 indices,
64 B of stack), so a node walks them without stepping over the `Id`
rules. All three rely on a rule having exactly one part. A compound
`#card.wide` is both an id rule and a class rule, and a tuple of
(ids, classes, kinds) has more than four values.

### 1.2 The options, and what each cost

Every option uses the same representation (§1.3) and the same matcher.
They differ only in how a node meets the rules in order.

| | design | firmware_interactive `.text` | firmware_cascade `.text` | simple-sheet cascade |
|---|---|---|---|---|
| HEAD | four tiers | 35,208 B | 19,072 B | 1.00 |
| O1 | the sheet's distinct keys, sorted into a 16-entry array per cascade, with per-level skip flags | +692 B (levels alone), **+852 B** with the compound matcher | +894 B, **+1,042 B** | not timed |
| O2 | today's four tiers kept; complex keys between two tiers walked by a cold function after each tier, ascending by scan | +592 B, **+744 B** | +492 B, **+640 B** | not timed |
| O3 | the sheet is walked in order when it is sorted; an unsorted sheet takes an exact cold fallback that scans for each next key | +180 B, **+340 B** | +182 B, **+330 B** | sorted ×0.78 (6 rules), ×0.84 (111 rules); **unsorted ×5.67–5.73** |
| O4 | the sheet is walked in order, and an unsorted sheet is refused when it is built | −28 B, **+132 B** | −50 B, **+98 B** | ×0.78 (6 rules), ×0.84 (111 rules) |

The bold figure is T62.5's whole cost: the ordering, the variant and
the compound matcher. A single-loop variant of O2, which walks one key
at a time, read +560 and +712 B and is not a separate option.

**Thresholds.** K4 is 550 B per task on `firmware_interactive`, unless
a task writes its own bound (plan §7.2 item 4). K62.1 is a sheet with no
compound, combinator or state "within its own run-to-run spread of the
baseline".

**Verdict.** O1 and O2 exceed K4 with the compound matcher alone,
before T62.6 adds the chain (+224 B more in every design). O3 and O4
fit. O4 is the smaller by 208 B and has no slow path. Both run a simple
sheet faster than today, because a node walks the sheet once rather
than once per tier. That is a speed-up, which K62.1 does not forbid: it
reads one-sided as a stop, as K82c was read. **O4 is the decision**,
with O3 as the fallback if the owner refuses the break (§4, Q1).

The noise in these bytes is real, and §5 item 2 records it.

### 1.3 The design a builder follows

**Representation.** `Selector` keeps its four variants and gains one
holding a `&'static` reference to a complex selector:

```text
Selector::Complex(&'static Complex)
Complex { subject: &'static [Simple], ancestors: &'static [Step], key: u16, needs: u8 }
Simple  = Id(&str) | Class(&str) | Kind(&str) | Any          (and State(u16) at T62.7)
Step    { combinator: Child | Descendant, parts: &'static [Simple] }   nearest ancestor first
Complex::new(subject, ancestors)  — a const fn that computes key and needs
```

- The reference keeps `Selector` at its present size, so a sheet
  without a compound links the same `.rodata` (K1's "as before" claim,
  §7.2 item 4). The probe read 0 B.
- `key` and `needs` are computed by the const constructor, never per
  node. The fields are private, so a hand-written selector cannot carry
  a key that disagrees with its parts. `include_lss!` emits
  `Selector::Complex(&Complex::new(&[..], &[..]))` inside its `const`.
  The probe compiled that form in a `const` sheet.
- A compound of one part lowers to the simple variant, and `*` inside a
  compound of other parts is dropped by the lowering. So K1's parity
  and every sheet written today are untouched.

**Specificity.** `key` packs (ids, classes and states, kinds) at five
bits each, saturating at 31: `Id` is `1 << 10`, `Class` is `1 << 5`,
`Kind` is 1 and `Any` is 0. So the integer order is the tuple's order,
and the four simple selectors keep today's relative order. The
lowering refuses a selector with more than 31 parts of one class, so
saturation can reach only a hand-written selector, and its rustdoc says
so. `Selector::specificity` returns the key, and its one caller outside
the core (`examples/showcase`, `max_by_key`) is unaffected.

**Ordering is a property of the sheet.**
- The cascade walks a node's rules in sheet order. A sheet is in
  ascending key, and rules of equal key keep their declaration order.
  For a simple sheet this is exactly today's order, which is a stable
  sort by tier. So putting a sheet in order is a stable re-sort that
  changes no style, and the gate below proves that for every sheet in
  the repository.
- `include_lss!` sorts the selected block's rules (top-level rules,
  then the `@sheet` block's, then a stable sort), so a block rule tied
  with a top-level one still wins, as `lss/lower.rs` promises. The
  run-time reader runs the same sort, and the two stay equal by value
  (`crates/fulgurite-lss/tests/lss_parity.rs`).
- A hand-written sheet passes through a constructor that checks the
  order, as a `const fn`. Out of order it panics, so a `const` sheet
  fails to compile at the line that builds it, naming the two rules
  out of order. A sheet built at run time is sorted where a host takes
  it (`Host::set_stylesheet` and the `style_by` sheets). The type change
  makes every cascade entry take the checked form. `Stylesheet` is
  today an alias for `&[Rule]`, which has no place to hold a check. D4
  makes the break free. There are 553 `Rule::new` calls in 144 files.
  The compiler lists every unsorted `const` one, and the
  existing-sheets gate compares the rest.

**Skipping, and what `LOW_RULES` lists.**
- A rule *needs an id* when its **subject** compound has a non-empty
  `Id` part, and *needs a class* when its subject has a `Class` part.
  An ancestor's parts do not count: `#card .row` needs a class and no
  id.
- `LOW_RULES` lists the rules that need no id, in sheet order, up to
  32. That is today's list, plus any complex rule that needs no id.
  **Since M96/T96.13 (R-j-style-3) the list starts after the sheet's
  first rule that needs an id**: the rules before it are walked as a
  slice and need no list.
- A node without an id walks that slice and that list, and any other node
  walks the whole sheet. A sheet with more than 32 such rules after its
  first id rule walks the rest of the sheet for every unnamed node,
  passing over each id rule by one byte test. Until T96.13 the list began
  at rule 0, so a sheet with more than 32 no-id rules in all walked every
  id rule for every node: the showcase's own sheet did (130 rules, 76 of
  them), and one rule past the 32nd cost every id rule again
  (`docs/results-frame-cost.md`, "The showcase's real sheet").
- Within either walk, a rule that needs a class is passed over for a
  node without classes, by one byte test.
- `Id("")` needs no id, so it is on the list and still matches every
  unnamed node, which is the reason `empty_id` exists today.
- The `levels` mask and the per-level skip go: their job (never testing
  an `Id` rule against an unnamed node) is the list's.

**Matching.** `matches` keeps its four simple arms inline. The complex
arm calls an out-of-line matcher: all subject parts on the node, then
the steps right to left, with backtracking for a descendant step
(§2.3). The matcher takes the node's position, not its descriptor,
because a chain reads its ancestors' descriptors and seeds:

```text
Pos { table: &[NodeDesc], seeds: &[Seed], i: usize, outer: Option<&Outer> }   (outer: §2.3)
```

**The run-time reader** (`shell/lss.rs`) interns a complex selector as
it interns a name. Its parts, its steps' part slices, the step slice
and the complex value are each leaked once and kept in a set keyed by
value, so a session leaks what its distinct selectors need, not what
its saves need. The module note says so. `crates/fulgurite-lss/tests/hostile.rs`
gains compound and chain cases, including the part-count refusal, and
the shell's refusal-parity test gains the same.

**The compile-time tree check** (`macros/lss.rs`, `tree_checks`)
asserts every `#id` and `.class` part of every compound and every step
against the lists it already builds (`wids_of`, `classes_of`, then
`ARENA_NAMES`). It adds one list read per distinct name and no table
walk, so K2's cost grows by the distinct names, as T91.42's did. It
does not check that a compound's parts meet on one node. That needs a
table walk per compound in `const` evaluation, which is the cost
T61.4's lists were built to avoid, and `W1010` reports it anyway: the
lint calls `matches`, so a compound whose parts never co-occur is
`Unmatched` on the first set sheet. A kind part stays with `W1010`, as
today. T62.5 re-measures K2 (§7.2 item 8), and if the check fits the
margin it may add the co-occurrence assertion. It must not add the
assertion without that measurement.

### 1.4 The gate, and the injections it must survive

These extend the gates that exist (protocol rule 1). They go in
`crates/fulgurite/tests/cascade_levels.rs` unless marked otherwise.

| gate | injection that must turn it red |
|---|---|
| `.value.pos` matches only the node with both classes | match a compound on any one part |
| `#card.wide` beats `#card` in either declaration order, and `button.primary` beats `.primary` | compute the key from the first part only |
| a compound with an id part, on a node that has the id and lacks its other part, does not apply (§7.4 item 14) | match a keyed compound on its id part alone |
| the random-sheet reference test of §0, ported: an independent matcher and a stable sort, asserting its setup counts | each of §0's five injections, which went red in the probe |
| T92.63's three injection tests stay red under their own injections | as written |
| every sheet the repository builds (showcase, tally, `fixtures/embedded`, the benches' and tests' sheets reachable from one list) cascades to identical `Style`s under the new loop and under a copy of HEAD's tier loop frozen into the test | the copy and the new loop share code (the copy is HEAD's, in the test file, and calls nothing the new loop calls) |
| an unsorted `const` sheet fails to compile, naming both rules; the same rules sorted compile (both directions, a `.stderr` pin) | make the constructor's check accept anything |
| `fail_compound.stderr` becomes an accepting test, and a compound naming an absent class fails at `file:line:col` | drop the per-part loop in `tree_checks` |

`scripts/check_derive_errors.sh` keeps the pin set honest.
**K62.1** is read here, on T62.0's `k62.*` rows of `benches --bin cascade`
(the 901-node `Named10`), against the baselines in `docs/results-lss.md`,
"M62 — the baselines". **K4** is read with `just firmware-delta` on the
`size` profile, and the probe predicts +132 B. `just stack` is §5 item 1.

## 2. T62.6 — combinators

### 2.1 The facts

`cascade_arenas` cascades each arena with `cascade_with` over the
arena's own table, so a row's `parent` chain ends at the template's
root (`NO_PARENT`). An arena's style row is one per *template*
(`Arena::ensure_style`), and every instance of a template has the same
owner. So the chain from a template node through its owner and up the
main table is the same for every row. A combinator that crosses the
boundary is therefore sound per template, which is the only grain an
arena is styled at. Arenas nested inside a template are not cascaded
at all, which is the existing limit `cascade_arenas` records, and this
decision does not change it.

`include_lss!` accepts a name only a template carries (`ARENA_NAMES`,
M91/T91.42). So `#list > .row`, with `.row` on a row template and
`#list` on the `Repeat`, compiles today's checks and would never match
under an arena-local chain. That is the shape T91.42 refused: a rule
that styles nothing.

### 2.2 The options, and what each cost

- **(a) Pass the owner's position into the arena cascade.**
  `cascade_arenas` already runs inside a loop that knows the owner's
  main-table index `i` (`cascade_deep_with`, `cascade_arenas_marked`,
  `cascade_roots`), and the lint's arena loop knows it too. The arena's
  cascade gets the owner's table, seeds and index. When a chain walks
  off the template's root, it continues at the owner.
- **(b) Refuse at build time a combinator whose subject is a template
  name and whose steps reach outside it.** This needs a new `const`
  check per chain rule that evaluates the chain inside each template's
  table. It cannot see a kind part, because `NodeDesc` carries no kind,
  and it cannot see a hand-written or run-time sheet. `W1010` would
  catch the rest at run time, as `Unmatched`.

| | gated firmwares | `alloc`-tier `firmware_cascade` / `firmware_interactive` | arena template cascade (4 nodes, 3 rules, owner at depth 3) |
|---|---|---|---|
| chain matcher alone, over the compound (both options) | +224 B `firmware_interactive`, +228 B `firmware_cascade` (O4) | +228 B / +226 B | — |
| (a) over (b) | **0 B on all six** | +36 B / +40 B (O4); +40 to +56 B in the other designs | 103–105 ns → 153–156 ns, **+50 ns per template cascade** |

The gated firmwares are the leaf tier, where there are no arenas, so the
owner parameter is never anything but none and folds away. The arena
cascade runs when a sheet is set and when an arena is new (M53/T53.2),
never per frame. So +50 ns is paid per template per sheet change, not
per frame.

The descendant sheet, K62.2's shape on the probe tree, ran at ×1.49 with
`.block #id` and ×1.42–1.45 with `.card #id`. The sheet was 111 rules,
with every live id rule behind one descendant step, against the same
sheet simple. The two sheets styled the tree identically (asserted).

**Thresholds.** K4, 550 B. K62.2, 2×. No written bound for the `alloc`
tier, which `scripts/check_text.sh` records and does not gate.

**Verdict: (a).** It is the only answer under which a rule that looks
right works. It costs nothing a gated firmware can see. It needs no new
build-time check, so K2 does not move. And it makes the arena half of
the lint correct for free. (b) would refuse a rule a reader expects to
work, and it could refuse only the part of the problem the build can see.

### 2.3 The design a builder follows

- The probe's position type carries an optional outer position:
  `Outer { table, seeds, owner }`. Its parent step returns the parent in
  the same table, or the owner when the parent is `NO_PARENT` and there
  is an outer position. The outer position's own outer is none, which
  is the nested-arena limit, stated in the rustdoc.
- `cascade_arenas` takes the owner's table, seeds and index from its
  callers. The arena cascade runs `cascade_range` with that outer
  position. The main-table cascade passes none.
- `lint_sheet_deep` visits arena nodes with the same outer position.
  Otherwise it reports a crossing rule as `Unmatched`, which is a
  `W1010` false positive.
- **Matching is right to left with backtracking.** For each step, walk
  up from the current node: a child step tests the parent only, and a
  descendant step tries each ancestor whose compound matches and
  recurses on the rest. A greedy walk is wrong for `.x > .y .z` when the
  nearest `.y` ancestor has no `.x` parent and a farther one does.
  **And it stops when nothing farther can match** (M97/T97.26,
  R-k-core-style-lss-4): a descendant step that walked to the root, or a
  child step at the root, fails the whole selector, not only that
  placement, as a CSS engine's "not matched globally" does; a child step
  whose parent fails lets the descendant step before it try a farther
  ancestor. Without it a selector whose farthest compound no node
  carries backtracked through C(depth, steps) placements a node: 253 ms
  for one cascade of a depth-32 chain (`docs/results-costs-m97d.md`).
- **A chain has at most 8 steps.** Recursion depth is the step count, so
  the cap bounds the matcher's stack on every target. The lowering
  refuses a ninth step at `file:line:col`, and the const constructor
  panics on one.
- `cascade_subtree`'s rustdoc says it is sound because every selector is
  node-local. With combinators that changes: a node's style reads its
  ancestors' ids, classes and kinds, which are static. So a scoped
  re-cascade of a contiguous range still cannot disagree with a full
  one, as §7.4 item 15 says. The rustdoc changes in the same commit, as
  it demands. There is no sibling combinator, and the argument needs
  there to be none, so the rustdoc says that too.
- The tree check asserts every step's names, as in §1.3.

### 2.4 The gate, and the injections it must survive

| gate | injection |
|---|---|
| `#card > .row` does not match a `.row` two deep, and `#card .row` does | treat `>` as descendant (red in the probe, case 1) |
| `.x > .y .z`, where only a farther `.y` has an `.x` parent, matches | a greedy walk that stops at the first matching ancestor |
| `#list > .row` styles every row of a `Repeat`, and `#list .cell` styles a node inside the row template (`crates/fulgurite/tests/cascade_deep.rs`) | pass no owner into `cascade_arenas` |
| the lint is silent on those two rules (`crates/fulgurite/tests/sheet_lint.rs`), and reports `#nothere .row` as `Unmatched` | visit arenas without the owner in `lint_sheet_deep` |
| a `cascade_subtree` of a range whose rules' ancestors lie outside it agrees with the debug witness (`crates/fulgurite/tests/scoped_cascade.rs`) | stop the chain walk at the range's root |
| 8 steps compile and 9 are refused, with a `.stderr` pin | drop the cap |

**K62.2** is read here, on T62.0's `Named10` 111-rule row and its
descendant twin, which T62.6 adds. **K4**: the probe predicts +224 B.

## 3. T62.7 — `:state`

### 3.1 The facts

- **A row's style is its template's.** `Arena::ensure_style` keeps one
  `Style` per template node, shared by every instance, and
  `cascade_deep`'s rustdoc says per-instance styling "would need
  per-instance rows … neither exists". So `.row:hovered` cannot be a
  style for one row. Hover on a row is `InputState::hover_inner`, an
  `Inner` of row and template node, and nothing in the cascade can key a
  style on it.
- **Input states already have per-node bits on the main table.**
  `NodeState` carries `hovered`, `pressed` and `focused`. `set_hovered`,
  `release_press` and the focus publish write them, at most two writes
  each (M44/T44.6), and `InputState::focus_visible` says whether the
  focus came from the keyboard. These are the bits `hover_dim` and
  `pressed_dim` shade from (`ops::shaded`).
- **`NodeState` has no spare byte.** Its fields add up to its 88 B, and
  88 B is the budget (D4), so a widget-state bitset cannot live there.
- **The debug witness.** `cascade_roots` runs a full `cascade_with` in
  debug `alloc` builds on every scoped call, and compares every style
  outside the range.
- **`observe` is a core feature** with serde dependencies. A state
  query the cascade reads cannot be behind it.

### 3.2 The options

- **A row's dynamic class is not a state** (M104/T104.6): a row
  template's root may declare dynamic classes, and the arena keeps one
  style row per combination of them a rule names, which is bounded by four
  bits rather than by the rows materialized. A `:state` on a row is still
  the row look's (§7).
- **Main-table v1.** State rules match main-table nodes only, and a state
  rule whose subject names only a row template is refused at build time.
- **Rows planned explicitly.** Per-instance style rows for arenas, and a
  re-cascade keyed by `hover_inner`. The price is structural, not a
  probe figure:
  - each materialized row holds its own styles, 84 B × template nodes
    per row, where today a template holds 84 B × template nodes in all.
    For illustration, a 4-node row in a 19-row window is 6,384 B against
    336 B;
  - `Arena::ensure_style`'s per-template invariant goes;
  - `cascade_arenas_marked`'s argument goes with it. That argument is
    that an arena needs the cascade only when it is new, so a scrolled
    repeater does not re-cascade. With per-instance rows, every newly
    materialized row would need one.

**Verdict: main-table v1, split as the plan allows.** The rows' own
selection and hover shading stay what they are today, painted by the
widgets (`Select`, the choosers). The way to rows later is K62.3's own
fallback: lower a colour-only state rule on a row to the paint-time
per-instance shading that `NodeState` already does per instance. That
is M64's to plan (§4, Q3).

### 3.3 The design a builder follows

**T62.7a — input states, main table.**
- `:hovered`, `:pressed`, `:focused` and `:focus-visible` lower to a
  state part: a bit of a `u16` set, with its specificity in the classes
  field, as in CSS.
- The cascade reads them from the `NodeState` array, which every host
  and every firmware already holds. `:focus-visible` is `focused` and
  `InputState::focus_visible` together. No new storage.
- **`:pressed` reads `NodeState::pressed`**, the press-shade latch that
  `InputState::pressed` indexes (§6 item 4), not `capture`. It is the
  bit `pressed_dim` reads, so K62.3 compares like with like. `capture`
  is a drag's hold, and it outlives the press shade on a slider dragged
  off its track. **Not so, checked at T62.7b**: a captured move never
  releases the latch, so a slider dragged off its track keeps both until
  the release, which ends both
  (`fulgurite-shell/tests/state_rules.rs`, red when a captured move off
  the node releases the press). The two differ on a button, which
  latches the press and takes no capture.
- **`:hovered` is the hit node and every ancestor of it, as in CSS**
  (the owner, 2026-11-23, §4 Q2). This record first said:

  > **`:hovered` is the hit node only**, the node `hover_dim` shades. It
  > is not its ancestors, as in CSS. A hover move would otherwise
  > re-cascade every ancestor's subtree, which is the whole path to the
  > root (§4, Q2).

  The owner overturned it, and its cost argument was wrong. A move
  changes the hovered bit only on the nodes that enter or leave the
  hovered path, which are the ancestors below the old and new hit nodes'
  common ancestor. Of those, only a node that some `:hovered` compound
  names (in its subject or in an ancestor step) can change its style or
  a descendant's. So only those nodes' subtrees are re-cascaded, and a
  move within a card re-cascades nothing above the card. The trigger
  below re-cascades exactly that set.
- **The trigger.** Where `track_hover`, `release_press` and the focus
  publish change a bit, the old and new indices are already in hand.
  After dispatch, a host whose sheet uses an input-state bit re-cascades
  the subtree of each node whose bit changed and marks it. The sheet's
  union of state bits is computed once, when the sheet is set. A
  subtree is enough because a state on node *i* can reach only *i* and
  its descendants: a combinator reads ancestors and never siblings.
- **The arena cascade treats every state part as unmet.** States are
  main-table facts.
- **The witness** reads the same `NodeState` array, so it agrees with
  the scoped pass. It costs one full cascade per state change in a debug
  `alloc` build. K62.3 is read in release, and the debug cost is printed
  beside it, not judged (§7.4 item 16).
- **The build-time refusal.** For a state rule's subject, `tree_checks`
  asserts the name against the main-table lists alone, without the
  `ARENA_NAMES` fallback, and the message says why ("state rules reach
  main-table nodes; a row template's style is shared by every row").
  A kind-only subject cannot be checked at build time, so the lint does
  not count a state rule's arena matches as matches, and `W1010` reports
  it.
- **Transitions.** A state rule snaps in v1. K62.3's two arms build with
  the same `transitions` setting, the core's default (off), and the
  reading says so (§6 item 6).

**Built 2026-11-23 (T62.7a)**, and where building it moved this
section (`docs/results-lss.md`, "M62/T62.7a", owns every figure):

- **The source is the input state's indices, not the `NodeState`
  bits.** `style::Interaction` holds the hit node, the press latch's
  node (`InputState::pressed`, which indexes `NodeState::pressed`'s bit,
  so `:pressed` is still the latch and never `capture`), the focused
  node and the keyboard flag, and the cascade is handed one. Ancestor
  hover needs the hit node's index anyway, and the bits are those
  indices' shadow; reading the indices keeps the cascade free of the
  state array's length. Every `_with` cascade entry takes one
  (`Interaction::NONE` for a tree nothing has touched), and the host
  passes the one in force, so a sheet or palette set mid-hover keeps
  the hovered style.
- **`:pressed`, `:focused` and `:focus-visible` are the node only**, as
  CSS's `:focus` is; the ancestor form of focus (`:focus-within`) is not
  built, and the lowering refuses it as an unknown state. `:hovered` is
  the hit node and every ancestor, as decided in §4 Q2.
- **The trigger is the driver's**, after the hover, press and focus marks
  (step 6), and it diffs against the interaction the styles were last
  cascaded under, not the pump's first one, so a move made between pumps
  is restyled by the next. `style::restyle_states` does the named-node
  selection above, at most six roots, deduplicated by containment.
- **The sheet carries what the trigger asks.** `Stylesheet::states`
  (the union, found by the walk that checks the order) lets a sheet with
  no state part skip all of it. The first build read **K62.3 ×2.00**:
  two one-node re-cascades cost a hover frame again, because
  `cascade_range` asked every rule `Patch::needs_repair` on every call,
  and the host's `Hooks::sheet` re-walked its 132 rules. So
  `needs_repair` became a `const fn` whose answer the sheet carries, the
  shell keeps its sheet in a `SheetBuf` (rules sorted when taken, the
  answers beside them, so `sheet()` walks nothing), and the re-cascade
  shares one preparation across its roots. K62.3 then read ×1.32, and
  the fallback (§3.4) was not needed.
- **The witness** is `restyle_states`' own, a full cascade under the new
  interaction compared with every node, in debug `alloc` builds.

**T62.7b — widget states.**
- `:checked`, `:unchecked`, `:mixed`, `:selected`, `:expanded` and
  `:collapsed` come from a provided `Node` method that returns the state
  bitset, empty by default. The toggles, `Collapsible`, `Tree` and the
  choosers override it.
- The cascade asks it through `Widget::node` (a shared borrow), and only
  for a node whose other parts already matched. A state the cascade
  never needs is never asked.
- **The trigger is the marked ranges.** A widget's state changes only
  through a write to the tree, and a write the frame knows about is
  marked, which is the completeness `Boundaries` already stands on (M41)
  and the argument `cascade_arenas_marked` uses. So a host whose sheet
  uses a widget-state bit re-cascades every marked range after update.
  It keeps no cache and has no second source to fall out of step.
- The method is not behind `observe`. Each widget's observe impl derives
  its agent strings (`toggled` and the rest) from it, so the agent, the
  accessibility tree and the cascade read one source (§2.4).
- **It is a new seam** (protocol rule 6). Its second implementation
  outside the core is the widgets crate. The host asks by table index,
  so a wrapper is never the receiver. The gate is a toggle inside a
  wrapper widget, and the injection asks the wrapper's index instead of
  the toggle's.
- `:disabled` stays deferred, for §6 item 5's reason. *(M64/T64.6 built
  it two-phase, Q7 of `docs/plan-lss-parity.md`: the cascade resolves
  `disabled` from the rules that name no `:disabled`, then applies those
  rules; and `:readonly` as a widget state.)*

**Built 2026-11-23 (T62.7b)**, and where building it moved this section
(`docs/results-lss.md`, "M62/T62.7b", owns every figure):

- **Four states, not six.** `:checked`, `:unchecked`, `:expanded` and
  `:collapsed` are built. **`:selected` and `:mixed` are refused**,
  deferred to M64: no main-table node has either. A selection is a list
  row's or a tab's, which are rows and parts (§3.2, Q3), and no widget
  models a mixed state. **`Tree` does not answer**: its expansion and its
  selection are per row, parts of one leaf node, so a node-level answer
  would be a claim about none of them. The toggles (all three shapes),
  a pressable `Chip`, `Collapsible`, the three choosers, `Select` and the
  four pickers answer.
- **The cascade reads a snapshot, never the tree.** Asking
  `Node::style_state` from inside the cascade would hand the tree to every
  cascade entry. Instead the host keeps `style::WidgetStates`: one entry per
  main-table node some widget-state compound names (its other parts hold
  on the node, in the subject or a step), with the node's answer. It is lent
  to the matcher through the `Interaction` (`Interaction::with_widgets`,
  `alloc`-only since the cascade firmware's recovery, `docs/results-lss.md`),
  which grew a borrowed slice (16 → 32 B, passed by reference, so the
  matcher's position did not grow); the matcher looks a node up by binary
  search, only in a state part's arm, so a sheet with no widget state never
  meets it. The host re-lists it whenever it takes a sheet
  (`WidgetStates::watch`, O(nodes × rules), once). It lives in the driver
  (`Driver::widgets`) and is lent to the hooks (`Cx::widgets`).
- **The trigger asks every watched node, not the marked ranges.** The
  marked-ranges argument above holds for every write an event or a binding
  makes, but **a widget may change its own state in its own layout**: a
  chooser closes on a choice there (`Chooser::layout` takes the picked
  row), which no mark records. So after `update` (step 9b) the driver asks each watched node
  (`style::restyle_widget_states`), and re-cascades and marks the subtree
  of each whose answer differs from the snapshot; and again at the end of
  the frame, after the marks are spent, for what layout changed, which is
  then marked for the next frame and asks for it (the shape of the overlay
  settle beside it). So a chooser a choice closed in layout is restyled
  by the end of that pump, not one input later; without the second check
  it is not, which `state_rules.rs` shows.
- **The mark is the re-cascade's own, and only an unmarked change shows
  it.** Every shipped widget's own change arrives with its subtree marked
  (a consumed event, a binding), so skipping the mark left the click gates
  green under `Boundaries`. The gate that shows it is a write no mark
  records (a host opening a `Collapsible` between frames): without the
  mark the pump is skipped as idle and the disclosure keeps its shut
  colour, and M41's oracle names the node.
- **The agent reads the same answer.** Each overriding widget publishes
  `toggled` and `expanded` through `observe::publish_style_state`, and
  `ui.resolve` reports the answer itself as `styleState`, which the widget
  drive holds against them after every action. A catalogue gate
  (`fulgurite-widgets/tests/style_state_agrees.rs`) holds the two equal on
  every node of one of every `Node` impl, closed and open.
- **Without `alloc` there is no snapshot**, so `Stylesheet::new` refuses a
  widget state there, at build time for a `const` sheet.
- **The seam's second implementation** is the widgets crate's nine
  overrides; the core defines it and its default. The wrapper gate is a
  toggle inside `Labelled` (its own node) and inside `Option` (no node of
  its own); asking the parent's index, or an `Option` that does not
  forward `node`, turns it red.

### 3.4 The gate, and the injections it must survive

These are the plan's gates, with what the scope decision adds.

| gate | injection |
|---|---|
| a `:hovered` rule repaints on the hover frame and reverts on leave, both strategies, M41's oracle judging `Boundaries` and naming the node | skip the mark after the state re-cascade |
| `:pressed` follows the press latch and clears on release; a slider dragged off its track keeps it until the release (corrected at T62.7b) | read `capture` instead of `pressed`; release the press on a captured move off the node |
| `:checked` follows a click (T62.7b), and a state no mark records is restyled and laid out | ask only the watched nodes inside the marked ranges; skip the mark after the widget re-cascade |
| a toggle inside a wrapper reports its state (T62.7b) | ask the wrapper's index |
| the agent's `toggled` and the cascade agree on every drivable widget (T62.7b) | derive one of the two from a different field |
| a state rule naming only a row template is refused at `file:line:col` (`.stderr` pin), and the same rule on a main-table name compiles | restore the `ARENA_NAMES` fallback for state subjects |
| the lint reports a kind-only state rule that matches only inside an arena | count arena matches for state rules |
| the debug witness agrees after a hover re-cascade | let the witness read cleared state bits |

**K62.3** is read here, on T62.0's showcase arm (`mod k62_hover`), as
whole pump time on the CPU clock. **T62.0's proxy already reads 1.95–1.99×
against the bound of 1.5** (`docs/results-lss.md`, "K62.3"). The proxy
re-cascades both buttons against the 131-rule sheet on every frame, with
`cascade_wid_with` and `Host::invalidate`. The design here removes some
of that work and none of the rest:
- it removes the table scans by id, because the indices come from the
  hover change;
- it re-cascades only the two nodes whose bit changed;
- under §1's O4 a node with an id walks the sheet once, not once per
  tier (×0.84 on the probe's 111-rule cascade);
- it still marks the re-styled node and lays it out again, which a
  paint-time dim never does.

Whether that brings the frame under 1.5× is K62.3's reading to make, and
this record does not predict it. **If K62.3 fires, the plan's fallback
applies as §2.3 wrote it.** A state rule whose only effect is a dim
lowers to `hover_dim` and `pressed_dim`. A rule that recolours, which is
what the proxy times, still re-cascades and pays the measured cost,
because a recolour has no paint-time home without new `Style` fields.
Those fields are M63's to budget (K63.1), not M62's.

## 4. Questions for the owner

*All three were answered by the owner on 2026-11-23: Q1 yes (it is
covered by M92's D4, so API breaks are free, and every call site moves
in the same commit), Q2 the other way (CSS behaviour), Q3 yes.*

- **Q1 (T62.5).** May T62.5 make specificity order a property of the
  sheet? `include_lss!` and the reader sort, and a hand-written sheet out
  of order is refused when it is built. It is an API break over every
  hand-written sheet, a stable re-sort that changes no style. **Recommended:
  yes (O4).** The alternative is O3: no break, a cold exact fallback for
  an unsorted sheet that ran ×5.7 on a 111-rule sheet, and +208 B more
  firmware.
  **Taken 2026-11-23: yes (O4).** M92's D4 makes the break free.
- **Q2 (T62.7a).** May `:hovered` match the hit node only, the node
  `hover_dim` shades, rather than its ancestors as in CSS? **Recommended:
  yes for v1.** Ancestor hover means a re-cascade of every ancestor's
  subtree per move, which is the whole path to the root, and K62.3 would
  judge exactly that.
  **Taken 2026-11-23, the other way: CSS behaviour.** The hit node and
  all its ancestors are hovered. The cost argument above was wrong:
  only nodes whose hovered bit changed and that a `:hovered` compound
  names are re-cascaded (§3.3). T62.5's and T62.6's matcher tests a
  compound at any position on the ancestor path, so a state part on an
  ancestor step reads that ancestor's bit.
- **Q3 (T62.7).** May state rules on `Repeat`/`List` rows be deferred to
  M64, with rows keeping their widget-painted selection and hover?
  **Recommended: yes.** Rows need per-instance style rows or a paint-time
  lowering, and either is a design of its own (§3.2).
  **Taken 2026-11-23: yes.**

## 5. Found on the way

1. **`just stack` cannot see a Part B change as it stands.** `fwq`'s
   measured frames style with `pass::default_styles_into` and no sheet,
   and no session it measures holds a compound, a chain or a state rule.
   Its `size`-profile output was identical line by line between HEAD and
   the probe with O4, the chain matcher and the owner parameter. So
   §7.2 item 4's "each Part B task also reads `just stack`" reads a
   figure none of the three tasks can move, and T62.0's baseline of it
   inherits that. That is the "gate never runs" shape: the figure is
   real, but it is not the cascade's. A `R-g-close` candidate. The fix
   belongs to T62.6, before the recursion exists: give `fwq` a measured
   cascade over a sheet holding a chain rule, so the matcher's deepest
   path is on the measured stack. T62.6's 8-step cap bounds that
   recursion either way.
   **Done at T62.6:** `fwq` cascades the device tree by `DeviceUi * button`
   and prints `stack: cascade, a chain sheet`, which `just stack` holds
   to the budget; it read 616 B, and 1,656 B with a 512 B local injected
   into the walk (`docs/results-lss.md`, "M62/T62.6").
2. **K4 reads layout noise at ±a few hundred bytes.** The `size`
   profile's machine outliner and LTO move code that did not change. In
   one O2 diff, the two `Toggle::paint` instances grew by 128 B and
   136 B, and `resolve_self` by 68 B, with no change to any of them. A
   task within a few hundred bytes of 550 B can pass or fail on where
   the outliner lands. O4's +132 B and +224 B are far enough below 550 B
   that this does not decide anything here. A task that lands near the
   bound should diff the symbol table before reading the number as its
   own.

## 6. What this does not settle

- **The K62 readings.** All three are read by their tasks on T62.0's
  arms, against T62.0's baselines, on a quiet machine. The ratios in
  §1.2 and §2.2 were taken under load (§0).
- **K2.** §1.3's tree check adds one list read per distinct name, and
  T62.7's refusal one more per state subject. T62.0 left about 40 ms of
  K2's 100 on the showcase (+60 ms, loaded; `docs/results-lss.md`, "K2 —
  build time, at M62's start"). Each task re-measures it with
  `scripts/lss_build_cost.sh`, eight runs a side under `just bench-lock`.
- **The exact firmware figures.** The probe measured `2839cacd`, which
  T62.0's firmware table matches byte for byte. T62.1 to T62.3 land
  first and may move it, and `just firmware-delta` against each task's
  parent is the reading.

## 7. M64/T64.15 — state rules on rows

*2026-12-01. The design record `docs/plan-lss-parity.md` T64.15 asks for
before it is built (Q11 (a), the owner, 2026-11-28), written from the
code at `acc30cc8`. It is the route §3.2's verdict named: a colour-only
state rule on a row, lowered to what the widget already paints per row.
Names that do not exist yet are in plain words (the header's rule).*

### 7.1 The facts

- **A row has per-instance state and a per-template style.** The arena
  keeps one `Style` per template node (`Arena::ensure_style`) and one
  `NodeState` per template node *per materialized row*
  (`Arena::slice`). Colours reach paint through `NodeState` (`bg`, `fg`,
  `border_color`), written by `ops::record_painted` when the row is laid
  out. So a per-row colour needs no per-row style: it needs a write to
  the row's own state after its layout, which is exactly what
  `Repeat::layout` already does for the keyboard's row
  (`states[slot * n].focused`, "written before the row lays out, since a
  row resolves its look there").
- **The rows' hover and selection are the widget's.** `Repeat` keeps
  `hot` (the row under the pointer, only with `hover_rows`), `current`
  (the chosen row) and `highlight` (the keyboard's, set by `Select`),
  and paints each as a translucent tint over the row, from its own
  `paint`. Those tints are the repeater's paint, so the journal charges a
  tint change to the repeater's node, not to the row.
- **The choosers have no row template.** `OptionList`, which
  `PickList`, `Combobox` and `Menu` show, is one leaf that draws every
  option itself (`crates/fulgurite-widgets/src/choose.rs`, "Why these do
  not use `Repeat`"). There is no node a selector could name for one of
  its rows, so **the plan's "the choosers" cannot be met by this
  route**; recorded in the plan's T64.15 entry. `Select`'s rows are a
  `Repeat` of `Row`, a `Button` of kind `selectrow`, so `Select` is
  covered by covering `Repeat`.
- **A template root can carry names.** A struct-level
  `#[widget_class(..)]` puts classes on a derived row's root, and every
  root has its kind; `#list > *` reaches it through the owner hop
  (§2.3).
- **The arena cascade already meets every state as unmet** (§3.3), and
  it runs when a sheet, a palette, a `@media` composition or an
  `@sheet` choice changes (each through `cascade_deep_with`, which
  cascades every arena and then marks the whole tree), and for an arena
  that is new (`cascade_arenas_marked`, `Driver::arenas_dirty`).

### 7.2 The decisions

1. **What a row rule is.** A rule whose subject compound holds
   `:hovered`, `:selected` or both, and names a row template's root.
   Nothing else in it may be a state: no state in an ancestor step, no
   other state beside them. It may set only `background`, `color` and
   `border-color`, by value or by palette role. Every other declaration
   is refused at build time with the reason ("a row's look is per
   template and painted per row; nothing else of a row's style is per
   instance"). `:hovered` on a main-table node keeps its M62 meaning;
   `:selected` names a row's state only.
2. **Where the looks live: beside the arena's template style.** The
   arena gains one more field, the row looks: three looks, for hovered,
   selected, and both, each a presence flag and the three colours. Per
   arena, which is per template: **no row instance and no node carries
   any of it**, and K64.1's structs do not move. The handle the cascade
   writes through (`ArenaMut`) gains an optional reference to it, which
   only `Repeat` gives; `List`, `Dyn` and `Assembled` have no row state
   and give none.
3. **How a look is resolved: three one-node walks of the template's
   root, in the sheet's order**, from the root's seed, after the
   template's own cascade, each with one row state held on the root.
   The holding is a field of the cascade's `Interaction` that the
   matcher reads only for an arena's node 0 (alloc-only, so no firmware
   links it). So specificity and order are CSS's exactly: a more
   specific rule that names no state still beats a `:hovered` one, and
   the look is what the root's three colours resolve to in that state. A
   look is *present* when some rule naming a state matched in that walk,
   so a sheet whose row rule sets the rest colour again still replaces
   the widget's tint. Only for a sheet that names `:hovered` or
   `:selected` at all (`Stylesheet::states`), so every other sheet pays
   one flag test per arena cascade.
4. **How a sheet change reaches a materialized row.** Every route that
   can change a look runs `cascade_deep_with`, which re-resolves the
   looks with the template's style, against the palette in force (so a
   role in a row rule follows `Host::set_palette`), and then marks the
   whole tree; a marked repeater lays every row out again, and each row
   takes its look there (decision 5). A new arena is cascaded before its
   first layout, as now. No other path writes a look.
5. **How the widget picks rest, hovered or selected.** In
   `Repeat::layout`, after each row's own layout has recorded the rest
   colours, the row's state is read from the repeater (`hot` for
   hovered, `current` for selected) **by data row**, and the look for
   that state, if present, overwrites the row root's `bg`, `fg` and
   `border_color` **in the row's ring slot** (`(first + k) % len`, the
   slot `paint`, `hit` and the handlers read: M56's ring-index defect is
   the shape this must not repeat). A disabled root takes no look. A row
   that stops being lit is laid out again by the same mark that moved the
   state, and its own layout writes the rest colours back. In `paint`,
   the tint of a state that has a look is not drawn; the keyboard's tint
   (`highlight`) stays the widget's.
6. **The repeater tracks hover when a hover look exists**, as it does
   with `hover_rows`: a `Hover` that moves `hot` is consumed, which marks
   the repeater, so the move lays the rows out. `hover_rows`' other
   effect, a row band that hits where its cells decline, comes with it,
   because a row painted hovered must be the row under the pointer.
7. **Damage is the row's.** The look is in the row root's own state, so
   the journal sees two rows change (the one left and the one entered)
   and charges each its own box. The tint it replaces was the repeater's
   paint, charged to the repeater's whole box.
8. **The readers.** `:selected` becomes a v1 state (a new `StateSet`
   bit, bit 10). The shared lowering refuses, for both readers, a rule
   naming `:selected` that is not a row rule by decision 1's shape (a
   state in a step, another state beside it, a declaration that is not a
   colour). `include_lss!`'s tree check, which alone knows the tree,
   lets a row rule's subject names fall back to the row templates'
   *roots* (a new `const` lookup beside `ArenaNames::contains`), refuses
   a `:selected` rule whose subject names no row root, and keeps M62's
   main-table-only refusal for every other state rule, with the colour
   reason in its message when that is what failed. The run-time reader
   cannot know which names are rows; a `:hovered` row rule with a
   non-colour declaration that only the tree reveals is `W1010`'s
   (decision 9). **Amended 2026-12-02 (M94/T94.4, R-h-style-1):** a
   `:selected` rule whose subject names no id or class (a kind, or `*`)
   had nothing for the tree check to look up, and the main table's
   matcher (`Interaction::holds`) counted any bit it did not test as met,
   so `label:selected` styled every main-table label from all three
   readers. The matcher now refuses a state no main-table node can carry
   (`StateSet::MAIN`), so the run-time reader is covered without knowing
   the tree; `include_lss!` refuses such a rule in a tree with no row
   template at all (`ArenaNames::any_template`); and `W1010` reports it
   unmatched where no row meets it. A kind is still not checked against
   the template's root, and a `List`'s template counts as a `Repeat`'s,
   as for `contains_root`.
9. **The lint** visits an arena's root once more, with both row states
   held, for an arena that has looks; a rule that matches only there is
   a match, and reads only the three colours the root itself reads, so a
   `width` in such a rule, or a `color` on a container root that paints
   no text, is `Unread`.

### 7.3 The gates, and the injections they must survive

| gate | injection |
|---|---|
| hovering a row paints the rule's background on that row and on no other; moving to another moves it; leaving restores rest | apply the look to every slot |
| selecting another row (`current`) moves the selected look | read `hot` for both states |
| the journal's damage for a hover move is the two rows' boxes, 1.00×, printed beside the repeater's box; the widget's tint (no rule) is printed as the case the bound can exceed (*corrected when built*: every row recoloured is that case, see §7.5) | paint the look from `paint` as the tint was (*corrected when built*: sign the repeater whole in the journal) |
| a scrolled repeater (`first % len != 0`) paints the look on the row under the pointer | the plan's: look the row up by raw window position instead of ring slot |
| a more specific rule naming no state beats the row rule; a rule with a palette role follows `set_palette` | apply the row rules over the rest style instead of walking in order |
| `include_lss!` and `lss::load` lower the same row sheet to the same rules (`lss_parity.rs`); `:selected` with `width` is refused at `file:line:col` by both; a `:hovered` row rule with `width` is refused by the tree check | drop the colour check from the lowering |
| `W1010` is silent on a row rule a `Repeat`'s root meets, and reports one on a `List`'s root | count no arena-root match |

### 7.4 What it costs, and the kill rule

No per-node storage (K64.1): the looks are per arena, and the
`Interaction` field fits in its padding. On every layout of a repeater,
one test per row; on every paint, one test per tint; on every arena
cascade, one flag test, and three one-node walks for a sheet that names
a row state. **K64.9** reads `grid` (a `Repeat` of 2,227 nodes) and the
other T64.0 arms on instructions against the parent with no row rule,
at most +2%, and the row-state frame's damage at the row's box. K64.3:
the matcher's new branch and the look are `alloc`-only; the leaf
firmwares link neither, and `firmware-delta` says what the `alloc`-tier
ones pay.

### 7.5 Built 2026-12-01, and where building it moved this section

`docs/results-lss-parity.md` §19 owns every figure.

- **The journal could not see a row.** Decision 7 said the journal would
  charge each row its own box once the look was in the row's state. It
  did not: the journal signs table nodes, and a `Repeat` is one leaf
  whose paint holds its whole window, so a hover move read 3.00× the two
  rows, with the look and with the tint alike. The journal now splits a
  virtualizing node's commands by the row band each falls in, from the
  node's own extent and scroll offset, and signs each row apart
  (`journal::RowSig`): a change of rows alone damages those rows, and one
  of the repeater's own commands or geometry its box. So the tint reads
  1.00× too, and §7.3's damage row is corrected in place: its control is
  every row recoloured (3.00×), and its injection the journal signing the
  repeater whole.
- **Behind `rich-style`** (`ops::HONOURS_ROW_LOOKS`), which the record
  did not say: the plan's §2.1 puts every run-time M64 capability there.
  Honoured on every `alloc` build, the `alloc` tier's cascade firmware
  grew 56 B; behind the feature, 16 B.
- **The lint reads a row rule's colours as the root reads them**, so a
  `background` on a root that paints none (a `Fixed`) is `Unread`, as
  decision 9 has it; `crates/fulgurite/tests/sheet_lint.rs`'s M62 case
  changed with it: `#rows > fixed:hovered { width }` is a row rule now,
  reported `Unread`, and `:pressed` there stays `Unmatched`.
- **`Select`** takes the looks on `selectrow:hovered` and
  `selectrow:selected`, its `current` the selected row, through the same
  `Repeat` (`fulgurite-agent/tests/row_states.rs`).

