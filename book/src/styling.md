# Styling

Styling is a cascade. You build a `Vec<Rule>` — in Rust, or in a `.lss`
file that becomes the same rules while your crate compiles (below) —
hand it to the host, and every node's `Style` is resolved once — **not
per frame**.

## Rule, Selector, Patch

A `Rule` is a `Selector` and a `Patch`:

```rust
# extern crate fulgurite;
# extern crate fulgurite_widgets;
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

fn main() {
    let sheet = vec![
        Rule::new(
            Selector::Kind("Card"),
            Patch::new().padding(Edges::all(16.0)).width(Length::FILL),
        ),
        Rule::new(Selector::Class("muted"), Patch::new().font_size(13.0)),
        Rule::new(Selector::Id("title"), Patch::new().font_weight(700.0)),
    ];
    assert_eq!(sheet.len(), 3);
}
```

A `Patch` is every `Style` field, each optional. **A field the rule does
not set leaves the cascaded value alone**, so rules compose instead of
overwriting: a
kind rule can set the padding and an id rule can set the weight, and both
survive.

Specificity decides who wins, highest first. It is CSS's: count the
ids, the classes and the kinds a selector names, and compare the three
counts in that order:

| selector | writes as | (ids, classes, kinds) |
|---|---|---|
| `Selector::Complex(..)` of `Id` and `Class` | `#card.wide` | (1, 1, 0) |
| `Selector::Id("save")` | `#save` | (1, 0, 0) |
| `Selector::Complex(..)` of `Kind` and `Class` | `button.primary` | (0, 1, 1) |
| `Selector::Class("row")` | `.row` | (0, 1, 0) |
| `Selector::Kind("label")` | `label` | (0, 0, 1) |
| `Selector::Any` | `*` | (0, 0, 0) |

Ties break on declaration order — later wins.

A **compound** is several parts that must all hold on one node, built
with `Complex::new`, a `const fn` that counts its parts once; its second
argument is the steps to its left, nearest ancestor first —
`Step::child(&[..])` for `>`, `Step::descendant(&[..])` for whitespace —
and is empty for a compound alone. **The
order is the sheet's**: a `Stylesheet` holds its rules in ascending
specificity, and the cascade applies them in that order. A host sorts
the sheet it is handed (stably, so ties keep their order); a sheet you
hand the cascade yourself goes through `Stylesheet::new`, which refuses
one out of order, at build time when it is a `const`:

```rust
# extern crate fulgurite;
use fulgurite::style::{Complex, Patch, Rule, Selector, Simple, Stylesheet};

const WIDE: Selector = Selector::Complex(&Complex::new(&[Simple::Id("card"), Simple::Class("wide")], &[]));

// Ascending: `#card` (1, 0, 0) before `#card.wide` (1, 1, 0).
const SHEET: Stylesheet = Stylesheet::new(&[
    Rule::new(Selector::Id("card"), Patch::new().font_size(20.0)),
    Rule::new(WIDE, Patch::new().font_size(30.0)),
]);

fn main() {
    assert!(WIDE.specificity() > Selector::Id("card").specificity());
    // The other order is refused, by index.
    let backwards = [SHEET[1], SHEET[0]];
    assert_eq!(Stylesheet::checked(&backwards), Err(1));
    // ...and a sheet whose order is not known is sorted into it.
    let mut sorted = backwards;
    assert_eq!(Stylesheet::sort(&mut sorted).rules(), SHEET.rules());
}
```

## Borders

A border is a `Patch` field like any other, and it cascades like any
other:

```text
Rule::new(
    Selector::Kind("textinput"),
    Patch::new().border_width(1).border_color_role(Role::Line),
)
```

Two things about it are worth knowing because they are choices, not
accidents.

**It is drawn *inside* the node's box.** A bordered control and an
unbordered one in the same row line up; adding a border never changes a
layout. That is the opposite of the focus ring, which is deliberately
drawn *outside* — a ring means "this has focus" and has to be visible
past the control's own edge.

**The width is a `u8`, in logical pixels.** A border wider than 255 px is
not a border, and `Style` is resolved per node — a byte here is a byte
times every node of every tree. What the border cost the embedded
profile is in `docs/results-embedded.md`, measured rather than estimated.

`border_color_role` follows the palette, so `Host::set_palette` re-resolves
it like any other role.

**A toggle's border follows its shape** (M104/T104.4): a radio's ring is
round and a switch's a pill, whatever `radius` says, because each is
stroked with the radius its body is filled with. It is drawn in both
states; a `:checked` rule with `border_width(0)` drops it when the control
is on.

## Opacity multiplies colours

`Patch::opacity(0.5)`, or `opacity: 0.5` (or `50%`) in a `.lss`, fades a
node **and everything under it**. It is applied by the node's *parent*:
every container paints a child through `ops::paint_child`, which wraps the
painter in a `display::Faded` when the child's opacity is below 1, and
that wrapper multiplies the alpha of every colour the subtree draws — the
node's own background, and every colour a widget picks in its own paint.
Nested opacities multiply: 0.5 inside 0.5 is a quarter.

Three things it is not, by design (`docs/plan-style-capabilities.md`
§2.1 and T63.4):

- **It is not a layer.** Overlapping children each blend at the reduced
  alpha, so a label over its card shows a little of the card through it,
  where CSS's opacity would show only the backdrop. A true layer needs an
  offscreen target in both renderers, which M64 deferred to a milestone of
  its own (`docs/plan-lss-parity.md` §4).
- **It does not change hit testing or the focus ring.** A node at
  `opacity: 0` is still clicked where it is, as in CSS, and the host's ring
  around it is drawn at full strength.
- **It does not fade a glass panel or a custom shader's own output**,
  which sample or produce pixels rather than draw a colour; a shader's
  fallback, which is ordinary commands, does fade.

**It is applied only when the application enables `fulgurite`'s
`opacity` feature**, which nothing turns on for you: checking every
child's opacity as it is painted cost a tree that sets none more than
this framework's 2% bound for a feature nobody uses
(`docs/results-style-capabilities.md` §8.2 owns the figures). Without it a host build keeps the value (the agent reports it) and
paints the node opaque, and the sheet lint reports the rule as doing
nothing; the firmware stores none. A popup inside
a faded subtree is faded in the overlay phase too: the deferral carries
the fade. An `Either`'s own node takes no opacity (it resolves no style of
its own); put it on the branch.

## A gradient behind a node: the fill table

A gradient is fifty-odd bytes and a `Style` is paid per node, so a rule
does not carry one: it names one, by index. The program hands the host a
table of `style::Fill`s, and `Patch::background_fill(n)` paints entry
`n - 1` under the node's background (`0`, the default, is none). An
entry's stops may name palette roles, so a fill themes the way a
`background_role` does — `Host::set_palette` re-resolves the table:

```rust
# extern crate fulgurite;
use fulgurite::display::{Color, GradShape, Stops};
use fulgurite::style::{Fields, Fill, Palette, Patch, Role};

