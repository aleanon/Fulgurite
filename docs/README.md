# The documents, and which of them to trust

*Index, 2026-09-02; regenerated 2026-10-15 (M91/T91.56, R-docs-5), when
it listed 57 of 130 documents and called four finished milestones open.
`scripts/check_docs_index.sh` (in `just static`) now refuses a
`docs/*.md` this index does not link. Twenty-four files use six different
conventions for "this is out of date" — token markers, bold DONE lines,
strikethrough, italic parentheticals, header blockquotes, and prose
headings. You cannot grep for what to distrust, which is what this table
is for.*

**Where the work queue is.** `AGENT.md`'s work queue, which says which
plan is current and what each milestone measured. A plan's state below
is copied from it; when the two disagree, `AGENT.md` is right.

**Class** — `live` a decision still in force · `open` a question not yet
answered · `queue` a work plan · `historical` a step that shipped and was
superseded, kept for its reasoning · `stale` claims something the code no
longer does.

**Reproducible** — whether the numbers in it can be re-run from this
tree today.

| file | answers | class | reproducible |
|---|---|---|---|
| [`00-handoff-static-tree.md`](00-handoff-static-tree.md) | why the whole design is shaped this way | **live** (the spec) | n/a |
| [`plan-architecture-v2.md`](plan-architecture-v2.md) | M0–M12, the architecture as built | **done**, kept for its reasoning; the queue is `AGENT.md` | n/a |
| [`plan-review-fixes.md`](plan-review-fixes.md) | the F0–F7 fix pass from the 2026-09-02 review | **done**, kept for its reasoning | n/a |
| [`text-and-scrolling-decisions.md`](text-and-scrolling-decisions.md) | how scrolling and text input will work | **live**, all 23 answered (2026-09-04) | n/a |
| [`layout-and-storage-decisions.md`](layout-and-storage-decisions.md) | the `Length` model, text storage, the style array | **live** (most-cited from code) | n/a |
| [`events-decision.md`](events-decision.md) | why handlers are `fn` pointers, not `Msg` | **live** | n/a |
| [`bindings-decision.md`](bindings-decision.md) | why `#[bind]` compares output, and what it costs | **live** | yes — `benches --bin bindings` |
| [`either-reopened.md`](either-reopened.md) | whether `Either` should use a merged table | **decided** 2026-09-04: Option A, built as T8.0 | n/a |
| [`plan-lumen-parity.md`](plan-lumen-parity.md) | how far this is from Lumen | **superseded 2026-09-04** as a plan; kept as a map. Its counts are dated 2026-09-01 and stale by 2.5× | n/a |
| [`plan-embedded.md`](plan-embedded.md) | M13 — no_std, and proving "zero allocation". Reviewed and corrected 2026-09-04; its errors are marked inline | **done** 2026-09-05, T13.0–T13.9 | yes — `just firmware-size`, `just thumb` |
| [`plan-desktop.md`](plan-desktop.md) | M14 — the desktop gaps M13 made visible: windowing crate, modifiers, clipboard, selection, cursors, IME | **done** 2026-09-05, T14.0–T14.8 | vocabulary size gated at 16 B |
| [`plan-widgets.md`](plan-widgets.md) | M11 — the widget vocabulary, with each item's real blocker | **done**: T11.1–T11.4 2026-09-04, T11.6 2026-09-10, T11.5's dropdown 2026-09-14; its tooltip and modal shipped in M27 (T27.4, T27.7) | n/a |
| [`plan-harness.md`](plan-harness.md) | M12 — locators, goldens, session replay | **done** 2026-09-20, T12.1–T12.4 | [results-harness.md](results-harness.md) |
| [`plan-agent-parity.md`](plan-agent-parity.md) | the agent surface, P0–P7 | **done**, P0–P7 | n/a |
| [`plan-events.md`](plan-events.md) | the event system, E0–E5 | **done**, E0–E4; E5 is a "later, explicitly" list | n/a |
| [`verification-notes.md`](verification-notes.md) | what could be formally verified, and the `unsafe` audit | **live** | n/a |
| [`results-embedded.md`](results-embedded.md) | the embedded footprint, and the 26.5 KB `f32::clamp` finding | **live** — measured 2026-09-05, thresholds recorded first | yes — `just firmware-size` |
| [`plan-capabilities.md`](plan-capabilities.md) | M15 — the thirteen capabilities all six others have, and the gating policy for each | **done** 2026-09-07, T15.0–T15.12 (T15.12 deferred and un-deferred the same day; built 2026-09-07) | sizes and crate counts asserted per task |
| [`plan-invalidation.md`](plan-invalidation.md) | M16 — the work queue from the 2026-09-08 performance review: relayout boundaries, culling, and the benchmark defects that would have judged them | **done** 2026-09-08, T16.0–T16.14 (three landed as decisions not to build) | n/a |
| [`damage-amplification-decision.md`](damage-amplification-decision.md) | should a container's width change re-damage what did not move? (no — but the fix is deferred, with its condition) | **live**, decided 2026-09-08 | measurement quoted from the frame arm |
| [`mobile-decision.md`](mobile-decision.md) | what "mobile" means for this project today (nothing), and what it would take | **live**, deferred 2026-09-08 on a stated condition | n/a |
| [`plan-book.md`](plan-book.md) | M20 — the book's twenty-nine chapters, what each teaches, which example it includes from, and the three it cuts | **done** 2026-09-10, T20.0–T20.13 | five gates in `just static` + `just book` |
| [`plan-application.md`](plan-application.md) | M31 — `Application::build`/`style`: one construction path, and the stylesheet a hot reload used to keep | **done** 2026-09-23, T31.0–T31.3 (T31.1 scoped down and T31.3 rewritten by building them) | n/a |
| [`plan-damage-precision.md`](plan-damage-precision.md) | M29 — what one changed value should cost: the fixture big enough to measure it, and whether a narrower mark is worth building. §6 is the review that overturned its premise, its mechanism and one of its gates | **done** 2026-09-24, T29.0–T29.6 | n/a |
| [`results-damage-precision.md`](results-damage-precision.md) | M29's thresholds, the **seven** ways its fixture could not say what it said, the probe, and what a narrowed binding (T29.3) and a split application's click (T29.6) bought | **live**, measured 2026-09-21 to 2026-09-27 | yes — `just grid` |
| [`plan-tasks.md`](plan-tasks.md) | M28 — deferred work: iced's `Task` and `Subscription` shapes, with chains as data because in-flight code references are forbidden | **done** 2026-09-20, all thirteen tasks | [results-tasks.md](results-tasks.md) |
| [`results-tasks.md`](results-tasks.md) | M28's thresholds, written before anything is built | **live** | yes — the arms are named in its threshold table |
| [`plan-frame-and-types.md`](plan-frame-and-types.md) | M26 — the defects the 2026-09-16 review found under the frame path, the optimizations it confirmed, and what the type system should catch instead of a runtime lint | **done** 2026-09-19, all four phases (Phase D promoted four findings without building them) | n/a |
| [`results-frame-and-types.md`](results-frame-and-types.md) | M26's baselines and thresholds, and what each Phase D probe decided | **live** | yes — the arms are named in its threshold table |
| [`plan-appearance.md`](plan-appearance.md) | M25 — should appearance move from the per-node `Style` onto each widget, iced-style? (**no**: the `Toggle` pilot tripped its own thresholds; colour fields on widgets and palette roles in stylesheets instead) | **Done** 2026-09-15: T25.0–T25.5, stopped at the pilot; T25.10–T25.11 shipped as the fallback; T25.6–T25.9 not built; T25.12 measured the pilot with its look cached — the stop stands — §5 records the review | yes — `docs/results-appearance.md` |
| [`results-appearance.md`](results-appearance.md) | what a per-widget look costs: bytes, flash, frame, cascade; what each kind reads; the pilot's verdict | **live**, measured 2026-09-15 | yes — `benches --bin appearance`, `benches --bin cascade`, `just firmware-size` |
| [`results-monomorphization.md`](results-monomorphization.md) | does a widget type at two tree positions produce two copies of its code? (no — per type, deduplicated; and what code size actually scales with) | **live**, measured 2026-09-11 | yes — procedure in the doc; the binary census is two commands |
| [`book-decision.md`](book-decision.md) | why the mdBook is in this repo and not its own, and what mdBook does silently when an include breaks | **live**, decided 2026-09-10 | yes — seven injections, `just static` + `just book` |
| [`competitive-feature-gaps.md`](competitive-feature-gaps.md) | what Qt, GTK, iced, Xilem, Slint and Lumen have that this does not, per framework | **live**, surveyed 2026-09-06 | n/a |
| [`results-competitive.md`](results-competitive.md) | frame time, RSS and size against the same six, and Slint's frame — and the two defects it found | **live**; §8 is the current measurement and names its commit and date; first measured 2026-09-05 | yes — `just compare`; the non-Lumen arms build from this repository |
| [`results-raster-scaling.md`](results-raster-scaling.md) | does the software rasteriser scale to a real display? (not at 4K) | **live**, measured 2026-09-07 | yes — `benches-competitive -p raster-scaling` |
| [`results-simd.md`](results-simd.md) | SIMD in the shadow's distance field: 1.12x, against 1.26x for the free row rewrite that enabled it | **live**, measured 2026-09-09 | yes — `just profile` / `just profile-simd` |
| [`results-wide-stores.md`](results-wide-stores.md) | writing pixels four at a time: 5.6x on `clear`, 1.58x on a whole frame, no `unsafe` | **live**, measured 2026-09-09 | yes — `benches --bin stores`, `just profile` |
| [`results-threading.md`](results-threading.md) | would a second thread help, and which one? (band-split raster yes, pipelining no) | **live**, measured 2026-09-08 | yes — `raster-scaling --bin bands` |
| [`results-gpu.md`](results-gpu.md) | what the wgpu backend buys (20× at 4K), what it costs, and how closely it matches the software canvas | **live**, measured 2026-09-07 | yes — `benches-competitive -p raster-scaling`, `cargo test -p fulgurite-wgpu` |
| [`results-retention.md`](results-retention.md) | streaming retention vs a copied display list (M13/T13.8) | **live** | yes — `benches --bin retain` |
| [`results-cascade-cost.md`](results-cascade-cost.md) | what a stylesheet swap costs, and why M8c inverted | **live** | yes — `benches --bin cascade` |
| [`results-frame-cost.md`](results-frame-cost.md) | frame cost and input latency, before/after M8b | **live** | yes — `just profile`, `just live-gate` |
| [`text-render-adoption-decision.md`](text-render-adoption-decision.md) | why Lumen's text/render crates were measured and declined | **live** | n/a |
| [`results-allocation.md`](results-allocation.md) | does a steady-state frame allocate? (no) | **live** | yes — `shell/tests/alloc_gate.rs` |
| [`results-const-eval.md`](results-const-eval.md) | what the const table check costs to compile | **live** | yes — `just const-budget` |
| [`results-agent-cost.md`](results-agent-cost.md) | what observing a frame costs | **live** | yes — `benches --bin agent` |
| [`results-traversal.md`](results-traversal.md) | recursion vs a flat table walk | **live** conclusion | **no — harness deleted** |
| [`results-safe-prototype.md`](results-safe-prototype.md) | is the `unsafe` needed? (no) | **live** conclusion | **no — harness deleted** |
| [`results-step1-firewall.md`](results-step1-firewall.md) | does the compile-time firewall hold? | **live** | yes — `just firewall` |
| [`results-step2-crossover.md`](results-step2-crossover.md) | static vs `Box<dyn Widget>` | **historical**, header inverts its own conclusion | superseded; re-measured in the header |
| [`results-step6-fuse.md`](results-step6-fuse.md) | what `#[fuse]` buys | **historical** | superseded — see its header |
| [`step2-design-notes.md`](step2-design-notes.md) | the node table's design | **historical**, SUPERSEDED per section | n/a |
| [`step3-repeaters.md`](step3-repeaters.md) | virtualized lists | **live** substance, drifted mechanism | n/a |
| [`step4-hot-reload.md`](step4-hot-reload.md) | the swap sequence and what survives | **live** | n/a |
| [`step5-observability.md`](step5-observability.md) | the AccessKit tree and provenance | **live** doctrine | n/a |

