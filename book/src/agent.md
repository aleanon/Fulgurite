# The agent protocol

This is the chapter that describes something other frameworks do not
have, so it is worth stating the shape before the detail:

> **The accessibility tree, the test harness and the agent surface are
> the same object.**

An agent needs a serialisable tree with roles, labels, geometry and
state, plus the ability to synthesise events and observe what changed.
That is precisely an accessibility tree. One implementation serves screen
readers and agents both — and the accessibility work, which is required
anyway, stops being a tax.

## JSON-RPC over an already-laid-out tree

The protocol is JSON-RPC 2.0. Methods divide into three groups:

**Query** — `ui.getTree`, `ui.getLayout`, `ui.getAppliedStyles`,
`ui.resolve`, `ui.probe`, `ui.probeRegion`, `ui.screenshot`,
`ui.lastChange`, `ui.lastDamage`, `ui.lint`, `ui.explain`, and
`ui.contrast` — the WCAG ratio of each painted text run against the fill
under it, read off the display list, within a selector's box
(M54/T54.5) — and `ui.regionHash`, a hash of the presented frame's
pixels over a rect, which is how a drive asserts that an action's
consequence *shows* rather than that a value moved (M57/D1).

**Synthesise** — `input.click`, `input.hover`, `input.key`,
`input.type`, `input.fill`, `input.paste`, `input.scroll`, `input.scrollIntoView`,
`input.pointerDown`, `input.pointerUp`, `input.invokeAction`,
`input.compose` (an input-method step: `{text, commit}` or `{cancel:
true}`, through the same route the window's IME takes; a preedit may carry
`cursor: [start, end]`, the input method's cursor inside `text`).
`input.scroll` takes `dy` and, for a sideways pan, `dx` (M92/T92.93);
its reply carries the `dx` the event holds, and a `dx` beyond one
event's span is refused.
`input.hover` takes `rest: true` to deliver the hover intent a resting
pointer gets after `LINGER_MS` at once instead of after the wait
(`Host::rest_now`); its reply says whether one was pending (`rested`).
`input.key`'s `key` is one of `Enter`, `Space`, `Escape`, `Tab`,
`Backspace`, `Delete`, `Left`, `Right`, `Up`, `Down`, `Home`, `End`,
`PageUp`, `PageDown`, `Menu`, `F1` to `F12` (the last two since
M90/T90.3, so a drive can send Shift+F10 and the Menu key, which ask for a
context menu), or a single character; anything else is refused with the
list.
`input.key` takes `mods` (`["ctrl", "shift"]`), held for that key only
— its reply's `handled` is the key's own, so a menu accelerator that
fired reads `true` and a chord nothing answered `false` (M90/T90.5) —
and `input.click` takes `clicks` (2 or 3) for a double or triple click.
`input.click`, `input.pointerDown` and `input.pointerUp` take `button`
(`"left"`, the default, `"right"` or `"middle"`) and echo it in the
reply; any other value is refused naming it (M90/T90.1). Since
M90/T90.2 a `"right"` press reaches no widget as a press: it is one
context request at its point, which `handled` reports only if something
consumed it, and a `"middle"` press reaches nothing.
Every pointer method (`input.click`, `input.pointerDown`,
`input.pointerUp`, `input.hover`, `input.scroll`) answers with `hit`, the
node its point lands on (`index`, `kind`, `wid`, and `row` inside a
repeater), taken before the press is queued with the open overlays on
top. **Given a `selector`, it also answers `reached`**: whether that node
is the one named or inside it (M95/T95.18). `handled` alone could not
tell: a `#cover` drawn over `#save` takes the click, runs its own
handler and answers `handled: true`. `TestApp::click` fails on
`reached: false`. `TestApp::press` fails on `handled: false`, as `click`
does (M97/T97.23), and a step whose right outcome is that nothing takes
the input is `TestApp::expect_unhandled`.

**Observe** — `app.diagnostics`, `app.logs`, `app.perf`,
`ui.waitSettled`, and after a panic `app.failure` and `app.retry`
(M36); `app.shadow` is the shadow oracle's report, from a build with it.

**The window's own** — `app.quit` replies and then exits the process
with status 0 (every turnkey window since M48/T48.13); `app.reloads`
counts hot swaps; `app.presents` counts frames presented and redraws
that presented nothing because nothing changed (M53/T53.4), and presents
the surface dropped (`dropped`, M92/T92.54), and asking does not draw a
frame. Its `presents` are the loop's: an `input.*` presents its own frame
inside the request, counted as `in_requests` (M93/T93.0), so a drive that
asks what reached the screen adds the two; `app.copy` copies the focused node's selection to
the system clipboard and reads it back, replying `{copied, matches}`
(M80/T80.4) — a drive's `input.key` Ctrl+C reaches the session, not the
window's clipboard shortcut, so this is how a drive copies. `matches`
says whether the clipboard read back what was copied, and is `null`
with nothing selected; the clipboard's text itself is in the reply
(`clipboard`) only for a run that sets `FULGURITE_AGENT_CLIPBOARD=1`
(M92/T92.95), because it is the desktop's and not the window's; and
without it a window that serves the endpoint refuses every clipboard
read the application asks for, whichever frame asks, since the answer
lands where the agent can read it;
`app.imeArea` answers the IME cursor area the window last passed to the
platform after a frame, in physical pixels, or `null` (M80/T80.5) — the
focused field's caret, which is where an input method opens its
candidate window; `ime_allowed` in `app.diagnostics` is what the window
last told the platform's input method (M92/T92.52): `true` exactly while
a node with a caret has focus, `null` before the window opened. `app.fonts` answers which stack the window draws with
(`face`, or `null` for block glyphs), every face the process has parsed
with its count, and how many windows hold that stack (M92/T92.11); what
the session measures with is `process.fonts` in `app.diagnostics`, which
reads `block` when it was lent no face. `app.windows` lists the open windows — each one's
`key`, the `program` it runs, its `title`, and whether it is
`windowless` — with `posts`, the `Request::Post`s delivered and those
dropped because no open window had the key (M89/T89.4), and `app.close`
closes the window a request names
(closing the primary ends the process; M89/T89.2). `app.tray` answers
what reached the tray (M90/T90.7): whether the program declares one,
whether this build can show one (the windowing crate's `tray` feature, on
Linux), whether the desktop's StatusNotifierWatcher holds the item, and
the labels, ids, enabled entries, mask and model hash it was built from —
answered by the window before any backend lookup, so a daemon with every
window closed can still be asked. The list above, the
skill's and the code are held to one another by
`scripts/check_agent_methods.sh`.

**One port, windows by key** (M89/T89.2, `docs/plan-windows.md`). A
request may carry a top-level `"window"` member beside `"method"`: the
key of the window it is for, as `app.windows` reports it. Without one it
is the **primary** window's (key 1) — never the focused window's, since
every live drive opens its windows without focus. A **daemon**'s primary
is its windowless session, key 0 (M89/T89.6): the agent answers it
through a 1×1 offscreen screen, so `ui.resolve` and `app.diagnostics`
work with no window open, and `app.close` on it is refused, naming
`app.quit`. A key no open window
has answers `-32602`, and the message names `app.windows`. **Every reply
names the window that answered** with its own top-level `"window"`, so a
drive's output says who answered; the `-32602` for a window nobody has
is the one reply without it. A call whose drain opened windows — a click
on a button whose handler pushed `Request::OpenWindow` — also carries
`"opened": [keys]`, the windows that drain created (M89/T89.3): the one
observation that can tell a window opened inside the call from one
opened just after it. `app.quit` still ends the process whichever
window it names, and closing one window is `app.close`, never `app.quit`
with a field: a method whose meaning flipped on an optional member would
let a stale script close a window where it meant to exit.

**A synthesised input reports what arrived.** Everything above goes
through the host's input queue, which holds as many events as the
program asked for (`Program::input_queue`, 64 unless it did), so
`input.type` and `input.fill` feed long text half a queue at a time and
pump between the halves. The
`input.type` reply's `chars` is the number of characters that reached
the queue — `sent` less `dropped` — and `app.diagnostics` carries the
host's `dropped_inputs` count, ever. A fill the queue cut short is an
error that says so, rather than blaming the control. Its `deferred`
block is the same idea for the application's own tables: an outbox, a
timer table and a subscription set are each as large as the application
made them, and the block counts what a full one refused
(`outbox_refused`, `timers_refused`, `subscriptions_refused`) and the
timer firings that found no room (`timer_firings_coalesced`). It also carries
`open_overlays`, how many popups the last frame painted (M90/T90.2):
a press outside every open one dismisses them, so a drive asks before it
sends a press whose meaning depends on it.

**What the endpoint refuses.** The socket speaks one JSON object per
line, and **a line that is anything else ends the connection** after a
single error reply. That is the whole defence against a web page the
developer happens to have open: every way a page can reach a local port
— a `no-cors` `fetch`, a form, a beacon, a WebSocket upgrade — begins
with an HTTP request line, which cannot be a JSON object, so nothing a
page sends after it runs. Until M39 the endpoint skipped a line it could
not parse and read the next, so a page's request body executed; what a
real Firefox and Chrome send, and what each executed before and after,
is `docs/results-agent-transport.md`. Pointing `curl` at the port gets
a reply that says it is not HTTP.

**When there is a port at all.** A window serves the endpoint only if it
was built with the window crate's `agent` feature **and** the run sets
`FULGURITE_AGENT_ADDR` (M92/T92.95). `Program::agent` names the
program's address, which the value `default` selects; any other value is
the address. A run without the variable opens nothing and says so in
one stderr line, so a release binary that kept the feature is not a
listening one because someone forgot to strip it. The examples keep the
endpoint behind a feature of their own (`--features agent`), and
`scripts/check_agent_env.sh` holds every example to that. The endpoint
binds loopback only and has no authentication: any local process that
can reach the port can drive the window.

**On Android that is every installed application.** Loopback is shared
by every app on a device, so while an endpoint is served any app with the
INTERNET permission can connect to it and drive the window, read its
tree and take screenshots. The switch there is a system property named
for the package (`debug.fulgurite.agent.<package>`), so it opens one
application's endpoint and no other's, and `just mobile-drive` clears it
when it ends; but for as long as it is set, and the application runs,
the exposure is that. Serve an agent build on a device only for a drive,
on a device that holds nothing else of value, and never ship an APK built
with `agent`. An abstract Unix socket with a peer-UID check would narrow
it to `adb` (`adb forward tcp:N localabstract:<name>` reaches one); it is
not built (R-g-close-56).

**Steer** — `app.repaintAll` marks everything and repaints the whole
frame, so a drive can compare the frame damage produced with a full
repaint of the same state (M57/D6). `app.setPalette` swaps a running window's palette, by name
(`light`, `dark`), and the host re-resolves every stylesheet rule that
names a role (M25/T25.11) — so `ui.getAppliedStyles` answers in the new
colours on the next call. It answers `applied: false` from a host that
has no palette to set, rather than succeeding at nothing (M25/T25.3).

`ui.lint` reports stylesheet rules too, when the host supplies its sheet
— which a host built with the shell's `lint` feature does, and one without does
not lint at all (M26/T26.18):
`W1010` names a rule whose selector matches no node, or whose fields no
node it matches reads — by rule, because the rule is what is wrong
(M25/T25.2).

`W1012` names a rule that sets a length the cascade cannot lay out — a
NaN spacing, an infinite padding, a NaN font size — or a negative padding
edge. The cascade repairs it where it enters (the field takes its type
default; a bad padding edge becomes 0) and this says that it did, by rule
and field. Before, one NaN left the window blank and unclickable with no
diagnostic at all (M55/T55.5).

`W1011` names two nodes carrying the same `#[widget_id]`. Both are then
**unaddressable**: `ui.resolve` refuses the ambiguity and so does every
`input.*` that takes a selector. It is easy to write by accident, because
an id lives on a *type's* field — a composite instantiated twice
duplicates every id inside it. `examples/showcase` had eight, from three
labelled-pair types used two and three times each, and nothing said so
until a drive script could not click either checkbox (M27/T27.3).

`W1013` names a widget that was handed more entries than it holds. A
strip, a chooser, a tree, a file list, a grid's headings and a chart's
series each keep a number of entries that is part of their type
(`Tabs<4>`, `PickList<16, String>`), and keep the first that many; the
finding says how many were left out and of what capacity. Geometry cannot
show it, since the widget lays out exactly as one that was given no more
(M92/T92.92).

`W1014` names a control that cannot do its job without a handler and has
none: a `Button` whose `on_click` is `None`, a toggle with no
`on_toggle`, a `Select` with no `on_dismiss`, a `Video` with no
`on_seek`, a linked `Markdown` with a link and no `on_link`. The finding
carries the field's name. Geometry cannot show it either: an unwired
button lays out and paints as a wired one. A repeater's rows are not
seen, since they are off the table and wired by their bind (M92/T92.99).

## What changed, and what it damaged

`ui.lastChange` answers which nodes moved or repainted since a frame;
`ui.lastDamage` answers what that costs in pixels. The focus ring the host
draws around the focused control is no node, so a change of it is an
entry of kind `"focusRing"` with no `index`, and its old and new rects are
damage (M99/T99.2).

**A cursor carries its session.** A hot swap boots a new session whose
agent counts frames from 0 again, so a frame number alone cannot say whose
journal it indexes: a cursor kept from before the swap names frames this
journal never recorded and, once the new session has run past it, frames
it did. Every reply that names a `frame` names its `session` (16 hex
digits) as well, and `ui.lastChange`, `ui.lastDamage`, `app.logs` and
`app.perf { since }` take it back as `session`: another session's cursor
is answered from the oldest frame held, `reset: true` (M95/T95.18). A
`since` past the current frame without a `session` is flagged `reset`
too (M94/T94.21), the one foreign cursor a number can show.

**The two damages are different quantities.** `ui.lastDamage` is which
nodes the journal saw change, over what each one's commands ink (a
shadow past its box included, M99/T99.3), in logical pixels; `app.perf { since }`
answers what the surface actually presented over those frames, in
physical pixels. The widget drive prints both for every action, and an
action that repaints must show some of each (M48/T48.4).

