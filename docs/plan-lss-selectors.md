# M62 — `.lss` catches up: cheap syntax, and selectors the cascade can match

> **CLOSED 2026-11-23: `just ci-verify --allow-skip 37d8f21a` green**
> (38 steps, 0 failed, 3 skipped: the GPU step and leg, the NVIDIA driver
> not loaded, and the allowed zero-test binaries). All of T62.0–T62.7b is
> built; each task's "Built" note below has its figures, and
> `docs/results-lss.md` owns them. The kill rules hold: K62.1 at the
> parent, K62.2 ×1.84 against 2, K62.3 ×1.31–1.38 against 1.5. The
> closing run first failed on four things no task's own run builds (two
> leaf-tier rustdoc links, the competitive bench's `Stylesheet` call
> sites, and the cascade firmware 62 B over its bound, recovered to
> 2,206 of 2,304 B at `d8533955`). `:selected`, `:mixed` and per-row
> states wait for M64.
>
> **Written 2026-09-29.** The first two of four steps
> towards Lumen's `.lss` feature set, after M61 (`docs/plan-lss.md`)
> made `.lss` a compile-time format with v1's grammar. This milestone
> does the parts that are **syntax and cascade only**. It adds no new
> layout, paint or text capability; that is M63
> (`docs/plan-style-capabilities.md`). The large and design-level items
> are **deferred to M64 and not started until M62 and M63 are done**
> (M63 §6 lists them and says why).
>
> Part A (T62.1–T62.4) is `.lss` syntax and lowering over capabilities
> that already exist. Part B (T62.5–T62.7) extends the cascade:
> compound selectors, combinators, and `:state` for the states the
> framework already tracks.
>
> **Re-checked again 2026-11-22 against `ea5dce3b`, 606 commits after
> the first re-check; read §7 first, then §6, then §1.** M91 and M92
> landed in between, and M93 (`docs/plan-m92-cleanup.md`) is now queued
> ahead of this milestone. The largest change is M92/T92.63's cascade,
> which assumes four single-part specificity levels: T62.5 cannot keep it
> as written. T62.6 and T62.7 meet arenas, which the plan never named,
> and every K62 baseline has moved.
>
> **Re-checked 2026-10-12 against `95ac01f`, 231 commits later; read
> §6 before §1.** M57 and M80–M90 landed in between. §1's
> inventory is stale, most of T62.4 already exists, and T62.4 as
> written would refuse a property that works today.

*Each task is one commit and ends with `just test` green. Task ids go in
commit subjects. Every gate names the injection that must turn it red,
and shows that it accepts good input.*

## 0. What must not get worse

M61's claims still hold for every sheet that does not use a new
feature:

- **K1 (M61) — zero bytes:** a sheet written without M62's features
  compiles to the same firmware `.text` and `.rodata` as before.
  `scripts/check_lss_parity.sh` keeps running in `just firmware`.
- **The cascade does not slow down for sheets that do not use
  compound selectors, combinators or states** (kill rule K62.1, §5).

## 1. Where things stand, at `7d58aad`

- `.lss` accepts 18 properties (`crates/fulgurite-lss/src/lower.rs`,
  `PROPERTIES`): `width height padding spacing align visible cursor
  focus-ring color background border-width border-color border-radius
  font-size font-weight box-shadow pressed-dim hover-dim`. Values are
  hex colours, `px`, keywords, `$tokens` and palette roles.
- `Patch.padding` is `Option<Edges>`: all four sides at once, so a
  longhand such as `padding-top` has nowhere to go without a core
  change.
- `Selector` is `Id | Class | Kind | Any`, one simple part each.
  Matching is `style.rs`'s `matches(sel, d, kind)`, one line per
  variant. Specificity is `Selector::specificity() -> u8`, 0–3, and the
  cascade applies rules in ascending specificity, then declaration
  order.
- **States the framework already has:** `InputState::hovered`,
  `capture` (the pressed node), `focus` and `focus_visible`
  (`crates/fulgurite/src/event.rs`). Hover and press reach paint as
  `hover_dim` and `pressed_dim`, which are paint-time dims, not rules.
- **Widget states** (`toggled`, `expanded` and so on) are published
  only through `observe`, for the agent and a11y (M48, M54). A default
  build has no core-level way to ask a node whether it is checked.
- Lumen's grammar, for reference: `/mnt/Utvikling-linux/Lumen/crates/lumen-style`
  (compound selectors, combinators, 14 `:state` names, `@theme`,
  colour functions, the CSS_ALIASES table).

## 2. Decisions

### 2.1 A compound selector stays `const`

`Selector` gains `All(&'static [Simple])`, where `Simple` is today's
four parts. `#card.wide`, `.value.pos` and `button.primary` lower to
it. Specificity becomes a tuple `(ids, classes + states, kinds)`,
compared lexicographically, as in CSS and Lumen. The existing four
variants keep their meaning and their `u8` ordering maps into the
tuple, so every existing sheet orders exactly as before.

### 2.2 A combinator walks the parent chain

`Selector::Chain(&'static [(Combinator, &'static [Simple])])` for
`a b` (descendant) and `a > b` (child), matched right to left against
`NodeDesc::parent`, as a browser does. It is O(depth) per candidate
node; K62.2 bounds the cost.

### 2.3 `:state` re-cascades the node that changed, not the tree

A state rule (`#save:hovered`, `.row:selected`) is resolved by the
cascade, not at paint. When a tracked state changes on node *i*, the
host re-cascades node *i*'s subtree only, with `cascade_subtree`
(the scoped cascade `Host::restyle_subtree` already uses), and marks it. It does not re-run the whole sheet.

This is weighed against today's `hover-dim`, which costs nothing
extra per hover. So K62.3 compares a hover frame with a `:hovered` rule
against the same hover with `hover-dim`. If the rule path loses, state
rules whose only effect is a colour dim lower to `hover_dim` and
`pressed_dim` instead, and only the rest re-cascade.

**Which states**, in v1 of this milestone:

- From `InputState`: `:hovered`, `:pressed`, `:focused`,
  `:focus-visible`.
- From the widgets: `:checked`, `:unchecked`, `:mixed`, `:selected`,
  `:expanded`, `:collapsed`. These need a core query that does not
  depend on `observe` (§2.4).
- **Not** `:disabled`, `:readonly`, `:required`, `:invalid` or
  `:busy`: no widget models them yet. That is widget work, deferred to
  M64 (M63 §6), and until then each is a named compile error.

### 2.4 Widget states through a node query, not through `observe`

