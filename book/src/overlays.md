# Overlays

A dropdown, a tooltip, a modal and a context menu all need the same two
things: to paint above everything, and to be hit before everything. Both
are things a widget **cannot do from inside the tree**, and understanding
why is the whole chapter.

## Why a widget cannot do it

**A widget cannot escape an ancestor's clip.** `ScrollView::paint` pushes
a clip, paints its content, pops it. A popup *inside* that subtree paints
between those two calls and is clipped by them — and a dropdown inside a
scrollable list is the commonest overlay there is.

**A widget cannot paint above its later siblings.** Paint is a pre-order
walk in declaration order, so a popup on child 2 is drawn before children
3..n and ends up underneath them.

## Why it is not a layout mode either

The obvious fix is a z-order layout mode. It costs too much here, for two
specific reasons:

* It breaks the invariant that **paint order is tree order** — which
  retention's positional diff and the agent journal's per-node command
  ranges both rest on.
* It needs a node to have two parents, in a model whose premise is that
  the parent is a `const`.

## What it actually is: a second paint phase

**Layout does not change at all.** `pass::paint_overlaid` runs the
ordinary walk, then repaints deferred subtrees *outside every clip
scope*. The command stream is phase 1 followed by phase 2, both in table
order — so it stays deterministic, and retention still holds.

Opening an overlay changes the stream's *length*, and what that costs
depends on the retention strategy. `Incremental` — the desktop's — keeps
the previous frame whole, matches the longest common prefix and suffix of
the two streams by hash, and damages only the commands between them: the
popup's own ink, and the same again when it closes. `Streaming<N>`, the
fixed array for a host without an allocator, has one buffer and nothing
to align against, so it answers a length change with `Damage::All`. Until
M26/T26.11 both did (`docs/results-frame-and-types.md`, "T26.11", has
what the change saved). The test that holds the first half:

```text
{{#include ../../crates/fulgurite/tests/retain_align.rs:popup_opens}}
```

A popup defers *its own index*, and inside an arena — a `List` item, a
`Repeat` row, a `Dyn` island — that index is the item's, not the table's.
So a deferral carries its arena origin the way a hit does: the owner's
index, and the row and node inside it (`overlay::Deferred`). The owner
says which item it is painting (`Painter::in_arena`), and phase 2 and the
overlay hit test find the node again through `Node::arena_node`. Both
happen only for an item type whose table carries `NodeDesc::DEFERS`,
which every widget that defers sets: resolving a node hands out a
`dyn Node`, and the vtable that makes for an ordinary item cost a
`List<Label>` a quarter of its layout in the frame arm
(`docs/results-layout-input.md`, "fix(T15.0)"). Until
M85 a `Select` inside a `List` drew no menu at all, because the pass
repainted whichever table node shared the item's number
(`docs/plan-layout-input.md`, "What building found (M85)"). One level
only, as a hit's `Inner` is: a popup in an arena inside another arena's
item paints inline, clipped.

## `Popup<W>`

The widget half, as `crates/fulgurite-widgets/src/popup.rs` declares it:

```text
{{#include ../../crates/fulgurite-widgets/src/popup.rs:popup}}
```

It is **out of flow**: it measures its content but reports **zero size**
for itself, so opening one does not move its siblings. That is the whole
point of a dropdown, and it is short enough to assert:

```rust
# extern crate fulgurite;
# extern crate fulgurite_widgets;
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;
use fulgurite::pass;
use fulgurite_widgets::popup::{Anchor, Popup};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    above: Fixed,
    menu: Popup<Fixed>,
    below: Fixed,
}

fn below_y(open: bool) -> f32 {
    let mut ui = Ui::default();
    ui.above = Fixed { w: 80.0, h: 20.0 };
    ui.below = Fixed { w: 80.0, h: 20.0 };
    ui.menu.content = Fixed { w: 120.0, h: 90.0 };
    ui.menu.open = open;
    // The default: below its parent, left edges aligned.
    assert_eq!(ui.menu.anchor, Anchor::Below);

    let sty = pass::default_styles(&ui);
    let mut st = [NodeState::default(); Ui::NODE_COUNT];
    let view = Constraints { min_w: 0.0, max_w: 300.0, min_h: 0.0, max_h: 200.0 };
    pass::layout(&mut ui, &sty, &mut st, view);

    // 0 = Ui, 1 = above, 2 = menu, 3 = its content, 4 = below.
    assert_eq!((st[2].size.w, st[2].size.h), (0.0, 0.0), "a popup takes no room");
    if open {
        // The setup happened: the content was measured, 90 px tall.
        assert_eq!(st[3].size.h, 90.0);
    }
    st[4].pos.y
}

fn main() {
    // Open or closed, the sibling after it sits right under the first.
    assert_eq!(below_y(false), 20.0);
    assert_eq!(below_y(true), 20.0);
}
```