**An `input.*` reply's `frame` is the first journal frame that includes
the input**, so `since = frame - 1` finds what it changed once the window
has drawn that frame. It used to be the host's own counter, which moves
twice per input — the pump inside the request and the redraw after it —
so from the second click on, `since = frame - 1` pointed past every change
the click made (M48/T48.1). The host's number is still in the reply, as
`host_frame`.

**Read `regions`, not `rect`.** `regions` is the damaged *set*, capped
the way the renderer caps it; `rect` is that set's bounding box and is
kept only because existing callers read it. A bound computed against
`rect` is a bound against the wrong quantity — two small changes at
opposite corners bound to the whole window, which is the union M18
replaced and which this surface went on reporting until M27/T27.3. The
numbers that found it are in `docs/damage-amplification-decision.md`.

## Selectors

Space-separated terms, all of which must match:

| term | matches |
|---|---|
| `#save` | author id, from `#[widget_id("save")]` |
| `label` | widget kind name — one no node of the tree carries is refused (`-32602`) with the kinds there are |
| `~text` | the text it **shows** contains "text" — a value or a label |
| `~=text` | the text it shows **is** "text", trimmed — a value or a label; either text term quoted, `~="Save file"`, holds spaces, with `\"` and `\\` inside (M95/T95.18) |
| `%3` | row 3 of a repeater, counted from 0 — written with its owner, `#menu > %3` |
| `@app.rs:42` | source provenance — file suffix, optional line |
| `7` | table index |
| `#a > #b` | the `#b` **inside** `#a` — any terms on either side of the step |