A provided `Node::style_state(&self) -> StateSet` (a `u16` bitset),
default empty, overridden by the toggles, `Collapsible`, `Tree`,
`Select` rows and the choosers. The host asks it **by table index**
(`node_mut(i)`), as M54's `Event::Action` does. A wrapper is never
the receiver, so AGENT.md's rule that a provided method is wrong for a
wrapper does not bite here. T62.7's gate checks that claim with a
wrapped toggle.

The existing `observe` state strings are then derived from
`style_state()`, so the agent, a11y and the cascade read one source.
M48's serialiser gets a gate that they agree.

## 3. Tasks

### T62.0 — the gates first

Committed ignored (`red until T62.n`), with their red output. One per
task below, plus K62.1–K62.3's arms in `benches --bin cascade`, with
baselines recorded at `7d58aad`.

**Built 2026-11-23** (`235c84bd`; the baselines are in
`docs/results-lss.md`, "M62 — the baselines"):

- **The arms.** K62.1's and K62.2's are `benches --bin cascade`'s `k62.*`
  rows, on `Named10`, a 901-node tree with ids and classes (§7.2 item
  6), timed on the thread's CPU clock and printing what each rule
  matched. K62.3's is in the showcase, not the cascade bench, because it
  is a whole-pump reading on the showcase (`mod k62_hover`, release,
  ignored). Until `:hovered` exists its second arm is a **proxy**, a
  scoped re-cascade of the two hovered buttons against the whole sheet;
  it reads about 1.97x against K62.3's 1.5. That is not a firing, but
  T62.7 should know it before it builds.
- **The gates.** Part A's four are in `crates/fulgurite-lss/src/tests.rs`
  as `t62_*`, ignored with their red, and each task removes its own
  `#[ignore]`. T62.2's red found that the parser refuses `,` inside a
  function, so §7.3 item 11's "the parser needs no change" holds only
  for the space-separated form. **No gates were written for T62.5 to
  T62.7.** Their design record is being written separately, and writing
  their gates before it settles §7.4's questions would fix answers it
  has not given.

### Part A — syntax over what exists

#### T62.1 — padding longhands

`padding-top`, `-right`, `-bottom` and `-left`. `Patch.padding`
becomes four `Option<f32>`s (setters stay `const`; `padding(Edges)`
sets all four), so a longhand composes with a shorthand in declaration
order, as in CSS.

**Gate:** `padding: 8px; padding-left: 20px;` resolves to (8, 8, 8, 20),
and the reverse order resolves to (8, 8, 8, 8). **Injection:** let the
shorthand ignore a longhand already set, and the second case fails.
**K1:** the firmware is byte-identical for sheets without longhands.

**Built 2026-11-23.** The shape is an `Edges` plus a four-bit side mask
(`Patch::padding_sides`, with `Patch::LEFT` and the other three side
bits). `padding(e)` sets all four sides and the mask, and each longhand
sets its side and its bit. The cascade applies only the sides set, so a
later rule's longhand lands over an earlier rule's shorthand, and inside
one rule the setters run in declaration order. Both shapes were measured
with `just firmware-delta 47939c6b`, `size` profile, on the two
firmwares that cascade (`firmware_interactive`, `firmware_cascade`):

| shape | `.text` | `.rodata` |
|---|---:|---:|
| `Edges` + mask (shipped) | −104 / −88 B | **−12 / −12 B** |
| four `Option<f32>` | −40 / −44 B | +36 / +36 B |

The other four firmwares are identical under either shape. "Byte-identical
for sheets without longhands" cannot hold for any change of
representation, because every rule's `Patch` is `.rodata`. What holds
is the claim that matters, "no larger": `Patch` is 128 B on a 64-bit
host, against 132 before, and `crates/fulgurite/tests/padding_longhands.rs`
bounds it at 132. The longhands take `Takes::Edge`, which refuses a
negative value as the shorthand does (R-lss-5); its `.stderr` twin is
`fail_negative_padding_longhand`. The repair (`needs_repair`,
`repairs`) reads only the sides set.

Injections, each red by name: the plan's own (the shorthand keeps a set
longhand) fails "`padding-left: 20px; padding: 8px` is (8, 8, 8, 8)";
the cascade applying all four sides fails "the id rule's two sides over
the kind rule's four"; and the repair ignoring the mask fails "a side the
patch does not set was judged".

#### T62.2 — colour functions

`rgb()`, `rgba()`, `oklch()` and `color()`, evaluated at compile time
to a `Color`. Out-of-gamut `oklch` is clamped, and the clamp is
reported as a warning in the macro's output, not silently applied.
`%` is accepted for alpha and for channels only. Layout-dependent `%`
and `calc()` are M64.

**Gate:** each function against known conversions (Lumen's own test
values), and a malformed call as an error at `file:line:col`.
**Injection:** drop `oklch`'s gamut clamp, and the out-of-gamut case
fails.

**Built 2026-11-23.** The functions are in `crates/fulgurite-lss/src/colour.rs`.
Each takes CSS Color 4's two spellings, `rgb(255 0 0 / 50%)` and
`rgba(255, 0, 0, 0.5)`. `color()` takes `srgb`, `srgb-linear` and
`display-p3`. The maths is in `f64` and rounds once, to the byte. Three
things differ from the text above.

