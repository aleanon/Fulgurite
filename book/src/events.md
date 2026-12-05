# Events, focus and keyboard navigation

## One queue

OS input, agent-synthesised input and test input all enter the same
`InputQueue`. That is the whole design and it buys one specific thing:

> anything an agent does replays as a test

A device's queue is an inline array whose length is written in its type,
`InputQueue<16>`. A window's is on the heap and holds what the program
asks for: `application(boot).input_queue(256)` for input that arrives in
bursts no frame separates, 64 when nothing is said. Both are one ring
(`fulgurite::InputRing`), so they agree about which event is worth a
slot: a move merges into the move before it, and a release evicts a move
before it is refused. What does not fit is counted, and the count is
readable (`Host::dropped_inputs`).

The queue is host-owned and exists before any shell does. A winit front
end — or a headless one, or the agent — *feeds* it; it does not own it.
*The agent protocol*, later in the book, is what makes this pay off.

Events are plain data and serialise under `observe`, so a session can be
recorded. That is why several things you might expect to be tracked
*beside* the queue are carried *on* the events instead:

* **Click counts.** `PointerDown` carries `clicks: 1 | 2 | 3`, counted by
  the host because counting needs a clock and the core is `no_std` — and
  carried on the event so a recorded session replays as the same
  double-click it was recorded as.
* **Modifier state.** `Modifiers` is an event in the queue rather than a
  flag beside it, for the same reason: state held outside the queue makes
  a recorded session replay wrong.

## The event vocabulary

```text
PointerDown { x, y, button, clicks }
PointerUp   { x, y, button }
PointerMove { x, y }
PointerCancel { x, y }
PointerLeft
Scroll      { x, y, dx, dy }
Key         { key, down }
Text        { ch }
Touch       { id, x, y, phase }
Modifiers   { .. }
Action      { node, action }
```

`PointerLeft` is the pointer leaving the window, and a lifted finger
(M92/T92.51): the hover clears, and the node it was on gets
`Event::Leave`, as a move off it would give. It carries nothing, so
`Event` stays at its 16 bytes.

`Action` is what an assistive technology asks of a node — `Default`,
`Increment`, `Decrement`, `SetValue(f32)`, `Expand`, `Collapse`, `Focus`
(M54/T54.4). It is delivered like a key, but from `node` instead of the
focused node: offered to `on_event` up the chain, and a `Default` then
runs the activation handler exactly as Enter does, so a screen reader's
"press" runs the same handler a click does. `Focus` moves focus the way
Tab does. It goes through the one queue, so a session a screen reader
drove replays as a test; `Host::action` queues one, and the agent's
`input.invokeAction` sends the same.

`Event` is 16 bytes and that is asserted. It is worth knowing why:
`Touch::id` is a `u32` rather than a `u64` because the wider id makes the
variant 20 bytes and the enum 24, which would take `InputQueue` from
roughly one kilobyte to one and a half. The windowing layer truncates the
platform's id, which is a per-session sequence and never comes close to
overflowing.

`Scroll`'s `dx` is the same decision (M92/T92.93). A wheel moves two
ways, and the event carried only `dy` until a horizontal `ScrollView`
had nothing to read a sideways pan from. `Scroll { x, y, dy }` is the
variant that makes the event 16 bytes, so a fourth `f32` makes it 20;
`dx` is a `Pan` instead, sixteenths of a logical pixel in sixteen bits,
which sits in the padding beside the tag. Read it with `dx.px()`. A
vertical scroller matches `Scroll { dy, .. }` and declines a wheel that
did not move its way, so the pan reaches the horizontal scroller around
it.

That is the M15 gating policy in miniature: a per-item cost is either
shown to fit or re-budgeted, never paid silently.

## Handlers, and what `capture` is for

A handler is `fn(&mut State, &EventCtx)` — see [State, bindings and
handlers](./bindings.md). `EventCtx` carries what the handler needs to
know about the event, and the input state carries `capture`: the node
that is currently receiving pointer events regardless of where the
pointer is.

