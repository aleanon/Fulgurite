# Decision: the seams M92 builds on — the frame driver, fonts, text paint, device pixels

*2026-11-17. M92/T92.4 (`docs/plan-goal-fixes-d06e7bec.md`). A decision
record, no code. Written from the code at `11becefa`; every line number
below is at that commit. Nothing here is measured, bar one compile probe
in section 3: each decision names the task that builds it and the kill
that task carries, and that task records where building proved it wrong.*

**Paths are shortened.** `core/` is `crates/fulgurite/src/`, `shell/` is
`crates/fulgurite-shell/src/`, `winit/` is `crates/fulgurite-winit/src/`,
`reload/` is `crates/fulgurite-reload/src/`, `wgpu/` is
`crates/fulgurite-wgpu/src/` and `fw/` is `fixtures/embedded/src/`.

**Names.** A name for something that does not exist yet appears only
inside a fenced block. The sketches are `text` blocks: they show shape
and do not compile. The building task chooses the final names.

## The decisions in brief

| # | question | decision | built by |
|---|---|---|---|
| 1 | the driver | one sequencer in the core that owns the frame's order and its portable state; a host supplies storage, a sink, a measurer, elapsed time and ten required hooks; pacing is a separate pure function on durations | T92.30, T92.34, T92.35 |
| 2 | the agreed stream | what `Recording` hands `Retention::observe`, under `Scaled`; folded by a retention, not by a new painter | T92.30 |
| 3 | a fired timer below std | the application answers a descriptor with a message at once, and the driver applies it in the same frame | T92.31 |
| 4 | fonts across a reload | the source goes to the loader as data; one stack comes back as a shared trait object; `FontStack` is not stamped | T92.10, T92.11 |
| 5 | text paint | a two-method trait in the core: place a run, give a glyph's coverage; placements stay the renderer's; fontdue is a feature split | T92.16, T92.26 |
| 6 | the device canvas | a separate small painter in its own crate, over a band the caller lends; shared scalar kernels in the core; opaque destination | T92.41 to T92.43 |

## 1. The driver

### The facts

**The loop as the std host runs it.** A window calls `Session::frame`
once a redraw (`winit/lib.rs:993`). `Local::frame` is the whole
sequence (`shell/session.rs:1052-1084`):

| step | where | needs std or alloc |
|---|---|---|
| a panic is shown: draw its screen and run nothing | `shell/session.rs:1055-1058` | std (unwind) |
| one guarded entry around everything below | `shell/session.rs:1061`, `shell/lib.rs:759` | std (unwind) |
| **tick**: timers fire into the outbox | `shell/lib.rs:2831-2851` | no; gated by module placement |
| tick: wheel-end, hover-intent and long-press clocks | `shell/lib.rs:2861-2913` | the long press calls `pass::request_context_at`, std-gated (`core/pass.rs:763`) |
| tick: `App::tick`, and a change marks everything | `shell/lib.rs:2914-2918` | no |
| **pump**: settle overlay focus, both ways | `shell/lib.rs:2194`, `2198` | no |
| pump: each queued event: menu event, dispatch, drawn-menu choice, accelerator and key hook, long-press feed, touch promotion, linger and wheel-end arming | `shell/lib.rs:2199-2255` | dispatch no; the three hooks are `Box`ed (`shell/lib.rs:426-433`) |
| pump: deliver visibility changes | `shell/lib.rs:2338-2357` | alloc (three `Vec`s, `shell/lib.rs:233-244`) |
| pump: cancel, subscription diff | `shell/lib.rs:2366-2378` | std (inbox, threads) |
| pump: drain the outbox into jobs | `shell/lib.rs:2389`, `1706-1731` | std (`App::job_for`, the spawner) |
| pump: mark what was handled; mark hover, press and focus moves | `shell/lib.rs:2405-2422` | no |
| pump: progress slots, inbox drain, `App::apply`, marks, ledger prune | `shell/lib.rs:2456-2506` | std (mpsc) |
| pump: `App::update_marked` | `shell/lib.rs:2516-2524` | no |
| pump: a sheet keyed on state | `shell/lib.rs:2537-2544` | alloc (`Box`, `Rc`) |
| pump: the idle skip | `shell/lib.rs:2562-2590` | no (its oracle call is std) |
| pump: cascade owed arenas inside the marks | `shell/lib.rs:2603-2619` | no |
| pump: layout, place, visibility watch, finite check | `shell/lib.rs:2627-2670` | no (the watch is alloc) |
| pump: paint as `Scaled(Recording(list, retain))`, overlays, focus ring | `shell/lib.rs:2675-2706` | the list is alloc; the painters are not |
| pump: whether focus is owed to an overlay | `shell/lib.rs:2710-2730` | no |
| pump: `Retention::finish` | `shell/lib.rs:2736` | no |
| pump: the shadow oracle | `shell/lib.rs:2747-2750` | alloc, feature-gated |
| pump: remember and clear the marks | `shell/lib.rs:2756-2757` | no |
| pump: settle overlays opened or closed by this paint | `shell/lib.rs:2766-2774` | no |
| pump: counters and stage times | `shell/lib.rs:2323`, `2776-2783` | std (`Instant`) |
| ask `App::images` inside the guard | `shell/session.rs:1070` | no |
| **tick(0)**: is anything still moving | `shell/session.rs:1074` | no |
| the next deadline, with the application's wake asked guarded | `shell/session.rs:868-871`, `shell/lib.rs:2972-2991` | no |

Every pass the table calls is in the core and builds without std:
`core/pass.rs:163` (paint with overlays), `:341` (dispatch), `:860`
(deliver), `:1722` and `:1779` (overlay settle), `:2156` (focus
publication). So are `InputQueue` (`core/event.rs:769`), `LongPress`
(`core/gesture.rs:155`), `Scaled` (`core/display.rs:1807`), `Recording`
and `Streaming` (`core/retain.rs:939`, `:882`).

**The loop as a firmware runs it** (`fw/bin/firmware_interactive.rs`):
cascade (`:56`); a frame that is `pass::layout_with` then `pass::paint`
straight into the fixture's `Checksum` (`:58`, `fw/lib.rs:379-390`);
plain `pass::dispatch` for a press, a release and a character
(`:64-70`); marks made by hand for the node the script knows it hit
(`:67`, `:71`); focus set by hand (`:69`); `update_marked` (`:73`); a
second frame (`:74`). It omits: tick and every clock, overlays in paint,
dispatch and settle, the hover, press and focus marks, `Scaled`,
retention, the focus ring, touch promotion, the idle skip and the
deadline. `fw/bin/fwq.rs:218-253` has the same shape.

**Pacing** is three functions on winit's types: `next_frame` takes an
`Instant`, a `Duration` and a `ControlFlow` (`winit/lib.rs:340-357`),
`control_flow_for` turns milliseconds into an `Instant`
(`winit/lib.rs:788-792`), and `soonest_wait` folds the windows
(`winit/lib.rs:1708`). `present_needed`, `present_retry` and `take_own`
beside them already name no winit type (`winit/lib.rs:261-322`).

### Options

- **A. One sequencer with required hooks.** The order is written once.
  A host cannot omit or reorder a step. Costs: a generic struct with
  five parameters; one more stack frame above layout; the firmware's
  `.text` grows by whatever does not inline away.
- **B. Shared phase functions, each host keeps the order.** Smallest
  `.text` risk and no hooks. It does not close the finding: the firmware
  omits steps today because the order is the host's, and T92.30's
  injections ("update before dispatch") would be faults in a host, not
  in shared code.
- **C. Move `Host` into the core under `alloc`.** One loop for every
  allocating host. The leaf tier has no allocator, so every firmware
  stays hand-assembled, which is the finding.

### Decision: A

The driver is a struct in the core that owns the frame's **portable
state** and its **order**. It stores no hook, painter, measurer or
application: each is borrowed for one call. So it holds no code
reference, and rule 3 of `docs/events-decision.md` has nothing to check.

