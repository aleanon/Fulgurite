# Appendix: the attribute reference

The attributes of the three derives. This table mirrors the one in
`crates/fulgurite/src/lib.rs`, and a check in `just static` fails if
the two diverge, or if either omits an attribute a derive declares or a
key its parser accepts — see the note at the end. It states no count: a
count here was wrong twice.

| attribute | on | meaning |
|---|---|---|
| `#[widget(row \| column \| stack, spacing = 4.0)]` | a `StaticTree` struct | container mode, and the gap between children. `stack`'s children share its rect (M11/T11.6) and it takes no spacing |
| `#[widget(wrap)]` | a `StaticTree` struct | children flow left to right and wrap onto the next line when the width runs out (M27/T27.8) |
| `#[widget(grid, columns = 3)]` | a `StaticTree` struct | a wrap that breaks every `columns` children instead of on width; `columns` belongs to `grid` alone, and 0 is refused |
| `#[widget(fuse)]` | a `StaticTree` struct | emit static calls instead of `&dyn` — the erasure dial |
| `#[widget(classes = bits)]` | a `StaticTree` struct | the `fulgurite::style::Classes` field that keeps the container's own dynamic-class bits, which lets the struct declare `dynamic(..)`; that field is data, not a child (M104/T104.6) |
| `#[widget_id("save")]` | a field | stable author id: an agent selector, and `#save` in a stylesheet |
| `#[widget_class("row", "striped")]` | a field **or the struct** | style classes, matched by `.row`; on the struct they land on the container's own node. On a field, `dynamic("pos", ..)` declares classes the widget turns on and off at run time (M64), at most four; on the struct, with `#[widget(classes = bits)]` (M104) |
| `#[reload(keep \| fresh \| reset)]` | a `Reloadable` field | survives a hot swap / comes from the new code / recomputed |
| `#[tree]` | an `App` field | which field is the widget tree |
| `#[state]` | an `App` field | what a handler receives, and the tree is not in it. Absent, a handler gets the whole application |
| `#[bind(ui.value, "count: {}")]` | an `App` field | how this state reaches the screen |
| `#[bind(ui.value, count, "count: {}")]` | an `App` field | the same, reading a path *inside* that field |
| `#[bind(ui.value, with = f)]` | an `App` field | a `fn(&mut Target, &Source)` projection; it cannot say whether it wrote, so it marks everything |
| `#[bind(ui.pane.w, blur)]` | an `App` field | the value form: copy a path inside that field into a non-text target, compared first |
| `#[app(after_update = f)]` | an `App` struct | `fn(&mut Self) -> bool`, run after the bindings, which run again when it answers `true`; the `bool` says whether it changed anything |
| `#[app(tick = f)]` | an `App` struct | `fn(&mut Self, f32) -> bool`, called each frame with the elapsed ms; the `bool` says whether anything is still moving (M22/T22.4) |
| `#[app(wake = f)]` | an `App` struct | `fn(&Self) -> Option<f32>`, `App::wake_in_ms`: the ms until this application next needs a frame, which the window waits on; `None` waits for input (M84/T84.3) |
| `#[app(images = f)]` | an `App` struct | `fn(&Self) -> Option<&dyn ImageSource>`, `App::images`: the store the renderer reads through the frame, before the window's own; asked every present (M84/T84.6) |
| `#[app(requests = f)]` | an `App` struct | `fn(&mut Self) -> Option<&mut AnyRequests>`, `App::requests` (std): the queue a handler pushes platform requests onto — a window to open (M89/T89.7) |
| `#[app(msg = T, apply = f)]` | an `App` struct | `type Msg = T` and `fn(&mut Self::State, T) -> bool`, `App::apply`: the message deferred work sends and what interprets it; either without the other is an error (M84/T84.8) |
| `#[app(subscriptions = f)]` | an `App` struct | `fn(&mut Self) -> Option<&mut AnySubs>`, `App::subscriptions`: what should be running, which the host diffs each frame (M84/T84.8) |
| `#[app(jobs = f)]` | an `App` struct | `fn(Descriptor) -> Option<JobFn<Msg>>`, `App::job_for`: the job body for a descriptor, from the build that is loaded; needs `msg` (M84/T84.8) |
| `#[app(timers = f)]` | an `App` struct | `fn(&mut Self) -> Option<&mut AnyTimers>`, `App::timers`: the application's own `Timers<N>`, which the host advances each frame; in every tier (M92/T92.99) |
| `#[app(outbox = f)]` | an `App` struct | `fn(&mut Self) -> Option<&mut AnyOutbox>`, `App::outbox`: the application's own `Outbox<N>`, which a handler and a fired timer push descriptors onto and the host drains; in every tier (M92/T92.99) |
| `#[app(now = f)]` | an `App` struct | `fn(Descriptor) -> Option<Msg>`, `App::now`: the message a descriptor becomes at once, with no job and no thread, which is how a timer reaches an application below `std`; needs `msg` (M92/T92.99) |
| `#[app(clip_for = f)]` | an `App` struct | `fn(&mut Self, u64) -> Option<Clip<'_>>`, `App::clip_for` (std): what a `Request::ClipboardWrite` with that tag puts on the clipboard; absent, every write is answered `Refused(Empty)` (M104/T104.7) |
| `#[app(answered = f)]` | an `App` struct | `fn(u64, Answer<'_>) -> Option<Msg>`, `App::answered` (std): the message a request's answer becomes, applied inside the call that delivers it; needs `msg` (M104/T104.7) |
| `#[app(failed = f)]` | an `App` struct | `fn(Descriptor, Failure) -> Option<Msg>`, `App::failed` (std): the message a job that panicked or never started becomes; needs `msg` (M104/T104.7) |
| `#[app(long_jobs = f)]` | an `App` struct | `fn(Descriptor) -> bool`, `App::long_job` (std): which jobs run on a thread of their own rather than a pool worker; needs `jobs` (M104/T104.17) |
| `#[widget(crate = path)]`, `#[app(crate = path)]`, `#[reload(crate = path)]` | the struct or enum | where the core is, for a consumer that knows it by another name (a renamed dependency, a facade's re-export). The default is `::fulgurite`. Any one of the three serves every derive on the type; a second is refused. On an enum it is the one `#[widget]` allowed (M92/T92.25) |

**Each key once, and nothing ignored** (M55/T55.2). A repeated key —
two container modes, `spacing` twice, a second `#[widget_id]` on a
field, `tick` twice, two reload modes — is an error, not a silent
overwrite; so are `#[tree]` or `#[state]` with arguments, an empty or
struct-level `#[widget_id]`, a `StaticTree` attribute on an enum
other than `#[widget(crate = path)]` alone, and a type-level
`#[reload(..)]` with anything but `crate = path` (M97/T97.22). An empty
list — `#[widget_class()]`, `dynamic()`, a field's `#[reload()]`,
`#[app()]` — names nothing and is refused too.

`#[bind]` also takes `with = f` for a `fn(&mut Target, &Source)`
projection, and extra format arguments after the string — the annotated
field is always the first. Both are evaluated in your scope, never the
derive's: a function of yours called `changed` is yours (M55/T55.1).

## Where each is explained

| attribute | chapter |
|---|---|
| `#[widget]` container modes | [Layout](./layout.md) |
| `#[widget(fuse)]` | [The component boundary](./component-boundary.md) |
| `#[widget_id]`, `#[widget_class]` | [Styling](./styling.md), [The const node table](./node-table.md) |
| `#[tree]`, `#[bind]`, `#[app]` | [State, bindings and handlers](./bindings.md) |
| `#[reload]` | [Hot reload](./hot-reload.md) |

## Two things that are easy to get wrong

**`#[widget_id]` is not `Selector::Kind`.** The id matches `#save`; the
kind matches the widget's `kind_name`, and those follow two different
spelling conventions. [Styling](./styling.md) has the detail.

**`#[reload(keep)]` on a `fn` pointer does not compile.** That is
deliberate and structural — saved state cannot contain code pointers,
and the type system enforces it rather than a rule someone has to
remember. See [Hot reload](./hot-reload.md).

## Why there is a check

This table exists in two places, which is exactly the shape the project's
doc-currency rule warns about. `scripts/check_attr_table.sh` reads the
derives' own attribute lists and every key their parsers accept, and
fails if either table omits one — so adding an attribute or a key to the
derive without documenting it, or documenting one that does not exist, is
a build failure rather than a discovery.

It was worth writing: the rustdoc table said `row | column` for four days
after `stack` shipped. And comparing names was not enough — both tables
listed every attribute and still omitted `wrap`, `grid`, `columns` and
`tick` until the check read the keys too (M55/T55.3).