`#a > #b` is a **descendant step**, and it exists because a part id
lives on a *type's* table: a composite used twice carries every id inside
it twice, and neither copy can be addressed on its own. A step means the
part only has to be unique within its owner, and the owner is named by
the `#[widget_id]` the application gave its own field. `W1011` reports
only what a step cannot separate — two copies under the *same* owner.
A `>` inside a `~` term is part of its text, so `~=x>0` is the label
that shows "x>0"; a step is a `>` outside one (M94/T94.21). An unquoted
text term runs to the next space, so `~=Save file` is `~=Save` and a kind
`file` — refused, since no node is of that kind — and the label is
`~="Save file"`; a quote anywhere but at the start of a text term is
refused (M95/T95.18).

Three terms reach inside a virtualized list, and the others cannot.
`#id`, a kind name, `@file:line` and a table index are matched against
the const `NodeDesc`, and a repeater's rows are not on the const table —
N materialized rows share the template's single entry, so they share its
id, its classes and its kind.

`%k` is the route by **index**: row *k* of the repeater named by the
step before it. It names the row's root, so a cell of a multi-node row
is reached through its row — `#grid > %3 > ~name`. A bare `%3` is every
repeater's fourth row at once, and `ui.resolve` reports that as
ambiguous rather than picking one. Two repeaters is the smallest tree
where the owner matters, and it is the agent's own test:

```text
{{#include ../../crates/fulgurite-agent/tests/rows.rs:row_index}}
```

`~text` and `~=text` are the route by **text**. They match the node the
widget *published* instead of the table, which each row has of its own;
it is how a menu row is clicked by name rather than by multiplying a
row height (`docs/plan-widget-parity.md` T27.0). `~text` is *contains*,
which is what a person reaching for a selector means, and it stops being
enough the moment one name is a prefix of another: `~RichText` matches
the row that says `RichTextEditor` as well. `~=RichText` matches only the
row whose whole text that is. Text is safe exactly while it is unique in
the window; an index is safe while the data's order is what you think it
is. Neither is a reason to compute a row's position from a resolved box.

`@app.rs:42` is the one worth dwelling on. `NodeDesc` carries a `SrcLoc`
in `observe` builds, so a report is not "a button has zero hit area" but
a file and a line. It composes with hot reload, because a node is
identified by an offset in a table rather than by a generated key — patch
that line, swap the dylib, and the identity survives **as long as the
edit keeps the tree's shape**. An edit that adds, removes or reorders a
field moves every offset after it, and the window's `app.reloads` answer
then carries `"shape_changed": true`: resolve again, by author id or a
`#a > #b` path, which are the names that survive any edit (M49/T49.11).
The same answer carries `"reissued"` and `"reissue_dropped"`: how many
jobs that were in flight at the last swap the new build started again,
and how many it had no job for (M49/T49.10). Treat a non-zero
`reissued` as a reason to wait before reading the screen. `ui.waitSettled`
counts those jobs like any others. `"shaders_refused"` is how many shaders
the backends refused at the last swap, each also a line of `"warning"`
naming it (M99/T99.18); `"installs_refused"` adds up what a backend made
at a window's open, a resume or a lost device's move refused, which the
warning and the bar's header never count (M100/T100.34).