*(As built, the queue's parameter is its slots and not a count:
`Driver<R, I, O, [Event; 8]>` on a device, a `Vec<Event>` in the std
host, so a program can size its window's queue; M92/T92.99. The sketch
below is the decision as it was taken.)*

```text
// core, no alloc. State that is `Host` fields today (shell/lib.rs:219-382).
pub struct Driver<A: App, R: Retention, I: Invalidation, O: OverlaySink, const Q: usize> {
    pub input: InputState,
    pub queue: InputQueue<Q>,
    pub overlays: O,
    pub retain: R,
    pub invalidation: I,
    // private: overlay focus held, focus owed, wheel-end and linger clocks,
    // long press, primary touch, arenas owed, last damage, last marks.
}

// Borrowed for one call. The host owns all of it.
pub struct Parts<'a, A: App> {
    pub app: &'a mut A,
    pub styles: &'a mut [Style],
    pub states: &'a mut [NodeState],
    pub sheet: &'a [Rule],
    pub palette: &'a Palette,
    pub size: (u32, u32),      // physical
    pub scale: f32,
}

pub struct Frame {
    pub handled: bool,
    pub skipped: bool,
    pub damage: Damage,
    pub animating: bool,           // the tick(0) query, asked by the driver
    pub more: bool,                // ask for another frame now
}

impl Driver<..> {
    pub fn post(&mut self, ev: Event);
    // What a host loop calls: tick, pump, tick(0), in that order.
    pub fn frame<H: Hooks<A, I>>(&mut self, p: Parts<A>, h: &mut H, dt_ms: f32,
        metrics: &mut dyn TextMeasure, sink: &mut dyn Painter) -> Frame;
    // The two halves, public for tests and for `Host::tick` and `Host::pump_with`.
    pub fn tick<H: Hooks<A, I>>(&mut self, p: Parts<A>, h: &mut H, dt_ms: f32) -> bool;
    pub fn pump<H: Hooks<A, I>>(&mut self, p: Parts<A>, h: &mut H,
        metrics: &mut dyn TextMeasure, sink: &mut dyn Painter) -> Frame;
    // Input outside a pump: what `Host::compose` and paste run first (shell/lib.rs:2268).
    pub fn intake_now<H: Hooks<A, I>>(&mut self, p: Parts<A>, h: &mut H) -> bool;
    // Paint the frame already laid out into another sink, unobserved by retention.
    pub fn replay(&mut self, p: Parts<A>, sink: &mut dyn Painter);
    // `Host::next_deadline_with` (shell/lib.rs:2972), minus the host's own entries.
    pub fn deadline_ms(&self, p: Parts<A>, wake: Option<f32>) -> Option<f32>;
}
```

**The order the driver fixes.** D is its own step, H a hook:

```text
 1. D  tick: timers into the outbox; the three clocks; App::tick
 2. D  settle overlay focus
 3.    per event: H app_event for a menu event; else D dispatch, then
       H claimed if a node took it, else H unclaimed; D long-press feed,
       touch promotion, linger and wheel-end arming
 4. H  after_dispatch
 5. D  drain the outbox (section 3): the application's own answer first,
       H spawn for the rest
 6. D  mark what was handled; mark hover, press and focus moves
 7. H  deferred_in; D marks for what it applied
 8. D  App::update_marked
 9. H  after_update
10. D  the idle skip; on a skip, H finished and return
11. D  arena cascade; layout; place; H placed
12. D  paint: Scaled(Recording(sink, retain)), overlays, focus ring
13. D  focus owed; Retention::finish
14. H  finished
15. D  remember and clear the marks; settle overlays
16. D  the tick(0) query
```

```text
// core. Every method is required (plan §1 rule 4): a host that has nothing
// to do at a point writes an empty body, and a new point breaks every host
// at compile time. Statically dispatched, so an empty body costs nothing.
pub trait Hooks<A: App, I: Invalidation> {
    fn app_event(&mut self, cx: &mut Cx<A, I>, ev: &Event) -> bool;      // shell/lib.rs:2202
    fn claimed(&mut self, cx: &mut Cx<A, I>, by: &Consumed) -> bool;     // :2211 drawn menus
    fn unclaimed(&mut self, cx: &mut Cx<A, I>, ev: &Event) -> bool;      // :2222 accelerator, key hook
    fn after_dispatch(&mut self, cx: &mut Cx<A, I>, by: &mut Consumed) -> bool; // :2338-2378
    fn spawn(&mut self, cx: &mut Cx<A, I>, d: Descriptor);               // :1714-1729
    fn deferred_in(&mut self, cx: &mut Cx<A, I>) -> Applied;             // :2456-2506 {changed, more}
    fn after_update(&mut self, cx: &mut Cx<A, I>);                       // :2537 sheet key
    fn placed(&mut self, cx: &mut Cx<A, I>, window: Rect);               // :2657 visibility watch
    fn finished(&mut self, cx: &mut Cx<A, I>, f: &Frame, metrics: &mut dyn TextMeasure); // :2579, :2747 oracle
    fn stage(&mut self, s: Stage);                                       // :2569-2782 times, counts
}
// Cx lends the hook the application, the styles, the states and the
// invalidation for the length of the call.
```

**What cannot move, and where it goes.** Every step the first table
marks "no" moves into the driver, with its state. The rest:

| piece | why | where |
|---|---|---|
| the panic guard and its screen | `catch_unwind` | `Local`, around the driver call, as today |
| the agent's pump and journal | serde, the agent crate | `Live`, above the session, as today (`shell/session.rs:1533`) |
| the shadow oracle | a second set of `Vec`s, a feature | the finished hook, at the same point in the order |
| inbox, ledger, spawner, subscriptions, cancel | mpsc, threads | the after-dispatch, spawn and deferred-in hooks |
| requests and answers | the std request queue | `Host`, between frames, as today |
| key, menu and tray hooks; the sheet source and key | `Box`, `Rc` | the app-event, claimed, unclaimed and after-update hooks |
| visibility watching | three `Vec`s | the after-dispatch and placed hooks |
| stage times and pass counts | `Instant` | the stage hook |
| the long press's context request | `pass::request_context_at` is std-gated | inside the driver, under the same gate, until that pass is un-gated |
| composition and paste | they carry strings (`shell/lib.rs:3017`) | `Host` methods that call the driver's intake entry |

**What stays in `Host`:** the storage (styles, states, the list, the
sheet, the palette, the fill table), the hooks above, and everything
between frames: `set_stylesheet`, `resize`, `set_scale`, `adopt`,
`restore`, `reload`, `answer`. `Host::pump_with` becomes: clear the
list, set its bounds, call the driver with the list as the sink.

**How a host with no allocator runs it.** It owns the driver, with
`Streaming` or `Rebuild`, `Boundaries` at its own size, an overlay sink
at its own size (or `NoOverlays`), and a queue at its own size. It owns
`[Style; N]` and `[NodeState; N]`. Its hooks are a unit struct with
empty bodies. There is no clock trait: the host
passes elapsed time in and reads a relative deadline out, which is how
`Host::tick` and `Host::next_deadline_ms` already work
(`shell/lib.rs:2813`, `:2953`).

**Pacing is the second seam, and it is a function, not a trait.**

```text
// core. No clock type: every time is a Duration from the frame's start.
pub struct Asked { pub moving: bool, pub deferred: bool,
                   pub deadline: Option<Duration>, pub poll: Option<Duration>,
                   pub interval: Duration }
pub enum Wake { Frame, Poll }
pub struct Next { pub frame_now: bool, pub sleep: Option<(Duration, Wake)> } // None: until input
pub fn next(a: Asked) -> Next;                           // winit/lib.rs:340 `next_frame`, on durations
pub fn deadline(ms: Option<f32>) -> Option<Duration>;    // winit/lib.rs:788's fallible conversion
```