Where the open content goes is the `anchor`, and the enum is the whole
list:

```text
{{#include ../../crates/fulgurite-widgets/src/popup.rs:anchor}}
```

`Below`, `Above` and `Over` are relative to the popup's parent;
`WindowBottom` and `At` ignore where the parent is. `measured` is kept
from `layout` so `place` can position without re-measuring — the same
pattern `ScrollView` uses for its overflow and `Slider` for its track
width. `passive` and `modal` are what the keyboard asks an overlay
about, in [Tab, Escape, and where focus goes](#tab-escape-and-where-focus-goes)
below.

## What it costs when nothing uses it

Nothing. `NoOverlays` is a zero-sized type whose `defer` returns `false`,
so a widget that offers to defer simply paints inline and the overlay
loop never runs. It is a **type parameter, not a feature** — the M15
gating policy's second mechanism — which is also why the whole thing is
`no_std` with no allocator: `Overlays` is a fixed array.

## The vacuous test this produced

Worth knowing if you write an overlay test. The first hit test for the
overlay phase declared the popup **before** the thing it covered, so the
ordinary walk found it and the overlay path was never exercised at all.
The test passed, and it was testing nothing (`AGENT.md`, M15/T15.0).

If you are testing that an overlay is hit first, declare it *after* what
it covers — otherwise you have written a test that ordinary tree order
already satisfies.

## `Select<S, D>`: the dropdown

The first widget built on all of this, and the one that found out what
was not wired up.

```text
Select<S, D> {
    trigger:    Button<S, String>,
    menu:       Popup<Repeat<Button<S, String>, D>>,
    on_dismiss: Option<fn(&mut S, &EventCtx)>,
    current:    Option<usize>,
}
```

Four nodes, **whatever the option count** — the rows are a `Repeat`, so
a menu's length is data about what you are showing rather than a fact
about the tree's shape. One `bind` configures a recycled row's label and
its `on_click`, and one handler serves every row because `EventCtx::row`
says which was hit. `S` is what the handlers are given and `D` what the
bind reads its options from, the repeater's lent state: the same type
in a split application, and `()` where the options are constants.

It is **controlled**: whether the menu is open is the *application's*
state, as a `Toggle`'s flag is, and the widget never flips it (since
M33/T33.3; until then a press on the trigger was consumed in the
widget's own `Node::on_event`, and the application closed the menu by
reaching into the tree, which a handler that cannot reach the tree
cannot do). So an application writes four things, and
`crates/fulgurite/tests/select.rs` is the smallest one that has them all.
The state:

```text
{{#include ../../crates/fulgurite/tests/select.rs:state}}
```

The binding that carries it into the popup — written by hand here, and
what `#[bind(ui.sel.menu.open, open)]` generates:

```text
{{#include ../../crates/fulgurite/tests/select.rs:bind_open}}
```

A row, whose `on_click` records the choice and closes the menu:

```text
{{#include ../../crates/fulgurite/tests/select.rs:row}}
```

And the two handlers on the widget itself. **Opening** is the trigger's
`on_click` — the trigger is a `Button` — and **dismissal** is
`on_dismiss`:

```text
{{#include ../../crates/fulgurite/tests/select.rs:wire}}
```