const FILLS: [Fill; 1] = [Fill::new(
    Stops::two(Color(255, 255, 255, 255), Color(0, 0, 0, 255)),
    GradShape::Radial { center: [0.5, 0.5], radius: 1.0 },
)
.role(0, Role::Raised)];

# fn main() {
let rule = Patch::new().background(Color(0, 0, 0, 0)).background_fill(1);
assert!(rule.fields().contains(Fields::BACKGROUND_FILL));
// The role-named stop is whatever the palette calls `raised`.
assert_eq!(FILLS[0].resolve(&Palette::DARK).stops.color[0], Palette::DARK.raised);
assert_eq!(FILLS[0].resolve(&Palette::DARK).stops.color[1], Color(0, 0, 0, 255));
# }
```

The table goes on the program — `application(boot).fills(&FILLS)` — and
the showcase's Card demo is drawn this way:

```text
{{#include ../../examples/showcase/src/lib.rs:card_fill}}
```

**It paints under the background**, so a node with an opaque background
hides its fill; the card above sets its background transparent. Hover
and press shading act on the background, so a fill alone shows neither.
Every kind that draws a border through `ops::border` paints a fill (its
seed declares `Fields::BACKGROUND_FILL`); a `background_fill` rule on any
other kind is a `W1010` finding, and `scripts/check_fill_paint.sh` keeps
the two calls paired. The toggles are the exception (M104/T104.4): a
checkbox, a radio and a switch stroke their border in their own shape and
fill their body with their state's colour, so they read no fill. In `.lss` it is `background-fill: 1` — a bare number, not a
length — or, since M64, the name of an entry in the file's own table.
This one is `crates/fulgurite-shell/tests/lss_fills.lss`, which that
test holds field by field to a hand-written table:

```text
{{#include ../../crates/fulgurite-shell/tests/lss_fills.lss:fills}}
```

`include_lss_fills!("app.lss")` is that table as the `&'static [Fill]`
`Program::fills` takes, and `background-fill: hero` is its index. CSS's
two gradient functions, with what the renderer draws: an angle in `deg`
or `turn` or `to <side>` (`90deg` runs left to right, the default is `to
bottom`), a circle centred `at <x>% <y>%` out to the farthest corner, and
two to four stops, each a colour, a token or a palette role with an
optional position. A role stop keeps its role, so the fill follows the
palette as a role-named `background` does. A name the table lacks is a
build error. What a fill costs per node is in `docs/results-embedded.md`
(M82/T82.3).

## The one thing that will trip you: kind names are not spelled alike

`Selector::Kind` matches `Node::kind_name`, and it has **two
conventions**:

* **Built-in leaves are lowercase** — `label`, `button`, `fixed`,
  `spacer`.
* **Derived containers use the struct's own ident** — `Ui`, `Controls`,
  `Card`.

So `Selector::Kind("label")` and `Selector::Kind("Ui")` are both correct,
and `Selector::Kind("Label")` silently matches nothing. Nothing in the
type system tells you which you need. This was documented nowhere until
2026-09-02 (`docs/plan-review-fixes.md` F7.5).

## A rule that does nothing is reported

A host built with the `lint` feature lints every sheet it is given. A
rule is reported when its selector matches no node — `Kind("Label")`
above, or an id nothing carries — or when a field it sets is read by none
of the nodes it matches: a checkbox paints no text, so a `font_weight`
for one changes nothing. `Host::sheet_findings` returns them by rule
index, and the agent's `ui.lint` reports each as `W1010`.

**Behind a feature since M26/T26.18, and it used to be unconditional.**
The walk is O(rules × nodes), and its only consumer is the agent. It
cost 183 µs on a 27-rule sheet over 901 nodes when the feature gate was
decided, against the 66 µs the cascade costs over the same sheet
(`docs/results-frame-and-types.md` T26.0); asking for arenas once rather
than once per rule then made it 4.04× cheaper
(`docs/results-frame-and-types.md` T26.17, finding 10). A build with no
agent was paying it on every sheet swap for findings nothing could read.
Turn it on with
`fulgurite-shell`'s `lint` feature, which `fulgurite-winit`'s
`agent` feature already implies.

Which fields a kind reads is declared beside its kind name and **measured
rather than trusted**: `crates/fulgurite-widgets/tests/style_reads.rs`
renders every kind with and without each field and fails if a declared
mask disagrees with what the output did (`docs/results-appearance.md`).

## A rule may name a palette role instead of a colour

A `style::Palette` is the colours a theme is made of, named by role —
`page`, `surface`, `control`, `text`, `muted`, `accent`, `on_accent`,
`focus`, and since M57 `raised`, `border`, `track`, `placeholder`,
`scrim`, `danger` and `on_danger` — and the host holds one. A rule themes by naming a `style::Role`
where it would have named a colour:

```rust
# extern crate fulgurite;
# extern crate fulgurite_widgets;
use fulgurite::style::{Palette, Patch, Role, Rule, Selector};
use fulgurite::Color;

fn sheet() -> [Rule; 2] {
    [
        // Follows the palette: whatever it calls text.
        Rule::new(Selector::Kind("label"), Patch::new().color_role(Role::Text)),
        // Does not: a hairline is this colour under every palette.
        Rule::new(Selector::Id("hr"), Patch::new().background(Color(0xdf, 0xe4, 0xed, 0xff))),
    ]
}
# fn main() {
#     let s = sheet();
#     assert_eq!(s[0].patch.color_role, Some(Role::Text));
#     assert_eq!(Palette::DARK.get(Role::Text), Palette::DARK.text);
# }
```

**A widget's own colours are roles too** (M57/A8). A kind declares
them on its `Seed` with `with_roles`, and the cascade resolves them
against the host's palette before any rule applies. So a label is the
palette's `text`, a card its `raised`, a badge its `danger`, with no rule
in the sheet, and a rule that names a colour or a role still wins because
rules apply after. Until M57 the palette reached a widget only through a
rule, and every widget's defaults were light-palette literals. An
application had to restyle every kind for dark mode, and the showcase did
it for four (`docs/widget-audit.md` X6).
`fulgurite-widgets/tests/palette_defaults.rs` checks every kind in both
palettes: each colour it paints must be a role, and each pair it shows
must meet its bound. Colours that are *data*, such as a chart's series or
a colour picker's swatches, stay literal.

The cascade resolves a role into the node's `Style` — `color_role` into
`color`, `background_role` into `background` — so nothing on the frame
path knows roles exist. `Host::set_palette` re-runs the cascade over the
sheet the host kept, and marks the tree changed so a skipped subtree is
laid out again; a rule that named a value keeps its value. The lint
counts a role as the field it sets, so a `background_role` on a kind
that paints no background is reported like a `background` would be.

An application switches theme from its own state with
`Program::palette_by(key, palette)`: the palette is `palette(key(app))`,
asked at boot and in every frame after the handlers and bindings have
run, so a handler that flips a `dark` flag re-themes the frame its click
lands in. It is the palette's counterpart of `Program::style_by`, below.
The page colour the window clears to is not a role, so it has a key of
its own: `Program::page_by(key, page)`, asked at the same points, which
owes the whole surface when its answer changes. Give it the palette's
key, and the palette's own `page` role if that is the colour meant
(`.page_by(dark, |d| theme(d).page)`); without it `Program::page` is a
constant and a dark theme keeps a light page wherever no node paints.

A program that follows the desktop adds `Program::on_theme(hook)`: a
window posts `Event::Theme { dark }` when it opens, where the platform
says which theme it has, and whenever that changes, and the hook writes
it into the state both keys read. With no hook the event changes
nothing.

`examples/showcase` is written this way: `FULGURITE_PALETTE=dark just
showcase` starts it dark, and its `every_role_rule_follows_the_palette`
test checks every field a role decides against both palettes;
`chrome_text_meets_contrast` checks that every text colour its chrome
paints reads on its ground at WCAG AA in both
(`docs/plan-showcase-design.md` T56.3). What a role
cannot reach is a colour a widget keeps as its own field — a toggle's
`mark`, a text field's `caret_color` — and a pressed look that is more
than a shade; `docs/plan-appearance.md` T25.10 and T25.11 record why
those were left there.

**A palette is checked where it is painted.** The showcase's tests
measure every text run of the catalogue against the fill under it, from
the display list, under its light palette and the core's — 4.5:1 for
text, 3:1 in the tests that also cover the dark ones — and the values
that failed were changed rather than a role added
(`docs/results-a11y-platform.md` has them). The dark palettes do not yet
pass: the widgets' own defaults are light-theme values, which a
stylesheet has to re-colour.

## Ids and classes come from the tree

They are attributes on the field, not values set at runtime:

* `#[widget_id("save")]` — one stable author id per field. It is also
  the agent protocol's selector and the change journal's key, so it is
  worth spelling deliberately.
* `#[widget_class("row", "striped")]` — any number of classes.

Both are **declared in the type**, so the sheet compiler can check every
name a sheet uses. A class can still change at run time (M64): declare it
`dynamic` on a field whose widget carries the bits (`Label` and `Button`
hold a `classes: Classes`),

```text
{{#include ../../crates/fulgurite-shell/tests/lss_classes.rs:field}}
```

and write them from the application's state with `#[bind]`'s value form —
slot `k` is the `k`-th name in `dynamic(..)`:

```text
{{#include ../../crates/fulgurite-shell/tests/lss_classes.rs:bind}}
```

`.pos` then matches the label while its bit
is on, as a class: its specificity is a class's, and it takes its place in
the sheet's order. The host keeps what each node a rule names answered
beside its widget states, asks again every frame, and re-cascades only the
subtree of a node whose bit changed and some rule names, so a bit no rule
names costs nothing (`docs/results-lss-parity.md` §13). A container
derived with `StaticTree` carries them when it names the field that keeps
the bits, and that is how **a repeater's row** gets a class from its data
(M104): the row's bind writes them, and the row is styled by the rules
that name them, every node of it.

```text
{{#include ../../crates/fulgurite-shell/tests/repeat_classes.rs:row}}
```

With that row, `.selected > label` colours the label of the one row whose
data says selected. Only a template's root can carry one: an inner node of
a template is every row's. Swapping the whole sheet (`Program::style_by`, below) is
still the tool when much more than a class changes.

## A stylesheet as a file: `.lss`

A sheet can be written as a `.lss` file — CSS-shaped, and Lumen's format
cut down to what this cascade can apply — and **cost nothing at run time
that the same sheet written in Rust does not**. `include_lss!` reads the
file while your crate compiles and expands to the `Rule::new(..)` /
`Patch::new().setter(..)` a person would write, as a `const`: a firmware
linked with its sheet authored either way is byte-identical
(`docs/results-lss.md`, K1).

This is the tally's, `examples/counter-window/app.lss`:

```text
{{#include ../../examples/counter-window/app.lss:base}}
```

and the part that depends on the count's sign:

```text
{{#include ../../examples/counter-window/app.lss:sheet}}
```

On the Rust side, one `include_lss!` per sign — the tree type first, so
every `#id` and `.class` in the file is checked against it — and the
program keyed on the sign:

```text
{{#include ../../examples/counter-window/src/app.rs:lss}}
```

```text
{{#include ../../examples/counter-window/src/app.rs:program}}
```

What v1 accepts:

* **Selectors**: `#id`, `.class`, a kind word (spelled as above —
  `label`, `Page`), `*`, and comma lists of them; compounds, combinators
  and states since M62, below.
* **Declarations**, one per `Patch` setter: `width`, `height` (`12px`,
  `fixed(12px)`, `fill`, `fill(2)`, `flexible`, `flexible(n)`, `shrink`;
  a px length not negative, since layout would clamp one to 0),
  `padding` (one to four lengths, none negative, in CSS order),
  `padding-top`, `padding-right`, `padding-bottom`, `padding-left` (one
  side, composing with `padding` in declaration order, as in CSS:
  `padding: 8px; padding-left: 20px` leaves the left at 20),
  `min-width`, `max-width`, `min-height`, `max-height` (whole px, or
  `none`; they clamp the node's own box, and a minimum wins over a
  maximum), `aspect-ratio` (`16 / 9`, `1.5` or `auto`: an axis the node
  leaves to its content follows the other through it), `margin` and
  `margin-top`, `margin-right`, `margin-bottom`, `margin-left` (whole px
  from 0 to 255, composing as the padding longhands do: space the
  **parent** leaves around the node, which a derived `row`, `column`,
  `wrap`, `grid` or `stack` honours and any other container does not, so
  the sheet lint reports a margin there; honoured only when the
  application enables `fulgurite`'s `margin` feature, and reported by the
  lint as doing nothing when it does not), `spacing`, `align`,
  `justify-content` (`start`, `center`, `end`, `space-between`,
  `space-around` or `space-evenly`: where a derived `row` or `column` puts
  the space its children leave free, so it does nothing in a row with a
  `fill` child, which takes that space first, or in one that shrinks to its
  children), `row-gap` (whole px from 0 to 254: the gap between a `wrap`'s
  or `grid`'s lines, `spacing` by default; `spacing` stays the gap along a
  line, and `column-gap` is refused with a suggestion of it),
  `align-self` (`start`, `center`, `end` or `fill`: a child's own cross
  alignment in a derived `row`, `column` or `stack`, over its parent's
  `align`; read by the parent, like a margin, and honoured only when the
  application enables `fulgurite`'s `margin` feature, which also turns on
  margins: the sheet lint reports it as doing nothing otherwise),
  `overflow` (`visible` or `clip`: whether a derived container clips its
  children to its box, in paint, in hit testing, for the audit's `W1003`
  and for the agent's damage alike; a hand-written container such as a
  `ScrollView` or a `Pin` keeps its own answer, and the lint reports the
  rule there; a rectangle whatever the radius),
  `visible`, `disabled`, `cursor`,
  `focus-ring`, `color`, `background`, `border-width`, `border-color`,
  `border-radius`, `font-size` (not negative, nor is `spacing`: the core
  would repair either), `font-weight` (from 1 to 1000), `box-shadow` (one length,
  the blur, dropped below the box as every shadow is by default; or CSS's
  `<x> <y> <blur> <colour>`, the offset in whole px from -127 to 127 and
  the colour optional; `none`; CSS's fourth length, the spread, is
  refused, because the blur is what this renderer spreads; **one
  property, replaced whole**, as CSS's is: a form writes the drop and the
  default colour for what it omits, so `box-shadow: 24px` after
  `0px 8px 16px red` keeps neither the offset nor the red, M100/T100.32;
  in Rust, `Patch::box_shadow`), `hover-dim`,
  `pressed-dim` (from 0 to 1, which the core clamps to), `line-height` (a
  bare ratio, `1.5`, from 1/16 to 255/16, what the cascade's byte of
  sixteenths holds; M97/T97.24 refuses a number outside each range rather
  than letting the core clamp it), `text-overflow`
  (`wrap`, `clip` or `ellipsis`), `text-align` (`start`, `center` or
  `end`: each line of a `Label`'s text placed across its box by its own
  ink, so a wrapped label's lines are each centred; `left`, `right` and
  `justify` are refused; a right-to-left locale swaps `start` and `end`
  through `i18n::mirror_styles`; read by `Label` and, since M104/T104.3, by
  `Button`, whose label is centred unless a rule says otherwise; the sheet
  lint reports it on an editable or selectable text, whose caret is placed
  from the line's start), `text-decoration` (`none`, `underline` or
  `line-through`: a line under or through each line of a `Label`'s ink, at
  the face's own position and thickness, drawn by the renderer; the box
  does not change, so a restyle measures nothing again; read by `Label`
  alone), `background-fill` (a fill table index,
  a bare number, `1`, or an `@fills` entry's name), `transition-duration` (how long the hover and
  press shade would take to move, in `ms` or `s`, a multiple of 10 ms up to
  `2550ms`; `0ms`, the default, is instant; `0.15s` is `150ms`; it is
  accepted and stored, but nothing animates the shade yet, because the
  host's half of transitions was measured too costly and not built,
  `docs/results-lss-parity.md` §18), `opacity` (a number from 0 to 1 or a
  percentage, `0.5` or `50%`, outside that range an error; it fades the
  node and its subtree, and only when the application enables
  `fulgurite`'s `opacity` feature, see "Opacity multiplies colours" above). A setter added to `Patch` without a declaration here
  fails `just static`.
* **Colours**: `#rrggbb`, `#rrggbbaa`, and the functions `rgb()` and
  `rgba()` (0 to 255 or a percentage), `oklch(L C H)` and
  `color(srgb | srgb-linear | display-p3 ..)`, each in CSS's two
  spellings, `rgb(255 0 0 / 50%)` and `rgba(255, 0, 0, 0.5)`. A function
  is evaluated while the sheet compiles, so it costs what a hex colour
  costs. A colour outside sRGB is an error that names the nearest one
  inside it, and is never clamped in silence.
* **`calc(..)`** (M64), anywhere a number is: `calc(2px + 3 * 4px)`,
  `calc($gap * 2)`, `calc(0.1s + 50ms)`, with CSS's precedence and
  parentheses, evaluated while the sheet compiles, so it costs what the
  number it stands for costs. `+` and `-` join like with like, one side of
  `*` and the right of `/` are bare numbers, and a `%` is refused: of a
  length it would be a share of the parent's laid-out size, which a sheet
  lowered before layout cannot know. `s` and `turn` are read as `ms` and
  `deg`.
* **`@tokens { name: value; }`**, used as `$name`.
* **Palette roles as tokens**: `$page`, `$surface`, `$control`, `$text`,
  `$muted`, `$accent`, `$on-accent`, `$focus`, `$raised`, `$border`,
  `$track`, `$placeholder`, `$scrim`, `$danger`, `$on-danger` — every
  `Role`, held to the enum by `tools/source-index/tests/lss_setters.rs` — lower to the `*_role`
  setters, so the colour follows the palette as `Patch::color_role` does.
  A `@tokens` name may not shadow one — it would silently stop following
  the palette — which is why the tally's `page` token is `ground`.
* **`@sheet name { rules }`** — not CSS. A named block, chosen by
  `include_lss!(Tree, "app.lss", name)`: the top-level rules, then the
  block's. It stood in for run-time classes until M64 built them (above);
  it is still the tool when much more than a class changes.

**A mistake is a build error at the file's line and column**, not a
finding at run time:

```text
error: app.lss:3:5: unknown property `colour`; did you mean `color`?
error: app.lss:1:1: `:hover` is not a state; did you mean `:hovered`? v1's states are ...
error[E0080]: evaluation panicked: app.lss:2:1: `#titel` names no node -- there is no `#[widget_id("titel")]` in `Ui` ...
```

A CSS name `.lss` spells differently is refused with the spelling it
wants, never accepted: `gap` suggests `spacing`, `background-color`
suggests `background`, and a misspelling of one of those is followed to
the same place (`background-colour` suggests `background`). A CSS name
`.lss` has no property for says so, and why: `left` that a node is
placed by its parent, `display` and `flex-direction` that the axis is the
derive's, `z-index` that paint order is tree order, `transform` that
there is no offscreen layer, `font-family` that there is one family,
`border-top` that there is one border. One spelling per property is the
point.

**`@theme light | dark | high-contrast { role: colour; }`** (M62) sets
palette roles over the core palette of that name.
`include_lss_theme!("app.lss", "dark")` is that palette as a `const`.
A theme can have a name of the program's own, and then says what it
starts from: `@theme ocean extends dark { accent: #0f8ba0; }`. The base
is a core palette or a theme defined above it in the same file, whose
roles apply first, so themes chain. If the file defines `@theme dark`,
`extends dark` means that theme rather than the core one. A custom name
without `extends`, a base defined further down, and `extends` on a core
name are all build errors.
`selection` (M64) is the role a `TextInput`, `TextArea` or `Selectable`
highlights a selection in when the widget sets no `selection_color` of its
own: `@theme light { selection: #2f6bff40; }`. It is a palette's, not a
node's, so `selection-color` as a property is refused with that hint.
A program hands its themes to `Program::palettes`, which makes them the
names the agent's `app.setPalette` selects, and to `Program::palette`
or `palette_by`. A theme's `page` reaches the cleared pixels only under
`Program::page_from_palette`, because the window clears with the
program's page, which is no role.

**A compound** (`#card.wide`, `button.primary`) and **a combinator**
(`#card > .row`, a child; `#card .row`, any descendant) are accepted
since M62: each `#id` and `.class` part of every compound is checked
against the tree, and a selector whose parts never meet is `W1010`'s.
A chain crosses into a `Repeat`'s or a `List`'s rows — `#list > Row`
styles every row, since a template's root hangs from the repeater — and
counts every compound in its specificity, as CSS does. At most eight
combinators, because the matcher recurses once per step. There is no
sibling combinator. `include_lss!` emits the rules sorted into the
cascade's order.

**A rule may nest rules** (M64), as CSS nesting does. This sheet,
`crates/fulgurite-macros/tests/ui-lss/pass_nested.lss`,

```text
{{#include ../../crates/fulgurite-macros/tests/ui-lss/pass_nested.lss:nested}}
```

is these rules, in this order, which `pass_nested.rs` asserts while it
compiles:

```text
{{#include ../../crates/fulgurite-macros/tests/ui-lss/pass_nested_flat.lss:flat}}
```

`&` stands for the enclosing rule's
selector and joins what is glued to it to that selector's last compound;
a selector without one is a descendant, and one starting with `>` a
child. The parser writes the rules out before anything else reads the
sheet, so a nested sheet costs exactly what the same sheet written out
costs. Rules nest at most eight deep, `&` only starts a nested selector,
and an `&` at the top level, where there is nothing to stand for, is an
error.

**`!important`** (M64) after a value puts that declaration above every
declaration without it: `.loud { color: $danger !important; }` beats a
later `#title.loud { color: $text; }`. Among important declarations,
specificity and source order decide, as they do among the rest. The
sheet compiler moves each important declaration into a rule of its own,
placed after every ordinary rule; the declarations beside it keep their
rule and its place. A sheet is put in order once, when it is built, so
an important rule costs the cascade what any rule costs, and a sheet
without one cascades exactly as it did (`docs/results-lss-parity.md`
§10).

**A state** — `:hovered`, `:pressed`, `:focused`, `:focus-visible` — is a
part of a compound since M62/T62.7a, in the subject or in a step, and
counts as a class: `#card:hovered .title` recolours the titles while the
pointer is anywhere inside `#card`, because `:hovered` is the node under
the pointer and every ancestor of it, as CSS's `:hover` is. `:pressed`,
`:focused` and `:focus-visible` are the node alone. When the pointer, the
press or the focus moves, the host re-cascades only the subtrees of the
nodes whose state changed and that some state rule names, and marks them
(`docs/results-lss.md`, "M62/T62.7a", owns what that costs). A state rule
reaches main-table nodes only: a `Repeat`'s or a `List`'s rows share one
style, so a state rule naming only a row template is a build error, and
one whose subject is a kind that only a template carries is `W1010`'s.
`hover-dim` and `pressed-dim` still shade at paint time, for free.

**A row's state** (M64) is the one exception: `:hovered` and `:selected`
on a `Repeat`'s row template's *root* — a class on the row struct,
`#[widget_class("row")]`, or its kind — give every row a look in that
state, and only colours (`.row` is such a root in
`crates/fulgurite-macros/tests/ui-lss/pass_row_states.lss`):

```text
{{#include ../../crates/fulgurite-macros/tests/ui-lss/pass_row_states.lss:rows}}
```

`background`, `color` and `border-color` are all such a rule may set,
because a row's look is resolved once for its template and painted into
the one row that is hovered or chosen; nothing else of a row's style is
per row, so any other declaration in it is a build error that says so.
The repeater's own row under the pointer and its `current` are the two
states (a `Select`'s rows are `selectrow`, its `current` the chosen
option), the look replaces the faint tint the repeater draws without one,
and a row state stands in the subject, beside no state but the other
row state (`.row:hovered:selected` is a row that is both).
A more specific rule that names no state still wins, as anywhere in the
cascade; a palette role follows the palette. The choosers draw their
options in one widget, so they have no row to name, and keep their own
tints (`docs/lss-selectors-decision.md` §7; `docs/results-lss-parity.md`
§19 owns what it costs).

**A widget state** — `:checked`, `:unchecked`, `:expanded`, `:collapsed` —
is a state the widget answers for itself, since M62/T62.7b: a checkbox,
switch, radio or pressable chip is checked or unchecked, and a
`Collapsible`, a chooser, a `Select` or a picker is expanded while its list
is open. `#prefs:expanded .hint` shows the hints only while the section is
open. The host keeps a snapshot of the nodes some widget-state rule names
and what each answered, the cascade reads that and never the tree, and
each frame re-cascades only the subtrees of the named nodes whose answer
changed. The agent's `toggled` and `expanded` come from the same answer.
`:mixed` is refused: no widget models it. `:selected` is a row's, above.

**`:readonly`** (M64) is a widget state too: a `TextInput` whose
`read_only` is set answers it, and publishes the agent's `readOnly` from
the same answer — a pick list's trigger is one. **`:disabled`** (M64) is
the node's own `disabled`, as the rules that do not name `:disabled`
resolved it: `#form:collapsed .go { disabled: true; }` disables the button
and `.go:disabled { background: $track; }` then greys it, on the same
frame, because the cascade resolves `disabled` first and applies the
`:disabled` rules second, each in its place in the sheet's order. So a
`:disabled` rule may not set `disabled` — it would decide its own match —
and `:disabled` stands in a selector's subject only (`#card:disabled .x`
is an error: an ancestor's `disabled` is not resolved when `.x` is). A
sheet without a `:disabled` rule pays nothing for it
(`docs/results-lss-parity.md` §11).

**`@media`** (M64) adds rules while the window matches a query. These are
`crates/fulgurite-shell/tests/lss_media.lss`'s, which that test crosses
under both invalidation strategies:

```text
{{#include ../../crates/fulgurite-shell/tests/lss_media.lss:media}}
```

A query is conditions in parentheses joined by `and`, each an inclusive
bound on the window's logical `width` or `height` (`min-`, `max-`, or
exact), its `resolution` (the scale, in `dppx` or `x`), or
`prefers-color-scheme` (the desktop's theme as the last theme event said);
a comma lists queries, any of which may match. `include_lss_media!(Tree,
"app.lss")` is the file's blocks for `Program::media`, beside
`include_lss!`'s rules for `Program::style`; a block inside `@sheet` is
that sheet's. The host composes the rules of the blocks that match with
the sheet into one sorted sheet — a media rule wins a tie of specificity,
and loses to a more specific top-level rule — and does so **only when the
set that matches changes**: a resize that crosses no breakpoint cascades
nothing and allocates nothing (`docs/results-lss-parity.md` §12). There is
no pointer or platform query, because a build knows its platform and `cfg`
says so; CSS's range syntax (`width > 600px`), media types, `not`, `only`
and a nested `@media` are each refused by name. A live window re-reads its
top-level rules from the file, and, for a program that gave its blocks with
`Program::media_lss` (and its fill table with `Program::fills_lss`), those
too; blocks given with `Program::media` are kept as built.

Everything else Lumen's grammar has is **refused with its own message,
not ignored**: a sheet that silently dropped a rule would be worse than
no sheet. So are a bare `#`, which names no node, and a `/*` never
closed, which would hide every rule after it (M97/T97.24). After M64 that is, each with the reason its error gives
(`docs/plan-lss-parity.md` §7 is the table):

* `display`, `flex-direction`, `flex-wrap`, `grid-template-*`,
  `grid-row`, `grid-column` — a container's axis is its derive's
  (`#[widget(row)]` and the rest), because the tree's shape is a type;
* `position`, `inset`, `left` and its siblings, and `z-index` — a node is
  placed by its parent, and paint order is tree order;
* `flex-shrink` and a length in `%` — a derived row lays each child out
  once (`flexible` and the limits are the tools); `flex-grow` is a
  length's `fill(n)` and `flex-basis` is `width`;
* `transform`, `filter`, `backdrop-filter`, a blend mode, and an
  opacity that is a layer — there is no offscreen layer (`Glass` is the
  backdrop filter);
* `font-family`, `font-style`, `letter-spacing` and font features — one
  family, and weight as the only typographic axis;
* `border-top` and the other sides — one border;
* `transition`, `transition-property`, `animation` and `@keyframes` —
  `transition-duration` alone, which nothing animates yet;
* `:mixed`, `:required`, `:invalid` and `:busy` — no widget models them;
* container queries, and `pointer` or platform media queries — `@media`
  asks the window, and `cfg` the build;
* the sibling combinators.

**Names in a row template count.** A `Repeat`'s or a `List`'s rows are
styled from their template, so `#cell` on a field of `Repeat<Row, S>`'s
`Row` is accepted: every widget publishes the names of the row templates
beneath it (`Widget::ARENA_NAMES`, required on every implementation).
**A `Dyn`'s content is not**, because its type is erased at compile time:
a name only it carries is a build error, and a kind selector reaches it.

**Kinds are not checked at compile time.** A node's kind is a run-time
method, not a table entry, so `Label { .. }` — the wrong case, as above —
compiles, and the `W1010` lint names it when the sheet is applied.

**In a debug window the file is live.** `Program::style_lss` and
`Program::style_lss_by` take the compiled sheet *and* the file's path; a
debug build (or one with `fulgurite-winit/reload`) reads the file
instead, and again whenever it is saved, so a colour change needs no
rebuild. An idle window checks the file four times a second, so a save
shows without moving the pointer (`docs/results-frame-cost.md`, the
live `.lss` section). A file that does not lower draws with the compiled sheet and
prints why. A release window without `reload` links none of the reader
(`docs/results-lss.md`, K3), and an edited `.lss` rebuilds the crate that
includes it.

## A worked stylesheet

This is the whole sheet from `examples/counter`, unedited:

```rust
# extern crate fulgurite;
# extern crate fulgurite_widgets;
# use fulgurite::prelude::*;
# use fulgurite_widgets::prelude::*;
{{#include ../../examples/counter/src/main.rs:style}}
# fn main() { assert_eq!(stylesheet().len(), 2); }
```

Two rules, matching two container *kinds* by their struct names. The
second is doing real work: `Length::FILL` on the control row is what
gives the `Spacer` inside it something to divide, which is how the two
buttons get pushed apart. Styling and layout are not separate systems —
`width` is a `Style` field.

## When the cascade runs

Once, when the sheet or the tree's shape changes — `Host::new` and
`Host::set_stylesheet` — and not on the frame path. That is only sound
because a node's kind and its defaults depend on the *type* alone and
never on instance state, so a resolved `Style` cannot go stale while the
sheet and the table are unchanged.

Since M24 that is enforced rather than asked for. Both facts live in a
`style::Seed`, one per node, in a const `Widget::SEEDS` array spliced
the way `SUB_TABLE` is; `Node::kind_name` and `Node::defaults` forward
to the type-level halves. The rule used to be prose on
`Node::defaults`, and prose could not reach the case that mattered — a
*hidden* subtree has no instance to ask, so an `Option` that was `None`
or an inactive enum variant cascaded from its container's kind and
defaults instead of its own (`docs/plan-select.md` §1).

Off-table constructs — `Repeat`, `List`, `Either`, `Dyn` — keep their
instances in an `Arena`, and the sheet reaches inside them by *template*
(`cascade_deep`). One consequence to plan around: **per-instance styling
does not exist.** Row 7 of a `Repeat` cannot be styled differently from
row 6 by selector; if rows must differ, the difference belongs in what
they contain. The one exception is a row's hovered and selected colours
(M64, above), which are looks resolved once for the template and painted
into the one row in that state, not styles.

## What a `Style` costs

Every field on `Style` is paid per node, in every tree, and the M15
gating policy treats that as a budget rather than an afterthought:
`focus_ring` is a `u8` because as an `f32` it pushed the struct over a
size boundary, and `cursor` is free only because it fits in the tail
padding. M64 spent the last two bytes of that padding on a container's
`justify-content`, `align-self` and `overflow` and a flow's `row-gap`,
host-only, so a firmware's `Style` stores none of them
(`docs/results-lss-parity.md` §14 has the sizes). `crates/fulgurite/tests/cursor.rs` is where that budget is
asserted. If you are adding a property, that test is the gate you have to
argue with.
