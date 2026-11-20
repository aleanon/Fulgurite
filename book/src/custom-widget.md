# Writing your own widget

Two traits, and the split between them is the first thing to understand.

## `Widget` and `Node` are two halves of one thing

**`Widget`** carries the compile-time facts — `NODE_COUNT`, `DEPTH`,
`SUB_TABLE` — which is exactly what a trait object cannot have.

**`Node`** carries the methods and is object-safe, so a container can
reach a child as `&mut dyn Node`.

Every widget implements both. The practical consequence, and the first
thing most people hit: calling `.node(i)`, `.layout(..)` or `.defaults()`
needs `Node` in scope. The prelude brings it in.

This chapter builds two widgets, a leaf and a container, and both are
real: they live in `fixtures/widget-ext`, a crate outside the framework
that depends on it the way yours will, and every block below is that
crate's source, compiled again here against the book's own build.

## A leaf, whole

A meter: a level between 0 and 1, drawn as a bar. These are the imports
a leaf needs, and nothing in them is hidden from rustdoc:

```rust
# extern crate fulgurite;
# extern crate fulgurite_shell;
{{#include ../../fixtures/widget-ext/src/lib.rs:imports}}

{{#include ../../fixtures/widget-ext/src/lib.rs:widget}}

{{#include ../../fixtures/widget-ext/src/lib.rs:node}}

{{#include ../../fixtures/widget-ext/src/lib.rs:handlers}}

// Placed in a derived tree like any widget the framework ships.
fn main() {
    use fulgurite::prelude::*;
    use fulgurite::display::Cmd;

    #[derive(StaticTree, Default)]
    #[widget(column)]
    struct Ui {
        level: Meter,
    }

    #[derive(fulgurite::App, Default)]
    struct Demo {
        #[tree]
        ui: Ui,
    }

    let mut host: fulgurite_shell::Host<Demo> = fulgurite_shell::Host::new(Demo::default(), 200, 40);
    host.app.ui.level.level = 0.5;
    host.pump();

    // Node 0 is the column, node 1 the meter: laid out at its natural
    // size, and painted as one bar half as wide.
    let bar = host.states[1];
    assert_eq!((bar.size.w, bar.size.h), (120.0, 8.0));
    let drawn = host.list.cmds.iter().any(|c| matches!(c, Cmd::Rect { rect, .. } if rect[2] - rect[0] == 60.0));
    assert!(drawn, "the meter painted no bar");
}
```

That is three impls, and each is there for a reason the compiler will
give you if you leave it out.