- **The parser changed after all**, against §7.3 item 11. It refused
  `,` inside a function (T62.0's red), so `rgba(0, 0, 255, 50%)` could
  not parse. Now, inside a function's parentheses, a `,` ends an
  argument and a `/` is an atom of its own. Everywhere else a `,` is
  refused as before. The printer already joined a function's arguments
  with `, `, so round trips hold.
- **The gamut route is an error with the clamped colour as its
  suggestion** (§7.3 item 11's second option). A proc macro on stable
  cannot warn. A `#[deprecated]` call would be reported at the macro's
  call site rather than at the sheet's `line:col`, and an
  `#[allow(deprecated)]` above it would silence it. An error at the
  value is what M61 does with every value the framework would not apply
  as written (R-lss-5). The run-time reader refuses the file with the
  same message, so the parity gate holds, through the new `.stderr` pin
  `fail_colour_gamut`. A channel that is outside the range only by half
  a step of the encoding is accepted, because it rounds into range.
- **Lumen's tests do not give absolute values**: its colour tests are
  relative, from one `oklch` to another. The known values are instead
  Ottosson's OkLCh coordinates for the sRGB primaries, which CSS Color
  4 cites, plus white and black. `rgb()`'s values are checked by
  arithmetic, and `color()`'s by a grey that each space must keep.

Injection: the gamut check removed. `oklch(0.7 0.4 150)` then lowers to
`[0, 214, 0, 255]`, the gamut test fails, and the shell's refusal parity
fails with "fail_colour_gamut.lss: load accepted it". The rows in
`fixtures/renamed-dep/src/ui.lss` and `lss_every_variant.lss` hold both
lowerings to a colour function.

#### T62.3 — `@theme`

`@theme light | dark | high-contrast { role: value; }` sets palette
role colours. The block lowers to a `Palette` const per theme, which
`Program::palette` and `app.setPalette` select by name. Core gains
`Palette::HIGH_CONTRAST`, with its role pairs measured at ≥ 7:1 by
M54's contrast helper.

**Gate:** a `.lss` theme's roles equal the palette the program shows
after `app.setPalette { name: "dark" }`, pixel-checked through
`FULGURITE_SHOT`. **Injection:** swap two roles in the lowering.

**Built 2026-11-23.**

- **`.lss`.** `@theme light | dark | high-contrast { role: colour; }`
  parses into `Item::Theme` and lowers to `Sheet::themes`. A value is a
  hex colour, a colour function or a token. It is never another role,
  because the theme is what roles resolve against. An unknown role, a
  theme with any other name, or a role set twice is an error.
- **The macro.** `include_lss_theme!("app.lss", "dark")` emits
  `Palette::DARK.with(Role::Accent, Color(..))…` as a `const`. The core
  gained `Palette::with` for this. The run-time twin is
  `fulgurite_shell::lss::load_theme`.
- **The core.** `Palette::HIGH_CONTRAST` is black on white, and
  `Palette::NAMED` lists the three palettes.
- **The 7:1 gate** is `crates/fulgurite-shell/tests/palette_contrast.rs`.
  It names 15 pairs: each text role on each ground it is set on, each
  mark on its fill, and the edges and marks seen on the page. The lowest
  is 7.95:1, accent on surface. `track`, `placeholder` and `scrim` are
  left out, and the test says why. Its control is light's muted on
  surface at 4.59:1, so the bound can fail. With light's muted
  substituted, it fails at 5.05:1. `palette_defaults.rs` (the widgets'
  4.5:1 and 3:1) runs under the high-contrast palette too.
- **The agent.** `app.setPalette` takes its names from the host
  (`AgentHost::palettes`, by default `Palette::NAMED`). The shell's
  session answers `Host::palettes`, which `Program::palettes` sets. So a
  `.lss` theme and `high-contrast` are selectable, and a refusal lists
  the host's names.
- **The page.** `Program::page_from_palette` makes the page the palette
  in force's `page` role. A palette whose page differs repaints the
  whole surface. Without it, a theme's `page` reaches no cleared pixel,
  and a test shows exactly that.

**The gate is headless rather than `FULGURITE_SHOT`.**
`FULGURITE_SHOT` renders the booted state and exits, so there is no
point at which an agent could call `app.setPalette` before the shot.
`crates/fulgurite-shell/tests/lss_theme.rs` drives the window's path
instead: `Local::from_program`, requests through `Session::agent`, and
frames presented into an `Offscreen`, which is what `ui.screenshot`
reads. Pixels are compared with the colours as written in
`lss_theme.lss`, so a lowering that swaps roles cannot agree with
itself. Each injection failed by name:

| injection | failure |
|---|---|
| accent and on-accent swapped in the lowering (the plan's) | "dark: the chip is not in the theme's accent (10 of 2400 px)" |
| the agent back to its literal light/dark match | the same, at 0 of 2400 |
| the page not following the palette | "dark: the cleared page is not the theme's" |
| the session not forwarding `palettes` (the wrapper injection, M92 §1 rule 4) | "0 of 2400" |

No live leg was run, and live reloading of a theme is not wired:
`Program::live_lss` re-reads rules and not themes.

**Addendum, 2026-11-23, after the close: themes of the program's own
names** (the owner: "yes I want custom names"). The design was decided
by the coordinator. Building it settled one point the request left
open.

- **Syntax.** `@theme NAME extends BASE { role: colour; … }`. NAME is
  an identifier, the lexer's (a letter or `_`, then letters, digits,
  `-`, `_`). BASE is a core palette (`light`, `dark`, `high-contrast`)
  or a theme defined **above** it in the same file. A core-named theme
  keeps the old form and takes no `extends`.
- **Settled in the build: a name the file defines is the file's
  theme.** So `@theme ocean extends dark` starts from the file's
  `@theme dark` when there is one, and from `Palette::DARK` otherwise.
  The other reading would drop the file's own dark roles without a
  word. It follows that a core-named base defined *below* is a forward
  reference, and is refused like any other.
- **Lowering.** `lower::Theme` carries its core palette as
  `lower::Base`, an enum, so the macro's and the shell's matches on it
  are exhaustive and the macro's `unreachable!` is gone. It also carries
  `extends`, and `roles` **flattened**: the chain's roles farthest
  first, then the block's own. `include_lss_theme!` emits
  `Palette::DARK.with(..)…` over the whole chain, and `load_theme` folds
  the same list.
- **Errors**, each at the line and column of the name or the base:
  - a custom name without `extends` says to add `extends <base>` and
    lists the core names, with did-you-mean kept (`@theme drak` still
    suggests `dark`);
  - `extends` on a core name;
  - an unknown base, with did-you-mean over the core names and the
    themes above;
  - a base defined below, citing where it is, which also covers a
    cycle, since a cycle needs one;
  - a theme that extends itself;
  - a name defined twice, which is the parser's existing refusal and
    cites the first definition's line and column.

  A base whose own block was refused adds no second error under the
  themes that extend it. Asking `include_lss_theme!` or `load_theme`
  for a name the file lacks names the themes it has.
- **The host needed no change.** `Program::palettes` and the agent's
  `app.setPalette` already take any name. `tests/lss_theme.rs` now
  publishes five themes, `ocean extends dark` and
  `deep-ocean extends ocean` among them. It selects each through the
  agent and checks the pixels against the colours written in the file.

**Gates.** In `fulgurite-lss`: `t62_3_a_theme_of_its_own_name_extends_a_base`,
`a_refused_base_is_reported_once`, `themes_are_the_bases_names`, nine
new rows in the lowering's refusal table, and two in the parser's. In
the shell: `lss_theme.rs` extended with both custom themes, the
macro/run-time parity over all five, and a hand-written `deep-ocean`
palette. `the_lowerings_core_palettes_are_palette_named` holds `Base`
to `Palette::NAMED`. The macro has a new refusal case,
`ui-lss/fail_theme_extends`, which `lss_parity.rs` compares with
`load` (23 refused sheets, previously 22). Each injection failed by
name:

| injection | failure |
|---|---|
| the base's roles dropped from the flattening | lss: `ocean` roles `[(Accent, 0x33)]` against the chain's three; shell: "`@theme deep-ocean extends ocean` is not its chain's roles over Palette::DARK", and "ocean: the cleared page is not the theme's" |
| a custom name accepted without `extends` (base `light`) | "2 of 59 refusals wrong: theme name: compiled … theme name misspelt: compiled" |
| a forward reference resolved (accepted) | "3 of 59 refusals wrong": base below, core-named base below, cycle |
| `extends` on a core name ignored | "1 of 59 refusals wrong: core theme extends: compiled" |
| the core palette preferred over the file's theme of that name | lss: "ocean extends the file's dark"; shell: "`extends dark` did not start from the file's dark" (page 0f121a against 101418), and the cleared-page check |
| the parser's duplicate-name check removed | "2 of 24 refusals wrong": theme twice, own theme twice |
| the macro lays the chain over in reverse | "include_lss_theme! and lss::load_theme disagree on `ocean`", and "ocean: the chip is not in the theme's accent (0 of 2400 px)" |
| the shell maps `Base::Dark` to `Palette::LIGHT` | "`@theme dark` does not start from Palette::NAMED's" |

K1 holds: `.lss` adds no bytes to any firmware, since no firmware names
`include_lss_theme!`. `just firmware` reads the same at this commit as
at its parent. A live re-read of a theme is still not wired.

#### T62.4 — did-you-mean and CSS aliases for properties

Adopt Lumen's CSS_ALIASES table (`box-shadow`, `left` →
`inset-left`, …) and extend did-you-mean from tokens to property
names. An alias is **an error with a suggestion, never accepted**:
this is Lumen's reasoning, recorded in its `properties.rs`, and it
keeps one spelling per property.

**Gate:** `background-colour` suggests `background`, and
`border-radius` still parses. **Injection:** return no suggestion.

**Built 2026-11-23.** `ALIASES` (`crates/fulgurite-lss/src/lower.rs`)
became a table of `Alias::Use(property)` and `Alias::Missing(hint)`,
with Lumen's rows added: its four inset longhands, `inset` and its
blend mode, each as a `Missing` row because neither exists here, and its
`background-color` row, already present. Its `box-shadow` row was not
copied, as §6 item 3 says. An unknown name is matched by edit distance
against the properties and then the aliases, and an alias match gives
that alias's hint. Lumen's two tests are ported:
`every_alias_targets_a_known_property` and
`no_alias_shadows_a_real_property`. With no suggestion returned, the
gate and 7 of 36 refusal rows fail. With Lumen's `box-shadow` row copied
verbatim, both ported tests fail by name.

### Part B — the cascade

#### T62.5 — compound selectors

§2.1. **Gate:** `.value.pos` matches only a node with both classes;
`#card.wide` wins over `#card` by specificity; every existing sheet in
the repo cascades to identical `NodeState`s, compared before and after.
**Injection:** match a compound on any one of its parts, and the
both-classes case fails. **K62.1** is measured here.

**Built 2026-11-23** to `docs/lss-selectors-decision.md` §1 (O4, the
owner's Q1). `Selector::Complex(&Complex)` holds a compound; specificity
is a `u16` packing (ids, classes, kinds); `Stylesheet` is a type, not an
alias, whose `const fn new` refuses a sheet out of order and whose `sort`
puts one in order, which every host does with the sheet it is handed;
the cascade walks the sheet once per node. `include_lss!` and the reader
sort the rules and assert the order against the core's. What was
measured (`docs/results-lss.md`, "M62/T62.5"): **K62.1 fired on the first
build** (the 111-rule row ×1.17, from a per-rule class-skip test) and
holds after it was removed where it cannot fail (×0.78–0.90 on every
row); K4 +196 B on `firmware_interactive`; `just stack` unmoved, as §5
item 1 of the record predicted. Moving the call sites reordered three
tests' sheets by hand and the cascade bench's; the hosts sort what they
are given, and the firmware's sheet was already in order. Two findings: the gate "a compound
with an id part on a node that has the id" passed with the matcher
answering on the id alone, because its node had no class and the class
skip answered first (fixed with a `#card.narrow` node); and the
existing-sheets gate cannot see the sort's stability, because no sheet in
the repository has two rules of one specificity that set one field on one
node (the random-sheet test and `within_one_level_the_later_rule_wins`
see it).

#### T62.6 — combinators

§2.2. **Gate:** `#card > .row` does not match a `.row` nested two deep,
and `#card .row` does. **Injection:** treat `>` as descendant.
**K62.2** is measured here.

**Built 2026-11-23** to `docs/lss-selectors-decision.md` §2, option (a):
`Step::child` and `Step::descendant` to a `Complex`'s left, nearest first,
at most eight; the matcher walks right to left with backtracking, and
off a template's root onto the arena's owner, which `cascade_arenas` and
the lint are handed. `.lss` parses `>` and whitespace and checks every
step's names. Measured (`docs/results-lss.md`, "M62/T62.6"): **K62.2
×1.70** of 2 (the first shape read ×1.87, and two more read ×1.97 and
×1.98 before this one); K4 +460 B on
`firmware_interactive`, every byte of it the walk's, by the symbol
table; `just stack` gained the cascade line §5 item 1 of the record asked
for (616 B). The random-sheet reference's first tree had two levels, so a
greedy walk passed it; it has three now, and the dedicated backtracking
gate is red under that injection too.

#### T62.7 — `:state`

§2.3 and §2.4:

- `StateSet`;
- `Node::style_state` on the widgets that have state;
- the scoped re-cascade on a state change;
- `observe`'s strings derived from `style_state`.

**Gates:**

- A `:hovered` rule repaints on the hover frame and reverts on leave,
  with both strategies compared (`Everything` against `Boundaries`,
  M41's oracle judging the Boundaries leg).
- `:checked` follows a click.
- A toggle inside a wrapper widget reports its state.
- The agent's `toggled` and the cascade agree on every drivable
  widget.

**Injection:** skip the mark after a state re-cascade, and the
Boundaries leg paints the old colour. The oracle must name the node.
**K62.3** is measured here.

**T62.7a built 2026-11-23** to `docs/lss-selectors-decision.md` §3.3 as
amended at `a9682c4c` (`:hovered` is CSS's: the hit node and every
ancestor). `Simple::State(StateSet)`, a `style::Interaction` every `_with`
cascade entry takes, and `style::restyle_states`, which the driver runs
after its hover, press and focus marks: it re-cascades and marks only the
subtrees of nodes whose state changed and that a state rule's compound
names. `:pressed`, `:focused` and `:focus-visible` are the node only.
`.lss` parses `:name` in any compound, lowers v1's four, counts a state as
a class, and refuses the rest by name (the widget states until T62.7b,
`:disabled` and the others to M64); a state rule's names are checked
against the tree's own table alone. Measured (`docs/results-lss.md`,
"M62/T62.7a"): **K62.3 fired on the first build at ×2.00** — every
re-cascade asked each rule whether it needs repair, and the host re-walked
its sheet — and holds at **×1.32** after both moved to when the sheet is
built (`Patch::needs_repair` const, `SheetBuf` in the shell), so the
fallback was not taken; K62.1 ×0.97–0.99 of the parent; K62.2 ×1.79; K4
`firmware_interactive` `.text` −326 B, `.rodata` +28 B; K2 +78 ms of 100
(LOADED), no assertion added to either sheet; `just stack`'s chain line
616 → 648 B.

**T62.7b was not started with T62.7a** (2026-11-23), and nothing in T62.7a's numbers
forbids it: it is stopped on its size, not a budget. Three things make it
its own task. The matcher reads a table and seeds and never the tree, so
asking `Node::style_state` from inside the cascade puts the tree (or a
state lookup by index) into every cascade entry T62.7a just changed; the
query is a new seam, which ships with its second implementation and its
wrapper injection (plan §1 rule 6) across the toggles, `Collapsible`,
`Tree` and the choosers, each of whose `observe` strings must then derive
from it; and its last gate, the agent's `toggled` against the cascade on
every drivable widget, is a catalogue-wide drive. `NodeState` still has
no spare byte (88 of 88), so the record's no-storage design stands.

**T62.7b built 2026-11-23** to `docs/lss-selectors-decision.md` §3.3,
"Built (T62.7b)", which records where building moved the record. Four
widget states, not six: `:checked`, `:unchecked`, `:expanded` and
`:collapsed`, answered by `Node::style_state` on the toggles, a pressable
`Chip`, `Collapsible`, the choosers, `Select` and the pickers; `:selected`
and `:mixed` are refused to M64 (no main-table node has either), and
`Tree` does not answer (its states are its rows'). The cascade reads a
snapshot the host keeps (`style::WidgetStates`, lent through the
`Interaction`), never the tree, so no cascade entry takes one; the driver
asks every watched node after `update` and at the frame's end, and
re-cascades and marks only the subtrees whose answer changed. The agent's
`toggled` and `expanded` are published from the same answer, and
`ui.resolve` reports it as `styleState`. The record's slider claim was
wrong: a slider dragged off its track keeps the press latch and the capture
until the release. Measured (`docs/results-lss.md`, "M62/T62.7b"; LOADED):
K62.1 ×0.99–1.01 of the parent, K62.2 ×1.75, K4 `firmware_interactive`
`.text` +116 B and `.rodata` +52 B, K2 +46 ms of 100 on the showcase,
`just stack`'s chain line 648 → 656 B, `NodeState` and `Style` unchanged.
No kill fired.

## 4. Boundaries of this plan

- No new style properties or layout, paint or text capabilities: that
  is M63.
- No `:disabled`, `:readonly`, `:required`, `:invalid` or `:busy`
  (§2.3), no run-time classes, no `@media`, no transitions, no nested
  rules, no `!important`, no `calc()`. All of those are deferred to
  M64, and none is started before M62 and M63 are done (M63 §6).
- No compile-time cascade (M61 §4).

## 5. Kill rules

Written before anything is built. Timings go under `just bench-lock`,
eight runs a side.

- **K62.1:** `cascade_deep` with a sheet that uses no compound
  selector, combinator or state stays within its own run-to-run spread
  of the `7d58aad` baseline. If it does not, `matches` keeps a fast path
  for simple selectors, and that path is measured.
- **K62.2:** `cascade_deep` with a showcase-sized sheet using
  descendant combinators costs no more than 2× the same sheet with
  simple selectors. If it costs more, combinators are restricted to
  `>` (O(1) per candidate) and descendant stays deferred.
- **K62.3:** a hover frame with a `:hovered` colour rule costs no more
  than 1.5× the same hover with `hover-dim`, on the showcase, as whole
  pump time. If it costs more, colour-only state rules lower to the
  paint-time dims (§2.3).

## Appendix: task → gate → injection

| task | gate | injection |
|---|---|---|
| T62.1 | shorthand/longhand order resolves as in CSS | shorthand ignores a set longhand |
| T62.2 | functions against known values; errors at file:line:col | drop oklch's gamut clamp |
| T62.3 | `.lss` theme equals the shown palette (FULGURITE_SHOT) | swap two roles |
| T62.4 | a misspelling suggests the real name; aliases refused | return no suggestion |
| T62.5 | compound needs all parts; specificity tuple; old sheets identical | match on any one part |
| T62.6 | `>` is one level, space is any depth | treat `>` as descendant |
| T62.7 | `:hovered`/`:checked` repaint under both strategies; wrapper; agent agrees | skip the mark after a state re-cascade |

## 6. Re-checked 2026-10-12, against `95ac01f`

The plan was written at `7d58aad` and merged unchanged at `d74372f`.
Each claim in §1 and each name a task builds on was checked against the
code; the six findings below are corrections. The sections above are
left as written, so the record shows what changed.

1. **§1's property count is 23, not 18.** Five landed after `7d58aad`.
   `disabled` came from M57/A16, and `line-height` and `text-overflow`
   from M80 (T80.2, T80.3). `background-fill` came from M82/T82.3 and
   `transition-duration` from M86/T86.1. Each new value kind came with
   them (`Takes::Index`, `Overflow`, `Millis`, `Number`). T62.0's
   baselines therefore get recorded at the commit M62 starts from, not
   at `7d58aad`. K1 is unchanged.
2. **T62.4 is mostly built.** M61 already suggests property names by
   edit distance. It also keeps an `ALIASES` hint table in
   `crates/fulgurite-lss/src/lower.rs`, covering `gap`, `radius`,
   `background-color`, `shadow`, `margin` and `opacity`. Its errors are
   tested in `crates/fulgurite-lss/src/tests.rs`. What is left is
   extending that table from Lumen's CSS_ALIASES table.
3. **Adopting Lumen's table as-is would refuse `box-shadow`.** Lumen
   maps `box-shadow` → `shadow`, because its property is `shadow`.
   Here `box-shadow` is the property and `shadow` is the alias. Lumen's
   own `no_alias_shadows_a_real_property` test guards this case.
   T62.4 ports that test along with the table, and its gate adds:
   `box-shadow` still parses. **Injection:** copy Lumen's `box-shadow`
   row verbatim, and the ported test names it.
4. **`InputState` now has `pressed` as well as `capture`.** §1 named
   `capture` as the pressed node. T62.7 says which of the two
   `:pressed` reads, and why.
5. **`:disabled` now has a model, but stays deferred for a different
   reason.** `Style::disabled` (M57/A16) is a field the cascade writes
   itself. A `:disabled` selector would make the cascade match on its
   own output. So it needs a state source outside `Style` first, which
   is M64's (M63 §6.2). §2.3's "no widget models them yet" still holds
   for the other four states.
6. **Hover and press now blend over time, which K62.3 must account
   for.** Since M86/T86.1, the shade blends through
   `NodeState::pointer_mix` in `ops::shaded`, behind the core
   `transitions` feature. A `:hovered` colour rule resolved by
   re-cascade would snap where `hover-dim` blends. T62.7 decides
   whether state rules transition. K62.3's two arms build with the
   same `transitions` setting and say which.

Checked and unchanged: `Selector`'s four variants, `matches`, and the
`u8` specificity. Also `Patch.padding: Option<Edges>`, `cascade_subtree`,
`Host::restyle_subtree`, `Event::Action`, and `Palette::LIGHT`/`DARK`
with `Program::palette`. `StateSet`, `Node::style_state` and
`Palette::HIGH_CONTRAST` are still unbuilt, and still allow-listed as
promised names. The `cascade_deep` arm and `scripts/check_lss_parity.sh`
exist, and so does `/mnt/Utvikling-linux/Lumen/crates/lumen-style`.

## 7. Re-checked 2026-11-22, against `ea5dce3b`

Checked against the code at `ea5dce3b`, on branch `review-26ff183`,
which contains `main`. M91 (`docs/plan-review-fixes-26ff183.md`) and M92
(`docs/plan-goal-fixes-d06e7bec.md`) landed after §6. The cascade
(`crates/fulgurite/src/style.rs`), the `.lss` crate, `include_lss!`
(`crates/fulgurite-macros/src/lss.rs`) and the run-time reader
(`crates/fulgurite-shell/src/lss.rs`) were each read. The sections
above, §6 included, are left as written.

### 7.1 The prerequisites

1. **M91 Phase H on `main` before M62: holds.** Group 4 (Phases G and
   H) closed on `just ci-verify f08a4df`, and `f08a4df` is an ancestor
   of `main`. Phase H's three tasks are in the code: T91.42 (row-template
   names, `ARENA_NAMES`), T91.43 (a live `.lss` poll on a deadline) and
   T91.44 (negative padding refused, duplicate tokens refused, resolved
   paths in errors).
2. **There is a new prerequisite. M93 (`docs/plan-m92-cleanup.md`,
   T93.0–T93.3) is queued ahead of M62**, and AGENT.md says "M62 starts
   after it closes" (`ea5dce3b`). M93 touches no `.lss` or cascade code.
   Its T93.3 does change the `alloc` tier's firmware, though, so the
   firmware baselines of §7.2 item 4 are taken after M93 closes.
3. **M92's D4 makes API breaks free.** §2.1 keeps `Selector`'s four
   variants "so every existing sheet orders exactly as before". That
   was a compatibility constraint, and under D4 it no longer binds. Only
   the ordering claim still binds, and T62.5's gate tests it.
   `Selector` is not `#[non_exhaustive]` (T92.23 left it out), so a
   variant can be added or the enum replaced outright. Every match site
   is in this workspace: `matches`, `Selector::specificity`,
   `cascade_range`, the macro's emitter and tree check, and the run-time
   reader's `rule`.

### 7.2 §0 and the kill rules

4. **§0's first bullet states two different claims, and only one of
   them is K1.** M61's K1 is *parity*: an `include_lss!` sheet and the
   same sheet written by hand link byte-identical firmware
   (`scripts/check_lss_parity.sh`, still in `just firmware`). §0 and
   T62.1 also claim that a sheet without M62's features links the same
   firmware *as before M62*. K1 cannot see that claim, because both of
   its sides change together.
   - `matches` gaining a compound or chain arm grows every firmware
     that cascades, whatever its sheet uses, unless the linker can
     prove the arm dead. It cannot, because a sheet is data.
   - So each Part B task reads `just firmware-delta <parent>` on the
     `size` profile (M92's D15). It is judged by K4 (550 B per task)
     unless the task writes its own bound. This is M92 §1's rule that
     every change gets a kill rule, with K4 as the default.
   - Each Part B task also reads `just stack`. `cascade_range` already
     keeps 64 B of rule indices on the stack (`LOW_RULES`), and M85's
     lesson was that emitted or out-of-line code can add stack to every
     level.
5. **Every K62 baseline has moved, and K62.1's comparison point is a
   different loop.** M92/T92.63 (`6ee58339`, R-g-frame-9) rebuilt
   `cascade_range`, and its commit says it "moves M62's K62 baselines"
   (`docs/results-frame-cost.md`, "The cascade"). Three things changed:
   - a node without an id skips the `Id` level, unless the sheet holds
     an `Id("")`;
   - a node without classes skips the `Class` level;
   - the `Kind`, `Class` and `Any` rules are walked from a list of up
     to `LOW_RULES` indices.

   `cascade_deep` (2 `Kind` rules) went from 15,592.7 to 15,421.4 ns at
   the median, and the showcase-shaped arm from 48,596.1 to 18,626.8.
   Both were read under load (7.1 to 14.6). T62.0 records every K62
   baseline at the commit M62 starts from, after M93, on a quiet
   machine.
6. **K62.1 and K62.2's arms run on a tree that can no longer exhibit
   what they bound.** `benches --bin cascade` times `Ten10`, and
   `Ten10` carries no ids and no classes. Since T92.63 such a node
   skips the `Id` and `Class` levels outright. A compound or combinator
   rule whose subject has a class or an id part would then be skipped
   for every node, so the arm would time the skip, not the matcher. This
   is the "setup silently did not happen" shape. T62.0 builds the arm on
   a tree whose nodes carry ids and classes, at the showcase's density.
   It prints how many nodes each new rule matched, beside the timing, as
   the existing arm already prints for its `Kind` rules.
7. **K62.2's fallback is not O(1) as stated.** "Restricted to `>`
   (O(1) per candidate)" holds for a two-part chain only. A chain of k
   child steps is O(k), which is still bounded by the selector and not
   by the tree's depth. The kill rule still stands. Only its parenthesis
   is wrong.
8. **K2 has 30 ms of margin, not 56.** At M91/T91.42 the showcase's
   `include_lss!` added +70 ms against a bound of 100
   (`docs/results-lss.md`, "Re-measured for M91/T91.42"). M62 adds
   checks:
   - T62.5 adds one per part of a compound;
   - T62.6 adds whatever a combinator's tree check costs;
   - T62.7 adds a check per `:state` name.
   Each of T62.5–T62.7 re-measures K2 with `scripts/lss_build_cost.sh`
   under `just bench-lock`, 8 runs a side, as T91.42 did. T62.0 records
   the baseline at M62's starting commit, because the showcase has
   changed since `654b278`.
9. **The timings must follow the load rule (2026-11-21).** No K62 rule
   is a pre-commit gate, so wall-clock time is allowed. But `benches`'
   `bench` helper reads `Instant`, and T92.63 measured loaded. Each K62
   reading interleaves its two arms, as T92.63's did, and states the
   load. K62.3 is a whole-pump comparison and is the most exposed. It
   reads both arms on the thread's CPU clock, or it is not a reading.

### 7.3 Part A

10. **T62.1 — re-scope the representation; the behaviour holds.**
    - `Patch.padding` is still `Option<Edges>`, and `Patch::padding`
      still takes an `Edges`.
    - Four `Option<f32>` would grow every rule's `Patch` by about 12 B
      (20 B to 32 B for the field), so every firmware's `.rodata` would
      grow whether or not its sheet uses a longhand. T62.1's gate,
      "the firmware is byte-identical for sheets without longhands",
      could not hold. An `Edges` plus a four-bit mask of the sides set
      keeps the field near its present size, and composes in
      declaration order just as well. T62.1 measures both shapes with
      `just firmware-delta` and takes the smaller.
    - **Two M91 gates must be kept for the longhands.** R-lss-5
      (`220530f8`) refuses a negative padding at build time in
      `Takes::Edges`, so a longhand's value kind refuses it too. The
      shorthand's `.stderr` pin gets a longhand twin. The cascade's
      run-time repair (`Patch::needs_repair`, `repair_style`) must also
      see a longhand's non-finite value.
    - `scripts/check_lss_setters.sh` holds every `Patch` setter to an
      `.lss` declaration, so the four setters and the four properties
      land in one commit.
11. **T62.2 — holds, with one mechanism stale.**
    - `.lss` still has no colour function. `Value::Function` and
      `Unit::Percent` are parsed already, and R-lss-1 (`5e774447`)
      fixed the argument loop, so the parser needs no change. The work
      is lowering.
    - **"Reported as a warning in the macro's output" has no mechanism
      on the pinned toolchain.** The toolchain is stable 1.94, where a
      proc macro cannot emit a warning, because
      `proc_macro::Diagnostic` is unstable. T62.2 picks a way and pins
      it. One is to emit a call to a deprecated item whose note names
      the clamp, which rustc then reports. The other is to make an
      out-of-gamut value an error with the clamped value as its
      suggestion. The second fits M61's "errors at build time" better.
      The run-time reader prints its warning either way.
    - `include_lss!` takes `crate = path` since M92/T92.94
      (`5fd0aab7`). A lowered colour is a literal, so this needs no
      core path, but `fixtures/renamed-dep` should carry one colour
      function to hold that.
12. **T62.3 — holds, with three things to add.**
    - **Program-side selection exists now.** `Program::palette_by`
      (M92/T92.32) picks a palette from a key of the state every pump.
      A `@theme` block lowers to a `Palette` const that a
      `palette_by` function returns. T62.3 does not build its own
      selector.
    - **The page is not in the palette's path.** `Palette` has a
      `page` field, but the window clears with `Program::page` or
      `Program::page_by` (T92.94). A theme that sets `page` changes no
      cleared pixel unless T62.3 also hands it to `page_by`. The
      `FULGURITE_SHOT` gate compares a region that includes bare page,
      so this case is visible.
    - **The agent's names are a literal match.** `app.setPalette` in
      `crates/fulgurite-agent/src/lib.rs` accepts `"light"` and
      `"dark"` and lists them in `known`. A third theme, or an `.lss`
      theme by its own name, needs the host to publish its palettes by
      name. T62.3's gate cannot select "high-contrast" otherwise.
    - "M54's contrast helper" is `crates/fulgurite-shell/src/contrast.rs`
      (`luminance`, `text_contrast`). `Palette` has fifteen roles, and
      `scrim` is translucent, so the gate names the pairs it holds at
      ≥ 7:1. Not every role pair is a text pair.
    - `HIGH_CONTRAST` is still unbuilt, and still allow-listed.
13. **T62.4 — holds as §6 re-scoped it.** `ALIASES` is still the same
    six rows. Lumen's `properties.rs` still has its CSS_ALIASES table and
    `no_alias_shadows_a_real_property`. §6 item 3's `box-shadow` case
    stands. M63's T63.2 and T63.4 each delete a row, so the ported
    test must stay in `just test` until M63 is done.

### 7.4 Part B

14. **T62.5 — re-scope: the specificity tuple does not fit T92.63's
    loop.**
    - `cascade_range` orders rules by running one pass per level, with
      levels drawn from a `u8` bitmask built by
      `1 << r.selector.specificity()`.
    - It skips level 3 for a node without an id and level 2 for a node
      without classes.
    - It lists the rules with `specificity() < 3` in `LOW_RULES`.
    - All three assume that a rule's level is its only part. A tuple
      `(ids, classes + states, kinds)` has unboundedly many levels, and
      a compound `#card.wide` is both an id rule and a class rule.

    So T62.5 states, before it is built:
    - **how the order is computed.** Either the levels are the distinct
      tuples a sheet holds, sorted once per cascade, or `include_lss!`
      emits rules already stably sorted. The second does not cover a
      hand-written sheet.
    - **when a node may skip a rule.** A rule with an id part needs the
      node to have an id. A rule with a class part needs classes.
    - **what `LOW_RULES` lists** once "low" is no longer a level.

    T92.63's three injection tests in `tests/cascade_levels.rs` are kept
    and must stay red under their injections. The rewrite needs two more
    things:
    - an injection where a compound with an id part is skipped for a
      node that has the id, but whose other part fails;
    - K62.1 measured against item 5's new baseline.

    Three more things move with T62.5:
    - The gate's "identical `NodeState`s" means identical `Style`s. The
      cascade writes `Style`.
    - The run-time reader interns each string to `'static` with
      `intern`. A compound needs a `'static` slice too, which is one
      more leak per reload. The hostile-input test
      (`crates/fulgurite-lss/tests/hostile.rs`) and the shell's refusal
      parity (`tests/lss_parity.rs`) both gain compound cases.
    - `lint_sheet_deep` (`W1010`) calls `matches`, so a compound that
      matches nothing is reported for free. The compile-time tree check
      (`lss.rs`, which pairs `is_id` with a name) must check every
      id and class part. A kind part stays with `W1010`.
    - The refusal rows in `crates/fulgurite-lss/src/tests.rs`
      ("compound", "compound id") and the `.stderr` pin
      fail_compound become accepting tests (it is `pass_compound` since T62.5). They are not deleted.
      `scripts/check_derive_errors.sh` keeps the pin set honest.
15. **T62.6 — re-scope: a combinator cannot see past an arena.**
    `cascade_arenas` styles each arena with `cascade_with` over the
    arena's **own** table. So a `Repeat` or `List` row's `parent`
    chain ends at the row's root and never reaches the main table.
    Arenas nested in an arena's template are not styled at all (its own
    comment says so). Since M91/T91.42, `include_lss!` accepts a name
    that only a row template carries (`ARENA_NAMES`, `ArenaNames`). So
    `#card .row` with `.row` on a repeater row would compile and never
    match. T91.42 refused exactly that shape: a rule that styles
    nothing. T62.6 picks one of two answers:
    - pass the arena's ancestor chain into the arena cascade;
    - or refuse at build time a combinator whose subject is a template
      name. `ArenaNames` knows which names those are.

    Either way the gate adds a repeater case. The rest holds:
    - `NodeDesc::parent` is still a `u32` per node, so a chain walk
      stays in the table;
    - a scoped re-cascade (`cascade_subtree_with`) stays correct,
      because an ancestor's match reads only static fields.
16. **T62.7 — re-scope to main-table nodes for v1, or plan arenas
    explicitly.**
    - `InputState` has `hovered`, `pressed`, `capture`, `focus` and
      `focus_visible`, as §6 said. It also has `hover_inner` (M44/T44.8,
      an `Inner` of row and template node). So the pointer over a
      repeater row is the *virtualizer's* main-table index plus a row.
    - §2.4's host asks `style_state` by main-table index, and
      `cascade_subtree_with` re-cascades a main-table subtree. Neither
      reaches a `Repeat` row. A `Select` is a `Repeat` of rows
      (`crates/fulgurite-widgets/src/select.rs`), and the choosers
      paint their options as parts, so §2.3's `.row:selected` and
      `:hovered` on a list row are out of reach as written. T62.7
      either limits v1 to main-table nodes, and refuses a state rule on
      a template name at build time (as item 15 does), or plans an
      arena re-cascade keyed by `hover_inner`.
    - **The debug witness runs a full cascade on every call.**
      `cascade_subtree`'s rustdoc says debug builds compare the
      re-cascaded range against a full cascade. Hovering would then
      cost one full cascade per hover change in a debug build. The
      witness must also read the same state source as the scoped pass,
      or it reports every state rule as a divergence. K62.3 is read in
      release. The debug cost is printed, not judged.
    - `observe` is a core feature since M92/T92.23, and M35's observe
      walk is table-driven. So `style_state` must not be behind
      `observe`, and deriving the agent's `toggled` from it touches each
      widget's observe impl, not a central serialiser.
    - The widget set holds. `Toggle`, `Switch` and `Radio` are in
      `toggle.rs`, `Collapsible` is in `split.rs`, `Tree` is in
      `data.rs`, and `Chooser` is in `choose.rs`.
    - `:disabled` still has §6 item 5's problem, because `Style`'s
      `disabled` is still a field the cascade writes.
    - `StateSet` is still unbuilt, and still allow-listed.

### 7.5 Impacts on M63 (`docs/plan-style-capabilities.md`), not edited here

- **K63.2's cascade timings start from T92.63's loop.** If T62.5
  rebuilds the loop, they start from T62.5's. T63.0 records its
  baselines after M62 closes, not at `7d58aad` or `95ac01f`.
- **T63.2's margin longhands should take T62.1's shape** (an `Edges`
  with a mask, or four options), so that `Patch` has one representation
  for per-side values. They also need the same build-time refusal of
  negative values that R-lss-5 gave padding.
- **Every new `Patch` field is `.rodata` in every rule of every
  firmware**, separately from K63.1's `Style` RAM. `just firmware-delta`
  on the `size` profile (D15) reads it, with K4's 550 B as the default.
- **`Style` is still 84 B, and `crates/fulgurite/tests/cursor.rs`
  asserts it exactly**, at 172 B per node with `NodeState`'s 88. The
  iced roadmap's D4 lets both grow if each task prints the size against
  24 KB per 100 nodes, which leaves about 73 B per node. K63.1's ≤ 24 B
  fits, but every M63 task edits that exact assert.
- **T63.5 no longer depends on T62.2** if T63.0 drops it, as M63 §7
  item 4 allows. If it stays, as a fill table written in `.lss`, its
  stops use T62.2's colour functions.
- **`ALIASES`'s `margin` and `opacity` rows** are still present, so M63
  §7 item 5 stands, and the test T62.4 ports is what catches a row left
  behind.

### 7.6 Recommended order

M93 first. Then:

1. **T62.0**, with item 6's arms and item 5's and item 8's baselines.
2. **T62.4**, which is nearly built and has no cascade risk.
3. **T62.1**, which settles the per-side `Patch` shape M63 inherits.
4. **T62.2**, then **T62.3**. T62.3 is the only one that reaches the
   agent and the window, so its gate is the slowest to write.
5. **T62.5**, with item 14's level design written into the task first.
6. **T62.6**, after item 15's arena answer.
7. **T62.7**, after item 16's scope decision.

T62.7 is the largest. It is the one that may be split, with input
states on main-table nodes first and widget states second.

Checked and unchanged:
- `.lss` takes the same 23 properties as at §6;
- the parser still refuses compounds, combinators, `:state` and
  `@theme` by name;
- `Selector`'s four variants and `Patch.padding`;
- `cascade_subtree`, `Host::restyle_subtree` (now over every node
  carrying the id, `cascade_wid_with`, M46/T46.2) and `Event::Action`;
- `Palette::LIGHT`/`DARK` and `Program::palette`;
- the `transitions` feature and `NodeState::pointer_mix` (§6 item 6
  stands);
- `scripts/check_lss_parity.sh`, `scripts/lss_build_cost.sh`,
  `cascade_deep`, and `/mnt/Utvikling-linux/Lumen/crates/lumen-style`.