## Plans since M19, in milestone order

The table above was written on 2026-09-02 and kept its columns. These
were added on 2026-10-15 to make the index whole; each plan's state is
`AGENT.md`'s.

| file | answers | state |
|---|---|---|
| [`plan-glass.md`](plan-glass.md) | `Glass<W>`: a backdrop filter as a widget | **done** 2026-09-10, T19.0–T19.6 (two decided against on measurement) |
| [`plan-liquid.md`](plan-liquid.md) | the complete liquid material | **done** 2026-09-12, T22.0–T22.6 |
| [`plan-widgets-gallery.md`](plan-widgets-gallery.md) | the widget set, and the showcase that lists it | **superseded** by M27; its groupings kept as M27's tranches |
| [`plan-select.md`](plan-select.md) | the cascade's seed, and the `Select` it unblocks | **done** 2026-09-19, T24.0–T24.4 |
| [`plan-widget-parity.md`](plan-widget-parity.md) | the remaining widget set, each one driven and then attacked | **done** 2026-09-19, T27.0–T27.12 |
| [`plan-program.md`](plan-program.md) | `application(boot)`: one description of a program, used everywhere | **done** 2026-09-24, T32.0–T32.2 |
| [`plan-state-split.md`](plan-state-split.md) | state apart from the tree, so a handler cannot write a widget | **done** 2026-09-24, T33.0–T33.4 |
| [`plan-boundaries-default.md`](plan-boundaries-default.md) | `Boundaries` by default, once the evidence says it is safe | **done** 2026-09-24, T34.0–T34.2; its evidence re-gathered by M41/T41.7 |
| [`plan-observe-cost.md`](plan-observe-cost.md) | `observe` should cost nothing until something observes | **done** 2026-09-24, T35.0–T35.2 |
| [`plan-panic-recovery.md`](plan-panic-recovery.md) | a panic shows where it happened, and the window survives it | **done** 2026-09-24, T36.0–T36.5 |
| [`plan-window-reload.md`](plan-window-reload.md) | hot reload inside a window, modelled on `hot_ice` | **done** 2026-09-24, T37.0–T37.5 |
| [`plan-deep-review.md`](plan-deep-review.md) | A deep review of the four goals, with every finding refuted before it is kept | **done** 2026-09-24 (a review; built nothing) |
| [`plan-agent-transport.md`](plan-agent-transport.md) | the agent endpoint answers only what speaks its protocol | **done** 2026-09-27 (M39) |
| [`plan-m38-fixes.md`](plan-m38-fixes.md) | fixing what M38 found | **done** 2026-09-27, the M39–M55 index; T49.12 waits |
| [`plan-physical-damage.md`](plan-physical-damage.md) | Damage in the space the surface draws in | **done** 2026-09-27 (M40) |
| [`plan-boundaries-repair.md`](plan-boundaries-repair.md) | `Boundaries`, completed after the flip | **done** 2026-09-27 (M41); one divergence open in its §6 |
| [`plan-drive-identity.md`](plan-drive-identity.md) | the drive harness knows which process it drove | **done** 2026-09-27 (M42) |
| [`plan-gate-hygiene.md`](plan-gate-hygiene.md) | gates that run, refuse what they claim to, and say when they did not run | **done** 2026-09-27 (M43) |
| [`plan-input-semantics.md`](plan-input-semantics.md) | input semantics and keyboard reach | **done** 2026-09-27 (M44) |
| [`plan-text-correctness.md`](plan-text-correctness.md) | text that measures, paints and edits as one thing | **done** 2026-09-27 (M45) |
| [`plan-hash-identity.md`](plan-hash-identity.md) | what a hash, an id and a table count claim to identify | **done** 2026-09-27 (M46) |
| [`plan-timers-wake.md`](plan-timers-wake.md) | a timer fires on an idle window, and the loop around it keeps count | **done** 2026-09-27 (M47) |
| [`plan-agent-truth.md`](plan-agent-truth.md) | the agent says what is true, and costs nothing when unused | **done** 2026-09-27 (M48) |
| [`plan-reload-hardening.md`](plan-reload-hardening.md) | a live swap keeps what the user did, and refuses what it cannot read | **done** 2026-09-27 (M49) except T49.12, which waits for M56's showcase |
| [`plan-raster-allocation.md`](plan-raster-allocation.md) | the software rasteriser allocates what its gate says it does not | **done** 2026-09-27 (M50) |
| [`plan-gpu-fidelity.md`](plan-gpu-fidelity.md) | the GPU path: what its parity gate can see, and what it costs | **done** 2026-09-27 (M51) |
| [`plan-embedded-footprint.md`](plan-embedded-footprint.md) | the footprint gates price a firmware that does nothing, and a window that cannot recover | **done** 2026-09-27 (M52) |
| [`plan-frame-cost.md`](plan-frame-cost.md) | what a frame costs, measured whole, and a still frame that costs nothing | **done** 2026-09-27 (M53) |
| [`plan-a11y-platform.md`](plan-a11y-platform.md) | a screen reader can see a turnkey application, and the platform claims say what was built | **done** 2026-09-27 (M54) |
| [`plan-derive-dx.md`](plan-derive-dx.md) | the derive refuses what it ignores, the lints see clips, and the docs count what exists | **done** 2026-09-27 (M55) |
| [`plan-showcase-design.md`](plan-showcase-design.md) | the widget showcase, redesigned | **done** 2026-09-25, T56.0–T56.5 |
| [`plan-widget-fixes.md`](plan-widget-fixes.md) | fix what the widget audit found | **done** 2026-09-27, every A, B, C and D item |
| [`plan-tally-slim.md`](plan-tally-slim.md) | the tally on the framework: two hooks, and no event loop of its own | **done** 2026-09-28, T60.0–T60.5 |
| [`plan-lss.md`](plan-lss.md) | `.lss` stylesheets, parsed at compile time | **done** 2026-09-28, T61.0–T61.7 |
| [`plan-lss-selectors.md`](plan-lss-selectors.md) | `.lss` catches up: cheap syntax, and selectors the cascade can match | **done** 2026-11-23, `just ci-verify --allow-skip 37d8f21a` |
| [`lss-selectors-decision.md`](lss-selectors-decision.md) | M62 Part B's design before it is built: how compound selectors order and skip, a combinator across a row template, and where `:state` reaches | **live**, decided 2026-11-23 from probes at `2839cacd`; built in M62 (closed at `37d8f21a`) |
| [`plan-style-capabilities.md`](plan-style-capabilities.md) | style capabilities the framework does not have yet | **done** 2026-11-26, `just ci-verify --allow-skip 2bd17701` |
| [`plan-lss-parity.md`](plan-lss-parity.md) | M64: the last step towards Lumen's `.lss` feature set, re-checked item by item, with the owner's questions | **done** 2026-12-01: M64a at `d74367f3`, M64b at `3377d681` (T64.13 and T64.14 do not ship) (written 2026-11-28) |
| [`plan-iced-roadmap.md`](plan-iced-roadmap.md) | what iced's roadmap to 1.0 has that this framework does not | **done**, the M80–M90 index |
| [`plan-text-fit.md`](plan-text-fit.md) | text that fits: line height, ellipsis, read-only selection, IME placement | **done** (M80) |
| [`plan-shaped-paint.md`](plan-shaped-paint.md) | shaped paint: RTL drawn, the measurer chosen, subpixel pens (includes D1 moves a and c) | **done** (M81) |
| [`plan-paint-vocabulary.md`](plan-paint-vocabulary.md) | the paint vocabulary: radial and style gradients, paths, vector text | **done** (M82) |
| [`plan-gpu-extension.md`](plan-gpu-extension.md) | a GPU you can extend: custom shaders, custom backends (includes D1 move b; shader feature per D3) | **done** (M83) |
| [`plan-images-in-motion.md`](plan-images-in-motion.md) | images in motion: decoding, animated images, video | **done** (M84); `fulgurite-video` deferred on K84b |
| [`plan-layout-input.md`](plan-layout-input.md) | layout and input: `Flexible`, `pin`, `pop`, culling, capture | **done** (M85); container culling decided against on K85c |
| [`plan-transitions.md`](plan-transitions.md) | widgets that move: built-in transitions for hover, press and focus | **stopped** at T86.1 on K86b, confirmed on instruction counts by M64/T64.13; T86.2–T86.4 not built |
| [`plan-markdown.md`](plan-markdown.md) | Markdown you can style, link and illustrate | **done** (M87) |
| [`plan-platform-requests.md`](plan-platform-requests.md) | the runtime missing pieces: Sipper, screenshot requests, rich clipboard (defines S1) | **done** (M88) |
| [`plan-windows.md`](plan-windows.md) | more than one window, and none at all (uses S1 and D1 move d) | **done** (M89); closed with K89b fired |
| [`plan-desktop-integration.md`](plan-desktop-integration.md) | desktop integration: context menus, the menu bar (D2), the tray | **done** (M90) |
| [`plan-review-fixes-26ff183.md`](plan-review-fixes-26ff183.md) | verifying and fixing what the 26ff183 review found | **done** (M91, closed 2026-11-16, nothing open); its appendix is the per-finding ledger |
| [`plan-goal-fixes-d06e7bec.md`](plan-goal-fixes-d06e7bec.md) | M92: the plan for the goal review's 146 findings, by root cause | **done** 2026-11-22, `just ci-verify --allow-skip c3c9e02e`; the appendix holds every finding's status |
| [`plan-m92-cleanup.md`](plan-m92-cleanup.md) | M93: the four defects M92 left open (a deferred present, a lost quit reply, a refused adapter's memory, heap exhaustion) | **done** 2026-11-23, `just ci-verify --allow-skip 194263d4` |
| [`plan-review-fixes-282f4ac4.md`](plan-review-fixes-282f4ac4.md) | M94: fixing the review at 282f4ac4 in four groups (correctness, gates, widget S3s and docs, a second review round), with the per-finding ledger | **done** 2026-12-02: M94a `aa1634ff`, M94b `983dfee1`, M94c `c5768bcc`, M94d `1a873d9f`; owner decisions D6, D7 and two `measured` rows pending |
| [`plan-review-fixes-7536906f.md`](plan-review-fixes-7536906f.md) | M95: fixing the review at 7536906f (R4) in four groups (user-facing defects, revealing inside a scroller, gates and locator, costs and GPU precision), with the per-finding ledger | **done** 2026-12-03, `just ci-verify 7ad66dff`; Q1–Q12 decided as recommended |
| [`plan-review-fixes-c2108d4e.md`](plan-review-fixes-c2108d4e.md) | M96: fixing the review at c2108d4e (R5) in four groups (user-facing defects closed by catalogue-wide gates, the top of the gate chain, resources and costs, text/agent/GPU/embedded truth), with the per-finding ledger | **done** 2026-12-05, `just ci-verify 976f86a6`; Q1–Q8 decided as recommended |
| [`plan-review-fixes-a24949d4.md`](plan-review-fixes-a24949d4.md) | M97: fixing the review at a24949d4 (R6) in four groups (the event-variant matrix and the defects it closes, behavioural gates in place of spelling scans and the stack model, hostile seam implementations and parser refusals, costs with kill rules), with the per-finding ledger | **done** 2026-12-06 (`just ci-verify 4259113b`); Q1–Q14 decided as recommended; 61 fixed, 1 not reproduced |
| [`plan-review-fixes-f0cbf519.md`](plan-review-fixes-f0cbf519.md) | M98: fixing the review at f0cbf519 (R7) in four groups (routing, guards, resets and line breaks; gates fed by a parsed source index and the stack model by container shape; costs with kill rules; the S4 tail), with the per-finding ledger | **queue**, written 2026-12-06; Q1–Q13 decided as recommended; revised after three adversarial reviews (71 findings); **done**, `just ci-verify 7bbd0fbe` (M98a `db37929e`, M98b `2ccfb4de`) |
| [`plan-review-fixes-a78486f0.md`](plan-review-fixes-a78486f0.md) | M99: fixing the targeted round at a78486f0 (R8) in four groups (what the agent and the platform report, checked against pixels and dispatch; shaping beyond one script and visible characters; what a swap keeps; gates and limits that count what they claim, and the tail), with the per-finding ledger including the reopened R-i-platform-3 | **queue**, written 2026-12-08; revised after two adversarial reviews (63 findings, all applied); Q1–Q13 decided as recommended; **done** 2026-12-09, `just ci-verify d2dba34f` (M99d and M99a at `2e1a250b`) |
| [`plan-review-fixes-fc924cb5.md`](plan-review-fixes-fc924cb5.md) | M100: fixing the review at fc924cb5 (R9) in four groups (routing, reach and placement; gates that converge on one spelling corpus; costs and resource bounds with kill rules, and T98.30's option C; text reach, `.lss` semantics, platform edges and docs), with the per-finding ledger | **queue**, written 2026-12-09 and revised after three adversarial reviews (48 findings, 13 blocking); Q1–Q10 decided 2026-12-09, all as recommended; M100a and M100b closed on `just ci-verify 219aaa0c` (2026-12-11), M100c and M100d on `just ci-verify b6c31042` (2026-12-12), R-o-close-12's fix on `just ci-verify 338d1766`; T100.41's measurement round at `a6c45244` |
| [`plan-measured-regressions.md`](plan-measured-regressions.md) | M101: the two regressions T100.41 measured -- the default desktop `.text` and the Android package over their ceilings (attribution by symbol, trims under a kill rule, an absolute size gate in `just ci`), and three frame-arm stage rows over the timing rule (a bisect per milestone step, fixes under kill rules) | **queue**, written 2026-12-13; Q1–Q6 decided 2026-12-13, all as recommended |
| [`plan-cleanup-m102.md`](plan-cleanup-m102.md) | M102: what earlier milestones left open -- M92's open ledger rows (two found stale or larger than written), M64's reload gaps, the glass scratch, the shadow seam, the gesture steps on a device with no touch, R-g-close-13's September bisect, and T49.12's reload latency on the showcase | **queue**, written 2026-12-14; Q1–Q7 decided 2026-12-15, all as recommended; M102e adds a GPUI arm |
| [`plan-issues-m104.md`](plan-issues-m104.md) | M104: GitHub issues #1, #3-#12 fixed or built (#2 stays deferred): absent children in fill and gaps, a shrink `ScrollView`, Escape past a passive toast, button alignment, toggle borders, the scroller's node cap, container and row classes, three `derive(App)` keys, a masked `TextInput` | **queue**, written 2026-12-21 on the owner's ask |
| [`plan-ci-time-m103.md`](plan-ci-time-m103.md) | M103: `just ci` from 90 minutes down -- measure where the time goes, stop the selftest baselines repeating the run's own steps, run drives, plants and steps side by side, and reuse a step whose recorded read set and environment did not change | **queue**, written 2026-12-18; Q1 decided (reuse except at a milestone close), Q2–Q5 open |
| [`results-costs-m95d.md`](results-costs-m95d.md) | M95d: the cost findings of the review at 7536906f (Tree's walk, resize presents, the X roundtrip, the kept-run store, `set_images`, the atlas peak), each arm and kill rule written before its fix | **live** results, written 2026-12-03 | yes — the unit and integration tests each section names |
| [`results-costs-m97d.md`](results-costs-m97d.md) | M97d: the cost findings of the review at a24949d4 (descendant matching, `TextArea`'s selection paint, the panic screen, the GPU's placed-run walk, the canvas's kept-run store), each arm, bound and kill rule written before its fix | **live** results, written 2026-12-05 | yes — the unit and integration tests each section names |
| [`results-costs-m98c.md`](results-costs-m98c.md) | M98c: the cost findings of the review at f0cbf519 (`place_line`'s bidi arm, the glyph and path atlases, glass's window search, `NumberInput`'s step, a selector error's size, `TextArea`'s keystroke buffers), each arm, bound and kill rule written before its fix and judged against a placement control | **live** results, written 2026-12-07 | yes — the unit and integration tests each section names |
| [`results-costs-m99b.md`](results-costs-m99b.md) | M99b: the cost of the shaping fixes for the review at a78486f0 (default-ignorables, clusters in one face, runs by script, per-line bidi levels, one advance rule), each arm, bound and kill rule written before its fix and judged against a placement control | **live** results, written 2026-12-08 | yes — the unit and integration tests each section names |
| [`results-costs-m100.md`](results-costs-m100.md) | M100: the costs of the fixes for the review at fc924cb5, each arm, bound and kill rule written before its fix and judged against a placement control (K100.10, a closed deep clip scope) | **live** results, written 2026-12-11 | yes — the unit and integration tests each section names |
| [`results-measured-regressions.md`](results-measured-regressions.md) | M101: where the consumer bytes and the frame arm's stage-row microseconds went after M92 -- the size attribution by section, crate, symbol and instantiation (T101.0), and the bisects and fixes that follow | **live** results, written 2026-12-13 | yes -- `just size-diff`, `just stage-bisect` |
| [`reveal-decision.md`](reveal-decision.md) | M95/T95.8: one request by which a node asks the scrollers around it to show a rect, used by focus traversal and row lists, and its kill rule written before building | **decided** 2026-12-03: K95.8c fired on the frame arm (+103k instructions over the placement control, placement alone 25k–172k), so the fallback was taken and reverted; the owner then shipped the request over it (Q11, §7), `CommandList` and `Tree` keeping their own scroll | yes — `just firmware-delta`, `perf stat` on the frame and grid arms |
| [`results-plan-review-m92.md`](results-plan-review-m92.md) | Seven-lens review of the M92 plan: 93 findings, 14 blocking | **applied** 2026-11-16; the plan's §6 records each finding's disposition |
| [`seams-decision.md`](seams-decision.md) | M92/T92.4: the frame driver and its hooks, the stream two hosts hash, timers below std, fonts across a reload, the text-paint trait, the device canvas, and the order they impose | **live**, decided 2026-11-17; §1 and §2 built 2026-11-18 (T92.30's kill fired, T92.34 and T92.35 shipped), §3 by T92.31; each other decision carries its building task's kill | n/a |

## Results, reviews and audits added since

Whether each one's numbers can be re-run from this tree was **not
re-audited** when these rows were added; each document names the bench
arm or recipe that produced its figures.

| file | answers | class |
|---|---|---|
| [`results-a11y-platform.md`](results-a11y-platform.md) | accessibility and platform (M54) | **live** results |
| [`results-agent-transport.md`](results-agent-transport.md) | what the agent endpoint answers | **live** results |
| [`results-capture-cost.md`](results-capture-cost.md) | what routing pointer moves costs | **live** results |
| [`results-ci-time.md`](results-ci-time.md) | CI time (2026-10-08) | **live** results |
| [`results-issues-2026-12-20.md`](results-issues-2026-12-20.md) | GitHub issues #1-#11 evaluated by probe at b4387b48: three defects (#6/#7/#10 one root cause, #9, #5), the rest features or by design | **live**, an evaluation; nothing fixed yet | yes, the probes are described |
| [`results-load-independence.md`](results-load-independence.md) | which pre-commit gates read the clock or need an idle machine, and what each was changed to (2026-11-21) | **live** results; inventory with open rows | yes — each row names its test or leg |
| [`results-consumers.md`](results-consumers.md) | the five consumer builds (MCU, Android, X11 kiosk, GPU-only, default desktop), each quantity beside its ceiling (M92/T92.5) | **live**, measured 2026-11-18; `just consumers` |
| [`results-deep-review.md`](results-deep-review.md) | a deep review of the four goals | **live**, a review; its fixes were M39–M55 |
| [`results-derive-dx.md`](results-derive-dx.md) | the derive, the lints and the docs | **live** results |
| [`results-desktop-integration.md`](results-desktop-integration.md) | desktop integration | **live** results |
| [`results-drive-identity.md`](results-drive-identity.md) | which process the live evidence drove | **live** results |
| [`results-glass.md`](results-glass.md) | What a glass panel costs, and what blur it delivers | **live** results |
| [`results-images.md`](results-images.md) | Images in motion: decoding, animated images, video | **live** results |
| [`results-layout-input.md`](results-layout-input.md) | Layout and input: `Flexible`, `pin`, `pop`, culling, capture | **live** results |
| [`results-lss.md`](results-lss.md) | `.lss` stylesheets, parsed at compile time (M61) | **live** results |
| [`results-markdown.md`](results-markdown.md) | Markdown: a store that grows, a parse that walks once | **live** results |
| [`results-paint-sink.md`](results-paint-sink.md) | what the `Painter` sink costs | **live** results |
| [`results-paint-vocabulary.md`](results-paint-vocabulary.md) | The paint vocabulary: gradients, paths, vector text | **live** results |
| [`results-review-26ff183.md`](results-review-26ff183.md) | Multi-agent review of fulgurite at 26ff183 | **live**, a review; its fixes are M91 |
| [`results-review-d06e7bec.md`](results-review-d06e7bec.md) | Multi-agent review against the goals (speed, resources, embedded/mobile/desktop, modularity) at d06e7bec | **live**, a review; nothing in it is fixed or queued |
| [`results-review-282f4ac4.md`](results-review-282f4ac4.md) | Multi-agent review of the whole repository at 282f4ac4, after M64: 45 findings (1 S1, 13 S2), shown by probes | **live**, a review; its fixes are M94 |
| [`results-review-7536906f.md`](results-review-7536906f.md) | Multi-agent review of the whole repository at 7536906f, after M94 (R4): 50 findings (1 S0, 6 S2), shown by probes | **live**, a review; its fixes are M95 |
| [`results-review-c2108d4e.md`](results-review-c2108d4e.md) | Multi-agent review of the whole repository at c2108d4e, after M95 (R5): 37 findings (no S0/S1, 10 S2), shown by probes | **live**, a review; its fixes are M96 |
| [`results-review-a24949d4.md`](results-review-a24949d4.md) | Multi-agent review of the whole repository at a24949d4, after M96 (R6): 42 findings (no S0/S1, 9 S2), shown by probes | **live**, a review; its fixes are M97 |
| [`results-review-f0cbf519.md`](results-review-f0cbf519.md) | Multi-agent review of the whole repository at f0cbf519, after M97 (R7): 43 findings (no S0/S1, 6 S2), shown by probes | **live**, a review; its fixes are M98 (`plan-review-fixes-f0cbf519.md`) |
| [`results-review-a78486f0.md`](results-review-a78486f0.md) | Targeted review round at a78486f0, M98a's close (R8), over R7's unread list and seams 1, 2 and 4: 27 findings (no S0/S1, 6 S2), shown by probes; reopens R-i-platform-3 | **live**, a review; its fixes are M99 (`plan-review-fixes-a78486f0.md`) |
| [`results-review-fc924cb5.md`](results-review-fc924cb5.md) | Multi-agent review of the whole repository at fc924cb5, after M99 (R9): 39 findings (no S0/S1, 5 S2), 32 shown by probes; no M98 or M99 fix reopened | **live**, a review; its fixes are M100 (`plan-review-fixes-fc924cb5.md`) |
| [`results-shader.md`](results-shader.md) | A GPU you can extend: the backend seam and custom shaders | **live** results |
| [`results-lss-parity.md`](results-lss-parity.md) | `.lss` parity (M64): the baselines its kill rules are judged against, and each task's figures | **live** results |
| [`results-style-capabilities.md`](results-style-capabilities.md) | Style capabilities: size limits, margin, a shadow's offset and colour, text alignment, opacity (M63), each against K63.1, K63.2 and the firmware bounds | **live** results |
| [`results-text.md`](results-text.md) | Text: what the measurer, the painter and the editors agree on | **live** results |
| [`results-transitions.md`](results-transitions.md) | Transitions: hover, press and focus that move | **live** results |
| [`results-vello.md`](results-vello.md) | Our software rasteriser against Vello's | **live** results |
| [`results-widget-crate.md`](results-widget-crate.md) | one crate owns the widgets | **live** results |
| [`results-windows.md`](results-windows.md) | more than one window, and none at all | **live** results |
| [`widget-audit.md`](widget-audit.md) | Widget audit — 2026-09-25 | **live**, an audit; its fixes were M57, tracked in its own columns |

## Two things a new reader should know

**Two results docs cannot be re-run.** `results-traversal.md` and
`results-safe-prototype.md` cite a `benches` binary that no longer
exists. They are the documents that overturned handoff §5 and justified
deleting the entire `unsafe` surface, so their conclusions are
load-bearing and their evidence is not reproducible. Both say so at the
top. Under this project's own rule — a gate must be able to say no — a
gate whose harness has been deleted cannot say anything.

**The oldest numbers are the least trustworthy.** Anything measured
before 2026-09-02 was taken with a per-iteration benchmark harness whose
own floor was 10–27 ns, so any figure under ~100 ns in an older document
is at or below the noise. The harness is batched now and prints its floor
on every run; a result within a small multiple of it is not a result.

## Where a decision is recorded

Per `AGENT.md`, a decision backed by measurement gets its own
`results-*.md` — the number, the threshold it was judged against, and the
verdict — so a later reader can see why the gate said no. A decision that
is an argument rather than a measurement gets a `*-decision.md`. Plans
are `plan-*.md` and carry task ids that appear in commit subjects.