**`impl Widget`** is the half a trait object cannot carry: seven
constants, none with a default, and `type_defaults`, whose default is
`Style::default()`. `NODE_COUNT`, `DEPTH`, `IS_RIGID` and `SUB_TABLE`
are what a container splices into its own table; `KIND`, `SEEDS` and
`ARENA_NAMES` are what the cascade and the stylesheet checks read. They
are on the type because none of them may depend on an instance
([the four type-level items](#and-the-four-type-level-items), below).

**`impl Node`** is the half that runs. A leaf writes two methods:

- `layout` answers a size for the limits it is offered. `resolve_self`
  applies the node's own `width` and `height` to its natural size, and
  `record_painted` stores the box **and stamps the resolved paint
  attributes into `NodeState`**, which is where `paint` reads its
  colour from: `paint` and `hit` get no `&[Style]`
  ([Where state lives](./state-lives.md)).
- `paint` emits commands into a `&mut dyn Painter`. It describes what
  to draw and never names where it goes: a desktop host collects a
  display list, and a host with no allocator implements `Painter` on a
  rasteriser and builds no list at all.

`leaf_common!(Meter, 0, nohit)` writes the rest of what every leaf
answers the same way: `place`, `hit`, `kind_name`, `defaults`, `node`,
`node_mut` and the required `node_count`. Its third argument is `nohit`
for a leaf that is never a press target; leave it out and `hit` is a
bounds test. A leaf that caches a measurement (a text widget) keys the
cache on a `MeasureKey`, which is the measurer, the limits and the
style fields that change a text box.

Both `layout` and `place` take `&mut self`. Each node is visited once
per pass, so exclusive access is free, and it lets a stateful widget (a
repeater's window, a measurement cache) change without interior
mutability.

**`impl Handlers<S>`** is what the chapter's first version left out
and the derive asks of every field: "which function runs when node
`sel` is activated?". A widget with nothing to press answers `None` for
every application type `S`. Without the impl, placing the widget in a
tree that has an application is E0277, at the `#[tree]` field, which
names the trait and not the cause.

### A leaf with something to press

Give it a public field named for the event, holding an `Option`:

```rust
# extern crate fulgurite;
# use fulgurite::event::{EventCtx, Handlers, NodeSel};
pub struct Knob<S: 'static> {
    pub level: f32,
    /// Run when the knob is pressed. `None` until the application wires it.
    pub on_press: Option<fn(&mut S, &EventCtx)>,
}

impl<S: 'static> Handlers<S> for Knob<S> {
    fn handler(&self, _sel: NodeSel) -> Option<fn(&mut S, &EventCtx)> {
        self.on_press
    }
}

# fn main() {
struct Mixer { muted: bool }
let mut knob = Knob::<Mixer> { level: 0.3, on_press: None };
assert!(knob.handler(NodeSel { i: 0, inner: None }).is_none(), "unwired: a press is not consumed");
knob.on_press = Some(|m: &mut Mixer, _: &EventCtx| m.muted = true);
let run = knob.handler(NodeSel { i: 0, inner: None }).expect("wired");
let mut m = Mixer { muted: false };
run(&mut m, &EventCtx::at(0));
assert!(m.muted);
# }
```

That is the one wiring convention in the widget crate (M92/T92.99): a
field `on_` and the event, of type `Option<fn(&mut S, &EventCtx)>`, and
no constructor takes a handler. An `Option` needs no placeholder, a
press on an unwired control is not consumed, and the unwired state can
be reported: a control that cannot do its job without its handler says
which field is `None` in `NodeStats::unwired`, and the agent's lint
names it as `W1014` ([The agent protocol](./agent.md)). Such a leaf's
`hit` must answer the press, so it leaves `nohit` out of `leaf_common!`,
and its table entry carries `NodeDesc::FOCUSABLE` if Tab should reach
it.

Two more conventions keep a third-party widget reading like the rest:
a widget that holds text reads it with `as_str()` and writes it with
`set_str` or `set`, each answering whether the text changed; and a
widget that keeps entries in an array makes the capacity part of its
type (`Tabs<4>`), counts what it could not hold, and reports it as
`NodeStats::dropped`, which the lint names as `W1013`. A capacity never
has a default.

## What it says to a screen reader, and to the agent

`Node::observe`, `Node::probe` and `Node::stats` are on the trait only
when the *core* is built with `a11y` or `observe`. A `cfg` in your
crate tests your crate's features, not the core's, so write the
overrides inside the two macros that are decided where the feature
lives, as the meter does: `fulgurite::a11y_items!` for the
accessibility entry, `fulgurite::observe_items!` for the audit. The
meter's crate has no `a11y` or `observe` feature of its own; in a graph
where anything turned the core's feature on, it speaks, and in a
firmware graph it carries neither method
(`scripts/check_feature_seam.sh` builds it both ways).

Inside `a11y_items!`, name accesskit as `fulgurite::observe::accesskit`
and `Vec` as `fulgurite::observe::ObsVec`: your crate then needs neither
as a dependency, and may be `no_std`. A control with no text of its own
stores its accessible name as a `fulgurite::widget::SpokenName`, which
is a string where the core has `a11y` and zero bytes where it has not,
so the field is one type in every build.

`fulgurite::node_count!()` is the one line every hand-written `impl
Node` needs besides its own methods: it answers the type's `NODE_COUNT`
and is required in every build, so an impl without it is refused the
same way whichever features the graph has turned on. `leaf_common!`
and the derive emit it.

## A container, whole

A frame: one child, inset, inside a border. A container with several
children along an axis is what `#[derive(StaticTree)]` is for; write
one by hand when it holds **one** child and lays it out its own way.
Every wrapper in `fulgurite-widgets` is this shape.

```rust
# extern crate fulgurite;
# extern crate fulgurite_shell;
# extern crate fulgurite_widgets;
{{#include ../../fixtures/widget-ext/src/framed.rs:imports}}

{{#include ../../fixtures/widget-ext/src/framed.rs:type}}

{{#include ../../fixtures/widget-ext/src/framed.rs:tables}}

{{#include ../../fixtures/widget-ext/src/framed.rs:node}}

{{#include ../../fixtures/widget-ext/src/framed.rs:handlers}}

fn main() {
    use fulgurite::prelude::*;
    use fulgurite::display::Cmd;
    use fulgurite_widgets::ops::Label;

    #[derive(StaticTree, Default)]
    #[widget(column)]
    struct Ui {
        boxed: Framed<Label>,
    }

    #[derive(fulgurite::App, Default)]
    struct Demo {
        #[tree]
        ui: Ui,
    }

    // The frame's entry and then the label's: two nodes, one table.
    assert_eq!(<Framed<Label> as Widget>::NODE_COUNT, 2);

    let mut app = Demo::default();
    app.ui.boxed.inset = 4.0;
    app.ui.boxed.content.set("framed");
    let mut host: fulgurite_shell::Host<Demo> = fulgurite_shell::Host::new(app, 200, 60);
    host.pump();

    // Node 1 is the frame, node 2 its child, 4 px inside on every side.
    let (frame, child) = (host.states[1], host.states[2]);
    assert!(child.size.w > 0.0);
    assert_eq!((child.pos.x - frame.pos.x, child.pos.y - frame.pos.y), (4.0, 4.0));
    assert_eq!(frame.size.w, child.size.w + 8.0);
}
```

What a container adds to a leaf, in the order the code has it:

**Its tables are its own entry followed by its child's**, and
`fulgurite::wrapper_tables!` builds both. A wrapper is generic over its
content, so the table's length is `1 + W::NODE_COUNT`, which an array
length inside a generic impl may not be; the macro builds the tables in
an array of `max` entries at compile time and publishes them through
`fulgurite::widget::Fitted`, in an array sized to their content, so
`max` costs no bytes (`docs/results-embedded.md`, "Wrapper tables",
owns the figures). One more node than `max - 1` is a compile error that
says so. Then `NODE_COUNT` and `DEPTH` are one more than the child's,
and `ARENA_NAMES` is the union of the child's: there is no default,
because a default of `NONE` would be right for a leaf and would
silently drop every row name beneath a wrapper that inherited it.

**Its `layout` has three duties a leaf's has not.** A hidden container
zeroes its *whole* subtree (`hide_subtree`), or its child paints at
last frame's box. What it offers its child is computed from its own
size (`within_own_size`), not from what it was offered: a `Fixed(100)`
frame offered 400 px must not lay its child out 400 px wide, which is a
defect this repository shipped in the derive and then again in four
hand-written wrappers. And the offer is loose: the maximum is inherited
and the minimum is not, so the child may shrink to its content.

**A child's index is the container's plus its position in the table**:
`i + 1` for an only child. `layout`, `place`, `paint` and `hit` each
pass it down, and `node`, `node_mut` and `Handlers::handler` route by
it: index 0 is the container, anything else is the child's, shifted.

**It answers its own kind.** `leaf_common!` writes `kind_name` and
`defaults` for a leaf; a container writes them itself, answering `KIND`
and `type_defaults()`. The provided answers are `"widget"` and
`Style::default()`, and the agent tells a node of its own from one that
stands in for its parent by address *and* kind, so a container that
reports a kind its child can share may hide the child from it.

**`paint` and `hit` are one decision.** This frame is transparent to a
press: outside its box nothing is hit, inside it whatever the child
takes. A container that clips its child in `paint` (`push_clip`,
`pop_clip`) must refuse the same points in `hit` and answer `true` from
`Node::clips_children`, which is what the audit asks.

`fixtures/widget-ext/tests/framed.rs` places this frame in a tree and
checks each of those: the child's inset, the border in the cascade's
colour, a press forwarded to the child's handler, a hidden frame
leaving no box, a `Fixed` frame offering its own size, every node
reporting the kind its seed carries, and the child still spoken for by
a screen reader. And
`scripts/check_extender_surface.sh` holds the crate to the documented
surface: it refuses any name in it that the core hides from rustdoc.

## `defaults()` must depend on the type alone

```text
fn defaults(&self) -> Style
```

**Never on `self`'s current state.** The cascade calls this when a
stylesheet is set, not per frame, and the arena containers snapshot it
once per template — so a state-dependent answer is frozen at whatever
the state happened to be and never revisited.

This has already gone wrong once. `Option::defaults` returned
`Style::default()` while empty, so an `Option` that was empty at
construction had its slot styled `Shrink` permanently: setting it to
`Some(Spacer)` later laid the spacer out at 0×0 instead of filling, with
nothing on screen to indicate why (`docs/plan-review-fixes.md` F3.2).

Runtime state belongs in `layout`, which runs every frame.

## The wrapper rule

This is the most important paragraph in the chapter, and it is a rule
about *provided* trait methods.

Several of `Painter`'s methods are provided: `line`, `gradient`,
`image` and `glass` have default bodies that degrade to a simpler
command, and `text` forwards to `text_weighted`, which forwards to the
required `text_spaced` (a forward to a required method on the same
painter drops nothing, so it is the safe kind). Those defaults
are written for a **leaf** implementor — a rasteriser that only knows how
to fill rectangles.

A **wrapper** — anything that holds another painter and forwards to it —
inherits those bodies too, and a provided body **acts on `self`**. So an
inherited `image` does not forward the image; it rewrites it into
whatever the default degrades to, on the wrapper, and the real painter
downstream never sees it.

> **A provided method is right for a leaf and wrong for a wrapper,
> always.**

This is not hypothetical. `Deferring` overrode seven of `Painter`'s
eleven methods and inherited four, so **every `Line` and `Image` painted
under an overlay pass was silently dropped and every gradient
flattened** — four commands in, two out — until it was found by a review
reading the plan for a different feature.

The general form is worse than the instance: **when a trait gains a
method, every wrapper of it is a call site the compiler will not show
you.** If you add a `Painter` method, the compiler is happy and the
wrappers are wrong. Search for the wrappers by hand.

## Off-table content

If your widget owns instances the const table cannot describe, it also
overrides `Node::arena_count` and `Node::arena_mut`, which answer how
many arenas it owns and lend one; and `Node::arena_node` and
`Node::arena_node_mut`, which resolve a node of one of its rows, the
address a hit inside a row and an overlay opened in one carry. All four
are behind the core's `alloc`, and their provided answers (none) are
right for everything in the table. `Repeat` owns one arena, `Either`
two, `List` and `Dyn` one each. The cross-cutting walks — the deep
cascade, the audit — need this to reach content the table does not
describe. A container like the frame above does not forward them: each
walk asks every table index through `node`, so a repeater inside a
frame is asked at its own index.

## And the four type-level items

```text
const KIND: &'static str;
fn type_defaults() -> Style;
const SEEDS: &'static [Seed];
const ARENA_NAMES: ArenaNames;
```

These are on `Widget`, not `Node`, because none of them may depend on an
instance — and a *hidden* subtree has no instance at all, which is what
made the old instance-method spelling wrong rather than merely untidy
(see [Styling](./styling.md#when-the-cascade-runs)).

`KIND` is what `Selector::Kind` matches and what the agent's selectors
report. Follow the convention: a **leaf** gets a lowercase name, matching
`label`, `button`, `fixed`, `spacer`. See [Styling](./styling.md) for why
the convention is not uniform. Two widgets must not share one, which
`fulgurite/tests/seeds.rs` checks, because a copied `const KIND` is
how a `Kind` rule ends up styling a widget it was never written for.

`SEEDS` has one entry per node of the subtree, in `SUB_TABLE` order. For
a leaf that is a one-element array, as the meter's is above, and the
third argument of `Seed::new` is **which style fields this kind actually reads**,
and it is required. It is what the `W1010` lint compares a rule
against: a sheet rule that sets `spacing` on a widget that never reads
one changes nothing, and saying so needs the widget to have said what
it reads.

It used to default to `Fields::ALL`, and that default was recorded as
deliberate — a kind that had not declared its reads "is not linted
rather than wrongly linted". M26/T26.15 reversed it: `ALL` is the
lint's **off switch**, and it was what a *new* widget got by doing
nothing, so the one widget most likely to have a mistargeted rule was
the one the lint could not speak about. An opt-out should be spelled,
and `Seed::unlinted` spells it.

A container splices its children's, which `#[derive(StaticTree)]` and
`wrapper_tables!` do for you. There is deliberately **no default** for `SEEDS` either: one
that is right for a leaf is silently wrong for a container, so the
compiler asks every implementation instead.

`ARENA_NAMES` is what lets `include_lss!` accept a name that only a
`Repeat`'s or a `List`'s row template carries. A leaf answers
`ArenaNames::NONE`; a widget that splices children answers
`ArenaNames::union(&[..])` of **every** child it splices. It has no
default either, and for the wrapper rule's reason: a default of `NONE`
would be right for a leaf and would silently drop every row name beneath
a wrapper that inherited it.

`leaf_common!` already forwards `Node::kind_name` and `Node::defaults`
to these, so a leaf that uses it writes nothing further.

## Where to go from a widget

A widget is one of the framework's extension points.
[Every extension point](./extending.md) lists the others: the frame
loop's hooks, invalidation and retention, fonts and text painting, the
renderer and the backend, a device's pixels, the spawner and the hot
session, and says for each where it is implemented outside the crate
that defines it.