`present_needed`, `present_retry` and `take_own` move beside it
unchanged. A window host keeps what only it can do: add a `Duration` to
its own `Instant` (checked, as `winit/lib.rs:790` does) and fold several
windows. The poll wake keeps M91's rule that a live sheet's poll is a
wake that asks, not a frame (`winit/lib.rs:1024`).

**Where it lives:** the core, in one new module. The pacing function
ships whether or not the driver does.

### Reason

Each of the firmware's omissions is a place where order was the host's.
Hooks are static because the firmware's are empty and must vanish. They
are named points, not one catch-all method, because a wildcard arm drops
a new point in silence, which is the `Deferring` defect (AGENT.md).
The replay entry exists now because T92.43 needs a second paint walk
and retention must not observe a frame twice.

### Costs

- **Firmware bytes:** unknown until T92.30 builds the twin. The bound is
  K4 on `firmware_interactive` (plan §1: 550 B on the `size` profile
  since D15, 2026-11-18; it was 1,000 B on `release` when this was
  written). The basis for
  expecting a risk: one out-of-line method nothing called linked 956 B
  in this fixture (`docs/results-embedded.md`, M82/T82.5).
- **Stack:** one frame above the layout recursion. The measured cold
  frame has 112 B under the model (plan, T92.30), so this is the clause
  most likely to fire.
- **RAM:** the fields `Host` holds today, at sizes the consumer chooses.
- **Type parameters:** five, against the one axis
  `docs/00-handoff-static-tree.md` §8 asks for. They are the host's, as
  `Host`'s three are: no widget signature carries one.
- **`dyn` on the hot path:** none added. The measurer and the sink are
  already `dyn` (`shell/lib.rs:2322`, `core/pass.rs:144`).
- **API:** `Host`'s public `input` field moves; `Host::tick` and
  `Host::pump_with` keep their signatures.

### What would prove it wrong, and the fallback

T92.30's kill: the driver twin's `.text` exceeds the completed
hand-assembled twin's by more than K4, or `just stack` fails without
refitting `STACK_BASE_BYTES`. T92.34's kill: a frame-arm row above its
parent's spread, `just idle-count` above its bounds, or a non-zero
`alloc_gate.rs` arm. The fallback is the plan's: that host keeps its
loop and the finding closes `decided-against` with the number. Whatever
fires, the state struct's list of fields and the pacing function are
still correct and are kept.

### Built — T92.30 and T92.34 (2026-11-18), and where it differs

The driver is `fulgurite::driver::Driver`, its hooks `driver::Hooks`
and what a host lends `driver::Parts`. The order above is the order
built. Six things are not as the sketch has them:

- **Four type parameters, not five.** The application is a parameter
  of each call and not of the type, so the driver names no application
  and is data across a hot swap.
- **The input state is lent, not owned.** It is in `Parts` with the
  styles and states. Dispatch already took it as a borrowed argument,
  and a host reads it between frames (where focus is, what the pointer
  is over): 367 call sites address it as the host's. So `Host::input`
  stays where it is, and the API cost above is not paid.
- **The sheet is a hook, and the hooks are eleven.** The after-update
  hook may replace the sheet (a sheet keyed on state), so `Parts` cannot
  lend it for the whole call; the arena cascade asks `Hooks::sheet`.
- **The hooks name their sink.** `Hooks::Sink` is the painter type the
  host's frames go to. The placed hook is handed it before paint, which
  is where a list is cleared (a skipped frame never reaches it and
  keeps the list it has), and the finished hook is handed it after,
  which is where the shadow oracle reads the frame it judges.
- **The claimed hook answers nothing.** A node took the event, so it
  counts as handled whatever the host does next.
- **Stage times are intervals between hook calls.** `Hooks::stage` is
  called as each stage ends, and the `std` host reads one clock there.
  The visibility watch and clearing the list are inside the paint
  stage's interval; they were outside every stage before.

**T92.30's kill fired, on both clauses.** On the `size` profile the
driver twin's `.text` is 4,040 B over the completed hand-assembled
twin's against a bound of 550 B, and a cold frame through the driver
uses 1,480 B of stack against a model of 1,328.
`docs/results-embedded.md` ("The frame driver, on a firmware") owns the
figures and says where the bytes are. The fallback is taken: the
firmwares keep their own loops, and `just driver-twins` fails if the
difference ever comes within the bound. One cost above was wrong: under
`Rebuild`, `Recording` is not free on a firmware. Its hashing is linked
through the painter's vtable, 1,446 B of the 4,040.

**T92.34: `Host` runs on it.** `Host::pump_with` and `Host::tick` are
the driver's `pump` and `tick`, with `crates/fulgurite-shell/src/hooks.rs`
as the hooks; `Host::driver` is public. What moved into the driver is
the input queue, the overlays, the retention, the invalidation, the
three clocks, the touch that drives the pointer, the arena debt and the
last frame's damage and marks. `docs/results-frame-cost.md` ("One
frame loop") has what it measured against its kill.

### Built — T92.35 (2026-11-18), and where it differs

The pacing is `fulgurite::pacing`, in the core, with no feature and no
clock type. The window crate's loop runs on it, and so does a headless
host on a fake clock built on the driver directly
(`fixtures/driver-gate/tests/pacing.rs`), which is the driver's second
host too now that no firmware is one. Five things are not as the
sketch has them:

- **The answer keeps both times.** `pacing::Next` has the next frame's
  time and the poll's, with `Next::sleep` as the sooner. The sketch
  answered only the sooner and which wake it was, but a host needs the
  other one after the first has passed: a poll that found nothing is
  re-armed and the deadline still stands.
- **Which wake came due is a function**, `pacing::woke`, generic over
  the host's clock (a `Duration` on the fake clock, an `Instant` in the
  window). It is where "a deadline that passed asks for a frame" is
  written, so M47/T47.1's defect cannot be re-made in one host: the
  headless host draws 0 frames where it draws 25 when this function
  never answers a frame.
- **Folding several windows uses the same rule** (`pacing::sooner`),
  on the host's instants.
- **Milliseconds convert through integers**, not through seconds.
  `ms / 1000` is inexact in `f32` for almost every period, and a host
  that sleeps exactly to a deadline (a fake clock, a hardware timer)
  then ticks a hair short of it. `pacing::deadline` and
  `pacing::elapsed_ms` are exact both ways for whole milliseconds. The
  furthest deadline is about 584 years, where it was about 5.8e11 years.
- **The retry decision prints nothing.** The core has no stderr; the
  window prints its one line when the streak passes the bound.

`present_needed`, `present_retry` and `take_own` moved unchanged
otherwise, and their unit tests with them. **Since M92/T92.67 `Asked` and `present_needed`
carry `visible`** (R-g-desk-6): a surface the platform says is covered
paces no motion and presents nothing (`docs/results-frame-cost.md`,
"Covered"). Only where the platform says so: a minimised X11 window and
Wayland are told nothing, an open limit (R-h-platform-4).

## 2. The stream two hosts must agree on

### The facts

`Host` paints as `paint → Scaled(Recording(list, retain))`
(`shell/lib.rs:2702-2706`). `Recording` hashes every command's content
and hands `(hash, ink)` to `Retention::observe` (`core/retain.rs:962-1215`;
text is hashed by its bytes, `:989-998`). It forwards `defer`,
`in_arena`, `clip_bounds` and `fills` unobserved (`:1144-1162`), and
reports a glass panel's source through `observe_dep` (`:1128`).

The firmware paints into the fixture's `Checksum` (`fw/lib.rs:207-323`):
a different fold, with its own tags, of logical coordinates (no `Scaled`
sits before it, `fw/lib.rs:389`), that also folds the baked face's
coverage (`fw/lib.rs:264-283`).

### Options

- **A. The fixture's `Checksum` on both sides.** It exists. It is
  outside the core, so each host decides where to put it, and two hosts
  can feed it different spaces. It folds a face's bytes, which is not
  the loop's business.