Neither is optional, and the same file shows what each omission does.
Leave the trigger's `on_click` at `None` and a click on it opens
nothing: the widget does not open itself. Leave `on_dismiss` at `None`
and the menu comes back. The agent's lint names both (`W1014`). Escape and a press outside every open
overlay are handled by `dispatch_overlaid` before any widget sees them:
it closes the popup, then asks the popup's owner for its `on_dismiss`
and runs it. Without that call the application's state still says
"open", and the next binding writes it back.

What you do *not* write is the classic dropdown bug's fix. Pressing the
trigger while the menu is open is a press outside the overlay, so it is
dismissed and consumed, and its release is swallowed with it — the
trigger's `on_click` never runs, and the menu closes and does *not*
reopen. That is what every desktop toolkit does.

`current` is controlled the same way: the application writes the chosen
index, and the reopened menu marks that row.

### Reaching inside a composite

`#[widget_id]` names a *field*. A widget that is several nodes has to
publish its own, or nothing can address its parts — not a stylesheet,
not the agent's `#id` selectors. `Select` stamps
`select::PART_TRIGGER`, `PART_POPUP` and `PART_MENU`, namespaced so they
cannot collide with an application's own ids.

## Tab, Escape, and where focus goes

Overlays are not all alike to the keyboard, so the pass asks the topmost
one that is not passive what it is (M44; M96 stopped a tooltip on top
from answering for the dialog under it):

* a **modal** traps Tab — `Veil` always, and a `Popup` whose `modal`
  field is set. A dialog that lets Tab walk out to the window behind it
  is one a keyboard user cannot use.
* a **menu** — neither modal nor passive — is *dismissed* by Tab, through
  the same path Escape takes, so the owner hears about it (a controlled
  `Select` clears its `open`), and Tab moves on from where focus was.
* a **passive** overlay, a tooltip, is not Tab's business at all. Nor
  does it hide the focus ring of the control it describes. Neither is a
  **window-anchored** one, a toast: it hangs from nothing, so it has no
  outside to close it, and Tab walks into it in table order (M97/T97.7),
  which is how a keyboard reaches a closable toast's ×.

Escape is the exception: it closes the topmost overlay of any kind, so
the first Escape closes a tooltip shown on focus and leaves focus where
it is, and the next one closes the dialog under it. **Except a
toast**: a window-anchored passive overlay is neither hover nor focus
content, so while anything else is open Escape passes over it to the
next overlay down, and a toast alone still closes on Escape
(M104/T104.2, issue #5: a toast declared after a menu's bar painted over
the menu, and the first Escape closed the toast while the menu held
focus).

An overlay that opens **takes focus**: its first focusable node — a
menu's list, a dialog's first control — so the next key acts on what just
opened, whether a key or a click opened it (every desktop dropdown
answers Down after a click). A passive one never does, and one with
nothing focusable — a chooser, whose list is drawn rather than focused —
leaves focus where it is.

When an overlay opens, the pass records the focus it opened over; when
it closes — by Escape, by a press outside, by Tab, or by its application
— focus goes back there, or to the overlay's owner if that node is gone.
Before this, Escape cleared focus and Tab over a tooltip lost it.

## Context menus

Every way of asking for a context menu — a right press, Shift+F10 or the
Menu key on a focused control, a touch held still, a screen reader's
"show context menu" — reaches the tree as one `Event::ContextRequest` at
a window point, bubbling from the node under it ([Events](events.md),
[Gestures](gestures.md)). So the widget answers that one event.
`ContextMenu<W>` wraps a subtree, consumes the request that bubbles to
it, and opens a `Popup<CommandList>` with its top-left **at the point**
— `Anchor::At { x, y }`, which `Popup::place` keeps on the window as it
keeps every other anchor.

The menu is **data**: a `&'static [MenuEntry]`, each a label, an `id`
and an optional shortcut, and a `MenuMask` saying which are enabled. The
showcase's entry, whose Paste is enabled once something was cut or
copied:

```text
{{#include ../../examples/showcase/src/catalog.rs:context_menu}}
```

A chosen row is its entry's `id`, and it reaches the application through
**one hook**, `Program::on_menu`:

```text
{{#include ../../crates/fulgurite-shell/tests/context_menu.rs:entries}}
```

