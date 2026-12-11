# fulgurite

> **Renamed from `lumen-static` on 2026-10-12.** The crates, the
> `FULGURITE_*` environment variables (formerly `LUMEN_*`) and the
> hot-reload export symbols all changed with it; commits before the
> rename use the old names. **Lumen** in these docs is still the
> separate parent project this framework was measured against and
> adopted from, and its crates (`lumen-core`, `lumen-style`, …) keep
> their names.

A GUI framework where the widget tree's **shape lives in the type** and
only its values live in memory. A `#[derive(StaticTree)]` struct *is* the
tree: `NODE_COUNT` and the node table are computed at compile time, so a
frame allocates nothing, and a cold frame's stack is modelled from the
tree's type, each level by its shape and child count, so a firmware built
on the shipping `size` profile can hold that model to its budget at
compile time (`fulgurite::assert_stack_budget!`; Cargo's `release` profile
is measured and runs over it, `docs/results-embedded.md`). A partial
update, the path a panel without a framebuffer runs, has a model of its
own (`fulgurite::partial_tree_stack_bytes`), and `just stack` measures
both, over twenty-one series to depth 16 (every hand-written container
the leaf tier can build among them, since M100/T100.18).

```rust
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
    #[widget_id("value")]
    value: Label<String>,
    gap: Spacer,
    #[widget_id("inc")]
    inc: Button<Tally>,
}

#[derive(DeriveApp)]
struct Counter {
    #[tree]
    ui: Ui,
    #[state]
    #[bind(ui.value, count, "count: {}")]
    tally: Tally,
}

#[derive(Default)]
struct Tally {
    count: i64,
}

fn on_inc(t: &mut Tally, _: &EventCtx) {
    t.count += 1;
}
```

`#[bind]` is the whole update step: the frame loop refreshes the label
from `count` between input and layout, so a handler cannot leave a stale
value on screen. `#[state]` is what a handler receives, and the tree is
not in it, so a handler cannot write a widget at all.

`examples/counter` is this program, complete — it renders to a PPM and
drives its own buttons through the agent protocol, so it doubles as a
test of that surface.

## Try it

```
just tally         # the counter, in a window
just tally-frame 7 # one frame to target/tally.ppm, at count 7
just tally-drive   # drive it through the agent surface and assert
just run-agent     # the window plus JSON-RPC on 127.0.0.1:9230 (scripts/agent_client.py)
just live-gate     # every live check against a fresh window
just profile       # per-stage frame cost, headless
just test          # the gate: static checks, release shape, dev shape, fixtures
just bench         # benchmarks (machine-dependent; never a gate)
just hot-demo      # swap a dylib under a running app and check state survived
```

## The crates

| crate | what it is |
|---|---|
| `fulgurite` | the core: widget traits, layout, style, events, the static-tree containers the derive builds (`Either`, `List`, `Dyn`, `Repeat`) |
| `fulgurite-macros` | the derives: `StaticTree`, `App`, `Reloadable`, and `include_lss!` |
| `fulgurite-widgets` | every widget an application places, from `Label` and `Button` to `DataGrid` |
| `fulgurite-shell` | the frame loop (`Host`), the program description, and the software renderer, headlessly testable |
| `fulgurite-text` | complex-script text: bidi, shaping and line breaking (behind the shell's `shaping` feature) |
| `fulgurite-lss` | `.lss` stylesheets, parsed at compile time into the same `const` rules a person writes by hand |
| `fulgurite-winit` | the window: `run` in one call, and the levels below it |
| `fulgurite-wgpu` | a GPU renderer, a separate crate so nothing pays for wgpu unless it names it |
| `fulgurite-device` | a canvas a microcontroller can own: a painter into a few rows of a panel at a time, `no_std`, no allocator, any pixel format |
| `fulgurite-agent` | a JSON-RPC surface an agent drives the app through — the same input queue a user's mouse uses |
| `fulgurite-reload` | the `extern "C"` shims for hot reload; separate because it is the one crate allowed `unsafe` |

## Where to read next

- **Building something with it** — the book, in `book/`: `just book-serve`
  to read it, or `book/src/index.md` to start from the file. Every snippet
  in it is compiled by `just book`: code the repository already has is
  included by a named anchor, never retyped, and code that only teaches
  runs as a tested block. **Copy the
  dev-profile lines on its first page into your application's
  `Cargo.toml`** (the `dev_profile` block of this repository's manifest):
  a library cannot set a profile, and without them a debug build draws
  through an unoptimised rasteriser.
- **Writing a widget** — the book's "Writing your own widget" chapter
  (`book/src/custom-widget.md`) builds a leaf and a one-child container
  from `fixtures/widget-ext`, a crate outside the framework; the crate
  docs for `fulgurite` say what the derive emits, and the book's
  attribute reference lists its attributes.
- **Why any of it is shaped this way** — `docs/00-handoff-static-tree.md`,
  the design record. Sections carry DECIDED / SUPERSEDED / REFINED
  markers.
- **What is next** — the work queue is in `AGENT.md`, which names the
  current plan and every milestone's state; `docs/README.md` indexes
  every document in `docs/`.

## Status

`just tally` opens a window. The window is `fulgurite-winit`'s:
`examples/counter-window` describes a program and calls `Program::run`,
which owns the event loop, the agent endpoint, the accessibility adapter
and IME (`docs/plan-tally-slim.md`). The same tree, layout, paint and
renderer run headlessly: `just tally-frame` writes one frame through
`FULGURITE_SHOT` (a test hook, behind the window crate's `test-hooks`
feature), and `just tally-drive` drives the program through the
agent protocol without a window. The window also serves the agent
protocol, so an agent can click it, read the tree and take a screenshot
from a shell: `.claude/skills/verifying-apps` is the ladder.

Text is real (`fontdue`, behind the shell's `fonts` feature, and
`rustybuzz` shaping behind `shaping`); the default is still a
deterministic stand-in so tests can assert on geometry. Lumen's
`lumen-text` and `lumen-render` were measured and declined — 74 and 84
transitive crates against this project's 6, and both hard-depend on
`lumen-core`, the reactive architecture this is an alternative to
(`docs/text-render-adoption-decision.md`). The seam they would have
plugged into is what was adopted instead.

Which milestones are done, and what each measured, is `AGENT.md`'s work
queue; the figures themselves live in the `docs/results-*.md` it cites.