Capture is what makes dragging a slider work when the pointer leaves the
track. It is an index rather than a reference, deliberately, because that
is what survives a hot reload.

## What counts as a click

A click is a **press and a release on the same item**. The press latches
what it landed on — the node, the row if it was on one, and a
*generation* a list bumps whenever its items may have changed — and the
release activates a handler only if that handler's node contains the
press as well. So dragging off one button and releasing on another
activates neither; pressing one row and releasing on another picks
nothing; and a row inserted above the pointer between press and release
cancels the click rather than delivering it to the item that moved under
a pointer that never did. The rule is recorded in
`docs/events-decision.md`, and keyboard activation (Enter, Space) is not
affected by it.

## Secondary buttons

Only the left button presses anything (M90/T90.2). A right or middle
press or release stops in dispatch **before** any widget sees it: no
handler runs, no press latches, no pressed bit is set, focus does not
move, and a drag in progress keeps its capture. A right press does one
thing instead. It first closes any open popup it lands outside, as a
left press would, and is then delivered as `Event::ContextRequest {
x, y }` to the node under the point and on up its ancestors until one
consumes it, which is what a context menu opens on. Its release, and
every middle event, reach nothing.

The gate presses each of six widgets with each secondary button and
checks every one of those effects, with the left button at the same
point as the accept direction:

```text
{{#include ../../crates/fulgurite-shell/tests/secondary_button.rs:secondary_presses_nothing}}
```

The filter sits before pass 1 rather than in pass 2's activation, where
a first draft put it: a right *release* used to activate, but a right
*press* also acted in pass 1 on every widget that matches any press — a
collapsible toggled, a tab selected, a slider captured — and only a
filter ahead of pass 1 stops both. Middle-click paste and right-button
drags are therefore not supported. The numbers and the injections are in
`docs/results-desktop-integration.md` (T90.2).

## Focus

Focus is the framework's, not each widget's. `NodeDesc` carries a
`FOCUSABLE` flag, the pass walks focusable siblings for tab order, and
the **focus ring is a `Style` property**.

That last one is a deliberate choice with a real consequence: a
stylesheet sets `focus_ring` once and *every* focusable widget gets one,
including custom widgets that implement nothing at all. A visible focus
indicator is the difference between a keyboard user being able to use an
application and not, and this is the cheapest way to make it the default
rather than a thing each widget must remember.

**Disabled is a style too** (M57/A16). `Patch::disabled(true)` makes
a node, and everything inside it, refuse hits, focus and activation. It
paints faded, and the agent reports it as disabled. It is a `Style`
field for the reason the ring is: it cascades, so a rule can switch a
whole form section off, and the cascade carries the flag down to
everything the section holds, which is what fades it (M97/T97.6). A
`:disabled` rule still matches only a node disabled by a rule of its own.

`focus_visible` distinguishes keyboard focus from pointer focus, so a
click does not leave a ring behind. The ring itself is drawn by the host,
once per frame, around the focused node — no widget draws its own
(M57/A6; the frame chapter says why). Visibility is one field on the
input state rather than a per-node flag — there is one focus, and storing the answer per node
would have grown `NodeState` for every node of every tree to say
something about one of them.

## Entering and leaving the view

A node whose table entry carries `NodeDesc::WATCHES_VIEW` is told when it
comes into view and when it leaves (M85/T85.3). The host lists those
nodes once, when it is built, and after every `place` asks of each one
whether its rect meets the window **and** every ancestor that clips its
children — a scroller's content below the fold is in the window and out
of the scroller, and only the second question says so. A change is
delivered on the next pump: `Event::Visibility { visible }` to the node
and its ancestors, then the node's own handler, asked with
`NodeSel::visibility(i)`. That is a sentinel no activation sends, so a
click cannot reach a visibility handler:

```text
{{#include ../../crates/fulgurite-shell/tests/pop_visibility.rs:visibility_handler}}
```

