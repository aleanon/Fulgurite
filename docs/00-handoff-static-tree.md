# Static-Tree Rust GUI Framework — Design Handoff

**Status:** design handoff; §10 build order **complete** (2026-08-30);
§5's traversal decision **superseded by measurement** (2026-09-01) — the
current work queue is `docs/plan-architecture-v2.md`
**Audience:** an engineering agent picking up implementation
**Purpose:** capture decisions, rationale, and open questions so they don't get relitigated

---

## 0. Read this first

This document records a design exploration, not a finished spec. Sections marked
**DECIDED** are settled and should be treated as constraints. Sections marked
**OPEN** need resolution before or during implementation. Sections marked
**REJECTED** record ideas that were considered and ruled out, with reasons — do
not re-propose them without addressing the stated objection.

The single most important thing in this document is [§10, the validation
experiment](#10-build-order). Run it before building anything else. If it fails,
most of the rest of this design is void.

> **Status 2026-09-01.** §10 ran and passed, and every **OPEN** section in this
> document is now closed — by measurement where one was called for, by
> deliberate deferral where it was not. Two sections no longer describe the
> implementation and say so at the top: §5's traversal half is **SUPERSEDED**
> (recursive descent, `docs/results-traversal.md`) and §7 is **REFINED** (`fn`
> pointers, not `Msg` — `docs/events-decision.md`). The live work queue is
> `docs/plan-architecture-v2.md`; this document is the design record behind it.

---

## 1. Goal

A Rust GUI framework that:

- is maximally efficient across a wide size range, from microcontroller-class
  apps to very large desktop applications
- supports hot reload during development
- exposes an observability surface that a coding agent can read and drive during
  development
- is a general framework for third-party use, **not** application-specific

Non-goals (explicit):

- server-driven UI or fully data-defined layouts as a first-class path
  (supported only through the `dyn` island escape hatch, §6)
- being a research project on layout algorithms — the layout model is settled
  and boring on purpose (§2)

---

## 2. Baseline: retained-mode pipeline

**DECIDED.** The runtime architecture is the standard high-performance retained
pipeline, as converged on by Flutter, browser compositors, Slint, and GPUI.
Nothing here is novel; it is the floor.

```
UI thread
  1. Retained node tree        persistent identity + state
  2. Invalidation              dirty flags, relayout boundaries
  3. Layout                    constraints down, sizes up
  4. Paint to display lists    cached per unchanged subtree
                 │
Raster thread    ▼
  5. Raster and composite      GPU layers, damage rects only
                               (a command-count change is aligned, not
                               the whole window — M26/T26.11)
                               (damage in physical pixels: retention
                               observes after Scaled — M40/T40.1)
```

**DECIDED (M40/T40.1): damage is in the space the surface draws in.**
Layout, hit testing, `NodeState` and the agent's journal are logical;
retention's journal, `Damage`, the display list and both rasterisers are
physical, because `Recording` sits inside `Scaled`
(`docs/plan-physical-damage.md` §2.1; the gate is
`crates/fulgurite-shell/tests/damage_scale.rs`). The agent's
`ui.lastDamage` is journal-derived and stays logical.

**DECIDED (M40/T40.3): a plain rect's edges land on device pixels.**
`Scaled::rect` rounds each scaled edge to the nearest pixel (ties to
even), independently, keeping at least one pixel per axis — so a hairline
is crisp, shared edges stay shared, and the two backends agree at every
scale (`docs/results-gpu.md` §2a). Other shapes keep exact geometry.
*AMENDED 2026-10-15 (M91/T91.57, R-core-style-4): no longer true. Rounded
and stroked rects (M57/A15), gradients and a text run's origin
(M91/T91.30) are snapped by the same rule; lines, shadows, images and
glass keep exact geometry (`Scaled`'s rustdoc).*

The four properties that produce the performance, in rough order of importance:

1. **Nothing rebuilds by default.** A mutation sets a dirty flag that propagates
   up only until it reaches a *relayout boundary* — a node whose own size
   provably cannot change (fixed size, or tight constraints from its parent).
   A text change deep in a list costs O(depth-to-boundary), not O(tree).

   *PLANNED 2026-09-04 (`docs/plan-architecture-v2.md` M8b/M8c); built
   2026-09-08 by M16, AMENDED 2026-10-15 (M91/T91.55, R-docs-2):* this
   said "not built" and that every frame walks the whole tree, which has
   been false since `docs/plan-invalidation.md` T16.7–T16.9. The boundary
   is the subtree range, not the `RIGID` bit: under `Boundaries` a subtree
   nothing marked, re-measured under its previous constraints, keeps its
   size and is skipped, and `Boundaries<256>` is the default since M34
   (the DECIDED marker in §"Implication for prioritization" below).
   **DECIDED in M8b:** retention is a type parameter on `Host` (`Rebuild` | `Incremental`), never a cargo
   feature, because `Rebuild` is the oracle the incremental path is tested
   against, and rigidity is per axis — a card fixed in width and shrink in height should
   bubble height changes only.

   **That last clause is DEFERRED** (M91/T91.55, R-docs-2): T16.9 built
   the boundary without it and recorded per-axis rigidity as a narrowing
   worth doing "when something measures a tree where that distinction
   pays; nothing here does yet" (`docs/plan-invalidation.md` T16.9). It
   was OPEN from 2026-09-08 until then, and said DECIDED before that.
   It named two constants, `RIGID_W` and `RIGID_H`, which have never
   existed: `desc.rs` has a single `RIGID` bit and always has.
   The doc-identifier gate reads `.rs` comments and did not read markdown,
   so the spec asserted an API it did not have, in a DECIDED marker, for
   four days. `docs/plan-invalidation.md` T16.6 extended the gate to
   markdown, and T16.9 deferred the clause rather than implement it.

2. **Layout is single-pass.** Constraints flow down, sizes flow back up, parent
   positions the child. No node reads its own final position during layout.
   This is what makes it linear rather than iterative reflow.

   **DECIDED 2026-11-24 (M63/T63.1): size limits and an aspect ratio
   clamp a node's own box in all three places a box is decided** —
   `ops::within_own_size` (what the content is offered),
   `ops::resolve_self` (the box from the content) and the derive's
   cross-`Fill` stretch in `place` (`ops::stretch_cross`,
   `ops::stretch_stack`) — so a `max-width` `Fill` row lays its `Fill`
   child out inside the limit and `place` does not stretch it back. Still
   single-pass: the ratio fills in an open axis from a decided one, never
   by iterating. `docs/plan-style-capabilities.md` T63.1,
   `crates/fulgurite/tests/size_limits.rs`. **Re-landed 2026-11-25** after
   K63.2 fired and was profiled to four causes in the shape around the
   check, not the check: a node with no limits pays one byte compare per
   site (`Limits::is_none`), the offer reaches a cold helper as scalars,
   a leaf's tail is `ops::settle`, and the derive borrows a node's own
   `Style` on a host (`ops::BORROW_OWN_STYLE`). **The offer and the box
   decide an axis by one function** (M100/T100.33, `ops::axis_set`):
   `Fill` under an unbounded offer is the content's whatever `max-width`
   says, in both; before it the offer read `Fill` against the narrowed
   maximum, so a scroller's `max-width` `Fill` child with a ratio offered
   its content a height its own box did not take.

   **DECIDED 2026-11-25 (M63/T63.2): a margin is space the parent leaves,
   and only the derived axes leave it.** A derived `row`, `column`,
   `wrap`, `grid` and `stack` offer a child its room less its margin,
   count its box plus its margin, and place it inset by its left and top
   margin; the child's own box is unchanged, so it still lies inside its
   parent and a click in its margin reaches the parent. Non-negative
   (`W1012` from Rust, a build error in `.lss`), whole px up to 255 in
   `Style` (`style::Margin`), and **opt-in**: the core's `margin` feature,
   which `std` does not imply, because K63.2 fired with it on by default
   (a check per child per layout site, on a tree with no margin;
   `docs/results-style-capabilities.md` §5). The
   sheet lint judges a margin by the matched node's **parent**
   (`Fields::MARGIN` on a seed means "honours its children's"), so a
   margin under a hand-written container, an `Either` or a `Repeat` row's
   root is a `W1010` finding. `docs/plan-style-capabilities.md` T63.2,
   `crates/fulgurite/tests/margin.rs`.

3. **Stages skip independently.** Dirty-for-paint-but-not-layout skips layout.
   A node that only moved skips both and gets a new transform on its cached
   layer. A transform-only animation frame reaches the GPU with no structural
   work on the UI thread.

4. **The GPU keeps its own retained copy.** The layer tree is persistent
   textures. An unchanged frame is a few quads plus a damage rect.

   **HALF-BUILT 2026-09-07** — `fulgurite-wgpu`, `docs/results-gpu.md`.
   There *is* a GPU backend now, and it does keep a persistent target
   texture that damage is scissored into, so a partial frame is a few
   quads over a retained image. There is **no layer tree**: no per-subtree
   texture, no transform-only frame, and raster is on the UI thread. The
   half that was built is worth 20× at 4K (22.87 ms → 1.10 ms); the half
   that was not is what item 3 above needs, and nothing depends on it yet.

   **DECIDED 2026-10-06 (M83/T83.1): the backend seam is the shell's.**
   `Backend`, `Frame`, `BackendTarget` and `WindowHandles` live in
   `fulgurite_shell::backend` (behind `session` since M92/T92.16), and
   `fulgurite-winit` re-exports them; a backend is built from raw
   window handles plus a size, and `fetch_rgba`, `set_images` and
   `frame_rgba` are required. The shell still names no window or GPU
   crate (`scripts/check_shell_headless.sh`); the window's graph is
   unchanged at 96 crates (`docs/results-shader.md` T83.1).
   **Since M88/T88.2 `frame_rgba` takes `&mut self`** (on `Backend`,
   `Screen` and `AgentHost::frame`): the GPU backend answers it by reading
   its target back on each call, so `ui.screenshot` works on a GPU window;
   `fetch_rgba` stays `None` there (`docs/results-gpu.md`, "Readback").

   **DECIDED 2026-11-19 (M92/T92.46): a window presents through
   `Renderer`.** The trait's one required method takes a `Scene`: the
   list, the target's size, the damage, the page, the frame's image
   store and a text painter, in one value a wrapper forwards whole. The
   software backend is a `Raster` (a `Renderer` that lends the memory it
   draws into) behind a softbuffer surface, and holds the window's
   images and painter itself, lending them per frame; the GPU backend
   hands its renderer the same scene. A program supplies its own
   `Raster` with `Program::renderer_with` (`fixtures/renderer-seam`,
   `just renderer-seam`). `Invalidation` is documented as closed to
   other representations and open to other policies
   (`docs/seams-decision.md` §6, "Built").

   **DECIDED 2026-11-19 (M92/T92.41): a device's pixels are a separate
   painter, not a format of the desktop canvas.** `fulgurite-device` is
   a `no_std` crate with no allocator: `Band` is a `Painter` over rows
   the firmware lends, generic over the pixel format, painted once per
   band. The scalar kernels (which pixels a rect covers, the clip stack,
   the rounded box's distance, the blend) moved to the core's `raster`
   module and both canvases use them; the row loops stay with their
   formats. The destination is opaque on every software target, as a
   stated limit. Measured: byte-identical to the desktop canvas on every
   command both draw, and under qemu to a host (`just stack`,
   `docs/results-embedded.md`, "The device canvas").

   **DECIDED 2026-10-06 (M83/T83.3, owner decision D3): a custom shader
   is a bracket in the one display list, behind the core's `shader`.**
   `Cmd::Shader { rect, id, uniforms }` … `Cmd::ShaderEnd` holds the
   shader's fallback, recorded at paint time; a backend that runs the
   shader skips it, and one that cannot (the software canvas, SVG, a GPU
   that does not know the id, refused the WGSL or was handed the wrong
   uniform length) draws it clipped to the rect, so the journal and
   retention do not depend on the backend. **Since M83/T83.5 the GPU runs
   a registered shader** as a pass split with `LoadOp::Load`, bounded by
   a scissor of rect ∩ clips ∩ damage region, and compiles the table
   inside a validation error scope, so invalid WGSL draws the fallback
   instead of panicking (`docs/results-shader.md` T83.5). The widget that
   paints one is `ShaderView` (M83/T83.6, the widgets' `shader`), whose
   uniform writes mark only its own node (`docs/results-shader.md` T83.6). The uniforms are hashed by
   content, never by offset. With the feature off neither the variants nor
   `Painter::shader`/`shader_end` exist, and every arm outside the core is
   `cfg(fulgurite_shader)`, which the core's `links` build script hands its
   direct dependents (`docs/plan-gpu-extension.md`, "Feature placement";
   the firmware Δ 0 and the gates are `docs/results-shader.md` T83.3).

   **DECIDED 2026-10-06 (M83/T83.7): a registered shader runs in a live
   window.** `examples/shader` — an animated plasma `ShaderView` behind a
   `Glass` card — is driven by `just shader-drive` under both strategies:
   the fallback on the software canvas, the plasma on the GPU, nothing
   outside the view and the card changing between frames, the plasma kept
   across a suspend/resume (`resume_backend` hands every backend the
   table), and a refused shader drawing its fallback with the window up
   (`docs/results-shader.md` T83.7). An animated shader rides `App::tick`,
   which marks the whole tree under `Boundaries`; that price is recorded
   there, and M84's `App::tick_marked` is the reopen.

   **DECIDED 2026-10-07 (M89b/T89.10, shipped on owner decision): the
   windows share one wgpu device, with a surface each.**
   `fulgurite_wgpu::GpuContext` (instance, adapter, device, queue, the
   shapes pipeline, layouts, samplers, and blit pipelines cached by
   surface format) is shared by `Rc`; a per-surface `Gpu` keeps its
   surface, target, scratch, buffers and both atlases, so two programs'
   `ImageId(0)` stay different images. The window holds a `Weak` and
   makes a context when none is alive (the first window, and the first
   after a suspend); a factory backend from `Program::backend_with` makes
   its own. A second GPU window's own cost fell from 17.5 MB to 1.0 MB
   (`docs/results-windows.md` T89.10; `docs/results-gpu.md` §5). K89b
   fired on the raw delta and was re-judged by the owner on this share
   (`docs/plan-windows.md`, "Kill rules").

Plus two implementation details that matter as much as the architecture: flat
contiguous node storage addressed by `u32` handles rather than pointer chasing,
and pipelining the two threads so frame N builds while frame N−1 rasterizes
(roughly halves perceived latency at no algorithmic cost).

**CORRECTED 2026-09-08 — the parenthetical is backwards, and the
recommendation is the wrong one of the two.** `docs/results-threading.md`.

Pipelining improves *throughput*, not latency: input→photon latency goes
**up** by one frame, because the frame a click affects is now rasterised
one period after it is built. The live gate measures click→presented at
6.0 ms against a 100 ms budget; a pipeline would add 16.7.

And it buys almost nothing here, because it only pays when the two
halves are balanced. On a real frame they are not: the tally spends
**2 µs above the rasteriser and 482 µs in it**, so hiding the first
behind the second saves 0.4%. Even at 10 000 rows it is 13% on the
software path and 30% on the GPU one.

**The threading that would pay is the other one — splitting the
*rasteriser* across bands**, which this section does not mention.
Measured, sixteen bands cost 1–6% more than one full render, so it
scales close to linearly: ~3 ms for a 4K full redraw against 19.2 on one
core, which is the difference between holding 60 fps at 4K on the CPU
and not. It adds no latency, needs no `unsafe`, and is still not urgent,
because the frames it helps are the ones the GPU backend already wins
and the frames it cannot help are already 18 µs.

**How to turn it on, and why it is off — DECIDED 2026-09-27 (M50/T50.5).**
It shipped as the shell's `threads` feature (T17.4), with `simd` beside
it (T17.1), and until M50 neither was reachable from `fulgurite-winit`
(R6-F5). An application enables `fulgurite-winit/threads` and
`fulgurite-winit/simd` now. **Both stay default-off by decision**
(`docs/plan-raster-allocation.md` §2.3): full redraws on desktop are the
GPU's (`docs/results-gpu.md`), and a banded frame spends a stated budget
of `std`'s spawns, 3 per worker + 1 (`docs/results-allocation.md`, "The
threaded rasteriser's budget"). Reopening the default wants a
measurement, not this paragraph.

**AMENDED 2026-09-01:** flat contiguous *state* storage (`[NodeState; N]`)
stands; flat *traversal* does not — see §5's supersession note. Recursive
descent over the static struct, writing into the flat state array, measured
34–39% faster than iterating a flat table at every size tested.

**Caveat to keep in mind:** this design pays real costs in memory and in
structural-change work. For a UI where everything changes every frame, immediate
mode can win. That is not our target.

---

## 3. The core idea: topology in the type, values in the fields

**DECIDED.** The widget tree is a Rust struct whose *type* encodes the topology
and whose *fields* hold the dynamic values.

```rust
struct App {
    header: Row<(Label, Spacer, Button)>,
    rows:   Column<Vec<TodoRow>>,   // only the dynamic part allocates
    footer: Either<Label, Spinner>,
}

struct Label {
    text:  Dirty<String>,   // runtime value + dirty bit
    cache: Cell<Size>,      // memoized measure
}
```

Prior art: SwiftUI (`VStack<TupleView<(Text, Button<Label>)>>`), Slint (its
compiler generates exactly this — a struct with one field per element and
properties as cells), Xilem (view tree as nested generic types), Druid
(`WidgetPod<T, W>`).

### What this buys

- **No allocation for the tree itself.** No `Box<dyn Widget>`, no `Vec` for
  fixed children. One struct, children inline, parent and children adjacent in
  memory.
- **Free identity.** Every node has a fixed offset in one allocation. Focus,
  animation state, and scroll position survive frames with no diffing and no
  reconciliation keys, because the node *is* the same memory.
- **Const-computable facts about the tree** (see below).

### Const lowering

This is where the compile-time structure actually pays, and it is the part worth
protecting:

```rust
trait Widget {
    const NODE_COUNT: usize;
    const IS_RIGID:   bool;   // size provably independent of content

    fn layout(&mut self, c: Constraints, state: &mut [NodeState]) -> Size;
}

impl<A: Widget, B: Widget> Widget for Row<(A, B)> {
    const NODE_COUNT: usize = 1 + A::NODE_COUNT + B::NODE_COUNT;
    const IS_RIGID:   bool  = A::IS_RIGID && B::IS_RIGID;
}
```

`IS_RIGID` is the relayout boundary from §2, except the compiler knows it.
`NODE_COUNT` gives `[NodeState; App::NODE_COUNT]` — the entire layout cache for
the UI as one fixed-size array, stack- or static-allocatable, no allocator
required.

---

## 4. The monomorphization trap

**Read this before writing any traversal code.** It is the reason for the
central design decision in §5.

If layout and paint are written as recursive generic descent, the compiler emits
a separate specialized `layout` and `paint` **per distinct subtree type** — that
is, per tree *position*, not per widget kind. On a large app that is tens of
thousands of instantiations.

> **CLARIFIED 2026-09-11 — the gloss is encoding-specific, and reading it
> as a general claim put a false sentence in the book**
> (`docs/results-monomorphization.md`). Monomorphization is per **type**
> and is deduplicated: two fields of the same type share one body. Two
> `Button<Counter>` at different positions are *one* instantiation, not
> two — counted in a shipped binary, where eight nodes over six distinct
> types produce six `layout` symbols.
>
> "Per position" holds for the `Row<(A, B, C, …)>` encoding this section
> is warning against, because there a node's type contains its entire
> subtree, so positions almost never share a type and the distinct-type
> count approaches the node count. It does **not** describe what shipped:
> §5's supersession note already says "code is per *kind*, not per
> position", and `docs/layout-and-storage-decisions.md` already says
> "kind count multiplies by instantiation, not position … so §4's trap
> stays shut". Both predate the book and neither was consulted.
>
> The Binary size row below is directionally right and its magnitude is
> not per node: measured, a node reusing an existing type costs ~20×
> less than one introducing a new struct.

Consequences:

| Symptom | Effect |
|---|---|
| Instruction-cache pressure | A boring `dyn` loop over a flat arena can be *faster* past a certain size. A dyn call with a stable target is predicted nearly perfectly. |
| Compile times | Change one leaf → root type changes → every monomorphization above it invalidates → whole UI crate recompiles. |
| Binary size | Bloat, ironic given the embedded niche. |
| Error messages | 400-line type names; rust-analyzer degrades badly. |
| Refactoring | Moving a widget changes types up the whole chain. |

Rust also has no variadic generics, so `Row<(A, B, C, ...)>` needs
macro-generated tuple impls and gets unpleasant past roughly a dozen children.
SwiftUI's "expression too complex to be solved in reasonable time" is this exact
failure mode.

**The crossover point where dyn wins is lower than intuition suggests.**

---

## 5. Central decision: reify the tree as a flat const table

> **SUPERSEDED 2026-09-01 — traversal half only** (`docs/results-traversal.md`).
> Storage as a static struct stands. Const `NODE_COUNT` stands. A const
> table stands, slimmed, for *index addressing* (the agent surface,
> journal and audit). What is overturned is *traversal*: iterating the
> table through `desc → kind → vtable` costs three dependent loads per
> node per phase, and recursive descent over `&dyn` children — the vtable
> carried in the reference, no table read at all — measured 34–39% faster
> at 10, 1k and 100k nodes, with devirtualization ruled out. §4's trap is
> avoided the same way this section intended: children are called through
> `&dyn`, so code is per *kind*, not per position; `#[fuse]` is the same
> body with static calls. The i-cache/prefetch premise below was measured
> false for this workload. Stack depth is a compile-time `DEPTH` cap. The
> §12.1 dispatch question is closed by the same measurement.
> Implementation: `docs/plan-architecture-v2.md` M0.

**DECIDED.** Storage stays a static struct. Traversal does **not** use recursive
generic descent. A derive macro emits a flat const table alongside the struct,
and the runtime passes are iterative loops over that table.

```rust
struct NodeDesc {
    offset:      u32,   // byte offset from tree root
    kind:        u16,   // index into VTABLES
    first_child: u32,
    child_count: u16,
    flags:       u8,    // rigid, opaque, clips, ...
    // dev-only, see §9:
    // src_file: u16, src_line: u32,
}

static NODE_TABLE: [NodeDesc; App::NODE_COUNT] = /* generated */;
static VTABLES:    [WidgetOps; KIND_COUNT]     = /* one per widget kind */;
```

The load-bearing number is `KIND_COUNT`. There is one `layout` body per widget
*kind* — `Label`, `Button`, `Row`, maybe forty in a full toolkit — not one per
tree *position*. The code-size blowup from §4 disappears.

### What survives from §3

- Zero allocation — offsets index into the same single struct.
  **Gated over the whole frame since 2026-09-19 (M26/T26.13)**, and not
  before: `crates/fulgurite-shell/tests/alloc_gate.rs` measured
  `Host::pump`, which stops at the display list, so the software
  rasteriser was outside every zero in `docs/results-allocation.md`. It
  was allocating 1.00 per frame for its clip stack and 3.00 per glass
  panel for the blur's buffers; both are zero now. **The truetype path
  every window runs is gated too since M50/T50.2** — a changing label, a
  3000-row list with one row changed, a text field per edit, each on
  `Canvas::with_font` with `FontMetrics`, each at zero: the canvas shapes
  into scratch it keeps and blits from a glyph cache, and the measurer
  lays out into a layout it keeps (`docs/results-allocation.md`, "The
  truetype path, covered"). Until T50.2 the gate drew block glyphs only
  and that path allocated 25.80 times a frame (T50.1 said so). A run that
  needs a fallback face still allocates, and says so.
- Stable identity — a node's offset *is* its ID.
- `NODE_COUNT` still const, so `[NodeState; N]` still fits a fixed budget.
- Rigidity still computed at compile time; it is a flag byte now rather than a
  const-folded branch. **Better:** because the table is const, the macro can
  partition it into `RIGID_NODES` and `FLEXIBLE_NODES` index arrays so the
  layout pass only iterates the flexible ones. A compile-time partition beats a
  runtime branch outright.

### What is gained

The pass becomes an iterative loop over a contiguous array in parent-before-child
order: no call-stack depth, no stack overflow on deep trees, siblings adjacent
in memory, prefetcher can see what is coming.

### What is lost, and the mitigation

Cross-node inlining. Fully monomorphized, `Row::layout` inlines `Label::measure`,
constant-folds a fixed width, and collapses a subtree into straight-line code
with no calls. The table version pays one indirect call per node. For a small
hot subtree — a table cell rendered ten thousand times — monomorphization
genuinely wins.

Mitigation is per-subtree fusion, choosing erasure granularity locally instead of
globally:

```rust
#[fuse]  // one kind, one specialized layout fn, one NodeDesc
struct Cell { icon: Icon, label: Label }
```

Same trade as kernel fusion in an ML compiler: fuse the hot inner region, keep
the outer schedule dynamic.

### DECIDED (2026-09-01): vtable array vs enum dispatch — the question dissolved

*Resolved by M0, not answered: `docs/results-traversal.md`.*

This asked which dispatch mechanism should drive a flat table walk. Recursive
descent removed the walk, and with it `WidgetOps`, `KIND_LIST` and
`NodeDesc.kind`. A container calls its children through monomorphized code the
compiler can see through; there is no per-node dispatch left for an enum to
beat. Measured 34–39% faster than the table walk it replaced.

The hybrid escape this section proposed — built-in kinds as variants,
`Kind::External` for the rest — is subsumed by §6: `Dyn` is the one island
where indirection is paid, and it is opt-in per node rather than a property of
the dispatch mechanism.

---

## 6. Dynamism escape hatches

**DECIDED**, in order of preference:

| Need | Mechanism | Cost |
|---|---|---|
| Homogeneous list | `Vec<W>` / `SmallVec<[W; N]>` | one alloc, static dispatch |
| Known variant set | `enum Cell { Text(Label), Check(Checkbox) }` | `size_of` = max variant, no alloc |
| Show/hide, either/or | `Option<W>`, `Either<A, B>` | memory for both branches always held |
| Genuinely unknown | `Box<dyn Widget>` island | the one place indirection is paid |

`Either` holding both branches' memory is usually a *win* — toggling is free and
the hidden branch keeps its state.

**DECIDED 2026-12-21 (M104/T104.0, GitHub #6, #7, #10): an absent child
takes no place in its parent's flow.** A `None`, a closed `Veil`, a
hidden `Toast` and a `Popup` (out of flow, open or not) take no gap and
no `Fill` share: the derive asks `Node::in_flow` before it counts a child
(`ops::occupies`), since a child that hides itself in its own `layout` has
been counted by then. `in_flow` is a provided method answering `true`, and
the nodes laid out as exactly what they hold (`Option`, `Either`,
`Tooltip`, `ContextMenu`) forward it, held by behaviour in
`crates/fulgurite-shell/tests/wrapper_contract.rs` (`docs/plan-issues-m104.md`
T104.0).

> ~~**Implementation deviation (M4/T4.2, 2026-09-01)**~~ — **RESOLVED
> 2026-09-04 (T8.0): §6's shape ships.** `Either<A, B>` has
> `NODE_COUNT = 1 + A + B` with both branches spliced into a merged
> const table, so the deviation below no longer exists. Kept because the
> reason recorded for it was false and that is worth remembering.
> `Either<A, B>` shipped as *one* table node with both branches in off-table
> arenas, on the stated ground that a merged `A + B` table "requires
> `generic_const_exprs`". Review showed that is false: `SUB_TABLE` is a
> slice, so a padded `[NodeDesc; MAX]` built in const-eval and `split_at(N)`
> gives the merged table on stable, with the bound a compile error. Both
> branches retain state either way; what the shipped shape costs is
> tree-absolute agent ids and four heap `Vec`s per `Either`. See
> `docs/either-reopened.md`.

### Repeaters

**DECIDED.** A million-row table cannot have a million `NodeDesc` entries.
Instead, one table entry marks a **template range plus a runtime instance
count**, with instance state in a growable side arena and only the visible
window materialized. Slint's `for` construct works this way.

The resulting scaling property is the important one:

> `NODE_COUNT` grows with how much UI you **wrote**, not how much data you
> **display**.

**DECIDED 2026-09-25 (M41/T41.3): a data change is reported.** A
repeater's bind runs on every layout that reaches it, and under the
`Boundaries` default an unmarked repeater is not reached. The data's
version is `Repeat::generation`, which a value `#[bind]` writes from the
application's state and which marks exactly that repeater; the other
report is `Host::invalidate`. A marked repeater lays its rows out under
`Changed::ALL`, since a row's indices are its arena's, not the main
table's (`docs/plan-boundaries-repair.md` §2.3, §6).

**DECIDED 2026-11-19 (M92/T92.90): a row bind is lent the application's
state.** The bind is `fn(&mut T, usize, &S)` on a `Repeat<T, S>`: still
a `fn` pointer, with the `#[state]` of a split application as its third
argument, lent through `App::layout_parts` and carried, erased, on
`LayoutCx`. A list of the application's own data no longer reads a
global, which the `alloc` tier lacked and two hosts of one program
shared. An unsplit application has nothing to lend and uses
`Repeat<T, ()>` (`docs/events-decision.md`, "A row bind is lent the
state").

**A repeater's rows are not watched for visibility** (M85/T85.3, §12
item 12): the host's pass lists table nodes carrying
`NodeDesc::WATCHES_VIEW`, and arena rows are not in the table. Inside a
repeater the signal is its window range, `first_row()..first_row() +
window_len()`. **DECIDED 2026-10-06 (M85/T85.4): a `Pop` in an arena is refused at
construction.** `Repeat::new`, `List::new` (and `Default`) and
`Dyn::new` panic when their template's table has an entry carrying the
flag (`widget::table_has_flag`, a `const fn`, so the check folds away
for every other row), with a sentence naming the window range as the
alternative (`crates/fulgurite-widgets/tests/pop.rs`).

---

## 7. Hot reload

**DECIDED.** Hot reload is a hard requirement and it is achievable. Prior art:
`dexterous_developer` does serde-based state migration across dylib reload for
Bevy using `rmp_serde`, explicitly supporting schema evolution.

**DECIDED 2026-10-06 (M83/T83.2): a program's backend factory is not
reloadable.** `Program::backend_with` is window-side: `run` moves it into
the window's `Config` once, from the static binary's program, and calls it
on every `resumed`; a swap never re-reads `Config`, so a hot library's
factory is ignored and changing it needs a restart. The closure is loader
code and never a pointer into a dylib, so rule 3 (below) does not apply
(`docs/plan-gpu-extension.md`, "Not reloadable").

**DECIDED 2026-10-06 (M83/T83.4): shaders are re-sent on every swap and
resume.** A program's shader table (`Program::shaders`) is host-side data:
`Program::host()` installs it (`Host::set_shaders`), the window asks the
session for it (`Session::shaders`, required, so `Hot` forwards it or does
not compile) and hands it to every backend `resumed` makes and again after
every successful swap (`Backend::set_shaders`, required). *(Since
M99/T99.18, R-n-reload-5, it answers the refused shaders' lines: a swap
puts them in the reload's warning (the bar) and `app.reloads`, an install
says them through the diagnostics hook. Since M100/T100.34 the bar's header
is the swap's record alone (`hot::Refusals`), and an install's refusals are
counted apart, as `app.reloads.installs_refused`.)* The table
borrows the session for that call only; a backend copies what it keeps, so
no pointer into a swapped-out library survives (`docs/plan-gpu-extension.md`,
"Shaders are data"; the gates are `docs/results-shader.md` T83.4).
**Driven live since M83/T83.8**: an edit to a running window's WGSL reaches
the GPU with the swap, and the swap's frame repaints the whole window, which
is why a `ShaderId` naming an edited source cannot go stale (`just
hot-window-drive`'s GPU legs; `docs/results-shader.md` T83.8).

### The model

Throw away the tree, rebuild from the new code, graft old *values* back on.
Structure and closures come from the fresh dylib; only data crosses the
boundary. Same model as Flutter and React Fast Refresh.

Make the split a type-level fact, not an attribute you must remember:

```rust
#[derive(Reloadable)]
struct TodoRow {
    #[reload(fresh)] on_toggle: Msg,                // new dylib supplies it
    #[reload(keep)]  label:     String,             // migrated
    #[reload(keep)]  done:      bool,
    #[reload(reset)] glyph_run: Option<ShapedText>, // dropped, recomputed
}
```

The derive emits a parallel mirror type containing only the `keep` fields:

```rust
#[derive(Serialize, Deserialize)]
struct TodoRowSaved { label: String, done: bool }

impl Reloadable for TodoRow {
    type Saved = TodoRowSaved;
    fn save(&self) -> Self::Saved;
    fn fresh() -> Self;                 // constructor from the new dylib
    fn restore(&mut self, s: Self::Saved);
}
```

This is strictly better than `#[serde(skip)]`: `Saved` **cannot** contain a
vtable or function pointer, because the type does not have those fields. The
use-after-free stops being a discipline and becomes structurally impossible.

**AMENDED 2026-10-15 (M91/T91.55, R-docs-3): the trait above is the
design, not the code.** There is no `fresh()` and no `Saved` mirror
type. M49/T49.4 removed `fresh()`, because it was a second construction
path beside the program's boot that nothing checked against it (R5-F10,
`docs/plan-reload-hardening.md` T49.4): an application is built by its
program's boot, always, and a swap re-runs the *new* build's boot and
grafts the kept values onto what it built. `Reloadable` is `save`, which
returns the keep-half as a pointer-free `serde_json` `Value`, and
`restore`, which grafts it (`crates/fulgurite/src/reload.rs`). The
guarantee this paragraph argues for still holds: only `#[reload(keep)]`
fields are saved, so no vtable or function pointer is.

### Container impls — saved data drives arity

```rust
impl<W: Reloadable> Reloadable for Vec<W> {
    type Saved = Vec<W::Saved>;
    fn restore(&mut self, saved: Vec<W::Saved>) {
        self.clear();
        self.extend(saved.into_iter().map(|s| {
            let mut w = W::fresh();   // code from the new lib
            w.restore(s);             // data from the old run
            w
        }));
    }
}
```

`App::fresh()` gives a zero-row list; the restore gives back all 47. This rule
applies everywhere collections appear. *(AMENDED, R-docs-3: the code's
`Vec`, `Option` and `Repeat` impls build each row with `Default`, which is
all a row's `fresh()` ever was, and the application comes from the boot.)*

### Events must be data, not closures

**DECIDED, and it constrains the whole architecture.**

```rust
// Not reloadable — field is a pointer into the old dylib.
struct Button { on_click: Box<dyn FnMut(&mut State)> }

// Reloadable — Msg is a plain serializable enum; the match arm
// that interprets it lives in the fresh dylib.
struct Button { on_click: Msg }
```

This is not merely a workaround for unserializable closures. A closure that
captured meaningful state — `move |s| s.items.remove(idx)` — gets whatever `idx`
the new build hands it, which for a dynamically built list is wrong.
`Msg::Remove(idx)` survives because `idx` is data in the `keep` half. **Elm-style
message dispatch is the precondition for hot reload here.**

**EXTENDED 2026-09-19 (M27/T27.11): `Event::Hover`.** A `PointerMove`
reaches a widget only under pointer capture, and capture is granted only
to a node that consumed a `PointerDown` — so a widget that paints *rows*
could not learn which row the pointer was over except while a button was
held. `Tree` and `OptionList` both shipped with the code for a hot row
and neither could ever receive the event that sets it; a hovered tree
rendered byte-identically to an un-hovered one. Routing the move itself
was tried first and is wrong — `Slider` reads a move as a drag, so a
hover would have dragged it, and `tests/slider.rs` said so. The two
questions are two events: *you are being dragged* is a `PointerMove`,
*the pointer is over you* is an `Event::Hover`, synthesized by
`dispatch` and offered to the hit node alone. A widget that does not
match it is unaffected, which is the safe default. `Event` is still 16
bytes (`tests/gesture.rs`), so `InputQueue`'s size is unchanged.

**DECIDED 2026-11-19 (M92/T92.99): a handler is an `Option`, and one
wiring convention.** Every widget in `fulgurite-widgets` that runs
application code holds its handler in a public field named `on_` and the
event, of type `Option<fn(&mut S, &EventCtx)>`, `None` until assigned;
no constructor takes one and there is no placeholder function. A control
nobody wired therefore has no handler: its press is not consumed, it
publishes no `Click`, and the agent reports it (`W1014`,
`NodeStats::unwired`). Until then a default `Button` held a no-op
function, which looked wired to everything that asked. A composite's
button part is wired as a button (`select.trigger.on_click`,
`video.play.on_click`). A widget that holds text reads it with
`as_str()` and writes it with `set_str` or `set`, each answering whether
the text changed.

**DECIDED 2026-10-06 (M90/T90.2): a secondary button presses nothing.**
A `Right` or `Middle` `PointerDown`/`PointerUp` stops in dispatch before
pass 1 — no widget receives it, no press latches, no pressed bit, no
focus move, no capture end. A right press runs the outside-press
dismissal a left press runs and is then delivered as
`Event::ContextRequest { x, y }`, bubbling from the node under it; its
release and every middle event reach nothing. A right release used to
activate and a right press acted in pass 1 on every widget matching
`PointerDown { .. }`. Middle-click paste and right-button drags are not
supported; `docs/plan-desktop-integration.md` (Decisions) has the reopen
condition, `docs/results-desktop-integration.md` T90.2 the gates.

**DECIDED 2026-10-07 (M90/T90.4): a menu is data, and a choice is an
id.** A menu's entries are `&'static [MenuEntry]` (`fulgurite::menu`)
and which are enabled is a `MenuMask` of state; a chosen entry is its
`u32` id, which reaches the application through one hook,
`Program::on_menu`, installed by `Program::host()` as `on_key` is, so a
swap carries the new build's hook and the loader holds no library `fn`.
A drawn menu's choice is taken once (`Node::take_menu`) from the node
that consumed the release or the Enter — the row list, by table index,
so no wrapper forwards it — and only when a hook is installed; a native
activation is `Event::Menu { id, from }` through the input queue, so a
recorded session replays it. **A disabled entry never reaches the hook,
from any route** (M100/T100.7, R-o-platform-1): `from` names the menu the
id was chosen in, and the hook's only call (`OnMenu::run`, its `fn`
private to `menu_hook.rs`) maps the id to its position in that menu and
asks that menu's mask, for a native activation and an accelerator alike;
an id the menu does not hold, or a menu never declared, runs nothing. A
drawn list's row is judged by the list's own mask. `ContextMenu<W>` opens its `CommandList`
at the request's point (`Anchor::At`). `docs/results-desktop-integration.md`
T90.4 has the gates.

**DECIDED 2026-10-07 (M90/T90.5): the menu bar is drawn, and accelerators
are the host's.** `MenuBar` draws the program's `&'static [MenuSection]`
on every platform (owner decision D2; native `muda` deferred until CI
has a macOS or Windows leg). `Program::menu(sections, enabled)` installs
the same data into the host through `Program::host()`, so a swap carries
the new build's table: a key press no widget consumed is offered to the
enabled entries' accelerators before `Program::on_key`, so a key is
handled once — by a widget, by a menu entry, or by the key hook. A typed
character in a node with a caret is that node's, and so is a typed space
(M94/T94.8, R-h-shell-3: `Key::Space` was left out, so a space typed into
a field ran an application's Space binding). **On a non-Latin layout a shortcut reads
the physical key** (M94/T94.9, R-h-platform-1, owner decision D2): with
Ctrl, Alt or Super held and a logical character outside ASCII,
`translate::shortcut_key` answers the physical key's US character, for
the clipboard keys, the accelerators and widget shortcuts alike; typing
keeps the logical key, and a Latin layout keeps its own letters. In a window, Ctrl+V is
consumed as a paste only when the focused node took it
(`Session::paste` answers `Option<usize>`). `docs/results-desktop-integration.md`
T90.5 has the gates. A pasted line ending reaches a node with no paste of
its own as an Enter press and release, and only a node with a caret or one
that took a character of the paste (M94/T94.7, R-h-shell-1): it was a press
alone, for any node, so a pasted line clicked a focused button and left
Enter held.

**DECIDED 2026-10-07 (M90/T90.6): a tray crosses the seam as data.**
`Program::tray(TraySpec)` declares the icon (RGBA pixels), tooltip,
entries and an `enabled` fn of state, installed by `Program::host()` so a
swap carries the new build's spec. The window reads two owned answers
through required `Session` methods: `tray_model` (the content copied out,
with a hash it rebuilds on) and `menu_state` (the enabled mask, `Some` only
when it changed since last asked, asked through the host's guard). No `fn`
of the application's reaches the window; whether a tray exists at all is
the window's and not reloadable (`docs/plan-window-reload.md` §2.7).
`docs/results-desktop-integration.md` T90.6 has the gates.

**DECIDED 2026-10-08 (M90/T90.7): the Linux tray is `ksni` 0.3 over
zbus, no GTK** (owner decision D2 stands). `fulgurite-winit`'s
default-off `tray` feature shows a program's tray as a StatusNotifierItem
with a dbusmenu menu on a thread of its own; a click sends only the
entry's id, posted as `Event::Menu` (from `MenuSource::Tray`) to the
program's primary session, where the host refuses an entry the tray's mask
disables (M100/T100.7: `ksni` runs any clicked id, so the mask only draws).
K90c's size bound was **re-budgeted by the owner (2026-10-07) from 3 MB to
3,300,000 B** for plain `tray` (measured +3,286,360 B without `a11y`):
a library cannot ship a size profile, so the default is what an
application pays. `tray-no-tracing` (it silences the whole build's
`tracing`) and a three-line profile recipe are opt-in.
`docs/results-desktop-integration.md` T90.7 has the table and the gates.

**REFINED 2026-08-31** (`docs/events-decision.md`): the constraint stands —
event *payloads* must be data, never captures — but the static tree removes
the reason handlers capture (identity is positional; repeater rows re-bind
from data every frame and arrive as dispatch arguments), so tree-internal
handlers are plain `fn` pointer fields (capture-proof by type, re-supplied
by the new build's boot), already validated live by `Repeat.bind` in the
Step 4 demo. `Msg`-shaped data survives at exactly one seam: work in flight
across a frame/thread/reload boundary, which rebuilding the tree cannot
reach into. *(This said `fresh()` for the rebuild until M49/T49.4 removed
it; AMENDED, R-docs-3.)*
Implementation plan: `docs/plan-events.md`.

**MADE CONCRETE 2026-09-20** (M28/T28.4, `docs/plan-tasks.md` §2.5, and
`docs/results-tasks.md` for the measurements): the seam this paragraph
anticipated is now two fixed-capacity queues and nothing else (the
outbox at a capacity the application chooses, `Outbox<N>`, since
M92/T92.36).
`inbox::Inbox<A::Msg>` carries results *into* the frame;
`deferred::Outbox` (in `spawn` until M92/T92.31; it is a fixed array and
builds in every tier) carries requests *out* of it, as
`Descriptor { kind, step, payload }` — three `u64`s, no code. A handler
is `fn(&mut S, &EventCtx)` and so cannot be handed a spawner; it pushes
a value, and the host pairs each descriptor with a job `fn` from the
**currently loaded** build at the moment of spawn, which is what keeps
the pointer out of flight. An unrecognised `kind` is dropped and
counted, never guessed at, exactly as the reload model already treats an
enum variant a new build removed.

**CORRECTED 2026-09-25 (M47/T47.1, `docs/plan-timers-wake.md` §2.1):** a
timer on an idle *window* fires. Until T47.1 it did not — the loop woke
at the deadline and drew no frame, and the live gate could not tell
because its every read asked for one (`docs/results-tasks.md` T28.12,
the correction). The window now fixes the deadline as an instant after
each frame and turns a wake at it into a frame; while a panic is shown
the timers are frozen and a retry starts from `dt` 0. **Catch-up is
arithmetic since M47/T47.2**: a stall fires at most a full outbox and
counts the rest (`Host::timer_coalesced`), where it used to hang or lose
them uncounted (`docs/results-tasks.md` T47.2).

**DECIDED 2026-09-26 (M47/T47.3, `docs/results-tasks.md` T47.3):** the
default spawner is a small pool — at most `Threads::cap` long-lived
workers, started lazily — not a thread per job, so a timer tick no
longer costs an OS thread. And the host keeps a **ledger** of every job
spawned and not yet landed (body returned, every result drained); its
length is `Host::in_flight`, the one in-flight count M48's "settled"
answer and M49's re-issue across a swap read.

**DECIDED 2026-09-27 (M49/T49.10, `docs/results-tasks.md` T49.10):** a
window's hot swap **re-issues the work in flight** to the new build. The
old session saves the ledger's unsettled descriptors, less running
subscriptions and jobs a cancel has made stale (`Host::reissuable`;
the second since M91/T91.36), beside its kept state. The new build's
boot keeps them, and once every session of the swap has booted the
loader starts them through the new build's own `App::job_for`
(`Session::start_carried`, `Host::reissue`; deferred since M91/T91.40, so
a refused swap starts nothing). Delivery across a swap is at least once: the old
worker cannot be stopped, so a job with a side effect may perform it
twice. Until then a chain in flight at a window swap was dropped silently,
and the docs credited M28/T28.7 with carrying it.

**DECIDED 2026-10-06 (M84/T84.7, `docs/results-tasks.md` T84.7):** a
subscription that is no longer declared **stops**. Its job's `JobTrack`
gains a `stop` flag the host sets in the diff; the body asks
`Sender::is_stopped` and returns, and the drain drops what it sent and
counts it (`Host::stopped_dropped`). The stop is cooperative, so a body
that never asks runs on with its results discarded. A stopped job is
not re-issued across a swap. Until T84.7 the host only forgot the
entry, and the worker's messages kept being applied.

**DECIDED 2026-10-06 (M88/T88.1, `docs/plan-platform-requests.md`,
`docs/results-tasks.md` T88.1):** a **third route back into the frame**,
beside the inbox's channel and the outbox's way out: the **progress
slot**. `Sender::progress` replaces the value in a one-value slot on the
job's own `JobTrack` and never touches the channel, so it never blocks
and is never refused. The host's pump takes each fresh slot before it
drains the channel — at most one value per job per pump — and ORs a
change into the same flag the channel's drain sets, so an unsplit
application under `Boundaries` is marked. A job does not leave the
ledger while its slot is fresh, so its last value is always applied;
a replaced value is counted (`Inbox::coalesced`), a stale or stopped
one is dropped and counted as the channel's are, and a stopped job
counts as finished once its slot and messages are drained. This is
iced's `Sipper` without a closure: the body converts each value on the
worker, in the build that spawned it. Until T88.1 a job streaming
10,000 values through `send` lost 9,744 of them and its last
(`docs/results-tasks.md`, M88 baseline).

**DECIDED 2026-10-06 (M88/T88.3, seam S1, `docs/plan-platform-requests.md`,
`docs/results-tasks.md` T88.3):** a **third queue, out to the window**:
`request::Requests`, beside the outbox. A screenshot or a clipboard
request is work only the window can do, so it is not a job: a handler,
an `apply` or the boot pushes a `Copy` `Request` carrying the
application's tag (`App::requests`); the window drains it through the
required `Session::take_requests` in `redraw` after the present-or-skip
decision and after every agent call, and answers through
`Session::answer`. The answer is converted by `App::answered` **in the
build loaded when it arrives** and applied inside that call, so nothing
converted is pending at a swap (`request_across_a_swap`,
`answer_then_swap`); a change it reports reaches the next pump as the
drains' own change flag and asks for the frame that shows it. A
clipboard write's bytes come from `App::clip_for` at the drain, never
from the request; a derived application names it, `App::answered` and
`App::failed` with `#[app(clip_for|answered|failed = f)]` (M104/T104.7,
#11). A screenshot answers from `Backend::frame_rgba`.
**Since M88/T88.4** a clipboard request reaches the platform clipboard
(`fulgurite_winit::Clipboard`): text and HTML on the clipboard, text on
the primary selection, `Written` or `Refused(Failed)` for a write, and
`Refused(Unsupported)` for what the build or platform cannot do — no
`clipboard` feature, a primary selection off X11, HTML on primary
(`docs/results-tasks.md` T88.4). **Since M88/T88.5** images too, RGBA8, in
a window built with the default-off `clipboard-image`; without it an image
request is `Refused(Unsupported)` (`docs/results-tasks.md` T88.5). Native Wayland has no clipboard in this
build (no `wayland-data-control`).

**DECIDED 2026-09-26 (M47/T47.7, `docs/mobile-decision.md`):** a window
keeps its images across suspend and resume — `Backend::take_images` is
required, and `suspended` takes the source back before the backend is
dropped. And a dropped GPU present is asked for again, a bounded number
of times (T47.4); a still window's idle cost is measured at last —
`docs/results-frame-cost.md`, Idle (T47.8).

### Sequence — not negotiable

The old tree's `Serialize` impls, `Drop` impls, and vtables all live in the old
dylib:

1. `save()` **while the old lib is still loaded** → pointer-free bytes
2. Drop the entire old tree (old `Drop` impls run), still loaded
3. Unload (or don't — see below)
4. Load new lib, run its boot, then `restore(bytes)` *(it said
   `App::fresh()` until M49/T49.4; AMENDED, R-docs-3)*

The classic bug is keeping the old tree alive across the swap as a safety net,
which guarantees destructors run against unmapped code.

**DECIDED 2026-09-24 (M32): what `fresh()` is not asked for.** A
stylesheet is code-shaped data and comes from the program's
*description* (`fulgurite_shell::program`), which is the one place the
window, every headless host and a swap all ask: `Host::adopt` re-asks the
description's sheet of the adopted application. `Application::style` and
the window's `Config::stylesheet` are gone — they were two sources, and
the window silently ignored the first (`docs/plan-program.md`).

**DECIDED 2026-09-27 (M60/T60.1): a key no widget took is the
program's.** `Program::on_key` holds a hook over the application's
*state* — handler-shaped work — that `Host::pump_with` offers each key
press dispatch did not consume and the focused node does not own
(`Node::owns_arrows` owns its navigation and editing keys). It returns
`KeyOutcome`: `Handled` is marked as a handled event is, `Quit` sets
`Host::quit_requested`, which a window exits on through
`Session::wants_quit`. One path: the window, `Program::host()` and the
agent's `input.key` all pump the same host (`docs/plan-tally-slim.md`
§2.1).

**DECIDED 2026-12-29 (M104/T104.19, issue #24): Alt or Super with Left
or Right is the program's from any focus.** Off macOS, `Key::to_app`
names those presses: dispatch offers them to no node and runs no arrow
group, and no node owns them, so they reach the accelerators and then
`on_key` (back and forward, as in a browser). macOS keeps Alt+arrow as
word movement and Command+arrow as the field's; Up and Down stay the
focused node's everywhere (`docs/plan-issues-m104.md` T104.19).

**DECIDED 2026-09-27 (M60/T60.2): a sheet may be keyed on state.**
`Program::style_by(key, sheet)` is `sheet(key(app))`, re-asked where
`style` is and also whenever the key's value changes, which
`Host::pump_with` compares after `App::update` and before layout — so
the frame that lands the change is drawn with its sheet, on every path.
The whole sheet is re-applied: scoping saved 2% at the tally's size
(`docs/results-cascade-cost.md`, M60/T60.2).

**DECIDED 2026-11-18 (M92/T92.32): a program carries its palette's key,
its spawner and its retention.** `Program::palette_by(key, palette)` is
asked at the same point as a keyed sheet and before it, so a handler
re-themes its own frame with no call from outside the application.
`Program::spawner(make)` installs the program's own `Spawner` in every
host built from it, in place of the thread pool, and
`Program::retention::<R>()` makes the retention a type parameter of
`Program`, `Local` and `Live` beside the strategy. Until then both
seams stopped at `Host`. `Spawner::run_pending` is required, because a
program's spawner is usually a wrapper. The page colour was still a
constant the window read once; the next entry closes that.

**DECIDED 2026-11-20 (M92/T92.94): the page is keyed too**, by
`Program::page_by(key, page)`: asked after every pump, and a new answer
owes the whole surface, because the page shows where no node paints
and that is no node's damage. A window asks its session for the page at
every present. The desktop's theme is
`Event::Theme { dark }`, addressed to `Program::on_theme` as a native
menu activation is to `on_menu`.

**DECIDED 2026-12-29 (M104/T104.20, issue #23): back and forward are a
request to the program.** A window posts `Event::Navigate { forward }` on
the press of a mouse's back or forward button, or of the browser keys,
addressed to `Program::on_navigate` as the theme is to `on_theme`: no
node, no press, focus or capture, and nothing with no hook.
`PointerButton` stays three (T14.3). An open modal does not hold it back;
Alt+Left and Alt+Right stay keys for `on_key` (T104.19's
`Key::to_app`), not this event (`docs/plan-issues-m104.md` T104.20).

**DECIDED 2026-11-19 (M92/T92.99): a program sizes its hosts' input
queue.** `Program::input_queue(n)`, 64 when unset; it was a constant of
the shell. The queue's slots are the driver's last parameter, an inline
array on a device and a `Vec` in the std host, over one ring
(`fulgurite::InputRing`), so no host, session or program type gained a
parameter. `docs/results-embedded.md` ("Capacities are the
application's") has the measurement.

**DECIDED 2026-09-28 (M61): a stylesheet may be a `.lss` file, parsed at
compile time.** `include_lss!(Tree, "app.lss" [, block])` runs
`fulgurite-lss` (Lumen's lexer and parser, trimmed) while the crate
compiles and emits the `const` rules a person writes — byte-identical in
the firmware (K1) and under 100 ms of build time (K2,
`docs/results-lss.md`). v1's grammar is what this cascade can apply: one
simple selector per rule, a declaration per `Patch` setter, `@tokens`,
palette roles as `$tokens`, and `@sheet` blocks for a `style_by` key;
everything else in Lumen's grammar is a named compile error. Ids and
classes are asserted against the tree type; kinds are not (no `const`
kind on `Widget`) and stay `W1010`'s. **AMENDED 2026-10-15 (M91/T91.42):**
the tree type includes its `Repeat` and `List` row templates, through
the required `Widget::ARENA_NAMES`; a `Dyn`'s content, type-erased, is
refused and left to `W1010` (`docs/plan-lss.md` §2.3). The same parser reads the file at
run time in debug and `reload` windows (`Program::live_lss`, called by
the window crate because the shell is built without debug assertions;
**AMENDED 2026-10-15, M91/T91.43:** polled every 250 ms on an idle
window),
and a release window without `reload` links none of it (K3). A cascade
at compile time is **deferred** (`docs/plan-lss.md` §4). This was
`docs/plan-lumen-parity.md` Phase C's first half. **AMENDED 2026-11-23 (M62/T62.1–T62.4):** an `@theme` block lowers to a
`Palette` over the core one of its name (`include_lss_theme!`), which a
program publishes by name for `app.setPalette`
(`Program::palettes`); a theme of the program's own name is
`@theme ocean extends <base>`, the base a core palette or a theme above
it in the file, with the chain's roles flattened over its core palette
(**DECIDED 2026-11-23**, `docs/plan-lss-selectors.md` T62.3's addendum); the colour functions
are evaluated at build time, and a colour outside sRGB is an error that
names the nearest one in it, never clamped in silence; the padding longhands
compose with the shorthand in declaration order, through a `Patch` that
holds an `Edges` and a mask of the sides it sets, which is smaller in
every firmware than the `Option<Edges>` it replaced. A CSS name `.lss`
spells differently is refused with its spelling, never accepted
(`docs/plan-lss-selectors.md`). **AMENDED 2026-12-05 (M97/T97.24, decision
Q13 of `docs/plan-review-fixes-a24949d4.md`):** a number the core would
clamp or repair is refused, not lowered: a negative px `width`/`height`,
a dim outside 0 to 1, a `font-weight` outside 1 to 1000, a `line-height`
outside 1/16 to 255/16; so are a bare `#` and an unclosed `/*`.
**AMENDED 2026-11-23 (M62/T62.5):** a
selector may be a compound (`#card.wide`, `button.primary`), whose
specificity is CSS's (ids, classes, kinds) tuple; **the cascade's order
is the sheet's**: a `Stylesheet` is in ascending specificity, checked by
a `const fn` at build time for a hand-written sheet and sorted, stably,
where a host takes one, and the cascade walks it once per node
(`docs/lss-selectors-decision.md` §1). **AMENDED 2026-11-23 (M62/T62.6):**
the child and descendant combinators, matched right to left with
backtracking, at most eight steps (the backtracking stops once a step has
walked to the root, M97/T97.26); a chain crosses from a template's root
to its arena's owner, so `#list > Row` styles a repeater's rows (option
(a), §2 of the record); there is no sibling combinator, which the scoped
cascade's soundness needs. **AMENDED 2026-11-23 (M62/T62.7a):** the input
states `:hovered` (the hit node and every ancestor, as CSS's `:hover`),
`:pressed`, `:focused` and `:focus-visible` (the node only) are parts of a
compound, read from the `Interaction` every cascade is handed; when one
moves, the driver re-cascades and marks only the subtrees of the nodes
whose state changed and that a state rule names (`style::restyle_states`);
state rules reach main-table nodes only, and one naming only a row
template is a build error (§3 of the record; K62.3 ×1.32,
`docs/results-lss.md`). **AMENDED 2026-11-23 (M62/T62.7b):** the widget
states `:checked`, `:unchecked`, `:expanded` and `:collapsed` are parts too,
answered by `Node::style_state` (asked by table index, so a wrapper is
never the receiver) and read by the cascade from a snapshot the host keeps
of the nodes some widget-state rule names (`style::WidgetStates`, lent
through the `Interaction`), never from the tree; each pump the driver asks
every watched node and re-cascades and marks only the subtrees of those
whose answer changed (`style::restyle_widget_states`); a widget publishes
`toggled` and `expanded` from the same answer. `:selected` and `:mixed` are
refused, deferred to M64 (§3 of the record, "Built (T62.7b)"); M64 made
`:selected` a row's state (T64.15, below) and kept `:mixed` refused (its
Q8).
**AMENDED 2026-12-01 (M64/T64.1):** `Patch`'s eight `Option<f32>` lengths
and ratios (spacing, radius, font size and weight, shadow, the two dims,
line height) take the longhands' shape too, bare values under one
presence byte (`Scalars`, private, written only by the setters), so
`Patch` is 140 B on a host rather than 168 and the cascade runs fewer
instructions (`docs/results-lss-parity.md` §6).
**AMENDED 2026-12-01 (M64/T64.2):** a rule may nest rules, as CSS
nesting does, and the parser desugars them to the rules they stand for
before anything else sees the sheet: `&` joins its compound to the
parent's, a bare selector is a descendant step, a leading `>` a child
step, at most 8 levels and 256 selectors a nested rule; `&` at the top
level is an error. Nothing at run time changes, and every firmware is
byte-identical (`docs/results-lss-parity.md` §7).
**AMENDED 2026-12-01 (M64/T64.3):** `calc(..)` over numbers, px,
durations, angles and `$tokens`, with CSS's precedence, is evaluated when
the sheet is lowered, and its answer is judged by the property as if it
had been written; mixing dimensions and any `%` inside it are build
errors (a length `%` stays decided against, plan §4). `s` beside `ms`,
`deg` and `turn` for T64.4's gradient angles (`docs/results-lss-parity.md`
§8).
**AMENDED 2026-12-01 (M64/T64.4):** a fill table is written in the
sheet, `@fills { hero: linear-gradient(..); … }`, and lowers to the
`Fill` literals a person writes (`include_lss_fills!`, and
`lss::load_fills` at run time); `background-fill: hero` lowers to the
entry's index, and a role stop keeps its role, so `Host::set_palette`
re-resolves it. Nothing in the core changed; `background` is not
overloaded (`docs/results-lss-parity.md` §9).
**AMENDED 2026-12-01 (M64/T64.5):** `!important` ends a declaration, and
the lowering splits each important declaration off its rule into a rule
of its own whose selector is in the important tier
(`Complex::important`, the specificity key's top bit, which the three
five-bit counts never reach), so it sorts above every unimportant rule and
the tier's rules order among themselves as the rest do. Sheets are sorted
when they are built, so the tier is a sort key and the cascade is
unchanged: every firmware byte-identical, and the K62.1 arms' instruction
counts flat against their parent (`docs/results-lss-parity.md` §10).
**AMENDED 2026-12-01 (M64/T64.6):** `:readonly` is a widget state
(`StateSet::READONLY`), which a `TextInput` answers from `read_only` and
publishes as the agent's `readOnly` from the same answer. `:disabled`
(`StateSet::DISABLED`) is two-phase (plan Q7): the cascade resolves a
node's `disabled` with every `:disabled` part unmet, and walks a node it
resolved disabled once more, from its seed, with the part met, so the
`:disabled` rules apply in the sheet's order on the frame `disabled`
changes; it needs no snapshot and no trigger. A `:disabled` rule may not
set `disabled` (`Stylesheet::new` panics, the lowering refuses), it stands
in the subject only, and both states need `alloc`. The second walk is out
of line, because inlined it cost every cascade (`docs/results-lss-parity.md`
§11).
**AMENDED 2026-12-05 (M97/T97.6, R-k-core-style-lss-1):** after every rule
has applied, the cascade carries a resolved `disabled: true` down to every
descendant (`style::inherit_disabled`, only for a sheet that disables
anything), so each node's `record_painted` fades it and input, the
announcement and paint read one answer. It runs after `:disabled`'s second
walk, so the state still matches only a node a rule disabled (Q5 keeps the
limit above). An arena's rows are faded by their owner at layout
(`ops::fade_rows`).
**AMENDED 2026-12-01 (M64/T64.7):** `@media` blocks are sheets a host
includes or not. Each lowers to `style::Media` — queries, any of which may
match, each inclusive bounds on the window's logical width and height, its
scale and the last theme event's scheme — and its rules; a host composes the
rules of the blocks that match with its sheet into one sorted `SheetBuf`
(`SheetBuf::compose`), media rules after the sheet's, and does so only when
the set that matches changes (a resize, a scale change, a theme event), then
cascades the whole tree once. A resize that crosses no breakpoint cascades
nothing and allocates nothing (`docs/results-lss-parity.md` §12). No pointer
or platform query, and no container query (plan §4). A live window re-reads
the media blocks and fill table a program said came from its file
(`Program::media_lss`, `Program::fills_lss`; M102/T102.4) and keeps any
others as built. Every path that cascades uses the composed sheet,
`Host::restyle_subtree` included since M94/T94.6 (R-h-shell-4): it had
cascaded the sheet it was handed and composed afterwards.
**AMENDED 2026-12-01 (M64/T64.8):** a class may be **dynamic** (Q13 (a)):
`#[widget_class("value", dynamic("pos", "neg"))]` on a field stores each
dynamic name in `NodeDesc::classes` behind `style::DYN_PREFIX`, which no
static match meets, and sets `NodeDesc::DYN_CLASSES`; the field's widget
must carry the bits (`style::HasClasses`; `Label` and `Button` hold a
`Classes`, with `std`) and answers them from `style_state` as
`StateSet::DYNAMIC`, written by `#[bind]`'s value form. The widget-state
snapshot watches a node for each dynamic class a rule names, re-asks it
every pump, and re-cascades and marks the subtree of a node whose named bit
changed. A dynamic class matches as a class (`compound_matches`, and a
cold per-node walk, `dyn_walk`, for the simple selector), so a tree without
one pays a flag test a node (`docs/results-lss-parity.md` §13). Not on a
derived container (no field to keep the bits) or in a row template.
**AMENDED 2026-12-21 (M104/T104.6, GitHub #8):** a derived container may
keep its own bits, `#[widget(classes = bits)]` naming a `style::Classes`
field (data, not a child), and then declares `dynamic(..)` on itself. As a
row template's root these are a row's classes: `Repeat`'s arena keeps the
template's style once per combination of them a rule names
(`arena::Arena::style_for`, `(2^d - 1) * NODE_COUNT` styles, host only),
and a row is laid out with the style row its bind's bits pick. No instance
carries a style, a class change damages only the rows it moved
(`crates/fulgurite-shell/tests/repeat_classes.rs`), and the firmware is
unchanged. An inner template node still cannot carry one.
**AMENDED 2026-12-01 (M64/T64.9):** a derived row or column spreads the
main-axis space its children leave free by its `Justify`
(`justify-content`: start, center, end, space-between, -around, -evenly),
computed in `place` from the sizes `layout` recorded, so a row with a fill
has none to spread; a derived wrap or grid leaves its `LineGap` between
lines (`row-gap`), `spacing` staying the gap along a line (`column-gap` is
an alias of `spacing`). Both are stored under `rich-style` only, in
`Style`'s two spare host bytes (`Style::arrange`, `Style::line_gap`, plan
§2.2) and in `Scalars`' padding in `Patch`, so no struct grows and a
firmware honours neither (`docs/results-lss-parity.md` §14).
**AMENDED 2026-12-01 (M64/T64.10):** a child's `align-self` (byte A's
bits 3–5) overrides its parent's `align` in a derived row, column and
stack, in layout (so `fill` stretches it) and in place; a wrap and a grid
have no cross alignment to override. It is read by the parent for every
child at every site, margin's shape, and K64.2 fired on it twice, so it is
honoured only with the core's opt-in `margin` feature
(`ops::HONOURS_ALIGN_SELF`, plan Q4's fallback): without it the bits are
stored and not applied, and the sheet lint reports the rule, judged by the
matched node's parent (`docs/results-lss-parity.md` §15).
**AMENDED 2026-12-01 (M64/T64.11):** `overflow: clip` (byte A's bit 6,
`style::Overflow`) makes a derived container clip its children to its box:
its layout stamps `NodeState::paint_mix` bit 24, its paint pushes a clip,
and `ops::clips_at` (the bit, then `Node::clips_children`) is what the
audit, the visibility pass and the agent's damage ask, so all of them and
the derive's `hit` (which always refused a point outside the box) agree.
Not on a hand-written container, which keeps its type's answer; the trait
did not grow a state argument, which cost every firmware a copy of its body
(`docs/text-and-scrolling-decisions.md` A2, amended; `docs/results-lss-parity.md`
§16). The agent's damage is now cut by every clipping ancestor, so a
clipped or scrolled child damages only what it shows.
**AMENDED 2026-12-01 (M64/T64.12):** `text-decoration: none | underline
| line-through` on a `Label` shares the alignment's host byte
(`style::TextLook`, copied raw into `NodeState::text_look` and handed to
`Painter::text_run` unread, the required method `text_spaced` was and
which takes the look where that took an alignment; a provided
`text_spaced` beside it cost every firmware a body per painter). The renderer decodes it, and the `TextPaint` that places the run
adds a `text::DECORATION` placement per inked line at the face's
underline or strikeout figures, which the canvas and the GPU fill; the
text memo does not key on it. The palette gained a `selection` role, which
`TextInput`, `TextArea` and `Selectable` highlight in when their own
`selection_color` is unset (`docs/results-lss-parity.md` §17).
**AMENDED 2026-12-01 (M64/T64.15):** `:hovered` and `:selected` on a
`Repeat`'s row template's root, colours only, give the rows a look and
never a style: three looks per arena (`arena::RowLooks`, hovered,
selected, both), resolved when the arena is cascaded by one-node walks of
the root with the row state held, which `Repeat::layout` writes into the
lit row's own `NodeState` by ring slot in place of its tint. Any other
declaration in such a rule is a build error; `:selected` is a row's state
only, and since M94/T94.4 the main table's matcher refuses it rather than
counting it met (`StateSet::MAIN`, R-h-style-1). No struct grows, and it is behind `rich-style`. The agent's journal
signs a repeater's rows apart, so a row's change damages the row
(`docs/lss-selectors-decision.md` §7; `docs/results-lss-parity.md` §19).
**DECIDED 2026-12-01 (M64, `docs/plan-lss-parity.md` §6–§7): what the
style language does not take, and why.** Container queries are decided
against, because they put layout before the cascade; layout axes stay
derive attributes (Q2 (a)), positioning and `z-index` stay rejected, and
`flex-shrink` and a length `%` stay out because a derived row lays each
child out once. **Deferred**, each to a milestone of its own: the
offscreen layer (and with it `transform`, `filter`, `blend-mode`,
`backdrop-filter` as style and an opacity that is a layer), per-node font
family, italic and `letter-spacing` (the fonts seam), per-side borders
(the struct budgets held, Q3 (a)), `:mixed`, `:required`, `:invalid` and
`:busy` (no widget models them, Q8 (a)), and `@keyframes`, which waited on
transitions that did not ship (T64.13, §8 below). Margin and opacity stay
opt-in (Q14), and `align-self` joined `margin` (Q4). Each of these names
is a compile error that gives its reason. Every M64 capability that is
stored per node is host-only (`rich-style` or an opt-in feature), so no
firmware honours any and every firmware stayed within K64.3
(`docs/results-lss-parity.md` §1).

**DECIDED 2026-09-24 (M36): a panic is caught, located and survived in
development builds.** One guard, `Host::guard`, covers every path that
runs application code; the screen is a display list naming the message,
`file:line:col` and the nearest application frame; state is kept without
rollback and retry is explicit. It is compiled in for debug builds and
release builds with `fulgurite-winit/reload`, and a release build
without it dies. Across a dylib the catch and the hook live **inside the
library**, because a `cdylib` has its own std and its own hook
(`docs/plan-panic-recovery.md`, `docs/step4-hot-reload.md`).

**DECIDED 2026-09-24 (M37): a window reloads itself, with the `Host`
in the library.** The tree holds code, so a loader-side `Host<A>` would
never change. The window drives a type-erased `Session`, and a hot
library exports one through `export_program!`. The boundary is
**borrowed pointers behind an ABI stamp** (compiler, target, profile,
features, layouts, and — since M49/T49.1 — a hash of the source of
every crate whose types cross, because sizes cannot see a reordered
enum), chosen by
measurement over a byte encoding (`docs/step4-hot-reload.md` T37.0). A
swap boots the new build's `program()` and restores per field. A failed
build, a refused library or a panicking boot keeps the running one.
Libraries are never unloaded (`docs/plan-window-reload.md`).

### ABI details that bite

- The byte buffer must be owned by the **host binary**, not passed as a `Vec`
  from old lib to new. Each dylib may have its own allocator instance; freeing
  in the new lib memory allocated by the old one is UB.
- Rust has no stable ABI. Keep the cross-boundary surface to a couple of
  `extern "C"` functions taking raw pointers and lengths.
- `TypeId` is not stable across compilations — any `Any` downcasting needs a
  hand-assigned stable ID.
- `repr(Rust)` field ordering is not guaranteed stable across compilations
  either, so there is no shortcut around full serialization even for
  POD-looking structs.
- **Pragmatic shortcut:** `dlopen` without ever calling `dlclose`. Leaks a few
  MB of address space per reload, nobody notices in a dev session, and the
  entire "old code unmapped while still referenced" class disappears.

---

## 8. Configuration: how the size dial actually works

### REJECTED: feature flags for framework overhead

Cargo features are **additive and unified across the whole dependency graph**.
If a third-party chart widget depends on the framework with `features =
["small"]` and a table widget uses `features = ["large"]`, Cargo enables both.
Mutually exclusive features cannot exist in a library that third parties build
on. Worse, a widget crate author fundamentally cannot know whether the final app
is tiny or huge, so they could not choose correctly even if unification were not
a problem.

For a leaf application, feature flags are fine — you control your own graph. For
an ecosystem framework they are the one mechanism that structurally cannot work.

**Not this rejection: the core's `transitions` feature** (M86/T86.1,
`docs/plan-transitions.md`). It is additive and not exclusive of anything —
the fields it reads exist either way, so a widget crate compiles the same
with or without it, and turning it on only makes `ops::shaded` blend a level
the firmware never writes (`docs/results-transitions.md`, K86a).
**AMENDED 2026-12-01 (M64/T64.13):** nothing writes that level. M86 stopped
at T86.1 on K86b, and the re-read on instruction counts the owner asked for
(M64's Q10) fires too, so the host's transition table, the focus ring's
fade and the defaults are not built, and `transition-duration` is stored
and read by nothing (`docs/results-lss-parity.md` §18). Since then **no
workspace crate enables the feature**: the shell turned it on for every
program, which cost every tree the instructions §18 counts for a level no
frame writes, so only the core's own `transition_shade` test builds it
(`just dev-shape`).

**Nor this: the window's platform back ends — DECIDED 2026-11-19
(M92/T92.20, T92.21).** Which display server and which GPU API a window
links is a choice only the final application can make, and each one is
additive: `x11` beside `wayland` is a binary that runs on both. The
windowing crate takes winit, softbuffer, accesskit_winit and wgpu
without their default features and forwards the back ends; its default
is the clipboard, `fonts`, the software presenter, X11 and Wayland, and,
since the owner reversed D7 on 2026-11-20, the Adwaita decoration stack;
KMS is opt-in (`docs/results-consumers.md`, "The windowing sets", has
the measurement the default was decided on; the crate doc's "The default
features are" sentence is the list, held to the manifest by
`scripts/check_default_features_doc.sh`, M95/T95.19). **The software presenter is a feature too,
`software` (M92/T92.22)**: a build without it links no softbuffer and has
no fallback from a GPU that does not start, which `run` reports as
`RunError::NoBackend` instead of opening the window. **A GPU device lost
while the window runs moves every window on it to the software presenter —
DECIDED 2026-11-21 (M92/T92.80, `docs/results-gpu.md` §6)**; a build without
it returns `RunError::DeviceLost`. **And the font library is a feature too,
`fonts` (M92/T92.26)**: without it a window links no fontdue, and draws
text through a fonts object the program lends (`Program::fonts_with`), or
through the block stand-in. A widget crate never names
one of these, because none of them changes a type a widget sees.
`scripts/check_backend_sets.sh` holds an X11-only graph to no Wayland
crate, and a graph without `software` to no softbuffer.

### DECIDED: one representation, sliding const-ness

Do not build a "small mode" and a "large mode". The `NODE_TABLE` format is
byte-identical across the whole range; what changes is how much of it the
compiler knew. The root table is assembled from three kinds of source:

- **Const sub-tables** — one per component crate
- **Repeater ranges** — template + runtime count (§6)
- **Dyn islands** — plugins spliced in at runtime

All three feed one uniform kind-dispatched traversal loop.

A tiny embedded app is 100% const sub-tables: root table is a single `static`,
`NODE_COUNT` is const, arena is `[NodeState; N]` in `.bss`, `no_std` works
because nothing allocates. A large desktop app is *mostly* const sub-tables too
— it concatenates forty component sub-tables into a `Vec` at startup and splices
in plugins. Same descriptors, same loop, no mode switch, and **a widget crate
compiles identically for both** because it only emits its own const slice.

**RECORDED 2026-11-20 (M92/T92.45, R-g-robust-4): the `alloc` tier ends
the program when the heap runs out.** Its growth (a repeater's window, an
arena's states, a `String` row) is infallible, so a frame that outgrows
the heap reaches Rust's allocation-error handler: the firmware's panic
handler on a device, an abort under `std`. The leaf tier allocates nothing.
`docs/results-embedded.md` ("When the heap runs out") has the frame that
asked. **DECIDED 2026-11-22 (M93/T93.3, R-g-close-53): the abort stays
the policy, and the window's cap is the consumer's.**
`Repeat::with_window_cap` lowers a repeater's window below
`Repeat::MAX_WINDOW`, and `Repeat::heap_bound` states its own heap at
that cap exactly. Fallible growth that materializes what fits cost about
twice as much on a thumb build that links a repeater and could not cover
a row's own allocations; `docs/results-embedded.md` has both figures.

### Type-level axes

Any knob that changes semantics must live in a type parameter threaded from the
app root, or be resolved automatically. **Keep type-level axes to one** —
realistically the arena/allocator. Each one is viral through every signature in
the framework.

---

## 9. The component boundary is the unit of everything

**DECIDED. This is the decision to anchor the framework on.**

A component boundary is simultaneously:

1. **Incremental compilation firewall** — its const sub-table is opaque to the
   root, so editing a leaf recompiles one small crate rather than the whole UI.
   This is the direct fix for the §4 compile-time cost. Without it, "extremely
   large" is unbuildable regardless of runtime performance.
2. **Hot-reload unit** — one dylib, one `save`/boot/`restore` cycle,
   bounded because the rebuild is one crate. *Not* sub-second, as this
   said until M102/T102.16 measured a real application: the showcase's
   edit-to-swap is 1.89 s in `[profile.hot]` and 6.33 s in `release`
   (`docs/step4-hot-reload.md`, "On a real application").
3. **Erasure boundary** — inside, `#[fuse]` monomorphizes freely; at the seam,
   kind dispatch. This is the overhead dial, and it is *local* rather than
   global, which is exactly what a feature flag cannot be (§8).
4. **Observability namespace** — a stable path like `app::sidebar::filter_row`
   that survives reloads. **DECIDED 2026-09-26 (M49/T49.11):** the stable
   path is the author id (`#id`, `#a > #b`). A node's *offset* survives
   only an edit that keeps the tree's shape; a window swap reports a shape
   change (`app.reloads` → `shape_changed`, `Session::shape`), so an agent
   knows to resolve again (`docs/plan-reload-hardening.md` §1.6).

If these four boundaries do not coincide, you end up with four mechanisms that
disagree with each other.

### Agent observability

**DECIDED: target AccessKit; do not build a bespoke agent channel.**

An agent needs a serializable tree with roles, labels, geometry, and state, plus
the ability to synthesize events and observe what changed. That is precisely the
accessibility tree. One implementation serves both screen readers and agents,
and the accessibility work — which is required anyway — stops being a tax.

**One addition beyond AccessKit:** put source provenance in `NodeDesc`. The
macro knows the file and line where each node was declared, so bake
`src_file: u16, src_line: u32` behind a dev-only cfg. An agent's report becomes
"the button at `src/sidebar.rs:42` has zero hit area" — directly actionable, and
it composes with hot reload, because the agent identifies the node, you patch
that line, the dylib swaps, and the node ID is still valid (it is an offset, not
a generated key).

Gate the entire dev surface behind one `cfg` that compiles to nothing in
release. The const tables already exist; only *exposure* is gated, so the
release cost is genuinely zero rather than "small".

**DECIDED 2026-09-27 (M54/T54.1): the screen-reader tree is its own
feature.** "One `cfg`" made the accessibility tree a dev surface, so a
release application could not have one without the agent's cost.
`a11y` gates the tree (every widget's `Node::observe`, the static walk,
`observe::snapshot`) and leaves `NodeDesc` at 48 B; `observe` implies it
and adds the JSON view, `probe`, `stats` and the `src` stamp (72 B).
`docs/plan-a11y-platform.md` §2.1; the sizes are asserted by
`crates/fulgurite-widgets/tests/desc_size.rs`.

**DECIDED 2026-11-19 (M92/T92.23): the two features are the core's
alone, and neither reshapes anything.** A widget outside the core
writes its `observe`, `probe` and `stats` inside the core's public
`a11y_items!` and `observe_items!`, so no widget crate has a feature to
keep equal to the core's; `fulgurite-widgets`' own are forwards.
`Node::node_count` is required in every build. A control's accessible
name is `widget::SpokenName`, one type in every build. Six enums are
`#[non_exhaustive]` and `Event` a seventh; `Cmd` stays exhaustive, and
its rustdoc says why. `docs/results-widget-crate.md` ("One feature
seam") has what was removed; `scripts/check_feature_seam.sh` is the
gate.

**DECIDED 2026-09-27 (M54/T54.2): the platform adapter is the window
crate's, and a turnkey application is accessible when it asks.** "One
implementation serves both screen readers and agents" was true of the
tree and false of the platform: only `examples/counter-window` handed it
to a screen reader, through a hand-written loop (R15-F1).
`fulgurite_winit::a11y` now attaches `accesskit_winit` for `run`,
every `Program` (`Program::accessible` is the run-time switch) and
counter-window alike. The window crate's `a11y` feature is
**default-off** because the kill rule written before it was built fired
on both conditions (`docs/results-a11y-platform.md`): an application
names the feature, as `examples/showcase` does. `just a11y-drive` walks
AT-SPI for both.

**DECIDED (2026-09-25, M39/T39.1): the endpoint is a local line protocol
that refuses HTTP.** Newline-delimited JSON-RPC over TCP, one transport
(`fulgurite_agent::transport`) that every server calls, and a line
that is not a JSON object **ends the connection**. That is framing, not
policy: nothing reads an `Origin` or `Host` header, because every way a
web page reaches a local port begins with an HTTP request line, and no
request line is a JSON object — so a page the developer happens to have
open can no longer drive the application (R14-F1, S0). **Out of scope:**
another process running as the same user, which can already `ptrace` the
application. **A per-session token is deferred, not rejected**: it is the
only option that separates users on a shared host, and the plan's §4
names what reopens it. Per vector, before and after:
`docs/results-agent-transport.md`. **It binds loopback only** (T39.2):
a non-loopback address is refused unless `FULGURITE_AGENT_ALLOW_REMOTE=1`,
which binds it and warns that there is no authentication.

**DECIDED 2026-11-20 (M92/T92.95, R-g-robust-1, R-g-robust-2): a run
asks for the endpoint, and the clipboard is not the endpoint's.** A
window built with `agent` serves only when `FULGURITE_AGENT_ADDR` is set
for that run; `Program::agent` names the address its value `default`
selects. No build-profile gate, because the live gates drive release
binaries. The examples reach the window crate's `agent` only through a
feature of their own (`scripts/check_agent_env.sh`). `app.copy` answers
whether the copy read back (`matches`) and returns the clipboard's text,
and a window serving the endpoint answers any application
`ClipboardRead`, only when `FULGURITE_AGENT_CLIPBOARD=1` (R-g-close-47:
the first form judged by the drain site, and a read raised a frame later
escaped it): the deferral of a
token assumed a same-host peer's reach was bounded by UI control, and
the desktop's clipboard is outside it. The token stays deferred.

**DECIDED 2026-09-26 (M48/T48.7): a stand-in is recognised by
structure.** `Node::node(i)` answers with an enclosing container inside a
branch that is not laid out, and the agent must not paint or probe that
container at `i`. It told them apart by address and kind, which a
same-kind wrapper at offset 0 defeated (`Glass<Glass<Label>>`, R13-F5).
Now `Node::node_count` — required (in every build since M92/T92.23; at
first only under `observe`), emitted by the derive
and `leaf_common!`, one `node_count!()` line in a hand-written impl —
is compared with the table's subtree size at `i`: an ancestor's is
always larger (`fulgurite_agent::live_nodes_with`).

**DECIDED 2026-09-26 (M48/T48.2): `ui.waitSettled` answers from the
host, and "cannot say" is `null`.** It answered `true` in every state
under a comment saying no animation scheduler existed, long after
`App::tick`, timers and the task inbox made one (R13-F1). A host now
says: settled when nothing is animating, the inbox has no backlog, no
job is in flight or has results undrained (M47/T47.3's ledger, less
running subscriptions) and no timer is due within a frame;
the reply names each term. A host that cannot know answers `settled:
null` — not `false`, which would spin every poll to its timeout.
Polling stays the contract; a blocking wait is not built
(`docs/plan-agent-truth.md` §2.2, §4).

**DECIDED 2026-09-25 (M41/T41.4): observing must not change what is
drawn.** The audit's intrinsic probe measures every leaf through
`Node::probe`, and a widget whose `layout` writes state that paint reads
overrides it (`TextInput`, `TextArea`, `Label`, `Repeat`). Until then
an agent build reset every scrolled field it probed, which the
`Boundaries` default then painted (`docs/plan-boundaries-repair.md`
R1-F5).

---

## 10. Build order

**Do these in order. Step 1 is a kill criterion.**

**All six steps DONE (2026-08-30).** Subsequent work — agent parity
P0–P4, the event system E0–E4, and the measurements that overturned §5 —
is recorded in `docs/plan-agent-parity.md`, `docs/plan-events.md`,
`docs/results-*.md`, and the v2 work queue `docs/plan-architecture-v2.md`.

### Step 1 — Validate the compile-time firewall (do this first)

Build a deliberately ugly test app with ~200 components and measure incremental
rebuild time for a single-leaf edit. If component-level incrementality does not
hold, the entire design collapses at scale, and that is far cheaper to discover
in week two than in year two.

Success criterion to fix before starting: pick a target (suggested: leaf edit →
usable reload in under 2s on the reference machine) and hold the design to it.

### Step 2 — Node table + traversal

Derive macro emitting `NodeDesc` tables, `KIND_COUNT` vtables, iterative
layout/paint loops, rigid/flexible partitioning. No hot reload, no observability
yet. Benchmark against a naive `Box<dyn Widget>` tree at 10, 1k, and 100k nodes
— the crossover behaviour from §4 needs to be measured, not assumed.

**DONE 2026-08-30.** Built in `crates/fulgurite{,-macros}`; measured
~~crossover between 10 and 1k nodes (static wins ~16–21% above it, loses ~16%
at 10 nodes)~~ — *superseded 2026-09-02: on the recursive implementation
there is no crossover; 10 nodes is a toss-up and static wins ~31% at 1k
and 100k (`docs/results-step2-crossover.md`, header note).* Two deviations from the §5 sketch proved necessary —
`parent`/`next_sibling` fields in `NodeDesc` and once-per-*container*
dispatch (per-child dispatch loses to naive dyn outright). See
`docs/step2-design-notes.md` and `docs/results-step2-crossover.md`.

### Step 3 — Repeaters

Virtualized list with template + runtime count. Validates that `NODE_COUNT`
scales with source size rather than data size.

**DONE 2026-08-30.** `Repeat<T>` contributes one table entry; the template
is `T::SUB_TABLE` itself, so no skip logic exists anywhere. Measured flat
1.26 µs/frame from 1k to 10M rows (35-row window) against a materialized
tree that grows linearly with its rows (the 1M-row figure first cited here
measured a malformed table; corrected in `docs/step3-repeaters.md`). `NODE_COUNT` data-independence is a compile-time assertion. See
`docs/step3-repeaters.md`.

### Step 4 — Hot reload

`Reloadable` derive, save/fresh/restore, dylib swap, `Msg`-based events. Depends
on Step 1 having succeeded.

**DONE 2026-08-30.** `Reloadable` + derive with keep/fresh/reset field
classes, nested widget recursion, Vec-arity-from-saved-data, and per-field
fallback with logging (which resolves §12.2 as the general mechanism, not
an enum special case). Live dylib swap demo passes the full §7 sequence:
`scripts/hot_reload_demo.sh`. See `docs/step4-hot-reload.md`.

### Step 5 — Observability

AccessKit integration plus source provenance in `NodeDesc`.

**DONE 2026-08-30.** `observe::snapshot` → `accesskit::TreeUpdate` (one
tree for screen readers and agents; the JSON agent dump is derived from
it, so they cannot drift). `NodeDesc.src` provenance stamped const by the
derive; ids positional for table nodes, row-stable for repeater
instances. Gated behind additive `observe`/`reload` features (Step 4's
gating debt paid); zero release cost verified by re-running the Step 2
benchmark unchanged. Deferred: action synthesis (needs events),
incremental TreeUpdates. See `docs/step5-observability.md`.
*Amended 2026-09-27 (M54/T54.4):* action synthesis is **DONE** — an
assistive technology's request is `Event::Action { node, action }`,
delivered through `on_event` from its target like a key, and a node
publishes exactly the actions it handles (`docs/plan-a11y-platform.md`
§2.4; `crates/fulgurite-widgets/tests/a11y_roles.rs` invokes every
one). *Amended 2026-09-27 (M54/T54.1–T54.2):* the tree is its own feature,
`a11y`, which `observe` implies, and the window crate hands it to the
platform (behind that crate's default-off `a11y`); until then no
turnkey application reached a screen reader.
*Amended 2026-09-26 (M48/T48.5):* "cannot drift" was true of the walk
and not of the JSON — the agent's `ui.getTree` carried a second
hand-written serialiser, and both dropped every state a widget publishes
(`toggled`, numeric value, `expanded`, `modal`, `hidden`, actions). One
function, `observe::node_json`, now serves both, with an equality test.

### Step 6 — `#[fuse]`

The optimization dial. Deliberately last: it is a refinement, and its value can
only be judged against Step 2's measurements.

**DONE 2026-08-30 — and with it the build order is complete.** Spelled
`#[widget(axis, spacing, fuse)]`: one table entry, one kind, subtree
layout/paint as straight-line `Inline` code, geometry exactly equal to
the unfused twin (tested). Measured against Step 2's arms: 43 ns at 10
logical nodes (closing the dyn gap, −36%), −61%/−64% vs the table at
1k/100k. Per-*type* monomorphization keeps §4's per-position blowup
shut. Costs recorded: fused internals are opaque to Step 5's
observability and hold no per-node state. See
`docs/results-step6-fuse.md`.

---

## 11. Honest risk assessment

### Performance expectations — calibrate these

In a mature retained GUI, **the tree walk is rarely the bottleneck.** Frame time
goes mostly to text shaping and rasterization, GPU command submission, and
damage computation. Layout and paint traversal are often in the 5–15% range.

So if the static tree makes traversal 3× faster than a dyn-based one, that buys
a few percent of frame time. Meanwhile **invalidation architecture — which is
completely orthogonal to whether the types are static — decides whether you
touch 3 nodes or 3000.** A `Box<dyn Widget>` tree with correct relayout
boundaries beats a static tree with sloppy invalidation by an order of
magnitude, and no amount of monomorphization closes that gap.

The two advantages that are real and that nothing else gives:

- **Zero allocation for the entire UI** — not "few", zero. This is why Slint
  went this way: microcontrollers with no allocator and a fixed memory budget
  known before shipping.
  *Qualified 2026-09-25 (M50/T50.1), and the qualifier closed 2026-09-27
  (M50/T50.2):* it holds for `pump`, for a block-glyph raster and for
  the truetype raster and `FontMetrics` (`docs/results-allocation.md`,
  "The truetype path, covered"). What remains outside it is stated
  there: a run that needs a fallback face, a glyph too large to cache,
  the threaded rasteriser's stated spawn budget (M50/T50.4), and wgpu's
  own per-frame encoding on the GPU path — what `fulgurite-wgpu` adds
  on top of it is gated at zero since M51/T51.4.
- **Const-folded rigidity** — a dynamic tree checks the flag at runtime per node
  per frame. The static version does not have the check at all.

**Implication for prioritization:** invalidation granularity, text caching, and
damage tracking deserve at least as much attention as the static tree. Do not
let the interesting part crowd out the effective part.

**DECIDED 2026-09-24 (M29, M34): the bounded strategy is the default.**
*Evidence re-gathered 2026-09-26 (M41/T41.7, `docs/plan-boundaries-default.md`
T34.2 as amended): 6 083 live frames judged by the redesigned oracle,
beside plain `Boundaries` legs; five probe defects it found are fixed, and
one unreproduced divergence (`OptionList`, `size`) is open in
`docs/plan-boundaries-repair.md` §6.*
`Boundaries<256>` is `Host`'s default and the window's. `Everything` is a
diagnostic **the application chooses in code** —
`Program::invalidation::<Everything>()`, or `Local<A, P, Everything>`
(a window's `WindowSlot` holds either, strategy-free, since M89/T89.1) —
since M55/T55.4 (R12-F5): as the `everything` feature it changed the type
of every public `host` field in the build graph, because cargo unifies
features (`docs/plan-derive-dx.md` §2.1); a binding marks its own node, and a click on a
split application narrows too. The evidence is
`docs/plan-boundaries-default.md` T34.0–T34.2; the figures are
`docs/results-damage-precision.md` T29.3, T29.6 and T34.2.
**M41 is repairing what the flip exposed** (`docs/plan-boundaries-repair.md`):
T34.0's inventory missed `Host::compose`, which marked nothing, so an IME
commit was painted over a stale layout until M41/T41.1 made it mark the
focused subtree; the host's writes are now audited method by method in
`docs/plan-boundaries-default.md` T34.0. The other known unmarked writes
(a `Repeat`'s data, the agent's probe, a paste's measurer) are gated and
fixed by M41's later tasks, and the re-validation found the probe's class
in five more widgets (T41.7).
**DECIDED 2026-09-27 (M53/T53.2–T53.3, `docs/plan-frame-cost.md`): a
frame pays only for what it marked.** The arena cascade asks only the
marked nodes, and a pump with nothing marked, handled, applied or owed
is skipped outright under a strategy that can skip — no place, paint or
`finish`, damage `None` — with the shadow oracle judging skipped frames
too. An unmarked write to the tree, which paint used to hide, now paints
nothing at all. A window's own redraw with no damage presents nothing
(T53.4); a redraw the platform asked for always presents. **An assistive
technology's action is input** (M100/T100.35): its frame is the window's
own and is timed for `app.perf`, and every other `request_redraw` in the
window crate names the platform request it answers (`just scans`,
`redraw_reasons`). Figures: `docs/results-damage-precision.md` T53.2 and
T53.3.
**DECIDED 2026-11-18 (M92/T92.30 and T92.34, `docs/seams-decision.md`
§1): the frame's order is written once, in the core, and a firmware
does not run it.** `fulgurite::driver::Driver` owns the sequence (tick,
intake, dispatch, the drains, the marks, `update`, the idle skip,
layout, place, paint, the overlay settle) and the state it keeps
between frames, with no allocator; a host lends it storage and adds its
own steps as statically dispatched hooks, every one required.
`Host::pump_with` and `Host::tick` are that driver. **The leaf tier
keeps hand-assembled loops**: on the `size` profile the driver costs a
firmware 4,040 B of `.text` over the same session assembled by hand,
against a bound of 550 B, and its frame is over the stack model
(`docs/results-embedded.md`, "The frame driver, on a firmware", which
`just driver-twins` re-measures).
**DECIDED 2026-11-18 (M92/T92.35, `docs/seams-decision.md` §1): what a
host does between frames is in the core too, as functions on plain
durations.** `fulgurite::pacing` says how long to sleep after a frame,
which wake is a frame and which only a poll, and whether a frame is
presented; it names no clock and no window system. A host adds the
durations to its own clock and folds its own windows. The window
crate's winit loop is one host of it and a headless loop on a fake
clock, built on the driver directly, is the other
(`fixtures/driver-gate/tests/pacing.rs`).

**DECIDED 2026-09-03 — confirmed by the first profile of a live frame**
(`docs/results-frame-cost.md`): layout and paint were 1 µs of a 190 ms frame.
Everything else was rasterisation — an 18-layer shadow and an unoptimised
dev build. The static tree's own cost is invisible; the calibration above
was right. `app.perf` now reports every stage plus input → presented
latency, and `scripts/ui_check.py latency` judges it against 16 ms / 100 ms.
*Amended 2026-09-26 (M48/T48.3):* that was true of counter-window only;
every turnkey window reported 0 for every stage until its redraw kept the
frame `present` returns (R13-F2). A stage nobody measured is now `null`,
and `ui_check.py` fails it as NOT MEASURED rather than passing on zeros.

### What actually kills GUI framework projects

Layout and traversal are the tractable, fun part, and roughly 15% of the work.
The years go to:

- **Text**: shaping, bidi, complex scripts, font fallback, IME composition,
  selection across all of it. *Status (M45):* font fallback **DECIDED** —
  a list of fallback faces, loaded the first time a run needs one
  (`docs/plan-text-correctness.md` §2.4, `docs/results-text.md` T45.3).
  Shaped paint **DECIDED** (M81/T81.4, `docs/plan-shaped-paint.md`,
  `docs/text-render-adoption-decision.md` "Shaped paint"): renderer-side
  shaping, no glyph command. A `FontStack` in `Shaping::Complex` measures,
  reports clusters and paints through `fulgurite-text`'s shaper
  (T81.3), and `Program::shaping` chooses it for a whole program — the
  window (`Session::font_source`'s mode, applied before the first backend
  and after every swap through `Backend::set_font`), its measurer, the
  agent's audit, `FULGURITE_SHOT` and every headless shot.
  A font source **DECIDED** (M92/T92.10, `docs/seams-decision.md` §4):
  `Program::fonts` states which faces, as data; a session is built with no
  stack and is lent the one its renderer draws with
  (`Session::font_source` out, `Session::set_fonts` in), hot or not.
  Placements **DECIDED** (M92/T92.15, `docs/results-text.md`
  "placements are kept"): the renderer keeps a run's placements across
  rasters; layout hands paint a string and a rect, as before, and no
  placed-glyph command exists. The paint seam **DECIDED** (M92/T92.16,
  `docs/seams-decision.md` §5): a renderer places runs and asks glyph
  coverage through the core's `TextPaint`, taken from the fonts object
  its session measures with, and the shell's `session` feature holds the
  session and the backend without fontdue. Until M81 it was **OPEN**:
  `fulgurite-text` shaped for measurement only, and the painter drew
  the unshaped string (§2.1 there; T45.4).
  *M81/T81.5:* selection across bidi runs **DECIDED** for one run: a
  direction change is two insertion points with one byte (the ending
  run's trailing edge, then the next leading edge), an offset is placed
  by the last cluster with its byte, a click takes the nearest leading
  edge (the text's end winning a tie, M81/T81.6), and a selection is
  tinted one rect per visually contiguous span
  (`TextInput`, `TextArea`, `Selectable`; `docs/results-text.md`
  M81/T81.5). Visual caret movement stays **deferred** (Left/Right are
  logical), as does bidi word order in `RichText` and `Markdown`
  (*M100/T100.29*, Q3 (a): **documented** in both widgets' rustdoc and
  `book/src/text.md`, held by `crates/fulgurite-shell/tests/
  rich_word_order.rs`, and routed to D13's direction milestone).
  *M81/T81.6:* M81a is assembled live: the showcase's `shaping` build
  and its `TextInput RTL` entry are driven under both strategies
  (`scripts/widget_drive.sh`'s `+shaping` legs, `docs/results-text.md`
  M81/T81.6). **Deferred:** a right-to-left paragraph is laid out from
  its box's left (x 0), not aligned to its right; and `AppBar`'s title
  cut keeps its `…` at the right whatever the direction, owed to the
  next task that touches `AppBar`.
  *M92/T92.33:* right-to-left **layout** and translation are
  **WITHDRAWN as a claim** (D13 of `docs/plan-goal-fixes-d06e7bec.md`):
  the core's `Direction`, `Catalogue` and `mirror_styles` are parts no
  host calls, mirroring does not reverse a row and does not survive a
  re-cascade, and wiring a direction and a locale through `Program` is
  queued as its own milestone (that plan's §5).
  *M100/T100.28:* who keeps a large text's layout is **DECIDED**
  (T98.30's option C, Q10 (a) of `docs/plan-review-fixes-fc924cb5.md`):
  the text that needs it, while it needs it. A measurer keeps nothing
  past its own bound (`ShapeScratch::KEEP_GLYPHS`), and a caller that
  shapes one long text again and again lends it buffers
  (`TextMeasure::shape_lent`, provided, `alloc`; `fulgurite::cx::LentLayout`).
  A focused `TextArea` does this and gives them back when it loses focus.
  A keystroke on a focused 62 KB area allocates nothing
  (`docs/results-costs-m98c.md` T98.30).
  *M104/T104.8 (#12):* a masked `TextInput` is **DECIDED** as one shown
  string: `set_masked` draws one `BULLET` per grapheme (of the part
  `set_mask_part` answers for the value at each shaping, or the whole
  value), and every reader of the field's text reads the shown string,
  so the paint, the caret stops, a press, copy and cut (`Node::selection`
  refuses a selection touching the masked part), the agent and the
  platform tree carry no secret. A wholly masked field is a
  `PasswordInput` whose value is its bullets. `SearchField` and
  `Combobox` publish what their field shows. `alloc` only. Held by
  `crates/fulgurite-shell/tests/masked_input.rs`; an input-method
  purpose of `Password` is **deferred** (it needs a hook through the
  core, the session and the window).
  *M81/T81.1:* the crate edge is **DECIDED** and turned round
  (`docs/plan-shaped-paint.md`, D1 a and c): the text crate depends on
  the core alone, the shell reaches it behind its default-off `shaping`
  feature (in the ABI stamp's feature list; a default window links no
  shaper symbol), and the glyph identity the two share is the core's
  `GlyphKey`, which the shell's `GlyphId` wraps.
  *M81/T81.7:* subpixel pens' raster source **DECIDED**: thirds derived
  from fontdue's public `rasterize_indexed_subpixel` (K81d holds, worst
  0.156 px against a 0.217 bound, `docs/results-text.md` M81/T81.7), so
  no `ab_glyph`. Found there and owed to T81.8: a shaped glyph's bearing
  fraction is drawn twice, one pixel right when it is 0.5 or more.
  *M81/T81.8:* subpixel pens **DECIDED** and shipped, closing M81b: a
  shaped glyph lands on the nearest third (`GlyphKey::phase` 1–3, derived
  in `FontStack::rasterize`, chosen by `text::pen_of` in both renderers),
  a `Basic` glyph on phase 0, byte for byte as before; the bearing
  fraction is counted once. K81b holds (`docs/results-text.md` M81/T81.8,
  `docs/text-render-adoption-decision.md` "Subpixel pens").
  *M99/T99.14:* one advance rule for Latin under both modes **DECIDED**
  (the owner's Q9, re-ruled 2026-12-09): fontdue's path keeps unrounded
  pens for its carets and places each glyph at the pen rounded to a whole
  pixel plus its floored bearing, still phase 0; its measured box stays
  ceiled. A `Basic` placement's `x` moved (every Basic text golden
  re-recorded), no bitmap did; kerning, which fontdue does not apply, is
  the difference left (`docs/results-text.md` M99/T99.14).
  *M104/T104.14:* a one-line run's measured box is its pen **DECIDED**
  (the owner reversed Q9 (c) for one-line runs, 2026-12-28, GitHub #18);
  a wrapped run's stays ceiled (`docs/results-text.md` M104/T104.14).
- **Platform integration**: multi-window, HiDPI, per-monitor scaling, clipboard,
  drag and drop. *Status (M54/T54.7):* multi-window, platform drag and
  drop and platform dialogs are **types shipped, never assembled** — no
  application reaches them and `run`/`Program` route none of them
  (`docs/plan-capabilities.md` T15.7, T15.10, T15.11;
  `docs/plan-a11y-platform.md` §2.5). HiDPI and clipboard are reached.
  **Other platforms are type-checked, never run: DECIDED, M92/T92.24**
  (2026-11-19). `just cross-check`, in `just ci`, compiles every `cfg`
  arm of the window crate for one Windows target, one Apple desktop
  target, iOS and Android, feature by feature; it links nothing. The
  clipboard and the file pickers are desktop dependencies and no-ops on
  a phone. Linux/X11 and a headless Wayland are the only places a
  window is opened by a gate (`docs/results-consumers.md`,
  "Cross-target type-checks").
  **Android runs on an emulator: DECIDED, M92/T92.50** (2026-11-20). An
  application's `android_main` hands the activity to `Run::run_android`
  (`run` answers `RunError::NoActivity` there), and `just mobile-drive`,
  in `just live`, drives `examples/mobile` on an emulator it boots: a
  tap, typing by key events, the endpoint proved to be the package's
  process. The root is laid out inside the platform's insets
  (`Session::set_insets`, from `content_rect` on Android, M92/T92.53).
  Suspend, resume and low memory reach the session
  (`Session::lifecycle`) and the program (`Program::on_lifecycle`), and
  a platform refusal or a failed software surface is a `RunError` or a
  dropped frame, not a panic (M92/T92.54).
  No composition reaches a field on Android, and an activity
  relaunch hangs the window (R-g-close-55); `docs/mobile-decision.md`
  has what an emulator does not prove.
  **Multi-window: DECIDED, M89/T89.3** (`docs/plan-windows.md`;
  2026-10-06). A program carries a window table (`Program::windows`), a
  handler asks for one of its entries with `Request::OpenWindow`, and
  the window creates it and answers `WindowOpened` inside the drain that
  took the request. One agent port addresses every window by a
  `"window"` member (T89.2); closing a window closes that window, and
  closing the primary ends the process (`docs/plan-windows.md`, "Closing
  a window and quitting are different"). The reopen gate — one port, a
  close that leaves the other answering (`docs/plan-a11y-platform.md`
  §4, amended) — is `just windows-drive` phase 2 on
  `examples/two-windows`; `just a11y-drive` lists a frame per window.
  **Data between windows is `Request::Post`** (M89/T89.4): a handler
  posts a `Descriptor` to a window by key, and the target's
  `App::answered` turns `Answer::Posted { from, desc }` into a message
  in the build loaded when it arrives; the target is asked for a frame,
  so an idle window draws it with no input (`just windows-drive` phase
  3, `docs/results-windows.md` T89.4).
  **`Daemon`: DECIDED, M89/T89.6** (`docs/plan-windows.md`, "A daemon is
  `daemon(boot)`"; 2026-10-06). `daemon(boot)` describes a program with
  no window of its own: its session runs windowless as key 0, pumped
  through `Session::frame(dt, 1, 1)` at its deadline and on its waker —
  no new `Session` method — and drained after every windowless frame, so
  it opens and closes its table's windows by request and ends with
  `Request::Quit`; closing its last window ends nothing, and its key
  hook's `KeyOutcome::Quit` is ignored with one stderr line. The agent
  answers it as window 0 through a 1×1 offscreen screen (`just
  windows-drive` phase 5, `examples/daemon`; K89d's idle leg in `just
  idle-count`, `docs/results-windows.md` T89.6).
  **Hot reload with several windows: DECIDED, M89/T89.7**
  (`docs/plan-windows.md`, "Hot reload boots every window from the build
  that is loaded"; 2026-10-06). `export_program!`'s `fulgurite_boot` takes a
  program index; a swap boots every session — each window's and a
  daemon's windowless one — from the new build before it replaces any
  (`Reloader::swap_all`), adopting each into its own slot; a window opened
  after a swap boots from the build loaded (`Reloader::open`), and one
  opened before it through `OpenProgram::hot(None)`. v1 still never
  unloads (`just hot-window-drive`'s `windows` and `daemon` legs,
  `docs/results-windows.md` T89.7).

None of these get easier because the tree is static. **Strong recommendation:**
compose rather than build. Take an existing shaping and rasterization stack and
make the contribution the node-table architecture, which is the genuinely novel
part.

### Residual costs of this design

- Binary size (monomorphization bloat, reduced but not eliminated by §5)
- Error messages and rust-analyzer degradation at deep generic nesting
- Refactoring friction — moving a widget changes types up the chain
- Authoring ergonomics: nobody hand-writes `Row<(Label, Spacer, Button<Msg>)>`
  at scale. Every project down this road built a DSL layer (Slint invented a
  language and compiler; SwiftUI needed result builders plus compiler
  special-casing). **The real price is that you must build and maintain a DSL,
  then debug through it** — reading generated code, owning your macro's error
  spans.

### Note on the authoring cost given LLM authorship

If code is primarily machine-authored, the calculus shifts but not uniformly:

- **Largely neutralized:** verbosity, refactoring cascade (mechanical
  propagation is reliable), long type errors (a parsing problem).
- **Actively improved:** rich static types make the compiler a verifier in the
  loop. A generation mistake in a stringly-typed dynamic tree surfaces at
  runtime in a specific UI state, possibly untested; the same mistake in the
  static tree is a compile error. The type system's value goes *up* for
  machine-authored code.
- **Relatively worse:** compile time. Iteration speed is the main thing an
  agentic loop buys, and a full UI-crate rebuild per leaf edit throttles exactly
  that. A human absorbs a 90-second build by context-switching; a loop just runs
  90 seconds slower per step, compounding across every iteration.

Net: authoring difficulty largely stops being the reason to avoid this design.
**Compile time is still the reason, and it is now a larger share of what
remains** — which is why §10 Step 1 is the kill criterion.

---

## 12. Open questions for the agent

1. **Dispatch mechanism** (§5) — vtable array vs enum-with-external-escape.
   Requires measurement at realistic `KIND_COUNT` and node counts.
   **CLOSED 2026-09-01.** Neither: recursive descent over `&dyn` children
   (`docs/results-traversal.md`) beats both a vtable array and an indexed
   accessor, and needs no `KIND_LIST` at all.
   Earlier note — **MEASURED 2026-08-31, a third option:** a derive-generated
   `node(i) -> &dyn Node` accessor, where the vtable rides on the
   reference and `KIND_LIST` disappears entirely. Costs +8% traversal at
   100k nodes with a cached index (under 1% of a realistic frame), is
   *faster* than the vtable array below ~100 nodes, halves per-node
   static data (32 B → 16 B *(per-node saving; both figures predate M1's `wid`/`classes`, which add 32 B to `NodeDesc` in either path — see `docs/results-safe-prototype.md` F1.9)*), and removes every `unsafe` in the release
   build. **Prototype retained, not adopted** — `Repeat` and event
   dispatch are not ported, which is where the estimate could move. The
   deciding factor is the long-term formal-verification goal, not
   performance. See `docs/results-safe-prototype.md`,
   `docs/verification-notes.md`.
2. **Reload sequence for enum/`Either` migration** — when the saved value names
   a variant the new code no longer has, or `Either` saved `A` and the new code
   defaults to `B`. Rule: take the saved variant when it still exists, fall back
   to the value the new build constructed when it does not, **and log it** — silent fallback is
   indistinguishable from a bug in the new code.
   **RESOLVED 2026-08-30:** implemented as per-field fallback-with-log for
   *every* keep field (missing/type-changed/unknown-variant alike), not an
   enum special case. Demonstrated live in the Step 4 demo. See
   `docs/step4-hot-reload.md`.
3. **Arena as the one type-level axis** (§8) — confirm a single type parameter
   at the app root is genuinely sufficient, or find the second one early.
4. **Repeater state lifecycle** — what happens to instance state for rows
   scrolled out of the materialized window, and how it interacts with hot reload.
   **DECIDED (partially) 2026-08-30:** window instances are disposable — 
   rebound from data every frame, dropped across reload; only
   count/scroll/extent are kept. Persistent per-row UI state, when it
   arrives, must live in the data model or a keyed side store, never in
   window instances. See `docs/step3-repeaters.md`, `docs/step4-hot-reload.md`.
   **Extended 2026-09-19 (M27/T27.10):** of the three that are kept,
   `scroll` is the only one a *person* sets, and **`layout` may not write
   it.** Layout runs speculatively — the agent's audit measures every
   leaf twice per frame under 1e6 and 2e6 px boxes — so a clamp written
   back from a measurement destroys an offset nothing can recompute. The
   offset is clamped at use (`Repeat::offset`), the viewport comes from
   `place` rather than from whatever limits `layout` was last handed,
   and `Repeat` overrides `Node::probe` so a measurement does not pick a
   window. See `docs/plan-widget-parity.md` §T27.10 and
   `crates/fulgurite/tests/repeat_scroll.rs`.
5. **Fusion granularity heuristics** (§5) — whether `#[fuse]` stays manual or
   the macro can infer candidates from subtree size and instantiation count.
   **RESOLVED 2026-08-30: stays manual.** Per-type (not per-position)
   monomorphization bounds the cost of a wrong choice, and fusion's real
   trade-offs (observability opacity, no per-internal-node state) are
   semantic judgments. Revisit only on evidence from real apps. See
   `docs/results-step6-fuse.md`.
6. **Parallel layout** — independent subtrees are trivially parallelizable given
   the flat table, but this was not explored. Interacts with the two-thread
   pipelining in §2.
   **NOTE 2026-09-01:** with recursive traversal the natural unit is a
   subtree call, which parallelizes as fork/join rather than as index
   ranges. Still unexplored.
7. **Reference target for §10 Step 1** — pick the machine and the rebuild-time
   budget before writing the test app, so the kill criterion is falsifiable.
   **RESOLVED 2026-08-30:** reference machine is the i9-13900KF/32-thread dev
   box (`rustc 1.94.0`); budget is **leaf edit → usable rebuild < 2s**. See
   `docs/results-step1-firewall.md`.
8. **How far the paint vocabulary goes** — the spec never bounded `Cmd`, and
   "as capable as CSS" turns out to be two questions, not one.
   **DECIDED 2026-09-10.** CSS's *box* styling is closed-form and belongs in
   `Cmd`: per-corner radii, borders, inset and offset shadows, radial and
   conic gradients, blend modes, rounded clips, and backdrop effects
   including blur, refraction and specular. CSS's *vector* half — rotation
   and skew, `clip-path`, dashes and joins, SVG — is a Bézier pipeline, is
   not in `Cmd`, and plugs in at the `Renderer` seam if it is ever wanted.
   **SUPERSEDED in part 2026-10-04 (M82/T82.5)**: one out-of-line
   `Cmd::Path`, for the nodes that ask (below).
   The measurement behind the line is `docs/results-vello.md`; the first
   feature built on the near side of it is `docs/plan-glass.md` (M19),
   extended by `docs/plan-liquid.md` (M22) — which adds Fresnel, an inner
   shadow, saturation, **chromatic dispersion**, a **backdrop-adaptive
   tint**, press deformation and a two-blob **morph** to the backdrop
   effect, and ports the whole of it to the GPU, where a full-screen
   filter costs 1.44 ms against the software canvas's 148
   (`docs/results-glass.md` §0h). Costs in `docs/results-glass.md`,
   and it is a **widget** rather than a `Style` field — parameters that
   only a handful of nodes per frame use do not belong in a struct
   resolved for every node, and paint order is something a position in
   the tree expresses and a style property cannot.
   **Layout is not part of this question** and never was: layout produces
   the rects a renderer consumes, so grid, wrap and min/max constraints are
   work in `ops.rs` that no renderer choice affects.

   **The first of those box features to land is the border, M27/T27.1,
   2026-09-18** — `Cmd::StrokedRect`, an *inset* stroked rounded rect,
   with `border_width`/`border_color` on `Style` and a role variant that
   follows the palette. Inset rather than outset is the load-bearing
   choice: a bordered and an unbordered control in the same row line up,
   where the focus ring's deliberately-outset underlay would widen
   one (since M57/A6 the ring is itself a `StrokedRect`, outside the
   node, drawn by the host). `Painter::stroked_rect` is a **required** method, not a provided
   one, so every wrapper is a compile error until it forwards — the
   `Deferring` lesson, and an injection in
   `crates/fulgurite/tests/border.rs` reproduces that bug exactly by
   making it provided. It cost 16 B per node and +676 B of `.text`
   (`docs/results-embedded.md`). **The toggles stroke it in their own
   shape — M104/T104.4 (#3):** `CheckBox`, `Radio` and `Switch` declare
   `BORDER` and stroke the ring with the radius their body is filled with
   (a radio and a switch at half their height), over the body and under
   the mark, not through `ops::border`, whose style radius would ring a
   round radio with a square; `crates/fulgurite/tests/toggle_border.rs`.

   **Radial and rounded gradients are built (M82/T82.2, 2026-10-04)**,
   on this line's near side as the decision put them: `Cmd::Gradient`
   carries a `GradKind`, a geometry relative to its rect and a corner,
   inside the same 60 B `Cmd` (`Stops`' offsets became bytes in T82.1 to
   pay for it), on the software canvas, the GPU and SVG. Conic gradients
   and ellipses are not built. Numbers in
   `docs/results-paint-vocabulary.md` T82.2.

   **A gradient in `Style` is a table index resolved before paint —
   DECIDED 2026-10-04 (M82/T82.3).** `Style.background_fill: u8` names
   entry `n - 1` of the program's fill table (`Program::fills`, a
   `&'static [Fill]` whose stops may name palette roles); the host
   resolves the table against its palette (`Host::set_fills`,
   `Host::set_palette`, each marking the tree when the resolved table
   moves) into the display list it paints, and `ops::fill` — called at
   every `ops::border` site, before the flat background — paints the
   entry as an ordinary `Painter::gradient`. So retention, the journal and
   the window see content, never the index; `Painter::fills` is a
   required getter (owner decision D6). The index costs one byte in each
   of `Style` and `NodeState`: `Style` 80 → 84 B, `NodeState` 84/84, 168
   B a node (`docs/results-embedded.md`, `docs/plan-paint-vocabulary.md`).
   A fill paints under the background, so hover and press shading (which
   act on the background) do not show on a fill alone; that is recorded,
   not fixed.

   **An offset, coloured shadow is two `Style` fields — DECIDED
   2026-11-25 (M63/T63.6).** `Style.shadow_color` and
   `Style.shadow_offset` (`style::ShadowOffset`: whole px, ±127 an axis,
   or the **drop**, 0.35 × the spread downward, which is the default and
   what every shadow did before), copied to `NodeState` for paint and
   handed to `Painter::shadow`, which now takes both and is required; the
   display list's hard-coded 30% black is `display::SHADOW_COLOR`, the
   default. `Cmd::Shadow` did not change then: it always carried a colour
   and the dropped rect. **It carries its offset from the caster since
   M102/T102.9**, because a renderer skipped every pixel deep inside the
   dropped rect as the caster's, and the band below the card was neither:
   a two-pixel page-coloured seam under every card. The skip is now deep
   inside *both* boxes, on every rasteriser (`raster::shadow_alpha`,
   `shader.wgsl`; `wire::VERSION` 9;
   `crates/fulgurite-shell/tests/shadow_seam.rs`). A `None` offset reaches the list, which drops from the
   spread it was handed, so a scaled tree drops as it did to the bit.
   `display::shadow_ink` takes the offset, so paint and retention's damage
   still agree, and retention signs the colour and offset. `.lss` spells it
   CSS's `box-shadow: <x> <y> <blur> [<colour>]`, three setters; CSS's
   spread term is refused by name, because the renderer's `spread` is the
   blur. Honoured behind `rich-style`, as size limits are: the firmware
   stores the look and paints the drop. `Style` 100 → 104 B, `NodeState`
   88 → 96 B (`docs/results-embedded.md`, `docs/plan-style-capabilities.md`
   T63.6, `crates/fulgurite-shell/tests/shadow_damage.rs`).
   **DECIDED (M100/T100.32, Q5 (a)): `box-shadow` is one property,
   replaced whole** — every form writes the blur, the offset and the
   colour, the drop and `display::SHADOW_COLOR` for what it omits, so a
   later short form keeps nothing of an earlier full one; in Rust,
   `Patch::box_shadow`, while `Patch::shadow` stays one field
   (`crates/fulgurite-shell/tests/lss_box_shadow.rs`).

   **Text alignment is per line, applied where the run is placed —
   DECIDED 2026-11-26 (M63/T63.3).** `text-align: start | center | end`
   is `style::TextAlign`, stored beside the overflow in `Style::text_flow`
   (`style::TextFlow`), copied to `NodeState` for paint, and handed by
   `Label` to `Painter::text_spaced`, which gained the
   parameter and is still required (since M64/T64.12 the byte is a
   `style::TextLook`, and the required body is `Painter::text_run`);
   `Cmd::Text` carries the byte
   (`wire::VERSION` 6) and `text::TextPaint::place` takes it, so the placer
   that breaks the lines moves each one by the room its **ink** leaves
   (`text::LineAligner`, whole pixels). Alignment is therefore not a layout
   input: the measured box does not depend on it and the text memo's key
   does not hold it, while the software canvas's kept runs, retention and
   the journal's hash do. `Label` reads it, and `Button` since M104/T104.3
   (#1: its type's default is `center`, where it always painted, and
   `start`/`end` place the run in the content box, so an unstyled button
   is unchanged); an editable or selectable
   text, whose caret and selection are placed from the line's start, is a
   `W1010` finding. A cut (`Clip`/`Ellipsis`) line is not aligned.
   `i18n::mirror_styles` swaps `start` and `end`. **Without `rich-style`
   no alignment is stored** (`ops::HONOURS_TEXT_ALIGN`; K63.1's fallback):
   `TextFlow` is the overflow alone and `Style` stays 104 B on the target,
   108 B on a host, because every layout of the byte that the firmware
   could see cost it its K63.2 margin. `docs/plan-style-capabilities.md`
   T63.3, `crates/fulgurite-shell/tests/text_align.rs`.

   **Opacity multiplies a subtree's colours, pushed by the parent —
   DECIDED 2026-11-26 (M63/T63.4).** `Style.opacity` (`style::Opacity`,
   stored as a fade, 255 minus the alpha) is stamped into
   `NodeState::paint_mix`'s bits 16–23 (the field was `pointer_mix`) and
   applied where the node is painted, by its parent: every child paint site
   — the derive's struct and enum bodies, the hand-written containers, the
   arena owners and the pass's root — calls `ops::paint_child`, whose cold
   arm wraps the painter in a `display::Faded`. The wrapper multiplies every
   colour's alpha (a gradient's stops, an image's tint, a path's fill and
   stroke) and forwards the rest, so nesting multiplies; it sits above
   `Deferring`, `Scaled` and `Recording`, so retention signs the faded
   colour. Not a layer: overlapping children double-blend (§2.1's known
   difference, pinned). Glass and a shader's own output pass unfaded; hit
   testing and the focus ring ignore it. `Painter::defer` takes the fade and
   `overlay::Deferred` carries it, so a popup in a faded subtree fades in
   the overlay phase; the agent's journal paints a leaf through the helper
   and folds a container's fade into its signature. **Applied only under
   the opt-in `opacity` feature** (`ops::HONOURS_OPACITY`; K63.2 fired with
   it on by default, the owner's fallback of 2026-11-26): a host stores the
   value under `rich-style` and paints it opaque, the sheet lint reports the
   rule, and the firmware stores none. No struct grew.
   `docs/plan-style-capabilities.md` T63.4, `crates/fulgurite/tests/opacity.rs`.

   **The vector half is SUPERSEDED in part — `Cmd::Path`, M82/T82.5,
   2026-10-04.** The measured reason behind "not in `Cmd`" was that box
   styling must not become paths (`docs/results-vello.md`: 2.3–2.9× on one
   thread because "neither becomes a path"), and it stands: no box command
   changed. What is new is a different claim: one out-of-line command for
   the nodes that ask for a path. `Painter::path(els, xf, paint)` is
   required (owner decision D3 accepts it as firmware growth); its
   elements (`PathEl`: move, line, quadratic, cubic, close) live in the
   display list's own store as a text run's bytes do, already through the
   path's `Affine`, which is a **per-path argument, not a transform
   stack** — so no other command needs a rule for a rotated context and
   hit testing stays axis-aligned. Filled non-zero and stroked with round
   joins and caps by signed-area accumulation on the software canvas
   (`rasterize_path`); since M82/T82.6 the GPU draws the same coverage as
   R8 masks in its glyph atlas (`MaskKey`), with no stencil attachment.
   `clip-path`, dashes, miter joins, even-odd, skew of other commands and
   SVG import stay out. **Reopen** a transform stack when a second command
   kind needs one. Numbers in `docs/results-paint-vocabulary.md` T82.5.

   **Vectorial text is DECIDED — `VectorText`, M82/T82.7–T82.8,
   2026-10-06** (`docs/plan-paint-vocabulary.md`, "Vector text is outlines
   from the measurer"). Text under a rotation is not a glyph command and
   not a transform of `Cmd::Text`: the measurer answers a run's outlines
   (`TextMeasure::outline`, provided, `false` by default; `FontMetrics`
   answers under the shell's default-off `vector-text`, from ttf-parser at
   the pens it measures with), and the `VectorText` widget paints them as
   one `Cmd::Path` whose `Affine` is its rotation, sized to the turned run
   so its ink stays inside its box. A measurer with no outlines gets the
   string drawn level. Numbers in `docs/results-paint-vocabulary.md`
   T82.7 and T82.8.

   **Image decoding is DECIDED — the shell's default-off `image`,
   M84/T84.1, 2026-10-06** (`docs/plan-images-in-motion.md`). The core
   still never decodes: `fulgurite_shell::image::decode_png` and
   `decode_gif` (pure Rust, `png` and `gif`) answer full-size RGBA8
   frames, a GIF's composited at decode time with its disposals applied,
   and `ImageStore` — unconditional, since it needs no decoder — holds
   them by id as an `ImageSource`. The feature gates crates, not linked
   bytes (an uncalled decoder links nothing either way), so its gate is
   the default window's crate count against the parent commit's
   (`scripts/check_default_crates.sh`), and it is not in the ABI stamp.
   JPEG and WebP are not decoded. Numbers in `docs/results-images.md`
   T84.1. **The decode limit is the caller's since M92/T92.71**: both
   decoders take the bytes a decode may hold, and it bounds the pixels
   the decode allocates at their peak, not only the frames it answers
   (`docs/results-images.md`, M92/T92.71). Decoding a GIF on demand
   instead of whole was measured and not built: K92.71's playback row
   fired.

   **An image's version is in the command — DECIDED, M84/T84.2,
   2026-10-06** (`docs/plan-images-in-motion.md`). `Cmd::Image` carries
   `frame: u32` (a sequence's index, a stream's counter, 0 for a still)
   and `ImageSource::image` takes it, because damage is decided from the
   command stream: `Recording::image` and `Cmd::hash_into` fold the frame,
   so writing `Image::frame` repaints exactly that image's rect, where a
   source that changed pixels behind an unchanged command was never asked
   again. `ImageStore` answers `frames[(frame - base) % len]`, where
   `base` is the frame its `insert` or `replace` answered: **both answer
   the frame to paint at** (M97/T97.19, R-k-critic-1, Q14 (a)), past every
   frame the id was answered at or asked for, so a re-inserted id is
   repainted and not served from a stale `(id, frame)`. The GPU atlas keys
   an id's slot on its frame and rewrites a same-size frame **in place**,
   inserting again only on a size change; a second frame of one id in one
   draw takes a side slot. `wire::VERSION` is 5. Numbers, including the
   100-change loop's zero resets (K84d), in `docs/results-images.md`
   T84.2.

   **Animated images are DECIDED — app-driven, M84/T84.3, 2026-10-06**
   (`docs/plan-images-in-motion.md`). There is no `Node::tick` and no
   second image widget: the clock is `Playback` (core `anim`, behind
   `alloc`), which holds the delays, the frame and `playing`, and answers
   a new frame only when it changes; the application's `App::tick` writes
   it into an `Image`'s `frame`, so pixel damage is the image's rect. The
   window wakes at the next change through `App::wake_in_ms`
   (`#[app(wake = f)]`), folded into `Host::next_deadline_ms` and asked
   guarded by the session, so a playing ten-frame-a-second GIF presents
   ten frames a second and a paused one presents none. The whole-tree mark
   a reporting tick costs is accepted and priced (K84c, not fired).
   Numbers in `docs/results-images.md` T84.3.

   **The application's images reach the renderer through the frame —
   DECIDED, M84/T84.6, 2026-10-06** (`docs/plan-images-in-motion.md`).
   The application owns a mutable store (`App::images`, provided as
   `None`; `#[app(images = f)]`), and the renderer borrows it on every
   present through `FrameSource::images`, which is required: `Host`
   answers it, `Local` the same (asked inside its frame's guarded entry
   first, so a panic raises M36's screen, and `None` while that screen is
   up), the reload crate's `Hot` forwards, and the error bar's frame
   forwards to the session under it. Every renderer resolves a command
   through the frame's store and then the window's (`ImageChain`), so the
   application's answer wins. No lock and no `Arc`: `apply`/`tick` write
   with `&mut` and the present reads with `&`, on one thread. Across a hot
   swap the loader never holds the store, so a new build's assets arrive;
   on the GPU the atlas is keyed on which store answered and the window
   calls `Backend::invalidate_images` on a swap and an M36 retry. Where
   each setting is read:

   | setting | side | read |
   |---|---|---|
   | `Program::images` | window | once, into `Config`, moved into each backend (M47/T47.7) |
   | `App::images` | session | every present, through `FrameSource::images` |
   | `App::wake_in_ms` | session | every frame, through `Session::next_deadline_ms`, guarded |
   | `ImageSource::image(id, frame)` | either | per command at render |

   Numbers in `docs/results-images.md` T84.6.

   **Video is DECIDED — a controlled widget and a feed, not a codec,
   M84/T84.8, 2026-10-06** (`docs/plan-images-in-motion.md`). `Video<S>`
   (`fulgurite-widgets`, `std`) shows an id at a frame with a
   play/pause button, a seek track and the time; `playing`,
   `position_ms`, `duration_ms` and `frame` are the application's, and
   the play button's `on_click` and `on_seek` report intent (the
   video's own `on_toggle` until M92/T92.99, which wired the button as a
   button). The widget computes a seek's
   fraction against the track it laid out and hands it over through
   `Node::take_action` — the pass's route for a value a consumed gesture
   produced, behind `std`, so the firmware links none of it — and the
   handler reads it with `seek_fraction`. The producer is a `VideoFeed`
   (shell), opened from a subscription key alone (`VideoKey`: source,
   seek counter, start) and run by `video_job`, which paces frames to
   their `pts_ms`; `apply` copies each into the application's
   `ImageStore` (`replace`), whose answer is the frame painted. A pause
   un-declares the feed and a seek re-declares it, so M84/T84.7's stop
   keeps every frame from before a seek out. `GifFeed`, behind `image`, is
   the feed that ships. A derived application declares the work with
   `#[app(msg, apply, subscriptions, jobs)]`. Numbers, including K84e, in
   `docs/results-images.md` T84.8. **The GStreamer decoder crate is
   DEFERRED, M84/T84.10, 2026-10-06**: K84b fired on its third condition
   (no GStreamer development libraries on the reference machine), while
   its crate count and its no-`unsafe` condition held; the numbers and
   the reopen condition are `docs/results-images.md` T84.9–T84.10.
9. **Appearance per kind** — should appearance leave the per-node `Style`
   for a look on each widget, a function of a palette that is data?
   **OPEN 2026-09-15**, planned as M25 in `docs/plan-appearance.md`. It is
   question 8's principle generalised — parameters few nodes use do not
   belong in a struct resolved for every node — from glass to every
   widget's colours, with layout staying cascaded. Two sub-questions are
   settled by that plan's T25.4 rather than here: where box fills live
   (per node, a wrapper widget, or a type-level look; its §2.3), and how an
   application sets one look for every instance of a kind (its §2.4). The
   plan's pilot is a stop point, with a much smaller change as the
   fallback, so this may close as "no".
   **Sub-questions DECIDED 2026-09-15 (M25/T25.4):** box fills stay per
   node — seven example rules fill derived containers and about twenty
   kinds read the fields, so only `color` and the two dims would leave,
   16 B a node rather than 40; and kind-wide colour comes from the
   application's palette, because every kind-wide colour rule in the
   examples is a palette role. Counts in `docs/results-appearance.md`.
   The question itself stays OPEN until the pilot.
   **DECIDED 2026-09-15: no.** The `Toggle` pilot tripped two of the
   thresholds written before it was built — RAM, and 1 000 toggles 27%
   slower — and bought only one thing a smaller change could not: a
   pressed look that changes hue. Appearance stays in `Style`; the colours
   one widget needs become fields on that widget, and a stylesheet can name
   a palette role (`docs/plan-appearance.md` T25.5, T25.10, T25.11).
   **T25.12 measured it again with the look cached, and the "no" stands**
   (2026-09-16). The pilot resolved its look on every layout, where the
   cascade it lost to resolves once. Cached the same way, the look still
   cost about four times the frame threshold, and probes put that cost in
   the cache check and the look-shaped paint, not in the widget's size
   (`docs/results-appearance.md` T25.12).
   **Amended 2026-09-25 (M57/A8):** a widget's *own* colours are palette
   roles now, declared on its `Seed` and resolved by the cascade before any
   rule. Before this, the palette reached a widget only through a sheet
   rule, so every kind's defaults were light-only
   (`docs/widget-audit.md` X6). Appearance still lives in `Style`; the
   roles only decide what goes into it. **Amended 2026-12-02 (M94/T94.5,
   R-h-style-2):** an arena's style row is seeded under LIGHT, so the
   pump's arena cascade runs for an empty sheet too whenever the palette
   is not LIGHT; it ran only for a non-empty sheet, and an arena that
   first appeared after `set_palette` kept light roles.

10. **A length that takes its content up to a share** — iced's roadmap
   lists a `Flexible` length beside `FillPortion`; textbook flexbox gets
   it with a freeze-and-redistribute loop, which §2 of
   `docs/layout-and-storage-decisions.md` exists to avoid.
   **DECIDED 2026-10-06 (M85/T85.1): `Length::Flexible(k)`, single-round.**
   A derived row or column lays each `Flexible` child out once under its
   share as a maximum, and what it leaves goes only to the fills, never
   to another `Flexible` — so no child is laid out twice and two
   `Flexible`s do not share each other's leftover, a limit a gate pins
   (`docs/layout-and-storage-decisions.md` §2; numbers in
   `docs/results-layout-input.md` T85.1). `.lss` spells it `flexible` and
   `flexible(n)`. **Reopen** for an application that needs the second
   round, with its layout cost measured first (K85a).

11. **A child at an offset** — iced's `pin` places one child at a
   position inside its box. The question was whether that is
   out-of-flow positioning, which `docs/plan-capabilities.md` rejects.
   **DECIDED 2026-10-06 (M85/T85.2): `Pin<W>`, in flow.** The pin takes
   its place like any container (`FILL` by default); its child is laid
   out loose inside the pin's box less the offset and placed at the
   pin's position plus `(x, y)`. The pin clips the child to its own rect
   in `paint` and in `hit` alike and answers `clips_children()`, so what
   is drawn and what is pressable agree. Over another widget is a
   `stack` holding a `Pin` (`crates/fulgurite-widgets/tests/pin.rs`;
   numbers in `docs/results-layout-input.md` T85.2).

12. **How does a node learn it scrolled into view?** iced's `sensor`
   reports a widget appearing; the first draft had `place()` deliver to
   itself, but `place` has no clip, no context and no application, and a
   per-node `Node::tick` would charge every node of every tree.
   **DECIDED 2026-10-06 (M85/T85.3): a host pass over flagged nodes.**
   `NodeDesc::WATCHES_VIEW` marks a node; `Host` lists them once at
   construction and, after `place` (a whole-tree walk under every
   strategy), decides each against the window and every
   `clips_children()` ancestor (`pass::in_view`). A change is delivered on
   the next pump as `Event::Visibility`, then to the node's handler asked
   with `NodeSel::visibility` — the sentinel path `NodeSel::dismissed`
   uses, so no click can reach it — and `next_deadline_ms` answers
   `Some(0.0)` while one waits. A handler that ran is marked as a click
   is; `adopt` forgets last frame's visibility. `Event` stays 16 B; a
   tree with no flagged node pays one empty-slice check per frame
   (`crates/fulgurite-shell/tests/pop_visibility.rs`; numbers in
   `docs/results-layout-input.md` T85.3). Arena rows are not table nodes
   and are not watched (§6, Repeaters).
   **DECIDED 2026-10-06 (M85/T85.4): the widget is `Pop<S, W>`** —
   one child whose own entry carries the flag, a `visible()` it records
   from the event, and an `on_view` handler answered only for the
   sentinel. A `Pop` in a repeater, a list or an island is refused at
   construction (§6, Repeaters). `just widget-drive Pop` is the live gate:
   PageDown brings a placeholder below a short view's fold into view and
   the application says loaded; the load's own frame stays inside the
   placeholder's box, gated headlessly because the window's journal folds
   it into the scroll's frame (`docs/results-layout-input.md` T85.4).

13. **Does input need a capture phase?** iced's roadmap lists smarter
   event propagation; a capture phase lets a parent see a pointer event
   before the child it is aimed at, typically to steal a drag after a
   threshold. Building it means a required `Node::on_capture` on every
   hand-written `Node` impl.
   **DECIDED 2026-10-06 (M85/T85.5, K85e): decided against, on a survey.**
   One real case was found where two were required: `PullToRefresh`
   forgoes a drag that starts on a control (`EventCtx::target_is_control`),
   because a parent cannot watch a gesture it has not taken. `ScrollView`
   has no content drag to steal, and the `target == node` guards in
   `Veil`, `SplitPane`, `Collapsible`, `PaneGrid` and the pickers are the
   bubble phase used correctly, which a capture phase would not remove.
   **Reopen** when a shipped widget or a `docs/widget-audit.md` row is a
   second real case by T85.5's definition; its build is then its own
   plan (`docs/results-layout-input.md`, "T85.5 — the capture-phase
   survey").

14. **Should derived containers and `ScrollView` cull what is off the
   surface?** `List` already does (T16.12). Culling changes how many
   commands a container paints from frame to frame, and retention then
   charges a shifted count to what follows it (`docs/plan-layout-input.md`,
   X1).
   **DECIDED 2026-10-06 (M85/T85.7, K85c): decided against.** The fix —
   each clip scope keyed by its per-depth ordinals and `Incremental`
   re-synchronising at every scope end — was built and closed the gap,
   but it costs about 2 ns per clip scope on every frame and every
   strategy, and `--bin retain`'s clip-bearing rows left their spreads
   (`Incremental` +11.6%), which K85c forbids. So T85.8 is not built:
   renderers and `List` cull, derived containers and `ScrollView` do not
   (`docs/results-layout-input.md` T85.7; the gap `List` leaves is pinned
   by `crates/fulgurite-shell/tests/cull_damage.rs`). **Reopen** with a
   scope mechanism that costs nothing on a frame whose length held.
