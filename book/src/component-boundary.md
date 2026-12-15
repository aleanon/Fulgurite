# The component boundary

Spec §9 opens with a sentence the rest of the framework rests on: *"This
is the decision to anchor the framework on."* Not because component
boundaries are unusual — everybody has them — but because here **four
different mechanisms are deliberately made to coincide at the same
seam.**

## Four things, one boundary

A component boundary is simultaneously:

**An incremental-compilation firewall.** Its const sub-table is opaque to
the root, so editing a leaf recompiles one small crate rather than the
whole interface. This is the direct fix for the compile-time cost that
[What it costs](./costs.md) lists — and without it, a very large
application is unbuildable regardless of how fast it runs.

**The hot-reload unit.** One dylib, one save/boot/restore cycle, and the
rebuild is one crate rather than the world. That bounds it; it does not
make it fast. A reload costs what one crate's rebuild costs, which grows
with the crate: the showcase, about 7,000 lines in one crate, swaps 1.89 s
after a save in [`[profile.hot]`](./hot-reload.md) and 6.33 s in plain
`release` (`docs/step4-hot-reload.md`, "On a real application").

**The erasure boundary.** Inside a component, `#[widget(fuse)]`
monomorphizes freely — static calls, no `&dyn`. At the seam, dispatch is
by kind. That makes the overhead dial **local**, which is precisely what
a cargo feature cannot be: a feature is unified across the whole build,
so one dependent's choice becomes everyone's.

**The observability namespace.** A stable path that survives a reload,
so an agent, a screen reader and a change journal all name the same node
the same way. The path is the author id (`#id`, `#a > #b`); a node's table
index survives only an edit that keeps the tree's shape, and a swap that
changes it says so (`app.reloads`' `shape_changed`).

The argument for making them coincide is short: *if these four boundaries
do not coincide, you end up with four mechanisms that disagree with each
other.*

## What that buys in practice

You choose a boundary once, and you get compile isolation, reload
granularity, dispatch cost and observability naming from the same
decision. Splitting a growing interface into components is therefore not
a stylistic tidy-up — it is the operation that keeps compile and reload
times bounded as the tree grows, at what the largest crate's rebuild
costs: under 2 s for a showcase-sized crate in `[profile.hot]`, and three
times that in `release` (`docs/step4-hot-reload.md`, "On a real
application").

## Retention lives at the same granularity

`Retention` is a type parameter on `Host`, not a cargo feature, and for
the same reason: `Rebuild` must stay alive as the **oracle**
`Incremental` is tested against. "Same pixels for the same input" is not
a test you can write if the thing you are comparing against has been
compiled out.

`Rebuild` costs nothing when unused because its `observe` body is empty —
a call the optimizer removes, not a branch taken per command.

## And so does provenance

`NodeDesc` carries a `SrcLoc` in `observe` builds: the file and line
where the node was declared. It turns an agent's report from "a button
has zero hit area" into a file and a line — and it composes with hot
reload, because the node is identified by an offset in a table rather
than by a generated key, so patching that line and swapping the dylib
leaves the identity intact — for an edit that keeps the tree's shape.
One that adds or reorders a field shifts the offsets after it, and the
swap reports it (M49/T49.11).

The whole development surface is behind one cfg that compiles to nothing
in a build that does not name it, release or debug: a feature, not a
profile. The const tables exist either way; only *exposure* is gated,
which is what makes the cost of leaving it out genuinely zero rather
than small. A window that has it serves its endpoint only for a run that
sets `FULGURITE_AGENT_ADDR` ([The agent protocol](./agent.md)).