While a change waits, `next_deadline_ms()` answers `Some(0.0)`, so a
window that sleeps until its next deadline wakes for the pump that
delivers it, and the handler's write is drawn one frame after the frame
that placed the node in view. It is a host pass and not a per-node tick:
a tree that watches nothing pays one empty-slice check per frame. The
gates and their numbers are in `docs/results-layout-input.md` (T85.3).

## Where this runs

Step 1 of [the frame](./frame.md): the queue is drained before anything
else, every event goes through `pass::dispatch`, and if any handler
returns handled the tree is marked invalid. Then the bindings, then
layout.

## Deferred work: spawn, batch, chain, cancel, subscribe

Everything above happens inside one frame. Work that *cannot* — a file
read, an HTTP request, a timer — goes through a different seam, and the
shape of that seam is decided by one rule:

> **No code reference may be held by in-flight work.**
> — `docs/events-decision.md`, rule 3

A hot reload rebuilds the widget tree through the new build's boot, but
it cannot reach into a pending future and swap the pointer that future
captured. Work in flight would complete into the *old* library's logic —
safe, because the old library is never unloaded, and still last week's
code.

So everything at this seam is **data**.

### The two queues

A handler is `fn(&mut S, &EventCtx)`: it reaches the application and
nothing else. It has no host, no spawner, and it cannot be given one. So
asking for work is a value pushed into a queue, exactly as input is a
value pushed into one:

| direction | type | carries |
|---|---|---|
| into the frame | `inbox::Inbox<A::Msg>` | results, applied by `App::apply` |
| out of the frame | `deferred::Outbox<N>` | requests, as `Descriptor { kind, step, payload }` |
| out to the window | `request::Requests` | platform requests (a screenshot, a clipboard read or write, a window to open or close), each carrying the application's tag — and posts to another window, each carrying a `Descriptor` |