```text
{{#include ../../crates/fulgurite-shell/tests/context_menu.rs:program}}
```

The host asks for the choice — `Node::take_menu`, take-once — of the node
that **consumed** the release or the Enter: the `CommandList` itself, by
table index. Not of the wrapper: asking the wrapper would need it to
forward the question, and a forwarded provided method is the trap
`Deferring` fell into. And only when a hook is installed, so an
application with no menus is never asked anything. A native menu's
activation — the tray's — is posted as `Event::Menu { id }` through the
input queue and ends in the same hook.

A release on a disabled row chooses nothing and leaves the menu open;
Escape and a press outside close it through the dismissal every menu
uses; focus moves into the list when it opens and back when it closes.
The gate opens it, clamps it at the window's edge, and chooses by pointer
and by keyboard; its neighbours measure the frame that opens it, which
damages the list's ink and nothing else
(`docs/results-desktop-integration.md`, T90.4):

```text
{{#include ../../crates/fulgurite-shell/tests/context_menu.rs:open_and_choose}}
```

## The menu bar

The same data makes the **menu bar**. On every platform it is drawn by
the framework (owner decision D2; native menus on macOS and Windows wait
for a CI leg that can test them), from the `&'static [MenuSection]` the
program declares once — a titled group of `MenuEntry`s each:

```text
{{#include ../../examples/showcase/src/catalog.rs:menu_bar_data}}
```

`MenuBar` is a row of those titles, each opening a `Popup<CommandList>`
below it. The application places it — a static tree has no slot the
framework could insert one into. A press on a title opens its menu; with
one open, hovering another title switches to it. The bar is **one Tab
stop** with a roving title: Left and Right move between titles, Down or
Enter opens one with its first row highlighted, Left and Right then move
between open menus, and Escape closes the menu with focus back on the
bar. A chosen row reaches `Program::on_menu` exactly as a context menu's
does.

What the bar does not do is match **accelerators**: the program does,
with or without a bar. `Program::menu` installs the sections and a
function from the state to the enabled mask:

```text
{{#include ../../crates/fulgurite-shell/tests/menu_bar.rs:enabled}}
```

```text
{{#include ../../crates/fulgurite-shell/tests/menu_bar.rs:program}}
```

A key press no widget consumed is offered to the entries' shortcuts
**before** `Program::on_key`, so one key is handled once: by the focused
widget (a field typing `s` keeps it), by an enabled menu entry, or by the
key hook — and a disabled entry's shortcut falls through to the key
hook. In a window, Ctrl+V reaches the menu only when the focused node
did not take the paste: a field takes it, a button does not, so with a
button focused an Edit menu's Paste answers. The window's routing is a
function a test drives, in the window's order:

```text
{{#include ../../crates/fulgurite-winit/tests/clipboard_shortcut.rs:x3_gate}}
```

The showcase's entry draws the bar from the table above, and its
`enabled` function lights the menu only while that entry is on the
stage, so no other demo's Ctrl+C is the menu's:

```text
{{#include ../../examples/showcase/src/catalog.rs:menu_bar}}
```

```text
{{#include ../../examples/showcase/src/lib.rs:menu_enabled}}
```

The gates (`docs/results-desktop-integration.md`, T90.5) press Ctrl+S
with nothing focused, then open, move and close the bar:

```text
{{#include ../../crates/fulgurite-shell/tests/menu_bar.rs:accel_gate}}
```

```text
{{#include ../../crates/fulgurite-shell/tests/menu_bar.rs:bar_gate}}
```

## What `Host` does with all this

`Host::pump` paints through `paint_overlaid` and routes input through
`dispatch_overlaid`. It did neither until M24: the machinery above
shipped in M15 with the passes tested directly and **nothing in the
front door wired to them**, so a `Popup` inside a `Host` — which is
every example and every window — painted inline, under the backgrounds
of its later siblings, and never saw Escape or a click outside.

If you are adding a capability to this framework, that is the failure
mode to watch for. It is the fourth time here: a stylesheet, an image
source, an agent socket and now the overlay phase all existed and were
unreachable from the shell applications actually use.