## `ui.explain`

The method that earns the protocol its keep. It answers the question the
other selectors are usually asked in service of — *"I clicked it and
nothing happened"* — by running **the real hit test**, not by describing
the tree: the host's, with any open popup, menu or veil on top, as a
click has it. `ui.probe` asks the same one, so neither can name what
lies under an open menu while a click lands on the menu.

That distinction is the whole value. A description of the tree tells you
what you already believe; running the hit test tells you what the frame
actually does, which is where the disagreement lives.

## Why synthesised input replays as a test

Every synthesised event enters the **same `InputQueue`** as OS input —
see [Events, focus and keyboard navigation](./events.md). There is no
second path, so an agent session and a test are the same kind of thing,
and a recorded session replays by construction.

`examples/counter` uses this on itself: it asks the agent where a widget
is, clicks the centre of it, pumps, and asserts the count. Coordinates
come from the laid-out tree rather than from guesses.

## What each widget tells a screen reader

The agent's tree is the screen reader's tree, so a widget's role, name
and state are one answer for both. The table the role test holds every
widget to (`crates/fulgurite-widgets/tests/a11y_roles.rs`, M54/T54.3)
— `row(id, impl, role, named)`, where `named` means the control carries
a name when it is built with one (its `label`, or an image's `alt`):

```text
{{#include ../../crates/fulgurite-widgets/tests/a11y_roles.rs:rows}}
```

A control with no visible text of its own — a checkbox, a slider, a
field — is announced by its `label`, which is empty by default and then
not published: an application says what the control is for, with
`set_label`, and reads it back with `label()`. The name is stored only
where the core has `a11y` (`fulgurite::widget::SpokenName` is zero-sized
without it), so a build nobody reads aloud — the firmware — carries no
name at all. The test
counts `impl Node for` in the widgets' source, so a new widget without a
row fails it by name, and `just widget-drive` checks each driven
widget's role live (`scripts/drive/roles.py`).

## The trap that makes an agent test vacuous

Read this before writing one. In M16/T16.7 an invalidation oracle drove
an application by clicking through this protocol, compared two frames,
and passed — while **every click had missed**. A `Fixed(220)` card in a
300 px window had put the button at x = 256, outside its own parent, so
the clicks landed on the root and the handler never ran. The test was
comparing two frames in which nothing had happened.

**Assert that the action landed.** A changed count, a `handled` flag, a
hit on the node you meant — not only that two results match. The same
advice appears in [Layout](./layout.md) from the layout side; this is the
side it usually bites from.

## What is gated, and what that costs

The whole development surface is behind `observe`, which compiles to
nothing in a build that does not turn it on, in any profile: it is a
cargo feature, not a build-profile switch, so a release binary that
names it carries it. The const tables exist either way — only *exposure*
is gated — which is what makes the cost of leaving it out genuinely zero
rather than small. The endpoint is the window crate's `agent` feature on
top of that, and opens only for a run that asks (above).

**It is one feature, the core's.** A widget's `observe` impl is written
inside `fulgurite::a11y_items!`, and its audit probe inside
`fulgurite::observe_items!`: two macros that expand when the *core* has
the feature, whichever crate the widget is in. So a widget crate has no
switch of its own to forget, and an application names
`fulgurite-winit/agent` and nothing beside it. It used to be two
features, a widget crate's own beside the core's, and a build that
turned on only the core's reported every widget as `GenericContainer`
(`docs/results-widget-crate.md`, "One feature seam").

`docs/results-agent-cost.md` measures what it costs when it is on.