**The outbox is as large as the application makes it.** `Outbox<N>`,
and the `Timers<N>` and `Subs<N>` beside it, take their capacity as a
const generic with no default: a firmware with one timer holds one
slot, and an application that fans out a hundred requests in a frame
can hold a hundred. `App::outbox` answers `Some(&mut self.outbox)`
whatever `N` is, because the hook hands the table out with its length
erased (`AnyOutbox`). A full table refuses the push and counts it, and
the counts are readable: `Host::refusals`, and the agent's
`app.diagnostics`. `docs/results-embedded.md` ("Capacities are the
application's") has what a slot costs.

The host drains the outbox *after* dispatch, so a descriptor a handler
pushed this frame is spawned on this frame, and pairs each one with a
job `fn` that `App::job_for` returns **from the currently loaded build**.
That is the moment the code pointer is read, and it is gone again before
the result comes back.

Where a job then runs is the program's choice. A window starts a small
thread pool, sized by `Program::workers` or for the machine. An
application that already has an executor, or a test that wants to say
when work runs, gives the program its own with `Program::spawner`: the
function is handed the pool's caps and returns the `Spawner` every host
built from that program installs instead.

**A descriptor the application can answer without a job, it answers at
the drain.** `App::now` is asked first, for every descriptor: return
`Some(message)` and it is applied on the spot, before the bindings run,
so what it changed is painted by the frame that drained it. Return
`None`, the default, and the descriptor is a job's. No thread and no
channel is involved, which makes this the route a timer takes on a
target without `std`, where there is no spawner: the queue, the timers
and the drain are `fulgurite::deferred`, and they build on the leaf
tier (`docs/results-embedded.md`, "A timer, below std", has what one
costs a firmware).

A derived application names the three hooks beside its message type:
`#[app(msg = Tick, apply = took)]` and `#[app(timers = table, outbox =
queue, now = answer)]`, where `table` and `queue` hand out the
application's own fields and `answer` is the `fn(Descriptor) ->
Option<Msg>` above ([the attribute reference](./attributes.md)).

### A chain is an index, not a closure

iced writes `task.then(|out| next)`. That closure is held across an
await, which is precisely what rule 3 forbids. The way out is the move
this architecture already made for handlers: identity became
*positional*, so **the next step is an index**.

A completion says which step produced it; `App::apply` decides what
happens next, and what happens next is itself data — finish, or another
descriptor. `App::job_for` dispatches on `(kind, step)`, so the step
*is* the chain.

A window's hot swap relies on this. The old session saves every job its
host had in flight as `(kind, step, payload)`, and the new build spawns
each one through its **own** `App::job_for`. A chain whose first step
was running at the swap therefore finishes under the new step function.
`just window-reload-demo` checks this across a real dylib swap with
`fixtures/chain-app`. If the re-issue is dropped, the chain never
finishes. If the continuation is held as the old build's function
pointer, it finishes with v1's answer, which is rule 3's defect shown
rather than described (`docs/results-tasks.md` T49.10).

**Across a swap, delivery is at least once.** The old build's worker
cannot be stopped from outside, because a thread cannot be. The old host,
dropped by the swap, tells every job it started to stop, so a body that
asks `is_stopped` returns; one already past its last check finishes into
an inbox that nobody drains. Its job runs again under the new build, so a
job with a side effect may perform it twice. A running subscription is not
re-issued: the new build starts whatever its application declares, and
the old one's body, told to stop, returns (M94/T94.24). Nor
is a job spawned before the application's last cancel, whose results
the drain would have dropped anyway (M91/T91.36).

`just hot-demo` shows the same shape on a fixture's own loader, which
holds the descriptor itself. No framework code is on that path.

### Batches, cancellation and subscriptions

There is no batch *type*: a batch is several descriptors pushed
together. It promises that all of them run and **nothing about the order
their results arrive in**.

Cancellation is an **epoch**. Every job's sender is minted at one, and a
result carrying any other is dropped at the drain and counted. What that
honestly means: the result is dropped, *the work is not stopped* — a
thread already running runs to completion and its output is discarded.
A hot reload deliberately does **not** bump the epoch, because a result
is data and the new build can read it.

**A cancel ends jobs, not subscriptions** (M94/T94.0,
`docs/plan-review-fixes-282f4ac4.md` D1). A subscription the application
still declares is not restarted, so its sender is minted at an epoch no
cancel reaches; before that, cancelling one search silenced every clock
and video stream for good while the host still reported them running
(R-h-shell-2, `docs/results-review-282f4ac4.md`). A subscription ends
when it is no longer declared, below. Nor does a cancel silence a sender the application
holds itself (`Host::sender`): it is neither a job nor a subscription,
and it delivers until the application drops it (D6, the owner's
recommended answer, built pending confirmation).

A subscription's identity is `(kind, key)` — values, diffed each frame
against what is already running. iced hashes a recipe; hashing code
would mean two builds that format a URL differently restart every
subscription on reload.

A subscription that is no longer declared is **told to stop**, which an
epoch cannot do for a single job (M84/T84.7). The host sets a flag on
that job; the body asks `Sender::is_stopped` between units of work and
returns, and the drain drops anything it sent that had not been applied,
counted as `Host::stopped_dropped`. The stop is cooperative: a body that
never asks runs on, but its results are still never applied. A re-keyed
subscription is a stop and a start, so a seek's old stream ends rather
than interleaving with the new one (`docs/results-tasks.md` T84.7).

### A stream is a slot, not a queue

A job that reports many values — a download's progress, a search's
partial results — is iced's `Sipper`. Here it is a job body that calls
`Sender::progress` instead of `Sender::send`. A sent message goes
through the bounded channel and is refused when the channel is full; a
progress value **replaces** the value in a one-value slot on the job's
own ledger entry and never touches the channel (M88/T88.1). The host's
pump takes each fresh slot before it drains the channel, so a stream
shows at most one value per frame, the newest, and **the last value is
always shown**: the job stays in flight until its slot has been taken.
A value that a newer one replaced before any frame read it is counted
as `Inbox::coalesced`, never queued, so nothing blocks and nothing is
refused. Through `send`, the stream below lost 9,744 of its 10,000
values and its last one (`docs/results-tasks.md`, M88 baseline and
T88.1):

```text
{{#include ../../examples/tasks-demo/src/main.rs:sip}}
```

There is no closure to hold across a swap: the body converts each
value on the worker, in the build that spawned it, and a sipper in
flight at a hot swap is re-issued like any other job, so it finishes
with the new build's values.

A timer is a **deadline**, not a thread that sleeps. A firing is a
descriptor pushed into the outbox, answered like any other: by
`App::now` in the same frame, or by a job. The host publishes
its earliest pending deadline and the window's loop waits until that
instant — without which a timer on an idle window would never be
checked, because `ControlFlow::Wait` produces no frames. Waking is not
enough on its own: the timers are ticked by a frame, so the window also
asks for one when it wakes there. Until M47 it did not, and a 120 ms
timer on an idle window ticked once in three seconds while the live
gate stayed green (`docs/results-tasks.md` T28.12 has the figures and
why the gate could not see it).

How long to sleep after a frame, and which wake is a frame, is not the
window crate's own: it is `fulgurite::pacing`, a handful of functions on
plain durations in the core, so a host with a different loop (another
window system, a device, a test on a fake clock) applies the same rule
and cannot leave that step out.

### A platform request is answered by tag

Some work only the window can do: a screenshot needs the renderer, a
clipboard read the platform. Neither is a job, because no job body on a
worker can reach either, so they are the third row of the table above.
A handler, an `apply` or the boot pushes a `Request` holding a tag the
application chooses onto its `request::Requests` (`App::requests`), a
queue whose capacity the application writes (`Requests<8>`) and whose
refusals the agent publishes beside the outbox's. The
window drains the queue on every frame, after it has decided whether to
present, and after every agent call, and answers each request before it
returns (M88/T88.3).

An answer comes back by tag through `App::answered`, **in the build
loaded when it arrives**, and the message it returns is applied inside
that same call, not queued for a later frame. So a hot swap never meets
a converted answer in flight: a request taken from the old build and
answered after the swap is read by the new one, and an answer applied
before the swap is kept state like anything a handler wrote
(`just window-reload-demo`, `docs/results-tasks.md` T88.3). A screenshot
answers with what the renderer drew, the frame on screen:

```text
{{#include ../../examples/tasks-demo/src/main.rs:shot}}
```

A request is not a job: a cancel drops results in flight, but it does
not withdraw a request the window has already taken.

### Data between windows is a post

Two windows of one program are two applications, each with its own
state, and nothing is shared between them: a hot library holds one copy
of a global per loaded build, so process-wide state would split at the
first swap. What one window tells another is a request beside the
others, `Request::Post`, carrying the same `Descriptor` an outbox entry
does and addressed by the target window's key (M89/T89.4,
`docs/plan-windows.md`). In `examples/two-windows` the list posts the row
that was clicked to the detail window it opened:

```text
{{#include ../../examples/two-windows/src/main.rs:post}}
```

The window delivers it to the target as `Answer::Posted { from, desc }`
under the unsolicited tag, and the target's `App::answered` turns it into
its own message, in the build loaded when it arrives, exactly as a
platform answer is:

```text
{{#include ../../examples/two-windows/src/main.rs:posted}}
```

The target is asked for a frame, so a detail that is open and idle draws
the post on its next frame rather than its next input; a post to a key no
open window has is dropped and counted (`app.windows`' `posts`). `just
windows-drive` phase 3 drives both (`docs/results-windows.md` T89.4).

### Failure is a result too

A job that panics, and a spawn the OS refuses, both deliver a failure
through `App::failed` and are applied like any other message. Left
alone, a panicking job unwinds, its sender drops, and a chain waiting on
that completion stalls forever with nothing observing it.

### Seeing it work

`examples/tasks-demo` does all five, and `just tasks-drive` clicks every
button through the agent endpoint under both invalidation strategies,
checking each action's *consequence* rather than that something changed.
The numbers it prints — and what each of M28's parts cost — are in
`docs/results-tasks.md`.
