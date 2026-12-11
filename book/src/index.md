# fulgurite

A GUI framework where the widget tree's **shape lives in the type** and only
its values live in memory. A `#[derive(StaticTree)]` struct *is* the tree:
`NODE_COUNT` and the node table are computed at compile time, so the tree's
passes allocate nothing, truetype text included since M50
(`docs/results-allocation.md`), and a cold frame's modelled stack is
known at compile time, each level priced by its shape and child count,
so a firmware can refuse a tree its budget does not fit with
`fulgurite::assert_stack_budget!` (a partial update has a model of its
own, `fulgurite::partial_tree_stack_bytes`).

```rust,no_run
# extern crate fulgurite;
# extern crate fulgurite_widgets;
# extern crate fulgurite_winit;
{{#include ../../examples/minimal/src/main.rs:app}}
```

That is `examples/minimal`, whole — not an excerpt written for the book. Every
snippet in these pages is one of two kinds. Code the repository already has
is included from the file the build compiles and the test suite runs, never
retyped. Code that exists only to make a point lives in its chapter, and
`just book` compiles and runs it against the real crates, assertions and
all. Either way a chapter cannot describe an API the code no longer has.

## Before the first `cargo run`

A debug build of your application draws through an unoptimised
rasteriser unless your own manifest says otherwise. Cargo reads profiles
from the top-level workspace only, so the framework cannot set this for
you. These lines go in *your* application's top-level `Cargo.toml`; they
are included here from this repository's manifest, which builds with
them:

```toml
{{#include ../../Cargo.toml:dev_profile}}
```

Your own code, the core and the widgets stay unoptimised and debuggable.
What it is worth, measured on a crate outside this workspace, is in
`docs/results-frame-cost.md` ("A consumer's dev build").

## What this book is for

The framework has three documentation surfaces already, and this is a fourth
with a different job:

| surface | answers |
|---|---|
| `README.md` | what is this, in sixty seconds |
| this book | how do I build something with it, in teaching order |
| `docs/00-handoff-static-tree.md` | what was designed, and what is still **OPEN** |
| `docs/results-*.md`, `docs/*-decision.md` | what was measured, and what it decided |

The book **cites; it does not restate.** Every figure here carries the results
document that owns it in the same sentence, because a number stated in two
places is a number that will disagree with itself. If you want to know why
something is the way it is, the citation is the answer — follow it.

## Is it fast

Yes, and the numbers live elsewhere. A 4K full redraw on the software
rasteriser is 2.50 ms against a 16 ms budget with `fulgurite-shell`'s
opt-in `threads` and `simd` features, and 19.73 ms on one thread, which is
the default (`docs/results-threading.md`, "Where it ends up");
a steady-state frame performs zero heap allocations, gated by a counting
allocator in the test suite (`docs/results-allocation.md`).

## Where to start

If you want the shape of an application, read [Your first tree](./first-tree.md).
If you want to know why the tree is a type at all, read
[Topology in the type](./topology.md). If you are looking for the reasoning
behind a decision rather than instructions, start at
[Where the decisions live](./decisions.md).