- **B. Compare display lists.** Needs `alloc`, so the device cannot take
  part, and a text command holds a range into a buffer, not the text
  (`core/display.rs:176`).
- **C. The stream retention already sees.** No new painter.

### Decision: C

**The stream is the ordered sequence of `(hash, ink)` pairs that
`Recording` hands `Retention::observe`, and the sources it hands
`observe_dep`, for one frame.** It is taken under `Scaled`, so it is in
physical pixels, and it covers the tree, every overlay round and the
focus ring. A skipped frame contributes nothing.

**The wrapper both hosts pass it through is `Recording` itself.** The
fold is a retention: a fourth, small implementor of `Retention` whose
`observe` folds the hash, the ink's four bit patterns and a count, whose
`observe_dep` folds the source, and whose `finish` latches the frame's
digest and answers `Damage::All`.

```text
// core, no alloc, 24 B.
pub struct Digest { hash: u64, cmds: u32, last: (u64, u32) }
impl Retention for Digest { /* observe folds; finish latches and answers All */ }
```

Both arms of T92.30's gate build their driver with this retention, so
`Host<A, R, I>` needs nothing new: `R` is already a parameter
(`shell/lib.rs:190`). On a mismatch the std gate re-runs the frame with
a retention that keeps the pairs, and prints the first index that
differs.

### Reason

A new painter wrapper must forward every `Painter` method and silently
drops the one added next. Damage already depends on every command
reaching `Recording`, and the driver puts it in one place for every host.

### Costs

A firmware that uses the digest links `Recording`'s hashing. That is the
gate's twin only: under `Rebuild`, `observe` is empty
(`core/retain.rs:491`). T92.30's `just firmware-delta` shows what it is.
No API breaks. One is recommended: `Retention::observe_dep` is a
provided no-op (`core/retain.rs:434`), and a retention that wraps
another inherits it and loses every glass dependency. Under D4 it
becomes required when the digest is added.

### What would prove it wrong, and the fallback

If two correct hosts disagree about the digest, the stream is wrong. The
known way that happens: the device comparison. `core/num.rs:158`'s
square root is not bit-exact with std's, and a std build may take std's.
So the device's fold is compared with a fold from the fixture's own
`no_std` build run on the host, not with the std gate's. The fallback
for the device half is the two counts no float can move: commands
painted and events handled.

### Built — T92.30 (2026-11-18)

`fulgurite::driver::Digest`, as sketched, and `Retention::observe_dep`
is required (R-g-close-15): a retention that wrapped another without it
left 1,842 px stale under two panels
(`crates/fulgurite-shell/tests/glass_deps.rs`). The device's fold
equals the fold of the fixture's `no_std` build on the host, bit for
bit, so the fallback to two counts was not needed. Under `std` on this
machine the same session folds to the same value as well; the gate does
not rely on that.

## 3. A fired timer below std

### The facts

`Timers`, `Outbox` and `Subs` are fixed arrays (`core/spawn.rs:701`,
`:790`, `:879`) in a module that is std-gated whole (`core/lib.rs:179`).
A firing pushes a `Descriptor` into the outbox (`core/spawn.rs:1015`).
The host pairs it with `App::job_for` and a spawner
(`shell/lib.rs:1714-1722`); the job body is handed a `Sender`
(`core/spawn.rs:79`), which is mpsc and three `Arc`s
(`core/inbox.rs:130-138`); the message arrives at a later pump's
`App::apply` (`shell/lib.rs:2477-2487`). So today a timer costs a job on
a worker and at least two frames. The hooks that expose the three
tables are each std-gated on the trait (`core/event.rs:1174-1248`).

Two things in the arithmetic matter below std. `to_us` multiplies in
`f64` and calls `round` (`core/spawn.rs:917-920`), which the core
library does not have: probed for this record with rustc 1.94 on
`thumbv7em-none-eabihf`, it is E0599. `earliest` divides in `f64`
(`:1042`), and the firmware gate holds soft-`f64` symbols at zero
(`docs/results-embedded.md`, the thresholds). And `advance` divides
`u64` by `u64` (`:1010`), which is a library call on thumb.

The precedent is M88's: `App::answered` turns an answer into a message
in the build loaded when it arrives, and it is applied inside the same
call (`docs/events-decision.md`, "The request case").

### Options

- **A. The application answers a descriptor at once.** A new hook, in
  every tier, from a descriptor to an optional message. The driver's
  outbox drain asks it first and applies the message on the spot.
- **B. Run the job body inline with a sender that needs no std.** One
  path for application code. It needs a second sender type or a sender
  trait, because `JobFn` names the mpsc one, and a fixed ring the body
  writes to. More code below std, and an API split above it.
- **C. Deliver the firing to the tree as an event.** `Event` is `Copy`
  and 16 B (`shell/lib.rs:3017`); a kind and a key are 16 B alone, and a
  timer is not addressed to a node.

### Decision: A

```text
// core, every tier. Provided: `App` is implemented, never wrapped.
trait App {
    /// A descriptor this build answers without a job. `None`: it is a job's.
    fn now(d: Descriptor) -> Option<Self::Msg> { None }
}

// The driver's drain, step 5 of the order:
for d in outbox (as many as it held on entry) {
    match A::now(d) {
        Some(m) => changed |= A::apply(app.state_mut(), m),
        None => hooks.spawn(cx, d),     // std: job_for and the spawner. Below std: counted.
    }
}
```

Timers fire in the tick, the drain runs after dispatch and before
`update_marked`, so a firing is on screen in the frame that found it
due. What `apply` changed is marked as an inbox message's is: everything
for an unsplit application, the bindings' own marks for a split one
(`shell/lib.rs:2488-2496`).

**Rule 3 holds by construction.** The descriptor is three `u64`s. It is
resolved by the build loaded at the drain, and nothing is in flight
afterwards, so there is no ledger entry, no epoch and nothing to carry
across a swap.

**Below std, and staying so (D11):** job bodies, a subscription's
stream, cancel. `Subs` moves as data only. A descriptor nothing answers
is counted, and the count is readable (T92.36's rule).

### Reason

It needs no allocator and no sender. A std application gains a timer
that needs no worker thread and lands a frame sooner. An application
that does not implement the hook sees no change.

### Costs

- **Firmware bytes:** an application without timers answers
  `App::timers` with the provided `None`, statically, so the tick block
  and the hook compile away. T92.31's gate counts the types at 0 on the
  four existing binaries. A timer firmware pays for the table, the
  drain and a 64-bit division.
- **API:** `Descriptor`, `Outbox`, `Subs`, `Timers` and `Advanced` move
  to an ungated module; `timers` and `outbox` lose their gate.
- **The millisecond conversion is rewritten without `f64`.** It does
  not build below std as it stands, and a rewrite that kept `f64` would
  fail the firmware gate. An `f32` input holds 24 bits, so `f32` and
  integers lose nothing.

### What would prove it wrong, and the fallback

T92.31's kill: an unused table costs an existing firmware more than K4,
or the path needs `alloc`. Then timers stay std and the driver takes its
deadline from the host (plan, T92.31).

## 4. Fonts across the hot-reload boundary

### The facts

Four sites outside tests build a stack with `FontStack::system()`, and
nothing accepts one: `Offscreen::with_shaping` (`shell/session.rs:147`),
`Local::with_stack` (`shell/session.rs:752`), the window slot
(`winit/windows.rs:167`) and the shot path (`winit/lib.rs:2926`).

Clones of one stack share every parsed face (`shell/text.rs:50-70`).
Two calls to `system()` share nothing. So a window has two stacks today
in every mode: the session's measurer and the window's renderer.

In a hot session the program is in the library (`reload/lib.rs:1211`)
and the renderer in the loader. Only the mode crosses,
`Session::shaping` (`shell/session.rs:361`). `vector-text` is left out
of the stamp's feature list on the recorded ground that no `FontStack`
crosses (`shell/session.rs:1715-1721`). Each boot of a new build calls
`system()` again and parses again (`shell/session.rs:752`), and under
`shaping` re-reads each face's bytes into a new image's table
(`shell/text.rs:160-165`).

What already crosses by reference: `Arc<dyn Waker>` from the loader to
the library (`shell/session.rs:276`) and `&dyn ImageSource` from the
library to the loader (`shell/session.rs:74`). The stamp hashes the
source of the core, the shell and the reload crate
(`reload/lib.rs:211-219`), and a test classifies every type the session
seam names (`reload/lib.rs:397-470`).

### Options

- **A. The source crosses as data; each side builds its own stack.**
  One required method. Two stacks in a hot session, and a parse per
  swap. An in-process window could still share one.
- **B. The source crosses as data; the library borrows the loader's
  stack as `FontStack`.** One stack. `FontStack` becomes a stamped type
  holding fontdue's `Font`, `vector-text` joins the stamp, and the
  session trait names a type that exists only with fontdue, so a feature
  reshapes a trait (T92.23's rule) and T92.26 cannot drop fontdue.
- **C. The source crosses as data; the library borrows the loader's
  stack as a trait object.** One stack. No concrete font type crosses.

### Decision: C

```text
// shell. Data only: no fn pointer, no trait object. Eq and Hash, so a
// window caches the stack it built by the source it built it from.
pub struct FontSource { pub primary: Primary, pub fallbacks: Fallbacks, pub shaping: Shaping }
pub enum Primary { System, Listed { regular: FaceRef, bold: Option<FaceRef> } }
pub enum Fallbacks { System, Listed(Arc<[FaceRef]>), None }
pub enum FaceRef { File { path: Arc<str>, index: u32 }, Bytes { bytes: FaceBuffer, index: u32 } }
// FaceBuffer: an Arc of a boxed slice (M102/T102.6), so a weak reference
// to a static face's copy keeps two words, not the face.

// shell. The one stack, as the seam sees it.
pub trait Fonts: Send + Sync {
    fn measurer(&self, scale: f32) -> Box<dyn TextMeasure>;       // one per session; owns its scratch
    fn painter(&self) -> Box<dyn TextPaint + Send + Sync>;        // added by T92.16; one per renderer
    fn shaping(&self) -> Shaping;
}

trait Session {
    fn font_source(&self) -> FontSource;                 // required: library to loader, owned data
    fn set_fonts(&mut self, fonts: Option<Arc<dyn Fonts>>); // required: loader to library
}
```

**One path, hot or not.** A session is built with no stack. Whoever
drives it (the window slot, a headless `Program` host, the shot path)
asks for its source, finds or builds the stack for that source, and
lends it back. A second window with an equal source gets a clone of the
same `Arc`. A hot swap whose new build answers an equal source gets the
same `Arc`: nothing is parsed and nothing is re-read. A different source
builds a new stack, and the window calls `Backend::set_font` and
repaints all, as it does for a changed mode today
(`shell/backend.rs:205-215`).

**The consumer supplies data, not code.** A consumer who needs custom
discovery runs it in boot and names the files or hands over the bytes. A
loader that calls back into the library per character would hold the
library's code across a swap. That is the limit this decision records.

**Paths and bytes are owned.** A fallback slot holds a `&'static str`
today (`shell/text.rs:229`). A path from a hot library's source would
point into that library's image, so a face reference owns its path, and
`from_files` and its siblings stop asking for `'static`.

**What is stamped.** The font source and its parts are shell types, so
the source hash covers them; the seam test gains their entries. The
fonts object's vtable is the shell's. `FontStack` does not cross, so
`vector-text` stays out of the feature list and the recorded exception
stands, reworded: no concrete stack crosses; the loader's does, behind a
trait.

**Built 2026-11-18 (T92.10), as decided, with these names:**
`fonts::FontSource`, `fonts::Primary`, `fonts::Fallbacks`,
`fonts::FaceRef`, `fonts::Fonts`, `Session::font_source` and
`Session::set_fonts`, in a shell module of their own that names no font
library. Four things the sketch did not have:

- **`Session::shaping` is gone.** The mode is the source's field, and two
  answers that could disagree were one too many.
- **`Fonts` has a third required method, `describe`**, so a session can
  say through the agent which face it measures with, or that it has
  none (`app.diagnostics`, `process.fonts`).
- **The three steps are one function, `fonts::lend`**, and
  `Offscreen::for_session` is that plus a canvas. Every driver calls it:
  the window slot, the window after a swap, a headless drive.
- **`Offscreen::new` and `BackendTarget::font` still take the concrete
  stack**, because nothing can paint through `Fonts` until T92.16 adds
  its paint side. Neither is on `Session`. T92.16 changes those two
  signatures and `Backend::set_font`, and nothing of the session's.

`lend` answers the stack as an `Arc<FontStack>`; the session gets the
same `Arc`, unsized to the trait. A face named by bytes is shaped, under
`Complex`, from that buffer: the shaper borrows a face's bytes for the
process, so one reference to the buffer is leaked and no byte is copied
(T92.13; T92.10 leaked a copy).

### Reason

One stack is the goal's answer: fonts are the largest item in the
framework's own memory (plan, Phase A). A trait object is how the loader
already lends the library a waker, and it keeps fontdue out of the
session trait, which T92.26 needs.

### Costs

- **`dyn`:** none on the hot path. The frame's measurer is already
  `&mut dyn TextMeasure`; `Local` holds a box where it held a
  `FontMetrics` (`shell/session.rs:699`).
- **API:** two required methods on `Session`; `Hot`
  (`reload/lib.rs:1045`) and `fixtures/miri-reload`
  (`fixtures/miri-reload/src/main.rs:29`) forward them in the same
  commit. `Offscreen::new` and `Local`'s constructors take the object.
  `FontStack`'s constructors lose `'static`.

### What would prove it wrong, and the fallback

A fault under `fixtures/miri-reload` or `just hot-window-drive` that
only the lent object explains. Or T92.11's gate: font heap grows across
one hot swap with an unchanged source. The fallback is option A for the
hot path only (two stacks in a hot session, recorded as a limit with its
measured heap); the in-process path keeps one.

## 5. The text-paint seam

### The facts

Measuring is a trait (`core/cx.rs:240`). Painting hands a renderer a
string, a rect, a size, a weight, a pitch and a colour
(`core/display.rs:1260`); a list keeps the string as a range
(`core/display.rs:176`).

Both renderers then do the same two things with a `FontStack`. They
place the run: `place_run_into` into a `ShapeScratch`
(`shell/software.rs:181-188`, `wgpu/lib.rs:1952`). And they ask for a
glyph's coverage by id, through a cache (`shell/software.rs:200`,
`:287-290`, `wgpu/lib.rs:1966`). The column and phase of each glyph come
from one shared function, `pen_of` (`shell/text.rs:1972`).

Placements are the renderer's: the canvas keeps one buffer for the
frame's visible runs, cleared each frame (`shell/software.rs:132-140`,
`:162-163`), filled on the frame thread before any band draws, and read
by the bands through a shared reference (`:144-160`, `:225-228`).

A placement is a `GlyphId`, an offset and a size (`shell/text.rs:1932`).
The id wraps the core's `GlyphKey` (`shell/text.rs:1899`). `rasterize`
returns an owned `Vec` (`shell/text.rs:895`).

`Backend` names the stack twice: `set_font` (`shell/backend.rs:215`) and
`BackendTarget::font` (`:127`). `BakedFace` measures, and lends a
glyph's coverage from flash (`core/font.rs:73-83`), and has no placer.

fontdue is optional in the shell, under `truetype`
(`crates/fulgurite-shell/Cargo.toml:11`, `:88`). But `truetype` also
gates the session and the backend modules (`:86`, `:331`), and the
window crate and the GPU crate both ask for it unconditionally
(`crates/fulgurite-winit/Cargo.toml:198`,
`crates/fulgurite-wgpu/Cargo.toml:24`).

### Options, for the trait

- **A. Two methods: place a run, give coverage.** Exactly what both
  renderers already call. The renderer keeps its buffer and its cache.
- **B. One method: draw this run into this target.** Simplest to
  implement for a baked face. It moves blending into the font, so the
  canvas's bands, the GPU atlas and the clip rules each need their own
  variant, and the two backends stop sharing placement.
- **C. A placed-glyph command in the list.** Layout places, paint reads.
  That is T92.15's prototype, with its own kill. The seam must not
  depend on it shipping.

### Decision: A

```text
// core, no alloc.
pub struct Placement { pub key: GlyphKey, pub x: f32, pub y: f32, pub w: u32, pub h: u32 }

pub trait TextPaint {
    /// Place `text`, wrapping at `max_w`. The placements are the
    /// implementor's until the next call: the caller copies what it keeps.
    fn place(&mut self, text: &str, px: f32, weight: f32, line_height: u8, max_w: f32)
        -> (&[Placement], Size);
    /// One glyph's coverage, 8-bit, row-major, lent for the call.
    fn coverage(&self, key: GlyphKey, f: &mut dyn FnMut(u32, u32, &[u8]));
    /// Changes when equal keys may no longer mean equal coverage.
    fn generation(&self) -> u32;
}
```

**What a layout hands paint:** nothing new. The string and the rect, as
today. **Who owns placements:** the renderer, for one frame, bounded by
the frame's visible glyphs, as today. **If T92.15 ships,** layout calls
the placing method instead of the renderer, and renderers read a store
that rides on the frame; the trait does not change.

Placing returns a slice so a run costs one indirect call, not one per
glyph. Coverage takes `&self` and a callback: the canvas's bands call
it from several threads on a cache miss (`shell/software.rs:290`), a
baked face lends flash, and fontdue lends a buffer it owns. `pen_of`
moves to the core beside the placement type, since the phase is in
`GlyphKey` already. `GlyphId` goes: a key plus the generation says what
it said.

**AMENDED 2026-12-01 (M64/T64.12):** `place` also takes the run's
`style::TextLook` (its alignment since M63/T63.3, and now a decoration),
and a decoration is one more placement per inked line, whose key's `face`
is `text::DECORATION`: a solid rect a renderer fills in the run's colour,
at the face's underline or strikeout figures (`text::decoration_of`,
`text::DecorationMetrics`). No method was added, so every cache that keeps
a run's placements keeps its decoration, and a renderer that does not know
the face asks `coverage` for it and draws nothing.

`Backend::set_font` and `BackendTarget::font` take the fonts object of
section 4. `Canvas` and the GPU renderer hold a boxed text painter.

**A renderer without fontdue is a feature split, not a crate.** The
shell's `truetype` is split in two: the half that means "has a session
and a backend", and the half that means "has fontdue", which adds
`FontStack`, `FontMetrics` and the system source. The window crate's use
of the second half becomes a default-on feature (T92.26). The shipped
GPU backend keeps needing it.

### Reason

The trait is the two calls the code already makes, so both renderers
change by substitution. A crate split would invert every place the
shell names the stack and add a fourth crate to the stamp's source
hash, for no consumer a feature does not serve.

### Costs

- **`dyn` on the hot path:** one indirect call per visible run per
  raster to place it, and one per glyph on a cache miss. Today both are
  direct. K81a's rows (`docs/results-text.md`) and the frame arm judge
  it.
- **Allocation:** none added: the fontdue implementor owns the
  `ShapeScratch`.
- **API:** `Canvas::font` (`shell/software.rs:60`), `Canvas::with_font`,
  `set_font` on both renderers and on `Backend`, `GlyphId`, `Placed`.

### What would prove it wrong, and the fallback

T92.16's kill: K81a's rows or the frame arm, one-sided. Its second
implementation is over `BakedFace`, in a fixture, written to be moved:
T92.42 promotes it into the core as the baked face's own placer, reusing
`shape`'s line breaking (`core/font.rs:131`). The fallback is the
plan's: both findings close `decided-against` with the measurement, and
T92.26 follows.

### Built — T92.16 (2026-11-18), and where it differs

As decided: `fulgurite::text::TextPaint`, `Placement` and `pen_of` in
the core; `Fonts::painter`; `Backend::set_font`, `BackendTarget::font`,
`Offscreen::new`, `fonts::lend` and the window's slot take the fonts
object; `GlyphId` and `Placed` are gone. The kill fired on the first
two shapes and not on the third (`docs/results-text.md`, "a text seam on
the paint side"): the costs were inlining, not the indirect calls this
section priced. What the sketch did not have:

- **The feature split is `session` and `truetype`.** `session` holds
  the session, backend and fonts modules and names no font library;
  `truetype` adds fontdue's implementor. The canvas's text path is
  ungated: it draws through whatever painter it is given
  (`Canvas::with_painter`). The window crate still asks for `truetype`;
  making that a feature is T92.26's.
- **An absent face is a value** (R-g-close-17): `Backend::set_font`
  and the canvas's and the GPU renderer's take an `Option`.
- **Placements are copied once.** A painter's placements are its own
  until its next call, so the canvas copies a run into the store T92.15
  gave it, and the GPU renderer into a buffer it keeps. T92.15 shipped
  as the renderer's store, so layout still hands paint a string and a
  rect, and "a store that rides on the frame" was not built.
- **`generation` is read.** Both renderers compare it before a frame and
  drop their glyph cache or atlas, and the canvas its kept runs.
- **A measurer handed out by a fonts object needs a generation of its
  own.** The trait's default 0 is the block stand-in's, and a session
  lent a measurer answering 0 keeps the stand-in's boxes. The fixture's
  session test found it; `Fonts::measurer` says so.
- **`Shaping` moved** from the shell's text module to its fonts module,
  beside the source whose field it is, so the session half names it
  without fontdue.
- The second implementation is `fixtures/text-paint`: a painter and a
  fonts object over `BakedFace`, on the shell's `session` alone. T92.42
  promotes the placer into the core.

## 6. The device canvas

### The facts

`Canvas` is in the shell, a std crate. It owns a `Vec<u8>` of RGBA
bytes (`shell/software.rs:36-39`, `:1538`) and it draws a `DisplayList`
(`:1810-1826`, `:2073-2077`), which needs `alloc`
(`core/display.rs:1482`). Its scratch is `Vec`s (`:40-55`), its text is
fontdue's (`:56-66`), and its wide row loops are written on RGBA byte
order: `fill_px` (`:2668`), `blit_run` (`:2448`), `shadow_run` (`:2510`).
Its drawing code already works on a borrowed band of rows
(`:212-228`).

The scalar kernels are few: the rounded-box distance and its coverage
(`:2612-2636`), the integer blend (`:2638-2647`), and the clip
intersection (`:2800`). The distance takes a square root with std's
method; the core's own is not bit-exact with it (`core/num.rs:144-158`).
The blend writes alpha 255 (`:2646`).

One measured fact bears on sharing: a loop compiled behind a crate
boundary without LTO ran 5.6 times slower than the same loop in place
(`shell/software.rs:2651-2666`, `docs/results-wide-stores.md`).

The device has no framebuffer: a 320 by 240 panel with its own memory on
a 128 KB part (`docs/results-embedded.md`, the thresholds). A leaf
firmware has no list either. `Painter` is the seam for that
(`core/display.rs:1773-1775`), and `Painter::clip_bounds` already lets a
container cull against where the frame is going (`:1430`). `Renderer`
names a list (`core/display.rs:1776-1779`) and has three implementors,
all outside the core (`shell/software.rs:2073`, `shell/svg.rs:176`,
`wgpu/lib.rs:2486`).

### Options

- **A. One canvas, generic over pixel format and storage.** One
  renderer and parity by construction, and T92.47's row copy falls out.
  But the two differ in shape, not only in format: a retained frame that
  replays a list with threads and `Vec` scratch, against a painter into
  a lent band with no list. One type would hold both behind `cfg`. Every
  row kernel becomes generic, the wide loops need a specialisation per
  format, and the desktop's measured rows are at risk for a device's
  benefit.
- **B. A separate small painter, sharing the scalar kernels.**
  Two renderers, held together by a parity test.

### Decision: B

**The device canvas is a `Painter` in its own `no_std` crate (D1), with
no allocator, generic over a pixel type, over a band of rows the caller
lends.**

```text
// the device crate. One format per firmware, so one monomorphisation.
pub trait Pixel: Copy {
    fn from_rgb(r: u8, g: u8, b: u8) -> Self;
    fn blend(&mut self, src: Color, coverage: u8);     // unpack, blend, pack
}
pub struct Band<'a, P: Pixel, T: TextPaint> {
    px: &'a mut [P], width: u32, y0: u32, rows: u32,   // the caller's line buffer
    clip: [Rect; N],                                   // slot 0: this band, cut to the damage
    text: &'a mut T,
    uncarried: u32,                                    // commands this tier does not draw
}
impl<P: Pixel, T: TextPaint> Painter for Band<'_, P, T> { .. }
```

**A frame is painted once per band.** The host walks the tree with the
driver's replay entry for each band of the damaged rows, and the band
answers `clip_bounds` with its own rows so containers cull. With a line
buffer of `k` rows and damage `h` rows tall that is `ceil(h / k)` walks,
plus the one walk into no pixels that tells `Streaming` what changed.
That is the price of no framebuffer, and T92.43 measures it.

**Where the kernels live:** the scalar ones (distance and coverage, the
integer blend formula, the clip intersection, the floor-to-ceil coverage
rule of `shell/software.rs:14-23`) move to one module in the core,
marked inline. The row kernels stay in the shell: they are the desktop
format's. The device canvas always takes its square root from
`core/num.rs`, on the host as on the device, so a host test sees the
device's pixels exactly. The desktop keeps std's. So the two canvases
differ at antialiased corners by the root's error, and the parity gate
prints that difference beside its bound.

**Which commands the device tier carries:**

| command | device tier |
|---|---|
| rect, rounded rect, stroked rect, clip push and pop | always |
| text | always, through the text painter (T92.42's baked placer) |
| `fills` | an empty table: every node paints its flat background |
| line, shadow, gradient, image | a capability feature each, off by default (R-g-feat-10) |
| path | not carried: needs flattening buffers |
| glass | not carried: it reads the frame beneath it, and there is none |
| shader | the provided bracket: a clip around its fallback |

A command the tier does not carry draws nothing and is **counted**; the
host reads the count (T92.36's rule). Overlays are the driver's.

**It is not `Renderer`'s second home.** `Renderer` names a list, which a
leaf firmware cannot have, and already has three homes outside the core.
The device canvas is the driver's second **sink**, beside the list. For
T92.46, which reshapes `Renderer` first: damage, images, the text
painter and the page colour should arrive in one borrowed frame value
that a wrapper forwards whole, not through setters a wrapper can skip.

**The destination is opaque.** That is a stated limit of every software
target, written where `Backend` and `Program` are documented and in the
device crate. A panel format has no alpha to hold, and softbuffer
presents none (`shell/software.rs:1627-1634`). A premultiplied target
mode is not built; it would need alpha-carrying row kernels and a
premultiplied blur, and a surface that can present the result.

### Built — T92.46 (2026-11-19): `Renderer`'s new shape

The frame value is `fulgurite::display::Scene`, and the trait's required
method is `Renderer::render_scene`. A provided three-argument shorthand
for a whole frame with nothing lent was kept at first and removed by
T92.47 (R-g-close-39): a wrapper that forwarded it dropped the damage,
the page, the images and the painter and still compiled. A whole frame
is `Scene::whole`, built at the call. What
is as this section asked: damage, images, the text painter and the page
arrive in one borrowed value, and no renderer has a setter in the trait.
Three things it did not foresee:

- **The text painter is lent `&mut`**, because placing a run needs it,
  so a scene is not `Copy` and a renderer that draws several regions
  re-borrows it (`display::lend_text`). A renderer that also holds a
  painter of its own draws through the lent one and tells them apart by
  `TextPaint::generation`.
- **The window's software backend is the trait and a surface.** It was a
  canvas driven by the canvas's own partial-redraw methods. It is now a
  `Raster` (the shell's: `Renderer` plus `resize` and `rgba`) behind
  softbuffer, and holds the window's image store and painter itself. So
  a third renderer needs two small traits to be shown in a window, and
  not `Backend`, which is the surface half.
- **`Scene::width` and `height` are advice to a renderer with a buffer
  of its own.** The canvas keeps its size; the GPU renderer resizes to
  the scene's, as its `render` always did.

The device canvas (T92.41) implements `Renderer` under its `alloc`
feature against this shape.

### Built — T92.41 (2026-11-19): the device canvas

The crate is `fulgurite-device`; the painter is `Band`, the format trait
`Pixel`, with `Rgb565` and `Rgba8` shipped. The shared kernels are the
core's `raster` module. What is as decided: a separate `no_std` painter
with no allocator, over rows the caller lends, generic over the pixel
type, one walk per band, `clip_bounds` answering the band's rows,
uncarried commands counted, the destination opaque, and `Renderer` only
under the crate's `alloc` feature. Where building differs:

- **The square root does not show.** This section expected the two
  canvases to differ at antialiased corners by the root's error. They
  do not: on every scene of the parity test, and on all 93,664 corner
  pixels of radii 1 to 64 the core's own test tries, the core's root
  and the standard library's round a coverage to the same byte. So the
  parity bound is 0, not a level, and "the kernels are not the same
  function" is what any difference would mean. *(Corrected 2026-12-02,
  M94d, R-h-close-51: it does show off those scenes. Over 30,000 random
  single commands, 7 lists differ by one level -- rounded rects, rings,
  a line -- and the review found a shadow whose hard step at one unit
  inside the shape was decided on the rooted distance, so an exact tie
  drew a whole row on one canvas and none on the other, 124 levels. A
  shadow's root is the one IEEE rounds on every canvas now
  (`Math::sqrt_rounded`; on the desktop that is `f32::sqrt`, so its code
  did not change, where every root-free form of the test cost 3.6% to
  5.6% of a shadowed frame), and the random gate's bound is one level,
  `fulgurite-device/tests/parity.rs::random_single_commands_are_the_desktops_bytes`.
  The chosen scenes still read 0.)*
- **The kernels are generic over three functions, not one.** `floor`
  and `ceil` are not in `core` either, so a kernel takes a `Math`
  (`floor`, `ceil`, `sqrt`): the shell's is the standard library's, the
  device's the core's `num`. The clip stack moved with the kernels,
  whole, so both canvases fold a ninth scope the same way.
- **A gradient is not a capability feature.** Its axis
  (`display::GradAxis`) needs `cos` and `sin`, which the core has only
  with `std`, so there is no formula below `std` for a device to share.
  A gradient is counted with paths and glass. Shadow, line and image
  are features (R-g-feat-10).
- **Text takes a copy on the stack.** A painter's placements are its
  own until its next call, and coverage is asked of the same painter,
  so a band copies sixteen placements at a time (384 B) and places a
  longer run again for each further sixteen. T92.42's baked placer can
  hand out placements that outlive the call and remove both.
- **Text was not drawn on the device at T92.41.** The band is generic
  over `TextPaint` and ships `NoText`, and no painter without an
  allocator existed. The qemu showing then was the tree's shapes;
  T92.42's draws its labels ("Built — T92.42", below).
- **The qemu showing does not go through the driver.** No firmware
  runs on it (T92.30's kill), so the fixture paints each band with
  `pass::paint`, which is what a hand-assembled loop calls. The band is
  still the driver's second sink: on the host,
  `fixtures/embedded/tests/band.rs` runs one frame through the driver
  into the checksum and replays it into thirty bands and into one, and
  the two are one frame.

### Built — T92.43 (2026-11-20): a partial update on the device

The frame is walked as this section says: once into no pixels, under
`Recording` over `Streaming`, to learn the damage, and then once per band
of each damaged region, `Band::within` that region. It does not go
through the driver (T92.30's kill), so the fixture calls `pass::paint`
for both walks, under `Scaled` each time, which puts the device's stream
in the space decision 2 names. The painter that draws nothing is the
fixture's: the core gained no damage-first `pass::paint`. The second
walk's cost is the task's kill, measured in its own units and under its
bounds (`docs/results-embedded.md`, "Partial update, assembled").

### Built — T92.42 (2026-11-20): the baked face draws

Section 5 expected T92.42 to implement its trait for the baked face in
the core. It does not, and the reason is the trait's own shape:
`TextPaint::place` lends a slice, and a painter with no allocator has
nowhere to keep one. What is built:

- **The placer is the face's, and it keeps nothing.**
  `BakedFace::place` shapes the run through the measurer's own `shape`
  and hands each inked glyph's placement to a closure. No buffer, so no
  bound on a run's length and nothing to size.
- **`Band::baked` is the blitter.** A band holds either a `TextPaint`
  or a baked face. Over a face it blends each glyph from the face's
  coverage as the placer reaches it: the sixteen-placement copy and the
  re-placing of a longer run, which T92.41 needed for any `TextPaint`,
  are not on that path. It is not a trait, so there is no wrapper to
  forward it wrongly.
- **`TextPaint` over a baked face stays in `fixtures/text-paint`**,
  which has an allocator: it collects the core placer's placements. So
  the desktop canvas, a band over that painter and `Band::baked` share
  one placer and are one frame (0 px, the parity test).
- **A size the face was not baked at: the bitmap is scaled**, to the
  nearest source pixel, by one function every painter of a baked face
  calls (`BakedFace::sample_scaled`). The other answer, drawing at the
  baked size and stopping the measurer from scaling, would have moved
  every laid-out box that names a size, and made `font-size` do nothing
  on a device. A second size that should look right is a second face.
- **Depth is the face's**: 8, 4, 2 or 1 bits a pixel, rows on byte
  boundaries. A painter reads samples (`BakedFace::sample`), not a
  slice, so a renderer that wants a slice builds one.
- **The baker is a library and a command**, with the character set, the
  depth and the face's name as arguments. It stays under `fixtures/`:
  moving it into `crates/` is for when publishing is in scope (D10).

### Reason

The shapes differ, and the desktop's measured rows are not put at risk.
R-g-feat-10's capability features fall out of a separate crate. The
plan's own fallback for a fired kill is this form.

### Costs

- **Firmware bytes:** the rasteriser's share was unknown until T92.43
  linked it; that task prints it by crate against the firmware ceiling
  (plan §1: 46 KB on the `size` profile since D15), and
  `docs/results-embedded.md` ("Partial update, assembled") has the
  figures.
- **RAM:** the line buffer is the caller's. `Streaming` costs 24 B a
  slot: 6,680 B at 256 (`core/retain.rs:863`, citing
  `docs/results-embedded.md`).
- **Two renderers to keep equal.** The parity gate is the cost.
- **T92.47** loses the fix it conditioned on the generic form. It closes
  as `measured` with the per-window figure, unless its own arm shows the
  format conversion is a large share of a frame; then a format-generic
  desktop canvas is its own task. Measured 2026-11-20, it is not (2.2 µs
  of a 12 µs damaged frame), so it closed `measured`
  (`docs/results-frame-cost.md`, "The window's second framebuffer").

### What would prove it wrong, and the fallback

- **Sharing the kernels slows the desktop.** T92.41's arm (the stores
  bench and `just profile`'s frames, eight runs a side) is recorded
  before the move. Any row's median above the parent's maximum: the
  kernels are transcribed instead of shared, as the rounded-box distance
  already is from the shader (`shell/software.rs:2618-2623`), and the
  parity test holds the copies equal.
- **The parity difference is not bounded by the root's error.** Then the
  kernels are not the same function, which is a defect to fix, not a
  bound to widen.
- **The band walk costs too much.** T92.43's kill, in its own units.

## 7. The order these impose

**What must be built first so nothing is built twice:**

1. **The fonts object before any signature names fonts** (section 4).
   T92.10 introduces it; T92.11 shares it; T92.16 adds the painter to
   it. If T92.10 puts a concrete stack on `Session` or `Backend`, T92.16
   rewrites both, and `Hot` and `fixtures/miri-reload` with them.
2. **The text-paint trait (group 1) before the baked blitter (group 4).**
   T92.42 implements section 5's trait; T92.16's fixture is its first
   draft.
3. **Timers ungated (T92.31), then capacities (T92.36), then the driver
   (T92.30).** The plan has this order. The driver must be written
   against the outbox and timer tables as T92.36 leaves them, and never
   name a capacity: today's drain copies into an array of
   `Outbox::CAPACITY` (`shell/lib.rs:1707`) and `advance` subtracts from
   it (`core/spawn.rs:1012`).
4. **`Renderer`'s new shape (T92.46) before the device canvas (T92.41)**,
   as the plan has it; the canvas needs it only under `alloc`.
5. **The driver's replay entry with the driver (T92.30)**, not T92.43.
6. **The digest retention with the driver's gate (T92.30)**, and
   `observe_dep` made required in that commit.
7. **The pacing function (T92.35) is independent** of whether either
   driver kill fires.

**Where the plan's order or text contradicts this record.** The plan is
not edited here; the coordinator has these as corrections.

| plan text | conflict | replacement |
|---|---|---|
| §3, group 4 depends on "0, 3" | T92.42 implements a trait group 1 defines | group 4 depends on 0, 1 and 3; if T92.16 closed `decided-against`, T92.42 writes its blit without the trait |
| T92.41, "Rule 4: the device canvas is `Renderer`'s second home" | `Renderer` names a list, which the leaf tier lacks, and has three homes already | "Rule 4: the device canvas is the driver's second sink, beside the list; it implements `Renderer` only under its own `alloc` feature" |
| T92.41, "Kill, for the generic form: …" | section 6 chooses the separate form | "Kill, for sharing the kernels: any of those rows' medians above the parent's maximum. Then the kernels are transcribed, not shared, and the parity test holds them equal" |
| T92.36, "take their capacity as a const generic" | `App::outbox` and `App::timers` return the concrete types (`core/event.rs:1174`, `:1233`), and a const in an associated position needs an unstable feature | add: "the `App` hooks hand out a capacity-erased view over the table, so the trait names no capacity" |
| T92.31, "Check that the millisecond conversion builds without std, and rewrite it if not" | it does not build (no `round` below std), and a rewrite that keeps `f64` fails the soft-`f64` gate (`core/spawn.rs:917-920`, `:1042`) | "Rewrite the millisecond conversion and `earliest` without `f64`" |
| T92.26, "the window crate's `truetype` dependency on the shell becomes a feature" | `truetype` also gates the session and backend modules | "the shell's `truetype` is split by T92.16 into its session half and its fontdue half; the window crate's use of the fontdue half becomes a feature" |
| T92.10, "through a required `Session` method" | section 4 needs two | "through two required `Session` methods: the source out, the shared fonts object in" |
| T92.30, "equal to the host's fold" | a std build may take a different square root | "equal to the fold of the fixture's own `no_std` build run on the host" |

## What this record does not decide

The final names. Whether the hooks need another point, which T92.34
finds by porting `Host`. T92.15's placement store. T92.46's `Renderer`
signature, beyond section 6's one sentence. And four limits it names
and does not build: a `Future` seam, subscriptions below std, a
premultiplied target, a font source that is code.
